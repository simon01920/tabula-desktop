// SPDX-License-Identifier: AGPL-3.0-only
//! The content of pages: an operation log and snapshots, as bytes. What the bytes mean is the business of `tabula-notes`
//! and of the editor.
//!
//! **One way in.** Every change of the note tables goes through [`Store::write_notes`], which is private and has the same
//! guards as the planner's `write`: the lock of the directory, one transaction, `synchronous=FULL`, the count of writes.
//! There are two exceptions, both in the planner's `write`, because they change a record and content in one transaction: a
//! purge, and the block of a new task ([`Store::create_linked_task`]).
//! The test `only_these_places_write_notes` looks for others.
//!
//! **Parts.** Everything is kept per page *and part* (DATA_MODEL §3.6a). Today the app writes only the main part, `""`, of
//! notes. Parts, engines and names it does not know are kept as they are, backed up and purged with the page.
//!
//! **Outside.** An operation that this device's own editor wrote is `checked` from the start. One that came from elsewhere
//! (sync, an import, a file) has no `checked_at_ms`, and is given to nobody until a helper process has checked it
//! (ADR-0003). No such helper exists yet, so nothing here stores outside operations; the only way they can appear is a
//! restore, also of this profile's own backup, which takes the mark away. No part of the app calls it yet.

pub(crate) mod pages;

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use tabula_core::{Json, Object, Uuid};

use crate::attachments;
use crate::error::{Result, StoreError};
use crate::files::State;
use crate::schema;
use crate::search;
use crate::store::{Reader, Store};

/// One operation or snapshot (SYNC_CONTRACT §6.1).
pub const MAX_NOTE_BYTES: usize = 8 * 1024 * 1024;
/// One call of [`Store::append_note`].
pub const MAX_BATCH: usize = 64;
pub const MAX_BATCH_BYTES: usize = 16 * 1024 * 1024;
/// Devices in the `seen` of one operation, and in the coverage of a snapshot.
pub const MAX_SEEN: usize = 64;
const MAX_COVERAGE: usize = 1_024;
const MAX_PART: usize = 64;
/// Snapshots kept of each part.
const SNAPSHOTS: usize = 2;
/// Pages stay in "Recently deleted" this long.
pub const TRASH_DAYS: i64 = 30;
const DAY_MS: i64 = 86_400_000;

/// Device ID → highest number, every lower one included.
pub type Seen = BTreeMap<String, u64>;

/// The main part of a page.
pub const MAIN: &str = "";

/// What a part contains and in which version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Engine {
    pub name: &'static str,
    pub format: i64,
    pub schema: i64,
}

/// The text of a note, as this build writes it (EDITOR_SCHEMA.md).
pub const NOTE_ENGINE: Engine = Engine {
    name: "yjs-note",
    format: 1,
    schema: 1,
};

/// One operation of this device's own editor.
#[derive(Clone, Debug, PartialEq)]
pub struct NewOperation {
    /// Random, of the editor. A retry has the same one.
    pub op_id: Uuid,
    /// What the live document had taken in from other devices since the operation before.
    pub seen: Seen,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Operation {
    /// The order on this device; also names a point of the history.
    pub arrival: i64,
    pub device: String,
    pub seq: u64,
    pub seen: Seen,
    pub engine: String,
    pub format: i64,
    pub schema: i64,
    pub stored_at_ms: i64,
    /// `None`: was not asked for, or is void, damaged or not checked; see `state`.
    pub bytes: Option<Vec<u8>>,
    pub state: OperationState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationState {
    Good,
    /// From outside and not checked yet: never shown.
    Unchecked,
    /// It could not be read. The bytes are kept.
    Quarantined,
    /// Skipped or pruned: only the number is left.
    Void,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub coverage: Seen,
    pub engine: String,
    pub format: i64,
    pub schema: i64,
    pub bytes: Vec<u8>,
}

/// One part of a page as it is stored.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredNote {
    /// From new to old. Only the first has its bytes, and only for [`Bytes::ToOpen`]; it is the newest sound one.
    pub snapshots: Vec<Snapshot>,
    /// Snapshots from outside that nobody has checked, without their bytes. The part is closed while there is one.
    pub unchecked: Vec<Snapshot>,
    /// By arrival.
    pub operations: Vec<Operation>,
}

/// Whether this build may open a part for editing (DATA_MODEL §3.6a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Open,
    /// Written by a newer app: show it read-only, write nothing.
    Newer,
    /// Of another kind than expected, or unknown: do not open it at all.
    Foreign,
}

impl StoredNote {
    pub fn is_empty(&self) -> bool {
        self.operations.is_empty() && self.snapshots.is_empty() && self.unchecked.is_empty()
    }

