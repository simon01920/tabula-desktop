// SPDX-License-Identifier: AGPL-3.0-only
//! Full-text search. The FTS5 table holds folded text; `search_docs` the original with the same row IDs; `search_links`
//! which page links to which. All are derived from `entities` and the notes, and can be dropped at any time.
//!
//! The text of a note is not read here: only the editor's format knows it. A note with newer operations waits in
//! `search_pending` under [`NOTE`] until the app has made its text and links and calls `put_note_text`.

use std::iter;
use std::ops::Range;

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use tabula_core::{EntityType, Json, Uuid};

use crate::error::{Result, StoreError};
use crate::notes::pages::RecordType;
use crate::notes::{MAIN, NOTE_ENGINE, StaleNote};

/// Raise it whenever `fold`, `document` or the tables change: every database is then indexed again at its next start.
const VERSION: i64 = 3;

/// In `search_pending`: the content of the page with this ID, not its record.
pub(crate) const NOTE: &str = "note";
const PAGE: &str = "page";

/// Titles count ten times as much as text.
const TABLES: &str = "
CREATE TABLE search_docs (
    rowid INTEGER PRIMARY KEY,
    kind  TEXT NOT NULL,
    id    TEXT NOT NULL,
    title TEXT NOT NULL,
    body  TEXT NOT NULL,
    UNIQUE (kind, id)
) STRICT;
CREATE VIRTUAL TABLE search_fts USING fts5(
    title, body, tokenize = \"unicode61 remove_diacritics 2\", prefix = '2 3'
);
INSERT INTO search_fts (search_fts, rank) VALUES ('rank', 'bm25(10.0, 1.0)');
-- Deleted words are taken out of the index at once, not at some later merge.
INSERT INTO search_fts (search_fts, rank) VALUES ('secure-delete', 1);
CREATE TABLE search_links (
    source  TEXT NOT NULL,
    target  TEXT NOT NULL,
    count   INTEGER NOT NULL,
    excerpt TEXT NOT NULL,
    PRIMARY KEY (target, source)
) STRICT, WITHOUT ROWID;
CREATE INDEX search_links_source ON search_links (source);
";

const START: char = '\u{1}';
const END: char = '\u{2}';

/// What a search found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchResults {
    /// The best ones first.
    pub hits: Vec<Hit>,
    /// False while records wait to be indexed: some may be missing here, or shown in an older state.
    pub is_complete: bool,
}

/// One found record. Ranges are byte offsets into the text beside them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// The name of the [`RecordType`], for example `task` or `page`.
    pub kind: String,
    pub id: String,
    pub title: String,
    pub title_matches: Vec<Range<usize>>,
    /// The part of the text around the first match, or its beginning.
    pub excerpt: String,
    pub excerpt_matches: Vec<Range<usize>>,
}

/// Trouble with the index must not look like trouble with the records.
pub(crate) fn index_error(error: StoreError) -> StoreError {
    match error {
        StoreError::Sqlite(error) => StoreError::SearchIndex(error.to_string()),
        StoreError::Damaged(problems) => StoreError::SearchIndex(problems.join("; ")),
        other => other,
    }
}

/// Whether the index follows the present rules; if not, it has to be `reset`.
pub(crate) fn has_current_rules(conn: &Connection) -> Result<bool> {
    let version: i64 = conn.query_row("SELECT version FROM search_state", [], |row| row.get(0))?;
    Ok(version == VERSION)
}

pub(crate) fn is_complete(conn: &Connection) -> Result<bool> {
    let waiting = "SELECT EXISTS (SELECT 1 FROM search_pending)";
    let waiting: bool = conn.query_row(waiting, [], |row| row.get(0))?;
    Ok(!waiting && has_current_rules(conn)?)
}

/// Notes in the transaction of a write that this record has to be indexed.
pub(crate) fn mark(tx: &Transaction<'_>, kind: &str, id: &str) -> Result<()> {
    tx.prepare_cached("INSERT OR IGNORE INTO search_pending VALUES (?1, ?2)")?
        .execute([kind, id])?;
    Ok(())
}

