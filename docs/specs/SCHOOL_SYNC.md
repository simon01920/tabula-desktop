# School connections

Status: specification of the order and the boundaries; steps 1 to 3 are built (2027-01-02). Decision of the owner, 2027-01-02: [DECISIONS](../DECISIONS.md). Related: [DATA_MODEL.md](DATA_MODEL.md) §2 (credits), [SECURITY.md](SECURITY.md), [PRIVACY.md](PRIVACY.md).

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
| 3 | base of syncing: matching of subjects, planner, apply, delete, connect again (§7) | **built 2027-01-02**; nothing in the app calls it yet |
| 4 | requests, credential store, connection file, refresh, sign-in window, first against a local test server | |
| 5 | MAIS with sign-in (Beta) | |
| 6 | calendar link that refreshes | |
| 7 | MAIS, public timetable | |
| 8 | EduPage without sign-in | |
| 9 | EduPage with sign-in (Beta) | |
| 10 | AiS2 and UIS (Beta) | |
| 11 | finding one's university, privacy texts, help, accessibility | |

## 5. Tests

`crates/tabula-school/tests/golden.rs` reads `tests/fixtures/school/scenarios.json`: every snapshot must come back byte for byte, `keeping_unread` must give what the mobile core gave, and every plan, refusal and database must be equal too, clocks included. `crates/tabula-core/tests/credits.rs` checks totals and averages against `credits.json`. What was left out of these files, and why: [fixtures README](../../tests/fixtures/school/README.md).

## 6. Calendar file (step 2)

Ported from the phones as it is: `crates/tabula-core/src/ics` (reader, repetitions, weekly pattern, single events) and `mutations/import.rs`. The rules are those of the mobile `STUDENT_TOOLS.md` §4 and §4.1. In short:

| | |
|---|---|
| Read | events with a time, daily and weekly repetitions, exceptions, further dates, changed and cancelled dates, time zones by IANA name, Windows name or the place that the file gives |
| Not read | the description (teacher), other repetitions than the first date, events over midnight, all-day events unless they are one day of an exam |
| Lessons | the weekly pattern, A/B weeks, and days without school; the timetable has exactly the lessons of the file, from one year before today to two years after |
| One-time events | what does not repeat in its slot, and whatever names an exam in the languages of the apps. An exam is suggested when its event has at most two dates |
| Where it goes | lessons make a **new timetable**, which becomes the active one. Exams without lessons go into the active timetable; one that is there already is skipped |

**On the desktop.** "Import a calendar file…" is in the "More" menu of the timetable, in the menu of the "New" button of the exams, and on the page that says that there is no timetable. Rust opens the system's dialog and reads the file; the page learns no path. What was read stays in memory until it is imported or another file is chosen. The preview lists the one-time events, each with a tick and, for a ticked one, "Exam" or "Single lesson"; then what to know; then the subjects with their lessons. It says that the new timetable becomes the active one and that the earlier one is kept. Importing takes a backup first and is then one edit and one Undo.

**Different from the phones:**

| | Phones | Desktop |
|---|---|---|
| One event | a menu: exam, single lesson, leave out | a tick for "leave out" and a choice for the other two |
| Subject of an exam | the one that its title names | the same, and the student can choose another or none |
| "Choose for all" | yes | not built |
| "Replace" the active timetable, with a backup first | yes | **not built**, waits for the owner. The file is added as a new timetable, which becomes the active one. The earlier one stays and can be made active again under "Timetables…" in the "More" menu of the timetable. No view can delete a timetable yet, so a second import of the same term leaves both |
| Accents in names | as the file writes them | composed (NFC), as on Android |
| The zones "BST" and "SystemV/EST5" | known to the system | unknown, with the notice |

**Bounds**, all of the phones: [SECURITY.md](SECURITY.md) §7.

**Tests:** `crates/tabula-core/tests/ics.rs` against `ics.json`, `ics-fuzz.json` and `ics-exams-fuzz.json`; `commands/tests/calendar_import.rs`; the part "calendar import" of `render-check.mjs`.

## 7. The base of syncing (step 3)

Ported from the phones as it is: `matching`, `planner` and `sync` in `crates/tabula-school`. The rules are those of the mobile `SCHOOL_SYNC.md` §2 and §5. In short, an answer is merged with the last answer of this device and the data:

| | |
|---|---|
| A field | is written when the school changed it since the last answer. Otherwise what the student edited stays |
| A new item | is made under its derived ID |
| An item that left the school | is deleted, if its part and its day were read. A task, exam or grade that the student touched stays. A lesson that took place already ends yesterday, with its notes |
| An item that the student deleted | stays deleted until the school removes it and brings it back |
| The days before today | never change |
| A change of one day | of the student wins over the one of the school, while it exists |
| A subject | is deleted when nothing uses it any more |
| Without a last answer | a live timetable gets only what is missing; a deleted or missing one gets everything |
| An answer that lost much | (half of the lessons, grades, tasks or exams) is refused until the student confirms it |
| The student's own timetable | takes grades, tasks and exams only, onto the subject of the same code or name. The timetable is never written, and of the student's subjects only the credits |

**What came from a school is known by its derived ID** (UUID version 8). No stored field says it, so nothing in the stored formats changed. The IDs of the student's own lessons and day changes must therefore be random (version 4); those of an import are, since this step.

**Deleting a connection with its data** takes out everything that the school ever brought. What stays: tasks, exams and grades that the student touched, absences, own lessons, and the past of a lesson with a note, things to bring or an own change. Connecting again brings the rest back once.

**On the desktop.** `AppState::sync_school` runs all of it through `AppState::change`. The plan is made inside the change, from the newest records, so an edit that the student makes while the school answers counts. With a label (connect, delete, choice of a subject) it is a step of undo. **An automatic refresh has no label:** it is stored like any edit, but the undo journal stays as it is, so Ctrl+Z takes back the student's last own step and what the school brought since stays. An archived timetable refuses a refresh; the one who refreshes has to leave it out. Before the first sync into data that exists already, and before a timetable is replaced, the caller takes the backup (`back_up_before_import`).

**Of the phones and kept:** a plan for the same answer may still name a dated lesson that has ended and count it as removed. Storing it changes nothing, so a message to the student must not use that count alone.

**Tests:** `crates/tabula-school/tests/golden.rs` (39 scenarios; all 161 with `TABULA_SCHOOL`) and `tests/sync.rs` (each rule, and random answers: the same answer twice, the past, two devices); `commands/tests/school.rs` (undo); `crates/tabula-store/tests/journal.rs`.
