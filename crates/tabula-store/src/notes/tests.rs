// SPDX-License-Identifier: AGPL-3.0-only
use std::fs;
use std::path::Path;

use tabula_core::calendar::Calendar;
use tabula_core::mutations::tasks::{TaskForm, save_task};
use tabula_core::mutations::{EditError, Editing};
use tabula_core::{Id, JsonCodec, LocalDate, SourceNote, Weekday};
use tempfile::TempDir;

use super::pages::{MAX_LEVELS, NewPage, NotebookEdit, PageError, RecordType};
use super::*;
use crate::backup::{Reason, Retention, backups, restore};
use crate::schema::{MIGRATIONS, fingerprint};
use crate::store::{Device, Outcome, Session, Undone};

const NOW: i64 = 1_800_000_000_000;
const DEVICE: Device = Device {
    id: Uuid::from_bytes([1; 16]),
    hlc_node: 7,
};

fn id(n: u8) -> Uuid {
    Uuid::from_random([n; 16])
}

fn page(n: u8, title: &str, parent: Option<u8>) -> NewPage {
    NewPage {
        id: id(n),
        title: title.to_owned(),
        icon: None,
        paper: None,
        subject_id: None,
        parent_page_id: parent.map(id),
        spell_language: "sk".to_owned(),
    }
}

fn op(n: u32, bytes: &[u8]) -> NewOperation {
    let mut random = [9; 16];
    random[..4].copy_from_slice(&n.to_le_bytes());
    NewOperation {
        op_id: Uuid::from_random(random),
        seen: Seen::new(),
        bytes: bytes.to_vec(),
    }
}

fn no_calendar() -> Calendar {
    Calendar::new(|_| 0, Weekday::Monday)
}

struct Book {
    dir: TempDir,
    store: Store,
    session: Session,
}

impl Book {
    /// With the page 1.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path(), DEVICE, NOW).unwrap();
        let session = store.session().unwrap();
        let mut book = Book {
            dir,
            store,
            session,
        };
        book.edit(|edit| edit.create_page(&page(1, "Vektory", None)));
        book
    }

    fn try_edit<T>(
        &mut self,
        change: impl FnOnce(&mut NotebookEdit) -> Result<T, PageError>,
    ) -> Result<(), PageError> {
        let edit = self
            .session
            .edit_notebook(NOW, |edit| change(edit).map(|_| ()))?;
        self.session = self.store.save_notebook(edit, Some("test"), NOW).unwrap();
        Ok(())
    }

    fn edit<T>(&mut self, change: impl FnOnce(&mut NotebookEdit) -> Result<T, PageError>) {
        self.try_edit(change).unwrap();
    }

    fn append(&mut self, page: Uuid, operations: &[NewOperation]) -> Result<Vec<u64>> {
        self.store
            .append_note(page, MAIN, NOTE_ENGINE, operations, NOW)
    }

    fn reader(&self) -> Reader {
        self.store.reader().unwrap()
    }

    fn read(&self, bytes: Bytes) -> StoredNote {
        self.reader().note(id(1), MAIN, bytes).unwrap()
    }

    fn sql(&self, sql: &str) {
        self.store.conn.execute(sql, []).unwrap();
    }

    fn bytes(&self) -> Vec<(Vec<u8>, Vec<u8>)> {
        note_bytes(&self.store.conn)
    }

    fn undo(&mut self) -> Undone {
        let undone = self.store.undo(&self.session, NOW).unwrap().unwrap();
        self.session = undone.session.clone();
        undone
    }

    fn redo(&mut self) -> Undone {
        let undone = self.store.redo(&self.session, NOW).unwrap().unwrap();
        self.session = undone.session.clone();
        undone
    }

    /// The session equals what a new one from the file has.
    fn check(&self) {
        let fresh = self.store.session().unwrap();
        assert_eq!(fresh.notebook(), self.session.notebook());
        assert_eq!(fresh.database(), self.session.database());
    }

    fn reopen(self) -> Self {
        let Book { dir, store, .. } = self;
        drop(store);
        let store = Store::open(dir.path(), DEVICE, NOW).unwrap();
        let session = store.session().unwrap();
        Book {
            dir,
            store,
            session,
        }
    }
}

fn refusal<T: std::fmt::Debug>(result: Result<T>) -> NoteRefusal {
    match result {
        Err(StoreError::Note(refusal)) => refusal,
        other => panic!("{other:?}"),
    }
}

fn seen(list: &[(&str, u64)]) -> Seen {
    list.iter().map(|(d, n)| ((*d).to_owned(), *n)).collect()
}

/// Every byte that notes consist of.
fn note_bytes(conn: &Connection) -> Vec<(Vec<u8>, Vec<u8>)> {
    let query = "SELECT CAST(op_id || part || seen AS BLOB), coalesce(bytes, x'') FROM note_ops
                 UNION ALL SELECT CAST(snapshot_id || part || coverage AS BLOB), bytes FROM note_snapshots
                 ORDER BY 1";
    let mut statement = conn.prepare(query).unwrap();
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    rows.unwrap().map(Result::unwrap).collect()
}

#[test]
fn appended_operations_are_there_after_a_restart() {
    let mut book = Book::new();
    let ops = [op(1, b"one"), op(2, b"two")];
    assert_eq!(book.append(id(1), &ops).unwrap(), [1, 2]);
    // An answer that got lost: the same call again, alone or with more behind it.
    assert_eq!(book.append(id(1), &ops).unwrap(), [1, 2]);
    let more = [ops[1].clone(), op(3, b"three")];
    assert_eq!(book.append(id(1), &more).unwrap(), [2, 3]);
    let note = book.reopen().read(Bytes::ToOpen);
    let bytes: Vec<_> = note.operations.iter().map(|op| op.bytes.clone()).collect();
    let expected = [&b"one"[..], b"two", b"three"].map(|bytes| Some(bytes.to_vec()));
    assert_eq!(bytes, expected);
    assert_eq!(note.gate(NOTE_ENGINE), Gate::Open);
}

#[test]
fn a_batch_is_stored_whole_or_not_at_all() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"one")]).unwrap();
    // The same ID with other content, behind a good operation.
    let batch = [op(2, b"two"), op(1, b"other")];
    assert_eq!(refusal(book.append(id(1), &batch)), NoteRefusal::IdReused);
    assert_eq!(book.read(Bytes::All).operations.len(), 1);

    let half = vec![0; MAX_NOTE_BYTES];
    for batch in [
        (10..).take(MAX_BATCH + 1).map(|n| op(n, b"x")).collect(),
        vec![op(2, b"")],
        vec![op(2, &vec![0; MAX_NOTE_BYTES + 1])],
        vec![op(2, &half), op(3, &half), op(4, b"x")],
    ] {
        assert_eq!(refusal(book.append(id(1), &batch)), NoteRefusal::TooLarge);
    }
    assert_eq!(book.append(id(1), &[op(2, &half)]).unwrap(), [2]);
}

