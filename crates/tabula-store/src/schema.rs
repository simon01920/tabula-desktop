// SPDX-License-Identifier: AGPL-3.0-only
//! Table layout and the way from one version to the next. `PRAGMA user_version` = number of migrations applied.

use std::path::Path;

use rusqlite::types::{Value, ValueRef};
use rusqlite::{Connection, TransactionBehavior, params_from_iter};
use sha2::{Digest, Sha256};

use crate::backup::{self, Reason};
use crate::error::{Result, StoreError};

/// Applied in order, never changed after a release.
pub(crate) const MIGRATIONS: &[&str] = &[V1, V2, V3, V4];

/// The first version with the journals.
const JOURNALS: usize = 2;
/// The first version with parts of pages.
pub(crate) const PARTS: usize = 3;
/// The first version with files in pages.
pub(crate) const ATTACHMENTS: usize = 4;

const V4: &str = "
-- What each file in a page is (DATA_MODEL §3.6). A row never changes, except the two sync columns at its end. The bytes
-- are in the folder `attachments`, named by their hash.
CREATE TABLE attachments (
    id         TEXT NOT NULL PRIMARY KEY,
    kind       TEXT NOT NULL DEFAULT 'file',  -- open
    sha256     BLOB NOT NULL CHECK (length(sha256) = 32),
    byte_count INTEGER NOT NULL,
    mime_type  TEXT NOT NULL,
    file_name  TEXT NOT NULL,                 -- for display only
    owner_type TEXT NOT NULL CHECK (owner_type IN ('task', 'page')),
    owner_id   TEXT NOT NULL,
    copy_of    TEXT,                          -- the first original, never a copy
    web_mark   INTEGER NOT NULL DEFAULT 0,    -- 1: it came from the internet
    pixel_width  INTEGER,                     -- of a picture as it stands upright; both or neither
    pixel_height INTEGER,
    generated  TEXT,                          -- canonical JSON
    derived    TEXT,                          -- canonical JSON
    state      TEXT NOT NULL DEFAULT 'pending' CHECK (state IN ('pending', 'ready', 'released')),
    server_seq INTEGER                        -- NULL = not sent
) STRICT;
CREATE INDEX attachments_by_owner ON attachments (owner_type, owner_id);
CREATE INDEX attachments_by_file ON attachments (sha256);

-- Of this device: records that no note has named yet, since when by the age clock of tabula.lock.
CREATE TABLE unplaced_attachments (
    attachment_id TEXT NOT NULL PRIMARY KEY,
    age_ms        INTEGER NOT NULL
) STRICT;

-- Of this device: programs, scripts and shortcuts that the student has let run, by content and ending of the name.
CREATE TABLE run_allowed (
    sha256 BLOB NOT NULL,
    ending TEXT NOT NULL,
    PRIMARY KEY (sha256, ending)
) STRICT, WITHOUT ROWID;
";

