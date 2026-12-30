// SPDX-License-Identifier: MIT OR Apache-2.0
//! Undo as an edit of its own.

use super::{ChangedRecord, EditError, Editing};
use crate::json::{DecodeError, Json, JsonCodec, Object};
use crate::model::{EntityType, Uuid, closed_vocabulary, record_id};
use crate::sync::StampError;

/// How to take an edit back. It is an edit like any other, with a new clock, and taking *it* back repeats the first one.
///
/// Only what the edit did is undone. A field that has been changed since, here or on another device, keeps its newer
/// value. Records that the edit created are deleted, those it deleted come back. A record that has been deleted since stays
/// deleted.
///
/// The JSON form is for the undo list of this device: `{"version":1,"steps":[{"type","before","after","unlinked"}]}`. It
/// holds the records in full, so it is as private as they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Undo {
    steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq)]
struct Step {
    entity: EntityType,
    before: Option<Object>,
    after: Object,
    /// See [`Editing::unlinked`]; the link comes back.
    is_unlinked: bool,
}

impl Undo {
    pub(super) fn add(
        &mut self,
        entity: EntityType,
        before: Option<Object>,
        after: Object,
        is_unlinked: bool,
    ) {
        self.steps.push(Step {
            entity,
            before,
            after,
            is_unlinked,
        });
    }

    /// Whether there is nothing to take back.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

const VERSION: i64 = 1;

impl JsonCodec for Undo {
    fn to_json(&self) -> Json {
        let steps = self.steps.iter().map(|step| {
            let mut json = Object::from([
                ("type".to_owned(), step.entity.to_json()),
                ("after".to_owned(), Json::Object(step.after.clone())),
            ]);
            if let Some(before) = &step.before {
                json.insert("before".to_owned(), Json::Object(before.clone()));
            }
            if step.is_unlinked {
                json.insert("unlinked".to_owned(), Json::Bool(true));
            }
            Json::Object(json)
        });
        Json::Object(Object::from([
            ("version".to_owned(), Json::Int(VERSION)),
            ("steps".to_owned(), Json::Array(steps.collect())),
        ]))
    }

    /// Refuses other versions, and records that this crate cannot read.
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        if json.get("version") != Some(&Json::Int(VERSION)) {
            return Err(DecodeError::invalid("an undo of another version"));
        }
        let Some(Json::Array(steps)) = json.get("steps") else {
            return Err(DecodeError::invalid("an undo without steps"));
        };
        let step = |json: &Json| {
            let entity = json.get("type").and_then(Json::as_str);
            let entity = entity.and_then(EntityType::from_name);
            let entity = entity.ok_or_else(|| DecodeError::invalid("not a type of record"))?;
            let record = |json: &Json| {
                let record = json.object()?.clone();
                match ChangedRecord::read(entity, &record) {
                    Err(EditError::Stamping(StampError::Malformed(error))) => Err(error),
                    _ => Ok(record),
                }
            };
            Ok(Step {
                entity,
                before: json.get("before").map(record).transpose()?,
                after: record(json.get("after").unwrap_or(&Json::Null))?,
                is_unlinked: json.get("unlinked") == Some(&Json::Bool(true)),
            })
        };
        let steps = steps.iter().map(step).collect::<Result<_, DecodeError>>()?;
        Ok(Undo { steps })
    }
}

closed_vocabulary! {
    /// Why an undo leaves a record, or a part of it, as it is.
    SkipReason {
        /// Deleted since: it stays deleted.
        DeletedSince = "deletedSince",
        /// A part has changed since: some fields have a newer value, which stays, or a subtask that the edit changed was
        /// deleted, which it stays. The rest goes back.
        ChangedSince = "changedSince",
        /// It is not in the database.
        Missing = "missing",
    }
}

/// What an undo did not take back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Skipped {
    pub entity: EntityType,
    pub id: Uuid,
    pub reason: SkipReason,
}

/// Takes an earlier edit back, and says what it left as it is. The caller must tell the user: the rest went back, also
/// where it now refers to a deleted record (then [`Applied::warnings`](super::Applied::warnings) has it).
pub fn undo(edit: &mut Editing, undo: &Undo) -> Result<Vec<Skipped>, EditError> {
    edit.whole(|edit| take_back(edit, undo))
}