#[test]
fn only_a_live_note_takes_operations() {
    let mut book = Book::new();
    let edit = [op(1, b"x")];
    assert_eq!(refusal(book.append(id(9), &edit)), NoteRefusal::PageMissing);
    book.edit(|edit| edit.delete_page(id(1)));
    assert_eq!(refusal(book.append(id(1), &edit)), NoteRefusal::PageDeleted);
    book.edit(|edit| edit.restore_page(id(1)));
    book.append(id(1), &edit).unwrap();
    book.sql("UPDATE entities SET payload = json_set(payload, '$.kind', 'hologram')");
    assert_eq!(refusal(book.append(id(1), &edit)), NoteRefusal::NotANote);
}

#[test]
fn a_note_that_this_app_cannot_read_whole_is_not_written_to() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"x")]).unwrap();
    for (change, expected) in [
        ("block_schema = 2", NoteRefusal::Newer),
        ("block_schema = 1, engine_format = 2", NoteRefusal::Newer),
        (
            "engine_format = 1, engine = 'yjs-doc'",
            NoteRefusal::NotANote,
        ),
        (
            "engine = 'yjs-note', checked_at_ms = NULL",
            NoteRefusal::Unchecked,
        ),
        (
            "checked_at_ms = 1, quarantine_reason = 'x', quarantined_at_ms = 1",
            NoteRefusal::Quarantined,
        ),
    ] {
        book.sql(&format!("UPDATE note_ops SET {change}"));
        let before = book.bytes();
        assert_eq!(refusal(book.append(id(1), &[op(2, b"y")])), expected);
        let covers = seen(&[(&DEVICE.id.to_string(), 1)]);
        let snapshot = book
            .store
            .put_note_snapshot(id(1), MAIN, NOTE_ENGINE, &covers, b"s", NOW);
        assert_eq!(refusal(snapshot), expected);
        assert_eq!(book.bytes(), before);
        // The retry of an answer that got lost is answered all the same.
        assert_eq!(book.append(id(1), &[op(1, b"x")]).unwrap(), [1]);
    }
}

#[test]
fn what_was_seen_must_be_in_the_note() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"x")]).unwrap();
    book.sql("UPDATE note_ops SET device_id = 'OTHER'");
    let with = |list: &[(&str, u64)]| NewOperation {
        seen: seen(list),
        ..op(2, b"y")
    };
    let own = DEVICE.id.to_string();
    for bad in [("OTHER", 2), ("NOBODY", 1), (&*own, 1), ("OTHER", 0)] {
        assert_eq!(
            refusal(book.append(id(1), &[with(&[bad])])),
            NoteRefusal::BadSeen
        );
    }
    let saw = with(&[("OTHER", 1)]);
    assert_eq!(book.append(id(1), &[saw]).unwrap(), [1]);
    let note = book.read(Bytes::None);
    let listed: Vec<_> = note.listed_by(&own).cloned().collect();
    assert_eq!(listed, [seen(&[("OTHER", 1)])]);
}

#[test]
fn the_newest_two_snapshots_stay_and_a_damaged_one_is_passed_over() {
    let mut book = Book::new();
    let device = DEVICE.id.to_string();
    for n in 1..=4_u8 {
        book.append(id(1), &[op(n.into(), &[n])]).unwrap();
        // Twice the same is one.
        for _ in 0..2 {
            let covers = seen(&[(&device, n.into())]);
            let at = NOW + i64::from(n);
            book.store
                .put_note_snapshot(id(1), MAIN, NOTE_ENGINE, &covers, &[100 + n], at)
                .unwrap();
        }
    }
    let covers = seen(&[(&device, 5)]);
    let ahead = book
        .store
        .put_note_snapshot(id(1), MAIN, NOTE_ENGINE, &covers, b"s", NOW);
    assert_eq!(refusal(ahead), NoteRefusal::BadSeen);

    let note = book.read(Bytes::ToOpen);
    let kept = note.snapshots.iter();
    let kept: Vec<_> = kept
        .map(|item| (item.coverage[&device], item.bytes.len()))
        .collect();
    assert_eq!(kept, [(4, 1), (3, 0)]);
    // Pruning is off: every operation is kept, and only those that are not covered are read.
    assert_eq!(note.operations.len(), 4);
    assert!(note.operations.iter().all(|op| op.bytes.is_none()));

    book.sql("UPDATE note_snapshots SET bytes = x'00' WHERE rowid = (SELECT max(rowid) FROM note_snapshots)");
    let note = book.read(Bytes::ToOpen);
    assert_eq!(note.snapshots[0].coverage[&device], 3);
    assert_eq!(note.operations[3].bytes.as_deref(), Some(&[4][..]));
}

#[test]
fn an_old_snapshot_stays_while_it_alone_covers_something() {
    let mut book = Book::new();
    let device = DEVICE.id.to_string();
    let ops = [op(1, b"1"), op(2, b"2"), op(3, b"3")];
    book.append(id(1), &ops).unwrap();
    // As if this content had come only with a snapshot of another device.
    book.sql(&format!(
        "INSERT INTO note_snapshots (snapshot_id, page_id, part, coverage, engine, engine_format, block_schema,
                                     bytes, sha256, created_at_ms, checked_at_ms)
         VALUES ('old', '{}', '', '{{\"GONE\":2}}', 'yjs-note', 1, 1, x'01', x'01', 1, 1)",
        id(1)
    ));
    for n in 1..=3 {
        let covers = seen(&[(&device, n)]);
        let at = NOW + n as i64;
        book.store
            .put_note_snapshot(id(1), MAIN, NOTE_ENGINE, &covers, b"s", at)
            .unwrap();
    }
    let kept = book.read(Bytes::None).snapshots;
    assert_eq!(kept.len(), 3);
    assert_eq!(kept[2].coverage, seen(&[("GONE", 2)]));
}

#[test]
fn a_damaged_operation_is_not_given_out_but_stays() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"one"), op(2, b"two")]).unwrap();
    book.sql("UPDATE note_ops SET bytes = x'00' WHERE device_seq = 1");
    let note = book.read(Bytes::ToOpen);
    let states = note.operations.iter();
    let states: Vec<_> = states.map(|op| (op.state, op.bytes.is_some())).collect();
    assert_eq!(
        states,
        [
            (OperationState::Quarantined, false),
            (OperationState::Good, true)
        ]
    );
    let arrival = note.operations[0].arrival;
    book.store
        .quarantine_operation(arrival, "hash", NOW)
        .unwrap();
    let raw = book.reader().raw_operation(arrival).unwrap();
    assert_eq!(raw.as_deref(), Some(&[0][..]));
}

