// SPDX-License-Identifier: AGPL-3.0-only
//! Opening the database, and records in and out of it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use tabula_core::sync::{HybridLogicalClock, MergeError, merge_records};
use tabula_core::{
    AppSettings, Database, DecodeError, Entity, EntityMeta, EntityType, Hlc, Json, JsonCodec,
    Object, Uuid,
};

use crate::backup::{self, BackupFile, Reason, Retention};
use crate::error::{Result, StoreError};
use crate::files::{self, Lock};
use crate::schema::{self, MIGRATIONS};
use crate::search::{self, SearchResults};

pub(crate) const FILE: &str = "tabula.db";

/// Who writes: random numbers of the caller, used when the database is created or restored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: Uuid,
    pub hlc_node: u64,
}

/// One stamped record to store.
#[derive(Clone, Debug)]
pub struct Change {
    entity: EntityType,
    id: String,
    record: Json,
    is_deleted: bool,
}

impl Change {
    /// `record` comes from `stamp`, `delete`, `restore` or a merge of `tabula_core`.
    pub fn new<E: Entity>(record: &E) -> Self {
        Change {
            entity: E::TYPE,
            id: record.id().to_string(),
            record: record.to_json(),
            is_deleted: record.is_deleted(),
        }
    }

    fn from_json(entity: EntityType, record: Json) -> Result<Self> {
        let id = record.get("id").and_then(Json::as_str).unwrap_or_default();
        let meta = meta(&record)?;
        Ok(Change {
            entity,
            id: id.to_owned(),
            is_deleted: meta.is_deleted,
            record,
        })
    }
}

fn meta(record: &Json) -> Result<EntityMeta, DecodeError> {
    EntityMeta::from_json(record.get("meta").unwrap_or(&Json::Null))
}

/// The database of one profile, open for writing. Only one per directory can exist; wrap it in a mutex to share it.
/// Drop it before the process ends: otherwise the next start asks for a check of the whole file.
pub struct Store {
    pub(crate) conn: Connection,
    /// Can write only the search tables.
    index: Connection,
    dir: PathBuf,
    index_was_repaired: bool,
    check_is_due: bool,
    /// Last, so that the connections are closed before another store may start.
    lock: Lock,
}

impl Store {
    /// Opens or creates the database in `dir`: finishes an interrupted replacement, checks the tables that cannot be
    /// rebuilt, migrates after a backup, and repairs a damaged search index. It does not wait for the index to be
    /// complete: call [`Store::catch_up_search`] afterwards. `device` is used only for a new database.
    pub fn open(dir: &Path, device: Device, now_ms: i64) -> Result<Self> {
        Self::open_with(dir, device, now_ms, MIGRATIONS)
    }

    pub(crate) fn open_with(
        dir: &Path,
        device: Device,
        now_ms: i64,
        migrations: &[&str],
    ) -> Result<Self> {
        Self::open_locked(dir, Lock::take(dir)?, device, now_ms, migrations)
    }

    pub(crate) fn open_locked(
        dir: &Path,
        lock: Lock,
        device: Device,
        now_ms: i64,
        migrations: &[&str],
    ) -> Result<Self> {
        files::finish_replacement(dir, &lock, now_ms)?;
        files::recover_journal(dir, now_ms)?;
        let check_is_due = files::was_interrupted(dir);
        let index_failed = lock.state()?.1;
        let index_was_repaired = match examine(dir, &lock, migrations)? {
            Found::Sound => false,
            Found::Nothing => {
                files::replace(dir, &lock, now_ms, |path| create(path, device, migrations))?;
                false
            }
            Found::DamagedIndex => {
                files::replace(dir, &lock, now_ms, |path| {
                    let old = open_read_only(&dir.join(FILE))?;
                    let mut new = Connection::open(path)?;
                    configure(&new)?;
                    schema::copy_content(&old, &mut new, migrations)?;
                    files::close(new, path)
                })?;
                true
            }
        };

        let path = dir.join(FILE);
        let mut conn = Connection::open(&path)?;
        configure(&conn)?;
        schema::migrate(&mut conn, dir, migrations, now_ms)?;
        lock.set_state(writes(&conn)?, false)?;

        let mut index = Connection::open(&path)?;
        configure(&index)?;
        // A lost index commit also loses its `search_state`, so the next start notices.
        index.pragma_update(None, "synchronous", "NORMAL")?;
        index.authorizer(Some(search_tables_only))?;
        let mut store = Store {
            conn,
            index,
            dir: dir.to_owned(),
            index_was_repaired,
            check_is_due,
            lock,
        };
        if index_failed || !search::has_current_rules(&store.conn)? {
            // The records are fine without it; the caller sees `search_is_complete`.
            let _ = store.rebuild_search();
        }
        Ok(store)
    }

