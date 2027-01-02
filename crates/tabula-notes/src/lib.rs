// SPDX-License-Identifier: AGPL-3.0-only
//! The Rust side of a Tabula note: apply, validate, snapshot and read Yjs updates (ADR-0001,
//! ADR-0003). Note content is only ever *edited* in the WebView; nothing here writes content.
//!
//! **Not ready for input from outside; see the README.** Bytes may be hostile. They pass `check` before `yrs` decodes them, and every call into `yrs` runs
//! behind `guard`. That needs `panic = "unwind"`; with `abort` a library bug would end the process.

mod check;
mod recovery;
mod replica;

pub use recovery::{LostBlock, lost_content};
pub use replica::{MAX_DEVICES, Operation, Replica, Seen, Snapshot, news};

use check::Names;

use std::collections::BTreeMap;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};

use serde_json::{Map, Value, json};
use yrs::types::text::YChange;
use yrs::updates::decoder::Decode;
use yrs::{
    Any, Doc, OffsetKind, Options, Out, ReadTxn, StateVector, Text, Transact, TransactionMut,
    Update, WriteTxn, Xml, XmlElementRef, XmlFragment, XmlOut,
};

/// Root type name used by the Tiptap collaboration extension.
pub const FIELD: &str = "default";
/// One call accepts at most this many bytes, stored state included.
pub const MAX_BYTES: usize = 64 * 1024 * 1024;
/// One received operation may have at most this many bytes (SYNC_CONTRACT 6.1).
pub const MAX_OPERATION_BYTES: usize = 8 * 1024 * 1024;
/// Estimated memory one call may need, stored state included. Not a guarantee (KI-23). Small bytes can stand for large
/// structures (an element can be 12 bytes and needs 1,600), so the need is added up before `yrs` runs.
/// Room for 8 MB of plain text or about 130,000 elements.
pub const MAX_MEMORY: usize = 256 * 1024 * 1024;
/// Size of all marks together, counted once for every run of characters they are on (`mark_size`):
/// `content` has to repeat a link for every piece of its text that is formatted differently. Room for
/// 80,000 bold runs, or one of the longest links in 7,400 pieces.
pub const MAX_MARKS: usize = 32 * 1024 * 1024;
/// Elements and attribute values nested deeper are refused, whatever root or path they are on.
pub const MAX_DEPTH: usize = 128;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteError {
    /// More bytes than `MAX_BYTES` or `MAX_OPERATION_BYTES`.
    TooLarge(usize),
    /// The content would need more than `MAX_MEMORY`.
    TooMuchMemory,
    /// Not a well-formed Yjs v1 update.
    Decode(String),
    /// Well-formed, but of a kind the editor never writes.
    Unsupported(String),
    /// The library refused the update.
    Apply(String),
    /// The library panicked; the note is as it was.
    Panicked,
    TooDeep,
    /// Something these bytes build on, or an operation, is not here yet.
    Incomplete,
    /// The note, written out and reopened, was not the same.
    Mismatch,
}

impl fmt::Display for NoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge(n) => write!(f, "update is too large ({n})"),
            Self::TooMuchMemory => {
                write!(f, "content needs more than {MAX_MEMORY} bytes of memory")
            }
            Self::Decode(e) => write!(f, "not a valid update: {e}"),
            Self::Unsupported(e) => write!(f, "content not used in notes: {e}"),
            Self::Apply(e) => write!(f, "update does not apply: {e}"),
            Self::Panicked => f.write_str("the CRDT library panicked"),
            Self::TooDeep => write!(f, "content is nested deeper than {MAX_DEPTH} levels"),
            Self::Incomplete => f.write_str("something this builds on has not arrived"),
            Self::Mismatch => f.write_str("the note does not survive being written out"),
        }
    }
}

impl std::error::Error for NoteError {}

/// One element of the note in document order, with the text that sits directly inside it.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub kind: String,
    pub text: String,
    /// `blockId`, row references (`taskId`, …) and other attributes as stored.
    pub attrs: Map<String, Value>,
}