#[test]
fn parts_that_nobody_knows_are_kept_and_go_with_the_page() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"text")]).unwrap();
    let ink = format!("ink:{}", id(3));
    let pdf = format!("pdf:{}:17", id(4));
    // The same device and number in other parts, with an engine of the future.
    for part in [&*ink, &pdf, "hologram"] {
        assert!(is_part_name(part));
        book.sql(&format!(
            "INSERT INTO note_ops (op_id, page_id, part, device_id, device_seq, engine, engine_format,
                                   block_schema, bytes, sha256, stored_at_ms)
             VALUES ('{part}', '{}', '{part}', '{}', 1, 'yjs-ink', 9, 9, x'FF', x'00', 1)",
            id(1),
            DEVICE.id
        ));
    }
    // They do not close the text of the note.
    assert_eq!(book.append(id(1), &[op(2, b"more")]).unwrap(), [2]);
    let all = book.bytes();
    assert_eq!(all.len(), 5);
    let backup = book.store.backup(Reason::Manual, NOW).unwrap();
    assert_eq!(note_bytes(&Connection::open(&backup.path).unwrap()), all);
    let closed = book.reader().note(id(1), &pdf, Bytes::All).unwrap();
    assert_eq!(closed.gate(NOTE_ENGINE), Gate::Foreign);
    assert_eq!(closed.operations[0].state, OperationState::Unchecked);
    assert_eq!(closed.operations[0].bytes, None);

    book.edit(|edit| edit.delete_page(id(1)));
    let (session, gone) = book.store.purge_page(&book.session, id(1), NOW).unwrap();
    book.session = session;
    assert_eq!(gone, [(RecordType::Page, id(1))]);
    assert_eq!(book.bytes(), []);
    book.check();
    for name in ["a b", "ž", &"x".repeat(65)] {
        assert!(!is_part_name(name));
    }
}

#[test]
fn writing_into_a_note_does_not_make_a_planner_session_old() {
    let mut book = Book::new();
    let session = book.session.clone();
    book.append(id(1), &[op(1, b"x")]).unwrap();
    let star = session.edit_notebook(NOW, |edit| edit.star_page(id(1), true));
    book.store
        .save_notebook(star.unwrap(), Some("test"), NOW)
        .unwrap();
    // But another write of records does.
    let late = session.edit_notebook(NOW, |edit| edit.rename_page(id(1), "x"));
    let late = book.store.save_notebook(late.unwrap(), Some("test"), NOW);
    assert!(matches!(late, Err(StoreError::Changed)));
}

#[test]
fn pages_are_created_moved_and_listed() {
    let mut book = Book::new();
    book.edit(|edit| {
        edit.create_page(&page(2, "Druhá", None))?;
        edit.create_page(&page(3, "Tretia", None))?;
        edit.create_page(&page(4, "Pod druhou", Some(2)))?;
        edit.create_page(&page(5, "Pod štvrtou", Some(4)))
    });
    let titles = |book: &Book, parent: Option<u8>| -> Vec<String> {
        let children = book.session.notebook().children(parent.map(id), None);
        children.iter().map(|page| page.title.clone()).collect()
    };
    assert_eq!(titles(&book, None), ["Vektory", "Druhá", "Tretia"]);
    book.edit(|edit| edit.move_page(id(3), None, None, Some(id(1))));
    assert_eq!(titles(&book, None), ["Tretia", "Vektory", "Druhá"]);
    book.edit(|edit| edit.move_page(id(1), None, Some(id(2)), Some(id(4))));
    assert_eq!(titles(&book, Some(2)), ["Vektory", "Pod druhou"]);
    for (moved, parent, subject, error) in [
        (2, Some(5), None, PageError::Circle),
        (2, Some(2), None, PageError::Circle),
        (2, Some(9), None, PageError::ParentNotFound),
        (2, None, Some(9), PageError::SubjectNotFound),
        (9, None, None, PageError::NotFound),
    ] {
        let (parent, subject) = (parent.map(id), subject.map(id));
        let result = book.try_edit(|edit| edit.move_page(id(moved), subject, parent, None));
        assert_eq!(result, Err(error));
    }
    let outline = book.session.notebook().outline(|_| true);
    let outline: Vec<_> = outline
        .iter()
        .map(|(level, page)| (*level, &*page.title))
        .collect();
    assert_eq!(
        outline,
        [
            (0, "Tretia"),
            (0, "Druhá"),
            (1, "Vektory"),
            (1, "Pod druhou"),
            (2, "Pod štvrtou")
        ]
    );
    // Two devices each moved one page below the other: after the merge both are at the top.
    let circle = |a, b| {
        let set = format!("json_set(payload, '$.parentPageID', '{}')", id(b));
        let sql = format!("UPDATE entities SET payload = {set} WHERE id = '{}'", id(a));
        book.store.conn.execute(&sql, []).unwrap();
    };
    circle(1, 3);
    circle(3, 1);
    let circled = book.store.session().unwrap();
    let circled = circled
        .notebook()
        .outline(|page| page.parent_page_id.is_some());
    assert_eq!(circled.len(), 2);
    book.sql(&format!(
        "UPDATE entities SET payload = json_remove(payload, '$.parentPageID') WHERE id = '{}'",
        id(3)
    ));
    book.sql(&format!(
        "UPDATE entities SET payload = json_set(payload, '$.parentPageID', '{}') WHERE id = '{}'",
        id(2),
        id(1)
    ));
    // A chain of all levels: 10 at the top, 41 at the bottom. Page 2 has two levels below it.
    let deep = book.try_edit(|edit| {
        for n in 10..10 + MAX_LEVELS as u8 {
            edit.create_page(&page(n, "x", (n > 10).then(|| n - 1)))?;
        }
        let more = edit.create_page(&page(99, "x", Some(41)));
        assert_eq!(more, Err(PageError::TooDeep));
        edit.move_page(id(2), None, Some(id(39)), None)
    });
    assert_eq!(deep, Err(PageError::TooDeep));
    book.check();
    let database = book.store.load().unwrap();
    let Some(Json::Array(pages)) = database.extra.get("pages") else {
        panic!("no pages")
    };
    assert_eq!(pages.len(), 5);
    assert_eq!(pages[0].get("spellLanguage"), Some(&Json::from("sk")));
}

