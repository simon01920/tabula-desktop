// SPDX-License-Identifier: AGPL-3.0-only
//! Operation log, snapshots and derived tables in SQLite. Disposable spike code.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tabula_notes::{Operation, Replica, Seen, Snapshot};

pub type Res<T> = Result<T, String>;
pub fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}
pub fn sha(bytes: &[u8]) -> Vec<u8> {
    Sha256::digest(bytes).to_vec()
}

pub struct Store {
    pub db: Connection,
    pub commit_delay: Duration,
    pub fail_every: u64,
    calls: u64,
    /// Notes kept in memory between received operations; dropped on any other write.
    cache: HashMap<String, Replica>,
}

pub struct Loaded {
    pub replica: Replica,
    /// What an editor applies, in this order: the snapshot, then every ready operation after it.
    pub updates: Vec<Vec<u8>>,
    pub min_reader: i64,
    /// "snapshot#<id>" or "ops"
    pub source: String,
    pub bad_snapshots: usize,
    pub bad_ops: usize,
}

struct Row {
    device: String,
    seq: u64,
    seen: Seen,
    bytes: Vec<u8>,
}

impl Row {
    fn operation(&self) -> Operation<'_> {
        Operation { device: &self.device, seq: self.seq, seen: &self.seen, bytes: &self.bytes }
    }
}

pub struct Op<'a> {
    pub op_id: &'a str,
    pub note: &'a str,
    pub device: &'a str,
    pub schema: i64,
    /// Received operations carry the writer's number; local ones get the next number here.
    pub seq: Option<i64>,
    pub seen: Seen,
    pub bytes: &'a [u8],
}

