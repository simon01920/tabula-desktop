# Sync contract

Status: **P1 draft**, protocol 1, nothing implemented. SQL below is a sketch and has not been run. Decisions: [ADR-0002](../adr/0002-sync-and-conflicts.md). Data shapes: [DATA_MODEL.md](DATA_MODEL.md). Recovery and imports: [RECOVERY_AND_MIGRATION.md](RECOVERY_AND_MIGRATION.md). Entitlements are a separate contract ([ENTITLEMENTS.md](ENTITLEMENTS.md)).

**CONFIRMED** = read in the mobile repository (`Core/` = `Packages/TimetableCore/Sources/TimetableCore/`) or, for Supabase, in its documentation on 2026-12-29. Everything else is **PROPOSED**. Examples are synthetic; the bytes and hashes of the entity examples are real and usable as test vectors.

## 1. Principles

1. The device database is complete and usable without the server.
2. The server stores and orders. It never merges, and it never reads note content.
3. A structured record is replaced only by compare-and-swap on its row version. Conflicts are merged on the client.
4. Client HLC clocks decide **who wins**. Server order decides only **what to download next**.
5. Every request can be repeated safely. Every delivery may arrive twice or out of order.

## 2. Server tables

`user_id` is part of every primary key: the settings record has the same fixed ID for everyone (CONFIRMED `Core/Model/AppSettings.swift`), and one backup file may be imported into two accounts.

```sql
create table public.sync_heads (
  user_id uuid primary key references auth.users on delete cascade,
  epoch   uuid   not null default gen_random_uuid(),   -- new value = client must resynchronise fully
  epoch_reason text not null default 'new',            -- new | restored | erased
  head    bigint not null default 0                     -- last change number given out
);

create table public.entities (
  user_id uuid not null references auth.users on delete cascade,
  type text not null check (type ~ '^[a-z][A-Za-z]{0,39}$'),
  id uuid not null,
  row_version bigint not null,          -- 1, 2, 3 … compare-and-swap token
  seq bigint not null,                  -- change cursor
  schema_version int not null,
  payload text,                         -- canonical JSON incl. meta; null only after purge
  payload_sha256 bytea,
  is_deleted boolean not null,
  deleted_since timestamptz,            -- server time of the live → deleted change
  purged_at timestamptz,
  primary key (user_id, type, id)
);

create table public.devices (
  user_id uuid not null references auth.users on delete cascade,
  device_id uuid not null,              -- identity of one installation
  hlc_node text not null,               -- its clock node, 16 hex digits; tie-breaker only
  primary key (user_id, device_id)
);

create table public.note_ops (
  user_id uuid not null references auth.users on delete cascade,
  op_id uuid not null,
  page_id uuid not null,
  part text not null check (part ~ '^[A-Za-z0-9:._-]{0,64}$'),   -- '' = main part of the page (DATA_MODEL §3.6a); no default: a push must name it
  device_id uuid not null,              -- the author's device ID, never the clock node
  device_seq bigint not null,           -- 1, 2, 3 … per page, part and device
  seen text not null,                   -- canonical JSON: device_id → highest device_seq, news since the author's previous operation
  engine text not null, engine_format int not null, block_schema int not null,
  bytes bytea, sha256 bytea not null,   -- bytes null only with void
  void text check (void in ('skipped', 'pruned')),
  check ((bytes is null) = (void is not null)),
  seq bigint not null, received_at timestamptz not null default now(),
  primary key (user_id, op_id),
  unique (user_id, page_id, part, device_id, device_seq)
);
-- note_snapshots(user_id, snapshot_id, page_id, part, coverage, covers_seq, engine…, bytes, sha256, seq)
-- reviews(user_id, id, card_id, kind, rating, reviewed_at_ms, time_zone, duration_ms, algorithm, undoes, seq)   -- + confidence, see DATA_MODEL §3.6
-- quiz_attempts(user_id, id, run_id, quiz_id, question_id, question_hash, chosen, result, answered_at_ms, time_zone, seq)
-- attachments(user_id, id, kind, sha256, byte_count, mime_type, file_name, owner_type, owner_id, generated,
--             derived, copy_of, web_mark, pixel_width, pixel_height, state, reserved_until, rejected_at, seq)   state: pending | ready | released; kind, generated, derived: §11.1
-- index (user_id, seq) on every table with seq; user_id … on delete cascade everywhere
```

`payload` is `text`, not `jsonb`: the exact canonical bytes survive, so hashes can be compared. U+0000 in strings is forbidden (Postgres cannot store it as JSON text for checking).

**Two values, one identity.** The **device ID** (UUID, made per installation, new after every restore) identifies a device. The **clock node** (64 bits) is only the tie-breaker inside HLC strings, as on mobile, and never identifies anything.

| Message or record | Carries |
|---|---|
| Item kind `device`: `{"kind":"device","deviceId":…,"hlcNode":…}` | **both**; the only place that joins them. Sent once per account and again in a full resynchronisation, before anything else; immutable |
| `sync_push` request, field `device` | device ID of the sender; not registered: `device_unknown` |
| `noteOp`: `device`, `seen` | device IDs |
| `noteSnapshot`: `coverage` | device IDs |
| Entity payload (`meta`, field clocks, child clocks) | clock node, inside the HLC strings only |
| `review`, `quizAttempt`, `attachment`, `sync_pull` request | neither |

### 2.1 Access

| Rule | Detail |
|---|---|
| RLS on every table, no exception | `for select to authenticated using (user_id = (select auth.uid()))` |
| No direct writes | no insert, update or delete grants or policies for clients |
| Writes only through functions | thin `security invoker` functions in the exposed schema call `security definer` functions in a non-exposed `private` schema with `set search_path = ''`; execute revoked from `public` and `anon` (pattern CONFIRMED in Supabase RLS docs) |
| Owner | taken from `auth.uid()` only. The request also names the account it believes it is using; a mismatch is refused (`account_mismatch`), which stops a stale window from writing into another account |
| `anon` | no access to any table, database function, bucket or channel. Only the Edge Function `account-status` answers without a session (§12.2) |
| Realtime | private Broadcast channel `sync:<user_id>`; select policy on `realtime.messages` compares `realtime.topic()` with the caller; clients cannot send |
| Storage | private bucket `attachments`, object name `<user_id>/<sha256>`, policies compare the first folder with the caller for insert and select. An insert also needs the caller's own `pending` attachment row that names this hash and holds reserved space (§11), so a direct upload cannot pass the allowance. No client update or delete. Bucket limit 50 MB per object |