#[test]
fn page_fields_are_checked_and_unknown_ones_kept() {
    let mut book = Book::new();
    let long = "x".repeat(pages::MAX_TITLE + 1);
    let refused = [
        (
            book.try_edit(|edit| edit.rename_page(id(1), &long)),
            PageError::TextTooLong,
        ),
        (
            book.try_edit(|edit| edit.decorate_page(id(1), None, Some("neon"))),
            PageError::UnknownPaper,
        ),
        (
            book.try_edit(|edit| edit.set_page_languages(id(1), "xx", None)),
            PageError::UnknownLanguage,
        ),
        (
            book.try_edit(|edit| edit.set_page_languages(id(1), "sk", Some("none"))),
            PageError::UnknownLanguage,
        ),
    ];
    for (result, error) in refused {
        assert_eq!(result, Err(error));
    }
    book.sql(
        "UPDATE entities SET payload =
             replace(payload, '\"kind\":', '\"paper\":\"neon\",\"later\":[1],\"kind\":')",
    );
    let mut book = book.reopen();
    book.edit(|edit| {
        edit.decorate_page(id(1), Some("📐"), Some("neon"))?;
        edit.set_page_languages(id(1), "sk", Some("sk"))?;
        edit.star_page(id(1), true)
    });
    let page = book.session.notebook().page(id(1)).unwrap();
    assert_eq!(page.icon.as_deref(), Some("📐"));
    assert_eq!(page.paper.as_deref(), Some("neon"));
    assert_eq!(page.spell_language_2, None);
    assert!(page.is_favourite && page.last_edited_at.is_none());
    let document = book.store.load().unwrap().to_json().to_canonical();
    assert!(document.contains("\"later\":[1]"));
}

#[test]
fn deleting_takes_the_subpages_and_restoring_brings_back_only_them() {
    let mut book = Book::new();
    book.edit(|edit| {
        edit.create_page(&page(2, "x", Some(1)))?;
        edit.create_page(&page(3, "x", Some(2)))?;
        edit.create_page(&page(4, "x", Some(1)))
    });
    book.edit(|edit| edit.delete_page(id(4)));
    book.edit(|edit| edit.delete_page(id(1)));
    let trash = |book: &Book| -> BTreeSet<Uuid> {
        let pages = book.session.notebook().deleted_pages();
        pages.map(|page| page.id).collect()
    };
    assert_eq!(trash(&book), [id(1), id(4)].into());
    assert_eq!(book.session.notebook().pages().count(), 0);
    book.edit(|edit| edit.restore_page(id(1)));
    assert_eq!(trash(&book), [id(4)].into());
    let nested = book.session.notebook().children(Some(id(2)), None);
    assert_eq!(nested[0].id, id(3));
    // A subpage alone is shown at the top while its parent is away.
    book.edit(|edit| edit.delete_page(id(1)));
    book.edit(|edit| edit.restore_page(id(3)));
    let top = book.session.notebook().children(None, None);
    let top: Vec<_> = top.iter().map(|page| page.id).collect();
    assert_eq!(top, [id(3)]);
    let live = book.try_edit(|edit| edit.restore_page(id(3)));
    assert_eq!(live, Err(PageError::NotDeleted));
    let gone = book.try_edit(|edit| edit.rename_page(id(1), "x"));
    assert_eq!(gone, Err(PageError::Deleted));
    book.check();
}

#[test]
fn page_edits_are_undone_and_repeated_in_turn_with_planner_edits() {
    let mut book = Book::new();
    book.edit(|edit| edit.rename_page(id(1), "Nový názov"));
    let sunday =
        |edit: &mut Editing| edit.settings(|all| all.week_start_override = Some(Weekday::Sunday));
    let calendar = no_calendar();
    let edit = book.session.edit::<EditError>(&calendar, NOW, sunday);
    book.session = book.store.save_edit(edit.unwrap(), "week", NOW).unwrap();
    book.edit(|edit| edit.star_page(id(1), true));
    // Not a change that the student sees: the journal stays as it is.
    let touch = book
        .session
        .edit_notebook(NOW, |edit| edit.touch_page(id(1)));
    book.session = book.store.save_notebook(touch.unwrap(), None, NOW).unwrap();

    let now = |book: &Book| book.session.notebook().page(id(1)).unwrap().clone();
    assert_eq!(book.undo().changed, [(RecordType::Page, id(1))]);
    assert!(!now(&book).is_favourite);
    assert_eq!(book.undo().label, "week");
    let mut book = book.reopen();
    book.undo();
    assert_eq!(now(&book).title, "Vektory");
    book.undo();
    assert!(now(&book).is_deleted, "to Recently deleted");
    for _ in 0..4 {
        assert_eq!(book.redo().outcome, Outcome::Done);
    }
    assert_eq!(now(&book).title, "Nový názov");
    assert!(now(&book).is_favourite && now(&book).last_edited_at.is_some());
    book.check();
    // Deleted since: the undo of an older edit leaves it alone and says so.
    let delete = book
        .session
        .edit_notebook(NOW, |edit| edit.delete_page(id(1)));
    book.session = book
        .store
        .save_notebook(delete.unwrap(), None, NOW)
        .unwrap();
    let undone = book.undo();
    assert_eq!(undone.outcome, Outcome::NothingLeft);
    assert_eq!(undone.skipped_pages, [(RecordType::Page, id(1))]);
}

#[test]
fn a_removed_word_is_empty_and_comes_back_as_the_same_record() {
    let mut book = Book::new();
    book.edit(|edit| edit.add_word(" fyzika\u{301}rka ", "sk"));
    let word = book.session.notebook().words()[0].clone();
    assert_eq!(word.word, "fyzikárka");
    book.edit(|edit| edit.remove_word(word.id));
    assert!(book.session.notebook().words().is_empty());
    let stored = "SELECT payload FROM entities WHERE type = 'dictionaryWord'";
    let stored = book.store.conn.query_row(stored, [], |row| row.get(0));
    let stored: String = stored.unwrap();
    assert!(stored.contains("\"word\":\"\"") && !stored.contains("fyzik"));
    book.edit(|edit| edit.add_word("fyzikárka", "sk"));
    assert_eq!(book.session.notebook().words()[0].id, word.id);
    let none = book.try_edit(|edit| edit.add_word("x", "none"));
    assert_eq!(none, Err(PageError::UnknownLanguage));
    book.check();
}

fn recovered(text: &str) -> RecoveredText {
    RecoveredText {
        kind: "paragraph".to_owned(),
        text: text.to_owned(),
        context: text.to_owned(),
        attributes: "{}".to_owned(),
        is_incomplete: false,
    }
}

