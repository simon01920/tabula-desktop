// SPDX-License-Identifier: AGPL-3.0-only
//! Reads Yjs v1 updates without recursion, before `yrs` sees them.
//!
//! `yrs` recurses once per nesting level when it decodes a value and when it deletes an element, and a
//! stack overflow ends the process; nothing can catch it. So the whole result (stored state plus new
//! updates) is walked here first and refused unless every part of it is something the editor writes
//! (`allowed`), in a place where the editor writes it, shallow, complete, and small enough in memory.
//!
//! The memory limit is a sum of prices per item. It is a filter, not a guarantee: `yrs` has costs that
//! nobody has listed, and time is not limited at all. Outside input therefore needs the helper process
//! of ADR-0003 (KI-23); see the README.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::{FIELD, MAX_DEPTH, MAX_MEMORY, NoteError};
use allowed::{MAX_MARK_JSON, MAX_SOURCES, MAX_STRING, MAX_WIDTHS, SOURCES, WIDTHS};

type Id = (u64, u32);
/// Client ids are 53-bit in Yjs. Clocks stay below `i32::MAX` because `yrs` subtracts them as `i32`.
const MAX_CLIENT: u64 = (1 << 53) - 1;
const MAX_CLOCK: u64 = i32::MAX as u64;

/// What the editor can write: the tables of docs/specs/EDITOR_SCHEMA.md, and nothing else. A new block, attribute or mark
/// goes into that file first; the test `the_list_is_the_specification` fails when the two differ.
pub(crate) mod allowed {
    /// Element name and its attributes. An attribute holds one string, number or boolean. An element with `blockId` can
    /// also have the attributes in `ANY` and `SOURCES`.
    pub const ELEMENTS: &[(&str, &[&str])] = &[
        ("hardBreak", &[]),
        ("paragraph", &["blockId", "textAlign"]),
        ("heading", &["blockId", "level", "textAlign"]),
        ("bulletList", &["blockId"]),
        ("orderedList", &["blockId", "start", "type"]),
        ("listItem", &["blockId"]),
        ("taskList", &["blockId"]),
        ("taskItem", &["blockId", "checked"]),
        ("details", &["blockId"]),
        ("detailsSummary", &["blockId"]),
        ("detailsContent", &["blockId"]),
        ("callout", &["blockId", "kind"]),
        ("blockquote", &["blockId"]),
        ("codeBlock", &["blockId", "language"]),
        ("inlineMath", &["latex"]),
        ("blockMath", &["blockId", "latex"]),
        (
            "image",
            &[
                "blockId",
                "attachmentId",
                "alt",
                "caption",
                "width",
                "textAlign",
            ],
        ),
        ("fileAttachment", &["blockId", "attachmentId", "width"]),
        ("embedBlock", &["blockId", "url", "view", "height", "title"]),
        ("horizontalRule", &["blockId"]),
        ("pageBreak", &["blockId"]),
        ("table", &["blockId"]),
        ("tableRow", &["blockId"]),
        (
            "tableHeader",
            &[
                "blockId",
                "colspan",
                "rowspan",
                "colwidth",
                "align",
                "background",
                "column",
            ],
        ),
        (
            "tableCell",
            &[
                "blockId",
                "colspan",
                "rowspan",
                "colwidth",
                "align",
                "background",
                "column",
            ],
        ),
        ("cueBlock", &["blockId"]),
        ("cuePrompt", &["blockId"]),
        ("cueNotes", &["blockId"]),
        ("lessonChip", &["lessonId"]),
        (
            "pageChip",
            &["pageId", "targetBlockId", "targetPart", "targetArea"],
        ),
        ("examLink", &["blockId", "examId"]),
        ("homeworkBlock", &["blockId", "taskId"]),
        ("flashcardBlock", &["blockId", "cardId"]),
        ("quizBlock", &["blockId", "quizId"]),
        ("mindMapBlock", &["blockId"]),
        ("aiPageBlock", &["blockId", "attachmentId"]),
        ("audioBlock", &["blockId", "attachmentId"]),
        ("recordingBlock", &["blockId", "transcriptId"]),
        (
            "documentBlock",
            &["blockId", "pageId", "targetPart", "targetArea"],
        ),
        ("inkBlock", &["blockId", "inkId"]),
    ];
    /// Of every element with a `blockId`.
    pub const ANY: &[&str] = &["aiMade", "sourceSegments"];
    /// The same, but it holds a list of block ids: what an AI-made block was made from.
    pub const SOURCES: &str = "sourceBlockIds";
    /// Holds a list of numbers: one width per column the cell covers.
    pub const WIDTHS: &str = "colwidth";
    /// Mark name and its attributes.
    pub const MARKS: &[(&str, &[&str])] = &[
        ("bold", &[]),
        ("italic", &[]),
        ("underline", &[]),
        ("strike", &[]),
        ("code", &[]),
        ("link", &["href", "target", "rel", "class", "title"]),
        ("highlight", &["color"]),
        ("textStyle", &["color"]),
        ("superscript", &[]),
        ("subscript", &[]),
    ];
    /// Inline code allows other marks beside it, so the binding stores it under a second name with a hash of the mark,
    /// which has no attributes and therefore always the same one.
    pub const HASHED_CODE: &str = "code--LpaW+ak5";
    /// Longest string in an attribute or a mark, in UTF-16 units as JavaScript counts. Room for any
    /// address in practice (browsers and servers start refusing at 2,000 to 8,000) and for a long
    /// image description. The editor must cut or refuse longer ones when pasting (`data:` links).
    pub const MAX_STRING: usize = 4_096;
    /// Widest cell HTML allows (`colspan` stops at 1,000).
    pub const MAX_WIDTHS: usize = 1_000;
    /// EDITOR.md §2: the editor keeps the first 64. Each is a UUID text of exactly 36 characters.
    pub const MAX_SOURCES: usize = 64;
    /// The largest mark, five strings with every character escaped.
    pub const MAX_MARK_JSON: usize = 5 * 6 * MAX_STRING + 200;
}

