// SPDX-License-Identifier: AGPL-3.0-only
//! Table layout and the way from one version to the next. `PRAGMA user_version` = number of migrations applied.

use std::path::Path;

use rusqlite::types::{Value, ValueRef};
use rusqlite::{Connection, TransactionBehavior, params_from_iter};
use sha2::{Digest, Sha256};

use crate::backup::{self, Reason};
use crate::error::{Result, StoreError};

/// Applied in order, never changed after a release.
pub(crate) const MIGRATIONS: &[&str] = &[V1, V2];

/// The first version with the journals.
const JOURNALS: usize = 2;

const V2: &str = "
-- The last edits on this device, for undo and redo. Never synced, never in a backup.
CREATE TABLE edit_journal (
    number       INTEGER PRIMARY KEY AUTOINCREMENT,
    label        TEXT NOT NULL,              -- a code of the interface, no text of the user
    edited_at_ms INTEGER NOT NULL,
    age_ms       INTEGER NOT NULL,           -- age clock of tabula.lock at that moment, for expiry
    is_undone    INTEGER NOT NULL,           -- 1: it takes back the undo
    undo         TEXT NOT NULL               -- JSON of the undo of tabula-core, whole records
) STRICT;

-- One row per import that stored something. The rest of what is known about it goes when the row goes.
CREATE TABLE import_batches (
    number      INTEGER PRIMARY KEY AUTOINCREMENT,
    at_ms       INTEGER NOT NULL,
    age_ms      INTEGER NOT NULL,            -- as in edit_journal
    file_sha256 BLOB,                        -- to say \"already imported\"; NULL = not a file, or not told
    bytes       INTEGER NOT NULL             -- size of the replaced values, for the limit
) STRICT;

-- Values of this device that an import replaced. Never synced.
CREATE TABLE overwritten_values (
    number     INTEGER PRIMARY KEY AUTOINCREMENT,
    batch      INTEGER NOT NULL REFERENCES import_batches ON DELETE CASCADE,
    type       TEXT NOT NULL,
    id         TEXT NOT NULL,
    collection TEXT,                         -- with child_id: the subtask or attachment that had the value
    child_id   TEXT,
    field      TEXT NOT NULL,                -- JSON key, or 'meta.isDeleted'
    lost       TEXT,                         -- canonical JSON; NULL = the field was empty
    lost_clock TEXT NOT NULL,
    kept_clock TEXT NOT NULL
) STRICT;
CREATE INDEX overwritten_values_by_batch ON overwritten_values (batch);

-- Records that an import created. One whose payload still has this hash was not edited since.
CREATE TABLE import_created (
    batch  INTEGER NOT NULL REFERENCES import_batches ON DELETE CASCADE,
    type   TEXT NOT NULL,
    id     TEXT NOT NULL,
    sha256 BLOB NOT NULL,
    PRIMARY KEY (batch, type, id)
) STRICT, WITHOUT ROWID;
";

const V1: &str = "
-- One row per structured record. `payload` is the truth: canonical mobile JSON, unknown keys included.
CREATE TABLE entities (
    type         TEXT NOT NULL,
    id           TEXT NOT NULL,
    payload      TEXT NOT NULL,
    is_deleted   INTEGER NOT NULL,           -- copy of payload.meta.isDeleted
    row_version  INTEGER,                    -- of the server row last seen
    base_meta    TEXT,                       -- `meta` last acknowledged by the server
    acked_sha256 BLOB,                       -- payload hash last acknowledged; differs = unsent
    PRIMARY KEY (type, id)
) STRICT;
CREATE UNIQUE INDEX one_settings_record ON entities (type) WHERE type = 'settings';

-- Root keys of the document that this version does not know, as canonical JSON.
CREATE TABLE root_values (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
) STRICT;

-- Rows are never removed while the page exists; a void one is only emptied.
CREATE TABLE note_ops (
    arrival            INTEGER PRIMARY KEY AUTOINCREMENT, -- order on this device
    op_id              TEXT NOT NULL UNIQUE,
    page_id            TEXT NOT NULL,
    device_id          TEXT NOT NULL,
    device_seq         INTEGER NOT NULL,
    engine             TEXT NOT NULL,
    engine_format      INTEGER NOT NULL,
    block_schema       INTEGER NOT NULL,
    bytes              BLOB,                 -- NULL only when void
    sha256             BLOB NOT NULL,        -- of the original bytes
    stored_at_ms       INTEGER NOT NULL,     -- groups note history
    void               TEXT CHECK (void IN ('skipped', 'pruned')),
    voided_at_ms       INTEGER,
    quarantine_reason  TEXT,                 -- NULL = fine
    quarantined_at_ms  INTEGER,
    server_seq         INTEGER,              -- NULL = not sent
    UNIQUE (page_id, device_id, device_seq),
    CHECK (bytes IS NOT NULL OR void IS NOT NULL),
    CHECK ((void IS NULL) = (voided_at_ms IS NULL)),
    CHECK ((quarantine_reason IS NULL) = (quarantined_at_ms IS NULL))
) STRICT;