#[test]
fn a_purged_page_leaves_no_text_and_does_not_come_back() {
    let mut book = Book::new();
    let marks = ["tajomstvo", "obsahpoznamky", "stratenytext"];
    book.edit(|edit| edit.rename_page(id(1), marks[0]));
    book.append(id(1), &[op(1, marks[1].as_bytes())]).unwrap();
    let stale = book.reader().stale_notes(9).unwrap();
    book.store.put_note_text(&stale[0], marks[1], &[]).unwrap();
    let lost = [recovered(marks[2])];
    book.store.offer_recovered(id(1), MAIN, &lost, NOW).unwrap();
    let export = book.store.load().unwrap();
    let live = book.store.purge_page(&book.session, id(1), NOW);
    assert!(matches!(live, Err(StoreError::Page(PageError::NotDeleted))));
    book.edit(|edit| edit.delete_page(id(1)));
    let (session, _) = book.store.purge_page(&book.session, id(1), NOW).unwrap();
    book.session = session;

    let mut all = Vec::new();
    for name in ["tabula.db", "tabula.db-wal"] {
        all.extend(fs::read(book.dir.path().join(name)).unwrap_or_default());
    }
    all.make_ascii_lowercase();
    for mark in marks {
        let is_there = all.windows(mark.len()).any(|part| part == mark.as_bytes());
        assert!(!is_there, "{mark}");
    }
    assert_eq!(book.store.undo_labels().unwrap(), (None, None));
    // Neither an old export nor anything else brings it back.
    book.store.import(&export, NOW).unwrap();
    book.session = book.store.session().unwrap();
    assert!(book.session.notebook().page(id(1)).is_none());
    let again = book.session.edit_notebook(NOW, |edit| {
        edit.create_page(&page(1, "x", None)).map(|_| ())
    });
    let again = book.store.save_notebook(again.unwrap(), None, NOW);
    assert_eq!(refusal(again), NoteRefusal::PageMissing);
    let append = book.append(id(1), &[op(1, b"x")]);
    assert_eq!(refusal(append), NoteRefusal::PageMissing);
}

#[test]
fn the_trash_is_emptied_after_thirty_days_and_a_backup() {
    let mut book = Book::new();
    book.edit(|edit| edit.delete_page(id(1)));
    let mut at = NOW;
    let mut due = |book: &mut Book, days: i64, backup: i64| {
        at += days * DAY_MS;
        book.store.expired_pages(backup, at).unwrap()
    };
    let later = NOW + 60_000;
    assert_eq!(due(&mut book, 0, later), []);
    // A clock that jumps years ahead counts for two weeks at most.
    assert_eq!(due(&mut book, 3_000, later), []);
    assert_eq!(due(&mut book, 14, later), []);
    assert_eq!(due(&mut book, 14, NOW - 1), [], "no backup since");
    assert_eq!(due(&mut book, 0, later), [id(1)]);
    // Restored and deleted again: from the beginning.
    book.edit(|edit| edit.restore_page(id(1)));
    assert_eq!(due(&mut book, 0, later), []);
    book.edit(|edit| edit.delete_page(id(1)));
    assert_eq!(due(&mut book, 0, later), []);
}

#[test]
fn recovered_text_is_offered_once() {
    let mut book = Book::new();
    let found = [recovered("a"), recovered("b")];
    book.store
        .offer_recovered(id(1), MAIN, &found, NOW)
        .unwrap();
    let mut book = book.reopen();
    let first = book.reader().recovered(id(1)).unwrap();
    let texts: Vec<_> = first.iter().map(|item| item.text.clone()).collect();
    assert_eq!(texts, found);
    let number = first[0].number;
    assert!(!book.store.settle_recovered(id(2), number, true).unwrap());
    assert!(book.store.settle_recovered(id(1), number, true).unwrap());
    assert!(!book.store.settle_recovered(id(1), number, false).unwrap());
    // Found again at the next start: only what is still open is on offer.
    book.store
        .offer_recovered(id(1), MAIN, &found, NOW)
        .unwrap();
    assert_eq!(book.reader().recovered(id(1)).unwrap().len(), 1);
}

#[test]
fn the_search_finds_notes_and_its_rebuild_leaves_their_bytes_alone() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"one"), op(2, b"two")]).unwrap();
    let covers = seen(&[(&DEVICE.id.to_string(), 2)]);
    book.store
        .put_note_snapshot(id(1), MAIN, NOTE_ENGINE, &covers, b"snapshot", NOW)
        .unwrap();
    let stale = |book: &Book| book.reader().stale_notes(9).unwrap();
    let count = |book: &Book, query: &str| {
        let hits = book.store.search(query, 5).unwrap().hits;
        assert!(hits.iter().all(|hit| hit.kind == "page"));
        hits.len()
    };
    assert_eq!(count(&book, "vektory"), 1);
    assert!(!book.store.search_is_complete().unwrap());
    let old = stale(&book);
    book.append(id(1), &[op(3, b"three")]).unwrap();
    // Made from an older state: it is found, but still waits.
    book.store
        .put_note_text(&old[0], "Šťastný skalárny súčin", &[])
        .unwrap();
    assert_eq!(count(&book, "stastny sucin"), 1);
    let new = stale(&book);
    assert_eq!(new.len(), 1);
    book.store
        .put_note_text(&new[0], "vektorový súčin", &[])
        .unwrap();
    assert!(stale(&book).is_empty() && book.store.search_is_complete().unwrap());
    assert_eq!(count(&book, "skalarny"), 0);
    // A new title keeps the text.
    book.edit(|edit| edit.rename_page(id(1), "Matika"));
    assert_eq!(count(&book, "vektorovy"), 1);

    let state = |book: &Book| {
        let print = fingerprint(&book.store.conn, MIGRATIONS.len()).unwrap();
        (book.bytes(), print)
    };
    let before = state(&book);
    book.store.rebuild_search().unwrap();
    while !book.store.catch_up_search().unwrap() {}
    assert_eq!((count(&book, "matika"), count(&book, "vektorovy")), (1, 0));
    let again = stale(&book);
    book.store
        .put_note_text(&again[0], "vektorový súčin", &[])
        .unwrap();
    assert_eq!(count(&book, "vektorovy"), 1);
    assert!(book.store.search_is_complete().unwrap());
    assert_eq!(before, state(&book));
    // Out of the search while deleted, and back with its text.
    book.edit(|edit| edit.delete_page(id(1)));
    assert_eq!(count(&book, "matika"), 0);
    book.edit(|edit| edit.restore_page(id(1)));
    assert_eq!((count(&book, "matika"), stale(&book).len()), (1, 1));
}

