// SPDX-License-Identifier: MIT OR Apache-2.0
//! Stamps local edits. Every local change goes through here; the merge relies on it.
//!
//! One mutation gets one timestamp, newer than everything in the old version, on exactly the changed fields.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::HybridLogicalClock;
use crate::json::{DecodeError, Json, JsonCodec, Object};
use crate::model::{AttachmentRef, Entity, EntityMeta, Hlc, Record, Subtask, record_id};

/// Why an edit cannot be stamped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StampError {
    /// The new version has another ID than the old one.
    DifferentIds,
    /// A record in JSON form without `id` or valid `meta`. Does not happen for records of this crate.
    Malformed(DecodeError),
}

impl From<DecodeError> for StampError {
    fn from(error: DecodeError) -> Self {
        StampError::Malformed(error)
    }
}

impl fmt::Display for StampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StampError::DifferentIds => f.write_str("the edit changes the record's ID"),
            StampError::Malformed(error) => write!(f, "malformed record: {error}"),
        }
    }
}

impl std::error::Error for StampError {}

/// Returns `new` with the metadata of an edit of `old`, or of a creation when `old` is `None`.
///
/// - Of `new.meta` only `is_deleted` counts, for children too.
/// - A child missing in `new` becomes a tombstone; tombstones missing in `new` are kept.
/// - An unknown key missing in `new` is kept from `old`: a form that never saw it must not erase it. So this function
///   cannot remove one.
/// - Without a change the result is `old` and the clock does not move.
pub fn stamp<E: Entity>(
    old: Option<&E>,
    new: &E,
    clock: &mut HybridLogicalClock,
    now_ms: i64,
) -> Result<E, StampError> {
    let base = if old.is_none() {
        new.creation_base()
    } else {
        None
    };
    let old = old.or(base.as_ref());
    let old_object = old.map(E::to_object);
    let mut object = new.to_object();
    if let Some(old) = &old_object {
        keep_unknown(old, &mut object, E::FIELD_KEYS);
        for collection in E::TYPE.child_collections() {
            let known = if *collection == "subtasks" {
                Subtask::FIELD_KEYS
            } else {
                AttachmentRef::FIELD_KEYS
            };
            let stored = items(old.get(collection))
                .iter()
                .filter_map(|child| child.object().ok());
            let stored: BTreeMap<_, _> =
                stored.map(|child| (record_id(child).ok(), child)).collect();
            for child in children_mut(object.get_mut(collection)) {
                if let Some(before) = stored.get(&record_id(child).ok()) {
                    keep_unknown(before, child, known);
                }
            }
        }
    }
    let stamped = stamp_changes(
        old_object.as_ref(),
        object,
        E::TYPE.child_collections(),
        clock,
        now_ms,
    )?;
    match (stamped, old) {
        (None, Some(old)) => Ok(old.clone()),
        (stamped, _) => Ok(E::from_json(&Json::Object(stamped.unwrap_or_default()))?),
    }
}

/// [`stamp`] for a record in JSON form, of a type this crate does not know. The caller knows every key here, so a key
/// missing in `new` is a removal.
///
/// `new` may lack `meta`, and that means "not deleted": **an edit of a deleted record without `meta` revives it.** Keep
/// the old `meta` in `new` to leave a deleted record deleted.
pub fn stamp_record(
    old: Option<&Object>,
    new: &Object,
    child_collections: &[&str],
    clock: &mut HybridLogicalClock,
    now_ms: i64,
) -> Result<Object, StampError> {
    let stamped = stamp_changes(old, new.clone(), child_collections, clock, now_ms)?;
    Ok(stamped.or_else(|| old.cloned()).unwrap_or_default())
}

/// The stamped record, or `None` when nothing changed.
fn stamp_changes(
    old: Option<&Object>,
    mut new: Object,
    child_collections: &[&str],
    clock: &mut HybridLogicalClock,
    now_ms: i64,
) -> Result<Option<Object>, StampError> {
    let id = record_id(&new)?;
    let Some(old) = old else {
        let time = clock.tick(now_ms);
        created(&mut new, time);
        for collection in child_collections {
            for child in children_mut(new.get_mut(collection)) {
                created(child, time);
            }
        }
        return Ok(Some(new));
    };
    if record_id(old)? != id {
        return Err(StampError::DifferentIds);
    }

    // Find the changes first: the clock must not move when there are none.
    let meta = EntityMeta::of_record(old)?;
    let is_deleted = wants_deleted(&new);
    let mut changed = changed_keys(old, &new, child_collections);
    let mut newest = meta.latest();
    let mut plans = Vec::new();
    for collection in child_collections {
        let plan = plan_children(old.get(collection), new.get(collection))?;
        newest = newest.max(plan.newest);
        if plan
            .children
            .iter()
            .any(|child| !matches!(child, Child::Unchanged(_)))
        {
            changed.insert((*collection).to_owned());
        }
        plans.push((*collection, plan.children));
    }
    if changed.is_empty() && meta.is_deleted == is_deleted {
        return Ok(None);
    }

    let time = clock.receive(newest, now_ms);
    let stamped: Vec<(&str, Vec<Json>)> = plans
        .into_iter()
        .map(|(collection, children)| {
            (
                collection,
                children
                    .into_iter()
                    .map(|child| Json::Object(child.stamped(time)))
                    .collect(),
            )
        })
        .collect();
    for (collection, children) in stamped {
        // An absent collection stays absent.
        if new.contains_key(collection) || !children.is_empty() {
            new.insert(collection.to_owned(), Json::Array(children));
        }
    }
    edited(&mut new, meta, &changed, is_deleted, time);
    Ok(Some(new))
}