    /// Whether this start found the search index damaged and built the database again around the records, all of which
    /// were sound. The damaged file is in `set-aside`.
    pub fn index_was_repaired(&self) -> bool {
        self.index_was_repaired
    }

    /// Whether the last process ended without closing the store. Then run [`Reader::check`] when the app is idle.
    pub fn check_is_due(&self) -> bool {
        self.check_is_due
    }

    /// Lets the next start check the whole file and repair the search index. For a `SearchIndex` answer of
    /// [`Reader::check`].
    pub fn repair_at_next_start(&self) -> Result<()> {
        self.lock.request_check()
    }

    /// The whole planner. An empty store gives untouched settings and no records.
    pub fn load(&self) -> Result<Database> {
        load(&self.conn, false)
    }

    /// Stores all changes and the state of `clock`, or nothing. When this returns `Ok`, they survive a crash.
    pub fn apply(&mut self, changes: &[Change], clock: &HybridLogicalClock) -> Result<()> {
        self.write(changes, &Object::new(), clock.last())
    }

    /// Stores every record and unknown root key of `database`, or nothing. Records that are only in the store stay.
    /// To import into a store with data, merge first: `merge_databases(&store.load()?, &file)`. A backup is taken
    /// before anything is replaced.
    pub fn import(&mut self, database: &Database, now_ms: i64) -> Result<()> {
        if database.schema_version != Database::SCHEMA_VERSION {
            return Err(StoreError::UnsupportedDocument(database.schema_version));
        }
        let Json::Object(mut root) = database.to_json() else {
            unreachable!("a database is a JSON object");
        };
        root.remove("schemaVersion");
        let mut changes = Vec::new();
        for &entity in EntityType::ALL {
            match root.remove(entity.root_key()) {
                Some(Json::Array(records)) => {
                    for record in records {
                        changes.push(Change::from_json(entity, record)?);
                    }
                }
                Some(record) => changes.push(Change::from_json(entity, record)?),
                None => {}
            }
        }
        let mut seen = BTreeSet::new();
        for change in &changes {
            if !seen.insert((change.entity.as_str(), &change.id)) {
                return Err(StoreError::Duplicate {
                    entity: change.entity,
                    id: change.id.clone(),
                });
            }
        }
        let has_data =
            "SELECT EXISTS (SELECT 1 FROM entities) OR EXISTS (SELECT 1 FROM root_values)";
        if self.conn.query_row(has_data, [], |row| row.get(0))? {
            self.backup(Reason::Import, now_ms)?;
        }
        self.write(&changes, &root, Hlc::ZERO)
    }

    fn write(&mut self, changes: &[Change], root_values: &Object, clock: Hlc) -> Result<()> {
        self.lock.require_in_place(&self.dir)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for change in changes {
            put(&tx, change)?;
            search::mark(&tx, change.entity.as_str(), &change.id)?;
        }
        for (key, value) in root_values.iter() {
            tx.execute(
                "INSERT OR REPLACE INTO root_values VALUES (?1, ?2)",
                [key, &value.to_canonical()],
            )?;
        }
        // The text form of a timestamp sorts like the timestamp.
        tx.execute(
            "UPDATE sync_state SET hlc_last = max(hlc_last, ?1)",
            [clock.to_string()],
        )?;
        let writes = tx.query_row(
            "UPDATE sync_state SET writes = writes + 1 RETURNING writes",
            [],
            |row| row.get(0),
        )?;
        tx.commit()?;
        // Not worth failing a finished save: without it an old copy of the file may go unnoticed.
        let check = self.lock.state().map_or(true, |(_, check)| check);
        let _ = self.lock.set_state(writes, check);

        // The records are safe from here on, so a failure below must not look like a failed save.
        // `search_is_complete` reports it. Of a large batch, only the first portion is indexed here.
        let records = changes
            .iter()
            .map(|change| (change.entity.as_str(), &*change.id));
        let indexed = search::index(&mut self.index, records);
        let _ = self.note_index_failure(indexed);
        Ok(())
    }

