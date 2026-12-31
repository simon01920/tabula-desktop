// SPDX-License-Identifier: AGPL-3.0-only
//! Two journals of this device that are never synced: the last edits, for undo and redo, and the values that an import
//! replaced.

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};
use tabula_core::mutations::{EditError, Editing, Stored, Undo};
use tabula_core::{
    Absence, AppSettings, BellSchedule, CalendarBreak, Database, EntityMeta, EntityType, Exam,
    Grade, Hlc, Json, JsonCodec, Lesson, Object, Record, ReminderRule, ScheduleOverride, Subject,
    TaskItem, Term, Timetable, Uuid,
};

use crate::error::{Result, StoreError};
use crate::notes::pages::{RecordType, Step};
use crate::store::{Change, meta};

const DAY_MS: i64 = 86_400_000;

/// Bounds of the edit journal. The newest edit stays even when it is larger than `MAX_BYTES` alone.
pub(crate) const MAX_EDITS: i64 = 50;
const MAX_BYTES: i64 = 8 << 20;
/// Bound of the replaced values, in whole imports. The newest import stays even when it is larger alone.
const MAX_OVERWRITTEN_BYTES: i64 = 16 << 20;
pub(crate) const EDIT_DAYS: i64 = 30;
pub(crate) const OVERWRITTEN_DAYS: i64 = 90;

/// A field of deleted-or-live. No record has a field with this name.
pub(crate) const IS_DELETED: &str = "meta.isDeleted";

/// A value that an import replaced.
#[derive(Clone, Debug, PartialEq)]
pub struct Overwritten {
    /// For `restore_overwritten`.
    pub number: i64,
    /// The import that replaced it.
    pub batch: i64,
    pub entity: RecordType,
    pub id: String,
    /// The child record that had the value: its collection and ID, for example `subtasks`.
    pub child: Option<(String, String)>,
    /// The JSON key, or `meta.isDeleted` when the import deleted the record or brought it back.
    pub field: String,
    /// `None`: the field was empty.
    pub lost: Option<Json>,
    pub at_ms: i64,
}

macro_rules! by_type {
    ($($type:ident),*) => {
        fn find(database: &Database, entity: EntityType, id: Uuid) -> Option<Object> {
            fn among<E: Stored>(records: &[E], id: Uuid) -> Option<Object> {
                let mut records = records.iter();
                Some(records.find(|record| record.id().uuid() == id)?.to_object())
            }
            match entity {
                EntityType::Settings => Some(database.settings.to_object()),
                $(<$type as tabula_core::Entity>::TYPE => among(<$type as Stored>::all(database), id),)*
            }
        }

        /// Puts a record in JSON form into an edit. Its metadata counts only for deleted or live.
        fn put(edit: &mut Editing, entity: EntityType, record: Object) -> Result<()> {
            let record = Json::Object(record);
            match entity {
                EntityType::Settings => {
                    let settings = AppSettings::from_json(&record)?;
                    edit.settings(|stored| *stored = settings)?;
                }
                $(<$type as tabula_core::Entity>::TYPE => edit.put(&$type::from_json(&record)?)?,)*
            }
            Ok(())
        }
    };
}
by_type!(
    Timetable,
    Subject,
    BellSchedule,
    Lesson,
    Term,
    CalendarBreak,
    ScheduleOverride,
    TaskItem,
    Exam,
    ReminderRule,
    Absence,
    Grade
);

fn child_of<'a>(children: Option<&'a Json>, id: Option<&Json>) -> Option<&'a Object> {
    let Some(Json::Array(children)) = children else {
        return None;
    };
    match children.iter().find(|child| child.get("id") == id)? {
        Json::Object(child) => Some(child),
        _ => None,
    }
}

fn is_deleted(record: &Object) -> bool {
    let meta = record.get("meta");
    meta.and_then(|meta| meta.get("isDeleted")) == Some(&Json::Bool(true))
}

fn set_deleted(record: &mut Object, is_deleted: bool) {
    if let Some(Json::Object(meta)) = record.get_mut("meta") {
        meta.insert("isDeleted".to_owned(), Json::Bool(is_deleted));
    }
}

/// An edit in the journal.
pub(crate) struct Entry {
    pub number: i64,
    pub edit: Journaled,
}

/// The way back of an edit.
pub(crate) enum Journaled {
    Planner(Undo),
    Notebook(Vec<Step>),
}