const V3: &str = "
-- The unique key gets the part, which SQLite can only do in a new table. `bytes` is last, so that reading the other
-- columns does not pass over them.
CREATE TABLE new_note_ops (
    arrival            INTEGER PRIMARY KEY AUTOINCREMENT, -- order on this device
    op_id              TEXT NOT NULL UNIQUE,
    page_id            TEXT NOT NULL,
    part               TEXT NOT NULL DEFAULT '' CHECK (length(part) <= 64), -- '' = main part of the page
    device_id          TEXT NOT NULL,
    device_seq         INTEGER NOT NULL,
    seen               TEXT NOT NULL DEFAULT '{}', -- canonical JSON: news from other devices since the operation before
    engine             TEXT NOT NULL,
    engine_format      INTEGER NOT NULL,
    block_schema       INTEGER NOT NULL,
    sha256             BLOB NOT NULL,        -- of the original bytes
    stored_at_ms       INTEGER NOT NULL,     -- groups note history
    checked_at_ms      INTEGER,              -- NULL = from outside and not checked: never shown
    void               TEXT CHECK (void IN ('skipped', 'pruned')),
    voided_at_ms       INTEGER,
    quarantine_reason  TEXT,                 -- NULL = fine
    quarantined_at_ms  INTEGER,
    server_seq         INTEGER,              -- NULL = not sent
    bytes              BLOB,                 -- NULL only when void
    UNIQUE (page_id, part, device_id, device_seq),
    CHECK (bytes IS NOT NULL OR void IS NOT NULL),
    CHECK ((void IS NULL) = (voided_at_ms IS NULL)),
    CHECK ((quarantine_reason IS NULL) = (quarantined_at_ms IS NULL))
) STRICT;
-- No version before this one wrote operations.
INSERT INTO new_note_ops (arrival, op_id, page_id, device_id, device_seq, seen, engine, engine_format, block_schema,
                          sha256, stored_at_ms, void, voided_at_ms, quarantine_reason, quarantined_at_ms, server_seq,
                          bytes)
    SELECT arrival, op_id, page_id, device_id, device_seq, '{}', engine, engine_format, block_schema,
           sha256, stored_at_ms, void, voided_at_ms, quarantine_reason, quarantined_at_ms, server_seq, bytes
    FROM note_ops;
DROP TABLE note_ops;
ALTER TABLE new_note_ops RENAME TO note_ops;
-- Asked before every key press is stored, also in a note with 10,000 operations.
CREATE INDEX note_ops_versions ON note_ops (page_id, part, engine, engine_format, block_schema);
CREATE INDEX note_ops_closed ON note_ops (page_id, part)
    WHERE void IS NULL AND (quarantine_reason IS NOT NULL OR checked_at_ms IS NULL);

CREATE TABLE new_note_snapshots (
    snapshot_id   TEXT PRIMARY KEY,
    page_id       TEXT NOT NULL,
    part          TEXT NOT NULL DEFAULT '' CHECK (length(part) <= 64),
    coverage      TEXT NOT NULL,             -- JSON: device_id -> highest device_seq
    covers_seq    INTEGER,                   -- hint only
    engine        TEXT NOT NULL,
    engine_format INTEGER NOT NULL,
    block_schema  INTEGER NOT NULL,
    sha256        BLOB NOT NULL,
    created_at_ms INTEGER NOT NULL,
    checked_at_ms INTEGER,                   -- as in note_ops
    bytes         BLOB NOT NULL
) STRICT;
INSERT INTO new_note_snapshots (snapshot_id, page_id, coverage, covers_seq, engine, engine_format, block_schema,
                                sha256, created_at_ms, bytes)
    SELECT snapshot_id, page_id, coverage, covers_seq, engine, engine_format, block_schema,
           sha256, created_at_ms, bytes
    FROM note_snapshots;
DROP TABLE note_snapshots;
ALTER TABLE new_note_snapshots RENAME TO note_snapshots;
CREATE INDEX note_snapshots_by_part ON note_snapshots (page_id, part);

-- Pieces of notes that a merge swallowed or that could not be read. Offered once. Never synced.
CREATE TABLE recovered_texts (
    number        INTEGER PRIMARY KEY AUTOINCREMENT,
    page_id       TEXT NOT NULL,
    part          TEXT NOT NULL,
    kind          TEXT NOT NULL,             -- of the block
    text          TEXT NOT NULL,
    context       TEXT NOT NULL,             -- the whole block
    attributes    TEXT NOT NULL,             -- JSON
    is_incomplete INTEGER NOT NULL,
    found_at_ms   INTEGER NOT NULL,
    state         TEXT NOT NULL CHECK (state IN ('offered', 'inserted', 'dismissed')),
    UNIQUE (page_id, part, kind, text, context, attributes)
) STRICT;

-- Pages in \"Recently deleted\", since when by the age clock of tabula.lock.
CREATE TABLE page_trash (
    page_id TEXT PRIMARY KEY,
    age_ms  INTEGER NOT NULL
) STRICT;

