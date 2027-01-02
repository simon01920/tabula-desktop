# Test fixtures

All school content is synthetic. Fixtures are compared byte for byte (`.gitattributes`: `-text`).

| Path | Content |
|---|---|
| `mobile-golden/` | golden files copied from the mobile repository (see `docs/PROVENANCE.md`); never edit |
| `school/` | answers of invented schools with what the mobile core makes of them; see its README |
| `merge-vectors/` | clock, stamper, merge and clean-up vectors generated from the mobile core; see its README |
| `desktop/` | desktop-only schedule fixtures with results from the mobile core (below) |
| `notes/` | notes written by the app's editor in random sessions: updates, and what the editor shows. Made and checked by `apps/desktop/tests/interop.test.ts`, read by `crates/tabula-notes/tests/editor.rs` |
| `scenarios.json` | five scripted Today states, and which database holds which case |

## Scenarios

`today.instants` run on `mobile-golden/secondary.database.json` in `Europe/Bratislava`: before school, in lesson, break, after school, holiday. Each gives the instant, the expected mobile state, current and next lesson ID, and the rule (`ScheduleResolver.nowAndNext`). `tools/merge-vectors/generate.sh` checks them against the Swift core. The mobile states do not tell a break from a free period; for a free period use 2026-10-15 10:00 (English is cancelled).

## Which database has which case

| Case | secondary (= secondary-en) | university (= -uk) | elementary | preview |
|---|---|---|---|---|
| A/B weeks | yes | yes | no | no |
| Cancelled lesson | yes | yes | yes | no |
| Changed lesson | room, teacher, time | no | room | no |
| Added lesson | yes | no | no | no |
| Two-period lesson | yes | no | no | no |
| Absence | **no** | yes | no | no |
| Holiday / break | holiday | exam period | no | no |
| Task due next lesson | yes | no | no | yes |
| Overdue task | yes | later than the reference instant | later | no |
| Exam with topics | yes | yes | no | yes |
| Grades | yes | yes | no | no |
| Revision sessions | yes | yes | no | no |

IDs and dates that prove each entry are in `scenarios.json` → `cases`. Every required case exists in some golden database, so no extra fixture was made. No golden database has a day-cycle rotation (see `desktop/`), and the secondary week has no missed lesson (use `university` to render one).

## `desktop/` (schedule resolver)

Written by `tools/merge-vectors/generate.sh` from the mobile core; do not edit.

| File | Content |
|---|---|
| `day-cycle.database.json` | canonical database, two 6-day-cycle timetables built from `secondary`: A pauses the cycle on breaks (labels `D1`…`D6`, anchor Saturday 2026-10-17, index 1), B counts them (no labels, anchor Sunday 2026-10-18, index 4). Global holidays 2026-10-07 and 10-29…30. Overrides on A: `followDay` (10-13, Saturday 10-24), `useBellSchedule` (10-21), cancelled (10-20) and modified (11-03) lesson |
| `day-cycle.results.json`, `day-cycle.keeps-breaks.results.json` | timetables A and B, six weeks from 2026-10-05, in the line format below: sections `scenario`, `weekCurrent`, `weekNext`, `week3`…`week6`, `templateConflicts`, `nowNext`. Before writing them the tool reproduces these sections of all six golden files. Grid, block, absence, grade, study and interval sections are not produced |
| `warnings.database.json`, `warnings.results.json` | one timetable without rotation, three weeks from 2026-10-05, built to produce every warning kind, every conflict kind and a template conflict; also competing overrides on one date, a `followDay` of the wrong kind, an unknown override, a day off of this timetable (10-13) and one of another timetable (10-15) |
| `now-next.json` (`now-next/1`) | `{name, database, timetableID, timeZone, local, epochMillis, expected {state, breakID?, current, next, remainingMillis, untilNextMillis}}`; `database` is relative to `desktop/`; first weekday Monday. Covers the five scripted instants, lesson boundaries, midnight, week A/B, both daylight-saving changes and day cycles |

In `now-next.json` the test input is `epochMillis`. `local` is for reading only: it is cut to whole seconds, so in the "1 ms before" cases it is 999 ms earlier than `epochMillis`.

### Results line format

A results file is a JSON object: section name → array of strings `TAG|column|column…`. Columns are never escaped.

| Value | Written as |
|---|---|
| missing (null) | empty column |
| boolean | `1` or `0` |
| list | items joined with `;` (empty list = empty column) |
| instant | whole milliseconds since 1970 |
| duration | seconds × 1 000 000 000, as an integer |
| date, time | `yyyy-MM-dd`, `HH:mm` |
| ID | uppercase UUID |
| occurrence ID | `lesson:<lesson ID>:<date>` or `override:<override ID>` |
| day key | `w1` (Monday) … `w7`, or cycle day `c1`, `c2`, … |
| kinds, statuses, reasons, states | the name used by the mobile core, e.g. `cancelled`, `overlap`, `beforeFirstLesson` |

| Tag | Columns, in order | Section |
|---|---|---|
| `S` | time zone, now (instant), today (date), first weekday (1 = Monday), timetable ID | `scenario` |
| `D` | date, day key, cycle week, cycle label, is school day, active break ID, cancelling override ID, bell schedule ID, term ID, natural day key, natural cycle week, `followDay` override ID, bell-schedule override ID | weeks |
| `L` | occurrence ID, start time, end time, start instant, end instant, subject name, subject short name, period ID, period label, period number, period span, room, building, teacher, lesson type, notes, bring list, status, applied override IDs | weeks |
| `K` | conflict kind, date, occurrence IDs | weeks |
| `M` | occurrence ID, change reasons | weeks |
| `W` | warning kind, date, occurrence ID, lesson ID, override ID, superseding override ID, period ID, bell schedule ID, subject ID | weeks |
| `Q` | day key, cycle week, lesson IDs (template conflict) | `templateConflicts` |
| `N` | instant, state, current occurrence ID, remaining duration, next occurrence ID, duration until next | `nowNext` |

A week section holds seven days from the start of the week; each day is one `D` line, then its `L`, `K`, `M` and `W` lines. Line order is significant.
