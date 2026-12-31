# ADR-0002: Sync and conflict rules

Status: accepted by the owner 2026-12-30 (P1 approval). Details: [../specs/SYNC_CONTRACT.md](../specs/SYNC_CONTRACT.md), [../specs/DATA_MODEL.md](../specs/DATA_MODEL.md). Related: [0001](0001-crdt-engine.md), [0003](0003-editor-persistence-and-authority.md).

## Context

- Locked: Supabase; last-write-wins for structured data; append-only CRDT operations for notes, merged on the client; no long-term dual sync with CloudKit.
- Open in the brief: field or row granularity.
- CONFIRMED in the mobile repository: both mobile cores already merge **per top-level field** with hybrid logical clocks, tombstones that a later edit revives, child-record merging and unknown-key preservation (`Packages/TimetableCore/Sources/TimetableCore/Sync/SyncMerge.swift`). CloudKit sync is one record per entity with compare, merge, resend (`Sync/CloudSync.swift`). It has unit tests but has never run on a device (`docs/RISKS.md`).
- A desktop with other rules would corrupt meaning as soon as mobile joins.

## Decision

1. **Field granularity.** All structured records use the mobile merge unchanged. `tabula-core` re-implements it in Rust. An offline deadline edit and an offline completion both survive; with row granularity one would vanish without notice (worked example, SYNC_CONTRACT §4.4).
2. **The client's hybrid logical clock decides the winner**; ties by node, then by canonical bytes. This refines the brief's "`updated_at` and device ID": the clock contains both. Server time orders downloads, runs retention and limits future clocks to 5 minutes ahead.
3. **The server never merges.** One Postgres row per record with the canonical JSON; a push is compare-and-swap on a row version; on conflict the client merges and pushes again.
4. **One gapless change counter per account**, given out under a row lock that every writer of change numbers takes. Pull by cursor in two streams, structure and content. Realtime only says "pull now".
5. **Notes:** page metadata is a normal record. Content is a log of opaque operations, unique by a client-made ID and numbered per page, part and device without gaps (a page has one or more parts, each a CRDT document of its own: [DATA_MODEL](../specs/DATA_MODEL.md) §3.6a; amended 2026-12-31), plus snapshots that only speed up loading. What a snapshot covers is a map of device to highest operation number, never a server change number: those are valid within one server `epoch` only. No operation is deleted before the history period ends and two snapshots cover it. After an epoch or account change each device offers everything it holds again.
6. **Deletes** are tombstones, kept for the life of the account. Pages are purged after the trash period; purge is final for that ID.
7. **Lost updates are visible.** When two edits hit the same field, the merging device keeps the losing value in a local journal with Restore.
8. **Review answers** are append-only rows, never last-write-wins.

## Alternatives rejected

| Alternative | Reason |
|---|---|
| Row-level LWW | loses unrelated edits; not compatible with mobile |
| Merge in Postgres (trigger or Edge Function) | a third implementation of the merge, and the server would have to understand every record version |
| Server time decides winners | an edit made offline on Monday and synced on Friday would beat one made on Thursday |
| Everything in one CRDT | mobile's plain JSON records could not join; locked decision |
| Postgres change events as the transport | delivery is not a durable log; a missed event would be lost data |
| Database sequence as cursor | numbers become visible out of order under parallel commits; a reader can skip a row |
| One column per field | every new field needs a server migration, and unknown fields of newer clients would be dropped |

## Consequences

- Good: mobile can join later with its existing rules; the server is small and can be tested with SQL alone; every request is repeatable; offline time is unlimited.
- Cost: the server cannot validate business rules or answer questions about content. A faulty client can write nonsense into its own account; clients validate on read and quarantine.
- Cost: writers of one account queue briefly. Acceptable for one person's devices.
- Cost: clean-ups and cascades must behave the same in every client.
- Limit: whole-value fields (`periods`, `bringList`, `topics`) still have one winner; the journal keeps the other version.
- Limit: a merge can combine fields nobody saw together (`due` and `linkedLesson`); readers tolerate it (DATA_MODEL §5.2).

## Validation plan

| When | Proof | Stop if |
|---|---|---|
| M0 | Rust merge, HLC and stamper pass property tests (commutative, associative, idempotent) and vectors generated from the Swift core; golden databases re-encode byte for byte | any difference from the vectors |
| M0 | two note replicas converge after duplicated, shuffled and interrupted delivery; a late operation imports after a snapshot | compaction rejects late operations → compaction off |
| M0 (T3), M3 (F10) | server numbers start again from an older head; snapshots and operations of all devices survive | an operation is skipped or stays missing on the server |
| M3 | two desktop installations and the simulated mobile client against local Supabase; 500 random seeds with faults | an acknowledged edit is missing without a journal entry |
| M3 | parallel pushes from two devices while a third pulls | a change number is skipped |
| M3 | access tests with two users and `anon` | any foreign row is readable or writable, or a file can be uploaded without reserved space |

The golden files alone do **not** prove the merge (no merge vectors in them, CONFIRMED); the generator is part of the M0 work.

## Owner choices

The numbers in this ADR (clock tolerance, retention) are listed once, in SYNC_CONTRACT §15.
