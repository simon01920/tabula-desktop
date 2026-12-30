# QA review: the production shell, Today and the lesson countdown

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed code or the concept).

**VERDICT: PASS WITH CONDITIONS** (C1 to C4 in section 4; all are small).

**FIDELITY: very high.** This is the approved screen, built: in all variants and both sizes the parts I measured sit within one pixel of the concept, and what differs is almost only real data and empty states.

**TASTE: good.** Calm, one blue, yellow only for now, no generic decoration. The one weakness is how many loud controls lead to "This comes together with notes."

## 1. Reviewed content

64 uncommitted paths under `apps/` on base `d491223`, branch `feature/shell`; unchanged at the end. SHA-256 over the sorted list (`<blob>  <path>`, deleted files as `deleted`, LF): `e4df245d822c240a61ce6e0fef65bc82aa72fec42a063a87432f0d49ca2cabd1`

## 2. Method and counts

- Built the debug app as the render check says and ran it with the five scripted instants. Own screenshots: 24 of Today (light, dark; solid light and dark in a lesson; 1440 × 900 and 1024 × 640), plus the other routes, settings, focus, narrow sizes, Slovak and the fallback font.
- Looked at each main picture beside its concept picture; measured 29 elements in the page.
- Contrast on the real pixels: text hidden, the background under every text read, the lowest value taken, in four variants and on every route.
- Real mouse and keyboard input on the real window (2560 × 1440, 125 %), Windows 11.

| Check | Result |
|---|---|
| `scripts/gates.sh frontend` | passed; 26 of 26 tests |
| `scripts/gates.sh rust` for the app | passed; 37 tests, 1 ignored |
| Render check | passed; 13 languages, 5 instants, frame, views, university, synthetic, elementary, empty; 51 tab stops |
| Script errors, remote resources | none; only the app's own origin and its command channel |
| Built program | never missing or blocked |

## 3. Side by side with the concept

**The same (within 1 px):** title bar 50, sidebar 252 and its rows, search field 440 × 34, "+" tile, title, current-lesson card 262 high with emblem, marker, bar and buttons, both columns, lesson rows, inspector 294 with its fields and buttons, radii, shadows, glass, backdrop; at 1024 also the smaller title, card 236 and sidebar 226. In solid the layout does not move.

| Difference | Class |
|---|---|
| Names, teachers, counts, exam title on two lines, one due task instead of two | real data |
| "No page yet" on ruled paper in the subject's frame, instead of a page preview | justified, **accepted**: the best idea in the build, it keeps the shape and colour of the concept |
| "Recent pages": one quiet card with a sentence and a button, instead of four covers | justified, accepted |
| "Period 3", "7 lessons", "08:00" | justified, accepted: existing translated texts and the system's time format |
| "Earlier today" under the list | justified, accepted: quiet, closed, and useful |
| "This lesson only" in grey with its reason below and no key letters | justified, accepted; the letters are not assigned |
| Starred and Years each show one row that explains itself | justified, accepted |
| Lucide icons | accepted: same weight; only the settings and notes icons look slightly different |
| Countdown shortens "Slovenský jazyk a li…" | accepted: the concept used a shorter invented name; the full name is in the accessible name and on Today |
| Absences always in the sidebar | small defect (S4) |
| Subjects in another order | real data; the student's order is respected when set |
| No caret and pages under a subject | justified until notes exist |
| Font where Inter is not installed | **defect** (C1) |
| At 1024 × 640 the "Years" row is cut in half by the countdown's line | small defect (S1) |

**The five instants:** right state, lesson, next lesson and inspector in each. NOW and the bar appear only in a lesson. The countdown appears only in the lesson and in the break.

## 4. Conditions

**C1. Bundle Inter** (`styles/base.css`, line 4). Inter happens to be installed on the development PC; on a normal Windows PC the student gets Segoe UI. I rendered that: the title is about 5 % narrower and looks heavier and blunter, names and numbers lose the even width of the concept, and all text sits one pixel lower. It is usable but it is not the approved look, and the owner would see a different app on another PC. Inter is under the OFL, which allows bundling; the content policy already allows the app's own fonts. It needs the owner's yes, the font file, and its licence text.

**C2. Zoom does not work** (`tauri.conf.json`). SHORTCUTS assigns Ctrl + and Ctrl − and calls zoom an accessibility need. Pressed on the real window: nothing happens, because the setting `zoomHotkeysEnabled` is off by default. So nobody can reach 200 % inside the app (WCAG 1.4.4). The layout itself is ready: at 200 % of 1440 and of 1024 nothing is cut and nothing scrolls sideways. *Fix:* turn the setting on; on Windows it needs no further permission. On macOS it needs one more permission, to be decided with that port.