/// Peak bytes per item, in `Note::apply` (scratch copy, state, reopened copy) or in `Note::blocks`,
/// measured with yrs 0.28.2 in a release build and rounded up. The test
/// `content_near_the_memory_limit_stays_below_it` keeps them honest.
mod cost {
    pub const BYTE: usize = 12;
    /// Any block, a client.
    pub const BLOCK: usize = 600;
    /// On top of a block. A text also stands for its first run of characters.
    pub const ELEMENT: usize = 1_200;
    pub const TEXT: usize = 500;
    /// Cuts the block it hits. The two new blocks count when the resulting state is checked.
    pub const DELETED_RANGE: usize = 1_100;
    /// A value, or an item of a list.
    pub const VALUE: usize = 100;
    pub const MAP: usize = 2_600;
    /// A mark starts a new run of characters, which lists every mark that is on: at most `MARKS`.
    pub const MARK: usize = 2_400;
    /// `yrs` joins neighbours from right to left and keeps every intermediate result until the end.
    pub const JOINED_BYTE: usize = 2;
    pub const JOINED_VALUE: usize = 48;
}

/// A text or value block, for the cost of joining it to its neighbours.
struct Piece {
    client: u64,
    start: u32,
    end: u32,
    /// Directly continues the block before it.
    linked: bool,
    size: usize,
    /// Values of an attribute, not characters.
    values: bool,
}

/// The pieces that `yrs` tries to join in one transaction.
#[derive(Default)]
struct Joins {
    /// Number of the update that brought them.
    when: usize,
    pieces: Vec<Piece>,
    /// Where deleted and kept text meet. Pieces are not joined there while the text itself is kept.
    edges: BTreeSet<(u64, u32)>,
    /// Where something else sits between two pieces, which are then never joined.
    between: BTreeSet<(u64, u32)>,
}

/// What a block holds. Deleted content is not listed: nothing is left of it.
#[derive(Clone, Copy, PartialEq)]
enum Kind<'a> {
    Element(&'a str),
    Text,
    Characters,
    Mark(&'a str),
    /// Attribute values, and which kinds of list are among them.
    Values(Lists),
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Lists {
    empty: bool,
    numbers: bool,
    ids: bool,
}

struct Block<'a> {
    client: u64,
    start: u32,
    end: u32,
    kind: Kind<'a>,
}

/// Where a block sits.
#[derive(Clone, Copy, PartialEq)]
struct Place<'a> {
    /// None is the root.
    parent: Option<Id>,
    /// Set for the value of an attribute.
    attribute: Option<&'a str>,
}

/// One run of consecutive ids, with what decides the element it sits in.
#[derive(Clone, Copy)]
struct Run<'a> {
    start: u32,
    end: u32,
    origin: Option<Id>,
    right: Option<Id>,
    parent: Parent,
    attribute: Option<&'a str>,
}

#[derive(Clone, Copy, PartialEq)]
enum Parent {
    /// The same as that of `origin` or `right`.
    Copied,
    Root,
    Element(Id),
}

#[derive(Default)]
struct Client<'a> {
    runs: Vec<Run<'a>>,
    /// Collected by the garbage collector of another device: the id exists, the content does not.
    collected: Vec<(u32, u32)>,
    /// First id nobody has written yet.
    end: u32,
}

#[derive(Default)]
struct Scan<'a> {
    clients: BTreeMap<u64, Client<'a>>,
    blocks: Vec<Block<'a>>,
    /// The first thing found that the editor never writes. Reported last, so that input that is
    /// broken as well is named as broken.
    foreign: Option<String>,
    /// Ids before these are referred to by a deletion or a hole, so they must exist.
    needed: Vec<(u64, u32)>,
    memory: usize,
    /// Ids that exist once the updates so far are applied, and the highest id each update refers to.
    have: BTreeMap<u64, u32>,
    refers: BTreeMap<u64, u32>,
    /// Of the current update, or of all updates since the first that came too early. Those are joined
    /// in one go when the missing part arrives.
    joins: Joins,
    /// Of the updates before. Charged last, when it is known which texts are deleted.
    joined: Vec<Joins>,
    /// Client and ids, with the number of the update that deleted them, in that order.
    deleted: Vec<(u64, u32, u32, usize)>,
    /// Number of the current update.
    now: usize,
    early: bool,
    /// Only for `outline`.
    keep_texts: bool,
    texts: Vec<Written<'a>>,
}

