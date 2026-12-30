// SPDX-License-Identifier: MIT OR Apache-2.0
//! Merge of two replicas.
//!
//! # Invariants
//!
//! For canonical records written by [`stamp`](super::stamp) (and unknown root values of one shape per key) the merge
//! is **commutative, associative and idempotent**. Devices that exchange states in any order, any number of times,
//! end with the same bytes.
//!
//! 1. Every top-level key except `id` and `meta` is a field. Its clock is `fieldClocks[key]`, else `createdAt`. The
//!    greater clock wins. An absent key is a value: a removal can win.
//! 2. Equal clocks with different values: the value with the greater canonical bytes wins, and an absent one loses.
//! 3. Child records (`subtasks`, `attachments`) are united by ID and merged by rules 1, 2 and 4. A child on one side
//!    only is kept unchanged. Any other array or map is one field.
//! 4. The result is deleted if and only if the newest delete clock is at least the newest live clock, both read from
//!    `updatedAt`. A later edit revives a record. Fields merge while deleted, so nothing is lost for a restore.
//! 5. `createdAt`, `updatedAt` and every field clock become the later one. Clocks equal to `createdAt` are omitted.
//!    A merge never issues a timestamp.
//! 6. Unknown keys follow the same rules, so data of newer versions merges correctly here.
//! 7. A record on one side only, or equal on both, is kept unchanged. Copies of one ID within a replica are damaged
//!    data; they are merged with each other first, so their order never matters. Copies of a child are merged only
//!    when their task is, as on mobile.
//! 8. "Equal" means equal bytes. Text is not normalised, see "Known differences" in the README.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::json::{DecodeError, Json, JsonCodec, Object};
use crate::model::{
    Database, Entity, EntityMeta, Hlc, Id, SETTINGS_ID, is_record_array, record_id,
    with_collections,
};

/// Why two records cannot be merged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeError {
    /// They are not versions of the same record.
    DifferentIds,
    /// The databases have different schema versions. Bring both to the current one first.
    DifferentSchemaVersions,
    /// One is not a record: no `id` or no valid `meta`.
    Malformed(DecodeError),
}

impl From<DecodeError> for MergeError {
    fn from(error: DecodeError) -> Self {
        MergeError::Malformed(error)
    }
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MergeError::DifferentIds => f.write_str("the records have different IDs"),
            MergeError::DifferentSchemaVersions => {
                f.write_str("the databases have different schema versions")
            }
            MergeError::Malformed(error) => write!(f, "malformed record: {error}"),
        }
    }
}

impl std::error::Error for MergeError {}

/// Merges two versions of an entity.
pub fn merge_entities<E: Entity>(a: &E, b: &E) -> Result<E, MergeError> {
    let merged = merge_records(&a.to_object(), &b.to_object(), E::TYPE.child_collections())?;
    Ok(E::from_json(&Json::Object(merged))?)
}

/// Merges two versions of a record in JSON form, also of a type this crate does not know. IDs are compared as text.
pub fn merge_records(
    a: &Object,
    b: &Object,
    child_collections: &[&str],
) -> Result<Object, MergeError> {
    let id = record_id(a)?;
    if id != record_id(b)? {
        return Err(MergeError::DifferentIds);
    }
    let (meta_a, meta_b) = (EntityMeta::of_record(a)?, EntityMeta::of_record(b)?);
    let mut keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    keys.extend(meta_a.field_clocks.keys().chain(meta_b.field_clocks.keys()));

    let mut merged = Object::from([("id".to_owned(), Json::from(id))]);
    let mut field_clocks = BTreeMap::new();
    for key in keys
        .into_iter()
        .filter(|key| *key != "id" && *key != "meta")
    {
        let (clock_a, clock_b) = (meta_a.clock(key), meta_b.clock(key));
        field_clocks.insert(key.clone(), clock_a.max(clock_b));
        let value = if child_collections.contains(&key.as_str()) {
            Some(merge_record_arrays(a.get(key), b.get(key))?)
        } else {
            newer((a.get(key), clock_a), (b.get(key), clock_b)).cloned()
        };
        if let Some(value) = value {
            merged.insert(key.clone(), value);
        }
    }

    // The side with the later `updatedAt` decides; a delete wins a tie.
    let is_deleted = (meta_a.updated_at, meta_a.is_deleted)
        .max((meta_b.updated_at, meta_b.is_deleted))
        .1;
    let meta = EntityMeta {
        created_at: meta_a.created_at.max(meta_b.created_at),
        updated_at: meta_a.updated_at.max(meta_b.updated_at),
        is_deleted,
        field_clocks,
    };
    merged.insert("meta".to_owned(), meta.canonical().to_json());
    Ok(merged)
}