-- Pages that are gone for good: their IDs must not come back.
CREATE TABLE purged_pages (
    page_id      TEXT PRIMARY KEY,
    purged_at_ms INTEGER NOT NULL
) STRICT;
";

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
/// migration that adds such a table adds a line here; one that adds columns to it adds another line for the same table,
/// which then counts. The columns must exist in every version since then.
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
    (
        PARTS,
        "note_ops",
        "SELECT arrival, op_id, page_id, part, device_id, device_seq, seen, engine, engine_format, block_schema,
                sha256, stored_at_ms, checked_at_ms, void, voided_at_ms, quarantine_reason, quarantined_at_ms, bytes
         FROM note_ops ORDER BY arrival",
    ),
    (
        PARTS,
        "note_snapshots",
        "SELECT snapshot_id, page_id, part, coverage, engine, engine_format, block_schema, bytes, sha256,
                created_at_ms, checked_at_ms
         FROM note_snapshots ORDER BY snapshot_id",
    ),
    (
        PARTS,
        "recovered_texts",
        "SELECT number, page_id, part, kind, text, context, attributes, is_incomplete, found_at_ms, state
         FROM recovered_texts ORDER BY number",
    ),
    (PARTS, "page_trash", "SELECT page_id, age_ms FROM page_trash ORDER BY page_id"),
    (PARTS, "purged_pages", "SELECT page_id, purged_at_ms FROM purged_pages ORDER BY page_id"),
    (
        ATTACHMENTS,
        "attachments",
        "SELECT id, kind, sha256, byte_count, mime_type, file_name, owner_type, owner_id, copy_of, web_mark, pixel_width,
                pixel_height, generated, derived, state
         FROM attachments ORDER BY id",
    ),
    (
        ATTACHMENTS,
        "unplaced_attachments",
        "SELECT attachment_id, age_ms FROM unplaced_attachments ORDER BY attachment_id",
    ),
    (ATTACHMENTS, "run_allowed", "SELECT sha256, ending FROM run_allowed ORDER BY sha256, ending"),
];