```sql
create policy own_rows on public.entities for select to authenticated
  using (user_id = (select auth.uid()));

create policy own_channel on realtime.messages for select to authenticated
  using ((select realtime.topic()) = 'sync:' || (select auth.uid())::text);

create policy own_upload on storage.objects for insert to authenticated
  with check (bucket_id = 'attachments'
              and exists (
                select 1 from public.attachments a
                where a.user_id = (select auth.uid())
                  and a.state = 'pending' and a.reserved_until > now() and a.rejected_at is null
                  and storage.objects.name = a.user_id::text || '/' || encode(a.sha256, 'hex')));
```

### 2.2 Change numbers without gaps

`sync_push` first locks the caller's `sync_heads` row (`for update`), then numbers accepted changes from `head + 1`, writes them, stores the new head and commits. Writers of one account therefore queue, and a change number can never become visible after a higher one. A plain database sequence would allow that and lose changes. Different accounts never wait for each other.

**Every** writer of `seq` takes this lock first: push, purge, attachment `ready`, `pending` and release, reservation expiry, erase. `sync_pull` reads `head` first, returns only rows with `seq` ≤ that value from the same database snapshot, and sets `next` to the last returned number, or to that `head` when nothing is left. It never reads `head` after the rows.

## 3. Push

`rpc/sync_push`. Items are handled one by one; one item's conflict does not undo the others. Item kinds: `device`, `entity`, `noteOp`, `noteSnapshot`, `review`, `quizAttempt`, `attachment`. Client order: `device`, then entities, then operations, then reviews and quiz attempts, then snapshots. Exception: a snapshot that supplies missing operations goes before the operations that need it (6.1).

The request names the `epoch` the client knows. If it is not the current one, the whole push is refused with `epoch_changed`: after a server restore the same row version can stand for other content.

Per entity the server checks, in this order: size ≤ 900,000 bytes (the CloudKit limit mobile already uses, CONFIRMED `Core/Sync/CloudSync.swift`) → hash matches → JSON object whose `id` matches and whose `meta` is well formed → clock guard (section 4.3) → not purged → **same hash as the stored row: answer `applied`, change nothing** → `baseVersion` equals `row_version` (0 = does not exist) → write.

### 3.1 Entity push

```json
{ "protocol": 1,
  "account": "99999999-9999-4999-8999-999999999999",
  "epoch": "88888888-8888-4888-8888-888888888888",
  "device": "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC",
  "changes": [
    { "kind": "entity", "type": "task", "id": "11111111-1111-4111-8111-111111111111",
      "baseVersion": 3, "schemaVersion": 1,
      "sha256": "5bbe9b64897f72a7c2d6e36429722a0e8f510bf61035cb4ee16a154c6faf1af2",
      "payload": "{\"attachments\":[],\"due\":{\"date\":\"2027-01-18\",\"kind\":\"date\"},\"id\":\"11111111-1111-4111-8111-111111111111\",\"kind\":\"homework\",\"meta\":{\"createdAt\":\"001799676300000-0000000000-00000000000a11ce\",\"fieldClocks\":{\"due\":\"001799775000000-0000000000-00000000000a11ce\"},\"isDeleted\":false,\"updatedAt\":\"001799775000000-0000000000-00000000000a11ce\"},\"priority\":\"normal\",\"subjectID\":\"22222222-2222-4222-8222-222222222222\",\"subtasks\":[],\"timetableID\":\"33333333-3333-4333-8333-333333333333\",\"title\":\"Worksheet 12\"}" }
  ] }
```

```json
{ "epoch": "88888888-8888-4888-8888-888888888888", "epochReason": "new", "head": 412, "serverTime": 1799775004210,
  "results": [ { "status": "applied", "rowVersion": 4, "seq": 412 } ] }
```

**Edits during a push.** An answer describes the bytes that were sent, not the record as it is now. A record counts as sent only if the SHA-256 of its **current** payload equals the acknowledged one (mobile compares hashes too, CONFIRMED `Core/Sync/CloudSync.swift`). If the student edited it meanwhile, the client stores the new `row_version` and the record stays unsent.

In later examples `payload` is shortened to `"…"`; on the wire it is always the canonical JSON **string**, as in the mobile Google Drive format (CONFIRMED `android/logic/…/CloudSyncTransport.kt`).

### 3.2 Version conflict

Device B completed the same task offline, knowing version 3:

```json
{ "status": "conflict", "rowVersion": 4, "seq": 412, "schemaVersion": 1,
  "sha256": "5bbe9b64897f72a7c2d6e36429722a0e8f510bf61035cb4ee16a154c6faf1af2", "payload": "…" }
```

The answer carries the current row, so no extra download is needed. The client merges, saves the result locally with `row_version = 4`, and pushes again with `baseVersion: 4`. After five conflicts on one record in a row it waits for the next sync round.

## 4. Merge and time

### 4.1 Merge rules

Exactly the mobile rules (CONFIRMED `Core/Sync/SyncMerge.swift`, `SyncRecord.swift`), applied to JSON, so unknown fields merge too:

| # | Rule |
|---|---|
| 1 | Every top-level key except `id` and `meta` is a field. Clock = `fieldClocks[key]`, else `createdAt`. Greater clock wins; an absent key is a value |
| 2 | Clock order: milliseconds, counter, node. The same clock with different values: the greater canonical bytes win, an absent value loses |
| 3 | `subtasks` and `attachments` merge by child ID with rules 1, 2 and 4. All other arrays and maps are one value |
| 4 | Deleted if and only if the newest delete clock ≥ the newest live clock. A later edit revives |
| 5 | `updatedAt`, `createdAt` and every field clock: the later one. Entries equal to `createdAt` are omitted. A merge creates no timestamps |
| 6 | Then `clock.receive(newest remote clock)` |

One mutation = one timestamp on exactly the changed fields (CONFIRMED `Core/Sync/MutationStamper.swift`).

### 4.2 Who owns time

| Question | Decided by |
|---|---|
| Which edit wins | HLC written on the device that made the edit |
| What is new since my last pull | server change number |
| When was it deleted (trash period) | server time `deleted_since` |
| Quota, entitlement, code expiry | server time |

The client compares its clock with `serverTime` at every response and feeds the **corrected** time to its HLC. Edits made before the first contact use the raw device clock.

### 4.3 Far-future guard

Mobile accepts any future timestamp (CONFIRMED `Core/Sync/HybridLogicalClock.swift`). With a shared server, one computer set to 2035 would win every conflict for years. So:

- The server refuses an entity if **any** HLC in it is more than **5 minutes** ahead of server time: `clock_ahead` with `serverTime`. Only HLCs are checked; ordinary dates in the data may lie in the future.
- The client repairs and retries without asking. It takes all its **unacknowledged** records, sorts the offending clocks, replaces them with fresh timestamps in the same order, resets its HLC to the newest acknowledged clock and pushes again. Clocks the server already accepted are never rewritten. User notice only if the clock is wrong by more than a day: "This computer's clock is wrong. Your changes were kept."
- **Reviews and quiz attempts** follow the same rule: `reviewedAt` or `answeredAt` more than 5 minutes ahead gets `clock_ahead`. Before their first acknowledgement the client shifts the offending rows back by the measured clock error, keeps their order and never goes past the present; after it a row is immutable. Otherwise one answer dated 2035 would sort last in every replay and a later "Start over" would have no effect.
- Imported files pass through the same repair before they enter the database.
- A clock that is **behind** is not an error. It can make an edit lose until the first sync corrects it; the journal in section 7 then shows the loss.

### 4.4 Worked example: deadline on A, completion on B

Task "Worksheet 12", due 2027-01-14, created by A, both devices synced at row version 3. Both go offline.

| Time (UTC) | Device | Action | Clock written |
|---|---|---|---|
| 12 Jan 17:30:00 | A, node `…0a11ce` | due → 2027-01-18 | `due` = `001799775000000-0000000000-00000000000a11ce` |
| 12 Jan 18:10:00 | B, node `…000b0b` | marks done | `completedAt` = `001799777400000-0000000000-0000000000000b0b` |

A reconnects first: applied as version 4. B gets a conflict and merges:

```json
{"attachments":[],"completedAt":1799777400000,"due":{"date":"2027-01-18","kind":"date"},"id":"11111111-1111-4111-8111-111111111111","kind":"homework","meta":{"createdAt":"001799676300000-0000000000-00000000000a11ce","fieldClocks":{"completedAt":"001799777400000-0000000000-0000000000000b0b","due":"001799775000000-0000000000-00000000000a11ce"},"isDeleted":false,"updatedAt":"001799777400000-0000000000-0000000000000b0b"},"priority":"normal","subjectID":"22222222-2222-4222-8222-222222222222","subtasks":[],"timetableID":"33333333-3333-4333-8333-333333333333","title":"Worksheet 12"}
```

SHA-256 `b6850c736927af6fffc82a07ab14b45300bff05d9797cbbb3bd746ec5d0a6256`. The task is **done and due on 18 January**: both edits survive, and the order of reconnection does not matter. Row-level LWW would have kept B's row only and silently restored the old deadline. That is why the granularity is the field.

Known side effect: if the task repeats, B created the next one from the old deadline. It keeps that date (mobile derives it once, CONFIRMED `Core/Model/TaskRepetition.swift`).

**Real loss.** Suppose B instead sets due → 2027-01-20 at 18:12:00 (`001799777520000-0000000000-0000000000000b0b`). Same field, B is later, 20 January wins and A's 18 January is gone from the record. Section 7 keeps it.

## 5. Deletion

| Topic | Rule |
|---|---|
| Delete | an ordinary push with `meta.isDeleted: true`. Rows are never removed by a client |
| Structured tombstones | kept for the life of the account. They stop old devices from reviving data, and removed timetables are drawn from their retained content |
| "Erase now" for one record | one mutation that empties the text fields and deletes; the emptied tombstone syncs like any edit |
| Restore | a new mutation with a newer clock |
| Page in the trash | tombstone plus untouched content for **30 days** from `deleted_since` |
| Page purge | by a server job after that period or at once on "Delete permanently". It deletes operations and snapshots **of all parts**, releases the page's attachments (files, artefacts, transcripts, derived pictures), sets `payload = null` and `purged_at`, and gives the row a new change number |
| Profile without an account | no server job: the app purges its own page trash at start-up, 30 days after the deletion, by the device clock, and only if a verified local backup from after the deletion exists. The local purge mark is never pushed |

**Purge is terminal and the only exception to "a later edit revives".** Clients drop the local copy and keep the ID. A later push or operation for it gets `purged`. If a device still holds an unsent operation **of any part or an unsent change of the page row** (restored, moved, renamed), it first saves the **full page with all its parts**, also those it cannot open, as a new page "Recovered: …" and re-creates the links. The only change that does not count is its own deletion of the page.

Purge exists only for pages. Other tombstones must stay: absences, page links and open revision sessions use derived IDs again, and a deleted next occurrence of a **repeated task** must never be created again, which only its tombstone prevents (CONFIRMED `Core/Model/TaskRepetition.swift`).

## 6. Notes

A page has one or more **parts**; each part is one CRDT document (ADR-0001). The part `""` is the main part: the text of a note, or the page order of a document. Names and content of parts: [DATA_MODEL.md](DATA_MODEL.md) §3.6a.

**Everything this section says about the operations and snapshots of a page applies to each part by itself:** numbers, `seen`, readiness, "held", coverage, pruning, limits. `seen` and `coverage` never name another part. "For this page" below means "for this page and part". The page row, purge and `lastEditedAt` belong to the whole page.

`part` is a **required field of protocol 1** in `noteOp` and `noteSnapshot`; without it, or with a name that breaks the rule, the item is refused with `invalid_payload`. It cannot be added later: a client that ignored it would see one device and number twice and take its folder for a copy. The server checks only length and characters. A client keeps, syncs, backs up and exports parts whose name or engine it does not know.

The server treats operations as opaque bytes.

### 6.1 Append

```json
{ "kind": "noteOp", "opId": "77777777-7777-4777-8777-777777777777",
  "pageId": "55555555-5555-4555-8555-555555555555", "part": "",
  "device": "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC", "deviceSeq": 18,
  "seen": { "DDDDDDDD-DDDD-4DDD-8DDD-DDDDDDDDDDDD": 7 },
  "engine": "<ADR-0001>", "engineFormat": 1, "blockSchema": 1,
  "sha256": "52ea9a8d84601aed091f4232b0d5d134b3c26679346c41296208df14e861156d",
  "bytes": "c3ludGhldGljLW9wLWJ5dGVz" }
```
→ `{ "status": "applied", "seq": 413 }`

A pulled operation has the same fields plus `seq`. **`seen`** lists what the author's document had taken in since the author's previous operation; together with that operation's own list, and so on back, it says what the document contained (DATA_MODEL §3.6). It holds no server number, so it survives an epoch or account change. It is not part of `sha256` and is always compared separately.