#[test]
fn notes_of_a_restored_file_are_kept_but_not_given_out() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"text")]).unwrap();
    let covers = seen(&[(&DEVICE.id.to_string(), 1)]);
    book.store
        .put_note_snapshot(id(1), MAIN, NOTE_ENGINE, &covers, b"snapshot", NOW)
        .unwrap();
    let stale = book.reader().stale_notes(9).unwrap();
    book.store.put_note_text(&stale[0], "obsah", &[]).unwrap();
    assert_eq!(book.store.search("obsah", 5).unwrap().hits.len(), 1);
    let arrival = book.read(Bytes::None).operations[0].arrival;
    let backup = book.store.backup(Reason::Manual, NOW).unwrap();
    let Book { dir, store, .. } = book;
    drop(store);
    let elsewhere = tempfile::tempdir().unwrap();
    let foreign = elsewhere.path().join("got-by-mail.db");
    fs::copy(&backup.path, &foreign).unwrap();
    let new = Device {
        id: id(77),
        hlc_node: 8,
    };
    // Also a backup of this profile itself (DATA_MODEL §6.1).
    for from in [&backup.path, &foreign] {
        let mut store = restore(dir.path(), from, new, NOW).unwrap();
        let reader = store.reader().unwrap();
        let note = reader.note(id(1), MAIN, Bytes::ToOpen).unwrap();
        let operation = &note.operations[0];
        assert_eq!(operation.bytes, None);
        assert_eq!(operation.state, OperationState::Unchecked);
        assert!(note.snapshots.is_empty() && note.unchecked.len() == 1);
        assert_eq!(reader.raw_operation(arrival).unwrap().unwrap(), b"text");
        // The records are there, and the search has no text that nobody has checked.
        while !store.catch_up_search().unwrap() {}
        assert_eq!(store.search("vektory", 5).unwrap().hits.len(), 1);
        assert!(store.search("obsah", 5).unwrap().hits.is_empty());
        let late = store.append_note(id(1), MAIN, NOTE_ENGINE, &[op(2, b"b")], NOW);
        assert_eq!(refusal(late), NoteRefusal::Unchecked);
        // Unchecked comes before damaged: whoever looks for text in damaged operations must not get this one.
        store.quarantine_operation(arrival, "x", NOW).unwrap();
        let note = reader.note(id(1), MAIN, Bytes::All).unwrap();
        assert_eq!(note.operations[0].state, OperationState::Unchecked);
    }
}

#[test]
fn the_daily_backup_is_taken_beside_the_writer() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"before")]).unwrap();
    let reader = book.reader();
    let taken = std::thread::scope(|scope| {
        let reader = book.reader();
        let backup = scope.spawn(move || reader.daily_backup(&Retention::default(), NOW));
        for n in 2..200 {
            book.append(id(1), &[op(n, b"meanwhile")]).unwrap();
        }
        backup.join().unwrap()
    });
    let (backup, index_is_damaged) = taken.unwrap().unwrap();
    assert!(!index_is_damaged);
    assert!(!note_bytes(&Connection::open(&backup.path).unwrap()).is_empty());
    let again = reader.daily_backup(&Retention::default(), NOW).unwrap();
    assert!(again.is_none());
    assert_eq!(backups(book.dir.path()).unwrap().len(), 1);
}

#[test]
fn a_task_and_its_block_are_stored_together() {
    let mut book = Book::new();
    book.edit(|edit| edit.create_page(&page(2, "Matice", None)));
    let calendar = no_calendar();
    let session = book.session.clone();
    let task_from = |page: Uuid| {
        let form = TaskForm {
            title: "Príklad 4".to_owned(),
            source_note: Some(SourceNote {
                page_id: Id::new(page),
                block_id: id(51).to_string(),
            }),
            ..TaskForm::new(None, false, LocalDate::new(2027, 1, 14).unwrap())
        };
        let edit = session.edit::<EditError>(&calendar, NOW, |edit| {
            save_task(edit, Id::new(id(50)), None, &form)
        });
        edit.unwrap()
    };
    let block = |page| {
        Some(NoteBlock {
            page,
            operation: op(1, b"block"),
        })
    };
    let failed = book
        .store
        .create_linked_task(task_from(id(9)), block(id(9)), "task", NOW);
    assert_eq!(refusal(failed), NoteRefusal::PageMissing);
    // The task would lead to another page than the one with its block.
    let failed = book
        .store
        .create_linked_task(task_from(id(2)), block(id(1)), "task", NOW);
    assert!(matches!(failed, Err(StoreError::NotALinkedTask)));
    assert!(book.read(Bytes::All).is_empty());
    assert!(book.store.load().unwrap().tasks.is_empty(), "neither");
    let stored = book
        .store
        .create_linked_task(task_from(id(1)), block(id(1)), "task", NOW);
    let session = stored.unwrap();
    assert_eq!(session.database().tasks.len(), 1);
    assert_eq!(book.read(Bytes::All).operations.len(), 1);
    let has = |bytes: &[u8]| {
        let reader = book.store.reader().unwrap();
        reader.has_operation(id(1), &op(1, bytes)).unwrap()
    };
    assert!(has(b"block") && !has(b"other"));
    // One block, one task: the operation does not make a second one.
    let form = TaskForm {
        source_note: session.database().tasks[0].source_note.clone(),
        title: "Príklad 5".to_owned(),
        ..TaskForm::new(None, false, LocalDate::new(2027, 1, 14).unwrap())
    };
    let second = session.edit::<EditError>(&calendar, NOW, |edit| {
        save_task(edit, Id::new(id(52)), None, &form)
    });
    let second = book
        .store
        .create_linked_task(second.unwrap(), block(id(1)), "task", NOW);
    assert_eq!(refusal(second), NoteRefusal::IdReused);
    assert_eq!(book.store.load().unwrap().tasks.len(), 1);
}

