# tabula-core

Tabula's data core: the thirteen record types of the mobile apps, canonical JSON, IDs, clocks, merge and the `.tabulabackup` file. Bytes are compatible with the mobile apps (schema version 1).

Pure logic: no clock, random source, file or network inside. Times are passed as milliseconds since 1970, random numbers as bytes, files as byte slices.

Licence: MIT OR Apache-2.0. Only permissive dependencies, no workspace crate, nothing copied from other projects.

## Interface

| Need | Use |
|---|---|
| One record from and to its sync payload | `TaskItem::decode(bytes)`, `task.encode()` (trait `Record`, for every record type) |
| A whole database | `Database::open(bytes)` (refuses other schema versions), `encode()`, `new(settings)` |
| First settings of a device | `AppSettings::untouched()` |
| A clock | `HybridLogicalClock::new(node, last)`, `tick(now_ms)`, `receive(remote, now_ms)`; store `node()` and `last()` |
| Create or edit a record | `sync::stamp(old, new, clock, now_ms)`; `sync::delete`, `sync::restore` |
| Merge | `sync::merge_entities(a, b)`, `sync::merge_databases(a, b)` |
| All records of a database, for a store with one row each | `database.records()` gives (root key, JSON object) for every type, also unknown ones; `database.insert(root_key, record)` puts one back; `EntityType::from_root_key` |
| Create, edit or merge a record type this crate does not know (`page`, …) | `sync::stamp_record(old, new, child_collections, clock, now_ms)`, `sync::merge_records(a, b, child_collections)` on JSON objects |
| After a merge | `clock.receive(remote.latest_timestamp(), now_ms)`, then `sync::clean_up_after_merge(db, today, clock, now_ms)` |
| Backup | `Backup::new(db, created_at)?.to_bytes()`; `Backup::read(bytes)`, then `manifest()` and `database()` |
| IDs | `Id<T>`, `Uuid::from_random(bytes)`, `derived_uuid(name)`, `next_task_id`, `next_subtask_id`, `absence_id`, `study_session_id`, `lesson_occurrence_id`, `added_lesson_occurrence_id` |
| JSON | `Json::parse`, `to_canonical`; every type has `to_json` and `from_json` (trait `JsonCodec`) |