**The server checks, without reading `bytes`:** size and hash; `seen` is an object of at most 64 devices and 4 KB, numbers 1 or higher, the author's own device ID absent; device IDs in `seen` and `coverage` are **uppercase** UUID text and are compared after conversion, because Postgres prints them in lowercase; then the table below. Clients check the same again on every operation they receive.

| Case | Answer |
|---|---|
| Same `opId`, same hash, same `seen` | `applied` with the original `seq` |
| Same `opId`, other hash, other `part` **or other `seen`** | `op_id_reused`: a client bug; the operation is quarantined locally |
| `deviceSeq` higher than expected | `op_gap` with `expected`; client resends from there. `expected` = the higher of the last stored number and the highest number covered by a stored snapshot, plus 1. The server therefore never holds a hole that no snapshot covers. Rows are never removed while the page exists, only emptied (`void`) |
| `deviceSeq` below `expected`, no row there (covered only by a snapshot) | stored, `applied` |
| `deviceSeq` already used **in this part** by another `opId` | `device_seq_taken`: the app folder was copied or restored. Client pulls the content stream to the head and marks every operation the server already has (same `opId`) as sent. If the clash remains: "Changing the device ID" below |
| `seen` names an operation the server does not hold for this page | `op_missing` with the missing device and number; see "Held" below |
| Page row unknown | `page_unknown`; push the page entity first |
| Page purged | `purged` |

**Held.** An operation counts as held if its row exists (an emptied one too) **or if a snapshot the server stores for this page covers its number**. On `op_missing` or `op_gap` the client offers the missing operations first. Those it does not have, but its own document or snapshot covers, it supplies by sending **that snapshot first**; then it repeats. This happens after a server restore: a device that loaded a page from a snapshot never received the covered operations, and their author may be gone. If the client has neither, the operations stay stored here, are offered again after every pull and epoch change, and the page shows **"Some changes to this page can't be synced yet. They are safe on this computer."**

**Whose operations.** `device` names the author, not the sender. Any device of the account may offer any operation it holds, in causal order: first everything an operation's `seen` names, then the operation. Because the server insists on this, ordinary pulling delivers in a usable order. Waiting is needed for the rest: an epoch change, a skipped or quarantined operation, a restored backup, a snapshot that arrives after operations that need it.

**Operations that cannot be sent.** Rust refuses a batch over **8 MiB (8,388,608 bytes)** before storing it; it counts as refused (its news and bytes go into the next batches, DATA_MODEL §3.6), and the editor splits it into several transactions. An operation that is damaged on its own device, or still too large, must not block the ones after it: the client sends the item with `"void": "skipped"`, no `bytes`, and the original `sha256`. It takes the number and keeps its `seen`; the original stays in local quarantine. A skipped operation counts as present only through a snapshot that covers it, so the author's device sends a snapshot of its healthy document that covers the number (exception in 6.2); until one arrives, operations that build on it wait on other devices (6.4). `"void": "pruned"` marks an operation whose bytes were removed after the history period; it keeps its `seen` too; the server accepts it only if a stored snapshot covers it, so here the snapshot goes first.

**The same signal while pulling.** A round pulls before it pushes, so a copied folder usually shows up there: a pulled operation has the same page, part, device ID and number as **any** local operation with **another** `opId`, whether the ID is this device's present or a former one (after a restore, unsent operations stand under the former ID). The client does not fail. It changes the device ID as below, in the transaction that stores the pulled operation. Lower numbers are safe: the server has no holes, so everything of ours below this number came earlier in the pull. Unsent operations of other pages **and of other parts of the same page** keep their ID and number and are handled the same way if they collide.

**Changing the device ID**, always in one transaction:

1. Take a **fresh** device ID (and clock node), never one already in use here, and use it from now on. Reason: an operation already written under the present ID may name the one being renumbered, while the renumbered one would have to wait for that operation as its predecessor; each would wait for the other for ever.
2. Give the unsent operations of this page and part under the clashing ID, from the clashing number upwards, the numbers 1, 2, 3 … under the fresh ID.
3. Add the old ID with the last number below the clash to the `seen` of the first of them, otherwise the chain breaks. If that would be entry 65, put an empty operation with the entries in front, as at the limit (DATA_MODEL §3.6).
4. In the `seen` of **all** unsent operations of this page and part, under whichever ID, replace the numbers just given up by the new ones; they would otherwise point to someone else's operation. Nothing that names them has been sent, because operations go out in causal order.
5. Delete the snapshots that covered those numbers and build them again from operations.

Page metadata and content travel separately. Content operations never touch the page row except through `lastEditedAt` (DATA_MODEL §3.1).

### 6.2 Snapshot

```json
{ "kind": "noteSnapshot", "snapshotId": "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA",
  "pageId": "55555555-5555-4555-8555-555555555555", "part": "",
  "coverage": { "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC": 18, "DDDDDDDD-DDDD-4DDD-8DDD-DDDDDDDDDDDD": 7 }, "coversSeq": 413,
  "engine": "<ADR-0001>", "engineFormat": 1, "blockSchema": 1,
  "sha256": "94ceb24b4f9fb30bfadae9d5da151b3e2cc934cd9fdb69116f925e4f3f4e148c",
  "bytes": "c3ludGhldGljLXNuYXBzaG90LWJ5dGVz" }
```

- **Coverage is defined by content.** `coverage` maps each `device_id` to its highest `device_seq` in the snapshot, every lower number included. It holds offline, without an account and after any server change. A client makes a snapshot only when **every operation it holds for the page is ready** and none waits.
- **Exception for repair:** the author's device may count its own skipped operation as covered if the document it makes the snapshot from **contains that operation**: the document was open when the damage was found, or was loaded from a snapshot that already covers it. The skip and the snapshot are then stored in one step, **before** the document is closed. If neither is possible, the page opens read-only with "One change in this page could not be read", and the server and the backups are asked for the operation ([RECOVERY_AND_MIGRATION.md](RECOVERY_AND_MIGRATION.md) §4).
- **Coverage is causally closed:** for each covered operation, everything in its `seen` is covered too. No gaps and "nothing pending" are not enough, because the CRDT does not record what a deletion depends on. The server compares the map with the `seen` of the covered rows it holds and refuses a snapshot that is not closed (`coverage_open`); a client checks the same as far as it holds the covered operations. A claim **beyond** the rows the server holds is allowed on purpose: after a server restore that snapshot may be the only copy. A loaded snapshot counts as having seen its `coverage`. `coverage` may list up to 1,024 devices (PROPOSED). Beyond that the page gets no new snapshot and loads from operations: slower, but nothing is refused.
- An operation counts as covered only through this map: when loading, when the server skips operations for a new device, and when pruning. `coversSeq` is a download hint inside one `epoch`; it is never used to skip or delete anything and is cleared with the epoch.
- Made after about 200 operations or 256 KB since the last one. Reopened and compared before upload. Server and devices keep the newest two, **and any older one that covers a number which neither a row nor a kept snapshot holds**.
- A snapshot only **speeds up** loading. Operations are deleted on the server only when they are older than the history period **and** covered by both kept snapshots. Pruning starts switched off (ADR-0003) and needs the approval in SC-4.
- **Requirement on the engine:** an operation created before a snapshot on a device that was offline must still import afterwards. If the chosen engine or its compaction mode cannot do that, compaction is off. M0 tests it.

