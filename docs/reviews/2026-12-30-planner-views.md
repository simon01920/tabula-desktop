# Review: Timetable, Tasks, Subject, Exams and Absences, with editing

Date: 2026-12-30. Reviewer: independent QA; wrote none of the code. Scope: the uncommitted work in `apps/desktop` on `feature/shell`, on top of `1064fcb`. No code was changed and no test was added.

**VERDICT: PASS WITH CONDITIONS** (C1 to C5; all are small).

- **FIDELITY: very high.** In the views the owner approved, sizes, positions, colours and type match the concept; what differs is data, or is listed in section 4.
- **TASTE: high.** Calm, one signature (the yellow "now"), nothing generic. Cut text in two extra timetable views and one raw system drop-down fall below that level.
- **EDITING: good.** Every flow works and everything can be undone. One setting has no effect, and the focus is lost after some actions.

## 1. Conditions

| # | Where | Problem | Fix |
|---|---|---|---|
| C1 | `Exams.svelte`, inspector: `<Month {today}>`; `ui/Month.svelte:20` | **Exams breaks when the answer for today is not there yet, or fails.** Loaded directly, the page stays blank every time (9 of 9; `RangeError: Invalid time value`). With an unreadable data file, Today says so, but Exams throws. `today` is `""` and the calendar computes with it. A normal start opens Today first, so students meet it only after a reload or with damaged data | draw the month only once `today` is known, as Timetable does; add a render check that loads each route directly |
| C2 | `Absences.svelte`, `AbsenceSettings.svelte` | **"What is counted together: All subjects" does nothing.** It is saved, but the page still shows limits, bars, "over the limit" and the warning per subject. On the phone this choice shows one total and no limits. It is the default for elementary and secondary schools | read the mode from the settings form and build DESIGN_SYSTEM §8.24 "Counting overall": the total, one row per subject, no bar, state or warning |
| C3 | `desktop.json`, `absences.state.under` | The approved wording is "3 more **allowed**"; the app says "1 more before the limit", also in Slovak ("Do limitu ešte 1"). The owner has not changed it | use the approved words; the proposal stays open as choice 9 |
| C4 | `LessonTile.svelte`, with `Timetable.svelte` and `WeekByTime.svelte` | **Text cut through the middle.** "Tiles": all 30 lessons at 1440 × 900. "Periods in rows": 29 of 30 at 1440 × 900. "Times": the seven short lessons at 1024 × 640. The checks miss it, because the line shrinks inside itself | hide teacher, then room, by the height of the tile (container query); in the check compare each line's own height with its content |
| C5 | `Toast.svelte`, `LessonDetails.svelte`, `ExamPage.svelte` | **The keyboard focus falls to the start of the window** when the used button disappears: Undo in the toast, "Cancel this lesson", "Delete exam" | toast: focus the new toast or go back to where the focus was; inspector: the next action; deleted exam: the list |

## 2. Should be fixed soon

- **S1. A false sentence before saving.** "Open sessions of this exam are replaced" also appears for a new exam without sessions, when another exam of the same subject has some (`hasOpen` in `Exams.svelte` compares subjects). Ask for the sessions of that exam.
- **S2. Revision plan without months.** The tiles read "22 Thu, 6 Fri, 19 Thu" for October and November. Add the month to the line when it changes.
- **S3. Toasts that do not say what happened.** Cancelling a lesson: "Changed for this day". Restoring one whose room is still changed: "Back to the usual timetable". Adding a grade: "Exam marked done", without the grade.
- **S4.** "No lesson of this day has begun" also appears when the lessons that began are already marked. Say "No other lesson to mark".
- **S5.** The period choice under Grades is a system drop-down with a hard outline between glass controls, and it is not in the drawing. Use a chip with a menu.
- **S6.** Lesson rows on the subject page react to the pointer and take the focus, but do nothing and have no role. Let them open the lesson, or make them plain.
- **S7.** A lesson with homework *and* a changed room shows only the homework sign (Thursday, second period). The order comes from the core. A changed room matters more on the day: raise it with the core's owner. The spoken label has both.
- **S8.** In a low window the dialog gets a thick system scroll bar that squares off its corner, and Save is out of sight. Use the thin bar and keep the buttons visible.
- **S9.** A refusal of the limit dialog goes only to the toast, which lies behind the dialog and cannot be reached. Show it in the dialog.
- **S10.** A very long word in an exam's title is cut without "…" on the next-exam card.
- **S11.** Revision sessions in Tasks look like ordinary tasks named "alkény". Show the type.
- **S12.** "Canceled" (from the mobile texts) stands beside British spelling elsewhere.

## 3. The questions of the brief

