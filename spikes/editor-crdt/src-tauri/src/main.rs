// SPDX-License-Identifier: AGPL-3.0-only
//! Disposable validation spike for ADR-0001. One process = one test phase, chosen by SPIKE_* variables.

mod store;

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::{Connection, OpenFlags, types::ValueRef};
use serde_json::{Map, Value, json};
use store::{Op, Res, Store, err};
use tabula_notes::Note;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{AppHandle, State, WebviewUrl, WebviewWindowBuilder};

struct App {
    store: Mutex<Store>,
    /// yrs documents fed by the conformance tests, by session name.
    sessions: Mutex<HashMap<String, Note>>,
}

fn env(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}
fn db_path() -> PathBuf {
    PathBuf::from(env("SPIKE_DB"))
}

fn body<'a>(request: &'a Request) -> Res<&'a [u8]> {
    match request.body() {
        InvokeBody::Raw(bytes) => Ok(bytes),
        InvokeBody::Json(_) => Err("raw body expected".into()),
    }
}
fn meta(request: &Request) -> Res<Value> {
    let header = request.headers().get("x-meta").ok_or("x-meta missing")?;
    serde_json::from_slice(header.as_bytes()).map_err(err)
}
fn framed(head: &Value, updates: &[Vec<u8>]) -> Response {
    let head = head.to_string().into_bytes();
    let mut out = Vec::new();
    for bytes in std::iter::once(&head).chain(updates) {
        out.extend((bytes.len() as u32).to_le_bytes());
        out.extend(bytes);
    }
    Response::new(out)
}
/// `[u32 little-endian length][bytes]…`
fn frames(mut bytes: &[u8]) -> Res<Vec<&[u8]>> {
    let mut out = Vec::new();
    while !bytes.is_empty() {
        let (len, rest) = bytes.split_first_chunk::<4>().ok_or("bad frame")?;
        let (frame, rest) = rest.split_at_checked(u32::from_le_bytes(*len) as usize).ok_or("bad frame")?;
        out.push(frame);
        bytes = rest;
    }
    Ok(out)
}
fn op<'a>(meta: &'a Value, bytes: &'a [u8]) -> Res<Op<'a>> {
    let text = |k: &str| meta[k].as_str().ok_or(format!("{k} missing"));
    Ok(Op {
        op_id: text("op")?,
        note: text("note")?,
        device: text("device")?,
        schema: meta["schema"].as_i64().unwrap_or(1),
        seq: meta["seq"].as_i64(),
        seen: serde_json::from_value(meta["seen"].clone()).map_err(|e| format!("seen: {e}"))?,
        bytes,
    })
}

#[tauri::command]
fn config() -> Value {
    json!({ "test": env("SPIKE_TEST"), "args": serde_json::from_str::<Value>(&env("SPIKE_ARGS")).unwrap_or(json!({})) })
}

#[tauri::command(async)]
fn append_op(app: State<App>, request: Request) -> Res<i64> {
    let meta = meta(&request)?;
    app.store.lock().map_err(err)?.append(&op(&meta, body(&request)?)?)
}

#[tauri::command(async)]
fn create_task(app: State<App>, request: Request) -> Res<i64> {
    let meta = meta(&request)?;
    let text = |k: &str| meta[k].as_str().unwrap_or("");
    app.store.lock().map_err(err)?.create_task(&op(&meta, body(&request)?)?, text("taskId"), text("title"), text("abortAt"))
}

#[tauri::command(async)]
fn receive_op(app: State<App>, request: Request) -> Res<Response> {
    let meta = meta(&request)?;
    let (answer, ready) = app.store.lock().map_err(err)?.receive(&op(&meta, body(&request)?)?)?;
    Ok(framed(&answer, &ready))
}

/// The version gate runs here, before any editor exists: a newer note returns no update bytes.
#[tauri::command(async)]
fn load_note(app: State<App>, note: String, app_schema: i64) -> Res<Response> {
    let loaded = app.store.lock().map_err(err)?.load(&note)?;
    let read_only = loaded.min_reader > app_schema;
    let fallback = if read_only { loaded.replica.note().content().map_err(err)? } else { Value::Null };
    let head = json!({
        "readOnly": read_only, "minReader": loaded.min_reader, "source": loaded.source, "content": fallback,
        "covers": loaded.replica.covers(), "waiting": loaded.replica.waiting(),
        "updates": loaded.updates.len(), "badSnapshots": loaded.bad_snapshots, "badOps": loaded.bad_ops,
    });
    Ok(framed(&head, if read_only { &[] } else { &loaded.updates }))
}

fn describe(note: &Note) -> Res<Value> {
    Ok(json!({ "content": note.content().map_err(err)?, "clock": note.clock().map_err(err)? }))
}