/// Title and text of a live record of a searchable type.
fn document(kind: RecordType, record: &Json) -> Option<(String, String)> {
    let (title, body): (_, &[&str]) = match kind {
        RecordType::Planner(EntityType::Subject) => ("name", &["notes"]),
        RecordType::Planner(EntityType::Task) => ("title", &["notes"]),
        RecordType::Planner(EntityType::Exam) => ("title", &["topics", "notes"]),
        RecordType::Page => ("title", &[]),
        _ => return None,
    };
    let is_deleted = record.get("meta").and_then(|meta| meta.get("isDeleted"));
    if is_deleted == Some(&Json::Bool(true)) {
        return None;
    }
    let title = record.get(title).and_then(Json::as_str).unwrap_or_default();
    let mut parts = Vec::new();
    for value in body.iter().filter_map(|key| record.get(key)) {
        match value {
            Json::Array(items) => parts.extend(items.iter().filter_map(Json::as_str)),
            value => parts.extend(value.as_str()),
        }
    }
    Some((title.to_owned(), parts.join("\n")))
}

/// One portion ends after this many records or bytes of text, whichever comes first, so that a save never waits long.
const PORTION_RECORDS: usize = 200;
const PORTION_BYTES: usize = 200_000;

/// Indexes the stored state of the first of these records.
pub(crate) fn index<'a>(
    conn: &mut Connection,
    records: impl Iterator<Item = (&'a str, &'a str)>,
) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut bytes = 0;
    for (kind, id) in records.take(PORTION_RECORDS) {
        bytes += index_one(&tx, kind, id, None)?;
        if bytes >= PORTION_BYTES {
            break;
        }
    }
    Ok(tx.commit()?)
}

/// A page of a note's links: its ID as the note has it, how often, and the text around the first link.
type Link = (String, u32, String);