impl Store {
    pub fn open(path: &Path) -> Res<Self> {
        let db = Connection::open(path).map_err(err)?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA fullfsync=ON;
             CREATE TABLE IF NOT EXISTS note_ops(
               arrival INTEGER PRIMARY KEY, op_id TEXT NOT NULL UNIQUE, note_id TEXT NOT NULL,
               device_id TEXT NOT NULL, seq INTEGER NOT NULL, seen TEXT NOT NULL, engine TEXT NOT NULL DEFAULT 'yjs',
               format_v INTEGER NOT NULL DEFAULT 1, schema_v INTEGER NOT NULL, payload BLOB NOT NULL,
               sha256 BLOB NOT NULL, server_seq INTEGER, UNIQUE(device_id, note_id, seq));
             CREATE TABLE IF NOT EXISTS note_snapshots(
               id INTEGER PRIMARY KEY, note_id TEXT NOT NULL, covers TEXT NOT NULL,
               schema_v INTEGER NOT NULL, payload BLOB NOT NULL, sha256 BLOB NOT NULL);
             CREATE TABLE IF NOT EXISTS quarantine(op_id TEXT PRIMARY KEY, note_id TEXT, payload BLOB, reason TEXT);
             CREATE TABLE IF NOT EXISTS tasks(id TEXT PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE IF NOT EXISTS attachments(id TEXT PRIMARY KEY, bytes BLOB);
             CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY, v TEXT NOT NULL);
             CREATE VIRTUAL TABLE IF NOT EXISTS blocks_fts USING fts5(
               note_id UNINDEXED, block_id UNINDEXED, text, tokenize='unicode61 remove_diacritics 2');
             CREATE TABLE IF NOT EXISTS block_links(note_id TEXT, block_id TEXT, kind TEXT, target TEXT);",
        )
        .map_err(err)?;
        let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        Ok(Self {
            db,
            commit_delay: Duration::from_millis(env("SPIKE_COMMIT_DELAY_MS")),
            fail_every: env("SPIKE_FAIL_EVERY"),
            calls: 0,
            cache: HashMap::new(),
        })
    }

    /// Returns only after COMMIT, so the answer to the editor means "durable".
    pub fn append(&mut self, op: &Op) -> Res<i64> {
        self.cache.remove(op.note);
        self.calls += 1;
        if self.fail_every > 0 && self.calls % self.fail_every == 0 {
            return Err("injected storage failure".into());
        }
        let delay = self.commit_delay;
        let tx = self.db.transaction().map_err(err)?;
        let seq = insert_op(&tx, op)?;
        std::thread::sleep(delay);
        tx.commit().map_err(err)?;
        Ok(seq)
    }

    /// `/homework`: the row and the operation commit together or not at all.
    pub fn create_task(&mut self, op: &Op, id: &str, title: &str, abort_at: &str) -> Res<i64> {
        let abort = |step: &str| {
            if abort_at == step {
                std::process::abort();
            }
        };
        let tx = self.db.transaction().map_err(err)?;
        abort("begin");
        tx.execute("INSERT INTO tasks(id,title) VALUES(?,?)", [id, title]).map_err(err)?;
        abort("row");
        let seq = insert_op(&tx, op)?;
        abort("op");
        tx.commit().map_err(err)?;
        abort("commit");
        Ok(seq)
    }

    /// Stored on arrival, ready or not; refused bytes are kept in quarantine. Returns the updates
    /// that an open editor may now apply, with the device and number of each.
    pub fn receive(&mut self, op: &Op) -> Res<(Value, Vec<Vec<u8>>)> {
        let mut replica = match self.cache.remove(op.note) {
            Some(replica) => replica,
            None => self.load(op.note)?.replica,
        };
        let seq = u64::try_from(op.seq.unwrap_or(0)).map_err(err)?;
        let incoming = Operation { device: op.device, seq, seen: &op.seen, bytes: op.bytes };
        match replica.receive([incoming]) {
            Ok(ready) => {
                self.append(op)?;
                let updates = ready.iter().map(|(device, seq)| self.payload(op.note, device, *seq)).collect::<Res<_>>()?;
                let answer = json!({ "ok": true, "ready": ready, "waiting": replica.waiting() });
                self.cache.insert(op.note.to_owned(), replica);
                Ok((answer, updates))
            }
            Err(reason) => {
                self.db
                    .execute(
                        "INSERT OR IGNORE INTO quarantine VALUES(?,?,?,?)",
                        params![op.op_id, op.note, op.bytes, reason.to_string()],
                    )
                    .map_err(err)?;
                Ok((json!({ "ok": false, "reason": reason.to_string() }), vec![]))
            }
        }
    }

    fn payload(&self, note: &str, device: &str, seq: u64) -> Res<Vec<u8>> {
        self.db
            .prepare_cached("SELECT payload FROM note_ops WHERE note_id=? AND device_id=? AND seq=?")
            .map_err(err)?
            .query_row(params![note, device, seq as i64], |r| r.get(0))
            .map_err(err)
    }

    pub fn load(&self, note: &str) -> Res<Loaded> {
        let mut base = None;
        let mut out = Loaded { replica: Replica::default(), updates: vec![], min_reader: 0, source: "ops".into(), bad_snapshots: 0, bad_ops: 0 };
        let mut q = self
            .db
            .prepare_cached("SELECT id,covers,schema_v,payload,sha256 FROM note_snapshots WHERE note_id=? ORDER BY id DESC")
            .map_err(err)?;
        let snapshots = q
            .query_map([note], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, Vec<u8>>(3)?, r.get::<_, Vec<u8>>(4)?))
            })
            .map_err(err)?;
        for snapshot in snapshots {
            let (id, map, schema, payload, hash) = snapshot.map_err(err)?;
            if sha(&payload) == hash {
                base = Some(Snapshot { bytes: payload.clone(), covers: serde_json::from_str(&map).map_err(err)? });
                out.source = format!("snapshot#{id}");
                out.min_reader = schema;
                out.updates.push(payload);
                break;
            }
            out.bad_snapshots += 1;
        }
        let mut q = self
            .db
            .prepare_cached("SELECT device_id,seq,schema_v,payload,sha256,seen FROM note_ops WHERE note_id=? ORDER BY arrival")
            .map_err(err)?;
        let ops = q
            .query_map([note], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, Vec<u8>>(3)?, r.get::<_, Vec<u8>>(4)?, r.get::<_, String>(5)?))
            })
            .map_err(err)?;
        let mut rows = Vec::new();
        for op in ops {
            let (device, seq, schema, payload, hash, seen) = op.map_err(err)?;
            out.min_reader = out.min_reader.max(schema);
            if sha(&payload) != hash {
                // Whatever was written after it waits.
                out.bad_ops += 1;
                continue;
            }
            rows.push(Row { device, seq: seq as u64, seen: serde_json::from_str(&seen).map_err(err)?, bytes: payload });
        }
        out.replica = Replica::open(base.as_ref(), []).map_err(err)?;
        let ready = out.replica.receive(rows.iter().map(Row::operation)).map_err(err)?;
        let mut bytes: HashMap<_, _> = rows.into_iter().map(|row| ((row.device, row.seq), row.bytes)).collect();
        out.updates.extend(ready.iter().filter_map(|id| bytes.remove(id)));
        Ok(out)
    }

    pub fn snapshot(&mut self, note_id: &str) -> Res<Value> {
        let loaded = self.load(note_id)?;
        let Snapshot { bytes: payload, covers } = loaded.replica.snapshot().map_err(err)?;
        let tx = self.db.transaction().map_err(err)?;
        tx.execute(
            "INSERT INTO note_snapshots(note_id,covers,schema_v,payload,sha256) VALUES(?,?,?,?,?)",
            params![note_id, json!(covers).to_string(), loaded.min_reader, payload, sha(&payload)],
        )
        .map_err(err)?;
        tx.execute(
            "DELETE FROM note_snapshots WHERE note_id=?1 AND id NOT IN
             (SELECT id FROM note_snapshots WHERE note_id=?1 ORDER BY id DESC LIMIT 2)",
            [note_id],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(json!({ "bytes": payload.len(), "covers": covers }))
    }

    /// Hash of every authoritative note row, in a fixed order.
    pub fn log_hash(&self) -> Res<String> {
        let mut hasher = Sha256::new();
        for sql in [
            "SELECT op_id||'|'||note_id||'|'||device_id||'|'||seq||'|'||schema_v||'|', payload||x'', sha256 FROM note_ops ORDER BY arrival",
            "SELECT id||'|'||note_id||'|'||covers||'|'||schema_v||'|', payload||x'', sha256 FROM note_snapshots ORDER BY id",
        ] {
            let mut q = self.db.prepare(sql).map_err(err)?;
            let mut rows = q.query([]).map_err(err)?;
            while let Some(row) = rows.next().map_err(err)? {
                hasher.update(row.get::<_, String>(0).map_err(err)?);
                for column in [1, 2] {
                    hasher.update(row.get_ref(column).map_err(err)?.as_bytes().map_err(err)?);
                }
            }
        }
        Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }
}