    pub fn gate(&self, engine: Engine) -> Gate {
        let snapshots = self.snapshots.iter().chain(&self.unchecked);
        let snapshots = snapshots.map(|item| (&*item.engine, item.format, item.schema));
        let operations = self.operations.iter();
        let operations = operations.map(|item| (&*item.engine, item.format, item.schema));
        gate(engine, snapshots.chain(operations))
    }

    /// Everything that `device` has listed as seen so far.
    pub fn listed_by<'a>(&'a self, device: &'a str) -> impl Iterator<Item = &'a Seen> {
        let own = self.operations.iter().filter(move |op| op.device == device);
        own.map(|op| &op.seen)
    }
}

fn gate<'a>(engine: Engine, found: impl Iterator<Item = (&'a str, i64, i64)>) -> Gate {
    let mut gate = Gate::Open;
    for (name, format, schema) in found {
        if name != engine.name {
            return Gate::Foreign;
        }
        if format > engine.format || schema > engine.schema {
            gate = Gate::Newer;
        }
    }
    gate
}

/// Why the note tables were not changed. The interface can meet all of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteRefusal {
    /// There is no such page, or it was purged.
    PageMissing,
    /// It is in "Recently deleted".
    PageDeleted,
    /// Of a kind or engine that is not opened in the note editor.
    NotANote,
    /// Written by a newer app.
    Newer,
    /// A part of it could not be read, so what is on the screen is not the whole note.
    Quarantined,
    /// It has operations that nobody has checked.
    Unchecked,
    /// Split the batch.
    TooLarge,
    /// The same operation ID with other bytes or another `seen`: a fault of the editor.
    IdReused,
    /// Not a list of devices and numbers that this note has.
    BadSeen,
}

/// A deleted piece of a note that is offered back.
#[derive(Clone, Debug, PartialEq)]
pub struct Recovered {
    pub number: i64,
    pub part: String,
    pub text: RecoveredText,
    pub found_at_ms: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecoveredText {
    /// The kind of block.
    pub kind: String,
    /// Empty for a block without text.
    pub text: String,
    /// The whole block it was in.
    pub context: String,
    /// The attributes of the block, as JSON.
    pub attributes: String,
    /// From an operation that could not be applied: pieces of it may be missing.
    pub is_incomplete: bool,
}

/// A page whose text the search does not have in its newest state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaleNote {
    pub page: Uuid,
    /// The newest operation when it was found.
    pub arrival: i64,
}

/// The note block that refers to a new task.
#[derive(Clone, Debug)]
pub struct NoteBlock {
    pub page: Uuid,
    pub operation: NewOperation,
}

fn refuse<T>(refusal: NoteRefusal) -> Result<T> {
    Err(StoreError::Note(refusal))
}

/// Letters, digits and `: . _ -`, at most 64 (DATA_MODEL §3.6a).
pub fn is_part_name(part: &str) -> bool {
    let is_allowed = |c: char| c.is_ascii_alphanumeric() || ":._-".contains(c);
    part.len() <= MAX_PART && part.chars().all(is_allowed)
}

fn seen_text(seen: &Seen) -> String {
    let member = |(device, seq): (&String, &u64)| {
        let seq = i64::try_from(*seq).unwrap_or(i64::MAX);
        (device.clone(), Json::Int(seq))
    };
    let mut object = Object::new();
    for (device, seq) in seen.iter().map(member) {
        object.insert(device, seq);
    }
    Json::Object(object).to_canonical()
}

fn read_seen(text: &str) -> Option<Seen> {
    let Json::Object(object) = Json::parse(text.as_bytes()).ok()? else {
        return None;
    };
    let member = |(device, seq): (&String, &Json)| match seq {
        Json::Int(seq) => Some((device.clone(), u64::try_from(*seq).ok()?)),
        _ => None,
    };
    object.iter().map(member).collect()
}