/// The key that tells a journaled edit of pages from an `Undo` of the core. Its value is the version.
const NOTEBOOK: &str = "notebook";

/// As it is stored; `None` when there is nothing to take back.
pub(crate) fn undo_text(undo: &Undo) -> Option<String> {
    (!undo.is_empty()).then(|| undo.to_json().to_canonical())
}

pub(crate) fn steps_text(steps: &[Step]) -> Option<String> {
    let step = |step: &Step| {
        let before = step.before.clone().map_or(Json::Null, Json::Object);
        Json::Object(Object::from([
            ("type".to_owned(), Json::from(step.kind.as_str())),
            ("before".to_owned(), before),
            ("after".to_owned(), Json::Object(step.after.clone())),
        ]))
    };
    let json = Json::Object(Object::from([
        (NOTEBOOK.to_owned(), Json::Int(1)),
        (
            "steps".to_owned(),
            Json::Array(steps.iter().map(step).collect()),
        ),
    ]));
    (!steps.is_empty()).then(|| json.to_canonical())
}

fn read(text: &str) -> Result<Journaled> {
    let json = Json::parse(text.as_bytes())?;
    if json.get(NOTEBOOK).is_none() {
        return Ok(Journaled::Planner(Undo::from_json(&json)?));
    }
    let step = |step: &Json| {
        let object = |key| match step.get(key) {
            Some(Json::Object(record)) => Some(record.clone()),
            _ => None,
        };
        let after = object("after")?;
        Some(Step {
            kind: RecordType::from_name(step.get("type")?.as_str()?)?,
            id: after.get("id")?.as_str()?.parse().ok()?,
            before: object("before"),
            after,
        })
    };
    let steps = match (json.get(NOTEBOOK), json.get("steps")) {
        (Some(Json::Int(1)), Some(Json::Array(steps))) => steps.iter().map(step).collect(),
        _ => None,
    };
    let damaged = || StoreError::Damaged(vec!["edit_journal.undo".to_owned()]);
    steps.map(Journaled::Notebook).ok_or_else(damaged)
}

const NEXT_UNDO: &str = "WHERE is_undone = 0 ORDER BY number DESC LIMIT 1";
const NEXT_REDO: &str = "WHERE is_undone = 1 ORDER BY number LIMIT 1";

/// The label of the edit to take back next, or with `is_undone` of the undo to take back next.
pub(crate) fn next_label(conn: &Connection, is_undone: bool) -> Result<Option<String>> {
    let which = if is_undone { NEXT_REDO } else { NEXT_UNDO };
    let query = format!("SELECT label FROM edit_journal {which}");
    Ok(conn.query_row(&query, [], |row| row.get(0)).optional()?)
}

