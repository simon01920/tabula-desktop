# tabula-store

The SQLite database of one Tabula profile: records, migrations, backups and search. Nothing above this crate touches SQLite, and nothing in it touches the network or knows what the bytes of a note mean. Times, device IDs and clock nodes are passed in.

Licence: AGPL-3.0-only.

## Interface

| Need | Use |
|---|---|
| Open or create | `Store::open(dir, device, now_ms)`: checks, backup and migration, repair of the search index; then `index_was_repaired()` |
| Read everything | `store.load()` gives a `tabula_core::Database` |
| Edit | `store.session()?` gives `database()` and `clock()`; `session.edit(&calendar, now_ms, \|edit\| save_task(edit, …))` runs the functions of the core; `store.save_edit(edited, label, now_ms)` stores the result and gives the next session; with `None` for the label it is no step of undo. All or nothing, on disk when it returns `Ok` |
| Undo, redo | `store.undo(&session, now_ms)`, `store.redo(…)`, `undo_labels()`, `clear_undo()`, `expire_journals(now_ms)` once a day |
| Pages, own words | `session.notebook()` to read; `session.edit_notebook(now_ms, \|edit\| edit.create_page(…))`, then `store.save_notebook(edited, Some(label), now_ms)`; undone like planner edits |
| Write into a note | `store.append_note(page, MAIN, NOTE_ENGINE, &operations, now_ms)`, on disk when it returns `Ok` |
| Read a note | `reader.note(page, MAIN, Bytes::ToOpen)`: the newest sound snapshot and what it does not cover; `gate(NOTE_ENGINE)` first |
| Snapshot, damage, lost text | `put_note_snapshot`, `quarantine_operation`, `retry_quarantined`, `offer_recovered`, `reader.recovered`, `settle_recovered` |
| Delete a page for good | `purge_page(&session, page, now_ms)`; `expired_pages(backup_ms, now_ms)` says which are due |
| Copy a file in | `Incoming::begin(dir)`, `write(piece)` or `copy(path, go_on)`, `finish()`: no store needed. Then `store.add_attachment(&session, new, now_ms)` |
| Paste a file into another page | `store.copy_attachments(&session, page, &ids, now_ms)` |
| Read files | `reader.attachment_in(page, id)` for a block, `reader.attachment(id)`, `attachment_file(&record)`, `missing_attachments()` after a restore |
| Clean up files | `clean_attachments(now_ms)` once a day, after the backup and never beside one |
| A task written in a note | `store.create_linked_task(edited, Some(block), label, now_ms)` |
| Values that an import replaced | `overwritten_values()`, `restore_overwritten(&session, number, label, now_ms)`, `clear_overwritten_values()` |
| Store merged records of another device | `store.apply(&[Change::new(&record), …], &clock)`; no undo |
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
- `save_edit`, `undo`, `redo`, `create_linked_task` and `restore_overwritten` refuse a session that is older than the last write or comes from another `Store` (`Changed`): read a new one and make the edit again.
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
- Call `daily_backup` of a `Reader` once a day: it takes seconds with many texts, and saves go on meanwhile. The one of the `Store` holds up everything behind the mutex.
- `catch_up_search` indexes records. The text of notes comes from you: `reader.stale_notes(limit)`, then `put_note_text` for each, also with an empty text.
- A failing search index never fails a save. The next start repairs it.
- Windows refuses to delete `tabula.lock` while a store is open. On macOS it can be deleted; the store is then meant to answer `InUse` to every save, so that two writers cannot go on side by side. **That macOS path is not yet verified: it has been neither compiled nor tested, and stays unverified until the macOS job in CI passes.** The check comes just before the write, so a save under way at that moment still finishes.
- Ranges in a `Hit` are byte offsets in UTF-8. JavaScript counts differently: cut the text in Rust.
- Search finds every word of the query, in any order, as a whole word or as the beginning of one (from two letters). Accents and case are ignored; at most eight words and 256 characters of a query count; Chinese and Japanese match anywhere in a text. Subjects, tasks, exams and pages are indexed: title, notes, topics, text.