/// Which names of elements, attributes and marks pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Names {
    /// Those in `allowed`.
    Known,
    /// All, to show a note that a newer app wrote. Everything that protects `yrs` is checked the same.
    Any,
}

/// `Err(Incomplete)` when an id that is referred to, or one in the middle of a client, is absent.
pub(crate) fn check<'a>(
    updates: impl IntoIterator<Item = &'a [u8]>,
    names: Names,
) -> Result<(), NoteError> {
    let mut scan = Scan::default();
    for bytes in updates {
        scan.read(bytes)?;
    }
    scan.keep_joins();
    for (id, client) in &mut scan.clients {
        client.settle(*id)?;
    }
    scan.places()?;
    match scan.foreign {
        Some(what) if names == Names::Known => Err(NoteError::Unsupported(what)),
        _ => Ok(()),
    }
}

/// Whether a well-formed update does nothing but put empty paragraphs into other blocks: what the editor's own extension
/// writes to give the caret a place (EDITOR_SCHEMA.md, "The empty paragraph").
pub(crate) fn is_filling(bytes: &[u8]) -> bool {
    let mut scan = Scan::default();
    let is_known = scan.read(bytes).is_ok() && scan.foreign.is_none();
    let is_empty_paragraph = |block: &Block| match block.kind {
        Kind::Element(name) => name == "paragraph",
        Kind::Text => true,
        Kind::Values(lists) => lists == Lists::default(),
        Kind::Characters | Kind::Mark(_) => false,
    };
    // Nothing at the top of the note, after another block, or in the place of an older value.
    let is_inside = |run: &Run| {
        run.parent != Parent::Root
            && run.origin.is_none()
            && run.attribute.is_none_or(|name| name == "blockId")
    };
    let mut clients = scan.clients.values();
    is_known
        && scan.deleted.is_empty()
        && !scan.blocks.is_empty()
        && scan.blocks.iter().all(is_empty_paragraph)
        && clients.all(|client| client.collected.is_empty() && client.runs.iter().all(is_inside))
}

/// Characters that one block wrote; none for a mark, which only stands between them.
struct Written<'a> {
    client: u64,
    start: u32,
    end: u32,
    origin: Option<Id>,
    right: Option<Id>,
    text: &'a str,
    /// What follows it in its text.
    next: Option<usize>,
}

/// Puts the characters of well-formed updates together, each update read by itself: what they build on may be missing. Not a
/// check. One text for each place where something was written, without what a later update deleted.
///
/// Exact for the updates of one writer. Where two wrote at the same place at the same time, the later one stands first.
pub(crate) fn outline<'a>(updates: impl IntoIterator<Item = &'a [u8]>) -> Vec<String> {
    let mut texts = Texts::default();
    let mut deleted: BTreeMap<u64, Vec<(u32, u32)>> = BTreeMap::new();
    for bytes in updates {
        let mut scan = Scan {
            keep_texts: true,
            ..Scan::default()
        };
        if scan.read(bytes).is_ok() {
            scan.texts.into_iter().for_each(|piece| texts.add(piece));
            for (client, start, end, _) in scan.deleted {
                deleted.entry(client).or_default().push((start, end));
            }
        }
    }
    deleted.values_mut().for_each(merge);
    let is_deleted = |client: u64, at: u32| {
        deleted.get(&client).is_some_and(|ranges| {
            let after = ranges.partition_point(|range| range.0 <= at);
            after > 0 && at < ranges[after - 1].1
        })
    };
    let mut found = Vec::with_capacity(texts.first.len());
    for first in &texts.first {
        let mut text = String::new();
        let mut next = Some(*first);
        while let Some(piece) = next.map(|at| &texts.pieces[at]) {
            let mut at = piece.start;
            for character in piece.text.chars() {
                if !is_deleted(piece.client, at) {
                    text.push(character);
                }
                at += character.len_utf16() as u32;
            }
            next = piece.next;
        }
        found.push(text);
    }
    found
}

#[derive(Default)]
struct Texts<'a> {
    pieces: Vec<Written<'a>>,
    /// The first piece of each text.
    first: Vec<usize>,
    by_id: BTreeMap<Id, usize>,
}

impl<'a> Texts<'a> {
    fn find(&self, (client, clock): Id) -> Option<usize> {
        let (_, at) = self.by_id.range(..=(client, clock)).next_back()?;
        let piece = &self.pieces[*at];
        (piece.client == client && clock < piece.end).then_some(*at)
    }

