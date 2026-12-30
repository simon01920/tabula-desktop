# tabula-core

Tabula's core. Data: the thirteen record types of the mobile apps, canonical JSON, IDs, clocks, merge and the `.tabulabackup` file. Rules: which lessons take place on a date, now and next, tasks, exams, grades, absences and the reminder planner. Bytes and results are those of the mobile apps (schema version 1).

Pure logic: no clock, random source, time-zone data, file or network inside. Times are passed as milliseconds since 1970, random numbers as bytes, files as byte slices, the time zone as a function.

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
| Many records at once | `database.insert_all(records)`: one pass, and all or nothing |
| Untrusted files on a phone | `Database::open_limited`, `Backup::database_limited`, `Record::decode_limited` with `json::MAX_VALUES_PHONE` |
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

### Schedule and planner

Instants are `i64` milliseconds; `now` is always passed in. Results own their data, except lists of tasks, exams and grades, which borrow from the database.

| Need | Use |
|---|---|
| A time zone | `calendar::Calendar::new(offset, first_weekday)`; then `local(instant)`, `instant(date, time)`, `start_of_day`, `start_of_week` |
| Lessons of a date, with conflicts and warnings | `schedule::Resolver::new(&database, timetable_id, &calendar)`, `resolver.day(date)`; `Resolver::all` for every timetable in use |
| Now and next | `resolver.now_and_next(now)`: state, current and next lesson, milliseconds left |
| Other questions about lessons | `resolver.lessons_between(range)`, `next_school_day(date, days)`, `template_conflicts()`; `schedule::lesson_blocks(lessons)` |
| Task list | `tasks::group_tasks(tasks, &calendar, now, order)`, `task_group`, `completed_tasks` |
| Repeating tasks | `rule.next_date(date)`, `tasks::next_task(&task)`: stamp and insert it only if no task has its ID, live or deleted |
| Tasks, exams and absence of each lesson of a date | `lesson_work::lesson_work(&database, &resolver, &day)`: a map by occurrence ID |
| Badges of a lesson | `lesson_work::lesson_badges(&lesson, work)`: cancelled, absent, exam, tasks, change; where there is room for one, show the first |
| The timetable to show | `database.active_timetable()`: the choice of the settings, else the first; never an archived one |
| "Due next lesson" | `tasks::due_next_lesson(&resolver, &calendar, subject_id, now)`: a fixed date and the link |
| Exams | `exams::exam_list(&database, &calendar, today)`: next, periods, weeks, history; `ExamRow::new` for one countdown |
| Grades | `grades::grade_summary(&database, timetable_id, period, today)`; label the view with the `period` and `range` of the result: without a term today the school year is counted |
| Absences | `absences::absence_summary(&database, timetable_id, &calendar, today)`, `AbsenceSettings::of(&settings)` |
| Reminders | `reminders::plan(&database, &calendar, now, &options)`, then `ReminderDiff::between(old, new)` or `from_pending(ids, new)` |

The crate has no time-zone data. The caller supplies the offset from UTC for an instant **in seconds**, here with the crate `jiff` (test dependency only):