/// The boundary of the notes: which source lines may write their tables.
#[test]
fn only_these_places_write_notes() {
    let mut writers = Vec::new();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for path in [folder.clone(), folder.join("notes")] {
        for entry in fs::read_dir(path).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|end| end != "rs") || path.ends_with("notes/tests.rs") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            let text = text.split("#[cfg(test)]").next().unwrap();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let mut count = |what: &str| {
                let count = text.matches(what).count();
                writers.extend((count > 0).then(|| format!("{name}: {what} {count}")));
            };
            for table in [
                "note_ops",
                "note_snapshots",
                "recovered_texts",
                "purged_pages",
            ] {
                for verb in ["INTO ", "UPDATE ", "DELETE FROM "] {
                    count(&format!("{verb}{table}"));
                }
            }
            for call in [
                " append(",
                "notes::purge(",
                "notes::append_block(",
                ".write_notes(",
                "fn write_notes",
            ] {
                count(call);
            }
        }
    }
    writers.sort();
    // Before you change this list: does the new place hold the lock, and is it in one transaction with everything that
    // belongs to it?
    assert_eq!(
        writers,
        [
            "mod.rs:  append( 3", // the function, `append_note` and `append_block`
            "mod.rs: .write_notes( 7",
            "mod.rs: DELETE FROM note_snapshots 1",
            "mod.rs: INTO note_ops 1",
            "mod.rs: INTO note_snapshots 1",
            "mod.rs: INTO purged_pages 1",
            "mod.rs: INTO recovered_texts 1",
            "mod.rs: UPDATE note_ops 3",
            "mod.rs: UPDATE note_snapshots 1",
            "mod.rs: UPDATE recovered_texts 1",
            "mod.rs: fn write_notes 1",
            "store.rs: notes::append_block( 1",
            "store.rs: notes::purge( 1",
        ]
    );
}

/// Review 2026-12-31. The new device begins its own numbers.
#[test]
fn a_restored_backup_has_every_byte_of_the_notes_and_takes_new_edits() {
    let mut book = Book::new();
    for n in 1..50u32 {
        book.append(id(1), &[op(n, &vec![n as u8; 300])]).unwrap();
    }
    let cov = seen(&[(&DEVICE.id.to_string(), 49)]);
    book.store
        .put_note_snapshot(id(1), MAIN, NOTE_ENGINE, &cov, b"snap", NOW)
        .unwrap();
    let before = fingerprint(&book.store.conn, MIGRATIONS.len()).unwrap();
    let file = book.store.backup(Reason::Manual, NOW).unwrap();
    book.append(id(1), &[op(60, b"later")]).unwrap();
    let Book { dir, store, .. } = book;
    drop(store);
    let other = Device {
        id: Uuid::from_bytes([2; 16]),
        hlc_node: 8,
    };
    let store = restore(dir.path(), &file.path, other, NOW).unwrap();
    // As the helper of ADR-0003 will do it: nothing but the marks is missing.
    for table in ["note_ops", "note_snapshots"] {
        let marked = format!("UPDATE {table} SET checked_at_ms = ?1 WHERE checked_at_ms IS NULL");
        assert!(store.conn.execute(&marked, [NOW]).unwrap() > 0);
    }
    assert_eq!(fingerprint(&store.conn, MIGRATIONS.len()).unwrap(), before);
    let mut book = Book {
        session: store.session().unwrap(),
        dir,
        store,
    };
    assert_eq!(book.append(id(1), &[op(61, b"new")]).unwrap(), [1]);
}

/// Review 2026-12-31, T1: the thirty days begin with the last deletion, also when nobody looked in between.
#[test]
fn a_page_deleted_again_the_same_day_gets_its_thirty_days_again() {
    let mut book = Book::new();
    book.edit(|edit| edit.delete_page(id(1)));
    let day = |n: i64| NOW + n * DAY_MS;
    for n in 0..=29 {
        assert_eq!(book.store.expired_pages(day(n), day(n)).unwrap(), []);
    }
    // Day 29: brought back and deleted again before the next look.
    book.edit(|edit| edit.restore_page(id(1)));
    book.edit(|edit| edit.delete_page(id(1)));
    let gone = book.store.expired_pages(day(31), day(31)).unwrap();
    assert_eq!(gone, [], "purged two days after it was deleted");
    // The same with undo and redo of the deletion, and thirty days after the last look at it goes.
    assert_eq!(book.store.expired_pages(day(59), day(59)).unwrap(), []);
    book.undo();
    book.redo();
    assert_eq!(book.store.expired_pages(day(62), day(62)).unwrap(), []);
    assert_eq!(book.store.expired_pages(day(76), day(76)).unwrap(), []);
    assert_eq!(book.store.expired_pages(day(90), day(90)).unwrap(), []);
    assert_eq!(book.store.expired_pages(day(92), day(92)).unwrap(), [id(1)]);
}

/// Review 2026-12-31, T2: whoever puts an old backup back to rescue a page from its trash must find it there.
#[test]
fn the_trash_of_a_restored_backup_is_not_emptied_at_once() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"text")]).unwrap();
    book.edit(|edit| edit.delete_page(id(1)));
    let day = |n: i64| NOW + n * DAY_MS;
    assert_eq!(book.store.expired_pages(day(0), day(0)).unwrap(), []);
    let backup = book.store.backup(Reason::Manual, day(1)).unwrap();
    for n in 1..=40 {
        book.store.expired_pages(0, day(n)).unwrap();
    }
    let Book { dir, store, .. } = book;
    drop(store);
    let other = Device {
        id: id(77),
        hlc_node: 8,
    };
    let mut store = restore(dir.path(), &backup.path, other, day(40)).unwrap();
    // As the checking helper will do; an unchecked note is never purged at all (KI-41, the test T13 below).
    let checked = "UPDATE note_ops SET checked_at_ms = 1";
    store.conn.execute(checked, []).unwrap();
    let gone = store.expired_pages(day(40), day(40)).unwrap();
    assert_eq!(gone, [], "purged at the first look after the restore");
    for n in [54, 68, 69] {
        assert_eq!(store.expired_pages(day(n), day(n)).unwrap(), [], "{n}");
    }
    assert_eq!(store.expired_pages(day(70), day(70)).unwrap(), [id(1)]);
}

/// Review 2026-12-31, T3: a word leaves no text in its tombstone, whichever way it is removed (DATA_MODEL §3.5a).
#[test]
fn taking_back_a_new_word_empties_it() {
    let mut book = Book::new();
    book.edit(|edit| edit.add_word("Kvetoslava", "sk"));
    book.undo();
    let stored: String = book
        .store
        .conn
        .query_row(
            "SELECT payload FROM entities WHERE type = 'dictionaryWord' AND is_deleted",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(!stored.contains("Kvetoslava"), "{stored}");
}

/// Review 2026-12-31, T4: the same ID with another `seen` is another operation (SYNC_CONTRACT §6.1, ADR-0003).
#[test]
fn a_retry_with_another_seen_is_refused() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"a")]).unwrap();
    book.sql("UPDATE note_ops SET device_id = '55555555-5555-4555-8555-555555555555'");
    book.append(id(1), &[op(2, b"b")]).unwrap();
    let mut other = op(2, b"b");
    other.seen = seen(&[("55555555-5555-4555-8555-555555555555", 1)]);
    assert_eq!(refusal(book.append(id(1), &[other])), NoteRefusal::IdReused);
}