CREATE TABLE note_snapshots (
    snapshot_id   TEXT PRIMARY KEY,
    page_id       TEXT NOT NULL,
    coverage      TEXT NOT NULL,             -- JSON: device_id -> highest device_seq
    covers_seq    INTEGER,                   -- hint only
    engine        TEXT NOT NULL,
    engine_format INTEGER NOT NULL,
    block_schema  INTEGER NOT NULL,
    bytes         BLOB NOT NULL,
    sha256        BLOB NOT NULL,
    created_at_ms INTEGER NOT NULL
) STRICT;
CREATE INDEX note_snapshots_by_page ON note_snapshots (page_id);

CREATE TABLE sync_state (
    one             INTEGER PRIMARY KEY CHECK (one = 1),
    device_id       TEXT NOT NULL,
    hlc_node        TEXT NOT NULL,           -- 16 hex digits
    hlc_last        TEXT NOT NULL,
    writes          INTEGER NOT NULL DEFAULT 0, -- batches stored; compared with tabula.lock
    clock_offset_ms INTEGER,
    account_id      TEXT,
    epoch           TEXT,
    record_cursor   INTEGER NOT NULL DEFAULT 0,
    content_cursor  INTEGER NOT NULL DEFAULT 0
) STRICT;

-- Which indexing rules the search tables follow; 0 = out of date. Search tables themselves: search.rs.
CREATE TABLE search_state (
    one     INTEGER PRIMARY KEY CHECK (one = 1),
    version INTEGER NOT NULL
) STRICT;
INSERT INTO search_state VALUES (1, 0);

-- Records whose newest state is not in the search tables yet. Written together with the record.
CREATE TABLE search_pending (
    type TEXT NOT NULL,
    id   TEXT NOT NULL,
    PRIMARY KEY (type, id)
) STRICT, WITHOUT ROWID;
";

pub(crate) fn version(conn: &Connection) -> Result<usize> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    usize::try_from(version)
        .map_err(|_| StoreError::Damaged(vec![format!("schema version {version}")]))
}

/// The tables that cannot be rebuilt: the version that added each, its name, and what identifies its content. A
/// migration that adds such a table adds a line here. The columns must exist in every version since then.
const CONTENT: &[(usize, &str, &str)] = &[
    (1, "entities", "SELECT type, id, payload FROM entities ORDER BY type, id"),
    (1, "root_values", "SELECT key, value FROM root_values ORDER BY key"),
    (
        1,
        "note_ops",
        "SELECT arrival, op_id, page_id, device_id, device_seq, engine, engine_format, block_schema, bytes, sha256,
                stored_at_ms, void, voided_at_ms, quarantine_reason, quarantined_at_ms
         FROM note_ops ORDER BY arrival",
    ),
    (
        1,
        "note_snapshots",
        "SELECT snapshot_id, page_id, coverage, engine, engine_format, block_schema, bytes, sha256, created_at_ms
         FROM note_snapshots ORDER BY snapshot_id",
    ),
    (
        JOURNALS,
        "import_batches",
        "SELECT number, at_ms, age_ms, file_sha256, bytes FROM import_batches ORDER BY number",
    ),
    (
        JOURNALS,
        "overwritten_values",
        "SELECT number, batch, type, id, collection, child_id, field, lost, lost_clock, kept_clock
         FROM overwritten_values ORDER BY number",
    ),
    (
        JOURNALS,
        "import_created",
        "SELECT batch, type, id, sha256 FROM import_created ORDER BY batch, type, id",
    ),
];

fn content(version: usize) -> impl Iterator<Item = (&'static str, &'static str)> {
    CONTENT
        .iter()
        .filter(move |(since, _, _)| *since <= version)
        .map(|(_, table, query)| (*table, *query))
}

/// The tables to rescue from a file whose search index is damaged.
fn kept_tables(version: usize) -> impl Iterator<Item = &'static str> {
    content(version)
        .map(|(table, _)| table)
        .chain(["sync_state"])
        .chain((version >= JOURNALS).then_some("edit_journal"))
}