    /// The clock to stamp with. `database` is what [`Store::load`] returned.
    pub fn clock(&self, database: &Database) -> Result<HybridLogicalClock> {
        let (node, last): (String, String) =
            self.conn
                .query_row("SELECT hlc_node, hlc_last FROM sync_state", [], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })?;
        let node = u64::from_str_radix(&node, 16)
            .map_err(|_| StoreError::Damaged(vec!["sync_state.hlc_node".to_owned()]))?;
        let last = last.parse::<Hlc>()?.max(database.latest_timestamp());
        Ok(HybridLogicalClock::new(node, last))
    }

    pub fn device_id(&self) -> Result<Uuid> {
        let id: String = self
            .conn
            .query_row("SELECT device_id FROM sync_state", [], |row| row.get(0))?;
        Ok(id.parse()?)
    }

    /// Type and ID of the records whose payload is not the one the server last acknowledged.
    pub fn unsent(&self) -> Result<Vec<(String, String)>> {
        let mut statement = self
            .conn
            .prepare("SELECT type, id, payload, acked_sha256 FROM entities ORDER BY type, id")?;
        let mut rows = statement.query([])?;
        let mut unsent = Vec::new();
        while let Some(row) = rows.next()? {
            let hash = Sha256::digest(row.get_ref(2)?.as_bytes().map_err(rusqlite::Error::from)?);
            let acked: Option<Vec<u8>> = row.get(3)?;
            if acked.as_deref() != Some(&hash[..]) {
                unsent.push((row.get(0)?, row.get(1)?));
            }
        }
        Ok(unsent)
    }

    /// See [`Reader::search`].
    pub fn search(&self, query: &str, limit: usize) -> Result<SearchResults> {
        self.note_index_failure(search::search(&self.conn, query, limit))
    }

    /// An index that fails may be damaged, so the next start looks at the whole file.
    fn note_index_failure<T>(&self, result: Result<T>) -> Result<T> {
        result.map_err(|error| {
            let _ = self.lock.request_check();
            search::index_error(error)
        })
    }

    /// Whether the search index holds the newest state of every record.
    pub fn search_is_complete(&self) -> Result<bool> {
        search::is_complete(&self.conn)
    }

    /// Indexes one portion of the records that wait for it, in a transaction of its own; true when none is left. Call
    /// it until then after every start and import, and release the store in between so that saves get their turn. It
    /// goes on where it stopped, also after a crash.
    pub fn catch_up_search(&mut self) -> Result<bool> {
        let result = search::catch_up(&mut self.index);
        self.note_index_failure(result)
    }

    /// Empties the search index. [`Store::catch_up_search`] fills it again.
    pub fn rebuild_search(&mut self) -> Result<()> {
        let result = search::reset(&mut self.index);
        self.note_index_failure(result)
    }

    /// A second connection that reads while this store writes.
    pub fn reader(&self) -> Result<Reader> {
        Reader::open(&self.dir)
    }

    /// Takes a verified backup now. This is also the full check of the database: `Damaged` means that the live file
    /// is damaged. Damage to the search index alone does not stop the backup; the next start repairs it.
    pub fn backup(&self, reason: Reason, now_ms: i64) -> Result<BackupFile> {
        let (backup, index_is_damaged) =
            backup::create(&self.conn, &self.dir, reason, now_ms, MIGRATIONS)?;
        if index_is_damaged {
            self.lock.request_check()?;
        }
        Ok(backup)
    }

    /// The backup of the day: does nothing if there is one, else takes it and deletes what `retention` does not keep.
    pub fn daily_backup(&self, retention: &Retention, now_ms: i64) -> Result<Option<BackupFile>> {
        if backup::has_daily(&self.dir, now_ms)? {
            return Ok(None);
        }
        let created = self.backup(Reason::Daily, now_ms)?;
        backup::delete_expired(&self.dir, retention, now_ms)?;
        Ok(Some(created))
    }
}

/// A read-only connection. It also opens a database of a newer version, as far as that still has the known tables.
pub struct Reader {
    pub(crate) conn: Connection,
}

impl Reader {
    pub fn open(dir: &Path) -> Result<Self> {
        Ok(Reader {
            conn: open_read_only(&dir.join(FILE))?,
        })
    }

    /// The whole planner in one consistent state, without records of types this version does not know.
    pub fn load(&self) -> Result<Database> {
        load(&self.conn, true)
    }

    /// Checks the whole file, which can take a second or more, without holding up the writer. `Damaged`: offer a
    /// restore. `SearchIndex`: only the index or unused pages are damaged; see [`Store::repair_at_next_start`].
    pub fn check(&self) -> Result<()> {
        let version = schema::version(&self.conn)?.min(MIGRATIONS.len());
        let problems = schema::content_problems(&self.conn, version, "integrity_check")?;
        if !problems.is_empty() {
            return Err(StoreError::Damaged(problems));
        }
        match schema::problems(&self.conn)? {
            problems if problems.is_empty() => Ok(()),
            problems => Err(StoreError::SearchIndex(problems.join("; "))),
        }
    }