fn content(version: usize) -> impl Iterator<Item = (&'static str, &'static str)> {
    let known = move |(since, _, _): &&(usize, &str, &str)| *since <= version;
    CONTENT
        .iter()
        .enumerate()
        .filter(move |(_, entry)| known(entry))
        .filter(move |(at, entry)| {
            let mut newer = CONTENT[at + 1..].iter().filter(known);
            !newer.any(|other| other.1 == entry.1)
        })
        .map(|(_, (_, table, query))| (*table, *query))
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

    /// The version of this build.
    const NOW: usize = MIGRATIONS.len();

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
        fingerprint(&store.conn, NOW).unwrap()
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
        assert_eq!(version(&store.conn).unwrap(), NOW);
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
        assert_eq!(version(&store.conn).unwrap(), NOW);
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
        let steps = [V1, V2, V3, V4, "CREATE TABLE later (a TEXT) STRICT"];
        let store = Store::open_with(dir.path(), DEVICE, 2_000, &steps).unwrap();
        assert_eq!(version(&store.conn).unwrap(), NOW + 1);
        assert_eq!(fingerprint(&store.conn, NOW).unwrap(), before);
        store
            .conn
            .execute("INSERT INTO later VALUES ('x')", [])
            .unwrap();
        let kept = backups(dir.path()).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].reason, Reason::Migration);
        let copy = Connection::open(&kept[0].path).unwrap();
        assert_eq!(version(&copy).unwrap(), NOW);
        assert_eq!(fingerprint(&copy, NOW).unwrap(), before);
    }

    /// The way of a student's file from the build before: with a page, an operation, an edit to undo and a daily backup.
    #[test]
    fn version_3_gets_the_attachments_and_keeps_everything() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::open_with(dir.path(), DEVICE, 1_000, &MIGRATIONS[..3]).unwrap();
        store.import(&golden(), 1_000).unwrap();
        let page = Uuid::from_random([5; 16]);
        let session = store.session().unwrap();
        let new = crate::NewPage {
            id: page,
            title: "Vektory".to_owned(),
            icon: None,
            paper: None,
            subject_id: None,
            parent_page_id: None,
            spell_language: "sk".to_owned(),
        };
        let edit = session.edit_notebook(1_000, |edit| edit.create_page(&new).map(|_| ()));
        store
            .save_notebook(edit.unwrap(), Some("page.create"), 1_000)
            .unwrap();
        let operation = crate::NewOperation {
            op_id: Uuid::from_random([6; 16]),
            seen: crate::Seen::new(),
            bytes: vec![1, 2, 3],
        };
        let engine = crate::NOTE_ENGINE;
        store
            .append_note(page, crate::MAIN, engine, &[operation], 1_000)
            .unwrap();
        store.backup(Reason::Manual, 1_100).unwrap();
        let before = fingerprint(&store.conn, 3).unwrap();
        drop(store);

        // Broken off at its end first: nothing has changed, and there is a copy.
        let broken = format!("{V4} INSERT INTO nowhere VALUES (1);");
        let failed = Store::open_with(dir.path(), DEVICE, 1_500, &[V1, V2, V3, &broken]);
        let Some(StoreError::Migration {
            from: 3,
            to: 4,
            backup: Some(copy),
            ..
        }) = failed.err()
        else {
            panic!("not a failed migration");
        };
        for path in [dir.path().join("tabula.db"), copy] {
            let conn = Connection::open(path).unwrap();
            assert_eq!(version(&conn).unwrap(), 3);
            assert_eq!(fingerprint(&conn, 3).unwrap(), before);
            assert!(conn.prepare("SELECT * FROM attachments").is_err());
        }

        // Then twice for real: the second start finds nothing to do.
        for _ in 0..2 {
            let mut store = Store::open(dir.path(), DEVICE, 2_000).unwrap();
            assert_eq!(version(&store.conn).unwrap(), NOW);
            assert_eq!(fingerprint(&store.conn, 3).unwrap(), before);
            let (undo, _) = store.undo_labels().unwrap();
            assert_eq!(undo.as_deref(), Some("page.create"));
            // A backup of version 3 is no obstacle for the clean-up, which looks into all of them.
            assert_eq!(store.clean_attachments(2_000).unwrap(), 0);
        }
        let reasons: Vec<_> = backups(dir.path()).unwrap();
        let steps = reasons.iter().filter(|b| b.reason == Reason::Migration);
        assert_eq!(
            steps.count(),
            2,
            "one for each attempt that had something to do"
        );
        // The older app does not touch the new file.
        let old = Store::open_with(dir.path(), DEVICE, 3_000, &MIGRATIONS[..3]);
        assert!(matches!(
            old.err(),
            Some(StoreError::NewerSchema {
                found: NOW,
                supported: 3
            })
        ));
    }

    const MIGRATING: &str = "TABULA_MIGRATING_DIR";

    /// Not a test: the process that the next one kills.
    #[test]
    #[ignore = "helper process"]
    fn a_start_that_migrates() {
        if let Ok(dir) = std::env::var(MIGRATING) {
            eprintln!("go");
            Store::open(Path::new(&dir), DEVICE, 2_000).unwrap();
            eprintln!("done");
        }
    }

    /// Review 2026-12-31. A file of version 2 or 3 with records and operations stays whole, wherever the step ends.
    #[test]
    fn killing_the_step_to_this_version_changes_no_content() {
        for from in [2, 3] {
            kill_the_step(from);
        }
    }

    fn kill_the_step(from: usize) {
        use std::io::{BufRead, BufReader};
        use std::process::{Command, Stdio};
        use std::time::Duration;

        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("tabula.db");
        filled_v1(dir.path());
        let mut conn = Connection::open(&file).unwrap();
        apply(&mut conn, &[V1, V2], 1).unwrap();
        conn.execute_batch(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 4000)
             INSERT INTO note_ops (op_id, page_id, device_id, device_seq, engine, engine_format, block_schema, bytes,
                                   sha256, stored_at_ms)
             SELECT 'op' || i, 'page' || (i % 7), 'device', i, 'yjs-note', 1, 1, randomblob(500), randomblob(32), i
             FROM n;
             INSERT INTO note_snapshots VALUES ('s', 'page1', '{}', NULL, 'yjs-note', 1, 1, x'01', x'02', 5);",
        )
        .unwrap();
        if from > 2 {
            apply(&mut conn, &MIGRATIONS[..from], 2).unwrap();
        }
        let before = fingerprint(&conn, from).unwrap();
        crate::files::close(conn, &file).unwrap();
        let start = std::fs::read(&file).unwrap();
        let (mut old, mut new) = (0, 0);
        for kill in 0..12_u64 {
            for entry in std::fs::read_dir(dir.path()).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    std::fs::remove_dir_all(path).unwrap();
                } else {
                    std::fs::remove_file(path).unwrap();
                }
            }
            std::fs::write(&file, &start).unwrap();
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "schema::tests::a_start_that_migrates",
                    "--exact",
                    "--ignored",
                    "--nocapture",
                ])
                .env(MIGRATING, dir.path())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
            while lines.next().unwrap().unwrap() != "go" {}
            std::thread::sleep(Duration::from_millis(kill * 60));
            let _ = child.kill();
            child.wait().unwrap();
            let conn = Connection::open(&file).unwrap();
            assert_eq!(fingerprint(&conn, from).unwrap(), before, "kill {kill}");
            match version(&conn).unwrap() {
                NOW => new += 1,
                version if version == from => old += 1,
                other => panic!("version {other}"),
            }
            drop(conn);
            // The next start finishes the step.
            let store = Store::open(dir.path(), DEVICE, 3_000).unwrap();
            assert_eq!(version(&store.conn).unwrap(), NOW);
            assert_eq!(fingerprint(&store.conn, from).unwrap(), before);
            assert!(problems(&store.conn).unwrap().is_empty());
        }
        println!("version {from}: {old} kills before the end of the step, {new} after it");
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
            V3,
            V4,
            "ALTER TABLE entities ADD COLUMN more TEXT; CREATE TABLE later (a TEXT) STRICT",
        ];
        drop(Store::open_with(dir.path(), DEVICE, 2_000, &steps).unwrap());
        let store = backup::restore_with(dir.path(), &backup.path, DEVICE, 3_000, &steps).unwrap();
        assert_eq!(version(&store.conn).unwrap(), NOW + 1);
        assert_eq!(fingerprint(&store.conn, NOW).unwrap(), before);
        assert_eq!(fingerprint(&store.conn, NOW + 1).unwrap(), before);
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
            let steps = [V1, V2, V3, V4, "CREATE TABLE good (a TEXT)", bad];
            let error = Store::open_with(dir.path(), DEVICE, 2_000, &steps)
                .err()
                .unwrap();
            let StoreError::Migration {
                from: NOW,
                to: 6,
                backup: Some(backup),
                ..
            } = error
            else {
                panic!("{error:?}");
            };
            assert_eq!(
                fingerprint(&Connection::open(&backup).unwrap(), NOW).unwrap(),
                before
            );

            let store = Store::open(dir.path(), DEVICE, 3_000).unwrap();
            assert_eq!(version(&store.conn).unwrap(), NOW);
            assert_eq!(fingerprint(&store.conn, NOW).unwrap(), before);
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
        let steps = [V1, V2, V3, V4, "CREATE TABLE later (a TEXT)"];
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
                    found: 5,
                    supported: NOW
                })
            ));
        }
        let reader = crate::Reader::open(dir.path()).unwrap();
        assert_eq!(reader.load().unwrap().encode(), golden().encode());
        assert!(reader.conn.execute("DELETE FROM entities", []).is_err());
        assert_eq!(fingerprint(&reader.conn, NOW).unwrap(), before);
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