/// Empties the edit journal, so that text deleted from the planner does not live on in backups.
pub(crate) fn forget_edits(conn: &Connection) -> Result<()> {
    if version(conn)? >= JOURNALS {
        conn.pragma_update(None, "secure_delete", true)?;
        conn.execute("DELETE FROM edit_journal", [])?;
    }
    Ok(())
}

/// Everything `PRAGMA integrity_check` reports about the whole file; empty = sound.
pub(crate) fn problems(conn: &Connection) -> Result<Vec<String>> {
    run_check(conn, "PRAGMA integrity_check")
}

/// Problems of the tables that cannot be rebuilt. `check` is `quick_check` or `integrity_check`.
pub(crate) fn content_problems(
    conn: &Connection,
    version: usize,
    check: &str,
) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for table in kept_tables(version) {
        problems.extend(run_check(conn, &format!("PRAGMA {check}({table})"))?);
    }
    Ok(problems)
}

fn run_check(conn: &Connection, pragma: &str) -> Result<Vec<String>> {
    let mut statement = conn.prepare(pragma)?;
    let mut lines = Vec::new();
    for line in statement.query_map([], |row| row.get::<_, String>(0))? {
        match line.map_err(StoreError::from) {
            Ok(line) if line == "ok" => {}
            Ok(line) => lines.push(line),
            // A search index can be so damaged that its own check fails.
            Err(StoreError::Damaged(problems)) => {
                lines.extend(problems);
                break;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(lines)
}

/// Writes everything but the search index of `from` into the empty database `to`, with the same schema version.
pub(crate) fn copy_content(
    from: &Connection,
    to: &mut Connection,
    migrations: &[&str],
) -> Result<()> {
    // One read transaction, so that all tables are of one moment.
    let from = from.unchecked_transaction()?;
    let version = version(&from)?;
    apply(to, &migrations[..version], 0)?;
    let tx = to.transaction()?;
    for table in kept_tables(version) {
        let mut rows = from.prepare(&format!("SELECT * FROM {table}"))?;
        let columns = rows.column_count();
        let marks = vec!["?"; columns].join(", ");
        let mut insert = tx.prepare(&format!("INSERT INTO {table} VALUES ({marks})"))?;
        let mut rows = rows.query([])?;
        while let Some(row) = rows.next()? {
            let values = (0..columns)
                .map(|column| row.get::<_, Value>(column))
                .collect::<rusqlite::Result<Vec<_>>>()?;
            insert.execute(params_from_iter(values))?;
        }
    }
    if fingerprint(&from, version)? != fingerprint(&tx, version)? {
        return Err(StoreError::Damaged(vec!["the copy differs".to_owned()]));
    }
    Ok(tx.commit()?)
}

/// Brings the database to the newest of `migrations`, or leaves it as it was.
pub(crate) fn migrate(
    conn: &mut Connection,
    dir: &Path,
    migrations: &[&str],
    now_ms: i64,
) -> Result<()> {
    let (from, to) = (version(conn)?, migrations.len());
    if from >= to {
        return Ok(());
    }
    // Version 0 is a file without tables: nothing to save.
    let backup = match from {
        0 => None,
        _ => Some(
            backup::create(conn, dir, Reason::Migration, now_ms, migrations)?
                .0
                .path,
        ),
    };
    apply(conn, migrations, from).map_err(|source| StoreError::Migration {
        from,
        to,
        backup,
        source: Box::new(source),
    })
}

fn apply(conn: &mut Connection, migrations: &[&str], from: usize) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let before = if from == 0 {
        None
    } else {
        Some(fingerprint(&tx, from)?)
    };
    for migration in &migrations[from..] {
        tx.execute_batch(migration)?;
    }
    tx.pragma_update(None, "user_version", migrations.len() as i64)?;
    let mut problems = problems(&tx)?;
    // The first migration that is meant to change content has to declare it here.
    if before.is_some_and(|before| fingerprint(&tx, from).ok() != Some(before)) {
        problems.push("the migration changed stored content".to_owned());
    }
    if !problems.is_empty() {
        return Err(StoreError::Damaged(problems));
    }
    Ok(tx.commit()?)
}

/// SHA-256 over all content that cannot be rebuilt, as far as schema `version` has it. To compare two files, use the
/// lower of their versions.
pub(crate) fn fingerprint(conn: &Connection, version: usize) -> Result<[u8; 32]> {
    let mut hash = Sha256::new();
    for (_, query) in content(version) {
        let mut statement = conn.prepare(query)?;
        let columns = statement.column_count();
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            for column in 0..columns {
                let number;
                let bytes = match row.get_ref(column)? {
                    ValueRef::Text(bytes) | ValueRef::Blob(bytes) => bytes,
                    ValueRef::Integer(value) => {
                        number = value.to_le_bytes();
                        &number
                    }
                    ValueRef::Null | ValueRef::Real(_) => &[],
                };
                hash.update((bytes.len() as u64).to_le_bytes());
                hash.update(bytes);
            }
        }
        // Keeps the last row of one table apart from the first of the next.
        hash.update([0xFF; 8]);
    }
    Ok(hash.finalize().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backup::{backups, restore};
    use crate::store::{Device, Store};
    use tabula_core::{Database, Record, Uuid};

    const DEVICE: Device = Device {
        id: Uuid::from_bytes([1; 16]),
        hlc_node: 7,
    };

    fn golden() -> Database {
        let bytes = include_bytes!("../../../tests/fixtures/mobile-golden/secondary.database.json");
        Database::open(bytes).unwrap()
    }

    fn filled(dir: &Path) -> [u8; 32] {
        let mut store = Store::open(dir, DEVICE, 1_000).unwrap();
        store.import(&golden(), 1_000).unwrap();
        fingerprint(&store.conn, 2).unwrap()
    }

    /// A file of version 1 with records, as the first builds wrote it.
    fn filled_v1(dir: &Path) -> [u8; 32] {
        let mut conn = Connection::open(dir.join("tabula.db")).unwrap();
        crate::store::configure(&conn).unwrap();
        apply(&mut conn, &[V1], 0).unwrap();
        conn.execute(
            "INSERT INTO sync_state (one, device_id, hlc_node, hlc_last) VALUES (1, ?1, ?2, ?3)",
            [
                DEVICE.id.to_string(),
                format!("{:016x}", DEVICE.hlc_node),
                tabula_core::Hlc::ZERO.to_string(),
            ],
        )
        .unwrap();
        for task in &golden().tasks {
            conn.execute(
                "INSERT INTO entities (type, id, payload, is_deleted) VALUES ('task', ?1, ?2, ?3)",
                rusqlite::params![task.id.to_string(), task.encode(), task.is_deleted()],
            )
            .unwrap();
        }
        fingerprint(&conn, 1).unwrap()
    }

    #[test]
    fn version_1_gets_the_journals_after_a_backup() {
        let dir = tempfile::tempdir().unwrap();
        let before = filled_v1(dir.path());
        let store = Store::open(dir.path(), DEVICE, 2_000).unwrap();
        assert_eq!(version(&store.conn).unwrap(), 2);
        assert_eq!(fingerprint(&store.conn, 1).unwrap(), before);
        assert!(store.overwritten_values().unwrap().is_empty());
        assert_eq!(store.undo_labels().unwrap(), (None, None));
        drop(store);
        // The backup from before the step can still be put back.
        let backup = backups(dir.path()).unwrap().remove(0);
        assert_eq!(backup.reason, Reason::Migration);
        assert_eq!(
            version(&Connection::open(&backup.path).unwrap()).unwrap(),
            1
        );
        let store = restore(dir.path(), &backup.path, DEVICE, 3_000).unwrap();
        assert_eq!(version(&store.conn).unwrap(), 2);
        assert_eq!(fingerprint(&store.conn, 1).unwrap(), before);
    }

    #[test]
    fn a_failed_step_from_version_1_changes_nothing_and_leaves_a_backup() {
        let dir = tempfile::tempdir().unwrap();
        let before = filled_v1(dir.path());
        // The real step, broken off at its end.
        let broken = format!("{V2} INSERT INTO nowhere VALUES (1);");
        let result = Store::open_with(dir.path(), DEVICE, 2_000, &[V1, &broken]);
        let Some(StoreError::Migration {
            from: 1,
            to: 2,
            backup: Some(backup),
            ..
        }) = result.err()
        else {
            panic!("not a failed migration");
        };
        for path in [dir.path().join("tabula.db"), backup] {
            let conn = Connection::open(path).unwrap();
            assert_eq!(version(&conn).unwrap(), 1);
            assert_eq!(fingerprint(&conn, 1).unwrap(), before);
            assert!(conn.prepare("SELECT * FROM edit_journal").is_err());
        }
        Store::open(dir.path(), DEVICE, 3_000).unwrap();
    }

    #[test]
    fn a_new_version_is_applied_after_a_backup() {
        let dir = tempfile::tempdir().unwrap();
        let before = filled(dir.path());
        let steps = [V1, V2, "CREATE TABLE later (a TEXT) STRICT"];
        let store = Store::open_with(dir.path(), DEVICE, 2_000, &steps).unwrap();
        assert_eq!(version(&store.conn).unwrap(), 3);
        assert_eq!(fingerprint(&store.conn, 2).unwrap(), before);
        store
            .conn
            .execute("INSERT INTO later VALUES ('x')", [])
            .unwrap();
        let kept = backups(dir.path()).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].reason, Reason::Migration);
        let copy = Connection::open(&kept[0].path).unwrap();
        assert_eq!(version(&copy).unwrap(), 2);
        assert_eq!(fingerprint(&copy, 2).unwrap(), before);
    }

    #[test]
    fn a_later_version_reads_old_files_and_backups() {
        let dir = tempfile::tempdir().unwrap();
        let before = filled(dir.path());
        let old = Store::open(dir.path(), DEVICE, 1_500).unwrap();
        let backup = old.backup(Reason::Manual, 1_500).unwrap();
        drop(old);
        let steps = [
            V1,
            V2,
            "ALTER TABLE entities ADD COLUMN more TEXT; CREATE TABLE later (a TEXT) STRICT",
        ];
        drop(Store::open_with(dir.path(), DEVICE, 2_000, &steps).unwrap());
        let store = backup::restore_with(dir.path(), &backup.path, DEVICE, 3_000, &steps).unwrap();
        assert_eq!(version(&store.conn).unwrap(), 3);
        assert_eq!(fingerprint(&store.conn, 2).unwrap(), before);
        assert_eq!(fingerprint(&store.conn, 3).unwrap(), before);
    }

    #[test]
    fn a_failed_migration_changes_nothing_and_leaves_a_backup() {
        for bad in [
            "CREATE TABLE later (a TEXT); INSERT INTO nowhere VALUES (1);",
            "CREATE TABLE later (a TEXT); UPDATE entities SET payload = '{}' WHERE type = 'task';",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let before = filled(dir.path());
            // A good step before the bad one is rolled back as well.
            let steps = [V1, V2, "CREATE TABLE good (a TEXT)", bad];
            let error = Store::open_with(dir.path(), DEVICE, 2_000, &steps)
                .err()
                .unwrap();
            let StoreError::Migration {
                from: 2,
                to: 4,
                backup: Some(backup),
                ..
            } = error
            else {
                panic!("{error:?}");
            };
            assert_eq!(
                fingerprint(&Connection::open(&backup).unwrap(), 2).unwrap(),
                before
            );

            let store = Store::open(dir.path(), DEVICE, 3_000).unwrap();
            assert_eq!(version(&store.conn).unwrap(), 2);
            assert_eq!(fingerprint(&store.conn, 2).unwrap(), before);
            let extra: i64 = store
                .conn
                .query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE name IN ('good', 'later')",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(extra, 0);
        }
    }

    #[test]
    fn a_newer_database_is_only_readable() {
        let dir = tempfile::tempdir().unwrap();
        let before = filled(dir.path());
        let steps = [V1, V2, "CREATE TABLE later (a TEXT)"];
        let store = Store::open_with(dir.path(), DEVICE, 2_000, &steps).unwrap();
        // A backup of the newer version cannot be put back either.
        let newer = store.backup(Reason::Manual, 3_000).unwrap();
        drop(store);
        let file = dir.path().join("tabula.db");
        let bytes = std::fs::read(&file).unwrap();

        for result in [
            Store::open(dir.path(), DEVICE, 4_000),
            restore(dir.path(), &newer.path, DEVICE, 4_000),
        ] {
            assert!(matches!(
                result.err(),
                Some(StoreError::NewerSchema {
                    found: 3,
                    supported: 2
                })
            ));
        }
        let reader = crate::Reader::open(dir.path()).unwrap();
        assert_eq!(reader.load().unwrap().encode(), golden().encode());
        assert!(reader.conn.execute("DELETE FROM entities", []).is_err());
        assert_eq!(fingerprint(&reader.conn, 2).unwrap(), before);
        drop(reader);
        assert_eq!(std::fs::read(&file).unwrap(), bytes);
    }

    #[test]
    fn pragmas() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path(), DEVICE, 0).unwrap();
        for (pragma, expected) in [
            ("synchronous", "2"),
            ("foreign_keys", "1"),
            ("busy_timeout", "5000"),
            ("fullfsync", "1"),
            ("journal_mode", "wal"),
        ] {
            let value: rusqlite::types::Value = store
                .conn
                .query_row(&format!("PRAGMA {pragma}"), [], |row| row.get(0))
                .unwrap();
            let text = match value {
                rusqlite::types::Value::Integer(number) => number.to_string(),
                rusqlite::types::Value::Text(text) => text,
                other => panic!("{other:?}"),
            };
            assert_eq!(text, expected, "{pragma}");
        }
    }
}