    /// The record types that [`Reader::load`] leaves out, with the number of records, so that an export can say what it
    /// lacks. They stay in the file.
    pub fn unknown_types(&self) -> Result<Vec<(String, i64)>> {
        let mut statement = self
            .conn
            .prepare("SELECT type, count(*) FROM entities GROUP BY type ORDER BY type")?;
        let types = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<Vec<(String, i64)>>>()?;
        Ok(types
            .into_iter()
            .filter(|(name, _)| EntityType::from_name(name).is_none())
            .collect())
    }

    /// The best `limit` records that contain every word of `query`, as whole words or as beginnings of words of at
    /// least two letters. Accents and case do not matter. Any input is allowed; one without words finds nothing.
    pub fn search(&self, query: &str, limit: usize) -> Result<SearchResults> {
        search::search(&self.conn, query, limit)
    }
}

enum Found {
    /// No file, or one without tables, and no sign that there was more.
    Nothing,
    Sound,
    /// All records are sound; pages of the search index, or unused ones, are not.
    DamagedIndex,
}

/// Looks at the database read-only: a damaged, newer or older file must not be written to.
fn examine(dir: &Path, lock: &Lock, migrations: &[&str]) -> Result<Found> {
    let path = dir.join(FILE);
    let (last, mut check_all) = lock.state()?;
    let mut version = 0;
    if path.try_exists()? {
        let conn = open_read_only(&path)?;
        version = schema::version(&conn)?;
        if version > migrations.len() {
            return Err(StoreError::NewerSchema {
                found: version,
                supported: migrations.len(),
            });
        }
        if version > 0 {
            check_all |= version < migrations.len();
            // After a crash the records are checked in full at once, the rest later: see `check_is_due`.
            let check = if check_all || files::was_interrupted(dir) {
                "integrity_check"
            } else {
                "quick_check"
            };
            let problems = schema::content_problems(&conn, version, check)?;
            if !problems.is_empty() {
                return Err(StoreError::Damaged(problems));
            }
            let found = writes(&conn)?;
            if found < last {
                return Err(StoreError::OlderFile { found, last });
            }
            if check_all && !schema::problems(&conn)?.is_empty() {
                return Ok(Found::DamagedIndex);
            }
        }
    }
    match version {
        0 if files::had_data(dir, lock)? => Err(StoreError::Missing),
        0 => Ok(Found::Nothing),
        _ => Ok(Found::Sound),
    }
}

/// Writes a new, empty database.
fn create(path: &Path, device: Device, migrations: &[&str]) -> Result<()> {
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    schema::migrate(&mut conn, path, migrations, 0)?;
    conn.execute(
        "INSERT INTO sync_state (one, device_id, hlc_node, hlc_last) VALUES (1, ?1, ?2, ?3)",
        params![
            device.id.to_string(),
            node_text(device),
            Hlc::ZERO.to_string()
        ],
    )?;
    search::reset(&mut conn)?;
    files::close(conn, path)
}

fn writes(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("SELECT writes FROM sync_state", [], |row| row.get(0))?)
}

/// Whether `new` has every change that is in `stored`: then merging the two gives `new`.
fn contains(new: &Json, mut stored: Json, entity: EntityType) -> Result<bool> {
    let (Json::Object(new), Json::Object(stored)) = (new, &mut stored) else {
        return Ok(false);
    };
    // Settings made before the fixed ID existed.
    if let (EntityType::Settings, Some(id)) = (entity, new.get("id")) {
        stored.insert("id".to_owned(), id.clone());
    }
    let merge = |other: &Object| merge_records(other, new, entity.child_collections());
    // Merged with itself as well, because a merge also tidies clocks.
    let same = || -> Result<bool, MergeError> { Ok(merge(stored)? == merge(new)?) };
    same().map_err(|error| match error {
        MergeError::Malformed(error) => StoreError::Decode(error),
        other => StoreError::Damaged(vec![other.to_string()]),
    })
}

pub(crate) fn node_text(device: Device) -> String {
    format!("{:016x}", device.hlc_node)
}

pub(crate) fn open_read_only(path: &Path) -> Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(Duration::from_secs(5))?;
    Ok(conn)
}

