# QA review: W6 read-only planner interface

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: REJECT.** Two small, blocking defects, both in timetable cells with overlapping lessons: a lesson can be missing from the grid without any sign, and the second lesson of a cell cannot be reached by keyboard. Everything the M0 fixtures contain is shown correctly; acceptance criterion 3 is met, and criterion 1 as far as tested (section 3). A re-review can be limited to the fixes.

## 1. Reviewed content

Uncommitted working tree on base `0c8735f`. Hashed at the start and at the end: unchanged.
SHA-256 over the list below (`<blob>  <path>`, LF): `cdc50bffb2f14deb98b2a44cf38021043f76df92dec797e28ee5823733d25ef4`

```
47af8f85970041d98b522a7a4cfd86ac581a0cf0  apps/desktop/eslint.config.js
4043cd5846dff932dc2950fd74201fcd6307d172  apps/desktop/src/app.css
d3d6ab744d6ef84319c58fb6f97d5d4e078653c3  apps/desktop/src/app.html
55de9c91d618baab1661671c1537d7f1978b3454  apps/desktop/src/lib/i18n/core.ts
29660111ca8b99a97a4a5d2246873089d968be93  apps/desktop/src/lib/i18n/desktop.json
0b9e2f649b9a29b57f9b6d89f493eece093b0dc7  apps/desktop/src/lib/i18n/index.svelte.ts
931a02f9c39b7d0e39e1516a2a82bf672a47c86f  apps/desktop/src/lib/i18n/mobile.json
860051532fe35a2bc0a8a254c1367ae94af65b1e  apps/desktop/src/lib/views/Absences.svelte
ad37162c53897526e61094b54f90c1d9f2e7c7ce  apps/desktop/src/lib/views/Exams.svelte
b90757375e3469f6e5ae51b8800eee2016b881c6  apps/desktop/src/lib/views/Failure.svelte
cf1c05717e52f12be675892d6ec35ca82cbe0eeb  apps/desktop/src/lib/views/LessonButton.svelte
6200965c2c99dacf05e46276d83c4012e8de489a  apps/desktop/src/lib/views/LessonPanel.svelte
9c16acba1a1cf397168696c5092bfd4548f8504b  apps/desktop/src/lib/views/Panel.svelte
3ca5c5472f63dcd6517e0863c7fd6ac0928c2fba  apps/desktop/src/lib/views/Subject.svelte
323b5d9f54dce5ca6678ab608804a2879974652b  apps/desktop/src/lib/views/Tasks.svelte
d55a9ebe9b208602c6466a2ec11276dc5600c5c4  apps/desktop/src/lib/views/Timetable.svelte
012313719b1718960328f0ba4a53b4c46d5ba9b7  apps/desktop/src/lib/views/Today.svelte
2fa833097b5be12cff9c94c2185ea847aab57e96  apps/desktop/src/lib/views/format.ts
c6f6c493e06de55c2d107495c76b09b8aae51aab  apps/desktop/src/lib/views/load.svelte.ts
bf991d03f265d7397d803fc3aabbbbd4dc4baa95  apps/desktop/src/lib/views/logic.ts
3061b7b16148f82b2c0c321fa0caf65adb4afb37  apps/desktop/src/lib/views/nav.ts
88184864c7d34f50316252b19632440047ce75a4  apps/desktop/src/routes/+layout.svelte
e300056ee10b819d4acccfbb655bcb6839077abd  apps/desktop/src/routes/+layout.ts
00aca1a6bedf6a8decb4abf54895a76368952d93  apps/desktop/src/routes/+page.svelte
ef1e426335437653e50a63f784960bcda92cd045  apps/desktop/src/routes/absences/+page.svelte
f555345b0d1a72d205ce747a1359a77ef97ba198  apps/desktop/src/routes/exams/+page.svelte
074a2d989a5c33978f5085ef1669a9f814853767  apps/desktop/src/routes/tasks/+page.svelte
cb24839d99b5e95c1e3d9d19de9d637a6cd70512  apps/desktop/src/routes/timetable/+page.svelte
acafd42afb90c1f1becb9b606a34c59c6b9fa51f  apps/desktop/tests/logic.test.ts
e4dc7c2effb9e60cd79380df0a154f8bf2681e2c  apps/desktop/tests/render-check.mjs
```

## 2. Method