**C3. Licence notices are missing** (`NOTICE`, `docs/PROVENANCE.md`). The header of `lib/shell/ResizeHandle.svelte` is exactly the one REUSE_MAP asks for. But NOTICE names neither AFFiNE nor Lucide, PROVENANCE has no row for either, and `lib/ui/icons.ts` names the ISC licence without its text, which the licence asks for. REUSE_MAP §10 wants the row **before** the commit.

**C4. The window opens at 960 × 640** (`tauri.conf.json`). The first thing the owner sees is the small form: no inspector, three subjects and "9 more", a cut "Years" row. The approved main picture never appears by itself. *Fix:* open at about 1280 × 800 (fitted to the screen). The inspector then docks.

## 5. Window: may the own title bar stay?

**Yes. Native decorations do not need to return on Windows 11.**

| Tried by hand | Result |
|---|---|
| Drag by an empty spot; double-click to maximise and back | works; the old size returns |
| Minimise, maximise, restore, close | works; close ends the program |
| Drag to the left edge, to the top, and away again | half screen, full screen, old size returns |
| Windows + arrows | works |
| Snap layouts with Windows + Z | the system's menu appears |
| **Snap layouts by resting on the maximise button** | **does not appear**; only our tooltip |
| Resize from right, top and corner | works, like a native window (the grip is at and just outside the border) |
| Smallest size | stops at 480 × 360; nothing cut |
| Maximised | respects the taskbar; the corner of the screen closes |
| Shadow, round corners | those of the system |

The missing hover menu is the only loss. It can be added later in Rust by reporting the button's area to Windows. Record it as known.

## 6. Accessibility

- **Contrast:** no text under 4.5:1 on any route in any variant. Lowest real text: white on the blue button and class mark, 4.82 in dark. (A script reading of 1.26 on a timetable tile came from text that is cut off and not visible.)
- **Never colour alone:** NOW is a word on a shape, overdue has icon and words, the last five minutes change shape and weight.
- **Keyboard:** 49 stops from the current sidebar row to Close, in reading order, each with a name and a visible ring in light, dark and solid. Sidebar and inspector shortcuts, F6, Ctrl+1 to 4, Ctrl+K, N and comma, Alt+arrows and Escape behave as SHORTCUTS says; focus returns.
- **Reduced motion and transparency:** honoured. Motion is short and rare.
- **Countdown:** 25 min at 24:59.999, 24 at 24:00, 6 at 5:00.001, 5 with the yellow shape at 5:00, 1 at 0:30: rounded up as specified. Spoken once at a change from lesson to break, not for the minutes. Not focusable. In the title bar when the sidebar is closed, as drawn.

## 7. Should fix

| # | Finding | Fix |
|---|---|---|
| S1 | Low windows: "Years" stays with its row cut in half under the countdown, because the fade was removed (`Sidebar.svelte`, `.ends`) | keep the fade when the list still overflows |
| S2 | "Show lesson countdown" (DESIGN_SYSTEM §8.20) is missing in Settings | add the switch |
| S3 | Sizes are fixed in px, while DESIGN_SYSTEM asks for `rem`. With a larger root font only part of the text grows and overlaps | choose zoom as the one way and say so in DESIGN_SYSTEM, or convert |
| S4 | Absences is a dead end when tracking is off: one sentence, no way to turn it on. DESIGN_PROPOSAL §2 shows it only when tracking is on | hide it, or explain where tracking is switched on |
| S5 | With dropping handled by the page (`dragDropEnabled: false`) nothing refuses a file dropped on the window. A simulated drop did nothing, a real one was not tried | ignore file drops at the window until notes accept them; test by hand |
| S6 | On Today nine controls lead to a "coming" page, among them two blue main buttons | honest, and asked for by the brief. Say more precisely what comes ("Notes are the next step. Here you will find all pages of Biology."); "This comes together with notes" reads oddly under a subject's name |
| S7 | In the boxed switch (Settings) the chosen part differs only by a pale fill, about 1.5:1 | weight 600 for the chosen part, with its width reserved |

## 8. Code

