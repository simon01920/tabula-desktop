# tabula-school

The school connections of the Tabula mobile apps, ported: what a school system delivers becomes one `SchoolSnapshot`, whatever the system. Specification: `docs/specs/SCHOOL_SYNC.md`. Meaning and behaviour are those of the mobile apps; a fault is fixed there first.

Pure logic on top of `tabula-core`: no network, file, clock or time-zone data.

Licence: MIT OR Apache-2.0. Only permissive dependencies.

| Module | Holds | Mobile source |
|---|---|---|
| `snapshot` | `SchoolSnapshot` and its parts, `keeping_unread`, derived IDs | `SchoolSync/SchoolSnapshot.swift`; the IDs of `SchoolSyncPlanner.swift` |
| `number` | numbers as schools write them | `SchoolSync/SchoolNumber.swift` |

Tests: `tests/golden.rs` against `tests/fixtures/school/scenarios.json`, which the mobile core wrote.