Windows 11 x64. The working tree was copied to `.work/qa-w6/snap` and built there as a debug app **with its own identifier**, so neither the single-instance lock nor the local profile was shared. That app was driven through the WebView2 debug protocol with scripts written for this review (`.work/qa-w6/*.mjs`). Three synthetic databases were added to the copy only: empty, very long names, overlapping lessons. The copy, its build and its profile were deleted afterwards; the scripts and screenshots remain. The author's screenshots were used for looking only, not as evidence of correctness.

## 3. Evidence

| # | Check | Result |
|---|---|---|
| 1 | `gates.sh frontend` | passes |
| 1 | `node --test tests/*.test.ts` | 6 of 6 |
| 1 | `render-check.mjs` (run in the copy) | passes, about 65 s |
| 2 | Five instants against `scenarios.json` | 5 of 5: state, current and next lesson. Minutes: 45 to go, 25 left, 5 to go. Overdue 1, 1, 1, 1, 9; due today 1, 1, 1, 1, 0; next exam in 9 days, none in the holiday |
| 2 | Grid cells against the mobile results | **81 lessons in four weeks, 0 differences** (secondary 60, university 21): subject, room, teacher, day, column, cancelled state. For secondary also span and the presence of a badge on every lesson that is not `scheduled` |
| 2 | Special cases | Week B, then A, B, A forward; back to 28 Sept. The holiday week shows the holiday name on Thu and Fri and 18 lessons. Cancelled, changed, added and two-period lessons are right in both orientations. University: missed lessons marked; all 12 absence rows and the total of 7 equal the mobile results |
| 2 | Week, Day, Tiles, List | 30, 7, 30, 30 lessons, one current each |
| 3 | Badge priority | The interface shows the first badge of the core's ordered list. The fixtures show tasks before change (Thu, period 2) and cancelled with strike-through and ✕. No fixture has absent or exam together with a lower badge, so those pairs were only read in code. Overdue has ⚠ and a word |
| 4 | Arrow keys, every cell as a start | Grid 39 of 39 in both orientations; Week 30, Day 7, Tiles 30, List 30, all reachable, one tab stop. **With overlaps: B1** |
| 4 | Enter, Space, Escape | Dialog opens with focus on Close; Escape returns focus to the cell, also after a data refresh. No trap. Focus ring on every stop |
| 4 | Accessibility tree | `navigation`, `main`, headings, native table with row headers. Lesson cells announce day, period, subject, room, state. Dialog: modal, named by the subject. `lang` follows the language |
| 5 | Contrast of rendered text | **8,614 text nodes, 0 under 4.5:1** (light and dark; 3 fixtures, 4 instants or databases; all views, lesson dialog, grades, absences) |
| 5 | Text on all 48 palette colours | 0 failures; lowest: grey `#757575` 4.61, `#00897B` 4.86, `#D81B60` 4.95 |
| 6 | 1024×640, 800×600, 600, 560, 480×360, 512×320 (= 200 % zoom of 1024×640), English and Slovak | No sideways page scrolling with fixture data; S1, S2, S3 are the exceptions found |
| 7 | `mobile.json` against the owner's catalogue | **131 keys, 262 texts, all identical** (all checked, not a sample). The 18 desktop keys do not exist in the mobile catalogue |
| 7 | Plurals 0, 1, 2, 4, 5, 21 in Slovak; 0, 1, 2 in English | right in all 7 plural texts |
| 8 | 400 route switches | heap 3.10 → 3.47 MB, DOM nodes 1,637 → 1,637, listeners 32 → 32, open timers 0 → 0 |
| 8 | 400 timetable view switches | 3.45 → 3.66 MB, flat in the second half |
| 8 | Every command answers with a typed error | Alert on all four pages and in the dialog, never blank, no exception; recovers at the next refresh; keeps the last data beside the alert |
| 8 | Running clock over a lesson end | Today changes from in-lesson to break within the 5 s refresh |
| 9 | Read-only | Only typed commands are called, and only view choices and the language go to `localStorage`. Observed requests: `ipc.localhost` and the app's own origin only |

## 4. Blocking findings

**B1. The second lesson in a grid cell cannot be reached by keyboard** (WCAG 2.1.1). Lessons that share a cell get the same `data-cell` value. `arrowTarget` ignores a cell at distance 0, and all but one cell have `tabindex="-1"`. In the overlap database, English on Monday period 1 and on Tuesday period 2 were unreachable in the grid.
*Fix:* let ArrowUp and ArrowDown (or Left and Right) step through lessons of the same cell before leaving it, for example with a fifth `data-cell` value for the lane. Give the "+N" button a `data-cell` too. Add a unit test with two entries in one cell.