pub(crate) fn next(conn: &Connection, is_undone: bool) -> Result<Option<Entry>> {
    let which = if is_undone { NEXT_REDO } else { NEXT_UNDO };
    let query = format!("SELECT number, undo FROM edit_journal {which}");
    let row: Option<(i64, String)> = conn
        .query_row(&query, [], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    let Some((number, undo)) = row else {
        return Ok(None);
    };
    let edit = read(&undo)?;
    Ok(Some(Entry { number, edit }))
}

/// Writes down an edit. What was undone before it cannot be repeated any more.
pub(crate) fn add_edit(
    tx: &Transaction<'_>,
    label: &str,
    undo: Option<String>,
    now_ms: i64,
    age_ms: i64,
) -> Result<()> {
    let Some(undo) = undo else {
        return Ok(());
    };
    tx.execute("DELETE FROM edit_journal WHERE is_undone = 1", [])?;
    tx.execute(
        "INSERT INTO edit_journal (label, edited_at_ms, age_ms, is_undone, undo) VALUES (?1, ?2, ?3, 0, ?4)",
        params![label, now_ms, age_ms, undo],
    )?;
    prune(tx, age_ms)
}

/// Marks an edit as undone or repeated. `undo` is that of the undo or the repetition; without one there is nothing left
/// that could be taken back.
pub(crate) fn turn(
    conn: &Connection,
    number: i64,
    is_undone: bool,
    undo: Option<String>,
) -> Result<()> {
    match undo {
        None => conn.execute("DELETE FROM edit_journal WHERE number = ?1", [number])?,
        Some(undo) => conn.execute(
            "UPDATE edit_journal SET is_undone = ?2, undo = ?3 WHERE number = ?1",
            params![number, is_undone, undo],
        )?,
    };
    Ok(())
}

/// Deletes what is older or more than the bounds allow. `age_ms` is the age clock. An entry ahead of it is from before
/// the clock began again with a new lock file; it counts from now on.
pub(crate) fn prune(conn: &Connection, age_ms: i64) -> Result<()> {
    conn.execute(
        "UPDATE edit_journal SET age_ms = ?1 WHERE age_ms > ?1",
        [age_ms],
    )?;
    conn.execute(
        "UPDATE import_batches SET age_ms = ?1 WHERE age_ms > ?1",
        [age_ms],
    )?;
    conn.execute(
        "DELETE FROM edit_journal WHERE age_ms < ?1 OR number NOT IN (
             SELECT number FROM (
                 SELECT number, row_number() OVER newest AS place, sum(octet_length(undo)) OVER newest AS size
                 FROM edit_journal WINDOW newest AS (ORDER BY number DESC)
             ) WHERE place = 1 OR (place <= ?2 AND size <= ?3)
         )",
        [age_ms - EDIT_DAYS * DAY_MS, MAX_EDITS, MAX_BYTES],
    )?;
    conn.execute(
        "DELETE FROM import_batches WHERE age_ms < ?1 OR number NOT IN (
             SELECT number FROM (
                 SELECT number, row_number() OVER newest AS place, sum(bytes) OVER newest AS size
                 FROM import_batches WINDOW newest AS (ORDER BY number DESC)
             ) WHERE place = 1 OR size <= ?2
         )",
        [age_ms - OVERWRITTEN_DAYS * DAY_MS, MAX_OVERWRITTEN_BYTES],
    )?;
    Ok(())
}

/// Writes down an import: every value of a stored record that `changes` replace, and the records they create.
pub(crate) fn add_import(
    tx: &Transaction<'_>,
    changes: &[Change],
    now_ms: i64,
    age_ms: i64,
) -> Result<()> {
    tx.execute(
        "INSERT INTO import_batches (at_ms, age_ms, bytes) VALUES (?1, ?2, 0)",
        [now_ms, age_ms],
    )?;
    let batch = tx.last_insert_rowid();
    let mut find = tx.prepare(
        "SELECT payload FROM entities WHERE type = ?1 AND (id = ?2 OR type = 'settings')",
    )?;
    let mut created =
        tx.prepare("INSERT INTO import_created (batch, type, id, sha256) VALUES (?1, ?2, ?3, ?4)")?;
    for change in changes {
        let kind = change.entity.as_str();
        let stored: Option<String> = find
            .query_row([kind, &change.id], |row| row.get(0))
            .optional()?;
        let Some(stored) = stored else {
            // Settings are never created or deleted, only stored for the first time.
            if change.entity == RecordType::Planner(EntityType::Settings) {
                continue;
            }
            let hash = Sha256::digest(change.record.to_canonical());
            created.execute(params![batch, kind, change.id, &hash[..]])?;
            continue;
        };
        let (Json::Object(old), Json::Object(new)) =
            (Json::parse(stored.as_bytes())?, &change.record)
        else {
            continue;
        };
        if old == *new || (is_deleted(&old) && is_deleted(new)) {
            continue;
        }
        let children = change.entity.child_collections();
        add_differences(tx, batch, change, None, &old, new, children)?;
        for collection in children {
            let Some(Json::Array(items)) = old.get(collection) else {
                continue;
            };
            for item in items {
                let id = item.get("id");
                if let (Json::Object(old), Some(new)) = (item, child_of(new.get(collection), id)) {
                    let id = id.and_then(Json::as_str).unwrap_or_default();
                    add_differences(tx, batch, change, Some((collection, id)), old, new, &[])?;
                }
            }
        }
    }
    // 200 bytes stand for the rest of a row and its index entry.
    tx.execute(
        "UPDATE import_batches SET bytes =
             (SELECT coalesce(sum(200 + coalesce(octet_length(lost), 0)), 0) FROM overwritten_values WHERE batch = ?1)
             + 200 * (SELECT count(*) FROM import_created WHERE batch = ?1)
         WHERE number = ?1",
        [batch],
    )?;
    tx.execute(
        "DELETE FROM import_batches WHERE number = ?1 AND bytes = 0",
        [batch],
    )?;
    prune(tx, age_ms)
}