/// Runs a call into `yrs` so that a panic becomes an error.
fn guard<T>(call: impl FnOnce() -> Result<T, NoteError>) -> Result<T, NoteError> {
    catch_unwind(AssertUnwindSafe(call)).unwrap_or(Err(NoteError::Panicked))
}

/// Readable content of a note. Always whole: bytes that build on something absent are refused.
///
/// Whether an *operation* is absent is not visible in the bytes. Stored and received operations
/// therefore go through [`Replica`], which also makes the snapshots.
pub struct Note {
    names: Names,
    doc: Doc,
    /// The full state as one update, already reopened once.
    state: Vec<u8>,
}

impl Default for Note {
    fn default() -> Self {
        Self::new()
    }
}

impl Note {
    pub fn new() -> Self {
        Self {
            names: Names::Known,
            doc: new_doc(),
            state: vec![0, 0],
        }
    }

    /// For the read-only view of a note that a newer app wrote: blocks, attributes and marks with unknown names are let
    /// through. Never make a snapshot of it or give it to an editor. The same limits on where the updates come from hold
    /// as for [`Note::load`].
    pub fn load_to_read<'a>(
        updates: impl IntoIterator<Item = &'a [u8]>,
    ) -> Result<Self, NoteError> {
        let mut note = Self::to_read();
        note.apply(updates)?;
        Ok(note)
    }

    fn to_read() -> Self {
        Self {
            names: Names::Any,
            ..Self::new()
        }
    }

    /// A note from a set of updates in any order. Pass a long history in causal order: thousands of
    /// typed characters out of order may be refused as needing too much memory.
    ///
    /// **Not for input from outside** (sync, import, any restore) until KI-7 to KI-10
    /// and KI-23 are closed, and never on the interface thread: an accepted update can still need
    /// gigabytes or minutes. See the README and ADR-0003.
    pub fn load<'a>(updates: impl IntoIterator<Item = &'a [u8]>) -> Result<Self, NoteError> {
        let mut note = Self::new();
        note.apply(updates)?;
        Ok(note)
    }

    /// All or nothing: the updates run in a scratch document, which replaces the current one only
    /// after it was read, written out, reopened and found equal. Costs two copies of the note, so
    /// pass received operations in batches.
    ///
    /// **Not for input from outside** (sync, import, any restore) until KI-7 to KI-10
    /// and KI-23 are closed, and never on the interface thread: an accepted update can still need
    /// gigabytes or minutes. See the README and ADR-0003.
    pub fn apply<'a>(
        &mut self,
        updates: impl IntoIterator<Item = &'a [u8]>,
    ) -> Result<(), NoteError> {
        let mut all: Vec<&[u8]> = vec![&self.state];
        for update in updates {
            all.push(update);
        }
        let size = all.iter().map(|bytes| bytes.len()).sum();
        if size > MAX_BYTES {
            return Err(NoteError::TooLarge(size));
        }
        let names = self.names;
        check::check(all.iter().copied(), names)?;
        let next = guard(|| {
            let doc = open(&all)?;
            let state = doc
                .transact()
                .encode_state_as_update_v1(&StateVector::default());
            check::check([state.as_slice()], names)?;
            let next = Self { names, doc, state };
            let reopened = Self {
                names,
                doc: open(&[&next.state])?,
                state: Vec::new(),
            };
            if reopened.clock()? != next.clock()? || !same_content(&next.doc, &reopened.doc)? {
                return Err(NoteError::Mismatch);
            }
            Ok(next)
        })?;
        *self = next;
        Ok(())
    }

    /// Full state as one update. To store a snapshot use [`Replica::snapshot`].
    pub fn state(&self) -> &[u8] {
        &self.state
    }

    /// Everything applied so far: the state vector **and** the deleted ranges, sorted. The state
    /// vector alone does not change when text is deleted.
    pub fn clock(&self) -> Result<Value, NoteError> {
        guard(|| Ok(clock_json(&self.doc)))
    }

    /// The document tree exactly as stored, ragged tables included. Object keys are sorted.
    pub fn content(&self) -> Result<Value, NoteError> {
        guard(|| {
            let root = self.doc.get_or_insert_xml_fragment(FIELD);
            let txn = self.doc.transact();
            let nodes: Result<Vec<Value>, NoteError> = root
                .children(&txn)
                .map(|node| node_json(&txn, &node, 1))
                .collect();
            Ok(Value::Array(nodes?.into_iter().flat_map(flatten).collect()))
        })
    }

    /// Every element in document order, for search, links and exports.
    pub fn blocks(&self) -> Result<Vec<Block>, NoteError> {
        let mut out = Vec::new();
        if let Value::Array(nodes) = self.content()? {
            nodes.iter().for_each(|node| collect_blocks(node, &mut out));
        }
        Ok(out)
    }

    /// The pages this note links to, by a page chip or a document card: the `pageId` as written, how often, and the text
    /// around the first of these links (empty when the line has none).
    pub fn page_links(&self) -> Result<Vec<(String, u32, String)>, NoteError> {
        let mut links = BTreeMap::new();
        if let Value::Array(nodes) = self.content()? {
            nodes
                .iter()
                .for_each(|node| collect_links(node, "", &mut links));
        }
        let links = links.into_iter();
        Ok(links
            .map(|(page, (count, text))| (page, count, text))
            .collect())
    }

    /// Text only, one line per element that has text. An embed gives its title and its address, a picture its caption.
    pub fn plain_text(&self) -> Result<String, NoteError> {
        let mut lines: Vec<String> = Vec::new();
        for block in self.blocks()? {
            let written: &[&str] = match &*block.kind {
                "embedBlock" => &["title", "url"],
                "image" => &["caption"],
                _ => &[],
            };
            let written = written
                .iter()
                .filter_map(|name| block.attrs.get(*name)?.as_str());
            lines.extend(written.map(str::to_owned));
            lines.push(block.text);
        }
        lines.retain(|line| !line.is_empty());
        Ok(lines.join("\n"))
    }
}