**B2. With four or more overlapping lessons the grid hides one silently.** `Timetable.svelte`, snippet `stack`: "+2" always opens `cell.lessons[2]`. With four lessons in one slot the fourth appears nowhere in the grid. The button is also announced only as "+2".
*Fix:* show all lessons of the cell (simplest for a disposable interface), or let the button switch to Day for that date. Name the button, for example through a plural text.

Overlaps are not an edge case that the design excludes: `DESIGN_PROPOSAL.md` §4 describes them, and the mobile core reports them as conflicts.

## 5. Condition for the commit

**C1. Provenance row missing.** `docs/PROVENANCE.md` has no row for `apps/desktop/src/lib/i18n/mobile.json`. Its own rule asks for the row before the commit, and `PLAN.md` W6 says "provenance recorded". Add source, mobile revision, "owner's own work", and "131 keys, English and Slovak only".

## 6. Should fix

- **S1. Subject code cut or covered at 600 to about 760 px.** At 600 px 9 of 30 codes are cut ("M…", "C…") and 11 are partly under the badge; at 720 px 0 and 10; at 760 px 0 and 2; from 800 px none. `DESIGN_PROPOSAL.md` §4 says that the three-letter code always stays and the emoji goes first. Hide the emoji and the teacher under about 90 px column width (container query), and keep the badge off the first line.
- **S2. Long subject names make Tasks scroll sideways.** The subject filter grows with its longest option: 61 px too wide at 600, 173 px at 480. `select { max-width: 100% }` and `min-width: 0` on its label.
- **S3. Doubled root font size:** in Week, 30-minute lessons overlap their own lines (87 clipped text lines), because the scale is fixed at 2 px a minute. Make the scale depend on `rem`. Real 200 % zoom is not affected.
- **S4. English sentence in the Slovak interface.** The error shows "Údaje sa nepodarilo načítať. The data file is damaged." Translate by `error.code`; do not show `error.message`.
- **S5. The live region is too talkative.** The whole Today card is `aria-live`, and the minutes text changes in it once a minute, so a screen reader is likely to speak every minute of a lesson. Announce only the state and the lesson, in a small separate region.
- **S6. Window title.** It is always "Tabula Desktop (scaffold)", and SvelteKit's announcer speaks exactly that after every navigation. Set a translated `<title>` in each view.
- **S7. Free cells** announce only "Free period", and are buttons that do nothing. Add day and period to the label.
- **S8. Fast clicks are lost.** Three quick clicks on "next week" moved one week, because the target is computed from the last answer. Compute from the requested date.
- **S9. Empty state test uses the real profile.** See section 8.

## 7. Notes

- Below 600 px "Grid" stays marked as pressed while the list is shown.
- Failures of the secondary calls (absences in the navigation, subjects of the filter, bring list) are not shown.
- Cancelled lessons keep the full fill; the proposal says muted. The state is clear without it.
- The detail line prints a space before the colon ("Canceled : Time changed").
- The table has no `grid` role. In a screen reader's browse mode the arrow keys then belong to the screen reader; the content stays readable. Decide this for the production grid.
- Day labels do not stay fixed while the periods scroll sideways; the proposal asks for it. Production.
- Svelte practice is good: derived values throughout, raw state for answers, keyed lists, one effect with full cleanup and protection against late answers.

**Slovak texts for the owner** (correct unless noted): "zostáva 2" (`absences.line.under`) and "Zostáva 2 min" (`today.left`) should strictly be "zostávajú" for 2 to 4. "Na dnes nič nie je." is understandable but bare; "Na dnes nemáš nič." is more natural. "Týždeň od po 26. 10." reads badly: the text is the owner's, the weekday comes from the interface, so leave the weekday out there.

## 8. Direct answers

**Wire the tests into the gates?** Unit tests: yes, now. Add `step node --test apps/desktop/tests/*.test.ts` to `frontend()`; it takes under a second and needs no dependency. Render check: not in the default gates, because it needs Windows, a built debug app and a free single-instance lock. Make it a separate group (`gates.sh render`) that builds first, and run it in the Windows CI job once it no longer touches the real profile.

**The empty-state run and real data.** With `TABULA_FIXTURE` empty the app opens the real local profile for writing: it creates or migrates the database and would write a daily backup after a minute. It could therefore have touched real data, and its screenshots could have shown it. The profile on this machine is a small database created the same day; its content was not opened for this review. No released version exists, so real planner data is unlikely. Also, **every** render-check run clears `localStorage` of the real WebView folder. Safe way: add an `empty.database.json` fixture and use `TABULA_FIXTURE=empty`; this was tried here and needs no code change. Better still, also build the test app with its own identifier, as in this review. With the empty fixture every view shows one sentence.