## Journals

Both belong to this device and are never synced.

| | Edit journal (undo, redo) | Replaced values |
|---|---|---|
| Holds | whole records before and after each edit | each value of a stored record that an import replaced, with its field and clock |
| Kept | the last 50 edits, 30 days, 8 MB together; the newest one stays whatever its size | 90 days, 16 MB together; the oldest import goes first and as a whole, the newest stays whatever its size |
| Survives a restart | yes | yes |
| In backups | no; after a restore there is nothing to undo | yes |
| At an import | emptied; the way back is the backup or the replaced values | filled |
| Way out | `clear_undo()` | `clear_overwritten_values()` |

- An undo is a new edit with a new clock, so it reaches other devices. It takes back only fields that still have the value of the edit. If none has, the outcome is `NothingLeft`. If the result would not be allowed, it is `Refused` with the reason: tell the student which edit could not be undone. `skipped` names what was not taken back, and why: a record that was deleted since and stays deleted, or one with newer values that stay. With `Done` and something skipped, only a part went back: say so. `changed` names the records that differ now; `warnings` has new problems, also an old error that came back with a restored record. Show both. After `NothingLeft` and `Refused` nothing changes, the entry is dropped, and the edits before it can still be undone.
- **Privacy.** Text that the student deleted or replaced stays readable in the edit journal for up to 30 days (less if 50 newer edits push it out), and in the replaced values for up to 90. Old entries go at a start, with an edit or undo, and in `expire_journals`; an app that is never opened keeps them. Clearing a journal overwrites it in the file; `HeldByReader` means that the text stays in `tabula.db-wal` until a reader finishes, and the store tries again by itself. The record itself, as a tombstone, and older backups can still hold the text; the freed pages of the search index too, until they are used again.
- **A wrong system clock** cannot empty the journals. Ages come from a clock in `tabula.lock` that moves on by the time since the last look, at most **14 days** in one step, and never back. The other side of it: an app that is opened once a year keeps its entries for more than 30 or 90 days.
- **Never offer a `.db` backup or a file from `set-aside` for sharing.** They can hold deleted and replaced text of the last 90 days and more. The exchange format `.tabulabackup` has none of the journals.
- The undo journal of a database in `set-aside` is emptied at the next start, unless the file is damaged. The rest of it stays for 30 days, also what was deleted since. The newest folder always stays, until another restore or repair takes its place and it is old enough.
- `label` is stored: pass a code such as `task.delete`, never a title.
- **Limits.** The journal holds the undo of the core as JSON, version 1. Entries of an earlier form were never released and are not read: delete such development databases. Replaced root keys of newer versions are not kept. For sync, only real conflicts belong in the journal (SYNC_CONTRACT §7); that filter and its limit of 1,000 entries come with sync.
- **Undo of an import** has no function yet, but what it needs is stored: `import_batches`, the replaced values with both clocks, and `import_created` with the hash of each new record, which tells whether it was edited since. `file_sha256` is empty until the importer passes it.
- **Seam for notes.** `create_linked_task` checks that the edit creates exactly one task and that it names its note and block. Other changes in the same edit are stored with it. The operation with the block goes into the note in the same transaction; it must be new, and in the page that the task names. `has_operation` tells a caller whose answer got lost whether that has happened.

## Notes