/// Review 2026-12-31, T5: a part with nothing but an unchecked snapshot is not an empty note.
#[test]
fn an_unchecked_snapshot_closes_the_note() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"a")]).unwrap();
    let covers = seen(&[(&DEVICE.id.to_string(), 1)]);
    book.store
        .put_note_snapshot(id(1), MAIN, NOTE_ENGINE, &covers, b"snapshot", NOW)
        .unwrap();
    // As a file whose operations were pruned.
    book.sql("DELETE FROM note_ops");
    mark_unchecked(&book.store.conn).unwrap();
    assert!(
        !book.read(Bytes::ToOpen).is_empty(),
        "looks like a new, empty note"
    );
    assert_eq!(
        refusal(book.append(id(1), &[op(2, b"b")])),
        NoteRefusal::Unchecked
    );
}

/// ADR-0003: "retry after an app update".
#[test]
fn a_newer_build_tries_a_damaged_operation_again() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"a"), op(2, b"b")]).unwrap();
    let arrival = book.read(Bytes::All).operations[1].arrival;
    book.store
        .quarantine_operation(arrival, "unreadable by 1.0", NOW)
        .unwrap();
    let stale = book.reader().stale_notes(9).unwrap();
    book.store.put_note_text(&stale[0], "a", &[]).unwrap();
    let mut book = book.reopen();
    book.store.retry_quarantined("unreadable by 1.0").unwrap();
    let state = |book: &Book| book.read(Bytes::All).operations[1].state;
    assert_eq!(state(&book), OperationState::Quarantined, "the same build");
    let late = book.append(id(1), &[op(3, b"c")]);
    assert_eq!(refusal(late), NoteRefusal::Quarantined);
    book.store.retry_quarantined("unreadable by 1.1").unwrap();
    assert_eq!(state(&book), OperationState::Good);
    assert_eq!(book.reader().stale_notes(9).unwrap().len(), 1, "its text");
    assert_eq!(book.append(id(1), &[op(3, b"c")]).unwrap(), [3]);
}

/// The build before pages kept them as an unknown root value.
#[test]
fn pages_of_an_older_build_become_records() {
    let book = Book::new();
    let query = "SELECT payload FROM entities WHERE type = 'page'";
    let stored: String = book
        .store
        .conn
        .query_row(query, [], |row| row.get(0))
        .unwrap();
    // Twice the same, and something that this version does not understand.
    let root = format!("[{stored},{stored},{{\"id\":7}}]");
    book.sql("DELETE FROM entities");
    book.store
        .conn
        .execute("INSERT INTO root_values VALUES ('pages', ?1)", [&root])
        .unwrap();
    let mut book = book.reopen();
    assert_eq!(book.session.notebook().pages().count(), 1);
    book.append(id(1), &[op(1, b"a")]).unwrap();
    assert_eq!(book.store.search("vektory", 5).unwrap().hits.len(), 1);
    book.edit(|edit| edit.delete_page(id(1)));
    let (session, _) = book.store.purge_page(&book.session, id(1), NOW).unwrap();
    book.session = session;
    let book = book.reopen();
    assert!(book.session.notebook().page(id(1)).is_none());
    let kept = book.store.load().unwrap().extra.get("pages").cloned();
    assert_eq!(kept.unwrap().to_canonical(), "[{\"id\":7}]");
}

/// Re-review 2026-12-31, T12: undo empties a word, and going on with undo and redo brings it back whole.
#[test]
fn a_word_goes_and_comes_with_undo_and_redo() {
    let mut book = Book::new();
    book.edit(|edit| edit.add_word("Kvetoslava", "sk"));
    let words = |book: &Book| -> Vec<String> {
        let words = book.session.notebook().words();
        words.iter().map(|word| word.word.clone()).collect()
    };
    for _ in 0..3 {
        book.undo();
        assert_eq!(words(&book), [""; 0]);
        book.redo();
        assert_eq!(words(&book), ["Kvetoslava"]);
        book.check();
    }
    let word = book.session.notebook().words()[0].id;
    book.edit(|edit| edit.remove_word(word));
    book.undo();
    assert_eq!(words(&book), ["Kvetoslava"]);
    book.redo();
    assert_eq!(words(&book), [""; 0]);
}

/// Re-review 2026-12-31, T13: nobody can read a restored note yet, so nobody can know what the trash would take away.
#[test]
fn the_trash_never_takes_a_page_that_could_not_be_read() {
    let mut book = Book::new();
    book.append(id(1), &[op(1, b"text")]).unwrap();
    let backup = book.store.backup(Reason::Manual, NOW).unwrap();
    let Book { dir, store, .. } = book;
    drop(store);
    let other = Device {
        id: id(77),
        hlc_node: 8,
    };
    let store = restore(dir.path(), &backup.path, other, NOW).unwrap();
    let session = store.session().unwrap();
    let mut book = Book {
        dir,
        store,
        session,
    };
    // It opens empty, so it looks as if it could go.
    book.edit(|edit| edit.delete_page(id(1)));
    for n in [0, 14, 28] {
        let day = NOW + n * DAY_MS;
        assert_eq!(book.store.expired_pages(day, day).unwrap(), []);
    }
    let day = NOW + 40 * DAY_MS;
    assert_eq!(book.store.expired_pages(day, day).unwrap(), []);
}

/// Added by the review of the backlinks: the text around a link goes with its page, in the trash and for good.
#[test]
fn review_a_purged_page_leaves_no_text_around_a_link() {
    let mut book = Book::new();
    book.edit(|edit| edit.create_page(&page(2, "b", None)));
    book.append(id(1), &[op(1, b"x")]).unwrap();
    let stale = book.reader().stale_notes(9).unwrap();
    let links = [(id(2).to_string(), 1, "okoloodkazu".to_owned())];
    book.store.put_note_text(&stale[0], "text", &links).unwrap();
    assert_eq!(book.store.links_to(id(2)).unwrap().len(), 1);
    book.edit(|edit| edit.delete_page(id(1)));
    assert!(book.store.links_to(id(2)).unwrap().is_empty());
    book.store.purge_page(&book.session, id(1), NOW).unwrap();
    for name in ["tabula.db", "tabula.db-wal"] {
        let bytes = fs::read(book.dir.path().join(name)).unwrap_or_default();
        assert!(
            !bytes.windows(11).any(|part| part == b"okoloodkazu"),
            "{name}"
        );
    }
}