- Svelte 5 is used correctly: derived values, no state set in effects except the documented fold, cleaned-up timers, attachments. Components are small and typed; "disabled with a reason" is solved once and well.
- **Tokens:** 62 of 62 values equal DESIGN_SYSTEM in light, dark and solid.
- **Permissions:** exactly six window permissions beside the app's own commands. The changed test compares the full set, so a seventh would fail it. The six are what a title bar needs.
- **Content policy** unchanged; no inline script, no remote address.
- **Texts:** 53 new, all through the text layer. Slovak and Czech read well. Better: "Nedávne stránky" for "Posledné stránky" (which can mean "the last pages"), in Czech "Nedávné stránky"; "2 z 5 hotové" for "hotové 2 z 5".
- **Tests** are meaningful: rounding at the borders, breaks after a cancelled lesson, folding, contrast computed from the token file.
- Notes: the frame and Today each ask for the same day every five seconds; one shared source would do. The minutes can lag the clock by up to five seconds, while §8.20 says "on the full minute".

## 9. Other routes

Timetable, Tasks, Exams and Absences work inside the shell in light and dark, with their old layout on the new tokens; their redesign is the next step. Subject, All notes, Starred, Years, Trash, Search and New page open a page that says it is coming. No dead control found.

## 10. Not checked

- The countdown over real passing minutes: the scripted clock stands still, so changed times were fed into the app's answers.
- Screen readers, Windows contrast themes by eye, a second monitor, other scalings than 125 %, Windows 10, macOS.
- Cost of the blur on a weak graphics chip.

## 11. Re-review, 2026-12-30

**FINAL VERDICT: PASS.** C2, C3 and C4 are fixed. C1 (bundling Inter) waits for the owner and stays open. One new finding, R1, does not block this commit.

71 uncommitted paths (`apps/`, `NOTICE`, `docs/` without reviews) on base `d491223`; SHA-256 over the list as in section 1: `6586f87c0d48b7373f3052ce094e3914ce8e8646ce0e31ceaf7222d1e6cb1dc3`

Gates: frontend passed (26 of 26), Rust for the app passed (37, 1 ignored), render check passed (all 13 lines, 50 tab stops). The built program was never missing.

| Item | Result |
|---|---|
| C2 zoom | **Fixed.** With real keys on the real window: five times Ctrl + gives 200 %, clean, nothing cut; Ctrl + 0 resets |
| C3 notices | **Fixed.** NOTICE carries AFFiNE (MIT, with the MPL note), Lucide 1.57.0 (ISC) and Feather (MIT) with copyright lines and texts. The eleven icons named as Feather's are all on Lucide's own list, and none is forgotten. The 29 names in PROVENANCE match the icon file. Both rows have the table's seven cells. Public-safe |
| C4 opening size | **Fixed.** Opens at 1280 × 800 with the inspector docked. "Kept on screen" is set in the configuration; not tried on a smaller screen |
| S1 low sidebar | **Fixed.** From 640 px up everything fits and Years is whole; below that the list scrolls and ends in a fade above the countdown. The row and the footer are never covered |
| S2 countdown switch | open, as agreed |
| S3 px or `rem` | zoom now works; DESIGN_SYSTEM still asks for `rem` and should say which way counts |
| S4 Absences | **Fixed.** Hidden with tracking off, shown with tracking on |
| S5 file drop | **Fixed.** A file dragged over or dropped is refused (simulated events) |
| S6 texts | **Fixed.** Each "coming" page says what will be there; Slovak and Czech corrected |
| S7 chosen part of a switch | **Fixed.** Weight 600, no jump in width |
| Minutes on the full minute | **Fixed** in code: the next question is timed to the minute |
| Fidelity | No regression at 1440 in light and dark. Only change: the Absences row is gone while tracking is off |

### The countdown against its specification

DESIGN_SYSTEM §8.20, DESIGN_PROPOSAL §2, §4.14 and §11 and UX_PRINCIPLES rule 6 agree with each other and with the owner's choice. The built row matches in anatomy (48 high, emblem 18, 13 px, line 3 px), states, rounding, folding, collapsed form, one announcement per change, no interaction, and absence before school, after school and on a holiday.

| Mismatch | Right side |
|---|---|
| The accessible name also says "ends 10:45"; the specification does not | the build: useful and short. Add it to §8.20 |
| Below 600 px the collapsed form in a break drops the word "Break" | the build, for lack of room. Add it to §8.20 |
| Hidden in focus mode, in full screen and by a switch: not built | the specification; due when those exist |

### DECISIONS, the two new rows

Four cells each, public-safe, true to the quoted words. The rules about keys and about not depending on a paid feature stand under "Effect" and are the lead's, not the owner's; that is the right column.

### New finding

**R1, should fix before a release.** Zoom goes further than the title bar can follow. At 400 % in the opening window (320 px of layout width) the search button covers the back button, and the bell lies on the search button. WCAG 1.4.10 asks for exactly this width. *Fix:* below about 440 px hide back and forward (their keys stay), and let the countdown keep only its ring.
