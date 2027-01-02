# tabula-school

The school connections of the Tabula mobile apps, ported: what a school system delivers becomes one `SchoolSnapshot`, whatever the system. Specification: `docs/specs/SCHOOL_SYNC.md`. Meaning and behaviour are those of the mobile apps; a fault is fixed there first.

Pure logic on top of `tabula-core`: no network, file, clock or time-zone data.

Licence: MIT OR Apache-2.0. Only permissive dependencies.

| Module | Holds | Mobile source |
|---|---|---|
| `snapshot` | `SchoolSnapshot` and its parts, `keeping_unread`, derived IDs | `SchoolSync/SchoolSnapshot.swift`; the IDs of `SchoolSyncPlanner.swift` |
| `matching` | where the subjects of a school go in the student's own timetable | `SchoolSync/SchoolSubjectMatch.swift` |
| `planner` | an answer, the last one and the data become a plan; the connected timetable | `SchoolSync/SchoolSyncPlanner.swift` |
| `sync` | a plan goes into an edit; another class; deleting what a school brought; connecting again | `SchoolSync/SchoolSyncMutation.swift` of `TimetableUI` |
| `number` | numbers as schools write them | `SchoolSync/SchoolNumber.swift` |

Tests: `tests/golden.rs` against `tests/fixtures/school/scenarios.json`, which the mobile core wrote: every plan and database, clocks included. `TABULA_SCHOOL=<path of school.json>` runs all scenarios of the mobile repository. `tests/sync.rs`: the rules one by one, and random answers.