```rust
use jiff::{Timestamp, tz::TimeZone};
use tabula_core::calendar::Calendar;
use tabula_core::schedule::{NowState, Resolver};
use tabula_core::{AppSettings, Database, Weekday};

let zone = TimeZone::get("Europe/Bratislava")?;
let offset = move |seconds| match Timestamp::from_second(seconds) {
    Ok(instant) => zone.to_offset(instant).seconds(),
    Err(_) => 0, // Outside the years that jiff knows.
};
let calendar = Calendar::new(offset, Weekday::Monday);

let database = Database::new(AppSettings::untouched());
for resolver in Resolver::all(&database, &calendar) {
    let now = resolver.now_and_next(1_791_879_600_000);
    assert_ne!(now.state, NowState::InLesson);
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

- Which zone: `settings.time_zone_mode`; for a name that is not known, and for `FollowDevice`, the zone of the device. Which first weekday: `settings.week_start_override`, else that of the locale. Make a new `Calendar` when the system's zone changes, and plan again.
- A clock time that is skipped moves forward by the gap; of a repeated one the first counts.
- A resolver borrows the database. Build it after a change and keep it for all questions until the next one.
- **Archived timetables:** `Resolver::all`, `exam_list` and `plan` leave them out. `group_tasks` and `completed_tasks` do **not**: they show the tasks they are given. Filter first, for Today and the task list:

  ```rust
  # use tabula_core::{AppSettings, Database};
  # let database = Database::new(AppSettings::untouched());
  let archived = database.archived_timetables();
  let is_in_use = |id: Option<_>| id.is_none_or(|id| !archived.contains(&id));
  let tasks = database.tasks.iter().filter(|task| is_in_use(task.timetable_id));
  # assert_eq!(tasks.count(), 0);
  ```

  For "Earlier years" turn it round: pass the tasks of one archived timetable, and its exams to `ExamRow::new`.
- `next_replan` is the latest moment to plan again; also plan after every change of the data.
- Text keys of reminders: `reminder.task.*`, `study`, `exam`, `lesson`, `packTonight`, `followUp.title`, `room`. They are the keys of the mobile translations.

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
- Untrusted JSON is limited to 64 levels and 4.5 million values (`DecodeError::TooDeep`, `TooManyValues`). A hostile file at that limit can need about 1 GB while it is read, which a desktop can bear and a phone cannot: there pass `MAX_VALUES_PHONE`, one million.
- `stamp_record` without `meta` in the new version **revives a deleted record**: a missing `meta` means "not deleted".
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

### Schedule and planner

| Difference | Consequence |
|---|---|
| Archived timetables, a desktop field, are not in `Resolver::all`, their exams and exam periods not in `exam_list`, and their tasks and exams cause no reminders. Their absences are counted over their own school year | Mobile does not know `archivedAt` (DATA_MODEL §3) |
| `active_timetable` skips archived timetables | Mobile does not know them. The choice and the order (`sort_index`, name, ID) are those of mobile |
| `lesson_work` uses a link only if its date is the due date (DATA_MODEL §5.2), as the reminders do. Mobile shows such a task on the linked lesson when that date is on screen, else on its due date | After a merge the due date and the link can lie on different dates. **The same data on the same screen can then look different:** the desktop shows the task on its due date in every view |
| `next_task` does not copy `sourceNote` and unknown keys | Deliberate: mobile knows neither, and both platforms must create the same record. If only the desktop copied the link, it would depend on the device that completes the task. A view that wants it follows the completed task |
| Texts are compared by bytes, see above: titles in sorting, changed fields, things to bring | Only for text that is not in composed form |
| Week cycles longer than 1,000 weeks are not checked to their end in `template_conflicts` | Damaged files only; mobile would not return |
| One type `PlannedReminder` for notifications and alarms. A changed kind of a task also counts as a change of its alarm | The alarm is set again |

## Not here yet

Grid and block layouts of the views, study planner, marking of absences, validation, restoring a backup in "replace" mode, delivery and buttons of reminders, share codes, imports and exports.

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
| `calendar`, `model::time` | DOMAIN_MODEL §4.1, §9 | `Calendar/` | `now-next.json`, own tests for clock changes |
| `schedule` | DOMAIN_MODEL §3.4 to §3.8, §4.3, §9; ASSESSMENT §2.2 | `Schedule/` except the layouts, `Model/ScheduleTypes` | `mobile-golden/*.results.json`, `desktop/` |
| `tasks`, `exams` | DOMAIN_MODEL §3.9; ASSESSMENT §2.2 | `Model/TaskRepetition`; `Tasks/TaskListModel`, `Tasks/NextLessonResolver`, `Exams/ExamListModel` of the UI package | own tests, random comparison |
| `lesson_work`, `Database::active_timetable` | ASSESSMENT §2.2 | `Components/LessonWork`, `Components/TimetableCellPresentation`, `State/ShellState` of the UI package | own tests, `tools/core-compare` |
| `grades`, `absences` | STUDENT_TOOLS §5, ABSENCES of the mobile repository | `Schedule/GradeAverage`, `Schedule/AbsenceCounter`, `Model/Absence` | `mobile-golden/*.results.json` |
| `reminders` | NOTIFICATIONS, STUDENT_TOOLS §2 of the mobile repository | `Reminders/`; `Reminders/ReminderInputBuilder` of the UI package | `mobile-golden/*.plan.json`, `*.plan-quiet.json` |
| `backup` | description in `Sync/BackupArchive` | `Sync/BackupArchive`, size limit of `BackupSupport` | `mobile-golden` |

## Tests

`cargo test -p tabula-core`. `tests/conformance.rs` and `tests/vectors.rs` compare with files produced by the mobile Swift core and need `tests/fixtures/` of this repository; so do `tests/schedule.rs` and `tests/reminders.rs`. Of the results files the sections `week*`, `templateConflicts`, `nowNext`, `absences`, `grades` and `lessonIntervals` are covered; `grid*`, `blocks*`, `studyPlans` and `share` belong to later work.

`tools/core-compare` compares the schedule, planner and reminders with the Swift core on random databases; run it after every change of them. On 2026-12-30 all results were identical (author: 2,500 databases, independent review: 6,000 in 18 time zones). `jiff` and Swift Foundation have different clock changes for Havana and Casablanca, so an app and a phone with time-zone data of different age can be an hour apart there; the tool uses the offsets of Swift.