/// Returns the size of the text. `note` is the new text and links of a page; without it the page keeps what it has.
fn index_one(
    tx: &Transaction<'_>,
    kind: &str,
    id: &str,
    note: Option<(&str, &[Link])>,
) -> Result<usize> {
    let old: Option<(i64, String)> = tx
        .prepare_cached(
            "DELETE FROM search_docs WHERE kind = ?1 AND id = ?2 RETURNING rowid, body",
        )?
        .query_row([kind, id], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    let (old, old_body) = old.unzip();
    if let Some(old) = old {
        tx.prepare_cached("DELETE FROM search_fts WHERE rowid = ?1")?
            .execute([old])?;
    }
    tx.prepare_cached("DELETE FROM search_pending WHERE type = ?1 AND id = ?2")?
        .execute([kind, id])?;
    let payload: Option<String> = tx
        .prepare_cached("SELECT payload FROM entities WHERE type = ?1 AND id = ?2")?
        .query_row([kind, id], |row| row.get(0))
        .optional()?;
    let found = match (RecordType::from_name(kind), payload) {
        (Some(record_type), Some(payload)) => {
            document(record_type, &Json::parse(payload.as_bytes())?)
                .map(|found| (record_type, found))
        }
        _ => None,
    };
    let Some((record_type, (title, mut body))) = found else {
        // Gone or in "Recently deleted": nothing of its note stays. Restoring makes both again.
        if kind == PAGE {
            unlink(tx, id)?;
        }
        return Ok(0);
    };
    if record_type == RecordType::Page {
        if let Some((_, links)) = note {
            unlink(tx, id)?;
            let mut insert =
                tx.prepare_cached("INSERT OR REPLACE INTO search_links VALUES (?1, ?2, ?3, ?4)")?;
            for (target, count, excerpt) in links {
                // Written as this store writes IDs. What is no ID links to nothing.
                if let Ok(target) = target.parse::<Uuid>().map(|target| target.to_string())
                    && target != id
                {
                    insert.execute(params![id, target, count, excerpt])?;
                }
            }
        }
        match note.map(|(text, _)| text.to_owned()).or(old_body) {
            Some(text) => body = text,
            // New here, or back from "Recently deleted".
            None => mark_note(tx, id)?,
        }
    }
    tx.prepare_cached("INSERT INTO search_docs (kind, id, title, body) VALUES (?1, ?2, ?3, ?4)")?
        .execute([kind, id, &title, &body])?;
    tx.prepare_cached("INSERT INTO search_fts (rowid, title, body) VALUES (?1, ?2, ?3)")?
        .execute(params![tx.last_insert_rowid(), fold(&title), fold(&body)])?;
    Ok(title.len() + body.len())
}

/// Forgets the links that are in this page.
fn unlink(tx: &Transaction<'_>, source: &str) -> Result<()> {
    tx.prepare_cached("DELETE FROM search_links WHERE source = ?1")?
        .execute([source])?;
    Ok(())
}

/// Which pages link to `page`: their ID, how often, and the text around the first link, or else how they begin.
pub(crate) fn links_to(conn: &Connection, page: &str) -> Result<Vec<Link>> {
    let mut statement = conn.prepare_cached(
        "SELECT l.source, l.count,
                iif(l.excerpt <> '', l.excerpt, coalesce(substr(d.body, 1, 200), ''))
         FROM search_links l LEFT JOIN search_docs d ON d.kind = 'page' AND d.id = l.source
         WHERE l.target = ?1",
    )?;
    let rows = statement.query_map([page], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Lets the text of a page wait for `put_note_text`, if it has any.
fn mark_note(tx: &Transaction<'_>, page: &str) -> Result<()> {
    tx.prepare_cached(
        "INSERT OR IGNORE INTO search_pending
         SELECT ?1, page_id FROM note_ops WHERE page_id = ?2 AND part = ?3 AND engine = ?4 LIMIT 1",
    )?
    .execute([NOTE, page, MAIN, NOTE_ENGINE.name])?;
    Ok(())
}

const NEWEST: &str =
    "SELECT coalesce(max(arrival), 0) FROM note_ops WHERE page_id = ?1 AND part = ''";

/// The pages whose text waits, with their newest operation.
pub(crate) fn stale_notes(conn: &Connection, limit: usize) -> Result<Vec<StaleNote>> {
    let tx = conn.unchecked_transaction()?;
    let mut statement = tx.prepare("SELECT id FROM search_pending WHERE type = ?1 LIMIT ?2")?;
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let mut rows = statement.query(params![NOTE, limit])?;
    let mut newest = tx.prepare(NEWEST)?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        found.push(StaleNote {
            arrival: newest.query_row([&id], |row| row.get(0))?,
            page: id.parse()?,
        });
    }
    Ok(found)
}

pub(crate) fn put_note_text(
    conn: &mut Connection,
    note: &StaleNote,
    text: &str,
    links: &[Link],
) -> Result<()> {
    let page = note.page.to_string();
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    index_one(&tx, PAGE, &page, Some((text, links)))?;
    let newest: i64 = tx.query_row(NEWEST, [&page], |row| row.get(0))?;
    // Written to since the text was made: it stays in the queue.
    if newest <= note.arrival {
        tx.execute(
            "DELETE FROM search_pending WHERE type = ?1 AND id = ?2",
            [NOTE, &page],
        )?;
    }
    Ok(tx.commit()?)
}

/// Indexes one portion of the waiting records; true when none is left. Notes can still wait then.
pub(crate) fn catch_up(conn: &mut Connection) -> Result<bool> {
    let waiting = conn
        .prepare_cached("SELECT type, id FROM search_pending WHERE type <> 'note' LIMIT ?1")?
        .query_map([PORTION_RECORDS as i64], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
    if !waiting.is_empty() {
        index(conn, waiting.iter().map(|(kind, id)| (&**kind, &**id)))?;
    }
    let is_waiting = "SELECT EXISTS (SELECT 1 FROM search_pending WHERE type <> 'note')";
    let is_waiting: bool = conn.query_row(is_waiting, [], |row| row.get(0))?;
    Ok(!is_waiting && has_current_rules(conn)?)
}

/// How each page's text begins, as far as the index has it.
pub(crate) fn page_texts(conn: &Connection) -> Result<Vec<(String, String)>> {
    let mut statement = conn.prepare_cached(
        "SELECT id, substr(body, 1, 600) FROM search_docs WHERE kind = ?1 AND body <> ''",
    )?;
    let rows = statement.query_map([PAGE], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Empties the index and lets every record wait for `catch_up`.
pub(crate) fn reset(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "DROP TABLE IF EXISTS search_fts; DROP TABLE IF EXISTS search_docs;
         DROP TABLE IF EXISTS search_links;",
    )?;
    tx.execute_batch(TABLES)?;
    tx.execute_batch("INSERT OR IGNORE INTO search_pending SELECT type, id FROM entities")?;
    tx.execute("UPDATE search_state SET version = ?1", [VERSION])?;
    Ok(tx.commit()?)
}

pub(crate) fn search(conn: &Connection, query: &str, limit: usize) -> Result<SearchResults> {
    // One read transaction, so that `is_complete` belongs to these hits.
    let tx = conn.unchecked_transaction()?;
    Ok(SearchResults {
        hits: hits(&tx, query, limit)?,
        is_complete: is_complete(&tx)?,
    })
}

fn hits(conn: &Connection, query: &str, limit: usize) -> Result<Vec<Hit>> {
    let Some(terms) = match_terms(query) else {
        return Ok(Vec::new());
    };
    let (query, any) = (terms.join(" "), terms.join(" OR "));
    let run = || {
        // CROSS JOIN keeps the index outermost, so that only the best rows are highlighted.
        let mut statement = conn.prepare_cached(
            "SELECT d.kind, d.id, d.title, d.body,
                    highlight(search_fts, 0, char(1), char(2)),
                    CASE WHEN octet_length(d.body) <= ?3 THEN highlight(search_fts, 1, char(1), char(2)) END
             FROM search_fts CROSS JOIN search_docs d ON d.rowid = search_fts.rowid
             WHERE search_fts MATCH ?1 ORDER BY search_fts.rank LIMIT ?2",
        )?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let hits = statement.query_map(params![query, limit, LONG as i64], |row| {
            let (title, mut body): (String, String) = (row.get(2)?, row.get(3)?);
            let title_matches = original_ranges(&title, row.get_ref(4)?.as_str()?, usize::MAX);
            let marked = match row.get(5)? {
                Some(marked) => marked,
                None => {
                    let (piece, marked) = first_piece(conn, &body, &any)?;
                    body = piece;
                    marked
                }
            };
            let body_matches = original_ranges(&body, &marked, 4 * EXCERPT);
            let (excerpt, excerpt_matches) = excerpt(&body, &body_matches);
            Ok(Hit {
                kind: row.get(0)?,
                id: row.get(1)?,
                title,
                title_matches,
                excerpt,
                excerpt_matches,
            })
        })?;
        hits.collect::<rusqlite::Result<_>>()
    };
    run().map_err(|error| index_error(error.into()))
}

/// A longer text is cut into pieces before the matches are marked: the time of `highlight` grows with the square of the
/// number of matches, to seconds for a note of a megabyte.
const LONG: usize = 50_000;
const PIECE: usize = 4_000;

/// The first piece of a long text with one of the words, or its beginning when the match is in the title; as it is, and
/// folded with marks.
fn first_piece(conn: &Connection, text: &str, any: &str) -> rusqlite::Result<(String, String)> {
    // In the memory of this connection, not in the file.
    conn.execute_batch(
        "CREATE VIRTUAL TABLE IF NOT EXISTS temp.search_pieces USING fts5(
             piece, tokenize = \"unicode61 remove_diacritics 2\");
         DELETE FROM temp.search_pieces;",
    )?;
    let mut pieces = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.ceil_char_boundary(PIECE.min(rest.len()));
        // At the end of a line, or else of a word.
        let cut = rest[..end].rfind('\n').or_else(|| rest[..end].rfind(' '));
        let end = cut.filter(|_| end < rest.len()).map_or(end, |cut| cut + 1);
        pieces.push(&rest[..end]);
        rest = &rest[end..];
    }
    let mut insert =
        conn.prepare_cached("INSERT INTO temp.search_pieces (rowid, piece) VALUES (?1, ?2)")?;
    for (number, piece) in pieces.iter().enumerate() {
        insert.execute(params![number as i64, fold(piece)])?;
    }
    let found = conn
        .prepare_cached(
            "SELECT rowid, highlight(search_pieces, 0, char(1), char(2)) FROM temp.search_pieces
             WHERE search_pieces MATCH ?1 ORDER BY rowid LIMIT 1",
        )?
        .query_row([any], |row| Ok((row.get::<_, i64>(0)?, row.get(1)?)))
        .optional()?;
    let (number, marked) = found.unwrap_or_default();
    let piece = pieces.get(number as usize).copied().unwrap_or_default();
    Ok((piece.to_owned(), marked))
}

/// Longest query, in characters, and most words that are looked for. FTS5 reads the whole list of every word, so
/// time grows with their number.
const MAX_QUERY: usize = 256;
const MAX_WORDS: usize = 8;

/// The terms of an FTS5 expression for what a user typed; `None` if there is no word in it. Every term is a quoted string, so
/// nothing in it is read as an operator. Repeated terms and words beyond the limit are left out.
fn match_terms(input: &str) -> Option<Vec<String>> {
    let input: String = input.chars().take(MAX_QUERY).collect();
    let mut terms: Vec<String> = Vec::new();
    let mut left = MAX_WORDS;
    for term in input.split_whitespace() {
        // What unicode61 takes for one word. Combining accents belong to it.
        let folded = fold(term).to_lowercase();
        let words: Vec<&str> = folded
            .split(|c: char| !c.is_alphanumeric() && !('\u{300}'..='\u{36F}').contains(&c))
            .filter(|word| word.contains(char::is_alphanumeric))
            .take(left)
            .collect();
        // Words in a row, as in "a+b" or Chinese, are found in a row. One letter as a beginning would match nearly
        // everything.
        let star = match words[..] {
            [] => continue,
            [word] if word.chars().nth(1).is_none() => "",
            _ => "*",
        };
        let term = format!("\"{}\"{star}", words.join(" "));
        if !terms.contains(&term) {
            left -= words.len();
            terms.push(term);
        }
    }
    (!terms.is_empty()).then_some(terms)
}

/// What the index holds for one character: letters that `unicode61` does not reduce to a base letter are replaced
/// here, and characters of scripts without spaces become words of their own. Control characters are blanked, so the
/// highlight marks are unique.
fn fold_char(character: char) -> impl Iterator<Item = char> + Clone {
    let mut buffer = [0; 4];
    let replacement = match character {
        'ł' | 'Ł' => "l",
        'ß' | 'ẞ' => "ss",
        'ø' | 'Ø' => "o",
        'đ' | 'Đ' | 'ð' | 'Ð' => "d",
        'þ' | 'Þ' => "th",
        'æ' | 'Æ' => "ae",
        'œ' | 'Œ' => "oe",
        'ħ' | 'Ħ' => "h",
        'ı' => "i",
        'й' | 'Й' => "и",
        'ї' | 'Ї' => "і",
        'ё' | 'Ё' => "е",
        'ґ' | 'Ґ' => "г",
        _ if character.is_control() => " ",
        _ => character.encode_utf8(&mut buffer),
    };
    let alone = matches!(character,
        '\u{3005}' | '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}' | '\u{20000}'..='\u{2FA1F}');
    let mut characters = replacement.chars();
    let (first, second) = (characters.next(), characters.next());
    let space = alone.then_some(' ');
    iter::once(space).chain([first, second, space]).flatten()
}

fn fold(text: &str) -> String {
    text.chars().flat_map(fold_char).collect()
}

/// The matches in `original`, given its folded form with marks around them. Stops `reach` bytes after the first one.
fn original_ranges(original: &str, marked: &str, reach: usize) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    if !marked.contains(START) {
        return ranges;
    }
    let mut open = None;
    let mut marked = marked.chars().peekable();
    let last = (original.len(), None);
    let characters = original.char_indices().map(|(at, c)| (at, Some(c)));
    for (at, character) in characters.chain([last]) {
        let first = ranges.first().map(|range| range.start).or(open);
        if first.is_some_and(|first| at - first > reach) {
            ranges.extend(open.map(|start| start..at));
            break;
        }
        let folded = character.map_or(0, |c| fold_char(c).count());
        // The end of the text has no character, but marks can stand before it.
        for index in 0..folded.max(1) {
            while let Some(mark) = marked.next_if(|&c| c == START || c == END) {
                if mark == START {
                    open = Some(at);
                } else if let Some(start) = open.take() {
                    // Inside the replacement of a character: the character belongs to the match.
                    let inside = character.filter(|_| index > 0);
                    ranges.push(start..at + inside.map_or(0, char::len_utf8));
                }
            }
            if index < folded {
                marked.next();
            }
        }
    }
    ranges
}

/// Characters in an excerpt.
const EXCERPT: usize = 240;

/// The part of `body` around the first match, with the matches inside it.
fn excerpt(body: &str, matches: &[Range<usize>]) -> (String, Vec<Range<usize>>) {
    let first = matches.first().map_or(0, |range| range.start);
    let mut from = body[..first]
        .char_indices()
        .rev()
        .take(60)
        .last()
        .map_or(first, |(at, _)| at);
    if from > 0 {
        // Begin with a whole word where there is one.
        from += body[from..first].find(' ').map_or(0, |space| space + 1);
    }
    let to = body[from..]
        .char_indices()
        .nth(EXCERPT)
        .map_or(body.len(), |(at, _)| from + at);
    let inside = matches
        .iter()
        .filter(|range| range.start < to)
        .map(|range| range.start - from..range.end.min(to) - from)
        .collect();
    (body[from..to].to_owned(), inside)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn indexed(texts: &[&str]) -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(TABLES).unwrap();
        for (row, text) in texts.iter().enumerate() {
            conn.execute(
                "INSERT INTO search_docs VALUES (?1, 'task', ?1, ?2, ?2)",
                params![row as i64, text],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO search_fts (rowid, title, body) VALUES (?1, ?2, ?2)",
                params![row as i64, fold(text)],
            )
            .unwrap();
        }
        conn
    }

    /// The highlighted parts of the title, or `None` without a hit. Checks that the text part agrees.
    fn found(text: &str, query: &str) -> Option<Vec<String>> {
        let hit = hits(&indexed(&[text]), query, 10).unwrap().pop()?;
        let cut = |text: &str, ranges: &[Range<usize>]| -> Vec<String> {
            ranges
                .iter()
                .map(|range| text[range.clone()].to_owned())
                .collect()
        };
        let parts = cut(&hit.title, &hit.title_matches);
        assert_eq!(cut(&hit.excerpt, &hit.excerpt_matches), parts);
        Some(parts)
    }

    #[test]
    fn accents_do_not_matter_and_the_original_is_highlighted() {
        for (text, query, parts) in [
            // Slovak, both ways
            ("Moje šťastie, Žltý kôň", "stastie", &["šťastie"][..]),
            ("Moje stastie", "ŠŤASTIE", &["stastie"]),
            ("Žltý kôň", "kon zlty", &["Žltý", "kôň"]),
            (
                "Kĺb, vŕba a ľúbozvučný dážď",
                "klb vrba lubozvucny dazd",
                &["Kĺb", "vŕba", "ľúbozvučný", "dážď"],
            ),
            // Decomposed text and query
            (
                "Moje s\u{30C}t\u{30C}astie.",
                "šťastie",
                &["s\u{30C}t\u{30C}astie"],
            ),
            ("Moje šťastie.", "s\u{30C}t\u{30C}astie", &["šťastie"]),
            // Other interface languages
            ("Příliš žluťoučký kůň", "prilis kun", &["Příliš", "kůň"]),
            ("W Łodzi żółw", "lodzi zolw", &["Łodzi", "żółw"]),
            ("w lodzi", "Łodzi", &["lodzi"]),
            ("Große Straße, Übung", "strasse ubung", &["Straße", "Übung"]),
            ("Strasse", "Straße", &["Strasse"]),
            (
                "árvíztűrő tükörfúrógép",
                "arvizturo tukorfurogep",
                &["árvíztűrő", "tükörfúrógép"],
            ),
            (
                "Științe și ţară",
                "stiinte si tara",
                &["Științe", "și", "ţară"],
            ),
            ("Le cœur élève", "coeur eleve", &["cœur", "élève"]),
            ("đak, Øre, þing", "dak ore thing", &["đak", "Øre", "þing"]),
            ("Мій їжак і ґава", "міи іжак гава", &["Мій", "їжак", "ґава"]),
            ("Ђак и ћирилица", "ђак ЋИРИЛИЦА", &["Ђак", "ћирилица"]),
            // Scripts without spaces: any part of the text
            ("明日の数学の宿題", "数学", &["数学"]),
            ("学习中文a级", "中文", &["中文"]),
            ("学习中文a级", "a", &["a"]),
        ] {
            let parts: Vec<String> = parts.iter().map(|part| (*part).to_owned()).collect();
            assert_eq!(found(text, query), Some(parts), "{query} in {text}");
        }
    }

    #[test]
    fn a_long_text_is_marked_like_a_short_one_and_as_fast() {
        let line = "Skalárny súčin dvoch vektorov je číslo; ";
        let long = format!(
            "{}\nMoje šťastie\n{}",
            line.repeat(20_000),
            line.repeat(20_000)
        );
        let conn = indexed(&[&long]);
        // Only the body of a note can be long.
        conn.execute("UPDATE search_docs SET title = 'Názov'", [])
            .unwrap();
        conn.execute("UPDATE search_fts SET title = 'Nazov'", [])
            .unwrap();
        for (query, first) in [
            ("stastie", "šťastie"),
            ("skal sucin", "Skalárny"),
            ("nazov", ""),
        ] {
            let start = std::time::Instant::now();
            let hit = hits(&conn, query, 10).unwrap().pop().unwrap();
            assert!(
                start.elapsed().as_secs() < 5,
                "it took most of a minute before"
            );
            let marked = hit
                .excerpt_matches
                .first()
                .map(|range| &hit.excerpt[range.clone()]);
            assert_eq!(marked.unwrap_or_default(), first);
            assert!(!hit.excerpt.is_empty());
        }
    }

    #[test]
    fn beginnings_of_words() {
        assert_eq!(
            found("Ľudovít Štúr", "ludov"),
            Some(vec!["Ľudovít".to_owned()])
        );
        assert_eq!(
            found("Ľudovít Štúr", "st lu"),
            Some(vec!["Ľudovít".to_owned(), "Štúr".to_owned()])
        );
        assert_eq!(found("Ľudovít Štúr", "dovit"), None);
        assert_eq!(found("Ľudovít Štúr", "ludovit bernolak"), None);
        // One letter is a word, not a beginning.
        assert_eq!(found("Ľudovít Štúr", "l"), None);
        assert_eq!(found("vektor v rovine", "v"), Some(vec!["v".to_owned()]));
    }

    #[test]
    fn hostile_queries_are_only_words() {
        for query in [
            "",
            " ",
            "\"",
            "\"\"",
            "*",
            "(",
            ")",
            "-",
            "^",
            ":",
            "+",
            "'",
            ";",
            "\0",
            "\u{1}\u{2}",
            "{}",
            "…",
            "\u{30C}",
        ] {
            assert_eq!(found("text", query), None, "{query:?}");
        }
        for query in [
            "AND",
            "a OR",
            "NOT x",
            "NEAR(a b)",
            "title:x",
            "-x",
            "x*",
            "\"x",
            "x\" OR \"y",
            "^x",
            "a+b",
            "{title body}: x",
            "'; DROP TABLE entities; --",
            "x\0y",
            "ⅷ",
            "½",
            "😀 x",
            "\u{0903}",
            "\u{1F130}",
            "ᲀ",
        ] {
            found("text", query);
        }
        found("text", &"a ".repeat(100_000));
        found("text", &"a-".repeat(100_000));
        found("text", &"数".repeat(100_000));
        // Operators are ordinary words, and punctuation separates words.
        assert_eq!(
            found("black and white", "AND"),
            Some(vec!["and".to_owned()])
        );
        assert_eq!(found("a+b = c", "a+b"), Some(vec!["a+b".to_owned()]));
        assert_eq!(
            found("say \"hi there\"", "\"hi"),
            Some(vec!["hi".to_owned()])
        );
    }

    #[test]
    fn a_query_looks_for_few_words() {
        let words = |query: &str| {
            let expression = match_terms(query).unwrap().join(" ");
            expression
                .replace(['"', '*'], " ")
                .split_whitespace()
                .count()
        };
        for query in [
            "a ".repeat(200),
            "a-".repeat(200),
            "ab aa abc aba abd ac ad ae af ag ah ai aj".to_owned(),
            "数学".repeat(100),
            "a-b-c d-e-f g-h-i j-k-l".to_owned(),
        ] {
            assert!(words(&query) <= MAX_WORDS, "{query}");
        }
        assert_eq!(words("a a A a"), 1);
        assert_eq!(match_terms("ab  AB cd ab").unwrap(), ["\"ab\"*", "\"cd\"*"]);
    }

    #[test]
    fn control_characters_in_a_text_do_not_move_the_highlight() {
        assert_eq!(
            found("a\u{1}b\u{2}\u{1} šum\nx", "sum"),
            Some(vec!["šum".to_owned()])
        );
    }

    #[test]
    fn excerpt_starts_near_the_first_match() {
        let body = format!("{}šťastie {}", "ľalia ".repeat(200), "kôň ".repeat(200));
        let hit = hits(&indexed(&[&body]), "stastie", 1).unwrap().remove(0);
        assert_eq!(hit.excerpt.chars().count(), 240);
        assert_eq!(&hit.excerpt[hit.excerpt_matches[0].clone()], "šťastie");
        assert!(hit.excerpt.starts_with("ľalia "));

        let long = "ž".repeat(1_000);
        let hit = hits(&indexed(&[&long]), "zz", 1).unwrap().remove(0);
        assert_eq!(hit.excerpt_matches[0], 0..480);
    }
}