/// Turns `entity` into a tombstone.
pub fn delete<E: Entity>(
    entity: &E,
    clock: &mut HybridLogicalClock,
    now_ms: i64,
) -> Result<E, StampError> {
    set_deleted(entity, true, clock, now_ms)
}

/// Brings a tombstone back; wins over the delete on every device.
pub fn restore<E: Entity>(
    entity: &E,
    clock: &mut HybridLogicalClock,
    now_ms: i64,
) -> Result<E, StampError> {
    set_deleted(entity, false, clock, now_ms)
}

fn set_deleted<E: Entity>(
    entity: &E,
    is_deleted: bool,
    clock: &mut HybridLogicalClock,
    now_ms: i64,
) -> Result<E, StampError> {
    let mut new = entity.clone();
    new.meta_mut().is_deleted = is_deleted;
    stamp(Some(entity), &new, clock, now_ms)
}

/// Of the metadata a caller passes only this counts.
fn wants_deleted(record: &Object) -> bool {
    record.get("meta").and_then(|meta| meta.get("isDeleted")) == Some(&Json::Bool(true))
}

fn created(record: &mut Object, time: Hlc) {
    let meta = EntityMeta {
        is_deleted: wants_deleted(record),
        ..EntityMeta::created(time)
    };
    record.insert("meta".to_owned(), meta.to_json());
}

fn edited(
    record: &mut Object,
    mut meta: EntityMeta,
    changed: &BTreeSet<String>,
    is_deleted: bool,
    time: Hlc,
) {
    meta.field_clocks
        .extend(changed.iter().map(|key| (key.clone(), time)));
    meta.updated_at = time;
    meta.is_deleted = is_deleted;
    record.insert("meta".to_owned(), meta.canonical().to_json());
}

fn keep_unknown(old: &Object, new: &mut Object, known: &[&str]) {
    for (key, value) in old.iter() {
        if !known.contains(&key.as_str()) && !new.contains_key(key) {
            new.insert(key.clone(), value.clone());
        }
    }
}

fn changed_keys(old: &Object, new: &Object, child_collections: &[&str]) -> BTreeSet<String> {
    let is_field = |key: &&String| {
        *key != "id" && *key != "meta" && !child_collections.contains(&key.as_str())
    };
    let keys = old.keys().chain(new.keys()).filter(is_field);
    keys.filter(|key| old.get(key) != new.get(key))
        .cloned()
        .collect()
}

fn items(collection: Option<&Json>) -> &[Json] {
    match collection {
        Some(Json::Array(items)) => items,
        _ => &[],
    }
}

fn children_mut(collection: Option<&mut Json>) -> impl Iterator<Item = &mut Object> {
    let items = match collection {
        Some(Json::Array(items)) => items.as_mut_slice(),
        _ => &mut [],
    };
    items.iter_mut().filter_map(|item| match item {
        Json::Object(child) => Some(child),
        _ => None,
    })
}

enum Child<'a> {
    Unchanged(&'a Object),
    Created(&'a Object),
    Edited {
        record: &'a Object,
        meta: EntityMeta,
        changed: BTreeSet<String>,
        is_deleted: bool,
    },
}

impl Child<'_> {
    fn stamped(self, time: Hlc) -> Object {
        match self {
            Child::Unchanged(record) => record.clone(),
            Child::Created(record) => {
                let mut record = record.clone();
                created(&mut record, time);
                record
            }
            Child::Edited {
                record,
                meta,
                changed,
                is_deleted,
            } => {
                let mut record = record.clone();
                edited(&mut record, meta, &changed, is_deleted, time);
                record
            }
        }
    }
}

struct Plan<'a> {
    children: Vec<Child<'a>>,
    /// The newest timestamp among the old children.
    newest: Hlc,
}

/// Compares the children of both versions by ID.
fn plan_children<'a>(
    old: Option<&'a Json>,
    new: Option<&'a Json>,
) -> Result<Plan<'a>, DecodeError> {
    let mut plan = Plan {
        children: Vec::new(),
        newest: Hlc::ZERO,
    };
    let mut stored = BTreeMap::new();
    for child in items(old) {
        let child = child.object()?;
        let meta = EntityMeta::of_record(child)?;
        plan.newest = plan.newest.max(meta.latest());
        stored.insert(record_id(child)?, (child, meta));
    }
    let mut seen = BTreeSet::new();
    for child in items(new) {
        let child = child.object()?;
        let id = record_id(child)?;
        if !seen.insert(id) {
            continue;
        }
        plan.children.push(match stored.remove(id) {
            None => Child::Created(child),
            Some((before, meta)) => {
                let is_deleted = wants_deleted(child);
                let changed = changed_keys(before, child, &[]);
                if changed.is_empty() && is_deleted == meta.is_deleted {
                    Child::Unchanged(before)
                } else {
                    Child::Edited {
                        record: child,
                        meta,
                        changed,
                        is_deleted,
                    }
                }
            }
        });
    }
    for (record, meta) in stored.into_values() {
        plan.children.push(if meta.is_deleted {
            Child::Unchanged(record)
        } else {
            Child::Edited {
                record,
                meta,
                changed: BTreeSet::new(),
                is_deleted: true,
            }
        });
    }
    Ok(plan)
}