fn add_differences(
    tx: &Transaction<'_>,
    batch: i64,
    change: &Change,
    child: Option<(&str, &str)>,
    old: &Object,
    new: &Object,
    children: &[&str],
) -> Result<()> {
    let mut insert = tx.prepare_cached(
        "INSERT INTO overwritten_values
             (batch, type, id, collection, child_id, field, lost, lost_clock, kept_clock)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    let lost_clocks: EntityMeta = meta(&Json::Object(old.clone()))?;
    let kept_clocks: EntityMeta = meta(&Json::Object(new.clone()))?;
    let mut add = |field: &str, lost: Option<&Json>, lost_clock: Hlc, kept_clock: Hlc| {
        insert.execute(params![
            batch,
            change.entity.as_str(),
            change.id,
            child.map(|(collection, _)| collection),
            child.map(|(_, id)| id),
            field,
            lost.map(Json::to_canonical),
            lost_clock.to_string(),
            kept_clock.to_string()
        ])
    };
    let only_new = new.keys().filter(|key| !old.contains_key(key));
    for key in old.keys().chain(only_new) {
        let is_field = key != "id" && key != "meta" && !children.contains(&key.as_str());
        if is_field && old.get(key) != new.get(key) {
            let (lost, kept) = (lost_clocks.clock(key), kept_clocks.clock(key));
            add(key, old.get(key), lost, kept)?;
        }
    }
    if is_deleted(old) != is_deleted(new) {
        let lost = Json::Bool(is_deleted(old));
        let (lost_clock, kept_clock) = (lost_clocks.updated_at, kept_clocks.updated_at);
        add(IS_DELETED, Some(&lost), lost_clock, kept_clock)?;
    }
    Ok(())
}

/// All replaced values, or the one with this number.
pub(crate) fn overwritten(conn: &Connection, number: Option<i64>) -> Result<Vec<Overwritten>> {
    let mut statement = conn.prepare(
        "SELECT v.number, v.type, v.id, v.collection, v.child_id, v.field, v.lost, b.at_ms, v.batch
         FROM overwritten_values v JOIN import_batches b ON b.number = v.batch
         WHERE v.number BETWEEN ?1 AND ?2 ORDER BY v.number DESC",
    )?;
    let mut rows = statement.query([number.unwrap_or(0), number.unwrap_or(i64::MAX)])?;
    let mut found = Vec::new();
    while let Some(row) = rows.next()? {
        let kind: String = row.get(1)?;
        let lost: Option<String> = row.get(6)?;
        let (collection, child): (Option<String>, Option<String>) = (row.get(3)?, row.get(4)?);
        found.push(Overwritten {
            number: row.get(0)?,
            batch: row.get(8)?,
            entity: RecordType::from_name(&kind).ok_or(StoreError::UnknownRecordType(kind))?,
            id: row.get(2)?,
            child: collection.zip(child),
            field: row.get(5)?,
            lost: lost.map(|text| Json::parse(text.as_bytes())).transpose()?,
            at_ms: row.get(7)?,
        });
    }
    Ok(found)
}

/// Gives the field its lost value again, as an edit.
pub(crate) fn put_back(edit: &mut Editing, entity: EntityType, value: &Overwritten) -> Result<()> {
    let mut record = find(edit.database(), entity, value.id.parse()?)
        .ok_or(StoreError::NoSuchEntry(value.number))?;
    if value.field != IS_DELETED && is_deleted(&record) {
        return Err(StoreError::Edit(EditError::Deleted {
            entity,
            id: value.id.parse()?,
        }));
    }
    let target = match &value.child {
        None => Some(&mut record),
        Some((collection, id)) => match record.get_mut(collection) {
            Some(Json::Array(items)) => items.iter_mut().find_map(|item| match item {
                Json::Object(child) if child.get("id").and_then(Json::as_str) == Some(id) => {
                    Some(child)
                }
                _ => None,
            }),
            _ => None,
        },
    };
    let target = target.ok_or(StoreError::NoSuchEntry(value.number))?;
    match &value.lost {
        Some(lost) if value.field == IS_DELETED => {
            set_deleted(target, *lost == Json::Bool(true));
        }
        Some(lost) => {
            target.insert(value.field.clone(), lost.clone());
        }
        None => {
            target.remove(&value.field);
        }
    }
    put(edit, entity, record)
}