fn hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Whether the page can be written to, or why not.
fn require_live_note(conn: &Connection, page: &str) -> Result<()> {
    let row: Option<(bool, String)> = conn
        .prepare_cached("SELECT is_deleted, payload FROM entities WHERE type = 'page' AND id = ?1")?
        .query_row([page], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    let Some((is_deleted, payload)) = row else {
        return refuse(NoteRefusal::PageMissing);
    };
    if is_deleted {
        return refuse(NoteRefusal::PageDeleted);
    }
    let payload = Json::parse(payload.as_bytes())?;
    match payload.get("kind").and_then(Json::as_str) {
        Some("note" | "daily" | "template") => Ok(()),
        _ => refuse(NoteRefusal::NotANote),
    }
}

fn require_writable(conn: &Connection, page: &str, part: &str, engine: Engine) -> Result<()> {
    let mut versions: Vec<(String, i64, i64)> = conn
        .prepare_cached(
            "SELECT DISTINCT engine, engine_format, block_schema FROM note_snapshots WHERE page_id = ?1 AND part = ?2",
        )?
        .query_map([page, part], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    // From one version to the next, not through all operations.
    let mut next = conn.prepare_cached(
        "SELECT engine, engine_format, block_schema FROM note_ops
         WHERE page_id = ?1 AND part = ?2 AND (engine, engine_format, block_schema) > (?3, ?4, ?5)
         ORDER BY engine, engine_format, block_schema LIMIT 1",
    )?;
    let mut last = (String::new(), i64::MIN, i64::MIN);
    while let Some(version) = next
        .query_row(params![page, part, last.0, last.1, last.2], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .optional()?
    {
        versions.push(version);
        last.clone_from(&versions[versions.len() - 1]);
    }
    let versions = versions
        .iter()
        .map(|(name, format, schema)| (&**name, *format, *schema));
    match gate(engine, versions) {
        Gate::Open => {}
        Gate::Newer => return refuse(NoteRefusal::Newer),
        Gate::Foreign => return refuse(NoteRefusal::NotANote),
    }
    let closed: Option<bool> = conn
        .prepare_cached(
            "SELECT max(is_bad) FROM (
                 SELECT quarantine_reason IS NOT NULL AS is_bad FROM note_ops WHERE page_id = ?1 AND part = ?2
                 AND void IS NULL AND (quarantine_reason IS NOT NULL OR checked_at_ms IS NULL)
                 UNION ALL
                 SELECT 0 FROM note_snapshots WHERE page_id = ?1 AND part = ?2 AND checked_at_ms IS NULL
             )",
        )?
        .query_row([page, part], |row| row.get(0))?;
    match closed {
        None => Ok(()),
        Some(true) => refuse(NoteRefusal::Quarantined),
        Some(false) => refuse(NoteRefusal::Unchecked),
    }
}

/// The highest number of a device in this part, by its rows and by the snapshots; 0 without any.
fn highest(conn: &Connection, page: &str, part: &str, device: &str) -> Result<u64> {
    let stored: Option<i64> = conn
        .prepare_cached(
            "SELECT max(device_seq) FROM note_ops WHERE page_id = ?1 AND part = ?2 AND device_id = ?3",
        )?
        .query_row([page, part, device], |row| row.get(0))?;
    let mut highest = u64::try_from(stored.unwrap_or(0)).unwrap_or(0);
    let mut maps = conn
        .prepare_cached("SELECT coverage FROM note_snapshots WHERE page_id = ?1 AND part = ?2")?;
    for text in maps.query_map([page, part], |row| row.get::<_, String>(0))? {
        let covers = read_seen(&text?).unwrap_or_default();
        highest = highest.max(covers.get(device).copied().unwrap_or(0));
    }
    Ok(highest)
}

/// Whether the part has everything that this list names.
fn has_all(conn: &Connection, page: &str, part: &str, listed: &Seen) -> Result<bool> {
    for (device, seq) in listed {
        if *seq == 0 || *seq > highest(conn, page, part, device)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn append(
    tx: &Transaction<'_>,
    page: &str,
    part: &str,
    engine: Engine,
    operations: &[NewOperation],
    now_ms: i64,
) -> Result<Vec<u64>> {
    require_live_note(tx, page)?;
    let device: String = tx.query_row("SELECT device_id FROM sync_state", [], |row| row.get(0))?;
    let mut next = highest(tx, page, part, &device)? + 1;
    let mut is_writable = false;
    let mut given = Vec::with_capacity(operations.len());
    for operation in operations {
        let (op_id, sha256) = (operation.op_id.to_string(), hash(&operation.bytes));
        let seen = seen_text(&operation.seen);
        type Stored = (String, String, String, i64, Vec<u8>, String);
        let stored: Option<Stored> = tx
            .prepare_cached(
                "SELECT page_id, part, device_id, device_seq, sha256, seen FROM note_ops WHERE op_id = ?1",
            )?
            .query_row([&op_id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            })
            .optional()?;
        // A retry after an acknowledgement that got lost. Asked first: it is an answer even when the note has become
        // read-only since.
        if let Some((in_page, in_part, by, seq, in_hash, in_seen)) = stored {
            let is_same = in_page == page
                && in_part == part
                && by == device
                && in_hash == sha256
                && in_seen == seen;
            if !is_same {
                return refuse(NoteRefusal::IdReused);
            }
            given.push(u64::try_from(seq).unwrap_or(0));
            continue;
        }
        if !is_writable {
            require_writable(tx, page, part, engine)?;
            is_writable = true;
        }
        if operation.seen.len() > MAX_SEEN
            || operation.seen.contains_key(&device)
            || !has_all(tx, page, part, &operation.seen)?
        {
            return refuse(NoteRefusal::BadSeen);
        }
        tx.prepare_cached(
            "INSERT INTO note_ops (op_id, page_id, part, device_id, device_seq, seen, engine, engine_format,
                                   block_schema, bytes, sha256, stored_at_ms, checked_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
        )?
        .execute(params![
            op_id,
            page,
            part,
            device,
            i64::try_from(next).unwrap_or(i64::MAX),
            seen,
            engine.name,
            engine.format,
            engine.schema,
            operation.bytes,
            &sha256[..],
            now_ms
        ])?;
        given.push(next);
        next += 1;
    }
    if part == MAIN && engine == NOTE_ENGINE {
        search::mark(tx, search::NOTE, page)?;
    }
    Ok(given)
}

fn check_sizes(operations: &[NewOperation]) -> Result<()> {
    let total: usize = operations.iter().map(|op| op.bytes.len()).sum();
    let is_bad = |op: &NewOperation| op.bytes.is_empty() || op.bytes.len() > MAX_NOTE_BYTES;
    if operations.len() > MAX_BATCH || total > MAX_BATCH_BYTES || operations.iter().any(is_bad) {
        return refuse(NoteRefusal::TooLarge);
    }
    Ok(())
}

/// The block of a new task, in the transaction that stores the task.
pub(crate) fn append_block(tx: &Transaction<'_>, block: &NoteBlock, now_ms: i64) -> Result<()> {
    let operations = std::slice::from_ref(&block.operation);
    check_sizes(operations)?;
    let query = "SELECT EXISTS (SELECT 1 FROM note_ops WHERE op_id = ?1)";
    let op_id = block.operation.op_id.to_string();
    if tx.query_row(query, [op_id], |row| row.get(0))? {
        // Its task was created with it. Another one would be a second task for one block.
        return refuse(NoteRefusal::IdReused);
    }
    append(
        tx,
        &block.page.to_string(),
        MAIN,
        NOTE_ENGINE,
        operations,
        now_ms,
    )?;
    Ok(())
}

impl Store {
    /// The only way to change the note tables, with the guards of the planner's `write`. `attachments` uses it for what is no
    /// edit of the student. When it returns `Ok`, the change
    /// is on the disk.
    pub(crate) fn write_notes<T>(
        &mut self,
        change: impl FnOnce(&Transaction<'_>) -> Result<T>,
    ) -> Result<T> {
        self.lock.require_in_place(&self.dir)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = change(&tx)?;
        let writes = tx.query_row(
            "UPDATE sync_state SET writes = writes + 1 RETURNING writes",
            [],
            |row| row.get(0),
        )?;
        tx.commit()?;
        // As in `write`: not worth failing a finished save.
        let _ = self
            .lock
            .state()
            .and_then(|state| self.lock.set_state(State { writes, ..state }));
        Ok(result)
    }

    /// Stores a batch of the editor, all of it or nothing, and returns the number of each operation. **When this returns
    /// `Ok`, the operations are durable:** the transaction is committed with `synchronous=FULL`, so they survive the end of
    /// the process at any moment, and a power cut as far as the drive keeps what it has confirmed.
    ///
    /// Repeating a call is harmless: an operation ID that is stored with the same bytes and `seen` is answered with its number.
    pub fn append_note(
        &mut self,
        page: Uuid,
        part: &str,
        engine: Engine,
        operations: &[NewOperation],
        now_ms: i64,
    ) -> Result<Vec<u64>> {
        if !is_part_name(part) {
            return refuse(NoteRefusal::NotANote);
        }
        check_sizes(operations)?;
        let page = page.to_string();
        self.write_notes(|tx| append(tx, &page, part, engine, operations, now_ms))
    }

    /// Stores a snapshot that was reopened and compared (`tabula-notes`), and drops the ones that are no longer needed. The
    /// operations stay: v1 keeps the whole log (ADR-0003).
    pub fn put_note_snapshot(
        &mut self,
        page: Uuid,
        part: &str,
        engine: Engine,
        coverage: &Seen,
        bytes: &[u8],
        now_ms: i64,
    ) -> Result<()> {
        if bytes.len() > MAX_NOTE_BYTES || coverage.len() > MAX_COVERAGE {
            return refuse(NoteRefusal::TooLarge);
        }
        let page = page.to_string();
        // Made from the content, so the same snapshot is not stored twice.
        let id = {
            let mut hash = Sha256::new();
            for text in [&*page, part, &seen_text(coverage)] {
                hash.update((text.len() as u64).to_le_bytes());
                hash.update(text);
            }
            hash.update(bytes);
            let mut id = [0; 16];
            id.copy_from_slice(&hash.finalize()[..16]);
            Uuid::from_random(id).to_string()
        };
        self.write_notes(|tx| {
            let exists = "SELECT EXISTS (SELECT 1 FROM entities WHERE type = 'page' AND id = ?1)";
            if !tx.query_row(exists, [&page], |row| row.get(0))? {
                return refuse(NoteRefusal::PageMissing);
            }
            require_writable(tx, &page, part, engine)?;
            if !has_all(tx, &page, part, coverage)? {
                return refuse(NoteRefusal::BadSeen);
            }
            tx.execute(
                "INSERT OR IGNORE INTO note_snapshots
                     (snapshot_id, page_id, part, coverage, engine, engine_format, block_schema, bytes, sha256,
                      created_at_ms, checked_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
                params![
                    id,
                    page,
                    part,
                    seen_text(coverage),
                    engine.name,
                    engine.format,
                    engine.schema,
                    bytes,
                    &hash(bytes)[..],
                    now_ms
                ],
            )?;
            drop_old_snapshots(tx, &page, part)
        })
    }

    /// Sets an operation aside that cannot be read. Its bytes stay; the note becomes read-only. `reason` names the build
    /// that found it, for [`Store::retry_quarantined`].
    pub fn quarantine_operation(&mut self, arrival: i64, reason: &str, now_ms: i64) -> Result<()> {
        self.write_notes(|tx| {
            tx.execute(
                "UPDATE note_ops SET quarantine_reason = ?2, quarantined_at_ms = ?3
                 WHERE arrival = ?1 AND quarantine_reason IS NULL",
                params![arrival, reason, now_ms],
            )?;
            Ok(())
        })
    }

    /// Lets operations be tried again that another build set aside (ADR-0003: "retry after an app update"): all with another
    /// reason than `reason`, the one of this build. Call it at the start, before a note is opened.
    pub fn retry_quarantined(&mut self, reason: &str) -> Result<()> {
        let query =
            "SELECT EXISTS (SELECT 1 FROM note_ops WHERE quarantine_reason <> ?1 AND void IS NULL)";
        if !self.conn.query_row(query, [reason], |row| row.get(0))? {
            return Ok(());
        }
        self.write_notes(|tx| {
            let mut pages = tx.prepare(
                "UPDATE note_ops SET quarantine_reason = NULL, quarantined_at_ms = NULL
                 WHERE quarantine_reason <> ?1 AND void IS NULL RETURNING page_id",
            )?;
            let pages = pages.query_map([reason], |row| row.get::<_, String>(0))?;
            for page in pages.collect::<rusqlite::Result<BTreeSet<_>>>()? {
                // The search may get more of the text now.
                search::mark(tx, search::NOTE, &page)?;
            }
            Ok(())
        })
    }

    /// Offers text back. The same piece of the same part is offered once, also after it was dismissed. So
    /// join equal pieces of one find with what is beside them, or only the first is kept.
    pub fn offer_recovered(
        &mut self,
        page: Uuid,
        part: &str,
        found: &[RecoveredText],
        now_ms: i64,
    ) -> Result<()> {
        let page = page.to_string();
        self.write_notes(|tx| {
            let mut insert = tx.prepare(
                "INSERT OR IGNORE INTO recovered_texts
                     (page_id, part, kind, text, context, attributes, is_incomplete, found_at_ms, state)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'offered')",
            )?;
            for item in found {
                insert.execute(params![
                    page,
                    part,
                    item.kind,
                    item.text,
                    item.context,
                    item.attributes,
                    item.is_incomplete,
                    now_ms
                ])?;
            }
            Ok(())
        })
    }

    /// The student inserted or dismissed it. False: it was not on offer any more.
    pub fn settle_recovered(&mut self, page: Uuid, number: i64, is_inserted: bool) -> Result<bool> {
        let state = if is_inserted { "inserted" } else { "dismissed" };
        let page = page.to_string();
        self.write_notes(|tx| {
            let changed = tx.execute(
                "UPDATE recovered_texts SET state = ?3 WHERE number = ?1 AND page_id = ?2 AND state = 'offered'",
                params![number, page, state],
            )?;
            Ok(changed > 0)
        })
    }

    /// Gives the search the text and the links of a page as it was at `note.arrival`. Goes through the connection that cannot write to the
    /// notes.
    pub fn put_note_text(
        &mut self,
        note: &StaleNote,
        text: &str,
        links: &[(String, u32, String)],
    ) -> Result<()> {
        let put = search::put_note_text(&mut self.index, note, text, links);
        self.note_index_failure(put)
    }

    /// The pages whose time in "Recently deleted" is over: 30 days by the age clock, which a wrong system clock cannot
    /// rush, and only if there is a backup from after the deletion (SYNC_CONTRACT §5). `backup_ms` is the time of
    /// [`newest_good_backup`](crate::newest_good_backup). For [`Store::purge_page`].
    pub fn expired_pages(&mut self, backup_ms: i64, now_ms: i64) -> Result<Vec<Uuid>> {
        let age_ms = self.lock.advance_age(now_ms)?;
        self.write_notes(|tx| {
            // Deleted since the last look, or the age clock began again with a new lock file.
            tx.execute(
                "INSERT INTO page_trash (page_id, age_ms)
                 SELECT id, ?1 FROM entities WHERE type = 'page' AND is_deleted
                 ON CONFLICT DO UPDATE SET age_ms = ?1 WHERE page_trash.age_ms > ?1",
                [age_ms],
            )?;
            tx.execute(
                "DELETE FROM page_trash WHERE page_id NOT IN
                     (SELECT id FROM entities WHERE type = 'page' AND is_deleted)",
                [],
            )?;
            Ok(())
        })?;
        let mut due = self.conn.prepare(
            "SELECT t.page_id, e.payload FROM page_trash t JOIN entities e ON e.type = 'page' AND e.id = t.page_id
             WHERE t.age_ms <= ?1
             -- Nobody could read it, so nobody can know what would be lost, its files included (KI-41).
             AND NOT EXISTS (SELECT 1 FROM note_ops WHERE page_id = t.page_id AND void IS NULL AND checked_at_ms IS NULL)
             AND NOT EXISTS (SELECT 1 FROM note_snapshots WHERE page_id = t.page_id AND checked_at_ms IS NULL)",
        )?;
        let mut rows = due.query([age_ms - TRASH_DAYS * DAY_MS])?;
        let mut expired = Vec::new();
        while let Some(row) = rows.next()? {
            let (id, payload): (String, String) = (row.get(0)?, row.get(1)?);
            let deleted_at = crate::store::meta(&Json::parse(payload.as_bytes())?)?.updated_at;
            if i64::try_from(deleted_at.millis()).is_ok_and(|at| at < backup_ms) {
                expired.push(id.parse()?);
            }
        }
        Ok(expired)
    }
}

/// Keeps the newest two, and any older one that covers a number which neither a row nor a kept snapshot has.
fn drop_old_snapshots(tx: &Transaction<'_>, page: &str, part: &str) -> Result<()> {
    let mut rows = tx.prepare(
        "SELECT snapshot_id, coverage FROM note_snapshots WHERE page_id = ?1 AND part = ?2
         ORDER BY created_at_ms DESC, rowid DESC",
    )?;
    let snapshots = rows
        .query_map([page, part], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
    if snapshots.len() <= SNAPSHOTS {
        return Ok(());
    }
    let mut held: BTreeSet<(String, u64)> = BTreeSet::new();
    let mut numbers = tx.prepare(
        "SELECT device_id, device_seq FROM note_ops WHERE page_id = ?1 AND part = ?2 AND bytes IS NOT NULL",
    )?;
    for row in numbers.query_map([page, part], |row| Ok((row.get(0)?, row.get::<_, i64>(1)?)))? {
        let (device, seq): (String, i64) = row?;
        held.insert((device, u64::try_from(seq).unwrap_or(0)));
    }
    let mut kept: Vec<Seen> = Vec::new();
    for (place, (id, coverage)) in snapshots.iter().enumerate() {
        let coverage = read_seen(coverage).unwrap_or_default();
        let is_only_one = coverage.iter().any(|(device, upto)| {
            let has = |seen: &Seen| seen.get(device).copied().unwrap_or(0);
            let elsewhere = kept.iter().map(has).max().unwrap_or(0);
            (elsewhere + 1..=*upto).any(|seq| !held.contains(&(device.clone(), seq)))
        });
        if place < SNAPSHOTS || is_only_one {
            kept.push(coverage);
        } else {
            tx.execute("DELETE FROM note_snapshots WHERE snapshot_id = ?1", [id])?;
        }
    }
    Ok(())
}

/// Removes a page for good, in the transaction that also removes its record: all parts, whatever was derived from them,
/// and every place of this database that holds its text. The ID stays, so that the page cannot come back. Gives the
/// attachments that went with it.
pub(crate) fn purge(tx: &Transaction<'_>, page: Uuid, now_ms: i64) -> Result<Vec<Uuid>> {
    let id = page.to_string();
    let kind = "page";
    for table in [
        "note_ops",
        "note_snapshots",
        "recovered_texts",
        "page_trash",
    ] {
        tx.execute(&format!("DELETE FROM {table} WHERE page_id = ?1"), [&id])?;
    }
    for table in ["entities", "overwritten_values", "import_created"] {
        let delete = format!("DELETE FROM {table} WHERE type = ?1 AND id = ?2");
        tx.execute(&delete, [kind, &id])?;
    }
    // An undo would write the title again.
    tx.execute("DELETE FROM edit_journal WHERE instr(undo, ?1) > 0", [&id])?;
    tx.execute(
        "DELETE FROM search_pending WHERE type = ?1 AND id = ?2",
        [search::NOTE, &id],
    )?;
    tx.execute(
        "INSERT OR IGNORE INTO purged_pages (page_id, purged_at_ms) VALUES (?1, ?2)",
        params![id, now_ms],
    )?;
    search::mark(tx, kind, &id)?;
    attachments::release_page(tx, &id)
}

pub(crate) fn is_purged(conn: &Connection, page: &str) -> Result<bool> {
    let query = "SELECT EXISTS (SELECT 1 FROM purged_pages WHERE page_id = ?1)";
    Ok(conn
        .prepare_cached(query)?
        .query_row([page], |row| row.get(0))?)
}

/// Which operations of a part [`Reader::note`] gives with their bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bytes {
    /// Those that the newest sound snapshot does not cover, and that snapshot: enough to open the note.
    ToOpen,
    /// All operations and no snapshot, for the history.
    All,
    None,
}

impl Reader {
    /// One part of a page in one consistent state.
    pub fn note(&self, page: Uuid, part: &str, bytes: Bytes) -> Result<StoredNote> {
        read_note(&self.conn, &page.to_string(), part, bytes)
    }

    /// Pages whose newest text the search does not have: make it and call [`Store::put_note_text`], also with an empty text
    /// when there is none or it cannot be made.
    pub fn stale_notes(&self, limit: usize) -> Result<Vec<StaleNote>> {
        search::stale_notes(&self.conn, limit)
    }

    /// What is on offer for a page, in the order it was found.
    pub fn recovered(&self, page: Uuid) -> Result<Vec<Recovered>> {
        let mut statement = self.conn.prepare(
            "SELECT number, part, kind, text, context, attributes, is_incomplete, found_at_ms
             FROM recovered_texts WHERE page_id = ?1 AND state = 'offered' ORDER BY number",
        )?;
        let found = statement
            .query_map([page.to_string()], |row| {
                Ok(Recovered {
                    number: row.get(0)?,
                    part: row.get(1)?,
                    text: RecoveredText {
                        kind: row.get(2)?,
                        text: row.get(3)?,
                        context: row.get(4)?,
                        attributes: row.get(5)?,
                        is_incomplete: row.get(6)?,
                    },
                    found_at_ms: row.get(7)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(found)
    }
}

fn read_note(conn: &Connection, page: &str, part: &str, wanted: Bytes) -> Result<StoredNote> {
    let tx = conn.unchecked_transaction()?;
    let mut note = StoredNote::default();
    if wanted != Bytes::All {
        let mut statement = tx.prepare_cached(
            "SELECT rowid, coverage, engine, engine_format, block_schema, checked_at_ms IS NOT NULL
             FROM note_snapshots WHERE page_id = ?1 AND part = ?2
             ORDER BY created_at_ms DESC, rowid DESC",
        )?;
        let mut read =
            tx.prepare_cached("SELECT bytes, sha256 FROM note_snapshots WHERE rowid = ?1")?;
        let mut rows = statement.query([page, part])?;
        let mut has_bytes = wanted == Bytes::None;
        while let Some(row) = rows.next()? {
            let coverage = read_seen(&row.get::<_, String>(1)?);
            let is_checked: bool = row.get(5)?;
            if !is_checked {
                note.unchecked.push(Snapshot {
                    coverage: coverage.unwrap_or_default(),
                    engine: row.get(2)?,
                    format: row.get(3)?,
                    schema: row.get(4)?,
                    bytes: Vec::new(),
                });
                continue;
            }
            let Some(coverage) = coverage else {
                continue;
            };
            let mut bytes = Vec::new();
            if !has_bytes {
                let sha256: Vec<u8>;
                (bytes, sha256) = read.query_row([row.get::<_, i64>(0)?], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })?;
                // A damaged one is passed over: the one before it and the operations give the same note.
                if hash(&bytes)[..] != sha256 {
                    continue;
                }
                has_bytes = true;
            }
            note.snapshots.push(Snapshot {
                coverage,
                engine: row.get(2)?,
                format: row.get(3)?,
                schema: row.get(4)?,
                bytes,
            });
        }
    }
    let covered = note.snapshots.first().map(|item| item.coverage.clone());
    let covered = covered.unwrap_or_default();
    let mut statement = tx.prepare_cached(
        "SELECT arrival, device_id, device_seq, seen, engine, engine_format, block_schema, stored_at_ms,
                void IS NOT NULL, quarantine_reason IS NOT NULL, checked_at_ms IS NOT NULL, sha256
         FROM note_ops WHERE page_id = ?1 AND part = ?2 ORDER BY arrival",
    )?;
    let mut read = tx.prepare_cached("SELECT bytes FROM note_ops WHERE arrival = ?1")?;
    let mut rows = statement.query([page, part])?;
    while let Some(row) = rows.next()? {
        let arrival: i64 = row.get(0)?;
        let device: String = row.get(1)?;
        let seq = u64::try_from(row.get::<_, i64>(2)?).unwrap_or(0);
        let seen = read_seen(&row.get::<_, String>(3)?);
        let mut state = match (row.get(8)?, row.get(9)?, row.get(10)?) {
            (true, _, _) => OperationState::Void,
            // Before "quarantined", whose bytes are looked at for text.
            (_, _, false) => OperationState::Unchecked,
            (_, true, _) => OperationState::Quarantined,
            _ if seen.is_none() => OperationState::Quarantined,
            _ => OperationState::Good,
        };
        let is_wanted = match wanted {
            Bytes::None => false,
            Bytes::All => true,
            Bytes::ToOpen => seq > covered.get(&device).copied().unwrap_or(0),
        };
        let mut bytes = None;
        if is_wanted && state == OperationState::Good {
            bytes = read.query_row([arrival], |row| row.get::<_, Option<Vec<u8>>>(0))?;
            let sha256: Vec<u8> = row.get(11)?;
            if bytes.as_ref().is_none_or(|bytes| hash(bytes)[..] != sha256) {
                (state, bytes) = (OperationState::Quarantined, None);
            }
        }
        note.operations.push(Operation {
            arrival,
            device,
            seq,
            seen: seen.unwrap_or_default(),
            engine: row.get(4)?,
            format: row.get(5)?,
            schema: row.get(6)?,
            stored_at_ms: row.get(7)?,
            bytes,
            state,
        });
    }
    Ok(note)
}

/// Makes a copy of a file fit to be this profile's database. Its notes are not checked, also those of an own backup
/// (DATA_MODEL §6.1), so the search must not have their text either. And its trash dates count for nothing: the age clock
/// went on since, and a page that somebody may be looking for would be gone at the first look. Each deleted page has thirty
/// days from the restore.
pub(crate) fn make_restored(conn: &mut Connection) -> Result<()> {
    search::reset(conn)?;
    mark_unchecked(conn)?;
    if schema::version(conn)? >= schema::PARTS {
        conn.execute("DELETE FROM page_trash", [])?;
    }
    attachments::make_restored(conn)
}

/// Content that comes from a file is not trusted: see "Outside" above.
fn mark_unchecked(conn: &Connection) -> Result<()> {
    // An older file has no such column, and no notes. The step to this version sets it to NULL.
    if schema::version(conn)? < schema::PARTS {
        return Ok(());
    }
    conn.execute("UPDATE note_ops SET checked_at_ms = NULL", [])?;
    conn.execute("UPDATE note_snapshots SET checked_at_ms = NULL", [])?;
    Ok(())
}

impl Reader {
    /// Whether exactly this operation is stored in the main part of the page: for a caller whose answer got lost.
    pub fn has_operation(&self, page: Uuid, operation: &NewOperation) -> Result<bool> {
        let query =
            "SELECT EXISTS (SELECT 1 FROM note_ops WHERE op_id = ?1 AND page_id = ?2 AND part = ?3
                                    AND sha256 = ?4 AND seen = ?5)";
        let values = params![
            operation.op_id.to_string(),
            page.to_string(),
            MAIN,
            &hash(&operation.bytes)[..],
            seen_text(&operation.seen)
        ];
        Ok(self.conn.query_row(query, values, |row| row.get(0))?)
    }

    /// The bytes as they are, also of an operation that is quarantined or damaged.
    pub fn raw_operation(&self, arrival: i64) -> Result<Option<Vec<u8>>> {
        let query = "SELECT bytes FROM note_ops WHERE arrival = ?1";
        let bytes = self.conn.query_row(query, [arrival], |row| row.get(0));
        Ok(bytes.optional()?.flatten())
    }
}

#[cfg(test)]
mod tests;
