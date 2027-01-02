# School connections

Status: specification of the order and the boundaries; steps 1 and 2 are built (2027-01-02). Decision of the owner, 2027-01-02: [DECISIONS](../DECISIONS.md). Related: [DATA_MODEL.md](DATA_MODEL.md) §2 (credits), [SECURITY.md](SECURITY.md), [PRIVACY.md](PRIVACY.md).

The Tabula mobile apps (same owner) read timetables, grades, homework, exam dates and credits from calendar links, EduPage, MAIS, AiS2 and UIS. The desktop ports that logic.

**What the phones have proven, and what not:** the logic passes its tests against invented schools. Nobody has yet signed in to a real school with it. Everything behind a sign-in is therefore labelled Beta here too.

Tabula is not connected with any of these systems or their vendors. The app says so once.

## 1. Ported as it is

The mobile specification `docs/specs/SCHOOL_SYNC.md` (with its parts for MAIS and AIS) in the mobile repository is the source of meaning. It is not repeated here. Where this crate and it disagree, the crate is wrong.

- **A fault is fixed in the mobile core first**, the golden file is written again, then the ports follow. Never repair a decoder only here.
- Pure logic only, in `crates/tabula-school` (MIT OR Apache-2.0, depends on `tabula-core` alone): no network, no file, no clock, no time-zone data. Credits and the calendar file reader belong to `tabula-core`, because they need no school.
- Derived IDs are the same bytes as on the phones: `tabula.school.v1|<source>|<scope>|<kind>|<externalID>`. A lesson read on two devices is one record once they sync.
- `SchoolSnapshot`: a part that is absent was not asked for or not allowed and **changes nothing**; an empty list means that there are none. What is stored for the next refresh is `keeping_unread`, never the bare answer.

## 2. Designed for the desktop (not designed yet)

| Part | Fixed already | Step |
|---|---|---|
| Sign-in window | the school's own page in a separate window; Tabula never sees that password; the window gets no command of the app | 4 |
| Credential store | the system's store; never the database, a file, a log, a backup or the interface | 4 |
| Requests and their limits | https only, the exact host, no redirect followed by itself, one at a time, a fixed list of reading requests | 4 |
| Connection file | of this computer only: not synced, not in backups, no secret in it | 4 |
| Refresh | only while the app runs; an automatic refresh is no step of undo; connecting, replacing and deleting are | 3, 4 |
| Screens | drawn and approved by the owner before they are built | 2, 5 and later |

The security table (each requirement, its state, its test) is written with step 4, before the first request exists.

## 3. Not to be built

- A connection to a system whose terms forbid access by other programs, or whose operator allows it only by contract. Ask first; without a yes, a calendar link or file is the way.
- Anything that **writes** to a school system: signing up for an exam or off it, sending, marking as read.
- A password field for a university account, and automatic sign-in to one.
- A server of ours between the student and the school.
- Code of clients under the GPL or without a licence, and anything taken apart from a vendor's app.
- A connector that exists only on the desktop.
- Automated tests against a real school. No page, cookie, name or picture of a real account enters the repository.

## 4. Steps

| # | Delivers | State |
|---|---|---|
| 1 | golden files of the phones; credits in the model, the subject form and the grades; the types of a school's answer | **built 2027-01-02** |
| 2 | calendar file, with exams picked in the preview (§6) | **built 2027-01-02**; the screen awaits the owner |
| 3 | base of syncing: matching of subjects, planner, apply, delete, connect again | |
| 4 | requests, credential store, connection file, refresh, sign-in window, first against a local test server | |
| 5 | MAIS with sign-in (Beta) | |
| 6 | calendar link that refreshes | |
| 7 | MAIS, public timetable | |
| 8 | EduPage without sign-in | |
| 9 | EduPage with sign-in (Beta) | |
| 10 | AiS2 and UIS (Beta) | |
| 11 | finding one's university, privacy texts, help, accessibility | |

## 5. Tests

`crates/tabula-school/tests/golden.rs` reads `tests/fixtures/school/scenarios.json`: every snapshot must come back byte for byte, `keeping_unread` must give what the mobile core gave, and derived IDs must be equal. The plans and databases in the same file are for step 3. `crates/tabula-core/tests/credits.rs` checks totals and averages against `credits.json`. What was left out of these files, and why: [fixtures README](../../tests/fixtures/school/README.md).

## 6. Calendar file (step 2)

Ported from the phones as it is: `crates/tabula-core/src/ics` (reader, repetitions, weekly pattern, single events) and `mutations/import.rs`. The rules are those of the mobile `STUDENT_TOOLS.md` §4 and §4.1. In short:

| | |
|---|---|
| Read | events with a time, daily and weekly repetitions, exceptions, further dates, changed and cancelled dates, time zones by IANA name, Windows name or the place that the file gives |
| Not read | the description (teacher), other repetitions than the first date, events over midnight, all-day events unless they are one day of an exam |
| Lessons | the weekly pattern, A/B weeks, and days without school; the timetable has exactly the lessons of the file, from one year before today to two years after |
| One-time events | what does not repeat in its slot, and whatever names an exam in the languages of the apps. An exam is suggested when its event has at most two dates |
| Where it goes | lessons make a **new timetable**, which becomes the active one. Exams without lessons go into the active timetable; one that is there already is skipped |

**On the desktop.** "Import a calendar file…" is in the "More" menu of the timetable, in the menu of the "New" button of the exams, and on the page that says that there is no timetable. Rust opens the system's dialog and reads the file; the page learns no path. What was read stays in memory until it is imported or another file is chosen. The preview lists the one-time events, each with a tick and, for a ticked one, "Exam" or "Single lesson"; then what to know; then the subjects with their lessons. Importing takes a backup first and is then one edit and one Undo.

**Different from the phones:**

| | Phones | Desktop |
|---|---|---|
| One event | a menu: exam, single lesson, leave out | a tick for "leave out" and a choice for the other two |
| Subject of an exam | the one that its title names | the same, and the student can choose another or none |
| "Choose for all" | yes | not built |
| "Replace" the active timetable, with a backup first | yes | **not built**: add as new, then delete the old one. Waits for the owner |
| Accents in names | as the file writes them | composed (NFC), as on Android |
| The zones "BST" and "SystemV/EST5" | known to the system | unknown, with the notice |

**Bounds**, all of the phones: [SECURITY.md](SECURITY.md) §7.

**Tests:** `crates/tabula-core/tests/ics.rs` against `ics.json`, `ics-fuzz.json` and `ics-exams-fuzz.json`; `commands/tests/calendar_import.rs`; the part "calendar import" of `render-check.mjs`.