/// Whether these bytes can be an update at all. For the bytes of this device's own editor, before they are stored: the
/// full check is far too slow for every key press (ADR-0003).
pub fn is_update(bytes: &[u8]) -> bool {
    bytes.len() <= MAX_OPERATION_BYTES
        && guard(|| Update::decode_v1(bytes).map_err(|e| NoteError::Decode(e.to_string()))).is_ok()
}

/// Whether an operation of the own editor only puts empty paragraphs into other blocks, for the caret. It is stored like any
/// other, but is not work on the note. True is certain; what is in doubt is an edit.
pub fn is_filling(bytes: &[u8]) -> bool {
    check::is_filling(bytes)
}

/// The text that is in operations which cannot be applied, in the order they arrived. One piece for each place where text
/// was written, a paragraph for example, as it read in the end: corrected and with what was deleted left out. Operations
/// whose bytes cannot be read are passed over.
pub fn text_of_operations<'a>(operations: impl IntoIterator<Item = &'a [u8]>) -> Vec<String> {
    let mut texts = check::outline(operations);
    texts.retain(|text| !text.trim().is_empty());
    texts
}

fn new_doc() -> Doc {
    // A new random client id per instance is the yrs default; `skip_gc` because of the
    // use-after-free reports with collection on; UTF-16 offsets to match JavaScript.
    let doc = Doc::with_options(Options {
        skip_gc: true,
        offset_kind: OffsetKind::Utf16,
        ..Options::default()
    });
    doc.get_or_insert_xml_fragment(FIELD);
    doc
}

/// Only for bytes that passed `check`.
fn open(updates: &[&[u8]]) -> Result<Doc, NoteError> {
    let doc = new_doc();
    for bytes in updates {
        let update = Update::decode_v1(bytes).map_err(|e| NoteError::Decode(e.to_string()))?;
        // One transaction each: typed characters are joined at the end of a transaction, and the
        // memory for that grows with the square of their number.
        doc.transact_mut()
            .apply_update(update)
            .map_err(|e| NoteError::Apply(e.to_string()))?;
    }
    let mut txn = doc.transact_mut();
    drain_pending(&mut txn)?;
    if txn.has_missing_updates() {
        return Err(NoteError::Incomplete);
    }
    drop(txn);
    Ok(doc)
}