    fn add(&mut self, mut piece: Written<'a>) {
        // Sent twice.
        if self.find((piece.client, piece.start)).is_some() {
            return;
        }
        let before = piece.origin.and_then(|id| Some((self.find(id)?, id.1 + 1)));
        if let Some((before, end)) = before {
            self.cut(before, end);
        }
        let at = self.pieces.len();
        if let Some((before, _)) = before {
            piece.next = self.pieces[before].next.replace(at);
        } else {
            let right = piece.right.and_then(|id| self.find(id));
            let place = right.and_then(|right| self.first.iter().position(|first| *first == right));
            match place {
                Some(place) => piece.next = Some(std::mem::replace(&mut self.first[place], at)),
                None => self.first.push(at),
            }
        }
        self.by_id.insert((piece.client, piece.start), at);
        self.pieces.push(piece);
    }

    /// Lets the piece end before the ID `end`; the rest becomes the piece after it.
    fn cut(&mut self, at: usize, end: u32) {
        let rest_at = self.pieces.len();
        let piece = &mut self.pieces[at];
        let mut start = piece.start;
        let cut = piece.text.char_indices().find(|(_, character)| {
            let is_rest = start >= end;
            if !is_rest {
                start += character.len_utf16() as u32;
            }
            is_rest
        });
        let Some((cut, _)) = cut else {
            return;
        };
        let (text, rest) = piece.text.split_at(cut);
        let rest = Written {
            start,
            text: rest,
            ..*piece
        };
        (piece.end, piece.text, piece.next) = (start, text, Some(rest_at));
        self.by_id.insert((rest.client, start), rest_at);
        self.pieces.push(rest);
    }
}

fn malformed(what: &str) -> NoteError {
    NoteError::Decode(what.to_owned())
}
fn unsupported(what: &str) -> NoteError {
    NoteError::Unsupported(what.to_owned())
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], NoteError> {
        let (head, rest) = self
            .0
            .split_at_checked(len)
            .ok_or_else(|| malformed("cut short"))?;
        self.0 = rest;
        Ok(head)
    }
    fn byte(&mut self) -> Result<u8, NoteError> {
        Ok(self.take(1)?[0])
    }
    /// Only the shortest form is accepted, so this reader and `yrs` cannot read different numbers.
    fn number(&mut self, max: u64) -> Result<u64, NoteError> {
        let mut value = 0_u64;
        for shift in (0..63).step_by(7) {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                if byte == 0 && shift > 0 {
                    return Err(malformed("padded number"));
                }
                return if value <= max {
                    Ok(value)
                } else {
                    Err(malformed("number out of range"))
                };
            }
        }
        Err(malformed("number out of range"))
    }
    fn clock(&mut self) -> Result<u32, NoteError> {
        // In range: MAX_CLOCK fits in u32.
        Ok(self.number(MAX_CLOCK)? as u32)
    }
    /// A number of things that each take at least one byte, so it cannot exceed what is left.
    fn count(&mut self) -> Result<usize, NoteError> {
        Ok(self.number(self.0.len() as u64)? as usize)
    }
    fn text(&mut self) -> Result<&'a str, NoteError> {
        let len = self.count()?;
        std::str::from_utf8(self.take(len)?).map_err(|_| malformed("text is not UTF-8"))
    }
    /// A string value: the kind byte, then the text.
    fn string(&mut self) -> Result<&'a str, NoteError> {
        self.byte()?;
        self.text()
    }
    fn id(&mut self) -> Result<Id, NoteError> {
        Ok((self.number(MAX_CLIENT)?, self.clock()?))
    }

    /// Skips one lib0 value with an explicit stack of "values still to read" per level.
    /// Returns the memory it needs.
    fn value(&mut self) -> Result<usize, NoteError> {
        let mut memory = 0_usize;
        let mut open: Vec<(usize, bool)> = vec![(1, false)];
        while let Some((left, is_map)) = open.last_mut() {
            if *left == 0 {
                open.pop();
                continue;
            }
            *left -= 1;
            memory = memory.saturating_add(cost::VALUE);
            if *is_map {
                self.text()?;
            }
            match self.byte()? {
                120 | 121 | 126 | 127 => {}
                125 => {
                    let mut bytes = 1;
                    while self.byte()? >= 0x80 {
                        bytes += 1;
                        if bytes > 9 {
                            return Err(malformed("number out of range"));
                        }
                    }
                }
                124 => drop(self.take(4)?),
                122 | 123 => drop(self.take(8)?),
                119 => drop(self.text()?),
                116 => {
                    let len = self.count()?;
                    self.take(len)?;
                }
                kind @ (117 | 118) => {
                    let len = self.count()?;
                    if open.len() > MAX_DEPTH {
                        return Err(NoteError::TooDeep);
                    }
                    if kind == 118 {
                        memory = memory.saturating_add(cost::MAP);
                    }
                    open.push((len, kind == 118));
                }
                _ => return Err(malformed("unknown value")),
            }
        }
        Ok(memory)
    }
}