### 6.3 Reading and safety

- `engine` says what a part contains: `yjs-note` (text), `yjs-doc` (main part of a document), `yjs-ink` (a surface). `engineFormat` and `blockSchema` count for each engine by itself.
- **The gate is per part.** An unknown `engine`, or a number newer than the app understands, on **any** operation or snapshot of a part → that part is not opened for editing and nothing is written to it; the other parts stay usable. If it is the **main part**, the whole page is read-only or stays closed. A page of an unknown `kind`, or whose main part does not fit its `kind`, stays closed. The exact table: DATA_MODEL §3.6a. Checked before an editor or surface exists: opening a note with an older editor schema deletes unknown blocks and syncs the deletion ([EDITOR.md](EDITOR.md) H1).
- An operation from outside (sync, import, restore) is hash-checked, checked against the allow-list **of its engine** and applied to a scratch copy **before it is shown**. If the app does not know the engine, the bytes stay unchecked, are never shown and are not a fault. This may happen after it is stored (ADR-0003). A bad one is quarantined with its page, `seq` and error, alone; valid operations and other pages continue.
- Convergence does not mean intent survived: concurrent block moves, joins and cell merges can drop typed text. Lost-text detection belongs to ADR-0003.

### 6.4 When a predecessor is missing

An operation that is not ready is stored at once but given to nobody: not to the editor, search, export, history or a snapshot. The load path applies the same rule. It is never dropped and never applied out of order.

| Stage | What happens | The student sees |
|---|---|---|
| Pull still running | nothing special; the missing part usually follows | nothing |
| Pull reached the head, something still waits | the client fetches this page's content once more, uncovered and covered operations and both snapshots | "Some changes to this page haven't arrived yet." The page stays **editable** (read-only only if the missing operation is quarantined on this device, ADR-0003); own operations do not list what waits |
| **No account, or the operation came from a file** (import, restore) | there is nothing to wait for; the message comes at once, also in the result report of the import | "This page has changes that can't be shown, because an earlier part is missing." Actions: Choose another file or backup · Save what is readable as a new page |
| Still missing after **24 hours** with contact to the server (PROPOSED) | tried again once a day and after every epoch change | "Changes from another computer are missing. Open Tabula there." Actions: Try again · Save what is readable as a new page |

**Recovery from a snapshot.** A snapshot whose `coverage` includes the missing number closes the gap: it is applied together with everything that then becomes ready, in one step. Any device that holds the note complete can supply it. While something waits this device makes no snapshot of the page, and history marks it as incomplete.

**Nothing is left out silently.** A page with waiting, skipped or quarantined operations always says so where its content leaves the page:

| Where | Rule |
|---|---|
| Save as a new page (the way out if the missing content exists nowhere) | says before and after: "2 changes are not included. They stay with the old page." Text found in the waiting operations is offered as recovered text, marked "may be incomplete". Deleting the old page repeats the warning |
| Workspace export | the last ready state with its `coverage`, **plus** every waiting or quarantined operation with its `seen`; the page is named in the export report. "Restore my own export" takes them all back; the coverage gives the first `seen` of the restored device |
| Notebook export, Markdown, PDF, print | only what is shown, after the message "2 changes to this page are not included" |
| Automatic backup | copies the database, so everything is in it |

## 7. Overwritten-values journal

A value counts as **overwritten** when both sides changed the same field since the last acknowledged state (`base_meta`) and the values differ. The device that performs the merge sees both values and writes one local row: record, field, losing value, both clocks, time.

| UI | Behaviour |
|---|---|
| Quiet line in the sync status and on the record | "Due date: 20 Jan kept, 18 Jan replaced" |
| **Restore** | a normal edit with a new clock; it wins everywhere and is itself undoable |
| Also recorded | an edit that lost against a delete; a delete undone by a later edit; a first-sync choice that replaced values |
| Retention | 90 days or 1,000 entries, device-local |

For the example: field `due`, lost `{"kind":"date","date":"2027-01-18"}` at `001799775000000-…0a11ce`, kept 2027-01-20.
Limit: only the merging device has the entry. If a future mobile client merges, the loss is invisible until mobile implements a journal.

## 8. Pull, retry, interruption

`rpc/sync_pull`, two independent streams: `structure` (entities, attachment records) and `content` (operations, snapshots, reviews, quiz attempts). A new device becomes useful after the first; mobile may never subscribe to the second.

```json
{ "protocol": 1, "account": "99999999-9999-4999-8999-999999999999",
  "stream": "structure", "after": 411, "limit": 500, "types": null }
```
```json
{ "epoch": "88888888-8888-4888-8888-888888888888", "epochReason": "new", "serverTime": 1799777405000,
  "next": 415, "head": 415, "more": false,
  "changes": [
    { "kind": "entity", "seq": 412, "type": "task", "id": "11111111-1111-4111-8111-111111111111",
      "rowVersion": 4, "schemaVersion": 1, "sha256": "5bbe9b64…", "payload": "…" },
    { "kind": "entity", "seq": 415, "type": "page", "id": "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB",
      "rowVersion": 7, "purged": true } ] }
```

- A page holds at least one item, then stops before 500 items or 4 MB are exceeded. One operation or snapshot of up to 8 MiB therefore always fits. A record changed twice appears once, with its latest number.
- The client applies one page and stores `next` **in the same transaction**. A crash repeats the page, which changes nothing.
- `types` limits the stream for clients that know fewer record types. When an updated client knows more types, it pulls those types once from 0.
- With `after: 0` on `content`, operations covered by the newest snapshot's `coverage` are skipped; note history fetches them on demand.
- Post-merge clean-ups run only when `more` is false.

**Round:** pull both streams → merge → clean up → push unsent records (derived from hashes), operations, reviews, quiz attempts → repeat while something changed. Triggers: start, focus, 2 s after an edit, reconnect, Realtime message `{"head":415}`, every 15 minutes. Realtime is only a hint to pull; losing it costs time, never data.