/// The stored note as yrs reads it.
#[tauri::command(async)]
fn rust_note(app: State<App>, note: String) -> Res<Value> {
    let replica = app.store.lock().map_err(err)?.load(&note)?.replica;
    let mut out = describe(replica.note())?;
    out["waiting"] = json!(replica.waiting());
    Ok(out)
}

/// Feeds framed updates to a named yrs document; `reset` starts a new one.
#[tauri::command(async)]
fn yrs_apply(app: State<App>, request: Request) -> Res<Value> {
    let meta = meta(&request)?;
    let session = meta["session"].as_str().ok_or("session missing")?.to_owned();
    let mut sessions = app.sessions.lock().map_err(err)?;
    if meta["reset"] == true {
        sessions.remove(&session);
    }
    let note = sessions.entry(session).or_default();
    note.apply(frames(body(&request)?)?).map_err(err)?;
    if meta["describe"] == false { Ok(Value::Null) } else { describe(note) }
}

/// Snapshot written by yrs, to be opened by Yjs.
#[tauri::command(async)]
fn yrs_snapshot(app: State<App>, session: String) -> Res<Response> {
    let sessions = app.sessions.lock().map_err(err)?;
    Ok(Response::new(sessions.get(&session).ok_or("no session")?.state().to_vec()))
}

#[tauri::command(async)]
fn snapshot(app: State<App>, note: String) -> Res<Value> {
    app.store.lock().map_err(err)?.snapshot(&note)
}

#[tauri::command(async)]
fn rebuild_index(app: State<App>) -> Res<Value> {
    store::rebuild_index(&db_path(), &*app.store.lock().map_err(err)?)
}

#[tauri::command(async)]
fn log_hash(app: State<App>) -> Res<String> {
    app.store.lock().map_err(err)?.log_hash()
}

#[tauri::command(async)]
fn epoch_simulation(app: State<App>, note: String) -> Res<Value> {
    store::epoch_simulation(&*app.store.lock().map_err(err)?, &note)
}

/// Test-only: an independent read-only connection, so it sees committed data only.
#[tauri::command(async)]
fn query(sql: String) -> Res<Vec<Value>> {
    let db = Connection::open_with_flags(db_path(), OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
    let mut statement = db.prepare(&sql).map_err(err)?;
    let names: Vec<String> = statement.column_names().map(str::to_owned).collect();
    let mut rows = statement.query([]).map_err(err)?;
    let mut out = Vec::new();
    while let Some(row) = rows.next().map_err(err)? {
        let mut object = Map::new();
        for (i, name) in names.iter().enumerate() {
            let value = match row.get_ref(i).map_err(err)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(n) => json!(n),
                ValueRef::Real(n) => json!(n),
                ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
                ValueRef::Blob(b) => json!(b),
            };
            object.insert(name.clone(), value);
        }
        out.push(Value::Object(object));
    }
    Ok(out)
}

/// Test-only: fixture set-up and deliberate damage.
#[tauri::command(async)]
fn exec(app: State<App>, sql: String) -> Res<()> {
    app.store.lock().map_err(err)?.db.execute_batch(&sql).map_err(err)
}

/// One line on stdout; the runner reads it even if this process is killed right after.
#[tauri::command(async)]
fn log(line: String) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}").and_then(|()| out.flush());
}

#[tauri::command(async)]
fn report(name: String, value: Value) -> Res<()> {
    let path = PathBuf::from(env("SPIKE_RESULTS")).join(format!("{name}.json"));
    std::fs::write(path, serde_json::to_string_pretty(&value).map_err(err)? + "\n").map_err(err)
}

#[tauri::command]
fn exit(app: AppHandle, code: i32) {
    app.exit(code);
}

fn main() {
    let store = Store::open(&db_path()).expect("open database");
    let visible = env("SPIKE_VISIBLE") == "1";
    let debug_port = env("SPIKE_DEBUG_PORT");
    tauri::Builder::default()
        .manage(App { store: Mutex::new(store), sessions: Mutex::default() })
        .invoke_handler(tauri::generate_handler![
            config, append_op, create_task, receive_op, load_note, rust_note, yrs_apply, yrs_snapshot, snapshot,
            rebuild_index, log_hash, epoch_simulation, query, exec, log, report, exit
        ])
        .setup(move |app| {
            // The first flag set is what Tauri itself passes; setting any flag replaces it.
            let mut flags = String::from(
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-background-timer-throttling \
                 --disable-renderer-backgrounding --disable-backgrounding-occluded-windows",
            );
            if !debug_port.is_empty() {
                flags += &format!(" --remote-debugging-port={debug_port}");
            }
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("editor-crdt-spike")
                .inner_size(1000.0, 800.0)
                .visible(visible)
                .focused(visible)
                .data_directory(PathBuf::from(env("SPIKE_PROFILE")))
                .additional_browser_args(&flags)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("run");
}