fn clock_json(doc: &Doc) -> Value {
    let snapshot = doc.transact().snapshot();
    let mut inserted: Vec<(u64, u32)> = snapshot
        .state_map
        .iter()
        .map(|(client, clock)| (client.get(), *clock))
        .collect();
    inserted.sort_unstable();
    let mut deleted: Vec<(u64, u32, u32)> = snapshot
        .delete_set
        .iter()
        .flat_map(|(client, ranges)| ranges.iter().map(move |r| (client.get(), r.start, r.end)))
        .collect();
    deleted.sort_unstable();
    // Touching ranges are the same set of ids however they were split.
    deleted.dedup_by(|b, a| {
        a.0 == b.0 && a.2 == b.1 && {
            a.2 = b.2;
            true
        }
    });
    json!({ "inserted": inserted, "deleted": deleted })
}

/// Compares two documents node by node. Two whole trees from `content` would need several times the
/// memory of the note itself.
fn same_content(a: &Doc, b: &Doc) -> Result<bool, NoteError> {
    let (left, right) = (
        a.get_or_insert_xml_fragment(FIELD),
        b.get_or_insert_xml_fragment(FIELD),
    );
    let (a, b) = (a.transact(), b.transact());
    let mut mark_total = 0;
    same_nodes(
        (&a, &mut left.children(&a)),
        (&b, &mut right.children(&b)),
        1,
        &mut mark_total,
    )
}

type Nodes<'a, T> = (&'a T, &'a mut dyn Iterator<Item = XmlOut>);

/// Recursion is safe, and `content` works afterwards: both stop at `MAX_DEPTH`.
fn same_nodes<T: ReadTxn>(
    (a, left): Nodes<T>,
    (b, right): Nodes<T>,
    depth: usize,
    mark_total: &mut usize,
) -> Result<bool, NoteError> {
    for node in left {
        if depth > MAX_DEPTH {
            return Err(NoteError::TooDeep);
        }
        let same = match (node, right.next()) {
            (XmlOut::Element(x), Some(XmlOut::Element(y))) => {
                x.try_tag() == y.try_tag()
                    && attributes_json(a, &x) == attributes_json(b, &y)
                    && same_nodes(
                        (a, &mut x.children(a)),
                        (b, &mut y.children(b)),
                        depth + 1,
                        mark_total,
                    )?
            }
            (XmlOut::Text(x), Some(XmlOut::Text(y))) => {
                let runs = x.diff(a, YChange::identity);
                let marks = runs.iter().flat_map(|run| run.attributes.iter());
                *mark_total += marks
                    .flat_map(|marks| marks.values())
                    .map(mark_size)
                    .sum::<usize>();
                if *mark_total > MAX_MARKS {
                    return Err(NoteError::TooMuchMemory);
                }
                runs == y.diff(b, YChange::identity)
            }
            _ => false,
        };
        if !same {
            return Ok(false);
        }
    }
    Ok(right.next().is_none())
}

/// About what one mark takes in the tree that `content` builds.
fn mark_size(value: &Any) -> usize {
    match value {
        Any::String(s) => 100 + s.len(),
        Any::Map(map) => 400 + map.values().map(mark_size).sum::<usize>(),
        _ => 100,
    }
}

fn attributes_json<T: ReadTxn>(txn: &T, element: &XmlElementRef) -> Map<String, Value> {
    element
        .attributes(txn)
        .map(|(key, value)| (key.to_string(), out_json(value)))
        .collect()
}

/// yrs 0.28.2 can keep blocks pending although every predecessor has arrived, which hides their
/// text. Offering the pending part again integrates it; stop when a round changes nothing.
/// Known upstream as y-crdt #779, fixed by #780 after 0.28.2. Remove this when a release with the
/// fix passes the shuffle test in `tests/yjs_conformance.rs`.
fn drain_pending(txn: &mut TransactionMut) -> Result<(), NoteError> {
    let mut before = None;
    while txn.has_missing_updates() {
        let progress = Some(txn.snapshot());
        if progress == before {
            break;
        }
        before = progress;
        if let Some(pending) = txn.prune_pending() {
            txn.apply_update(pending)
                .map_err(|e| NoteError::Apply(e.to_string()))?;
        }
    }
    Ok(())
}