| Fault | Result |
|---|---|
| Reply lost after commit | same hash or same `opId`: `applied` again |
| Duplicate or reordered delivery | merge is idempotent and commutative; operations are unique by ID |
| Killed between pull and push | unsent records (by hash) and unsent operations are in SQLite; the next round continues |
| Server restored from an older backup | the operator changes `epoch` with reason `restored`; clients run the **full resynchronisation** below. Nothing local is deleted |
| Cloud data erased by the student | new `epoch`, reason `erased`: clients clear their server numbers but **push nothing until the student answers** (§12.2) |
| Cursor ahead of `head` | treated like a changed `epoch`, reason `restored` |
| Network or 5xx | exponential wait, 1 s to 5 min, with jitter; continue offline |

**Full resynchronisation** (changed `epoch`, other account, "Reset sync"): in one transaction set both cursors to 0, forget all row versions, and clear the server number of **every** operation, review, quiz attempt, attachment and snapshot. Then pull and merge. Whatever the pull did not bring counts as missing on the server and is offered again, **including operations, reviews and quiz attempts made by other devices**. Repeats are harmless. Snapshots keep their `coverage`, which does not depend on server numbers.

A later reset never replaces the reason `erased` with `restored`, so a device that was offline during both still asks.

## 9. Compatibility

| Situation | Behaviour |
|---|---|
| Unknown field | kept, merged, sent back |
| Unknown part, engine or page `kind` | stored, synced, backed up, exported; never opened, snapshotted or pruned by this client (DATA_MODEL §3.6a) |
| Unknown attachment `kind` | the row with all its fields and the file are **preserved**, synced, backed up and exported. Shown as name, size and "Update Tabula to open this". Never displayed, never treated as `file`, never handed to the operating system, never released by this client |
| Unknown record type | stored raw in `deferred_records` (or not requested, see `types`), never pushed |
| Record with a newer `schemaVersion` | deferred raw and **not editable** ("Update Tabula to change this"). The cursor moves on. This differs from mobile, which holds back its whole sync state (CONFIRMED `Core/Sync/CloudSync.swift`); one new record must not stop all others |
| After an app update | deferred records are read again before the first pull |
| `protocol` below the server minimum | `client_too_old`: sync pauses, local work continues |
| Server older than the client | client uses the highest protocol both support, from `rpc/sync_info` |
| Changes to this contract | new optional fields: same protocol. Removed or reinterpreted fields: new protocol; the old one stays for at least 12 months |

**Entry conditions for a future mobile client:** honours `archivedAt` (no reminders, no quiet windows), `purged`, `clock_ahead`; requests `types` instead of holding back; keeps unknown fields; passes section 13. It may ignore pages, cards and content.

## 10. Errors

Request errors use HTTP status plus `{"error":"<code>"}`; item errors use `status`. Messages never contain content.

| Code | Level | Client action |
|---|---|---|
| `unauthenticated` | request | refresh the session once, then "Sign in again"; never delete local data |
| `account_deleted` | request | only from `account-status` (§12.2): sign out, ask keep or remove; never wipe silently |
| `device_unknown` | request | send the `device` item, repeat |
| `account_mismatch` | request | stop, reload the profile |
| `epoch_changed` | request | pull first; `restored`: full resynchronisation, `erased`: ask (§8) |
| `client_too_old` | request | pause sync, offer the update |
| `rate_limited` | request | wait `retryAfter` |
| `sync_paused` | request | server maintenance; retry later |
| `conflict` | item | merge, push again |
| `clock_ahead` | item | repair clocks (4.3), also for reviews and quiz attempts |
| `invalid_payload`, `hash_mismatch` | item | re-encode once; then quarantine and show in sync status |
| `too_large` | item | keep local, name the record. Entities 900,000 bytes, operations and snapshots 8 MiB; an operation is split or skipped (6.1) |
| `op_gap`, `op_missing`, `op_id_reused`, `device_seq_taken`, `coverage_open`, `page_unknown`, `purged` | item | section 5, 6 |
| `quota_exceeded` | item | attachments. **Text, handwriting and planner data never count** and keep syncing. The server may also answer it for a `noteOp` above a ceiling against abuse (value open, far above normal use): the client keeps the operation, goes on working and tries again daily |
| `upload_busy` | item | attachments only: 20 uploads are open, or an old object is just being removed. Try again in the next round |

## 11. Attachments

| Step | Upload | Download |
|---|---|---|
| 1 | copy the file into the local store, named by SHA-256; insert the row; the note can use it at once | row arrives in `structure`; show a placeholder with name and size |
| 2 | push the `attachment` item. The server looks at the **stored object itself**, not only at rows. Object there with the declared size and room in the allowance: `state = ready`, answer `exists`. Object there with another size: a server function removes it, answer `upload_busy`. No object: `upload`. No room: `quota_exceeded`. With `upload` it reserves `byteCount` for 24 hours (`reserved_until`); reserved and stored bytes together must fit the allowance | fetch on view, or in advance if "Keep all files on this computer" is on |
| 3 | upload to `<user_id>/<sha256>`, resumable above 6 MB (tus, CONFIRMED in Supabase Storage docs) | write to a temporary file, check SHA-256, rename |
| 4 | server compares the object's **real size** with `byteCount`. Equal: `state = ready`, reservation ends. Different: object deleted, `rejected_at` set, no upload for this row until its 24 hours are over | wrong hash: delete the local copy, retry once, then report `blob_corrupt` |

