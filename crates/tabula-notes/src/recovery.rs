// SPDX-License-Identifier: AGPL-3.0-only
//! Finds what a merge swallowed (ADR-0003, "Lost-text recovery").
//!
//! Moving, joining or merging blocks deletes them and writes a copy. What another device typed into the old block at the
//! same time was never seen by whoever moved it, and goes with the old block. Nobody deleted it on purpose, so it is
//! offered back.

use serde_json::{Map, Value};
use yrs::branch::{Branch, BranchID};
use yrs::types::text::YChange;
use yrs::{
    Assoc, ID, IndexedSequence, Out, ReadTxn, Snapshot, Text, Transact, XmlFragment, XmlOut,
    XmlTextRef,
};

use crate::{FIELD, MAX_DEPTH, Note, NoteError, attributes_json, guard};

/// Something one side had and nobody sees after the merge.
#[derive(Debug, Clone, PartialEq)]
pub struct LostBlock {
    /// The element: `paragraph`, `homeworkBlock`, …
    pub kind: String,
    /// The lost characters. Empty for a block without text, such as homework or an image: then `attrs` say what it was.
    pub text: String,
    /// The whole text of the block as its writer saw it.
    pub block_text: String,
    pub attrs: Map<String, Value>,
}

/// Attributes that make a block something even without text.
const REFERENCES: [&str; 11] = [
    "inkId",
    "taskId",
    "attachmentId",
    "cardId",
    "examId",
    "quizId",
    "lessonId",
    "transcriptId",
    "pageId",
    "latex",
    "url",
];

fn is_object(attrs: &Map<String, Value>) -> bool {
    let has = |name: &&str| attrs.get(*name).is_some_and(|value| !value.is_null());
    REFERENCES.iter().any(has)
}

/// What is on neither side deleted on purpose and yet gone in `after`, in the order of each writer's document, `a`
/// first. `a` and `b` are the two sides before the merge, `after` the merged note once the editor has repaired it.
///
/// When unsure it lists: a false alarm costs less than lost homework. Not listed is what is still there next to the same
/// neighbours, because a move copies text.
pub fn lost_content(a: &Note, b: &Note, after: &Note) -> Result<Vec<LostBlock>, NoteError> {
    guard(|| {
        let merged = After::read(after)?;
        let mut lost: Vec<LostBlock> = Vec::new();
        for (writer, other) in [(a, b), (b, a)] {
            let other = other.doc.transact().snapshot();
            let root = writer.doc.get_or_insert_xml_fragment(FIELD);
            let txn = writer.doc.transact();
            let mut found = Vec::new();
            for node in root.children(&txn) {
                walk(&txn, &node, 1, &other, &merged, &mut found)?;
            }
            // Both sides can have had it, for example text that a repair removed.
            let from_first = lost.len();
            for item in found {
                if !lost[..from_first].contains(&item) {
                    lost.push(item);
                }
            }
        }
        Ok(lost)
    })
}

struct After {
    snapshot: Snapshot,
    /// The text of every block that has some.
    texts: Vec<String>,
    objects: Vec<(String, Map<String, Value>)>,
}

impl After {
    fn read(note: &Note) -> Result<Self, NoteError> {
        let blocks = note.blocks()?;
        let texts = blocks.iter().map(|block| block.text.clone());
        let objects = blocks.iter().filter(|block| is_object(&block.attrs));
        Ok(After {
            snapshot: note.doc.transact().snapshot(),
            texts: texts.filter(|text| !text.is_empty()).collect(),
            objects: objects
                .map(|block| (block.kind.clone(), without_id(&block.attrs)))
                .collect(),
        })
    }
}

fn without_id(attrs: &Map<String, Value>) -> Map<String, Value> {
    let mut attrs = attrs.clone();
    attrs.remove("blockId");
    attrs
}

fn id_of(branch: &Branch) -> Option<ID> {
    match branch.id() {
        BranchID::Nested(id) => Some(id),
        BranchID::Root(_) => None,
    }
}

/// Whether nobody meant to delete it: gone after the merge, and not deleted by the other side before it.
fn is_swallowed(id: &ID, other: &Snapshot, after: &After) -> bool {
    after.snapshot.delete_set.contains(id) && !other.delete_set.contains(id)
}

fn walk<T: ReadTxn>(
    txn: &T,
    node: &XmlOut,
    depth: usize,
    other: &Snapshot,
    after: &After,
    lost: &mut Vec<LostBlock>,
) -> Result<(), NoteError> {
    if depth > MAX_DEPTH {
        return Err(NoteError::TooDeep);
    }
    let XmlOut::Element(element) = node else {
        return Ok(());
    };
    let kind = element.try_tag().map_or("", |tag| tag.as_ref());
    let attrs = attributes_json(txn, element);
    if is_object(&attrs) {
        let bare = without_id(&attrs);
        let is_there = after.objects.iter().any(|(k, a)| k == kind && *a == bare);
        if !is_there && id_of(element.as_ref()).is_some_and(|id| is_swallowed(&id, other, after)) {
            lost.push(LostBlock {
                kind: kind.to_owned(),
                text: String::new(),
                block_text: String::new(),
                attrs: attrs.clone(),
            });
        }
    }
    for child in element.children(txn) {
        match &child {
            XmlOut::Text(text) => {
                let (whole, runs) = lost_runs(txn, text, other, after);
                lost.extend(runs.into_iter().map(|run| LostBlock {
                    kind: kind.to_owned(),
                    text: run,
                    block_text: whole.clone(),
                    attrs: attrs.clone(),
                }));
            }
            child => walk(txn, child, depth + 1, other, after, lost)?,
        }
    }
    Ok(())
}

/// The visible text of the node and the pieces of it that were swallowed.
fn lost_runs<T: ReadTxn>(
    txn: &T,
    text: &XmlTextRef,
    other: &Snapshot,
    after: &After,
) -> (String, Vec<String>) {
    let pieces = text.diff(txn, YChange::identity).into_iter();
    let whole: String = pieces
        .filter_map(|piece| match piece.insert {
            Out::Any(yrs::Any::String(text)) => Some(text.to_string()),
            _ => None,
        })
        .collect();
    // The usual case, and the only cheap one.
    if whole.trim().is_empty() || after.texts.iter().any(|there| there.contains(&whole)) {
        return (whole, Vec::new());
    }
    let characters: Vec<char> = whole.chars().collect();
    let mut swallowed = Vec::with_capacity(characters.len());
    let mut at = 0;
    for character in &characters {
        let index = text.sticky_index(txn, at, Assoc::After);
        let id = index.as_ref().and_then(|index| index.id());
        swallowed.push(id.is_some_and(|id| is_swallowed(id, other, after)));
        at += character.len_utf16() as u32;
    }
    let mut runs = Vec::new();
    let mut from = 0;
    while from < characters.len() {
        let is_lost = swallowed[from];
        let same = swallowed[from..]
            .iter()
            .take_while(|lost| **lost == is_lost);
        let to = from + same.count();
        let run: String = characters[from..to].iter().collect();
        if is_lost && !run.trim().is_empty() {
            let near = from.saturating_sub(5)..(to + 5).min(characters.len());
            let context: String = characters[near].iter().collect();
            if !after.texts.iter().any(|there| there.contains(&context)) {
                runs.push(run);
            }
        }
        from = to;
    }
    (whole, runs)
}