fn take_back(edit: &mut Editing, undo: &Undo) -> Result<Vec<Skipped>, EditError> {
    let mut skipped = Vec::new();
    for step in &undo.steps {
        let id = record_id(&step.after)
            .and_then(str::parse::<Uuid>)
            .map_err(|error| EditError::Stamping(error.into()))?;
        let mut skip = |reason| {
            let entity = step.entity;
            skipped.push(Skipped { entity, id, reason });
        };
        let Some(stored) = ChangedRecord::find(&edit.database, step.entity, id) else {
            skip(SkipReason::Missing);
            continue;
        };
        if stored.is_deleted() && !is_deleted(&step.after) {
            skip(SkipReason::DeletedSince);
            continue;
        }
        let children = step.entity.child_collections();
        let (before, stored) = (step.before.as_ref(), stored.to_object());
        let (reverted, is_whole) = revert(before, &step.after, stored, children);
        if !is_whole {
            skip(SkipReason::ChangedSince);
        }
        if step.is_unlinked {
            edit.unlinked.insert(id);
        }
        if let Some(before) = &step.before {
            edit.earlier.push(ChangedRecord::read(step.entity, before)?);
        }
        ChangedRecord::put(edit, step.entity, &reverted)?;
    }
    Ok(skipped)
}

/// Fields that only make sense together: they go back together or not at all.
const TOGETHER: [[&str; 2]; 2] = [["start", "end"], ["due", "linkedLesson"]];

/// `now` without the changes from `before` to `after`, and whether all of them went back: false when a newer value stays.
fn revert(
    before: Option<&Object>,
    after: &Object,
    now: Object,
    children: &[&str],
) -> (Object, bool) {
    let mut result = now.clone();
    let mut is_whole = true;
    let is_current = |key: &String| {
        let group = TOGETHER.iter().find(|group| group.contains(&key.as_str()));
        match group {
            Some(group) => group.iter().all(|key| now.get(key) == after.get(key)),
            None => now.get(key) == after.get(key),
        }
    };
    if let Some(before) = before {
        for key in before.keys().chain(after.keys()) {
            let is_field = key != "id" && key != "meta" && !children.contains(&key.as_str());
            if is_field && before.get(key) != after.get(key) {
                if !is_current(key) {
                    is_whole &= now.get(key) == before.get(key);
                    continue;
                }
                match before.get(key) {
                    Some(value) => result.insert(key.clone(), value.clone()),
                    None => result.remove(key),
                };
            }
        }
        for collection in children {
            let (reverted, are_whole) = revert_children(
                before.get(collection),
                after.get(collection),
                now.get(collection),
            );
            is_whole &= are_whole;
            if now.contains_key(collection) {
                result.insert((*collection).to_owned(), reverted);
            }
        }
    }
    let was_deleted = before.is_none_or(is_deleted);
    if was_deleted != is_deleted(after)
        && let Some(Json::Object(meta)) = result.get_mut("meta")
    {
        meta.insert("isDeleted".to_owned(), Json::Bool(was_deleted));
    }
    (result, is_whole)
}

fn revert_children(
    before: Option<&Json>,
    after: Option<&Json>,
    now: Option<&Json>,
) -> (Json, bool) {
    let find = |children: Option<&Json>, id: &Json| -> Option<Object> {
        let Some(Json::Array(children)) = children else {
            return None;
        };
        let child = children.iter().find(|child| child.get("id") == Some(id))?;
        child.object().ok().cloned()
    };
    let Some(Json::Array(now)) = now else {
        return (Json::Array(Vec::new()), true);
    };
    let mut are_whole = true;
    let reverted = now.iter().map(|child| {
        let (Ok(child), Some(id)) = (child.object(), child.get("id")) else {
            return child.clone();
        };
        match find(after, id) {
            Some(after) => {
                let before = find(before, id);
                let is_gone = is_deleted(child) && !is_deleted(&after);
                are_whole &= !(is_gone && before.as_ref().is_some_and(|old| differ(old, &after)));
                let (child, is_whole) = revert(before.as_ref(), &after, child.clone(), &[]);
                are_whole &= is_whole;
                Json::Object(child)
            }
            None => Json::Object(child.clone()),
        }
    });
    let reverted = Json::Array(reverted.collect());
    (reverted, are_whole)
}

/// Whether two states of a child differ in more than their metadata.
fn differ(a: &Object, b: &Object) -> bool {
    let mut keys = a.keys().chain(b.keys());
    keys.any(|key| key != "meta" && a.get(key) != b.get(key))
}

fn is_deleted(record: &Object) -> bool {
    let meta = record.get("meta");
    meta.and_then(|meta| meta.get("isDeleted")) == Some(&Json::Bool(true))
}