- No public links. The WebView gets an attachment ID, never a URL or path ([SECURITY.md](SECURITY.md)).
- Interrupted upload: resumes, or starts again; the row stays `pending`. Other devices show "still on the other computer". An upload not completed within 24 hours gives its reserved space back; the row stays `pending` and asks again before the next try. An upload that finished without the confirmation arriving needs no second transfer: step 2 finds the object.
- **Direct upload past the app** is refused by the Storage policy (§2.1). The policy sees that space is reserved, not how much, so a changed client could declare 1 byte and send 50 MB. Therefore (PROPOSED) a user has at most **20 open reservations**, a rejected one keeps its place until its 24 hours are over, and an **hourly** server job compares the real with the declared size of every `pending` object. The possible excess is at most 20 × 50 MB until the next run. The same job ends expired reservations and deletes objects that no attachment row names, and objects whose rows are all `pending` with an expired reservation.
- **Damaged object.** A client cannot replace an object, because its path is its hash. On `blob_corrupt` a rate-limited server function reads the object and computes the hash. If it is wrong, the function deletes the object and sets every row with that hash to `pending`; a device that has the good file uploads it again. If it is right, the fault was in the download.
- **What counts:** only files: originals, artefacts, transcripts, derived pictures. Operations and snapshots of any part do not.
- A file over the size limit of the cloud is treated like a full allowance: the row syncs as `pending`, the answer is `quota_exceeded`, the file stays on this computer. Other devices show the page and its marks with "This file is on your other computer". On the computer a file may have up to 2 GB (PROPOSED).
- Allowance full: the local file stays, the row stays `pending`, the message offers "Free up space". Nothing is removed automatically.
- Release: when a page is purged or the last use has been gone for the whole history period, the client pushes the attachment item with `state: released` (after upload an attachment row allows only this change and taking it back: a file used again is pushed as `pending`, and step 2 finds the object). A server job deletes the object **30 days after the release** (the length of the page trash period) if no `pending` or `ready` row of that user names the hash then, checked again under the account lock immediately before; a push at that moment gets `upload_busy`. This is the only place that defines the clean-up time. Objects must be deleted through the Storage API, not by SQL (ASSUMED, check at M3).
- Two rows with the same hash share one object and count once against the allowance.

### 11.1 Kinds and generated artefacts

`kind` is open: `file` (also when absent; any file type), `aiPage`, `aiAudio`, `aiInfographic`, `lessonTranscript`, `slidePictures`, `imagePreview`. Fields of `generated` and `derived`: DATA_MODEL §3.7 and §3.7b; canonical JSON, at most 64 KB each (PROPOSED), immutable. **A lesson's sound is never an attachment and is never offered to this protocol.** A `recordingBlock` whose transcript row is unknown here shows "The transcript is being made on another computer". Artefacts use the same upload, allowance and release as any file. Making them needs Ultra; **keeping, syncing and opening them does not**.

| Kind | Size (ESTIMATE, AI_STUDY_TOOLS §5–§7) | 50 MB per file |
|---|---|---|
| `aiPage` | about 100 KB | fits |
| `aiAudio` | MP3 at 64 kbit/s: 4.8 MB for 10 minutes, the proposed longest episode | fits |
| `aiInfographic` | 1–4 MB | fits |
| `lessonTranscript` | about 40–100 KB for 45 minutes, at most 5 MB | fits |
| `slidePictures` | some MB for a deck | a larger one stays on this computer; the slides can then be written on only here |

There is no monthly count per tool. A whole allowance of 12M units spent only on infographics, the largest artefacts per unit, makes about 28 pictures or at most about 112 MB a month (ESTIMATE), so the proposed 500 MB lasts about four such months without other files. With full storage a new artefact stays on this computer, like any file.

**Before an `aiPage` is shown**, every time and also right after sync, import or restore, Rust checks in this order: SHA-256 of the file → `keyID` known → signature over file bytes and `allowListVersion` → version supported → the app's own parser. Only then does the page protocol serve it, inside the locked frame.

| Result | Behaviour |
|---|---|
| Hash wrong | as any damaged file (`blob_corrupt`) |
| Signature missing or wrong, key unknown or withdrawn | not shown: "Tabula can't confirm where this page came from." Row and file are kept; no refund |
| Version newer than or unknown to the app | ask the server to check again (free). **The server first verifies the present signature** and refuses a page that is unsigned, altered or signed by an unknown or withdrawn key, so nobody can get a foreign page signed; same size limits, rate limited. The result is a new row with `recheckOf`. If not possible: "Update Tabula to open this page" |
| The app's parser refuses a correctly signed page | not shown; reported and refunded (AI_STUDY_TOOLS §3.4) |

The server does not check signatures when an attachment is pushed: a row can claim anything, and only the check in the app decides. Key handling and rotation: [SECURITY.md](SECURITY.md).

## 12. Accounts

### 12.1 First sign-in with local data

Local data without an account lives in its own profile (SECURITY §8). If that profile has live content, the app **always asks, also when the cloud is empty**, and shows the counts ("1 timetable, 14 subjects, 32 pages"). On a shared computer the data may belong to someone else, so nothing is uploaded before the answer; closing the dialog means Keep separate. A local backup is made first in every case.

| Choice | Effect | Loses |
|---|---|---|
| **Merge** ("Add this computer's data to my account"; the suggested answer) | local profile becomes the account profile and is merged by rule 4.1 | nothing. Two separately created timetables both remain; the app points this out and never joins them by name |
| **Keep this device** (offered only if the cloud has live content) | as Merge, then every shared record takes this device's values and cloud-only records are deleted, all as new mutations (mobile rule, CONFIRMED `Core/Sync/CloudSync.swift` `CloudFirstSync`) | cloud-only data moves to tombstones and Recently deleted. Requires typing or a second confirmation and shows the counts |
| **Use cloud** ("Keep separate") | the account profile is filled from the server; the local profile stays untouched on this computer and can be added later | nothing |

"Use cloud" differs from mobile, which tombstones device-only records. Separate profiles make that unnecessary. With an empty cloud the choice is between the first and the last row.

### 12.2 Switch, sign-out, deletion

| Event | Rule |
|---|---|
| Switch account | finish or stop the round, close the database, open the other profile. Answers for the old account are discarded by the `account` value |
| Sign out | try one last push. If changes remain: "3 changes are only on this computer", with Export, Sign out and keep, Cancel |
| Shared computer | "Remove this account's data from this computer" deletes database, attachments, search index, scheduled notifications **and this profile's local backups**. Unsynced changes would be lost: extra confirmation |
| Session revoked or expired | local data stays readable and editable; sync waits |
| Delete account | server deletes storage objects, then the user; rows follow by cascade. This computer asks: "Keep a local copy" or "Remove". Other devices receive `account_deleted`, sign out, stop syncing and ask: "Keep a local copy on this device" (default) or "Remove from this device". No silent wipe |
| Kept local copy joins another account | first sign-in question (12.1), then full resynchronisation (§8): all server numbers of the old account are cleared |
| "Delete cloud data, keep account" | rows and objects deleted, new `epoch` with reason `erased`. Every other device asks before any push: "Upload this computer's data again" or "Keep it only here" (sync off) |

**How `account_deleted` is established.** A failed sign-in refresh alone means `unauthenticated`. The client then sends the account ID it has stored to the Edge Function `account-status`, which needs no session and answers `account_deleted` only if no such user exists. The ID is random and not public, the function is rate limited and returns nothing else. No answer or an error: "Sign in again".

### 12.3 Account facts outside sync