/// Reads one attribute value and notes in `lists` if it is one. False if the editor would not write it.
/// Tiptap turns pasted "12" and "true" into a number and a boolean, whatever the attribute.
fn value_is_allowed(r: &mut Reader, lists: &mut Lists) -> bool {
    let Some(first) = r.0.first() else {
        return false;
    };
    match first {
        120 | 121 | 123..=125 => true,
        119 => r.string().is_ok_and(fits),
        117 => {
            let Ok(count) = r.byte().and_then(|_| r.count()) else {
                return false;
            };
            match r.0.first() {
                _ if count == 0 => {
                    lists.empty = true;
                    true
                }
                Some(123..=125) => {
                    lists.numbers = true;
                    count <= MAX_WIDTHS
                        && (0..count)
                            .all(|_| matches!(r.0.first(), Some(123..=125)) && r.value().is_ok())
                }
                Some(119) => {
                    lists.ids = true;
                    count <= MAX_SOURCES
                        && (0..count)
                            .all(|_| r.0.first() == Some(&119) && r.string().is_ok_and(is_uuid))
                }
                _ => false,
            }
        }
        _ => false,
    }
}

fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

/// The value of a mark: `null` where it ends, otherwise an object with its attributes.
fn mark_is_allowed(name: &str, json: &str) -> bool {
    let name = if name == allowed::HASHED_CODE {
        "code"
    } else {
        name
    };
    let Some((_, attributes)) = allowed::MARKS.iter().find(|mark| mark.0 == name) else {
        return false;
    };
    if json.len() > MAX_MARK_JSON {
        return false;
    }
    match serde_json::from_str(json) {
        Ok(Value::Null) => true,
        Ok(Value::Object(map)) => map.iter().all(|(key, value)| {
            attributes.contains(&key.as_str())
                && match value {
                    Value::String(s) => fits(s),
                    Value::Array(_) | Value::Object(_) => false,
                    _ => true,
                }
        }),
        _ => false,
    }
}

fn fits(s: &str) -> bool {
    s.len() <= MAX_STRING || s.encode_utf16().count() <= MAX_STRING
}

impl<'a> Scan<'a> {
    fn foreign(&mut self, what: impl FnOnce() -> String) {
        self.foreign.get_or_insert_with(what);
    }

    fn claim(&mut self, items: usize, each: usize) -> Result<(), NoteError> {
        self.memory = self.memory.saturating_add(items.saturating_mul(each));
        if self.memory > MAX_MEMORY {
            return Err(NoteError::TooMuchMemory);
        }
        Ok(())
    }

    fn read(&mut self, bytes: &'a [u8]) -> Result<(), NoteError> {
        let mut reader = Reader(bytes);
        self.claim(bytes.len(), cost::BYTE)?;
        self.update(&mut reader)?;
        if !reader.0.is_empty() {
            return Err(malformed("bytes after the end"));
        }
        Ok(())
    }

    fn update(&mut self, r: &mut Reader<'a>) -> Result<(), NoteError> {
        // Yjs writes each client once. Twice corrupts memory in `yrs` 0.28.2 (y-crdt #721).
        let mut once = BTreeSet::new();
        for _ in 0..r.count()? {
            let blocks = r.count()?;
            let client = r.number(MAX_CLIENT)?;
            let mut clock = r.clock()?;
            if !once.insert(client) {
                return Err(malformed("a client listed twice"));
            }
            self.claim(blocks + 1, cost::BLOCK)?;
            self.early |= clock > self.have.get(&client).copied().unwrap_or(0);
            for _ in 0..blocks {
                clock = self.block(r, client, clock)?;
            }
            let end = self.have.entry(client).or_default();
            *end = clock.max(*end);
        }
        once.clear();
        for _ in 0..r.count()? {
            let client = r.number(MAX_CLIENT)?;
            if !once.insert(client) {
                return Err(malformed("a client listed twice"));
            }
            let ranges = r.count()?;
            self.claim(ranges + 1, cost::DELETED_RANGE)?;
            let mut deleted = Vec::with_capacity(ranges);
            for _ in 0..ranges {
                let start = r.clock()?;
                let end = advance(start, r.clock()?)?;
                self.needed.push((client, end));
                self.refer(client, end);
                deleted.push((start, end));
            }
            merge(&mut deleted);
            let edges = deleted
                .iter()
                .flat_map(|(a, b)| [(client, *a), (client, *b)]);
            self.joins.edges.extend(edges);
            let now = self.now;
            let deleted = deleted.iter().map(|(a, b)| (client, *a, *b, now));
            self.deleted.extend(deleted);
        }
        let have = |id| self.have.get(id).copied().unwrap_or(0);
        self.early |= self.refers.iter().any(|(id, end)| *end > have(id));
        self.refers.clear();
        if self.early {
            // Unknown which deletions will be there when these are joined.
            self.joins.edges.clear();
            self.joins.between.clear();
        } else {
            self.keep_joins();
        }
        self.now += 1;
        Ok(())
    }

    fn refer(&mut self, client: u64, end: u32) {
        let highest = self.refers.entry(client).or_default();
        *highest = end.max(*highest);
    }

    fn keep_joins(&mut self) {
        let mut joins = std::mem::take(&mut self.joins);
        joins.when = self.now;
        if joins.pieces.len() > 1 {
            self.joined.push(joins);
        }
    }

