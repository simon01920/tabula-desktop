# Assessment of the Tabula mobile apps and desktop parity checklist

**Status: planning (P0/P1). Nothing in Tabula Desktop is implemented.** Living document: update a row when its evidence, milestone or status changes. Every desktop behaviour here is a proposal until the P1 package is approved.

Contents: [1 How to read](#1-how-to-read-this-document) · [2 Product map](#2-product-map) · [3 Findings](#3-findings-that-shape-the-desktop) · [4 Parity matrix](#4-parity-matrix) · [5 Gaps](#5-gaps-and-assumptions)

## 1. How to read this document

| Label | Meaning |
|---|---|
| CONFIRMED | Read in mobile source code or a mobile spec. **Everything unlabelled in section 2 is CONFIRMED.** It means "the code says so", not "seen working" |
| ASSUMED | Inferred; not checked |
| NOT FOUND | Searched for and absent |

Paths are relative to the mobile repository (`tabula-app-ios`), read at commit `5cc0ace` on branch `android-port`. iOS is the reference; Android is used to confirm.

**Not inspected**

| Item | Limit |
|---|---|
| Running apps | Nothing was built or run. No check on a real phone, watch, tablet or emulator |
| Tests | Files and test names read; not re-run. Reported by the mobile project: 758 core and 809 UI tests, 0 failed (`docs/gates/STUDENT-TOOLS.md`) |
| Online services | Share service and holiday sources were not contacted |
| Code read only in part | Data validation, photo parser, share codec (spec used), most editor drafts, watch and widget snapshots. Many view files: header comment only |
| Swift against Kotlin | Differences come from `android/docs/PORTING.md`, not from a comparison |

**Screenshots viewed** (as reduced contact sheets): Today states (before school, in lesson, break, after school, holiday), grid, week, day, tiles, lesson detail, grid legend, tasks, exams, revision plan, grades, absences, onboarding, settings, colours, grid layout, subject editor, import review, widget galleries, Live Activity, and Android overview sheets; light and dark, mostly English. Classes with no image viewed are in section 5.

## 2. Product map

### 2.1 Screens and flows

Five tabs: Today, Timetable, Tasks, Exams, Settings (`App/Sources/Routing/AppRoute.swift`).

| Area | Screens | What the student does | Evidence |
|---|---|---|---|
| Start | Launch, store problem, onboarding (school type, how to start, week, times) | Set up, import, or "Just look around" with sample data | `App/Sources/AppShell/AppRootView.swift`, `App/Sources/Onboarding/OnboardingRootView.swift` |
| Today | Hero card, due today, rest of day, next exam within 14 days | See now and next; tick homework | `App/Sources/Today/TodayRootView.swift` |
| Timetable | Grid (2 orientations), Week, Day, Tiles, lesson detail | Change week, switch timetable, open a lesson, fill a free cell | `App/Sources/Timetable/TimetableRootView.swift` |
| Editors | Quick add, lesson, day change, subject(s), timetable(s), bell schedule, terms and holidays, find holidays | Build and change the schedule | `App/Sources/Editors/EditorRoutes.swift` |
| Tasks | Grouped list, quick entry, detail, editor, attachments, voice recorder | Record, finish, reopen, undo | `App/Sources/Tasks/TasksRootView.swift` |
| Exams | Upcoming, History, detail, editor, Plan Revision, Grades | Count down, plan revision, record grades | `App/Sources/Exams/ExamsRootView.swift` |
| Import and share | Capture, processing, review, preview; share sheet, import shared; export | Move a timetable in or out | `App/Sources/Import/PhotoImportView.swift`, `App/Sources/Sharing/ShareTimetableSheet.swift`, `App/Sources/Timetable/Export/ExportSheet.swift` |
| Settings | Timetable, Notifications, General, iCloud, Pro marker, Backup, About; Absences | Configure | `App/Sources/Settings/SettingsRootView.swift` |

**Create, edit, finish, delete**

| Record | Create | Edit | Finish or other | Delete |
|---|---|---|---|---|
| Timetable | Onboarding, add, duplicate, import | Timetable settings | Set active, reorder, reset | Confirmation names the losses; the last one cannot be deleted |
| Subject | Quick add, subjects list | Subject editor | Reorder | Confirmation names the losses |
| Lesson | Free cell, or Add Lesson | Lesson editor | One-day change; mark absent | In the editor |
| Day change | Lesson detail, view menu | NOT FOUND as an edit; undo and add again (ASSUMED) | – | Undo in the list |
| Task | "+", from a lesson, system button | Task editor | Tick, undo, reopen, repeat | Swipe, detail, editor |
| Exam | "+" | Exam editor | Mark done, reopen, plan revision | In the editor |
| Grade | "+", or from a finished exam | Grade editor | – | Swipe, editor |
| Absence | Switch on the lesson, Add Missed Lesson | – | – | Remove, or switch off |
| Term, holiday | Terms editor; Find Holidays | Same | – | Swipe; a term used by lessons is locked |
| Reminder rule | Preset from school type | Rule page; per-item override | On / off | Switched off, not deleted |

Editors use Cancel and Save, ask before discarding, and keep Save disabled until valid (`App/Sources/Editors/EditorSupport.swift`).

### 2.2 Business rules

**School types** (`Packages/TimetableCore/Sources/TimetableCore/Presets/ProfilePreset.swift:81-157`). All start Monday to Friday.

| | Elementary | Secondary | University | Other |
|---|---|---|---|---|
| Lesson times | 6 × 45 min from 08:00 | 8 × 45 min from 08:00 | Free times, 90 min | No suggestion |
| Opening view | Tiles | Grid | Week blocks | Grid |
| Wording | Lesson | Lesson | Class / lecture | Lesson |
| Reminders on | Homework 1 day before 17:00, again next morning 07:00; pack bag evening before 19:00; exam 1 day 17:00 | Homework 1 day 17:00 (+07:00); exam 3 and 1 days 17:00 | Assignment 3 and 1 days 18:00 (+120 min); homework 1 day 18:00; exam 7, 3, 1 days 18:00 | Homework and exam 1 day 18:00 |

**Rotation** (`Packages/TimetableCore/Sources/TimetableCore/Schedule/RotationResolver.swift`, `Packages/TimetableCore/Sources/TimetableCore/Schedule/WeekParity.swift`)

| Kind | Rule |
|---|---|
| None | The weekday decides |
| Week cycle, 2–6 weeks | Anchored to ISO week number or to a chosen reference week |
| Day cycle, 2–10 days | Counts school days only; can skip holidays |
| Offset | Shifts which ISO week is week 1 of the cycle; editable, like the policy |
| Week boundary | Stored on the timetable (`rotationWeekStart`), never taken from the device |
| ISO, "strict" (default) | Follows the week number, so week 53 and week 1 have the same letter |
| ISO, "continuous" | Strict alternation counted from the week with 1 September |

**Resolving one date. The order is fixed** (`Packages/TimetableCore/Sources/TimetableCore/Schedule/ScheduleResolver.swift:10-38`)

1. Work out the cycle week or day.
2. Take the day's timetable day, if it is a school day and no holiday covers it.
3. "Use another day's timetable" replaces it (this can also turn a holiday into a school day).
4. Pick the bell schedule of the real weekday, unless a shortened-day change names another.
5. Take lessons that match the day, the cycle week and their validity (always, terms, date range).
6. "No school" cancels them all.
7. Apply cancel and change per lesson, then add extra lessons.

- When two changes clash, the later one wins. "Later" is the record's sync timestamp, then its ID (`Packages/TimetableCore/Sources/TimetableCore/Schedule/ScheduleResolver.swift:416-419`).
- An extra lesson survives "no school". Cancelled lessons stay visible as cancelled.
- A move changes the time on the **same date** only. Substitution = a changed subject or teacher.

**Now and next** (`Packages/TimetableCore/Sources/TimetableCore/Model/ScheduleTypes.swift:265-306`, `Packages/TimetableUI/Sources/TimetableUI/Components/TodayHero.swift`)

| Today shows | Stored state | Note |
|---|---|---|
| Before school | `beforeFirstLesson` | First lesson, countdown, bring list |
| In lesson | `inLesson` | NOW, end time, minutes left, next lesson |
| Break | `betweenLessons` | A break and a free period are not told apart |
| After school | `afterLastLesson` | "Done for today", next lesson |
| Day off | `noLessonsToday`, `inBreak` | Holiday name and next lesson |

A lesson has ended at its end minute. With overlaps, the latest started lesson is current. The search for the next lesson covers 31 days.

**Tasks**

| Rule | Detail | Evidence |
|---|---|---|
| Groups | Overdue, Today, Tomorrow, This week, Later, No date | `Packages/TimetableUI/Sources/TimetableUI/Tasks/TaskListModel.swift:91-124` |
| Overdue | Due date before today, or a due time already past. Date only = due all day | same |
| Due next lesson | Finds the subject's next non-cancelled lesson within 120 days. Stores **a fixed date** plus a link to that lesson. No later recalculation (NOT FOUND) | `Packages/TimetableUI/Sources/TimetableUI/Tasks/NextLessonResolver.swift:32-50` |
| Quick entry defaults | With a subject: homework, due next lesson. Without: to-do, due tomorrow | `Packages/TimetableUI/Sources/TimetableUI/Tasks/TaskQuickEntry.swift` |
| Repeats | Daily, weekly (weekdays), monthly; interval; end date. Finishing one creates the next exactly once. Monthly skips months without that day | `Packages/TimetableCore/Sources/TimetableCore/Model/TaskRepetition.swift:6-64`, `Packages/TimetableUI/Sources/TimetableUI/State/CompletionMutations.swift` |
| Undo of a repeat | The next occurrence stays (mobile decision P10-1) | `docs/gates/PHASE-10.md:129` |
| Undo or restore of a deleted record that already had an error (for example a lesson whose period another device removed) | Mobile refuses it. The desktop restores the record and shows the old error as a warning, so a deletion can always be undone (known difference) | [reviews/2026-12-30-p1-p2-editing-core.md](reviews/2026-12-30-p1-p2-editing-core.md) |
| Parts of a task | The desktop refuses more than 1,000 subtasks or attachments on one task; tasks already above that stay editable (desktop limit; mobile has none) | same |

**Exams, revision, grades, absences**

| Rule | Detail | Evidence |
|---|---|---|
| Countdown | Whole calendar days. Today, tomorrow, 2–3 soon, 4–7 this week, later, past | `Packages/TimetableUI/Sources/TimetableUI/Exams/ExamListModel.swift:5-57` |
| Exam periods | Stored periods; else, for university with two or more upcoming exams, one derived period. Other exams are grouped by week | `Packages/TimetableUI/Sources/TimetableUI/Exams/ExamListModel.swift:9-12` |
| Topics | Plain text list; no "done" per topic | `Packages/TimetableCore/Sources/TimetableCore/Model/Exam.swift` |
| Revision plan | 1–20 sessions of 25, 45, 60 or 90 min in free periods, after school (from 15:00) or on days off; ends by 20:00; at most 2 a day. Sessions are ordinary tasks linked to the exam | `Packages/TimetableCore/Sources/TimetableCore/Study/StudyPlanner.swift:127-187` |
| Plan upkeep | Exam moved earlier drops later sessions. Finishing it on or after its day drops open ones. Re-planning keeps the student's own additions | `Packages/TimetableUI/Sources/TimetableUI/State/ExamMutations.swift:7-96` |
| Grades | Numbers only. Weighted mean per subject, rounded half up to 2 decimals; overall = mean of the unrounded subject means. View: this term, school year, all | `Packages/TimetableCore/Sources/TimetableCore/Schedule/GradeAverage.swift:31-94` |
| Absences | A record means "missed"; no record does not mean "attended". Only started, non-cancelled, recurring lessons can be marked | `Packages/TimetableCore/Sources/TimetableCore/Schedule/AbsenceCounter.swift:183-223` |
| Allowance order | Subject and type → type not tracked → type default → app default → not set | `Packages/TimetableCore/Sources/TimetableCore/Model/Absence.swift:234-242` |
| Conflicts | Overlap, period missing from the schedule, too many periods, missing subject, bad time range. **Warn, never block.** One timetable at a time | `Packages/TimetableCore/Sources/TimetableCore/Schedule/ConflictDetector.swift:26-108` |

### 2.3 Settings

"Synced" means part of the shared `AppSettings` record (`Packages/TimetableCore/Sources/TimetableCore/Model/AppSettings.swift`).

| Setting | Values | Default | Stored |
|---|---|---|---|
| School type | Elementary, secondary, university, other | Chosen at onboarding | Synced |
| Active timetable | One timetable | First | Synced |
| Week starts on | System, Monday, Sunday, Saturday | System | Synced |
| Time format | System, 12 h, 24 h | System | Synced |
| Time zone | Follow device, fixed zone | Follow | Synced |
| Appearance | Auto, light, dark | Auto | Synced field, **no screen**; mobile always follows the system |
| Colour palette | Classic, Ocean, Sunset, Pastel; "Apply to All Subjects" with undo | Classic | Synced |
| Grid layout | Days in rows, periods in rows | Days in rows | Synced |
| Quiet hours | Off, or start–end | Off; 22:00–07:00 offered | Synced |
| Quiet during lessons | On, off | Off | Synced |
| Time Sensitive | On, off; lead limit | On, 60 min | Synced |
| Loud alarms | Allow; allow presets | Off, off | Synced |
| Reminder rules (6 kinds) | On, times, tier, follow-up, quiet hours | From school type | Synced records |
| Absences | On; per course or overall; allowances; types; period | University: on, per course, 2, current term. Elementary, secondary: off, overall, school year. Other: off, per course, current term | Synced |
| iCloud sync | On, off | On | Synced field; the device keeps its own value on restore |
| Language | System per-app language | Device | System |
| Live Activities | Current lesson, exam day, auto start | On, on, off | Device |
| Silence this phone (Android) | On, off | Off | Device |
| Per timetable | Name, emoji, school days, rotation, time structure, shown fields, view, density, palette | From school type | Timetable record |

### 2.4 Records, identifiers and relationships

| Record | Belongs to | Main content |
|---|---|---|
| Settings | – | One fixed record |
| Timetable | – | Days, rotation, time structure, display options, order |
| Subject | Timetable | Name, short name, colour, emoji or symbol, default room, building, teacher, allowances |
| Bell schedule | Timetable | List of periods (lesson, break, lunch) |
| Lesson | Timetable, subject | Day, cycle weeks, period or time, validity, room, teacher, type, notes, bring list |
| Term | Timetable | Name, date range |
| Holiday (`CalendarBreak`) | Timetable, or all timetables | Name, date range, kind |
| Day change (`ScheduleOverride`) | Timetable | One date, one of six changes |
| Task | Optional subject, timetable, lesson, exam | Due, priority, notes, repeat, subtasks, attachments, reminder override |
| Exam | Optional timetable, subject | Kind (7), date, times, room, topics, notes |
| Grade | Timetable, subject, optional exam | Value and weight in hundredths, date |
| Absence | Timetable, lesson + date | Snapshot of subject and type |
| Reminder rule | None: applies to all timetables | Target, times, follow-up, tier |

Thirteen record types (`Packages/TimetableCore/Sources/TimetableCore/Model/SyncEntity.swift:56-59`). School year: NOT FOUND as a record.

| Identifier | Form | Evidence |
|---|---|---|
| Normal record | Random UUID, written in upper case; lower case accepted | `Packages/TimetableCore/Sources/TimetableCore/Model/EntityID.swift:36-52` |
| Next repeat of a task, and its subtasks | Derived from SHA-256 of a frozen name | `Packages/TimetableCore/Sources/TimetableCore/Model/TaskRepetition.swift:67-120` |
| Absence | Derived from lesson + date | `Packages/TimetableCore/Sources/TimetableCore/Model/Absence.swift:45-49` |
| Revision session | Derived from exam + date + time | `Packages/TimetableCore/Sources/TimetableCore/Study/StudyPlanner.swift:43-50` |
| Lesson on a date (occurrence) | `lesson:<UUID>:<yyyy-MM-dd>` or `override:<UUID>`; frozen format | `Packages/TimetableCore/Sources/TimetableCore/Model/ScheduleTypes.swift:7-30` |
| Settings | One fixed UUID | `Packages/TimetableCore/Sources/TimetableCore/Model/AppSettings.swift:9-10` |

Derived IDs let two offline devices create the same record without a duplicate. The desktop must produce the same bytes.

**What a delete takes with it**

| Delete | Also deleted | Kept, link removed | Evidence |
|---|---|---|---|
| Timetable | Lessons, subjects, bell schedules, terms, own holidays, day changes, absences, grades | Tasks, exams | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift:100-135` |
| Reset timetable | Lessons and their changes. Day-level changes stay | Tasks | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift:137-142` |
| Subject | Its lessons, their changes, grades | Tasks, exams. Absences stay as they are | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift:406-422` |
| Lesson | Its cancel and change records | Tasks keep their due date; absences stay | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift:473-490` |
| Exam | Open revision sessions | Finished sessions, grades | `Packages/TimetableUI/Sources/TimetableUI/State/ExamMutations.swift:77-96` |
| Term | – | Refused while lessons use it | `Packages/TimetableUI/Sources/TimetableUI/Editors/TermsDraft.swift:55-59` |
| Bell schedule variant | – | Editor refuses while a day change uses it | `App/Sources/Editors/BellScheduleEditor.swift`, `Packages/TimetableUI/Sources/TimetableUI/Editors/BellSetDraft.swift:303` |

After a sync merge, three clean-ups run again: absences of deleted timetables, grades of deleted timetables or subjects, open sessions of deleted or finished exams (`Packages/TimetableUI/Sources/TimetableUI/State/DatabaseMutation.swift:140-161`).

### 2.5 Storage and sync as built

| Topic | Fact | Evidence |
|---|---|---|
| Storage | **One JSON document** holds everything, with a last-good copy, atomic writes and a read-only mode for newer versions | `Packages/TimetableCore/Sources/TimetableCore/Sync/FileRepository.swift:52-72` |
| Schema | Version 1, no migrations yet. Unknown keys are kept and written back | `Packages/TimetableCore/Sources/TimetableCore/TimetableCoreInfo.swift:8`, `docs/specs/DOMAIN_MODEL.md:676` |
| Time stamps | Hybrid logical clock (real time + counter + device), one per field | `Packages/TimetableCore/Sources/TimetableCore/Model/HLCTimestamp.swift:8-27` |
| Merge | Per field, the newest write wins. Subtasks and attachments merge item by item; other lists merge as a whole | `Packages/TimetableCore/Sources/TimetableCore/Sync/SyncMerge.swift:3-34` |
| Deletes | Kept as tombstones. A later edit brings a record back. Clean-up of old tombstones: NOT FOUND | `Packages/TimetableCore/Sources/TimetableCore/Model/SyncEntity.swift` |
| iCloud (iOS) | CloudKit, private database, one entry per record. **Off**: not compiled in without the paid Apple account; never run on a device | `Packages/TimetableCore/Sources/TimetableCore/Sync/CloudSync.swift`, `docs/RISKS.md:108` |
| Google Drive (Android) | Hidden app folder, one file per device. **Off**: no OAuth client | `android/docs/GOOGLE_DRIVE_SETUP.md:3` |
| iOS ↔ Android | The two clouds never meet. A backup file or a share is the only bridge | `android/docs/PORTING.md` |
| Attachments | File contents are **not synced and not in backups**; only names and types are | `docs/RISKS.md:67` |

### 2.6 File formats

| Format | Direction | Content | Evidence |
|---|---|---|---|
| `.tabulabackup` | In and out | Header line, JSON header with count and SHA-256, then the whole database as JSON. Complete except attachment files. Up to 64 MB. Unencrypted. Merge (default) or Replace | `Packages/TimetableCore/Sources/TimetableCore/Sync/BackupArchive.swift:3-91` |
| Share link / QR | In and out | One timetable, compressed inside the link (up to 2048 bytes). No IDs. Leaves out day changes, reminders, settings, absences, grades, attachments, finished items | `docs/specs/SHARE_FORMAT.md` |
| Share code | In and out | 8 characters, kept 30 days on a small service. Service reported **not deployed** | `worker/src/index.ts`, `docs/gates/ANDROID-PORT.md:33` |
| `.ics` | In and out | In: file or link, becomes one timetable, one-time copy. Out: one event per lesson | `Packages/TimetableCore/Sources/TimetableCore/Import/ICSImport.swift`, `Packages/TimetableCore/Sources/TimetableCore/Export/ICSExport.swift` |
| CSV, XLSX | Out | Lesson list; CSV formulas made harmless | `Packages/TimetableCore/Sources/TimetableCore/Export/CSVExport.swift`, `Packages/TimetableCore/Sources/TimetableCore/Export/XLSXExport.swift` |
| PNG, PDF | Out | Grid, week or day | `App/Sources/Timetable/Export/ExportRendering.swift` |
| Photo, scan, PDF | In | Text recognition, then a review step; saved only after approval | `docs/specs/AI_IMPORT.md` |

### 2.7 Reminders

| Topic | Rule | Evidence |
|---|---|---|
| Kinds | Homework, assignment, exam, lesson, pack bag, to-do | `Packages/TimetableCore/Sources/TimetableCore/Model/Vocabularies.swift:126-138` |
| Times | Minutes before, or days before at a clock time. Follow-up after minutes or next morning | `Packages/TimetableCore/Sources/TimetableCore/Model/ReminderRule.swift:47-112` |
| Base time | A timed item uses its time. A date-only item uses 08:00, or its linked lesson's start | `Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlanner.swift:134-140` |
| Budget | Plans 14 days ahead; 64 system slots less 4 reserved = **60**. Soonest first; dropped ones are reported | `Packages/TimetableCore/Sources/TimetableCore/Reminders/PlannerInput.swift:3-24` |
| Quiet hours | Move the reminder to the end of the window; past the deadline it is dropped | `Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlanner.swift:27-34` |
| Quiet during lessons | Wait until the lesson ends. A task or exam reminder that would then be too late comes at the start of the lesson block | `docs/specs/STUDENT_TOOLS.md:39-60` |
| Changes | Any data change re-plans and updates only the differences. Stable IDs | `Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlanDiff.swift` |
| Clock changes | A missing hour moves forward; a repeated hour uses the first | `Packages/TimetableCore/Sources/TimetableCore/Calendar/CalendarContext.swift:8-12` |
| Actions | Tasks and exams: mark done, in 1 hour, tomorrow 07:00. Pack bag: in 1 hour. Lessons: none | `Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlan.swift:263-309` |
| Several devices | Each plans and fires its own; no cross-device deduplication (NOT FOUND) | same |

### 2.8 Languages

12 languages in 13 variants: English (source), Slovak, Czech, Polish, Hungarian, Romanian, German, French, Ukrainian, Serbian (Cyrillic and Latin), Japanese, Simplified Chinese. 1,821 text keys, about 106 with plurals (`Resources/Localizable.xcstrings`).

| Plural forms | Languages |
|---|---|
| one, few, many, other | Slovak, Czech, Polish, Ukrainian |
| one, few, other | Serbian, Romanian |
| one, other | English, German, French, Hungarian |
| other | Japanese, Chinese |

All translations except English are machine-made and still marked for review (`docs/specs/LOCALIZATION.md`).

### 2.9 Themes

Light and dark follow the system. Four colour packs of 12 colours each: Classic, Ocean, Sunset, Pastel; plus a custom colour per subject (`Packages/TimetableCore/Sources/TimetableCore/Theme/PalettePack.swift`). Text on a subject colour is black or white, whichever is easier to read (`Packages/TimetableCore/Sources/TimetableCore/Theme/Contrast.swift`). Values and design tokens: [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md).

### 2.10 Accounts and purchases

| Question | Answer | Evidence |
|---|---|---|
| Account or login | None | `docs/RISKS.md:45` |
| Payment code | NOT FOUND on either platform | Source search |
| What users have today | **Everything: all are treated as Pro** | `App/Sources/Environment/AppEnvironment.swift:108` |
| Planned Pro features | 11 named features, 2 limits; quotas are placeholders | `Packages/TimetableCore/Sources/TimetableCore/Entitlements/Entitlements.swift` |
| Planned mobile prices | €1.99 a month, €11.99 a year, €24.99 once. Never sold | `docs/specs/MONETIZATION.md:4-11` |

### 2.11 Edge cases pinned by tests

| Area | Covered | Evidence |
|---|---|---|
| Clock changes | Missing and repeated hours, 23 and 25 hour days, zone change between planning and firing | `Packages/TimetableCore/Tests/TimetableCoreTests/Calendar/CalendarContextTests.swift`, `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/DSTScheduleTests.swift` |
| Week numbers | Every day 2020–2040; 53-week years | `Packages/TimetableCore/Tests/TimetableCoreTests/Calendar/LocalDateTests.swift` |
| Week start | Device setting never moves A/B weeks | `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/RotationWeekStartTests.swift` |
| Rotation | Both directions, weekend anchor, holidays, year change | `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/RotationResolverTests.swift`, `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/WeekParityTests.swift` |
| Day changes | Full stacking and priority table | `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/OverrideStackingTests.swift` |
| Shortened days | Periods matched by ID, then by position; cut at day end | `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/PeriodMappingTests.swift` |
| Now and next | Exact boundaries, overlaps, cancellations, holidays | `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/NowNextTests.swift` |
| Reminders | 60 of more than 100 kept; quiet hours over midnight and clock change | `Packages/TimetableCore/Tests/TimetableCoreTests/Reminders/ReminderPlannerTimeTests.swift` |
| Repeats | Skipped months; two devices finishing the same task | `Packages/TimetableCore/Tests/TimetableCoreTests/Model/TaskRepetitionTests.swift` |
| Sync | Same result in any order; deletes; unknown keys; newer versions | `Packages/TimetableCore/Tests/TimetableCoreTests/Sync/SyncMergeTests.swift`, `Packages/TimetableCore/Tests/TimetableCoreTests/Sync/SyncMergePropertyTests.swift` |
| Files | Crash safety, damaged backup, hostile share and calendar input | `Packages/TimetableCore/Tests/TimetableCoreTests/Sync/RepositoryTests.swift`, `Packages/TimetableCore/Tests/TimetableCoreTests/Sync/BackupArchiveTests.swift`, `Packages/TimetableCore/Tests/TimetableCoreTests/Import/ICSImportTests.swift` |

## 3. Findings that shape the desktop

1. **There is no account and no billing on mobile.** Sign-in, entitlements and purchases are new work. The desktop plans (Free, Pro, Ultra) also differ from the older mobile price proposal. Which planner features, if any, are limited on desktop needs an owner decision (row P-171).
2. **These are NEW desktop designs, not parity:** a school-year record, archived timetables, absence catch-up ("I have caught up"), done state per exam topic, and moving a lesson to another date as one linked action. Mobile has none of them. They have no row in section 4 and must be specified and approved on their own.
3. **"Due next lesson" is a fixed date.** It does not move when the timetable changes. A due date that follows the lesson would be a new feature.
4. **Row sync would lose information that mobile keeps.** Mobile merges each field. The desktop brief sets last-write-wins for rows. [ADR-0002](adr/0002-sync-and-conflicts.md) must settle this, and importers must keep the mobile timestamps, because clashing day changes are ordered by them. **Settled** by ADR-0002: per-field last-writer-wins with the mobile clocks, which the brief explicitly left to P1 ("decide field versus row granularity").
5. **Some synced settings belong to a device on desktop:** active timetable, appearance, time format, time zone and loud alarms. Proposal in row P-125.
6. **Deleting a timetable or subject deletes a lot.** Notes must never be part of that chain. The desktop adds this rule; mobile has no notes.
7. **Attachment files cannot be recovered from a mobile backup.** The desktop will show the name and "file is on the phone".
8. **Apple symbols and fonts cannot ship on desktop.** Subject symbols are stored as Apple symbol names, so a mapping is required, as Android already does.
9. **Mobile cloud data cannot be read by the desktop today.** Both clouds are off. The backup file is the only complete source, which is why its import is in M2.
10. **Android's golden files can test the Rust core** (`android/golden/`). They hold databases, reminder plans, shares, backups, CSV, XLSX and calendar files for six sample databases. Databases and plans are plain JSON; the `.results.json` files use a compact text form whose meaning must be read from the Kotlin tests. Check that the content is synthetic and may be republished before copying it into this public repository.
11. **Mobile has no global search.** Search across tasks, exams and notes is a desktop feature, not parity.

## 4. Parity matrix

One row per mobile capability. **Full parity is a release requirement.** Row numbers are permanent: add new rows with the next free number, never renumber. A new row sits with its topic, so numbers can be out of order.

| Status | Meaning |
|---|---|
| REQUIRED | Must ship |
| PROPOSED | Recommended; needs the owner's yes |
| DEFERRED | Not planned for this release; reason given |
| MOBILE-ONLY | Makes no sense on a desktop; adaptation given, if any |
| AWAITING EVIDENCE | Cannot be promised until a test or decision |

| Milestone | Planner content |
|---|---|
| M0 | Read-only views from fixtures and sample data; native tray menu and tooltip with the next lesson |
| M1 | Notes only; no planner change |
| M2 | All create, edit, complete, delete, settings, reminders, hotkey, file import and export |
| M3 | Accounts, sync, entitlements, server-side importers |
| M4 | Release evidence |

**Adaptation rules**

| Mobile | Desktop |
|---|---|
| Tab | Sidebar item |
| Sheet | Inspector panel, or dialog |
| Swipe | Context menu and keyboard shortcut |
| Widgets, Live Activity | Tray menu and tooltip; optional "Now and Next" popover in M2 |
| Siri, Control Centre "Add homework" | Global hotkey and tray item |
| Loud alarm, silencing the phone, watch, Focus filter | None |

Delete rows also inherit the rule "undo, or a confirmation that names the loss". All dates and names in tests are synthetic. "Fixture" means a synthetic sample student.

### 4.1 Start and shell

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-001 | Five main areas | `App/Sources/Routing/AppRoute.swift:6` | Sidebar items Today, Timetable, Tasks, Exams, Settings | M0 | Each area opens by mouse and by keyboard alone | REQUIRED |
| P-002 | Wide layout: list and detail | `docs/specs/ADAPTIVE_LAYOUT.md` | Page with inspector; window sizes follow the one table in [DESIGN_SYSTEM §6.2](DESIGN_SYSTEM.md#62-the-size-table). Below 600 px: one column in mobile order | M0 | At 1366 × 768 list and docked inspector are both visible; at 600 px wide sidebar and inspector open as overlays; at 599 px there is one column; at 480 × 360 nothing is cut off | REQUIRED |
| P-003 | Launch and loading | `App/Sources/AppShell/LaunchView.swift` | Window opens on Today from local data | M0 | With the network off, the fixture's Today appears after launch | REQUIRED |
| P-004 | Store problem, read-only mode, failed-save banner | `App/Sources/AppShell/StoreViews.swift` | Same states for the SQLite store, in plain words | M2 | A database from a newer version opens read-only, shows the banner, and its bytes do not change | REQUIRED |
| P-005 | Onboarding: school type | `App/Sources/Onboarding/OnboardingRootView.swift` | Same four choices, no account | M2 | Choosing University creates a timetable that opens in Week view | REQUIRED |
| P-006 | Onboarding: set up, import, or look around | `App/Sources/Onboarding/OnboardingRootView.swift` | Same, plus restore from a backup | M2 | Each choice reaches Today offline | REQUIRED |
| P-007 | Onboarding: week, rotation, term | `App/Sources/Onboarding/OnboardingWeekStep.swift` | Same | M2 | Weeks A/B with a term creates a two-week cycle and one term with those dates | REQUIRED |
| P-008 | Onboarding: lesson times | `App/Sources/Onboarding/OnboardingTimesStep.swift` | Same generator; can be skipped | M2 | Start 08:00, 45 min, 8 periods produces 8 periods and "later" leaves setup usable | REQUIRED |
| P-009 | Onboarding: absence tracking choice | `App/Sources/Onboarding/OnboardingAbsenceCard.swift` | Same optional choice | M2 | Accepting it for a university student sets allowance 2 per course | REQUIRED |
| P-010 | Sample data | `App/Sources/Onboarding/SampleContentController.swift` | Shown read-only in M0 | M0 | First launch without data shows the labelled sample timetable | REQUIRED |
| P-011 | Remove sample data | `Packages/TimetableUI/Sources/TimetableUI/Onboarding/SampleContent.swift` | Banner with Remove | M2 | Remove deletes only sample records; a task the student added stays | REQUIRED |

### 4.2 Today

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-012 | Before school | `Packages/TimetableUI/Sources/TimetableUI/Components/TodayHero.swift` | First lesson, countdown, room, bring list | M0 | 40 minutes before the first lesson the card says "in 40 min" | REQUIRED |
| P-013 | In lesson | `Packages/TimetableUI/Sources/TimetableUI/Components/TodayHero.swift` | NOW, end time, minutes left, progress, next lesson | M0 | At 10:20 in a 10:00–10:45 lesson it shows NOW and 25 min left | REQUIRED |
| P-014 | Break or free period | `Packages/TimetableCore/Sources/TimetableCore/Model/ScheduleTypes.swift:265-306` | "Next" lesson with countdown | M0 | At exactly the end minute of a lesson the card changes to the break state | REQUIRED |
| P-015 | After school | `Packages/TimetableUI/Sources/TimetableUI/Components/TodayHero.swift` | "Done for today", next lesson and its bring list | M0 | On Friday afternoon the next lesson shown is Monday's | REQUIRED |
| P-016 | Day off, holiday, no school | `Packages/TimetableUI/Sources/TimetableUI/Components/TodayHero.swift` | Reason and next lesson | M0 | Inside a holiday the card names it and its last day | REQUIRED |
| P-017 | Minute updates, midnight, sleep, zone change | `Packages/TimetableCore/Tests/TimetableCoreTests/Calendar/CalendarContextTests.swift` | Refresh each minute and after wake | M0 | After sleeping past midnight, Today shows the new date within a minute of waking | REQUIRED |
| P-018 | Due today and overdue link | `App/Sources/Today/TodayRootView.swift` | Same; click opens Tasks at Overdue | M0 | A fixture with 2 overdue tasks shows "2 overdue" and the link lands on that group | REQUIRED |
| P-019 | Tick a task on Today | `App/Sources/Today/TodayRootView.swift` | Checkbox and shortcut | M2 | Ticking on Today also marks it done in Tasks, once | REQUIRED |
| P-020 | Rest of today, earlier today | `App/Sources/Today/TodayRootView.swift` | Same | M0 | At noon finished lessons are under "Earlier today" | REQUIRED |
| P-021 | Next exam within 14 days | `App/Sources/Today/TodayRootView.swift` | Same | M0 | An exam 14 days ahead is shown, one 15 days ahead is not | REQUIRED |

### 4.3 Timetable: viewing

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-022 | Grid, days in rows (default) | `App/Sources/Timetable/DayPeriodGridView.swift` | Whole week visible, room and teacher in the cell | M0 | A 5-day, 8-period fixture fits 1366 × 768 without scrolling | REQUIRED |
| P-023 | Grid, periods in rows | `App/Sources/Timetable/GridWeekView.swift` | Same data turned | M0 | Both orientations show the same lessons for the same week | REQUIRED |
| P-024 | List fallback of the grid | `App/Sources/Timetable/GridListView.swift` | Used below 600 px window width (which large zoom also reaches), when fewer than three period columns fit, or by choice | M0 | At 599 px, with fewer than three period columns fitting, or when chosen, the grid is a list, and every lesson can be read and reached by keyboard | REQUIRED |
| P-025 | Week view with time blocks | `App/Sources/Timetable/TimeBlockViews.swift` | Proportional blocks, overlap lanes, now line | M0 | Two overlapping lessons are side by side and both readable | REQUIRED |
| P-026 | Day view | `App/Sources/Timetable/WeekStripView.swift` | Day blocks and day strip | M0 | Choosing Thursday shows only Thursday's lessons | REQUIRED |
| P-027 | Tiles view | `Packages/TimetableCore/Sources/TimetableCore/Presets/ProfilePreset.swift` | Same; default for elementary | M0 | The elementary fixture opens in Tiles | REQUIRED |
| P-028 | Agenda view | `Packages/TimetableCore/Sources/TimetableCore/Model/Vocabularies.swift:47` | None | – | An imported timetable with `agenda` opens in another view and keeps the stored value | DEFERRED: the name exists on mobile but no screen offers it |
| P-029 | Move between weeks, back to today | `Packages/TimetableUI/Sources/TimetableUI/Components/TimetableNavigation.swift` | Buttons and shortcuts | M0 | Next week then Today returns to the current week | REQUIRED |
| P-030 | Week range and rotation label | `App/Sources/Timetable/TimetableRootView.swift` | In the header | M0 | A two-week fixture alternates Week A and Week B over four weeks | REQUIRED |
| P-031 | Switch between timetables | `App/Sources/Timetable/TimetableRootView.swift` | Selector in the header | M0 | With two timetables, choosing the second shows its lessons | REQUIRED |
| P-032 | Badges: cancelled, absent, exam, tasks, change | `Packages/TimetableUI/Sources/TimetableUI/Components/TimetableCellPresentation.swift` | One badge per cell, in this priority order | M0 | A missed lesson that also has an exam shows the absent badge; a cancelled one with an exam shows cancelled; an exam with a task shows the exam | REQUIRED |
| P-033 | Symbol legend | `App/Sources/Timetable/TimetableRootView.swift` | On request, dismissible | M0 | Every symbol used in the grid is named in the legend | REQUIRED |
| P-034 | Compact and comfortable density | `Packages/TimetableCore/Sources/TimetableCore/Model/Timetable.swift` | Both drawn from the stored value | M0 | Changing the fixture's density changes row height, not content | REQUIRED |
| P-035 | Choice of shown fields | `Packages/TimetableUI/Sources/TimetableUI/Components/LessonFieldLines.swift` | Same; affects summaries only | M0 | With Teacher off, grid cells and the lesson detail hide the teacher | REQUIRED |
| P-036 | Lesson detail | `App/Sources/Timetable/LessonDetailView.swift` | Inspector, docked or overlay | M0 | A moved lesson shows the new time and the usual time struck through | REQUIRED |
| P-186 | Empty timetable: no timetable, no lessons yet | `App/Sources/Editors/NoTimetableView.swift`, `App/Sources/Timetable/TimetableRootView.swift` | Each state says what is missing, on Today and Timetable | M0 | An empty fixture shows "no timetable" on both pages; one without lessons shows "no lessons yet" above the empty grid | REQUIRED |
| P-189 | Actions in empty states | `App/Sources/Editors/NoTimetableView.swift` | One action each: add timetable, lesson, task, exam or grade. "All done" needs none | M2 | From each empty state its action opens the right form; after saving, the empty state is gone | REQUIRED |
| P-037 | Tasks and exams of a lesson | `Packages/TimetableUI/Sources/TimetableUI/Components/LessonWork.swift:5-20` | Listed in the inspector | M0 | Homework linked to Thursday's Maths appears only on that occurrence. Known difference: a link whose date is not the due date, or a link on a task without a due date (possible only after a merge of two edits), is ignored and the task is shown by its due date ([DATA_MODEL §5.2](specs/DATA_MODEL.md)); mobile shows such a task on the linked lesson when that date is on screen | REQUIRED |

### 4.4 Timetable: rules

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-038 | Date resolution order | `Packages/TimetableCore/Sources/TimetableCore/Schedule/ScheduleResolver.swift:10-38` | Same rules in the Rust core | M0 | For all six golden databases the resolved lessons equal the golden results | REQUIRED |
| P-039 | Week cycles, ISO week or reference week | `Packages/TimetableCore/Sources/TimetableCore/Schedule/WeekParity.swift` | Same | M0 | In strict mode the weeks of 28 Dec 2026 and 4 Jan 2027 have the same letter; in continuous mode they differ | REQUIRED |
| P-040 | Day cycles | `Packages/TimetableCore/Sources/TimetableCore/Schedule/RotationResolver.swift:86-130` | Same | M0 | With a one-day holiday and "skip holidays", the next school day takes the skipped cycle day | REQUIRED |
| P-041 | Rotation week start independent of device | `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/RotationWeekStartTests.swift` | Same | M0 | Changing the displayed week start to Sunday changes no A/B week | REQUIRED |
| P-042 | Bell schedules per weekday and per date | `Packages/TimetableCore/Sources/TimetableCore/Schedule/SlotPlacement.swift:80-121` | Same | M0 | On a shortened day, period 3 shows the shortened schedule's third lesson time | REQUIRED |
| P-043 | Lesson validity by term or range | `Packages/TimetableCore/Sources/TimetableCore/Model/Lesson.swift:106-169` | Same; unknown kinds hidden, never lost | M0 | A term-1 lesson is absent on the first day of term 2 | REQUIRED |
| P-044 | Six kinds of day change and their priority | `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/OverrideStackingTests.swift` | Same | M0 | On a "no school" date with an extra lesson, only the extra lesson takes place | REQUIRED |
| P-045 | Holidays, per timetable or for all | `Packages/TimetableCore/Sources/TimetableCore/Schedule/ScheduleResolver.swift:97` | Same | M0 | A global holiday empties both fixture timetables, a local one only its own | REQUIRED |
| P-046 | Conflicts warn, never block | `Packages/TimetableCore/Sources/TimetableCore/Schedule/ConflictDetector.swift` | Same warnings | M0 | Lessons that overlap only in different cycle weeks give no warning | REQUIRED |
| P-047 | Clock changes and zone changes | `Packages/TimetableCore/Tests/TimetableCoreTests/Schedule/DSTScheduleTests.swift` | Lessons keep wall-clock time | M0 | An 08:00 lesson is at 08:00 on 23 and on 26 Oct 2026 in Europe/Bratislava | REQUIRED |

### 4.5 Timetable: editing

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-048 | Quick add in a free cell | `App/Sources/Timetable/QuickAddSheet.swift` | Popover at the cell, or Enter | M2 | Selecting a free cell and a subject creates one recurring lesson there | REQUIRED |
| P-049 | Create and edit a lesson | `App/Sources/Editors/LessonEditor.swift` | Inspector form with all fields, also those hidden in summaries (P-035) | M2 | A lesson set to Week B, periods 3–4, shows only in B weeks and spans two cells; with Teacher off the form still offers Teacher | REQUIRED |
| P-050 | Delete a lesson | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift:473-490` | Context menu, Delete key, undo | M2 | Its day changes go; linked homework keeps its due date and loses the link | REQUIRED |
| P-051 | Cancel a lesson on one day | `App/Sources/Editors/DayChangeEditor.swift` | Context menu on the lesson | M2 | Only that date shows it cancelled; Now and Next skip it | REQUIRED |
| P-052 | Change or substitute on one day | `App/Sources/Editors/DayChangeEditor.swift` | Same: subject, teacher, room, note | M2 | A changed room shows on that date and the usual room a week later | REQUIRED |
| P-053 | Move a lesson within the day | `Packages/TimetableCore/Sources/TimetableCore/Model/ScheduleOverride.swift` | Same date only | M2 | Moving period 2 to 5 updates the grid, Now/Next and its reminder | REQUIRED |
| P-054 | No school, shortened day, other day's timetable, extra lesson | `Packages/TimetableUI/Sources/TimetableUI/Editors/DayChangeDraft.swift` | Same four choices from the day header | M2 | Each choice gives the result the golden resolver gives for the same input | REQUIRED |
| P-055 | List and undo day changes | `App/Sources/Editors/DayChangeEditor.swift` | List in the inspector with Undo | M2 | Undoing the only change restores the normal day | REQUIRED |
| P-056 | Create and edit a subject | `App/Sources/Editors/SubjectEditor.swift` | Form with live preview | M2 | A new default room appears in every lesson without its own room | REQUIRED |
| P-057 | Subject colour, emoji, symbol | `App/Sources/Editors/SubjectEditor.swift` | Same; warning for unreadable colours | M2 | A symbol chosen on mobile shows its mapped icon, and saving keeps the stored name | REQUIRED |
| P-058 | Reorder subjects | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift` | Drag, and Move up / Move down | M2 | The new order appears in every subject list after a restart | REQUIRED |
| P-059 | Delete a subject | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift:406-422` | Confirmation counts the losses | M2 | Lessons and grades go; tasks, exams, absences and notes remain | REQUIRED |
| P-060 | Timetable settings | `App/Sources/Editors/TimetableEditor.swift` | Settings page per timetable | M2 | Turning on Saturday adds that day to the grid | REQUIRED |
| P-061 | Edit rotation: week policy, offset, guards | `App/Sources/Editors/TimetableEditor.swift`, `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableDraft.swift` | Same choices: ISO week strict or continuous, each with an offset, or a reference week; length, labels, week start; same guards | M2 | In a two-week cycle, offset 1 swaps A and B in every week; switching strict to continuous gives 28 Dec 2026 and 4 Jan 2027 different letters; a cycle cannot be made shorter than a week that lessons use | REQUIRED |
| P-062 | Edit bell schedules | `App/Sources/Editors/BellScheduleEditor.swift` | Same: variants, periods, generator | M2 | A period used by lessons cannot be deleted and shows how many use it | REQUIRED |
| P-063 | Edit terms and holidays | `App/Sources/Editors/TermsEditor.swift` | Same page | M2 | A term used by a lesson cannot be deleted; an unused one can | REQUIRED |
| P-064 | Add, duplicate, reorder timetables | `App/Sources/Editors/TimetablesManager.swift` | Timetables manager in Settings | M2 | A duplicate has all lessons, new IDs, and no tasks or exams | REQUIRED |
| P-065 | Set the active timetable | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift` | From manager or selector | M2 | Today and the tray change to the chosen timetable | REQUIRED |
| P-066 | Reset a timetable | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift:137-142` | Same, confirmed | M2 | Lessons and their changes go; subjects, bell schedules, terms, day-level changes such as "no school", and notes stay | REQUIRED |
| P-067 | Delete a timetable | `Packages/TimetableUI/Sources/TimetableUI/Editors/TimetableManagement.swift:100-135` | Same rules; notes never deleted | M2 | The last timetable cannot be deleted; deleting another keeps its tasks and notes | REQUIRED |
| P-068 | Save, cancel, discard question, validation | `App/Sources/Editors/EditorSupport.swift` | Same; Esc asks before losing input | M2 | Esc in a changed form asks; in an unchanged form it closes | REQUIRED |

### 4.6 Tasks

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-069 | Grouped list with overdue first | `Packages/TimetableUI/Sources/TimetableUI/Tasks/TaskListModel.swift:91-124` | Same six groups with counts | M0 | A task due today without a time is in Today at 23:00 and in Overdue after midnight | REQUIRED |
| P-070 | Filter by subject and type; sort | `App/Sources/Tasks/TasksRootView.swift` | Filter bar; view state only | M0 | Filtering Maths homework hides everything else and says so when empty | REQUIRED |
| P-071 | Show completed tasks | `Packages/TimetableUI/Sources/TimetableUI/Tasks/TaskListModel.swift` | Toggle, newest first | M0 | The last finished fixture task is first | REQUIRED |
| P-072 | Task detail | `App/Sources/Tasks/TaskDetailView.swift` | Inspector panel | M0 | Empty fields are not shown; a deleted task shows a message | REQUIRED |
| P-184 | Revision sessions as a kind of task: display | `docs/specs/STUDENT_TOOLS.md:62-91`, `Packages/TimetableUI/Sources/TimetableUI/Tasks/TaskRowModel.swift` | Time range instead of "due" in Tasks, detail and Today; not counted in lesson badges | M0 | A 45-minute fixture session ending 15:45 shows 15:00–15:45, and is overdue only after 15:45 | REQUIRED |
| P-187 | Empty task list: no tasks, all done | `App/Sources/Tasks/TasksRootView.swift:282-297` | Two different messages; a filter without results has its own (P-070) | M0 | A fixture without tasks says "no tasks"; one with only finished tasks says "all done" | REQUIRED |
| P-073 | Quick entry with smart defaults | `Packages/TimetableUI/Sources/TimetableUI/Tasks/TaskQuickEntry.swift` | Small window or inline row | M2 | During Maths the form opens with Maths, Homework, next lesson; Enter saves | REQUIRED |
| P-074 | Due next lesson | `Packages/TimetableUI/Sources/TimetableUI/Tasks/NextLessonResolver.swift:32-50` | Same: fixed date and link | M2 | Asked on Tue 13 Oct 2026 with Maths on Mon and Thu, due is 15 Oct; deleting that lesson later leaves 15 Oct | REQUIRED |
| P-075 | Create and edit all task fields | `App/Sources/Tasks/TaskEditorView.swift` | Inspector form | M2 | Title, type, subject, date and time, priority and notes survive a restart | REQUIRED |
| P-076 | Add homework from a lesson | `App/Sources/Timetable/LessonDetailView.swift` | Button and context menu | M2 | The new task has the lesson's subject, that date, and the link | REQUIRED |
| P-077 | Complete, undo, reopen | `Packages/TimetableUI/Sources/TimetableUI/State/CompletionMutations.swift` | Checkbox, shortcut, undo | M2 | Undo right after ticking returns the task to its group | REQUIRED |
| P-078 | Subtasks | `Packages/TimetableCore/Sources/TimetableCore/Model/TaskItem.swift:234-257` | Add, tick, reorder, delete | M2 | Ticking 2 of 5 shows 2/5 in the list | REQUIRED |
| P-079 | Repeating tasks | `Packages/TimetableCore/Sources/TimetableCore/Model/TaskRepetition.swift:6-64` | Same rules and IDs | M2 | Finishing a monthly task due 31 Jan creates one due 31 Mar, once, with the mobile ID | REQUIRED |
| P-080 | Delete a task | `App/Sources/Tasks/TaskDetailView.swift` | Delete key, undo | M2 | Undo restores the task with subtasks and links | REQUIRED |
| P-185 | Revision sessions as a kind of task: editing | `docs/specs/STUDENT_TOOLS.md:62-91`, `Packages/TimetableUI/Sources/TimetableUI/Tasks/TaskDraft.swift:235-242` | Reminder at the start, or none. The kind is not offered when choosing a task type; editing keeps kind, exam link and length | M2 | The type picker never lists revision; a 15:00 session with its reminder on fires at 15:00, and homework rules never apply to it | REQUIRED |
| P-081 | Attachments: list and names | `Packages/TimetableCore/Sources/TimetableCore/Model/TaskItem.swift:259-296` | Shown; missing files explained | M0 | A fixture attachment whose file is missing shows its name and "file not on this computer" | REQUIRED |
| P-082 | Attachments: add photo, file, link | `App/Sources/Attachments/AttachmentsSection.swift` | File picker, drag and drop, paste | M2 | A dropped PDF opens after a restart; a web link shows its full address before opening | REQUIRED |
| P-083 | Voice notes | `App/Sources/Attachments/VoiceNoteRecorderSheet.swift` | Record with the microphone, play back | M2 | A 10-second recording plays after a restart; denied microphone access is explained | PROPOSED: adds a microphone permission |
| P-084 | Attachment storage limits | `Packages/TimetableCore/Sources/TimetableCore/Entitlements/Entitlements.swift:58-70` | No local limit except disk space. Limits only for cloud storage: 50 MB per file, 500 MB per signed-in user | M3 | A 60 MB file attaches locally; signed in, it stays on this computer and a message names the 50 MB cloud limit | PROPOSED: both cloud numbers; the mobile numbers (100 MB, 2000 MB) are placeholders |

### 4.7 Exams, revision and grades

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-085 | Upcoming and history | `App/Sources/Exams/ExamsRootView.swift` | Same two views | M0 | A past exam that was not marked done is in History | REQUIRED |
| P-086 | Countdown in calendar days | `Packages/TimetableUI/Sources/TimetableUI/Exams/ExamListModel.swift:5-31` | Same | M0 | Seen at 23:59 on 13 Oct, an exam on 22 Oct is "in 9 days" | REQUIRED |
| P-087 | Exam periods | `Packages/TimetableUI/Sources/TimetableUI/Exams/ExamListModel.swift:9-12` | Grouped under a stored period. University with no current or future stored period and two or more upcoming exams: one derived period, first to last exam. Exams outside a period: grouped by week | M0 | Two upcoming exams of a university fixture without a period share one derived heading; the same exams for a secondary student are grouped by week | REQUIRED |
| P-088 | Exam detail with topics | `App/Sources/Exams/ExamDetailView.swift` | Inspector; topics in order | M0 | Three fixture topics appear in stored order | REQUIRED |
| P-188 | Empty exams and grades: no exams, no grades | `App/Sources/Exams/ExamsRootView.swift`, `App/Sources/Grades/GradesView.swift` | A message for no exams at all, none upcoming, no history, no grades, and none in the chosen period | M0 | A fixture with only past exams says none are upcoming and still lists History; one without grades shows no average | REQUIRED |
| P-089 | Create and edit an exam | `App/Sources/Exams/ExamEditorView.swift` | Form: 7 types, times, place, topics, notes | M2 | An end before the start cannot be saved; reordered topics stay reordered | REQUIRED |
| P-090 | Mark done, reopen | `Packages/TimetableUI/Sources/TimetableUI/State/ExamMutations.swift` | Checkbox, context menu | M2 | Marking done moves it to History; reopening a future exam returns it | REQUIRED |
| P-091 | Delete an exam | `Packages/TimetableUI/Sources/TimetableUI/State/ExamMutations.swift:77-96` | Confirmed | M2 | Open sessions go; finished sessions, grades and notes stay | REQUIRED |
| P-092 | Plan revision (student tool 3) | `Packages/TimetableCore/Sources/TimetableCore/Study/StudyPlanner.swift:127-187` | Dialog with live preview | M2 | For the same input the sessions and their IDs equal the mobile planner's | REQUIRED |
| P-093 | Plan upkeep and re-planning | `Packages/TimetableUI/Sources/TimetableUI/State/ExamMutations.swift:7-75` | Same | M2 | Moving the exam two days earlier removes later sessions and keeps finished ones | REQUIRED |
| P-094 | Grades: averages (student tool 5) | `Packages/TimetableCore/Sources/TimetableCore/Schedule/GradeAverage.swift:31-94` | Subject and overall averages; term, year, all | M0 | Grades 1 (weight 1) and 2 (weight 3) give 1.75 | REQUIRED |
| P-095 | Add, edit, delete a grade | `App/Sources/Grades/GradeEditorView.swift` | Form; comma or point | M2 | "1,5" and "1.5" save the same value; letters are refused with a reason | REQUIRED |
| P-096 | Add a grade from a finished exam | `docs/specs/STUDENT_TOOLS.md:114-126` | Button in the exam panel | M2 | The grade carries the exam's subject and link | REQUIRED |

### 4.8 Absences

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-097 | Summary per course or overall | `App/Sources/Absences/AbsencesSettingsView.swift` | Page in the sidebar or subject view | M0 | 3 missed of 2 allowed shows "1 over", with symbol and text | REQUIRED |
| P-098 | Allowance order and counting periods | `Packages/TimetableCore/Sources/TimetableCore/Model/Absence.swift:79-242` | Same rules | M0 | A subject limit of 4 beats the app default of 2 | REQUIRED |
| P-099 | Mark a lesson as missed | `App/Sources/Timetable/LessonDetailView.swift` | Switch in the lesson panel | M2 | A future or cancelled lesson cannot be marked; the record has the mobile ID | REQUIRED |
| P-100 | Add a missed lesson later; remove one | `App/Sources/Absences/AbsenceGroupView.swift` | Date picker with that day's lessons | M2 | Adding and removing a lesson from last week returns the count to its start | REQUIRED |
| P-101 | Absence settings | `App/Sources/Absences/AbsencesSettingsView.swift` | Same settings page | M2 | Turning tracking off hides all absence views; turning it on brings the records back | REQUIRED |

### 4.9 Reminders

The limits of reminders while the app is closed or the computer is off are in [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md).

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-102 | Reminder planner | `Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlanner.swift` | Same rules in Rust | M2 | Plans for the six golden databases equal the golden plans when run with the mobile budget | REQUIRED |
| P-103 | Homework, assignment, to-do reminders | `Packages/TimetableCore/Sources/TimetableCore/Model/ReminderRule.swift` | System notifications | M2 | Homework due Thu 15 Oct with "1 day before, 17:00" fires Wed 14 Oct 17:00 | REQUIRED |
| P-104 | Exam reminders | `Packages/TimetableCore/Sources/TimetableCore/Presets/ProfilePreset.swift` | Same | M2 | The university preset fires 7, 3 and 1 days before, at 18:00 | REQUIRED |
| P-105 | Lesson reminders | `Packages/TimetableCore/Sources/TimetableCore/Presets/ProfilePreset.swift` | Same; off by default | M2 | A 5-minute rule fires at 07:55 for 08:00 and not for a cancelled lesson | REQUIRED |
| P-106 | Pack bag tonight | `Packages/TimetableCore/Sources/TimetableCore/Reminders/PlannerInput.swift:91-94` | Same; no item texts in the notification | M2 | The notification names subjects and a count, never the bring-list texts | REQUIRED |
| P-107 | Follow-up reminders | `Packages/TimetableCore/Sources/TimetableCore/Model/ReminderRule.swift:99-112` | Same | M2 | No follow-up comes for a task finished before it | REQUIRED |
| P-108 | Own reminder for one item | `Packages/TimetableCore/Sources/TimetableCore/Model/ReminderRule.swift:178-212` | Section in the task and exam form | M2 | Switching one task's reminder off leaves the others planned | REQUIRED |
| P-109 | Edit rules per kind | `App/Sources/Settings/RemindersRuleEditorView.swift` | Settings page per kind | M2 | Changing 17:00 to 18:00 moves every pending reminder of that kind | REQUIRED |
| P-110 | Quiet hours | `Packages/TimetableCore/Sources/TimetableCore/Model/ReminderRule.swift:154-176` | Same, global and per rule | M2 | With 22:00–07:00, a 23:30 reminder comes at 07:00 unless its deadline has passed | REQUIRED |
| P-111 | Quiet during lessons (student tool 2) | `docs/specs/STUDENT_TOOLS.md:39-60` | Same for our own reminders | M2 | A reminder due mid-lesson comes when the lesson ends | REQUIRED |
| P-112 | 60-reminder budget | `Packages/TimetableCore/Sources/TimetableCore/Reminders/PlannerInput.swift:8-24` | Budget is an input; desktop value set after the M2 spike | M2 | With 100 due reminders the soonest are kept and the rest are reported | REQUIRED |
| P-113 | Re-plan on every change | `Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlanDiff.swift` | Same | M2 | Cancelling tomorrow's lesson removes only its reminder | REQUIRED |
| P-114 | Clock and zone changes | `Packages/TimetableCore/Tests/TimetableCoreTests/Reminders/ReminderPlannerTimeTests.swift` | Same | M2 | A 02:30 reminder comes after the gap on 29 Mar 2026 and once on 25 Oct 2026 (Europe/Bratislava) | REQUIRED |
| P-115 | Notification actions | `Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlan.swift:263-309` | Task and exam: mark done, in 1 hour, tomorrow. Pack bag: in 1 hour only. Lesson: none. Same actions in the app if the system hides them | M2 | Each kind offers exactly its actions; "Mark done" finishes the task once, even if pressed twice | REQUIRED |
| P-116 | Open the item from a notification | `App/Sources/Reminders/NotificationResponseDelegate.swift` | Click opens task, exam or lesson | M2 | Clicking opens the right item with the window hidden and with the app quit | REQUIRED |
| P-117 | Reminders while the app is closed | `docs/specs/NOTIFICATIONS.md:24-32` | Scheduled with the system where possible; missed ones listed at next launch | M2 | After a quit past the due time, the reminder either fired or is listed as missed | REQUIRED |
| P-118 | Permission explained before asking | `App/Sources/Reminders/UI/ReminderPermissionSheet.swift` | Same, only when a reminder is switched on | M2 | With notifications denied, the app says so and offers the system settings | REQUIRED |
| P-119 | Delivery check and test reminder | `App/Sources/Settings/RemindersHealthView.swift` | Checks that exist on desktop, plus a test | M2 | "Send test" shows a notification or names the reason it cannot | REQUIRED |
| P-120 | Time Sensitive tier | `Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlanner.swift:46-47` | Delivered as standard; stored value kept | M2 | Importing and exporting keeps the tier unchanged | MOBILE-ONLY: no equal on desktop |
| P-121 | Loud alarms | `App/Sources/Reminders/LiveAlarmClient.swift` | Standard notification; setting kept, not offered | M2 | A rule with the alarm tier gives one standard notification | MOBILE-ONLY: a sleeping or closed computer cannot ring reliably |

### 4.10 Settings

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-122 | School type | `Packages/TimetableUI/Sources/TimetableUI/Settings/SettingsChoices.swift` | Same; changes wording | M2 | University changes "Lesson" to the class wording and keeps the timetable | REQUIRED |
| P-123 | Week start, time format, time zone | `App/Sources/Settings/SettingsCalendarView.swift` | Same choices | M2 | 12-hour format changes every time shown, including tray and notifications | REQUIRED |
| P-124 | Grid layout | `App/Sources/Settings/SettingsGridLayoutView.swift` | Same choice | M2 | The choice survives a restart and a backup round trip | REQUIRED |
| P-125 | Which settings stay on the device | `Packages/TimetableCore/Sources/TimetableCore/Model/AppSettings.swift:26-43` | Active timetable, appearance, time format, zone and alarms kept per computer; synced value is only the first default | M3 | Changing the active timetable on one computer does not change the other | PROPOSED: differs from mobile |
| P-126 | About, privacy, acknowledgements | `App/Sources/Settings/SettingsAboutView.swift` | Same, plus source link and licences. Basic About page in M2; the build's commit, source link and full licence notices complete in M4 | M2 | Version, source link and every bundled licence can be opened offline, links excepted | REQUIRED |
| P-127 | Send feedback | `App/Sources/Settings/SettingsAboutView.swift` | Opens mail or the issue page; attaches nothing by itself | M2 | No student data is in the prepared message | REQUIRED |
| P-128 | Rate the app | `App/Sources/Settings/SettingsAboutView.swift` | None | – | No rating row is shown | MOBILE-ONLY: store feature |
| P-129 | Settings for Live Activities | `App/Sources/Settings/SettingsLiveActivitiesView.swift` | Tray options instead: icon on by default with a switch, start with the computer | M2 | The icon is there on a new install; switching it off removes it and keeps reminders working while the app runs | MOBILE-ONLY: adapted to the tray |

### 4.11 Languages, themes and accessibility

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-130 | 12 languages in 13 variants | `Resources/Localizable.xcstrings` | Text system in M0; all planner texts by M2; final check in M4 | M2 | A build check fails if any planner text is missing in any of the 13 variants | REQUIRED |
| P-131 | Plural forms | `docs/specs/LOCALIZATION.md` | ICU plurals | M0 | Slovak shows the right form for 1, 2, 5 and 1.5 | REQUIRED |
| P-132 | Local date, time and number formats | `Packages/TimetableUI/Sources/TimetableUI/Formatting/TimetableFormatter.swift` | Same meaning, system formats | M0 | The same date reads correctly in Slovak, German and Japanese | REQUIRED |
| P-133 | App language separate from the system | `docs/specs/LOCALIZATION.md` | Language choice in Settings | M2 | Choosing Slovak on an English system changes app, tray and notifications | REQUIRED |
| P-134 | Wording by school type | `Packages/TimetableCore/Sources/TimetableCore/Presets/ProfilePreset.swift` | Same | M0 | The university fixture never says "Lesson" where mobile says "Class" | REQUIRED |
| P-135 | Light and dark from the system | `App/Sources/Settings/SettingsColoursView.swift` | Same | M0 | Switching the system changes the open window without restart | REQUIRED |
| P-136 | Manual light or dark | `Packages/TimetableCore/Sources/TimetableCore/Model/AppSettings.swift:34-35` | System, Light, Dark on every plan (locked decision L10) | M2 | Dark stays dark when the system turns light | REQUIRED |
| P-137 | Four colour packs | `Packages/TimetableCore/Sources/TimetableCore/Theme/PalettePack.swift` | Same packs and colours | M0 | All 48 colours equal the mobile values | REQUIRED |
| P-138 | Choose a pack; apply to all subjects | `App/Sources/Settings/SettingsColoursView.swift` | Same, with undo | M2 | Undo returns every subject to its old colour, custom ones included | REQUIRED |
| P-139 | Readable text on any colour | `Packages/TimetableCore/Sources/TimetableCore/Theme/Contrast.swift` | Same rule | M0 | All pack colours reach at least 4.5:1 | REQUIRED |
| P-140 | Never colour alone; increased contrast | `Packages/TimetableUI/Sources/TimetableUI/Theme/DesignTokens.swift` | Symbol or text with every colour; system contrast respected | M0 | In greyscale, cancelled, changed, overdue and current are still distinguishable | REQUIRED |
| P-141 | Large text | `Packages/TimetableUI/Sources/TimetableUI/Components/AdaptiveStack.swift` | Zoom to 200 % | M0 | At 200 % no text is lost on Today, Timetable, Tasks and Exams | REQUIRED |
| P-142 | Screen reader support | `Packages/TimetableUI/Sources/TimetableUI/Components/GridPresentation.swift` | Names, roles and order for every control | M0 | NVDA reads a grid cell as day, period, subject, room and state | REQUIRED |
| P-143 | Reduced motion | `App/Sources/AppShell/LaunchView.swift` | Respected | M0 | With reduced motion on, nothing slides or fades | REQUIRED |
| P-144 | Wallpapers, alternative app icons | `docs/specs/PRODUCT.md` | None | – | Not applicable | DEFERRED: named in a mobile spec; no screen found |

### 4.12 Import, export, share and backup

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-145 | Export a backup | `App/Sources/Settings/SettingsBackupView.swift` | Save dialog; same format, readable by mobile. Notes need their own format | M2 | A desktop backup passes the mobile format's count, checksum and decoding tests | REQUIRED |
| P-146 | Restore a backup: merge or replace | `Packages/TimetableCore/Sources/TimetableCore/Sync/BackupArchive.swift:145-200` | Same, from iOS and Android files | M2 | Merging the same backup twice changes nothing the second time | REQUIRED |
| P-147 | Damaged or foreign backup | `Packages/TimetableUI/Sources/TimetableUI/State/BackupSupport.swift` | Refused, nothing changed | M2 | One changed byte gives a plain message and an unchanged database | REQUIRED |
| P-148 | Automatic copies before risky steps | `App/Sources/Settings/SettingsBackupView.swift` | Same: before restore, import and migration. Kept: the newest five per kind, and any younger than 30 days. Listed, and each can be saved elsewhere | M2 | After Replace, restoring the automatic copy brings back the old state; with six copies of one kind older than 30 days, the next one leaves five | REQUIRED |
| P-149 | Import `.ics` file (student tool 4) | `Packages/TimetableCore/Sources/TimetableCore/Import/ICSImport.swift` | File picker and drag and drop | M2 | The five golden calendar files give the golden timetables | REQUIRED |
| P-150 | Import calendar link | `Packages/TimetableCore/Sources/TimetableCore/Import/ICSLink.swift` | Same; link never stored or logged | M2 | After import the link is in no file or log | REQUIRED |
| P-151 | Import preview: add as new, or replace | `App/Sources/Sharing/ShareImportPreview.swift` | Same dialog for every import | M2 | Add as New leaves existing data untouched; Replace makes a copy first | REQUIRED |
| P-152 | Import a share link | `Packages/TimetableUI/Sources/TimetableUI/Sharing/ShareFlow.swift:23-30` | Paste, or open the link | M2 | The golden share texts import to the expected timetables | REQUIRED |
| P-153 | Import a share code | `worker/src/index.ts:95-136` | Type the code | M2 | A valid code imports; an expired one says so. Tested against a local copy of the service | REQUIRED |
| P-154 | Import a QR picture | `App/Sources/Sharing/ShareImportView.swift` | Picture file or pasted image | M2 | A screenshot of a share QR imports like its link | REQUIRED |
| P-155 | Scan a QR code with the camera | `App/Sources/Sharing/QRScanner.swift` | Use the picture, link or code | – | The import dialog offers all three other ways | MOBILE-ONLY: replaced by QR picture |
| P-156 | Share a timetable as link and QR | `App/Sources/Sharing/ShareTimetableSheet.swift` | Dialog with QR, link, copy; optional open tasks and exams | M2 | The link decodes to the golden payload and holds no grades or absences | REQUIRED |
| P-157 | Share as an 8-character code | `App/Sources/Sharing/ShareTimetableSheet.swift` | Only when the link is too long; the upload is announced | M2 | Nothing is sent before the student agrees; a failed upload can be retried | REQUIRED |
| P-158 | Export picture and PDF | `App/Sources/Timetable/Export/ExportSheet.swift` | Same views and date ranges | M2 | A one-week PDF shows every lesson of that week in the chosen view | REQUIRED |
| P-159 | Export CSV, Excel and calendar | `Packages/TimetableUI/Sources/TimetableUI/Export/ExportPlan.swift` | Same content | M2 | For the golden databases the CSV and `.ics` equal the golden files | REQUIRED |
| P-160 | Import a timetable from a photo, scan or PDF | `docs/specs/AI_IMPORT.md` | File, paste or drop; same review step. Needs a text-recognition engine | not set | Cannot be written before an engine and an accuracy target are chosen | AWAITING EVIDENCE: owner decision; see [P1_OWNER_SUMMARY.md](P1_OWNER_SUMMARY.md); text recognition is proposed out of v1 in [specs/FLASHCARDS.md](specs/FLASHCARDS.md) |
| P-161 | Review and correct an imported photo | `App/Sources/Import/ImportReviewScreen.swift` | Picture and grid side by side | not set | Nothing is saved before Approve | AWAITING EVIDENCE: owner decision; see [P1_OWNER_SUMMARY.md](P1_OWNER_SUMMARY.md); text recognition is proposed out of v1 in [specs/FLASHCARDS.md](specs/FLASHCARDS.md) |
| P-162 | Camera document scan | `App/Sources/Import/ImportCapture.swift` | None; use a file | – | Not applicable | MOBILE-ONLY: adapted to files if photo import ships |
| P-163 | Apple on-device model for clean-up | `App/Sources/Import/FoundationModelsNormaliser.swift` | None | – | Not applicable | MOBILE-ONLY: Apple system feature |
| P-164 | Find holidays by country (student tool 1) | `Packages/TimetableCore/Sources/TimetableCore/Holidays/HolidayLookup.swift` | Same sources, only on request | M2 | With a saved test answer, chosen holidays are added once; offline shows an error and changes nothing | REQUIRED |

### 4.13 Sync, plans and system features

| # | Capability | Mobile evidence | Intended desktop behaviour | Milestone | Acceptance test | Status |
|---|---|---|---|---|---|---|
| P-165 | Sync between devices | `Packages/TimetableCore/Sources/TimetableCore/Sync/SyncMerge.swift` | Optional account and Supabase; works without it | M3 | Two offline desktops that edit different tasks both show both edits after reconnecting | REQUIRED |
| P-166 | First sync choice: merge or keep one side | `App/Sources/Sync/CloudSyncViews.swift` | Same question at first sign-in | M3 | With data on both sides nothing is overwritten before a choice | REQUIRED |
| P-167 | Deletes and clean-ups after a merge | `Packages/TimetableUI/Sources/TimetableUI/State/DatabaseMutation.swift:140-161` | Same three clean-ups | M3 | A grade added offline to a subject deleted elsewhere is removed after sync | REQUIRED |
| P-168 | Unknown fields kept | `Packages/TimetableCore/Tests/TimetableCoreTests/Sync/UnknownFieldsTests.swift` | Kept through import, sync and export | M2 | A backup with an invented field returns it unchanged | REQUIRED |
| P-169 | iCloud sync | `App/Sources/Sync/CloudSyncController.swift` | None live; one-time import only, once mobile can export | M3 | The importer accepts representative CloudKit records and is safe to repeat | MOBILE-ONLY: replaced by Supabase sync |
| P-170 | Google Drive sync | `android/docs/GOOGLE_DRIVE_SETUP.md` | None live; one-time import of the device files | M3 | A sample device file imports twice without duplicates | MOBILE-ONLY: replaced by Supabase sync |
| P-171 | Free and Pro feature table | `Packages/TimetableCore/Sources/TimetableCore/Entitlements/Entitlements.swift` | Planner free on every plan; only themes and server generation differ, as locked for desktop | M3 | A Free account can use every planner row of this matrix except Pro themes | PROPOSED: mobile plan would also limit timetables and exports |
| P-172 | Pro marker in Settings | `App/Sources/Settings/SettingsRootView.swift:265` | Shows the real plan from the server | M3 | Signed out shows Free; a test Pro entitlement shows Pro | REQUIRED |
| P-173 | "Statistics" Pro feature | `Packages/TimetableCore/Sources/TimetableCore/Entitlements/Entitlements.swift` | None | – | Not applicable | DEFERRED: only a name on mobile; no screen found |
| P-174 | Next lesson at a glance | `Packages/TimetableUI/Sources/TimetableUI/Widgets/NowNextPresentation.swift` | Native tray menu and tooltip: next-lesson line, Open Tabula, Quit | M0 | Tooltip and menu line name the same next lesson, room and start time as Today, also after midnight; Open Tabula and Quit work | REQUIRED |
| P-175 | Home and Lock Screen widgets | `WidgetExtension/Sources/TabulaWidgets.swift` | Tray menu from M0 (P-174). Optional "Now and Next" popover, decided at the visual checkpoint | M2 | If approved, the popover shows the same one of the five Today states as Today | MOBILE-ONLY: adapted to the tray |
| P-176 | Live Activity, Dynamic Island | `App/Sources/Widgets/LiveActivityController.swift` | Minutes left in the optional popover | M2 | If approved, in a lesson the popover shows the same minutes left as Today | MOBILE-ONLY: adapted to the tray |
| P-177 | Small always-visible Now & Next window | `Packages/TimetableUI/Sources/TimetableUI/Widgets/NowNextWidgetViews.swift` | Optional small window on top | M2 | It stays above other windows, closes with one click and is off by default | PROPOSED: closest match to a widget |
| P-178 | Add homework from anywhere (student tool 6) | `App/Sources/Intents/AddHomeworkIntent.swift` | Global hotkey and tray item | M2 | With another app in front, the hotkey opens quick entry; a taken shortcut is reported | REQUIRED |
| P-179 | "What's next?" voice shortcut | `App/Sources/Intents/AppShortcuts.swift` | Tray menu line, and a palette command | M0 | The next lesson can be read in the tray menu without opening the window | MOBILE-ONLY: adapted to the tray |
| P-180 | Apple Watch and Wear OS | `WatchApp/Sources/TabulaWatchApp.swift` | None | – | Not applicable | MOBILE-ONLY |
| P-181 | Focus filter | `App/Sources/Intents/ReminderFocusFilter.swift` | None | – | Not applicable | MOBILE-ONLY: quiet hours and quiet during lessons remain |
| P-182 | Silence this phone (Android) | `docs/specs/STUDENT_TOOLS.md:39-60` | None; the desktop never changes system sound | – | The app never changes the system's do-not-disturb state | MOBILE-ONLY |
| P-183 | Swipe gestures and haptics | `App/Sources/Tasks/TasksRootView.swift` | Context menu and shortcut for every swipe action | M2 | Each swipe action on mobile is reachable by right-click and by keyboard | MOBILE-ONLY: adapted |

### 4.14 Count

| Status | M0 | M2 | M3 | Not set | None | Total |
|---|---|---|---|---|---|---|
| REQUIRED | 65 | 94 | 4 | 0 | 0 | 163 |
| PROPOSED | 0 | 2 | 3 | 0 | 0 | 5 |
| DEFERRED | 0 | 0 | 0 | 0 | 3 | 3 |
| MOBILE-ONLY | 1 | 6 | 2 | 0 | 7 | 16 |
| AWAITING EVIDENCE | 0 | 0 | 0 | 2 | 0 | 2 |
| **All** | 66 | 102 | 9 | 2 | 10 | **189** |

The six student tools are rows P-164 (tool 1), P-111 (tool 2), P-092 (tool 3), P-149 (tool 4), P-094 (tool 5), P-178 (tool 6).

## 5. Gaps and assumptions

| # | Gap or assumption | Effect | Evidence that closes it |
|---|---|---|---|
| G1 | Nothing was run; behaviour is read from code | A bug on mobile could be copied as a rule | Walk through the main flows on a phone or emulator and compare with section 2 |
| G2 | ASSUMED: the golden files are enough to test a Rust core | Resolver and planner tests depend on it | Write one Rust test that reads a golden database and matches its plan; document the `.results.json` form |
| G3 | Whether golden files may enter this public repository | Tests may need own fixtures | Owner's yes, plus a check that all content is synthetic |
| G4 | Photo import: no engine, accuracy target or milestone | Two rows cannot be promised | OCR comparison on the target systems, including Slovak and Cyrillic text; owner decision |
| G5 | Share service reported as not deployed; not contacted | Short codes would fail for users | One successful upload and download against the live service |
| G6 | Reminders with the app closed | The core promise of reminders | Spike on Windows and macOS, as listed in the release test matrix |
| G7 | Row or field merge on the desktop | Lost edits; order of clashing day changes | ADR-0002 with a worked example and a two-replica test |
| G8 | Mobile cannot yet export from iCloud or Drive | M3 importers can use sample files only | A real export from a mobile build with sync on |
| G9 | Clean-up of old deleted records not found on mobile | Data grows; early clean-up could revive records | A retention rule in the sync contract |
| G10 | Data validation rules read only in part | Desktop could save what mobile refuses | Full read of `Packages/TimetableCore/Sources/TimetableCore/Model/Validation.swift` and a shared test list |
| G11 | Mapping of Apple symbol names | Some subjects could lose their icon | List of names the mobile picker offers, each mapped, with a visible fallback |
| G12 | Attachment types use Apple type names | Wrong file type on desktop | Mapping table to common file types, with a fallback |
| G13 | School year fixed to 1 Sep–31 Aug on mobile | Wrong absence and grade periods elsewhere | Decision with the new school-year design |
| G14 | Reuse of the mobile translations | Machine-made texts; Slovak review still open | Owner review, and a yes to publish the texts under the repository licence |
| G15 | Lists such as periods and topics merge as a whole on mobile | One device's edit can replace another's | Same decision as G7 |
| G16 | Mobile documents disagree with code in places: task tabs, wallpapers, list of record types, and a comment that hidden fields leave the editor | Wrong copy if the document is followed | Code is taken as the truth here; mobile documents to be corrected by their owner |

**Screens with no image viewed**

| Class | Why it matters |
|---|---|
| Tablet, landscape, two-pane | The nearest model for a desktop window |
| Empty states (tasks, exams, grades, absences, timetable, no search result) | Needed for every desktop view |
| Errors, denied permissions, loading, sync and backup conflicts | Needed for honest failure states |
| Changed or substituted lesson on Today; overlapping lessons | Hardest layouts |
| Ocean, Sunset and Pastel on a full timetable; very light or dark custom colours | Contrast |
| Increased contrast, very large text | Accessibility; images exist but were not viewed |
| Dark mode of onboarding, editors and most settings | Second appearance |
| Several editors, share, export, QR and reminder permission screens; other languages in detail | Images exist in part; not viewed |

They can be closed by viewing the existing mobile captures and by taking new ones from a test build with synthetic data.
