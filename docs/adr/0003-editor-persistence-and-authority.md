# ADR-0003: Editor persistence and data authority

Status: **Accepted** by the owner 2026-12-30 (P1 approval). Written 2026-12-29, amended 2026-12-30 after the M0 spike (`seen`, outside operations). Note storage (M1 N4: the store's note code and `crates/tabula-notes`) is built and reviewed (2026-12-31, [review](../reviews/2026-12-31-notes-store.md)); the editor (N5) is on its own branch, not yet on the real storage; the helper process is not built.
Depends on [ADR-0001](0001-crdt-engine.md): engine names below assume its Option 1. The authority rules hold for either option.
Fields: [DATA_MODEL](../specs/DATA_MODEL.md). Wire format: [SYNC_CONTRACT](../specs/SYNC_CONTRACT.md). Backups and retention: [RECOVERY_AND_MIGRATION](../specs/RECOVERY_AND_MIGRATION.md).
Labels: **MEASURED** (headless test, 2026-12-29, or the M0 spike and its reviews, 2026-12-30), **OBSERVED** (source), **ASSUMED** (unchecked).

## Context

A note exists in several shapes at once: the text on screen, the CRDT document, bytes in SQLite, the search index, exports. If two of them can be written independently, they drift apart and one day the wrong one wins. We need one truth, a precise meaning of "Saved", and one owner of undo.

## Decision

**The CRDT document is the note.** On disk that is the operation log plus snapshots in SQLite. Everything else is either a separate entity or derived.

| Data | Status | Who writes it |
|---|---|---|
| `note_ops`: the operation log | **authoritative** | Rust appends bytes made by the editor or received by sync |
| `note_snapshots`: a base plus which operations it covers | **authoritative together with the log**; rebuildable while the log is complete | Rust |
| Page metadata: title, subject, parent, archived | **authoritative** row, last write wins | planner commands |
| Tasks, exams, cards, reviews and other rows | **authoritative** rows | planner commands |
| FTS5 index, link and backlink tables, previews, word counts, exports | **derived** | Rust; may be dropped at any time |
| Live document in the WebView | working copy of the log | the editor |

**Roles**

- **WebView:** holds the live document, is the only place where note content is edited, owns undo and redo.
- **Rust:** stores, validates, merges, snapshots, indexes, exports. It **never edits note content**. Imports, templates and schema migrations that create content therefore run in the editor code and arrive as ordinary operations.
- **Undo:** the CRDT undo manager. ProseMirror history is off (Tiptap warns if both are loaded, OBSERVED). Undo reverts only this window's own edits (MEASURED). Undo history ends when the note closes; note history covers the rest.
- **One live editor per note.** Opening a note that is already open focuses that window. Two live copies in one app would add a merge path for no user benefit.

## From key press to durable

```mermaid
sequenceDiagram
  participant E as Editor (WebView)
  participant R as Rust
  participant D as SQLite
  participant X as Index worker
  E->>E: key press, transaction, paint
  E->>E: CRDT update bytes join the current batch
  Note over E: flush after ~100 ms, or at once on blur, note switch, close, structural edit,<br/>and always before a remote operation is applied
  E->>R: append_ops(op_id, note, seen, bytes)
  R->>D: BEGIN, next seq, insert op (unsent), COMMIT
  D-->>R: durable
  R-->>E: ack(op_id)
  E->>E: all batches acknowledged: show "Saved"
  R->>X: note changed
  X->>D: refresh text, links, search (separate transaction)
```

1. Painting never waits for storage.
2. A batch keeps its `op_id` when retried. Rust answers a repeated `op_id` with the same bytes with success and no second insert; different bytes **or another `seen`** under the same `op_id` are an error. A batch that is refused for good does not disappear: its bytes and its news go into the next batch, because Yjs has already used up their numbers.
3. `seq` counts up per device and note and is assigned by Rust. A gap means something is missing.
4. **`seen`** records what the writer's live document had taken in from other devices since its own previous operation: device ID → highest `seq` ([DATA_MODEL](../specs/DATA_MODEL.md) §3.6). With the earlier operations it gives everything the document contained. The editor sets it. It closes its batch **before** it applies a remote operation; otherwise `seen` would claim too much, and swallowed text would look deleted on purpose.
5. Every update whose origin is not "remote" is saved, not only those from typing: Yjs and the binding also write updates of their own while they apply remote ones.
6. **This device's own operations are stored first and not checked again per batch.** The full check costs about 60 ms on a note of 3,000 blocks and 206 ms on one of 10,000 (MEASURED, p50); saving would fall behind typing, and a wrong refusal would block saving. A fault still shows when the next snapshot is reopened and compared.
7. SQLite runs in WAL mode with `synchronous=FULL`. On macOS also set `fullfsync=ON`: it is off by default ([SQLite](https://www.sqlite.org/pragma.html#pragma_fullfsync), OBSERVED), and without it a power cut may lose a commit the drive only cached (ASSUMED). Its cost is a probe in M0.
8. **"Saved" means the commit was acknowledged.** It says nothing about sync, which has its own indicator.
9. Indexing runs after the commit. If it fails, the note is safe and search is briefly stale.

## Crashes and interrupted saves

| Event | Result |
|---|---|
| App or WebView process dies before a commit | the last unacknowledged batch is lost: normally about 100 ms of typing plus the commit time |
| Dies during a commit | SQLite keeps the whole transaction or none of it |
| Dies after the commit, before the acknowledgement | nothing lost; the retry is recognised by `op_id` |
| Disk full, database locked, I/O error | status changes to "Not saved", typing stays possible, batches wait in memory and retry; the user can copy or export the text |
| Window closed or app quit | close is held until all batches are acknowledged; if that fails, the user decides instead of losing text silently |
| Operating system shuts down | flush is attempted; the time available is not guaranteed |
| Index worker or `yrs` fails | stored operations untouched; note marked "index stale" and retried |

## Loading, snapshots, compaction

**Load:** newest snapshot whose hash is valid, plus the operations it does not cover, as far as they are **ready** (below). Long logs are replayed in portions. If it is damaged, use the previous one. If both are, replay all operations. If operations are missing too: restore from backup or fetch from the server.

**What a snapshot covers** is recorded by content: a map `device_id → highest device_seq`, every number up to it included. This works offline and without an account. A server change number is only a download hint within one server `epoch`: after a server restore the same numbers are given to other operations, and trusting them would skip text nobody has seen. After an epoch or account change, forget all server numbers, keep the map, and offer every held operation again. A CRDT state vector alone is not enough: it does not change when text is deleted (confirmed by a unit test in the spike).

**When an operation may be used.** It is ready when its own predecessor and everything in its `seen` is ready or covered by the loaded snapshot. Until then it is stored but given to nobody. Reason: Yjs does not record what a deletion depends on, and `yrs` integrates past a gap without saying so. An open editor that gets half of a change "repairs" what it sees, and that repair is saved and reaches the author's own note. Without holding back, 7 of 12 notes failed (17 of 40 in the longer run); with it, none (MEASURED). `Replica` in `tabula-notes` implements the rule. A predecessor that never arrives: [SYNC_CONTRACT](../specs/SYNC_CONTRACT.md) §6.4.

**Create a snapshot** when a note closes with many new operations, or after a threshold set by measurement. Only if:
1. every operation held for the note is ready. Exception: the author's device may count its own **skipped** operation as covered if the document it makes the snapshot from contains it (open when the damage was found, or loaded from a snapshot that covers it); skip and snapshot are stored in one step before the document is closed ([SYNC_CONTRACT](../specs/SYNC_CONTRACT.md) §6.2);
2. its coverage is closed: whatever a covered operation had seen is covered too, and no device's `seq` has a gap;
3. the snapshot, reopened in a fresh document, gives the same content as the source.

Keep the last two, and any older one that covers a number no operation or kept snapshot holds. **Never merge a non-contiguous range of operations**: that loses data silently ([y-crdt #632](https://github.com/y-crdt/y-crdt/issues/632)).

**Pruning is off at first.** v1 keeps the complete local log. Reasons: a wrong snapshot then stays repairable, note history needs the log, and it is small (13 bytes per key press before batching and row overhead, MEASURED). Pruning may start only after a retention rule is approved in [RECOVERY_AND_MIGRATION](../specs/RECOVERY_AND_MIGRATION.md). Server operations are not pruned until a server policy exists.

**Privacy consequence:** deleted text stays in the log. "Delete permanently" and account erasure must remove the note's operations, snapshots, derived text and server copies, not just hide the page.

**Restoring a backup** must give the installation a **new device id**. Otherwise it would reuse `seq` numbers the server already holds with other content.

## Note history

- A version is the log replayed up to a point into an empty document. This worked even with garbage collection on in Yjs (MEASURED).
- The list groups operations into sessions by time and device. Order is this device's arrival order, so two devices may list the same edits differently.
- Restore writes a **new forward edit** that recreates the old content. It never rewinds the log, so it syncs like any edit and can be undone.
- Tiptap's own version history is a paid product (OBSERVED); this is our code.

## Outside operations

These come from sync, an import or a restore, whoever wrote them.

1. Rust checks size, hash, version and `seen`, and stores the operation. It may do the content check now or later, but **always before the operation is shown**, indexed, exported or put into a snapshot. `checked_at_ms` (built, M1 N4) records it: an outside operation without it is never shown and is checked at the next start at the latest.
2. **Content check:** first the allow-list below, then a **scratch document**. Each update is applied in a transaction of its own: with many in one, memory grows with the square of the number of typed characters.
3. Valid and ready: merge, refresh derived tables, pass the bytes to the open editor marked as remote.
4. Invalid: move **it alone** to quarantine; a valid predecessor must not be refused with it (KI-8). Show a problem on that note, keep the bytes, retry after an app update. Never drop it silently. Other notes continue. Later operations of the same note that depend on it must wait too, so that note opens read-only with the last valid state until resolved, stays incomplete and must not be snapshotted.
5. Not ready: store and wait; it is not an error.

**The check before the library** is an allow-list: only what the editor's schema can produce (its elements, attributes, marks and the values they need), shallow, without gaps, at most **8 MiB per operation**, with a target of at most **256 MiB of memory** for the note that results. The memory target is **not guaranteed** by this check (see the decision below). Everything else is refused before `yrs` sees it, because small hostile input can end the process or claim gigabytes there. Attributes hold one string, number or boolean. Two hold lists: `colwidth` (numbers) and `sourceBlockIds` (at most **64** block IDs, each a UUID text of exactly **36** characters; KI-14). A new block, attribute or mark must be added to this list in the same change that adds it to the editor. **Status: implemented and reviewed for use without outside input (2026-12-30).** Earlier versions of the check were rejected in three reviews, the last because it only estimated the memory ([arbitration](../reviews/2026-12-30-w8-arbitration.md)).

**Notes that grow too large for the check.** Own operations are not checked, so a note could grow on its own computer until every other device refuses it. Therefore the writer's device runs the **same estimate** whenever it makes a snapshot and before a large paste or import. From **192 MiB** (PROPOSED, three quarters of the limit) the note shows "This page is getting too large to open on your other devices. Continue on a new page." A paste or import that would pass **224 MiB** (PROPOSED) is refused, with "Put it on a new page". Typing is never refused. A device that receives a note over the limit keeps everything, shows the last state it could check read-only and says "This page is too large for this check", not "damaged".

**Built in M1 (N4): what `Replica` still needed** (KI-18, closed). The ready rule stays as it is.
1. **Merge a snapshot into a loaded note:** merge the bytes, take the higher number per device as coverage, drop waiting operations that are now covered, release what became ready, and return all of it as one step for an open editor.
2. **Compute the news** for the next own operation by the rule in [DATA_MODEL](../specs/DATA_MODEL.md) §3.6, in portions of 64.
3. Smaller: refuse an operation that lists its own device; accept the empty update, which carriers use.

**Decided by the lead, 2026-12-30: outside operations are applied in a helper process.** The reviews showed that the memory an update needs cannot be bounded reliably by adding up prices before the library runs: the first round found crashes, and after those were closed the estimate was beaten twice by accepted input that needed many gigabytes ([reviews/2026-12-30-w8-spike.md](../reviews/2026-12-30-w8-spike.md), [arbitration](../reviews/2026-12-30-w8-arbitration.md)). So the guarantee moves from an estimate to the operating system:

- Operations from outside (sync, import, restore) are checked and applied only in a **helper process** that runs with a memory limit and a time limit set by the operating system (a job object on Windows). **To verify on macOS:** its resource limits probably do not enforce a memory limit; if they do not, the app watches the helper's memory and stops it. If the helper is stopped by a limit or crashes, the operation is refused and set aside; the app and the note stay as they were.
- **Open for N4:** an operation that passed the helper is afterwards loaded by the editor in the web view, and by the app when the note is opened again. The design must make sure that neither applies it again without limits: either the helper returns the merged state that the others load, or the cost of loading is measured and bounded in the same way. This is not designed yet.
- The allow-list stays as the first filter in both processes. It keeps out what the editor cannot produce and gives clear errors; it is no longer the only defence.
- Operations written by this device's own editor are applied in the app as before.
- Until the helper exists, `tabula-notes` must not be given outside input. Nothing in M0 does. Building the helper is part of M1 workstream N4, before note import, any restore or sync are connected (KI-23). **Not built yet (2026-12-31):** N4 was built without it, and no command takes outside input.

Cost: one more process, its start-up time and memory, and work on each system.

### Lost-text recovery

Concurrent moves, joins and cell merges can drop text on either engine (MEASURED, [ADR-0001](0001-crdt-engine.md)). After a merge, compare: text present on one side before the merge, not deleted by anyone on purpose, and absent afterwards. Such text goes to a "Recovered text" list on the note, with insert and dismiss.

Telling "deleted on purpose" from "swallowed by a move" is the hard part. The M0 prototype compares with `seen` and needs a document without garbage collection. It found every loss in the scripted cases but is **incomplete**: text split over several entries, and lost blocks (homework, images) not listed at all. **M1 builds it** (built in N4; nothing calls it before there is sync), in the note-storage workstream (Opus), with T6, T7 and the reviewer's marker test as acceptance; M1 does not close without them. Entries follow the order of the writer's document, cover lost blocks too, are stored durably and offered once. When unsure, show the text: a false alarm costs less than lost homework.

## Versions, and older apps

| Field | On | Meaning |
|---|---|---|
| `engine` | operation, snapshot | which CRDT format, so a future change is detectable |
| `format_v` | operation, snapshot | encoding of the bytes |
| `schema_v` | operation, snapshot | block schema of the writer |

Column names in [DATA_MODEL](../specs/DATA_MODEL.md) are `engine_format` for `format_v`, `block_schema` for `schema_v` and `device_seq` for `seq`; the meaning is the same.

**Minimum reader schema of a part** (amended 2026-12-31: a page has one or more parts, each with its own engine and numbers, [DATA_MODEL](../specs/DATA_MODEL.md) §3.6a) is derived, never stored as a synced field: it is the highest `schema_v` recorded on the operations and snapshots of that part (a snapshot carries the highest of what it covers). Rust computes it before the editor mounts. It may be cached locally on the page row; the cache is never synced or written independently.

**The gate runs before the editor mounts.** MEASURED on both engines: merely opening a note with an unknown block type deletes that block and syncs the deletion; unknown attributes vanish when their block is edited.

- Raise the schema version for every new node, mark **and attribute**.
- The note is **read-only** if the minimum reader schema of its **main part** (above) is newer than the app. A newer or unknown **other** part, for example one drawing, closes only that part; the text stays editable.
- Read-only uses a separate renderer that shows unknown blocks as "needs a newer Tabula". It never creates a ProseMirror document and writes nothing.
- **If a newer operation of the main part arrives while the note is open:** flush local edits, unmount the editor, show the read-only view. Never apply that operation to the mounted editor.
- Schema migrations are normal edits made after a backup. Two devices may run the same one, so each must be harmless when run twice.
- **Never insert default content on open.** An empty note stays empty until the user types; otherwise two devices each add a "first paragraph".

**Side effect, for the update text:** a newer app raises the block schema of every page it edits, even without new block types. Older devices can then only read those pages (for another part: not open that part) until they are updated. This is safe. The student sees: "Update Tabula on your other computer to edit this page."

The database's own schema version is a separate gate ([RECOVERY_AND_MIGRATION](../specs/RECOVERY_AND_MIGRATION.md)).

## Blocks that point to rows

Homework, flashcard and exam blocks store **only a block id and a row id**. No title, date or status. The block reads the row live, so a task cannot disagree with itself.

**Ids:** rows and operations use uppercase UUID strings, matching the mobile apps (random v4, plus their fixed derived ids). We do not use UUIDv7: time-ordered ids bring little here, and a second convention would complicate merging and import. Databases that print UUIDs in lowercase must be normalised at the boundary.

**Creating a task with `/homework`:** the editor makes the block and its CRDT bytes; one Rust command inserts the task row and the operation **in one transaction**. Earlier batches are flushed first. If the command is refused for a permanent reason, the editor undoes that one step. The bytes of the refused step are **still saved**, together with the undo, as an ordinary note operation: Yjs has already used up their numbers, and a gap would block every later operation of this device.

| Case | Behaviour |
|---|---|
| Block deleted, or its creation undone | the task stays, with a short message offering "Delete task too" |
| Undo of the deletion | the reference returns |
| Task deleted, or its row has not synced yet | placeholder; "Restore" if deleted, "Waiting for sync" if missing. The block is never removed automatically |
| Copy and paste | new block id, same task: a second view of one task |
| Block split or pasted with a duplicate block id | the later one gets a new id |
| Flashcards | the row owns front and back; it records the source note and block |
| Export and search | look up the row when they run |

## Consequences

**Good:** one truth per fact; a search bug cannot damage a note; history without a second store; a clear promise behind "Saved".

**Bad:**
- Content cannot be edited without a WebView. The quick-add window cannot simply append a line to a note; [ARCHITECTURE §5](../ARCHITECTURE.md#5-processes-windows-and-ipc) gives the route.
- A full sync per batch costs disk writes; to be measured on a slow drive.
- Previews and search lag typing slightly.
- The log grows until pruning is approved.

**Rejected:** ProseMirror JSON as the truth with the CRDT only for sync (two writable copies); saving whole documents on a timer (large writes, no history, more loss in a crash); editing content in Rust (a second editor to keep correct).

## Validation plan

**Proof obligation: rebuilding the search index does not change note content.** T16: hash every operation and snapshot row, drop all derived tables, rebuild, hash again. The hashes must be equal and a fixed set of queries must return the same results. By design the indexer uses a database connection that cannot write to the note tables; the test also checks that. It stays in CI.

| Claim | Test ([ADR-0001](0001-crdt-engine.md) for T1–T16) | When |
|---|---|---|
| "Saved" is true; crash loses only unacknowledged work | T1, T2 | M0 |
| Damaged snapshots are survivable; coverage survives a server epoch change | T3 | M0, against a real server M3 |
| Blocks hold references only | T4 | M0 |
| Remote edits are never undone locally | T9 | M0 |
| Older app cannot damage a newer note | T13, plus a newer operation arriving while the note is open | M0 |
| No edits lost before the binding is ready | T14 | M0 |
| Task and block are created together or not at all | kill at each step of the command | M0 for storage, M2 for the feature |
| Retry is harmless | same `op_id` sent twice; same id with other bytes refused | M0 |
| Disk full and refused writes | fault injection: status shown, text retained | M1 |
| History restore is a forward edit | restore, sync to a second replica, undo | M1 |
| Permanent delete removes the text | search database files and server rows for a marker string | M1 local, M3 server |

The M0 rows ran on Windows and passed ([ADR-0001](0001-crdt-engine.md#spike-outcome-2026-12-30-windows)); macOS, M1 and M3 rows have not run. New for M1: store operations that are not ready, restart, load, for a closed and an open note; and the same with three devices.