| Question | Judgement |
|---|---|
| "⋯" menu on Timetable (Day, Tiles, List, periods in rows) | **Accept, and tell the owner.** The views exist on the phone, and the menu is the quietest place. It moves the header by 43 px. Tiles and rows need C4 first |
| Pencil beside the subject's name | **Accept**: the only way to edit; quiet |
| "No page yet" covers | **Accept**: honest, and keep the shape of the drawing |
| No reminder and no "Written in" on tasks | **Accept**: no data |
| Board without dragging | **Accept**: dragging is not specified. Change the date in the dialog |
| Lessons under "All pages" on Subject | not drawn; **accept until there are notes**, with S6 |
| Three numbers: missed, at the limit, over it | fine for now, as agreed |
| Date fields in the system's format | **Accept**: it is what students see in every other program. The rest of the app follows its own language |
| Many small calls | **No problem.** See section 6 |

## 4. Differences from the concept

I looked at my own screenshots of every view at 1440 × 900 and 1024 × 640, light, dark and both solid variants: the main ones at full size beside their concept, the others on contact sheets.

| Difference | Class |
|---|---|
| Names, counts, dates; no pages, flashcards, topic ticks, progress segments, lessons held, percent, "excused", grade scale, grade words | real data or no data; absent or disabled with a reason, as DESIGN_SYSTEM §8.25 asks |
| "Period 4" for "4th period"; "08:00" for "8:00" | texts and format shared with the shell; accepted |
| Nothing selected when Timetable opens; drawn with a lesson selected | accepted |
| Next exam: "Open exam" and "Plan revision" for "Revise alkény" | accepted: nothing knows which topic is next |
| "Edit task", "Edit exam", "Mark done" added; "Delete" in red | accepted: needed for editing |
| Dates of the period with a settings sign for the term switch | accepted: the data covers one period |
| "⋯", pencil, lesson rows, period choice, wording | sections 1 to 3 |

Nothing is faked or hard-coded. The disabled topic circles look like live ones; the sentence below them helps.

## 5. Editing, by hand in the running app

| Flow | Result |
|---|---|
| Tick, untick, by Space | works; the row stays until the toast goes |
| Quick add | subject, day and type appear as chips **before** saving. Ten lines: four guessed right, six left without a subject, none wrong. A guess by the first word of a name can be wrong ("Úvod do …"); it is visible |
| Empty title, 3,000 characters, bad date, bad grade, end before start, no subject, no lesson | refused beside the field, focus on it, the text stays |
| Steps, priority, delete by key, Undo by toast | work; the focus moves to the neighbour |
| Changed meanwhile | the notice, "Now: …" and the kept text are right (shown with a prepared answer). In real use it is rare: when two windows change the *same* field, the later one wins without a word, as the command review accepted; Undo brings the other back |
| Deleted meanwhile | "Save as new" keeps the text |
| Lesson: room for one day, edit the change, cancel, restore, back to usual, new weekly lesson | work; editing keeps the ID of the change |
| Absent | disabled with its reason while tracking is off |
| Subject: name, colour | work |
| Exam: add, edit, delete, done, open again; grade; the same grade opens again; delete it; plan with preview | work; nothing is saved before "Use this plan" |
| Absences: add, remove, own limit, settings, tracking on and off | work, except C2 |
| Undo and redo by key | each run went back to exactly the starting data: tasks, timetable, exams, absences |
| Undone in part, nothing left, refused | honest texts (prepared answers) |
| Ctrl+Z in a text field or while a dialog is open | belongs to the field; changes nothing behind the dialog |

**Where it writes.** My build had its own identifier. After all runs no profile folder existed for it, and nothing in the real profile was newer than the start of the review. Writes go to the temporary store of the test data only.

## 6. Accessibility, speed, code

| Check | Result |
|---|---|
| Keyboard | 43 to 50 stops per page; everything reached, named and with a visible ring; no trap outside dialogs |
| Dialogs, menus, toast | focus stays inside, Escape returns it; F6 reaches the toast, which waits while focused. Exceptions: C5 |
| Contrast, measured in the app, four variants and the dialog with an error | nothing below 4.5:1 (3:1 for large text) |
| State without colour | limits, cancelled, changed, late: always a sign and words |
| Reduced motion | no animation. Otherwise only the toast and the dialog move, 0.16 s and 0.12 s, ease-out: right |
| 200 % zoom, 480 × 360 | nothing scrolls sideways; S8 |
| Target size | three small text links are 17 to 20 px high; acceptable inside rows |
| Long Slovak names | wrap or shorten; S10 |
| Slovak, all 240 new texts read | correct and natural, with proper plurals. Better: "O určitom čase" for "V čase" |
| One refresh, largest test data | Timetable 39 calls in 30 to 100 ms; Exams 22 in 25 to 40; Subject 25 in 30 to 100. With 177 absences and 160 grades: Exams 172 calls in about 115 ms, Absences 15 in 30. No long task when refreshing. One call per grade grows without limit; add the exam to the grade view when that command is next open |
| Svelte 5 | runes used correctly; no leftovers of the old syntax; stale answers are dropped. The `Details` fix is right: moving between pages always showed the right inspector |
| Removed files | nothing refers to them |