    /// Returns the clock after the block.
    fn block(&mut self, r: &mut Reader<'a>, client: u64, start: u32) -> Result<u32, NoteError> {
        let info = r.byte()?;
        if info == 0 || info == 10 {
            let end = advance(start, r.clock()?)?;
            if info == 0 {
                self.client(client).collected.push((start, end));
            } else {
                // A hole in a merged update: somebody wrote these ids, but not here.
                self.early = true;
                self.needed.push((client, end));
            }
            return Ok(end);
        }
        let origin = (info & 0x80 != 0).then(|| r.id()).transpose()?;
        let right = (info & 0x40 != 0).then(|| r.id()).transpose()?;
        let mut parent = Parent::Copied;
        let mut attribute = None;
        if origin.is_none() && right.is_none() {
            parent = match r.number(1)? {
                1 if r.text()? == FIELD => Parent::Root,
                1 => return Err(unsupported("another root")),
                _ => Parent::Element(r.id()?),
            };
            if info & 0x20 != 0 {
                attribute = Some(r.text()?);
            }
        }
        if let Parent::Element((client, clock)) = parent {
            self.refer(client, clock + 1);
        }
        for (client, clock) in origin.iter().chain(&right) {
            self.refer(*client, clock + 1);
        }
        if let (Some((left, at)), Some(next)) = (origin, right)
            && next == (left, at + 1)
            // `yrs` skips an id it already has, and that one may sit elsewhere.
            && start >= self.have.get(&client).copied().unwrap_or(0)
        {
            self.joins.between.insert(next);
        }
        // What joining this block to the one before it copies.
        let mut joined = 0;
        let mut text = "";
        let (len, kind) = match info & 0x1f {
            1 => {
                let len = r.clock()?;
                let end = advance(start, len)?;
                self.deleted.push((client, start, end, self.now));
                (len, None)
            }
            4 => {
                text = r.text()?;
                joined = text.len() * cost::JOINED_BYTE;
                (text.encode_utf16().count() as u32, Some(Kind::Characters))
            }
            6 => {
                let (name, json) = (r.text()?, r.text()?);
                self.claim(1, cost::MARK)?;
                if !mark_is_allowed(name, json) {
                    self.foreign(|| format!("mark {}", short(name)));
                }
                (1, Some(Kind::Mark(name)))
            }
            7 => {
                let kind = match r.byte()? {
                    3 => {
                        let name = r.text()?;
                        self.claim(1, cost::ELEMENT)?;
                        if attributes_of(name).is_none() {
                            self.foreign(|| format!("element {}", short(name)));
                        }
                        Kind::Element(name)
                    }
                    6 => {
                        self.claim(1, cost::TEXT)?;
                        Kind::Text
                    }
                    _ => return Err(unsupported("shared type")),
                };
                (1, Some(kind))
            }
            8 => {
                let values = r.count()?;
                let mut lists = Lists::default();
                for _ in 0..values {
                    let from = r.0;
                    let memory = r.value()?;
                    self.claim(memory, 1)?;
                    if !value_is_allowed(&mut Reader(from), &mut lists) {
                        self.foreign(|| "attribute value".to_owned());
                    }
                }
                joined = values * cost::JOINED_VALUE;
                (values as u32, Some(Kind::Values(lists)))
            }
            _ => return Err(unsupported("content kind")),
        };
        let end = advance(start, len)?;
        if self.keep_texts && matches!(kind, Some(Kind::Characters | Kind::Mark(_))) {
            self.texts.push(Written {
                client,
                start,
                end,
                origin,
                right,
                text,
                next: None,
            });
        }
        if joined > 0 {
            self.joins.pieces.push(Piece {
                client,
                start,
                end,
                linked: start > 0 && origin == Some((client, start - 1)),
                size: joined,
                values: matches!(kind, Some(Kind::Values(_))),
            });
        }
        if let Some(kind) = kind {
            self.blocks.push(Block {
                client,
                start,
                end,
                kind,
            });
        }
        self.client(client).runs.push(Run {
            start,
            end,
            origin,
            right,
            parent,
            attribute,
        });
        Ok(end)
    }