- **A page is two things.** Its title, place, look and language are a record in `entities` (type `page`), stamped, merged and undone like the planner's. Its content is rows in `note_ops` and `note_snapshots`, per page **and part**; only the main part (`""`) of notes is written so far. Parts and engines that this version does not know are kept, backed up and purged with the page. In a database document, pages and words are the root arrays `pages` and `dictionaryWords`; note content is not in it.
- **`Ok` from `append_note` means durable.** The batch is one transaction, committed with `synchronous=FULL` (on macOS with `fullfsync`): it survives the end of the process at any moment, and a power cut as far as the drive keeps what it has confirmed. The same operation ID with the same bytes and the same `seen` is answered with its number again, so a lost answer is no problem.
- **One way in.** All note tables are written by `write_notes` in `src/notes/mod.rs`, except a purge and the block of a linked task, which belong into the transaction of the records. The test `only_these_places_write_notes` fails when a new place appears.
- **Nothing outside.** `append_note` is for this device's own editor. Content from elsewhere has no `checked_at_ms` and is given to nobody. `restore` takes the mark away, also from the profile's own backups (DATA_MODEL §6.1). **So after a restore every note opens read-only and empty until the helper process of ADR-0003 has checked it. Do not offer a restore before that helper exists.** The bytes are all there.
- **Every operation is kept**, also after a snapshot. Two snapshots stay for each part, and older ones only while they alone cover something.
- **A purge** removes the text from the tables, the search index, the undo journal and the WAL; `purged_pages` keeps the ID so that the page cannot return. Backups keep it until they expire.
- **The thirty days in "Recently deleted"** begin at the first look after the last deletion, and again after a restore: the dates in a backup are old, and the page may be what the student is looking for.
- **Damage.** `quarantine_operation` gets a reason that names the build. `retry_quarantined` at the start lets another build try again.

## Attachments

- **The file first, then its record.** A file is hashed while it is written to `attachments/partial-…`, flushed, renamed to its SHA-256, and only then named by a row of `attachments`. A process that ends at any moment leaves at most a file without a row. Rows never change; equal files are stored once.
- **A file is deleted only when nobody needs it:** no record of a live or deleted page, no kept backup, no readable database in `set-aside`. A backup that cannot be read stops the clean-up. The list of hashes in a backup is its table `attachments`.
- **A record stays as long as its page**, because every operation is kept and any version of the note can come back. A purge removes it. A record that no operation ever named goes after thirty days. A kind that this build does not know is never released.
- **Adding is no step of undo.** Taking the block out is the undo of the editor; the record stays, because the history names it.
- **A page that names the record of another page**, without `copy_attachments`, gets a record of its own when that page is purged. It costs a walk through all notes, so the editor should still ask for the copy.
- **Nothing in a record is trusted.** The path comes from the hash, the type from the bytes each time they are used.
- **After a restore** `missing_attachments()` says which files are not here. The files of notes that nobody has checked stay (KI-41), and the answers "may be run" are forgotten.

## Files

```text
<profile>/
  tabula.db, tabula.db-wal, tabula.db-shm    the database
  tabula.lock                                the writer's lock, number of writes, "check everything" mark, age clock
  backups/<milliseconds>-<reason>.db         complete copies; reason = daily, migration, import, manual
  attachments/<SHA-256>                      the files in pages, each once; partial-* = on its way in, cleared at a start
  set-aside/<milliseconds>/tabula.db*        what a restore or repair replaced; 30 days, the newest 10
```

`building.tmp` and `backups/partial-*.tmp` are left-overs of an interrupted copy and are overwritten. `ready.db` is a finished database on its way to `tabula.db`; the next start puts it there. So a process that dies during the first start, a restore or a repair leaves the old state or the new one. Removing an account's data means removing the whole directory, `backups` and `set-aside` included. Nothing is encrypted.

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
| `entities` (canonical mobile JSON), `root_values` (root keys of newer versions), `note_ops`, `note_snapshots`, `recovered_texts`, `purged_pages`, `attachments` with its folder | **authoritative** |
| `page_trash`, `unplaced_attachments` | since when a page is in "Recently deleted", and a file is named by no note; begins again if it is lost |
| `run_allowed` | programs and scripts that the student has let run on this computer |
| `edit_journal`, `import_batches`, `overwritten_values`, `import_created` | journals of this device; nothing else depends on them |
| `sync_state` | device ID and clock are kept; the rest comes from the server |
| `search_docs`, `search_fts`, `search_pending`, `search_state` | rebuildable at any time |

The indexer has its own connection, which is not allowed to write to any other table. The server columns have no code yet.

## Tests

`cargo test -p tabula-store`. Search times: `cargo run --release -p tabula-store --example search_bench`.