pub(crate) fn configure(conn: &Connection) -> Result<()> {
    conn.busy_timeout(Duration::from_secs(5))?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "FULL")?;
    conn.pragma_update(None, "foreign_keys", true)?;
    // Only macOS acts on these: a plain fsync there may stop at the cache of the drive.
    conn.pragma_update(None, "fullfsync", true)?;
    conn.pragma_update(None, "checkpoint_fullfsync", true)?;
    Ok(())
}

fn search_tables_only(context: AuthContext<'_>) -> Authorization {
    match context.action {
        AuthAction::Insert { table_name }
        | AuthAction::Delete { table_name }
        | AuthAction::DropTable { table_name }
        | AuthAction::Update { table_name, .. }
        | AuthAction::AlterTable { table_name, .. }
            if !table_name.starts_with("search_") && !table_name.starts_with("sqlite_") =>
        {
            Authorization::Deny
        }
        _ => Authorization::Allow,
    }
}

fn put(conn: &Connection, change: &Change) -> Result<()> {
    let kind = change.entity.as_str();
    // There is one settings record, whatever its ID.
    let stored: Option<(String, String)> = conn
        .prepare_cached(
            "SELECT id, payload FROM entities WHERE type = ?1 AND (id = ?2 OR type = 'settings')",
        )?
        .query_row([kind, &change.id], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    if let Some((id, payload)) = stored {
        let stored = Json::parse(payload.as_bytes())?;
        if stored == change.record {
            return Ok(());
        }
        if !contains(&change.record, stored, change.entity)? {
            return Err(StoreError::Stale {
                entity: change.entity,
                id: change.id.clone(),
            });
        }
        if id != change.id {
            conn.execute(
                "DELETE FROM entities WHERE type = ?1 AND id = ?2",
                [kind, &id],
            )?;
        }
    }
    // The sync columns stay: the new hash against the old `acked_sha256` is what makes the record unsent.
    conn.prepare_cached(
        "INSERT INTO entities (type, id, payload, is_deleted) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT DO UPDATE SET payload = excluded.payload, is_deleted = excluded.is_deleted",
    )?
    .execute(params![
        kind,
        change.id,
        change.record.to_canonical(),
        change.is_deleted
    ])?;
    Ok(())
}

fn load(conn: &Connection, skip_unknown: bool) -> Result<Database> {
    // One read transaction, so that a writer in between cannot split the result.
    let tx = conn.unchecked_transaction()?;
    let mut root = Object::new();
    let mut statement = tx.prepare("SELECT key, value FROM root_values")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let value = Json::parse(row.get_ref(1)?.as_bytes().map_err(rusqlite::Error::from)?)?;
        root.insert(row.get(0)?, value);
    }
    root.insert(
        "schemaVersion".to_owned(),
        Json::Int(Database::SCHEMA_VERSION),
    );
    root.insert("settings".to_owned(), AppSettings::untouched().to_json());

    let mut arrays: BTreeMap<String, Vec<Json>> = BTreeMap::new();
    let mut statement = tx.prepare("SELECT type, payload FROM entities ORDER BY type, id")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let kind: String = row.get(0)?;
        let Some(entity) = EntityType::from_name(&kind) else {
            if skip_unknown {
                continue;
            }
            return Err(StoreError::UnknownRecordType(kind));
        };
        let record = Json::parse(row.get_ref(1)?.as_bytes().map_err(rusqlite::Error::from)?)?;
        let key = entity.root_key().to_owned();
        if entity == EntityType::Settings {
            root.insert(key, record);
        } else {
            arrays.entry(key).or_default().push(record);
        }
    }
    for (key, records) in arrays {
        root.insert(key, Json::Array(records));
    }
    Ok(Database::from_json(&Json::Object(root))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_connection_cannot_write_records() {
        let dir = tempfile::tempdir().unwrap();
        let device = Device {
            id: Uuid::from_bytes([1; 16]),
            hlc_node: 1,
        };
        let store = Store::open(dir.path(), device, 0).unwrap();
        for sql in [
            "INSERT INTO entities (type, id, payload, is_deleted) VALUES ('task', '', '', 0)",
            "UPDATE entities SET payload = ''",
            "DELETE FROM note_ops",
            "DELETE FROM note_snapshots",
            "UPDATE sync_state SET hlc_last = ''",
            "DROP TABLE root_values",
            "ALTER TABLE entities ADD COLUMN more TEXT",
        ] {
            let error = store.index.execute_batch(sql).unwrap_err();
            assert_eq!(
                error.sqlite_error_code(),
                Some(rusqlite::ErrorCode::AuthorizationForStatementDenied),
                "{sql}"
            );
        }
    }
}