**Content security policy messages.** Harmless, as claimed. (a) SvelteKit asks for its own `version.json` on focus and when the window becomes visible; `pollInterval: 0` does not stop that. Add `'self'` to `connect-src`: in the built app that is only the bundled files. (b) The announcer's inline style is replaced by `app.css`. To silence it, allow exactly that style with its hash and `'unsafe-hashes'` in `style-src`; leaving it is also fine. Do not use `'unsafe-inline'`.

| Known defect or missing data | Judgement |
|---|---|
| Holiday end date | M1. Criterion 1 asks for the state and the next lesson; both are right |
| Faint now-tick in Week | M1. Ring and "Now" label mark the lesson; on a red subject the tick nearly disappears |
| Long names cut in Tiles | M1. Full text in tooltip, label and dialog |
| Detail modal, never docked | M1 (inspector) |
| Elementary opens Grid; default view, density, shown fields | M1. The data has them, so the commands should return them then |
| CSP messages | M0 if cheap, else M1 |
| Empty run on the real profile | **M0** (S9) |
| School-type wording, moved lesson's usual time and room, attachments, sample data | M1. The change itself is named ("Room changed") |
| Not named by the author: the hour-cycle setting (`h24` in the fixtures) and the grade scale | M1. Times follow the system language, so an English (US) system shows AM/PM although the student chose 24 hours; percent grades have no "%" |

## 9. Not checked

- A real screen reader, Windows contrast themes, the Windows text-size setting, real WebView zoom (512×320 stood in for it), a physical keyboard (keys were sent through the debug protocol).
- Sleep and wake, midnight, and a change of time zone while running.
- A physically disabled network. The requests were observed instead; none left the machine.
- macOS and Windows on ARM.
- Dialog contrast for tasks and exams, and increased-contrast mode.

Left behind: about 19 `tabula-fixture-*` folders with synthetic data in the system's temporary folder. Most or all come from this review, whose runs ended the app by force; they were not deleted, because another review ran at the same time and their origin could not be proven.

## 10. Re-review (2026-12-30)

**VERDICT: PASS.** B1, B2 and C1 are resolved, and no new blocking finding was found. N1 and N2 below are small and can follow later in M0.

Content: the list of section 1 plus `scripts/gates.sh`, 31 files, unchanged from start to end of the re-review. SHA-256 over `<blob>  <path>` (LF, sorted by path): `a707796b6aaff360a301e1c5f6c6fee9027095a700854ba5da06b3fea5309c90`. Changed or new since the first round:

```
85a5d67f5b6d2f2b99d4029d8e84a6203900170d  apps/desktop/src/app.css
5f0a816d335bfd1ec80274ab33e174762a008e8a  apps/desktop/src/lib/i18n/desktop.json
ff166d26a8865a3a2ac4f00e1daf7d30aa025b0d  apps/desktop/src/lib/views/Absences.svelte
e6dad211f7d207d251dd474ee46f12e8d3e7b66b  apps/desktop/src/lib/views/Exams.svelte
955d8fd63f2f41eba6a12603e6d73aa9702b571d  apps/desktop/src/lib/views/Failure.svelte
d25ae186a02ea91bb80a6a17a0852828ca37e612  apps/desktop/src/lib/views/LessonButton.svelte
c4fd97e312788f25d6d0a901ab9de8d7d663368c  apps/desktop/src/lib/views/Tasks.svelte
c4794f7cd3f0403a233f57a2694c17f2d5c8a820  apps/desktop/src/lib/views/Timetable.svelte
2d828013e6de74eaded3d2906d24f8ddc437a1d0  apps/desktop/src/lib/views/Today.svelte
c6ff239ff55b21a03e4621dd21069bc4392fd33c  apps/desktop/src/lib/views/format.ts
d800ab9d3a8326f385577ea863363d4eccd93978  apps/desktop/src/lib/views/logic.ts
d005e9fe3ab38ff5eac6ca9e0745d2e9a2f9daf6  apps/desktop/src/lib/views/nav.ts
237f370ebeff7d5add405b5c0749dd3495fb49c3  apps/desktop/tests/logic.test.ts
bc1474fb5acdd8663828b3ce6a8bad7c8242e5e9  apps/desktop/tests/render-check.mjs
6846d96e7b8f3eda4ff7a97ef6be1b1881e833c3  scripts/gates.sh
```