fn insert_op(tx: &Transaction, op: &Op) -> Res<i64> {
    let hash = sha(op.bytes);
    let seen = json!(op.seen).to_string();
    let known: Option<(i64, Vec<u8>, String)> = tx
        .query_row("SELECT seq, sha256, seen FROM note_ops WHERE op_id=?", [op.op_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(err)?;
    if let Some((seq, old, old_seen)) = known {
        // A retry is success without a second row; other bytes under the same id are an error.
        return if old == hash && old_seen == seen { Ok(seq) } else { Err("op_id reused with other bytes".into()) };
    }
    let seq = match op.seq {
        Some(seq) => seq,
        None => tx
            .query_row(
                "SELECT coalesce(max(seq),0)+1 FROM note_ops WHERE device_id=? AND note_id=?",
                [op.device, op.note],
                |r| r.get(0),
            )
            .map_err(err)?,
    };
    tx.execute(
        "INSERT INTO note_ops(op_id,note_id,device_id,seq,schema_v,payload,sha256,seen) VALUES(?,?,?,?,?,?,?,?)",
        params![op.op_id, op.note, op.device, seq, op.schema, op.bytes, hash, seen],
    )
    .map_err(err)?;
    Ok(seq)
}

/// Drops and rebuilds every derived table through a connection that cannot write note tables.
/// Also returns what happened when that connection tried to.
pub fn rebuild_index(path: &Path, store: &Store) -> Res<Value> {
    let mut db = Connection::open(path).map_err(err)?;
    db.busy_timeout(Duration::from_secs(10)).map_err(err)?;
    db.authorizer(Some(|ctx: AuthContext<'_>| match ctx.action {
        AuthAction::Insert { table_name } | AuthAction::Update { table_name, .. } | AuthAction::Delete { table_name }
            if table_name.starts_with("note_") =>
        {
            Authorization::Deny
        }
        AuthAction::DropTable { table_name } | AuthAction::AlterTable { table_name, .. } if table_name.starts_with("note_") => {
            Authorization::Deny
        }
        _ => Authorization::Allow,
    }))
    .map_err(err)?;
    let denied: Vec<String> = ["DELETE FROM note_ops", "UPDATE note_ops SET payload=x''", "DROP TABLE note_snapshots"]
        .iter()
        .map(|sql| db.execute(sql, []).map_or_else(err, |n| format!("NOT DENIED ({n} rows)")))
        .collect();
    let tx = db.transaction().map_err(err)?;
    tx.execute_batch(
        "DROP TABLE blocks_fts; DROP TABLE block_links;
         CREATE VIRTUAL TABLE blocks_fts USING fts5(
           note_id UNINDEXED, block_id UNINDEXED, text, tokenize='unicode61 remove_diacritics 2');
         CREATE TABLE block_links(note_id TEXT, block_id TEXT, kind TEXT, target TEXT);",
    )
    .map_err(err)?;
    let notes: Vec<String> = {
        let mut q = tx.prepare("SELECT DISTINCT note_id FROM note_ops ORDER BY 1").map_err(err)?;
        let rows = q.query_map([], |r| r.get(0)).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)?
    };
    let mut indexed = 0;
    for note_id in &notes {
        for block in store.load(note_id)?.replica.note().blocks().map_err(err)? {
            let id = block.attrs.get("blockId").and_then(Value::as_str);
            if !block.text.is_empty() {
                tx.execute("INSERT INTO blocks_fts VALUES(?,?,?)", params![note_id, id, block.text]).map_err(err)?;
                indexed += 1;
            }
            for (kind, value) in &block.attrs {
                if let ("taskId" | "attachmentId", Some(target)) = (kind.as_str(), value.as_str()) {
                    tx.execute("INSERT INTO block_links VALUES(?,?,?,?)", params![note_id, id, kind, target]).map_err(err)?;
                }
            }
        }
    }
    tx.commit().map_err(err)?;
    Ok(json!({ "notes": notes.len(), "blocks": indexed, "write_attempts": denied }))
}