fn newer<'a>(a: (Option<&'a Json>, Hlc), b: (Option<&'a Json>, Hlc)) -> Option<&'a Json> {
    if a.1 != b.1 {
        return if a.1 > b.1 { a.0 } else { b.0 };
    }
    match (a.0, b.0) {
        (Some(a), Some(b)) => Some(greater(a, b)),
        (a, b) => a.or(b),
    }
}

/// The value with the greater canonical bytes.
fn greater<'a>(a: &'a Json, b: &'a Json) -> &'a Json {
    if a == b || a.to_canonical() >= b.to_canonical() {
        a
    } else {
        b
    }
}

/// Unites two arrays of records by ID. Written in the order of `sortIndex`, then ID.
fn merge_record_arrays(a: Option<&Json>, b: Option<&Json>) -> Result<Json, MergeError> {
    let mut by_id: BTreeMap<&str, Object> = BTreeMap::new();
    for side in [a, b] {
        let Some(Json::Array(items)) = side else {
            continue;
        };
        for item in items {
            let record = item.object()?;
            let id = record_id(record)?;
            let joined = match by_id.get(id) {
                Some(other) if other == record => continue,
                Some(other) => merge_records(other, record, &[])?,
                None => record.clone(),
            };
            by_id.insert(id, joined);
        }
    }
    let mut records: Vec<Object> = by_id.into_values().collect();
    records.sort_by_key(|record| {
        let sort_index = record
            .get("sortIndex")
            .and_then(|index| i64::from_json(index).ok());
        sort_index.unwrap_or(i64::MIN)
    });
    Ok(Json::Array(records.into_iter().map(Json::Object).collect()))
}

/// Merges two databases of the same schema version, including settings and unknown root arrays.
///
/// Afterwards let the clock [`receive`](super::HybridLogicalClock::receive) the
/// [`latest_timestamp`](Database::latest_timestamp) of the other side, and run
/// [`clean_up_after_merge`](super::clean_up_after_merge).
pub fn merge_databases(a: &Database, b: &Database) -> Result<Database, MergeError> {
    if a.schema_version != b.schema_version {
        return Err(MergeError::DifferentSchemaVersions);
    }
    let (mut settings_a, mut settings_b) = (a.settings.clone(), b.settings.clone());
    if settings_a.id != settings_b.id {
        let known = [settings_a.id, settings_b.id].contains(&SETTINGS_ID);
        let id = if known {
            SETTINGS_ID
        } else {
            settings_a.id.min(settings_b.id)
        };
        (settings_a.id, settings_b.id) = (id, id);
    }
    macro_rules! records {
        ($($field:ident),*) => {
            Database {
                schema_version: a.schema_version,
                settings: join(settings_a, &settings_b)?,
                $($field: merge_collections(&a.$field, &b.$field)?,)*
                extra: merge_root(&a.extra, &b.extra)?,
            }
        };
    }
    Ok(with_collections!(records))
}

fn join<E: Entity>(a: E, b: &E) -> Result<E, MergeError> {
    if a == *b {
        Ok(a)
    } else {
        merge_entities(&a, b)
    }
}

fn merge_collections<E: Entity>(a: &[E], b: &[E]) -> Result<Vec<E>, MergeError> {
    let mut left = by_id(a)?;
    for (id, record) in by_id(b)? {
        let joined = match left.remove(&id) {
            Some(other) => join(other, &record)?,
            None => record,
        };
        left.insert(id, joined);
    }
    Ok(left.into_values().collect())
}

fn by_id<E: Entity>(records: &[E]) -> Result<BTreeMap<Id<E>, E>, MergeError> {
    let mut result = BTreeMap::new();
    for record in records {
        let joined = match result.remove(&record.id()) {
            Some(other) => join(other, record)?,
            None => record.clone(),
        };
        result.insert(record.id(), joined);
    }
    Ok(result)
}

/// Unknown root keys have no clocks. Arrays of records are united like children; of other values the one with the
/// greater bytes stays.
fn merge_root(a: &Object, b: &Object) -> Result<Object, MergeError> {
    let mut merged = a.filtered(|key| !Database::is_root_key(key));
    for (key, value) in b.iter().filter(|(key, _)| !Database::is_root_key(key)) {
        let joined = match a.get(key) {
            None => value.clone(),
            Some(other) if other == value => continue,
            Some(other) if is_record_array(other) && is_record_array(value) => {
                merge_record_arrays(Some(other), Some(value))?
            }
            Some(other) => greater(other, value).clone(),
        };
        merged.insert(key.clone(), joined);
    }
    Ok(merged)
}
