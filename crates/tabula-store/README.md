# tabula-store

The SQLite database of one Tabula profile: records, migrations, backups and search. Nothing above this crate touches SQLite, and nothing in it touches the network or the content of notes. Times, device IDs and clock nodes are passed in.

Licence: AGPL-3.0-only.

## Interface

| Need | Use |
|---|---|
| Open or create | `Store::open(dir, device, now_ms)`: checks, backup and migration, repair of the search index; then `index_was_repaired()` |
| Read everything | `store.load()` gives a `tabula_core::Database` |
| Save edits | `store.apply(&[Change::new(&record), …], &clock)`: all or nothing, on disk when it returns `Ok` |
| The clock to stamp with | `store.clock(&database)` |
| Import a phone database or a merge result | `store.import(&database, now_ms)` |
| Search | `store.search(query, limit)` gives `hits` and `is_complete`; `catch_up_search()`, `search_is_complete()`, `rebuild_search()` |
| Read on another thread, or a database of a newer version | `store.reader()`, `Reader::open(dir)`: `load`, `search`, `check`, `unknown_types` |
| Backups | `store.daily_backup(&Retention::default(), now_ms)` after each start, `store.backup(reason, now_ms)`, `backups(dir)`, `newest_good_backup(dir, now_ms)` (leaves out dates in the future) |
| Put one back | `restore(dir, &path, new_device, now_ms)` |
| For sync, later | `store.unsent()`, `store.device_id()` |

```rust,no_run
use std::path::Path;
use tabula_core::{Uuid, sync::delete};
use tabula_store::{Change, Device, Store};

# let (random_id, random_node, now_ms) = ([0; 16], 0, 0);
let device = Device { id: Uuid::from_random(random_id), hlc_node: random_node };
let mut store = Store::open(Path::new("profile"), device, now_ms)?;
let database = store.load()?;
let mut clock = store.clock(&database)?;
let deleted = delete(&database.tasks[0], &mut clock, now_ms)?;
store.apply(&[Change::new(&deleted)], &clock)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Rules for callers

- One `Store` per directory, enforced by a lock on `tabula.lock`. It can move between threads but not be shared: put it in a mutex, and give readers their own `Reader`.
- Records come from `stamp`, `delete`, `restore` or a merge of `tabula_core`. A record that lacks a change the stored one has, because it was edited from an old copy, is refused (`Stale`) together with its whole batch; merge it with `merge_entities` and save again. A record whose future clock was repaired is refused too: that needs its own function, which sync will add.
- `import` never removes records. For a store with data, import `merge_databases(&store.load()?, &file)`.
- What `open` can answer:

| Error | Meaning | Offer |
|---|---|---|
| `Damaged` | not a sound database; no record was changed | `newest_good_backup`, then `restore` |
| `Missing` | gone or empty, but there was one | the same |
| `NewerSchema` | written by a newer app | `Reader` for viewing and export |
| `InUse` | another `Store` has the directory | show the other window |
| `OlderFile` | the file has fewer writes than this device made: an old copy was put in its place, or its WAL is gone | the newer file, a backup, or accept it: `restore(dir, &dir.join("tabula.db"), new_device, now_ms)` |
| `Migration` | rolled back; `backup` has a copy | try again, export |

- Before `restore`, drop every `Store` and `Reader` of the directory. Pass a **new** device ID and node.
- **Drop the `Store` yourself when the app exits and when the system ends the session.** A process that just exits runs no destructors, and the next start then counts as one after a crash.
- After `open` and `import`, call `catch_up_search()` until it returns `true`, and release the mutex between the calls. Each call is one short transaction. After a crash it goes on where it stopped. Until then `is_complete` is false: say that results may be missing or old.
- If `check_is_due()`, run `Reader::check()` on another thread once the app is idle; it does not hold up saves. `Damaged`: offer a restore. `SearchIndex`: call `repair_at_next_start()`.
- Call `daily_backup` once after every start, **when the app is idle**: it holds the store for about 1.4 s with 10,000 texts, and saves wait behind the mutex.
- A failing search index never fails a save. The next start repairs it.
- Windows refuses to delete `tabula.lock` while a store is open. On macOS it can be deleted; the store is then meant to answer `InUse` to every save, so that two writers cannot go on side by side. **That macOS path is not yet verified: it has been neither compiled nor tested, and stays unverified until the macOS job in CI passes.** The check comes just before the write, so a save under way at that moment still finishes.
- Ranges in a `Hit` are byte offsets in UTF-8. JavaScript counts differently: cut the text in Rust.
- Search finds every word of the query, in any order, as a whole word or as the beginning of one (from two letters). Accents and case are ignored; at most eight words and 256 characters of a query count; Chinese and Japanese match anywhere in a text. Subjects, tasks and exams are indexed: title, notes, topics.

## Files

```text
<profile>/
  tabula.db, tabula.db-wal, tabula.db-shm    the database
  tabula.lock                                the writer's lock, number of writes, "check everything" mark
  backups/<milliseconds>-<reason>.db         complete copies; reason = daily, migration, import, manual
  set-aside/<milliseconds>/tabula.db*        what a restore or repair replaced; never deleted here
```

`building.tmp` and `backups/partial.tmp` are left-overs of an interrupted copy and are overwritten. `ready.db` is a finished database on its way to `tabula.db`; the next start puts it there. So a process that dies during the first start, a restore or a repair leaves the old state or the new one. Removing an account's data means removing the whole directory, `backups` and `set-aside` included. Nothing is encrypted.

## When the file is checked

| When | What |
|---|---|
| every start | `quick_check` of the tables that cannot be rebuilt, and the number of writes |
| a start after an unclean end | `integrity_check` of the tables that cannot be rebuilt; the rest when the app calls `Reader::check` |
| a start before a migration, or after the search index failed | `integrity_check` of the whole file |
| every backup, so once a day | `integrity_check` of the copy, and a comparison of the content |

Damage outside the records (search index, unused pages) loses nothing: the records move into a new file, the old one is set aside, and `index_was_repaired()` is true. If a backup finds such damage, it still succeeds and the next start repairs. Between two full checks such damage can go unnoticed.

## What is true and what can be rebuilt

| Tables | Status |
|---|---|
| `entities` (canonical mobile JSON), `root_values` (root keys of newer versions), `note_ops`, `note_snapshots` | **authoritative** |
| `sync_state` | device ID and clock are kept; the rest comes from the server |
| `search_docs`, `search_fts`, `search_pending`, `search_state` | rebuildable at any time |

The indexer has its own connection, which is not allowed to write to any other table. The note tables and the server columns have no code yet.

## Tests

`cargo test -p tabula-store`. Search times: `cargo run --release -p tabula-store --example search_bench`.