/// A server restore gives the same change numbers to other operations. The correct client drops
/// its cursor when the epoch changes; the naive one keeps it and must be seen to lose text.
pub fn epoch_simulation(store: &Store, note_id: &str) -> Res<Value> {
    let mut q = store
        .db
        .prepare("SELECT device_id, seq, payload, seen FROM note_ops WHERE note_id=? ORDER BY arrival")
        .map_err(err)?;
    let mut ops = Vec::new();
    let mut rows = q.query([note_id]).map_err(err)?;
    while let Some(r) = rows.next().map_err(err)? {
        let seen: String = r.get(3).map_err(err)?;
        ops.push(Row {
            device: r.get(0).map_err(err)?,
            seq: r.get::<_, i64>(1).map_err(err)? as u64,
            seen: serde_json::from_str(&seen).map_err(err)?,
            bytes: r.get(2).map_err(err)?,
        });
    }
    let replay = |ops: &[&Row]| Replica::open(None, ops.iter().map(|row| row.operation())).map_err(err);
    let ops: Vec<&Row> = ops.iter().collect();
    let expected = replay(&ops)?;
    let cut = ops.len() / 2;
    // Epoch 1: change numbers follow arrival; the client pulled the first half (cursor = cut).
    let mut client: Vec<_> = ops[..cut].to_vec();
    // Epoch 2: restored server holds the operations in the opposite order under numbers 1..n.
    let server: Vec<_> = ops.iter().rev().copied().collect();
    let mut naive = client.clone();
    naive.extend(server[cut..].iter().copied());
    let mut skipped_duplicates = 0;
    for op in &server {
        if client.iter().any(|have| have.device == op.device && have.seq == op.seq) {
            skipped_duplicates += 1;
        } else {
            client.push(*op);
        }
    }
    let (correct, naive) = (replay(&client)?, replay(&naive)?);
    let same = |r: &Replica| r.note().clock() == expected.note().clock() && r.note().content() == expected.note().content();
    Ok(json!({
        "ops": ops.len(), "cursor_before_restore": cut, "skipped_duplicates": skipped_duplicates,
        "epoch_aware_equal": same(&correct), "epoch_aware_complete": correct.is_complete(),
        "control_naive_cursor_equal": same(&naive), "control_naive_cursor_complete": naive.is_complete(),
    }))
}