    fn client(&mut self, id: u64) -> &mut Client<'a> {
        self.clients.entry(id).or_default()
    }

    /// Bounds the element depth of every block and checks that it sits where the editor puts such
    /// blocks. With an explicit stack: chains of neighbours can be as long as the note.
    fn places(&mut self) -> Result<(), NoteError> {
        self.sort_blocks()?;
        // The first update that deletes an element or a text itself.
        let mut kept: BTreeSet<Id> = self
            .blocks
            .iter()
            .filter(|b| matches!(b.kind, Kind::Element(_) | Kind::Text))
            .map(|b| (b.client, b.start))
            .collect();
        let mut first_deleted = BTreeMap::new();
        for (client, start, end, when) in &self.deleted {
            let hit: Vec<Id> = kept
                .range((*client, *start)..(*client, *end))
                .copied()
                .collect();
            for id in hit {
                kept.remove(&id);
                first_deleted.insert(id, *when);
            }
        }
        let deleted_in = |id: Id| match first_deleted.get(&id) {
            Some(when) => *when,
            None if kept.contains(&id) => usize::MAX,
            // Nothing is known of it but that it is deleted.
            None => 0,
        };
        for (client, end) in &self.needed {
            if self.clients.get(client).is_none_or(|c| *end > c.end) {
                return Err(NoteError::Incomplete);
            }
        }
        let runs: Vec<&Run> = self.clients.values().flat_map(|c| &c.runs).collect();
        let mut first = BTreeMap::new();
        let mut total = 0;
        for (id, client) in &self.clients {
            first.insert(*id, total);
            total += client.runs.len();
        }
        // The run that holds an id; None if its content was collected.
        let find = |(id, clock): Id| -> Result<Option<usize>, NoteError> {
            let client = self.clients.get(&id).filter(|c| clock < c.end);
            let client = client.ok_or(NoteError::Incomplete)?;
            let after = client.runs.partition_point(|run| run.start <= clock);
            Ok(after
                .checked_sub(1)
                .filter(|i| clock < client.runs[*i].end)
                .map(|i| first[&id] + i))
        };
        let mut depth: Vec<Option<usize>> = vec![None; total];
        // None if it is lost with a collected neighbour; `yrs` drops such a block.
        let mut places: Vec<Option<Place>> = vec![None; total];
        // The first update that deletes an element or text around the block; 0 if it was collected.
        let mut gone = vec![0; total];
        let mut opened = vec![false; total];
        let mut stack = Vec::new();
        for root in 0..total {
            stack.push(root);
            while let Some(&i) = stack.last() {
                if depth[i].is_some() {
                    stack.pop();
                    continue;
                }
                let run = runs[i];
                let (near, step) = match run.parent {
                    Parent::Root => ([None, None], 0),
                    Parent::Element(id) => ([find(id)?, None], 1),
                    Parent::Copied => {
                        let look = |id: Option<Id>| id.map_or(Ok(None), find);
                        ([look(run.origin)?, look(run.right)?], 0)
                    }
                };
                let before = stack.len();
                stack.extend(near.iter().flatten().filter(|n| depth[**n].is_none()));
                if stack.len() == before {
                    let deepest = near.iter().flatten().filter_map(|n| depth[*n]).max();
                    let own = deepest.unwrap_or(0) + step;
                    if own > MAX_DEPTH {
                        return Err(NoteError::TooDeep);
                    }
                    depth[i] = Some(own);
                    let parent = match run.parent {
                        Parent::Copied => {
                            let mut known = near.iter().flatten().filter_map(|n| places[*n]);
                            let first = known.next();
                            if known.any(|other| Some(other) != first) {
                                return Err(malformed("neighbours in different places"));
                            }
                            places[i] = first;
                            gone[i] = near.iter().flatten().map(|n| gone[*n]).max().unwrap_or(0);
                            stack.pop();
                            continue;
                        }
                        Parent::Root => {
                            gone[i] = usize::MAX;
                            None
                        }
                        Parent::Element(id) => {
                            gone[i] = deleted_in(id).min(near[0].map_or(0, |n| gone[n]));
                            Some(id)
                        }
                    };
                    places[i] = Some(Place {
                        parent,
                        attribute: run.attribute,
                    });
                    stack.pop();
                } else if std::mem::replace(&mut opened[i], true) {
                    return Err(malformed("blocks refer to each other in a circle"));
                }
            }
        }
        let gone_since = |piece: &Piece| {
            let run = find((piece.client, piece.start)).ok().flatten();
            run.map_or(0, |i| gone[i])
        };
        let joined = self.joined.iter_mut().fold(0_usize, |sum, joins| {
            sum.saturating_add(joins.memory(gone_since))
        });
        let misplaced = self.blocks.iter().find_map(|block| {
            let place = find((block.client, block.start))
                .ok()?
                .and_then(|i| places[i]);
            let place = place.filter(|place| !self.is_allowed(block.kind, *place))?;
            Some(match (block.kind, place.attribute) {
                (Kind::Values(_), Some(name)) => format!("attribute {}", short(name)),
                _ => "content in the wrong place".to_owned(),
            })
        });
        if let Some(what) = misplaced {
            self.foreign(|| what);
        }
        self.claim(joined, 1)
    }

    /// Sorted for `kind_of`. One id must hold the same kind of content in every update, or `yrs`
    /// could use another one than was checked here.
    fn sort_blocks(&mut self) -> Result<(), NoteError> {
        self.blocks
            .sort_unstable_by_key(|b| (b.client, b.start, Reverse(b.end)));
        let mut longest: Option<&Block> = None;
        for block in &self.blocks {
            match longest.filter(|l| l.client == block.client && block.start < l.end) {
                Some(last) => {
                    let same = match (last.kind, block.kind) {
                        (Kind::Values(_), Kind::Values(_)) => true,
                        (a, b) => a == b,
                    };
                    if !same {
                        return Err(malformed("one id used twice"));
                    }
                    if block.end > last.end {
                        longest = Some(block);
                    }
                }
                None => longest = Some(block),
            }
        }
        Ok(())
    }

    /// None if only deleted content is known under this id.
    fn kind_of(&self, (client, clock): Id) -> Option<Kind<'a>> {
        let after = self
            .blocks
            .partition_point(|b| (b.client, b.start) <= (client, clock));
        // An element or a text is one id long, so it starts here or is not here.
        let block = self.blocks.get(after.checked_sub(1)?)?;
        (block.client == client && clock < block.end).then_some(block.kind)
    }

    fn is_allowed(&self, kind: Kind, place: Place) -> bool {
        let parent = match place.parent {
            None => return matches!(kind, Kind::Element(_)) && place.attribute.is_none(),
            Some(id) => self.kind_of(id),
        };
        match (parent, kind) {
            // `yrs` drops what sits in something deleted that it no longer has.
            (None, _) => true,
            (Some(Kind::Element(name)), Kind::Values(lists)) => {
                let known = attributes_of(name).unwrap_or_default();
                match place.attribute {
                    None => false,
                    Some(SOURCES) => known.contains(&"blockId") && !lists.numbers,
                    Some(WIDTHS) => known.contains(&WIDTHS) && !lists.ids,
                    Some(other) => {
                        let is_common = known.contains(&"blockId") && allowed::ANY.contains(&other);
                        (known.contains(&other) || is_common) && lists == Lists::default()
                    }
                }
            }
            (Some(Kind::Element(_)), Kind::Element(_) | Kind::Text)
            | (Some(Kind::Text), Kind::Characters | Kind::Mark(_)) => place.attribute.is_none(),
            _ => false,
        }
    }
}