/// Text nodes come back as an array of runs, elements as one object.
fn flatten(value: Value) -> Vec<Value> {
    match value {
        Value::Array(runs) => runs,
        node => vec![node],
    }
}

fn node_json<T: ReadTxn>(txn: &T, node: &XmlOut, depth: usize) -> Result<Value, NoteError> {
    if depth > MAX_DEPTH {
        return Err(NoteError::TooDeep);
    }
    match node {
        XmlOut::Element(element) => {
            let attrs = attributes_json(txn, element);
            let children: Result<Vec<Value>, NoteError> = element
                .children(txn)
                .map(|child| node_json(txn, &child, depth + 1))
                .collect();
            let children: Vec<Value> = children?.into_iter().flat_map(flatten).collect();
            // `try_tag` because hostile bytes can hold an element without a name.
            let kind = element.try_tag().map_or("", |tag| tag.as_ref());
            Ok(json!({ "type": kind, "attrs": attrs, "content": children }))
        }
        XmlOut::Text(text) => Ok(Value::Array(
            text.diff(txn, YChange::identity)
                .into_iter()
                .map(|run| {
                    let marks: Map<String, Value> = run
                        .attributes
                        .into_iter()
                        .flat_map(|marks| marks.into_iter())
                        .map(|(key, value)| (key.to_string(), any_json(&value)))
                        .collect();
                    json!({ "text": out_json(run.insert), "marks": marks })
                })
                .collect(),
        )),
        XmlOut::Fragment(_) => Ok(json!({ "type": "", "attrs": {}, "content": [] })),
    }
}

fn collect_blocks(node: &Value, out: &mut Vec<Block>) {
    let (Some(kind), Some(children)) = (node["type"].as_str(), node["content"].as_array()) else {
        return;
    };
    let mut text = String::new();
    for child in children {
        if let Some(run) = child["text"].as_str() {
            text.push_str(run);
        } else if child["type"] == "hardBreak" {
            text.push('\n');
        }
    }
    out.push(Block {
        kind: kind.to_owned(),
        text,
        attrs: node["attrs"].as_object().cloned().unwrap_or_default(),
    });
    children.iter().for_each(|child| collect_blocks(child, out));
}

/// `around`: the text of the line that `node` is in, up to and from its place.
fn collect_links(node: &Value, around: &str, links: &mut BTreeMap<String, (u32, String)>) {
    if matches!(node["type"].as_str(), Some("pageChip" | "documentBlock"))
        && let Some(page) = node["attrs"]["pageId"].as_str()
    {
        let link = links.entry(page.to_owned()).or_default();
        if link.0 == 0 {
            link.1 = around.to_owned();
        }
        link.0 += 1;
    }
    let Some(children) = node["content"].as_array() else {
        return;
    };
    let run = |child: &Value| match child["text"].as_str() {
        Some(text) => text.to_owned(),
        None if child["type"] == "hardBreak" => " ".to_owned(),
        None => String::new(),
    };
    let line: String = children.iter().map(run).collect();
    let mut at = 0;
    for child in children {
        // From a little before the link; the chip itself has no text.
        let from = line[..at]
            .char_indices()
            .rev()
            .nth(59)
            .map_or(0, |(i, _)| i);
        let around: String = line[from..].chars().take(200).collect();
        collect_links(child, around.trim(), links);
        at += run(child).len();
    }
}

fn out_json(value: Out) -> Value {
    match value {
        Out::Any(any) => any_json(&any),
        _ => Value::Null,
    }
}

fn any_json(value: &Any) -> Value {
    match value {
        Any::Null | Any::Undefined => Value::Null,
        Any::Bool(b) => json!(b),
        // JavaScript has one number type: 1.0 and 1 are the same value there.
        Any::Number(n) => match n.as_i64() {
            Some(i) => json!(i),
            None => json!(n.as_f64()),
        },
        Any::String(s) => json!(s.as_ref()),
        Any::Buffer(bytes) => json!(bytes.as_ref()),
        Any::Array(items) => items.iter().map(any_json).collect(),
        Any::Map(map) => Value::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), any_json(value)))
                .collect(),
        ),
    }
}

#[cfg(test)]
mod tests;