```rust
use tabula_core::sync::{HybridLogicalClock, stamp};
use tabula_core::{AppSettings, Database, HourCycle, Hlc};

let mut clock = HybridLogicalClock::new(0xA11CE, Hlc::ZERO);
let mut database = Database::new(AppSettings::untouched());

let edited = AppSettings { hour_cycle: HourCycle::H24, ..database.settings.clone() };
database.settings = stamp(Some(&database.settings), &edited, &mut clock, 1_799_676_300_000)?;

assert_eq!(Database::open(database.encode().as_bytes())?, database);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Rules for callers

- **Every local change goes through `stamp`, `delete` or `restore`.** Never write `meta` by hand. No change gives the old record back and does not move the clock.
- Skip tombstones (`is_deleted()`) when reading, for records and for subtasks and attachments.
- Start the clock from the greater of the stored `last` and `database.latest_timestamp()`.
- Unknown keys are in `extra` of the database, of each record and of each child, and are written back. **`extra` is for keys nobody here writes.** `stamp` keeps a key that is missing from an edited record's `extra`, so it cannot remove an unknown key. A field that the desktop sets and clears must be a typed field. The five reserved ones are: `archived_at`, `school_year`, `school` (timetable), `continues_subject_id` (subject), `source_note` (task). `stamp_record` is different: there a missing key is a removal.
- Repair clocks that lie in the future (SYNC_CONTRACT §4.3) **before** `receive` and before a merge of an imported file. A timestamp at the end of the range stops the local clock.
- `merge_databases` refuses different schema versions. The mobile core would label the result with the higher one; there the repository migrates first.
- `today` of the clean-up is the date in the time zone of the settings. Run it only after a complete pull.
- `OpenError::Newer` means: written by a newer app. Do not overwrite.
- Check the size of a backup file against `MAX_BACKUP_BYTES` before loading it. `Backup::new` refuses what `Backup::read` or `Backup::database` would refuse.
- Untrusted JSON is limited to 64 levels and 4.5 million values (`DecodeError::TooDeep`, `TooManyValues`). Reading needs a small multiple of the file size (`tests/memory.rs`).
- Decoding checks shape, not meaning: a lesson may refer to a missing subject, and an exam may end before it starts.

The merge rules and their invariants are at the top of `src/sync/merge.rs`.

## Known differences from the mobile core

| Difference | Consequence |
|---|---|
| **Text is compared by bytes.** Swift treats "é" as one code point and as "e" plus an accent as equal | Changing only the form is an edit here and none on mobile. If a phone changes the form together with another field, it stores the new form under the old clock; a phone and a desktop then resolve the tie differently and could overwrite each other without end. **Before a mobile client uses the desktop server, it must compare bytes.** Two keys of a map that differ only in form stay two here; mobile keeps one. Input fields may normalise to the composed form, this crate never does |
| Numbers in unknown fields keep their text (`1.50`, `1E+5`, digits above 2^53). Mobile rewrites them | Nothing is rounded. Known fields hold integers only and accept `5.0` as mobile does |
| `stamp` stamps a changed unknown key. The mobile stamper never sees unknown keys | An edit of one syncs |
| Copies of one record ID in a file keep their own unknown keys. Mobile gives every copy those of the last one | Damaged files only |
| `latest_timestamp` includes record arrays of unknown types | The clock is never behind pages or cards |
| A single record may nest 62 levels, not 64 | Every accepted record fits into a database |
| Trailing commas and more than 4.5 million values are refused | No app writes either |
| System times after the year 9999 are clamped at another value | None |

## Not here yet

Schedule resolver, date and weekday arithmetic, reminders, date of the next repetition, validation, restoring a backup in "replace" mode, share codes, imports and exports.

## Provenance

Written for this repository from the owner's specification and the observed behaviour of the owner's own mobile core (`TimetableCore`, revision `5cc0ace`). No code was copied, from there or from any other project. Author: Claude Opus 5.6, 2026-12-30.

| Module | Specification | Swift area with the same behaviour | Checked against |
|---|---|---|---|
| `json` | DOMAIN_MODEL §1, §7 | `Support/TabulaJSON`, `Support/JSONValue`; the indented form also from the owner's Kotlin port | `mobile-golden` |
| `model` (records, values, vocabularies, database) | DOMAIN_MODEL §2 to §5, C, D; DATA_MODEL §2 for the five desktop fields | `Model/`, `Calendar/LocalDate`, `LocalTime`, `Weekday`, `Theme/ColorValue` | `mobile-golden` |
| `model::id` | DOMAIN_MODEL §3.9, §8, C.1, D.2 | `Model/EntityID`, `TaskRepetition`, `Absence`, `ScheduleTypes`, `Study/StudyPlanner` | `derived-ids.json`, DATA_MODEL §3.2 |
| `sync::clock`, `model::meta` | DOMAIN_MODEL §2.2 | `Model/HLCTimestamp`, `Sync/HybridLogicalClock` | `clock.json` |
| `sync::stamp` | DOMAIN_MODEL §2.2 | `Sync/MutationStamper` | `stamper.json` |
| `sync::merge` | DOMAIN_MODEL §2.2, §7.3; SYNC_CONTRACT §4 | `Sync/SyncMerge`, `SyncRecord` | `record-merge*.json`, `duplicates.json`, `database-merge.json` |
| `sync::cleanup` | DATA_MODEL §3.8 | `Schedule/AbsenceCounter`, `GradeAverage`; `StudySessions` in the UI package | `cleanup.json`; the study sessions by own tests only |
| `backup` | description in `Sync/BackupArchive` | `Sync/BackupArchive`, size limit of `BackupSupport` | `mobile-golden` |

## Tests

`cargo test -p tabula-core`. `tests/conformance.rs` and `tests/vectors.rs` compare with files produced by the mobile Swift core and need `tests/fixtures/` of this repository.