**Gates.** Frontend passed (32 tests). Rust for the app passed (70, 1 ignored). The full render check passed: 13 languages, five instants, frame (52 tab stops), views, editing, university, synthetic, elementary, empty. It ran as a copy with its own port, on my own build. No built program disappeared.

## 7. Not checked

A screen reader; macOS; real sleep and wake; the reload keys of the web view (simulated keys do not reach them); two real windows, since the app allows one; the eleven other languages beyond layout; the published web guidelines were not fetched, so that checklist was applied from knowledge.

## 8. Reviewed content

SHA-256 over `<blob>  <path>`, sorted by path, of all changed and new files under `apps/desktop`: `4c18aceb9eaa2140818c685a28c6959f934230608960abfdb26dc3c838c49728`.

## 9. Re-review (same day)

**FINAL VERDICT: PASS.** C1 to C5 are fixed, and so are S1 to S6 and S8 to S12. S7 (which sign a tile shows first) stays open with the core's owner.

| # | Status | Evidence |
|---|---|---|
| C1 | **RESOLVED** | seven routes loaded directly, once while the answer for today never comes and once while it fails: every page opens, no script error. When it fails, Today, Tasks, Exams and Subject say "Your data can't be opened" |
| C2 | **RESOLVED** | the page now reads the mode from the settings. Elementary test data (counted overall by default): "6 missed lessons", then one row per subject; no bar, state, warning or limit, also in the inspector and the settings dialog. University data switched to overall: the same, with lectures and seminars added together. The secondary data uses the same code; I did not open it in this mode. In this mode only the total stands at the top. That is honest: "at the limit" and "over the limit" would mean nothing |
| C3 | **RESOLVED** | "1 more allowed". Slovak is grammatical for every number: 1 "Povolená ešte 1", 2 to 4 "Povolené ešte 3", 5 and more "Povolených ešte 5" (with "hodina" understood). More natural would be the number first: "Ešte 1 povolená", "Ešte 3 povolené", "Ešte 5 povolených" |
| C4 | **RESOLVED** | no line is cut in Periods and Times at 1440 × 900, 1280 × 720, 1024 × 640 and 1024 × 560; short lessons keep the name and drop the second line. Tiles and "Periods in rows" are gone. **Day and List are clean and should stay**: List is also what a narrow window shows |
| C5 | **RESOLVED** | after "Cancel this lesson" the focus is on "Restore this lesson", then on "Edit the change"; after "Delete exam" on the heading of the list; after a deleted task on its neighbour; after Undo in the toast on the part of the window where it was before |
| S1 to S5 | **RESOLVED** | the note about replaced sessions appears only for an exam that has some; the month stands where it changes; "Lesson cancelled", "Lesson restored", "Grade added, exam marked done"; the message for marked lessons by source; the period is a chip |
| S6 | **RESOLVED** | a lesson row leads to its week, with the lesson chosen |
| S8 to S11 | **RESOLVED** | at 480 × 360 Save stays in view and the scroll bar is thin; a refused limit is shown in its dialog (by source); long words wrap (by source); sessions carry "Revision" |
| S12 | **Acceptable** | two English texts are overridden in `desktop.json`; the other languages are unchanged. Correct them in the mobile texts one day and drop the override |

**System drop-downs** remain inside the dialogs (subject, type, priority, day, week, period, lesson, limit, sessions, length), in the filter of Tasks and for the language in Settings. **A note, not a condition:** closed, they match the other fields; they work with the keyboard and with screen readers. Only the opened list looks like the system's.

**New, not blocking (N4).** After the last task of the list is deleted, the focus lands in "New task". There Ctrl+Z belongs to the text field, so it does not bring the task back; the button in the toast does. Put the focus on the heading instead.

**Gates:** frontend passed (33 tests), Rust for the app passed (72, 1 ignored). The full render check was not run, as agreed.

**App starts: four**, each with `TABULA_WINDOW_AT=second` and through the debug protocol only. No process of mine is left, and no built program disappeared.

Reviewed content, computed as in section 8: `0a78c4b9d93b78e73737547588467b8c51fa35535812ff8605ad67c25cfed384`.