The 18+ confirmation, plan and quota are account facts on the server ([ENTITLEMENTS.md](ENTITLEMENTS.md)). They are not entities, have no change number and never appear in `sync_push` or `sync_pull`. The app reads them with the entitlement record and caches both together. A synced or imported file can therefore never unlock anything.

## 13. Test fixtures

| Set | Content | Source |
|---|---|---|
| F1 codec | re-encode `android/golden/*.database.json` byte for byte; read and write `*.tabulabackup` | mobile golden files |
| F2 rules | `*.results.json`, `*.plan.json`, `*.share.*`, `ics*` against `tabula-core` | mobile golden files |
| F3 merge vectors | pairs → merged bytes: field clocks, ties, tombstones, revive, children, unknown fields, different `createdAt` | **must be created**, see below |
| F4 examples | every JSON example of this document, incl. the four task versions and hashes | this repository |
| F5 stamper, HLC, derived IDs | operation lists → expected clocks; check values of DATA_MODEL §3.2 | as F3 |
| F6 simulated mobile client | the 13 mobile types, `types` filter, no knowledge of new fields; runs edit, delete timetable, backup import against the local server | this repository |
| F7 faults | drop, duplicate, reorder, delay, cut the connection after commit; clock ±1 h, +10 years, also for reviews followed by "Start over"; an edit while its record is being pushed; purge against an offline restore or move without new text; copied data folder with a partly sent queue, in **pull-first** order, with collisions on two note pages and one lost reply; a damaged and an oversized operation in the middle of a queue; an 8 MiB operation in a pull; operations stored while their predecessor is missing, then a restart, for a closed and an open page; the same `opId` with another `seen`; `seen` with 65 devices is refused; a new device that opens a note written by 130 earlier devices can still edit it; a snapshot that is not closed; a gap closed only by a snapshot; three devices; a refused batch whose news must appear in the next one; a clash under a former device ID; a clash with 64 entries in `seen`; a skipped operation repaired by the author's snapshot, also after a restart; a gap without an account; two devices, 500 seeds | this repository |
| F8 access | two users and `anon` on every table, function, bucket, channel, incl. forged `account`; **direct Storage upload** without a row, with another hash, without or with expired reserved space, and with a size other than declared; a 21st open reservation; a file used again within 30 days of its release; an upload that finished without confirmation | this repository |
| F9 older and newer | client with a lower `schemaVersion`, `blockSchema`, `protocol` | this repository |
| F10 epoch and account | restore the server to an older head, let another device write until the numbers are used again, then reconnect a device with a snapshot whose `coversSeq` is higher: no operation is skipped, missing ones of **all** devices return. A device that loaded a page only from a snapshot edits it, its author's device is gone, the server is restored to before that work: the edits still reach the server through the snapshot. Erase: nothing is pushed before the answer. First sign-in with local content and an **empty** cloud: the question with counts appears, nothing is uploaded before it. Deleted account: asked, not wiped; expired session: not taken for a deletion | this repository |
| F11 artefacts | one of each kind through upload, sync and restore; a page with changed bytes, changed version, missing signature, unknown key, newer version: never shown, never lost; a re-check of an unsigned, altered or withdrawn-key page is refused and gives no signature; an older client with an unknown `kind` keeps row and file unchanged and displays nothing | this repository |
| F12 parts | two parts of one page with the same device and number; an unknown part name; a newer ink part beside a readable main part; a newer main part; an unknown engine and `yjs-doc` in the main part of a `note`; a page of an unknown `kind` with no content; purge while another device holds unsent ink; a device-ID clash in one part while another part has unsent operations; a request without `part`; the same operation sent twice; the same `opId` with another `part`; marks made on a file that another device replaced; a page with an unopenable part copied whole; **a page copied twice, then the first two pages purged**: the third finds its file and shows the marks on its present file | this repository |
| F13 records | one of each: page with every field and every `documentKind`; unknown values of each open field; `spellLanguage2` equal to the first; the same word added on two devices, removed on one, added again; a word in decomposed form and with `’`; `sourceAttachmentID` moved on two devices, merged by a third: one extra page with its own attachment; then that page deleted and merged again by a fourth: it stays deleted, and purging the first page leaves the file of the second; a task with `sourceDocument`; every attachment kind; a picture with `pixelWidth` and `pixelHeight`, one without, and a copy of the first; a transcript with pauses and gaps, and one with a newer `formatVersion`. Through push, pull, merge, backup, export, restore **and the simulated mobile client**: canonical bytes equal | this repository |

**Gap (CONFIRMED):** the golden folder holds databases, backups, plans, results, shares and imports, but **no merge, HLC or stamper vectors**; those rules are pinned only by Swift and Kotlin unit tests. F3 and F5 need a small generator that calls the public Swift core from outside the mobile repository. It changes no mobile file. Without it, "same merge as mobile" is a claim, not a result.

Pass: all replicas have identical entity bytes and identical note content, no acknowledged edit is missing without a journal entry, every hash matches.

## 14. Dissent

1. **D1** is right, but "must pass the mobile golden fixtures" does not test the merge today (section 13).
2. **D8 and the revival rule** need one exception, purge; otherwise "deleted after 30 days" is not true for any page that an old device still holds.
3. **[PRIVACY.md](PRIVACY.md) §7** now agrees: other devices are signed out and asked, with no silent wipe, because an unattended wipe can destroy the only copy of unsynced schoolwork, and a client cannot always tell deletion from a sign-in fault. The owner decides (SC-5).

## 15. Owner choices

| # | Choice | Recommended | Strongest alternative | If deferred | Decide by |
|---|---|---|---|---|---|
| SC-1 | Structured tombstones | life of the account | remove after 24 months; an older offline device could revive data | no effect until volume matters | before public release |
| SC-2 | Page trash period | 30 days | 90 days | purge job stays off; the privacy text is unfinished | before M3 release |
| SC-3 | Clock tolerance | 5 minutes, automatic repair | 24 hours, fewer repairs, unfair wins up to a day | server accepts any future clock and bad ones cannot be recalled | M3 schema |
| SC-4 | Server note history | 90 days of operations, then only what the snapshots hold | keep all operations (cost grows with editing, not with content) | nothing is deleted; cost rises slowly | before M3 release |
| SC-5 | Other devices after account deletion | ask: keep a local copy (default) or remove | wipe on next contact | the deletion text cannot be written | M3 design |
| SC-6 | Attachment limits | 50 MB per file; 500 MB per user on every plan ([AI_AND_COSTS.md](AI_AND_COSTS.md)) | 25 MB per file | uploads cannot be opened to users | before M3 |