fn attributes_of(element: &str) -> Option<&'static [&'static str]> {
    let known = allowed::ELEMENTS.iter().find(|e| e.0 == element)?;
    Some(known.1)
}

/// Names in errors come from outside and can be megabytes long.
fn short(name: &str) -> String {
    name.chars().take(40).collect()
}

impl Joins {
    /// `yrs` joins neighbours from right to left and keeps every intermediate result: piece n of a row
    /// is copied n times. Two pieces are joined only if both are deleted or both are kept.
    fn memory(&mut self, gone_since: impl Fn(&Piece) -> usize) -> usize {
        self.pieces
            .sort_unstable_by_key(|p| (p.client, p.start, Reverse(p.end)));
        let (mut client, mut start, mut end, mut before) = (0, 0, 0, 0);
        let mut memory = 0_usize;
        for piece in &self.pieces {
            if piece.client == client && piece.end <= end {
                continue;
            }
            let follows = piece.linked && piece.client == client && piece.start <= end;
            let cut = |edges: &BTreeSet<(u64, u32)>| {
                let mut found = edges.range((client, start + 1)..=(client, piece.start));
                found.next().is_some()
            };
            before = if !follows {
                0
            // Every value but the last is deleted by the next one, which no deletion list says.
            } else if piece.values {
                before + 1
            // The same for all text in an element that is already deleted, or is in this update: there the
            // list names only the element. A deletion that comes later joins nothing.
            } else if cut(&self.between) || (cut(&self.edges) && gone_since(piece) > self.when) {
                1
            } else {
                before + 1
            };
            memory = memory.saturating_add(piece.size.saturating_mul(before));
            (client, start, end) = (piece.client, piece.start, piece.end);
        }
        memory
    }
}

/// Sorts ranges and joins those that touch.
fn merge(ranges: &mut Vec<(u32, u32)>) {
    ranges.sort_unstable();
    ranges.dedup_by(|b, a| {
        a.1 >= b.0 && {
            a.1 = a.1.max(b.1);
            true
        }
    });
}

impl Client<'_> {
    /// Sorts, removes repeated ids, and refuses gaps and ids used for two different things.
    fn settle(&mut self, client: u64) -> Result<(), NoteError> {
        self.runs.sort_by_key(|run| (run.start, Reverse(run.end)));
        let mut kept: Vec<Run> = Vec::with_capacity(self.runs.len());
        for mut run in self.runs.drain(..) {
            if let Some(last) = kept.last().filter(|last| run.start < last.end) {
                // Inside a longer run every id follows the one before it, however it was cut.
                let same = if run.start == last.start {
                    run.origin == last.origin
                        && run.parent == last.parent
                        && run.attribute == last.attribute
                } else {
                    run.origin == Some((client, run.start - 1)) && run.parent == Parent::Copied
                };
                if !same || run.right != last.right {
                    return Err(malformed("one id used twice"));
                }
                if run.end <= last.end {
                    continue;
                }
                run.start = last.end;
                run.origin = Some((client, run.start - 1));
                run.parent = Parent::Copied;
            }
            kept.push(run);
        }
        self.runs = kept;
        let mut covered: Vec<_> = self.runs.iter().map(|run| (run.start, run.end)).collect();
        covered.append(&mut self.collected);
        covered.sort_unstable();
        for (start, end) in covered {
            if start > self.end {
                return Err(NoteError::Incomplete);
            }
            self.end = self.end.max(end);
        }
        Ok(())
    }
}

fn advance(start: u32, len: u32) -> Result<u32, NoteError> {
    let end = u64::from(start) + u64::from(len);
    if len == 0 || end > MAX_CLOCK {
        return Err(malformed("block length"));
    }
    Ok(end as u32)
}