Method as in section 2: a fresh copy of the working tree, built with its own identifier. The overlap database was new: two, three, four and seven lessons in one slot, and a two-period lesson overlapping a single one.

| Finding | State | Evidence |
|---|---|---|
| B1 keyboard in stacks | **RESOLVED** | 52 of 52 cells reachable with arrows in both orientations, one tab stop. Down walks the seven lessons in order, Up walks them back and leaves the stack. Enter on the seventh opens it, and Escape returns to it. Every stacked lesson announces day, period, subject, room and state |
| B2 hidden lessons | **RESOLVED** | 43 of 43 lessons drawn in both orientations and in Week |
| C1 provenance | **RESOLVED** | row present with source, commit and licence |
| S1 subject codes | **RESOLVED** | 600, 640, 680, 720, 760, 800 and 1024 px, both orientations: 0 cut, 0 under the badge |
| S2 long names in Tasks | **RESOLVED** | no sideways page scrolling at 1024, 600, 512 and 480 px |
| S3 Week scale | **RESOLVED** | 0 clipped lines and no overlapping blocks at 1024×640, at 512×320 (stands for 200 % zoom) and with a doubled root size at 1024×640 and 800×600. The now-tick stays at the right place (0.44 of the lesson) |
| S4 Slovak errors | **RESOLVED** | all 9 error codes in Slovak; an unknown code gives the general Slovak sentence |
| S5 live region | **RESOLVED** | running clock, 135 s over a lesson end: exactly one change, at the end of the lesson. See N2 for the words |
| S6 title | **RESOLVED** | translated title in every view and after a language switch. The announcer speaks the new title after each navigation |
| S7 free cells | **RESOLVED** | no longer buttons; "Monday, Period 7, Free period", with a focus ring |
| S8 fast clicks | **RESOLVED** | three clicks forward moved three weeks, five back moved five, also after "Today" |
| S9 empty state | **RESOLVED** for planner data | `TABULA_FIXTURE=empty` works in a temporary store; each view shows its sentence. Rest: the render check still clears the interface settings (`localStorage`) of the normal WebView folder. Harmless today; build the test app with its own identifier before anybody uses the app daily |

**Row height with crowded slots.** At 800×600 with days as rows, the rows are 90, 136, 191, 56 and 320 px high for 2, 3, 4, 1 and 7 lessons; no lesson is lower than 44 px and nothing is clipped. With periods as rows, the tallest is 385 px. The page is then about two windows high (1,113 and 1,273 px) and scrolls vertically only. Usable; seven in a slot is an extreme case.

**Gates.** In the copy, without `node_modules`, `build` or any Rust output, `bash scripts/gates.sh frontend` passes and runs the unit tests (8 of 8) between `check` and `build`. The render check passes in the copy, all ten groups.

**Regression, reduced.** Five instants 5 of 5. Cells 81 against the mobile results, 0 differences. Contrast: 1,052 text nodes in light and dark, 0 under 4.5:1.

### New findings (should fix, not blocking)

- **N1. Week hides the codes of crowded slots.** With three or more lessons side by side the code is cut or gone; with seven the blocks are 17 to 27 px wide. The grid's rule for narrow cells does not apply there, because `.block` is not a size container. Add `container-type: inline-size` to `.block`. That solves three or four lanes; seven need the grid or Day. The full text stays in tooltip, label and dialog.
- **N2. The spoken status misleads when the next lesson is on another day:** "No more lessons today: Anglický jazyk", "Holidays: Slovenský jazyk a literatúra". Leave the lesson out for after school, day off and holiday, or say "Next lesson" before it.

### Notes

- Two lessons that overlap only partly share one wide cell, so a single lesson in period 5 is drawn across periods 4 and 5. Its label is right.
- The gap between emoji and code has disappeared (cosmetic).
- The holiday end date stays open on purpose; M1, as judged in section 8.
- During one run the app's process stayed alive after its web view had gone, and a new start was then handed to that invisible process. Another instance was being started and stopped at the same time, so the cause is unknown; the same steps passed when repeated. For the reviewer of the window code: check what happens when the web view process ends.

**Clean-up.** The 19 temporary folders of the first round were proven to be from this review (their creation times match its scripts one by one) and are deleted, as are this round's folders, build, copy and profile. 23 folders created between 04:47 and 04:49 belong to somebody else and were left.

**Not checked:** as in section 9.
