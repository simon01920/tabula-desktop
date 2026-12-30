# QA review: the design documents written from the approved concept

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content or the concept).

**VERDICT: PASS WITH CONDITIONS.** The values are faithful, the contrast table is right, and the text keeps the character of the concept. Four things must change before the document is used as the authority (C1 to C4): the countdown section contradicts today's owner decision, two sign-in states fail or evade contrast rules, the "reject on sight" list rejects approved screens, and several components the first milestone needs are absent without being named as open.

## 1. Reviewed content

Uncommitted files on base `4d2c9b2`, branch `feature/shell`; unchanged at the end. SHA-256 over the list (`<blob>  <path>`, LF): `dd9f37782ce92bf7779eb738682aec3ac0ff4c0f90a2540e4a399810edeab0dd`

```
697ccb29ff7f80734111facea0c75b369d5cb9c4  docs/DESIGN_LANGUAGE.md
1a335a04f7849ec4e28c61ada0cbc5f883226aeb  docs/DESIGN_PROPOSAL.md
a220961a98fa3d70edbab769ad43608cb4d99d05  docs/DESIGN_SYSTEM.md
28790383edbd7b10b020fabf31d5068afd96ab0b  docs/UX_PRINCIPLES.md
3238e41477c0adfd94f21d9da4867cc0a4215abb  docs/specs/DESIGN_RESEARCH_PLAN.md
```

## 2. Method

- All colour, glass and shadow tokens of §2 and §3.4 compared by script with the concept's style sheet; 68 component claims compared by script with the page styles; further values by reading.
- 29 screenshots viewed at full size: Today (light, dark, both solid, 1024), timetable (periods, times, full colour, dark 1024), note (slash, block and table menus, dark 1024), exams (list, one exam, dark 1024), absences (list, catch-up), sign-in (light, dark, all states), tasks, board, subject, library (cards, list), three countdown variants.
- Contrast recomputed independently: 21 points along each pair of gradient colours, with and without the paper sheets and their lines, saturated 1.5, then every layer, then the text; lowest value taken.
- 69 relative links and anchors of the five documents resolved by script: none broken.
- Design lenses: WCAG 2.2, Apple's HIG pages on sidebars, materials and accessibility, the current web interface guidelines, and a craft review.

## 3. Results

| # | Check | Result |
|---|---|---|
| 1 | Values marked V | **Good.** 53 of 53 light and dark token values equal (the 54th, dark `edge`, was a parsing error of my script and is also equal). 8 of 8 solid surfaces equal. 65 of 68 component claims found; the 3 misses are all in the countdown (C1). Four more mismatches by reading (S1) |
| 2 | Completeness | **Partly.** Tooltip, toast, dialog, palette, onboarding, study tools and the layout under 600 px are clearly marked P. Other components are missing and not listed as open (C4) |
| 3 | Accessibility | **Good, with two failures** on the sign-in card (C2). The author's `edge` finding is confirmed |
| 4 | Agreement of documents | Author's three contradictions confirmed (PROJECT_STATE is now corrected). More in C1, S2 and S3 |
| 5 | Approval claims | Exams and Absences are correctly separated everywhere (§ "What the approval covers", labels in DESIGN_PROPOSAL, PROJECT_STATE). The countdown is not (C1) |
| 6 | Taste | Preserved. One real problem in §10 (C3) |
| 7 | Public safety | No private path, name or address. One passage to shorten (S4) |

### Contrast, recomputed

| Pair | Document | Here |
|---|---|---|
| Light window: `text`, `pencil`, `ink`, `red`, `changed` | 12.76, 5.73, 6.44, 6.18, 5.07 | same |
| Light selected row, same five | 11.02, 4.94, 5.56, 5.34, 4.38 | same |
| Light inspector, menu and page sheet (15 pairs) | §9.1 | same |
| Dark window, same five | 14.83, 7.83, 8.39, 7.40, 9.46 | 14.42, 7.61, 8.16, 7.20, 9.19 |
| Dark selected row | 11.21, 5.92, 6.34, 5.60, 7.15 | 10.85, 5.73, 6.14, 5.41, 6.92 |
| Dark inspector | 12.69, 6.70, 7.18, 6.33, 8.09 | 12.26, 6.48, 6.94, 6.12, 7.82 |
| Dark menu over white, and its active row | §9.1 | same |
| Light `edge` `#7C8090`: window, selected row | 2.98, 2.58 | same: **the author's finding is right** |
| Replacement `#686C7C`: window, selected row, sheet, sign-in card | 3.96, 3.42, –, – | 3.96, 3.42, 5.15, 3.75 |
| Dark `edge`: window, selected row, selected row in the inspector | – | 5.04, 3.79, 3.20 |
| White on `btn`, light and dark | 6.05, 4.82 | same |
| Subject colours, §4.1 (worst of 56) | 6.04/6.21, 6.16/5.30, 5.24/6.10, 5.07/4.04 | same |
| Status pills on the window: overdue, today | – | 5.03, 5.58 light; 5.93, 6.21 dark |
| Overdue pill on its board column, light | – | 4.51 (passes with nothing to spare) |

The dark differences come from the paper sheets and their lines, which the document leaves out although they are part of the backdrop. No pair crosses its limit.

## 4. Conditions

**C1. The lesson countdown contradicts the owner's decision** (DESIGN_SYSTEM §8.20, §2.3, §3.5, §8.16; DESIGN_PROPOSAL §4.13, §4.14, §11 row 1). DECISIONS of today says: only the time left, nothing opens on hover, the floating pill is dropped, the choice is title bar or sidebar. The documents still specify a hover card of 284 px marked "V as drawn", a click action, placement C, and "three placements under review". The concept now holds six variants (three in the title bar, three in the sidebar); the screens have no card, and the option sheet shows it only as rejected.

*Fix:*
- Delete the hover card, the click action and placement C, and with them "countdown card" in §2.3 and §3.5, "countdown strip" in §8.16, and the sentence in PROPOSAL §4.13.
- List the two places still open, with their drawn forms, all marked "drawn, undecided". Do not print a recommendation as if three choices existed.
- Contents: the time left. A subject code or name beside it is part of the open choice.
- "Countdown ring 400 ms" and "card 150 ms" (§3.5, V) are in no style sheet: remove or mark P. The break text "then Biológia" is not drawn either.
- State that it is not focusable and is read as text (`role="timer"`, silent between lessons).

**C2. Sign-in card: two states** (§8.17).
- *Field focus "2 px `btn`" (V)* is 2.64:1 against the dark card and 2.12:1 against the field; 3:1 is needed (WCAG 1.4.11), and §7 and §9.2 promise `ink` everywhere. *Fix:* use `ink` (6.33:1 dark, 6.09:1 light), also for the active code box; mark it P.
- *Continue, "not ready"*: white on `#9DB3F5` is **2.06:1** in light. WCAG exempts inactive controls, but the same section says the button stays focusable and explains itself when used, so it is active. *Fix:* use the normal disabled look of §7 (`pencil` on `nested`, 6.74:1), or keep the button fully blue and validate on use, which is also what the web guidelines advise.

**C3. "A reviewer rejects these on sight" rejects approved screens** (§10).
- "Cards inside cards": the current-lesson card holds a page card; so does the next-exam card.
- "A gradient on anything but the backdrop, the application icon and a drawn picture": the sign-in card's fill is a gradient (§8.17), and page cards fade out with one.
- "Dashboards … one big number each": Absences opens with three large numbers over small labels. That screen is not approved, so this is a question for the owner, not an exception to write in.

*Fix:* name the exceptions (the linked page inside the current-lesson and next-exam card; the sign-in card's fill; the fade of a preview). Otherwise the first correct build fails its own review.

**C4. Components that are missing and not named as open** (§8, §11). An implementer would have to invent:

| Missing | Needed by |
|---|---|
| Drag and drop: what is lifted, the insertion line, a valid and an invalid target | insert panel, block handle, board, sidebar; four places call for dragging, none shows it |
| Editor blocks: quote, code, formula, image, file, divider, toggle, bulleted and numbered list, H1 to H3 (one heading size is given) | the insert panel and EDITOR |
| Find in page and replace; the search results page | DESIGN_PROPOSAL §5 |
| Editing forms: lesson, task, exam, absence; select, time field, radio choice, validation | inspector actions such as "Edit the change" |
| Reminders button in the title bar: what it opens | every screen |
| Settings page; Recently deleted; the "Earlier year" and sample-data banners | DESIGN_PROPOSAL §2, §4.10, §4.11 |
| Title bar of an inactive window | custom decorations |

*Fix:* specify drag and drop, the editor blocks and the form controls (marked P) before their work starts; add the rest to §11 as open.

## 5. Should fix

**S1. Values marked V that differ from the drawing.**

| Where | Document | Drawn |
|---|---|---|
| §3.2, §6.2 timetable below 1180 | sides 22 | 4 top, 14 sides, 12 bottom |
| §3.2 page bottom | 56 | 56; 48 below 1180 |
| §6.1 note sheet margins | 4, 14, 12 | the same; 2, 10, 10 below 1180 |
| §7 hover on rows is `hover` | all rows | library rows use `sel`, so hover and selected look alike. Keep the document's rule, but mark it P for this row |

**S2. The document contradicts itself.**
- §3.3 "no text under 11 px outside previews" against §8.4 "class code … 10 px bold". Give the mark 11 px or name the exception.
- §8.14 keeps **Flashcards** in the School group (V), while DESIGN_PROPOSAL §4.12 moves it to a new Study group. State the move in §8.14 and mark it P, because it changes an approved screen.

**S3. Contradictions with other documents.**

| Document | Contradiction | Fix |
|---|---|---|
| EDITOR §3 (author named it) | longer row; a floating table bar; groups leave from the right, against §8.13 "from the middle" | revise after the owner answers PROPOSAL §11 row 9 |
| REUSE_MAP, notes and §5.8 (author named it) | "covers left out", "only the owner can change that" | the owner has: update both lines |
| REUSE_MAP (resize panel), ASSESSMENT P-002 | widths and window sizes "from DESIGN_PROPOSAL §3" | now DESIGN_SYSTEM §6 |
| PLAN document table | "Capture shot list and Banani plan" | "record, superseded" |
| SHORTCUTS ("the only place where shortcuts are assigned") | §8.3 F2 rename, §8.8 Shift+↑ ↓, §8.6 Backspace on a chip, §8.16 F6 to a toast are not in it | add them there or drop them here |

**S4. Public text about the sign-in model** (§8.17 first paragraph). It names another product's card as "the owner's exact model" and lists its composition piece by piece. DECISIONS already records the choice. Reduce it to: "Structure chosen by the owner (DECISIONS, 2026-12-30); scene, icon, wording and drawing are our own." Apply the same to "exact model" in DESIGN_PROPOSAL §8.

**S5. §9.1 leaves out surfaces that are used.** Add the paper sheets to the calculation, and add rows for `nested`, `pill` on the inspector (dark: `pencil` 4.30:1, so icons only, never text), status pills, tags and the sign-in card. Otherwise the promised automated test will not cover them.

## 6. Notes

- **Taste.** What makes the concept good is written down and protected: neutral shell, colour only from subjects, one yellow for now, paper for reading, large titles over dense rows, still surfaces. The P parts (toast, dialog, tooltip, quiz) stay plain and do not drift to generic patterns. The one place to watch is Absences (C3).
- **Sidebar footer.** The HIG advises against critical information at the bottom of a sidebar. "Saved locally" is harmless there; "Not synced" is not. Show a sync failure also in the title bar.
- **Glass.** Lists lie directly on the window glass. This departs from the HIG's advice to keep Liquid Glass out of content, but it is the approved look, its contrast holds, and the solid variant covers those who need it.
- The four wrong shortcut labels in the concept are listed correctly in §8.11.
- §4.1's rule for `pencil` on tinted dark paper (4.04:1) is right and must also reach the page cards, not only the sheet.

## 7. Not checked

- No built interface: nothing here says that the application follows the document.
- Contrast of the sign-in scene was computed from its colours, not measured on pixels.
- Text expansion in other languages, real screen readers, Windows contrast themes, macOS, and the cost of the blur.
- The numbers of pulled references in DESIGN_RESEARCH_PLAN §0 against the private logs.

## 8. Re-review, 2026-12-30

**FINAL VERDICT: PASS.** C1 to C4 are fixed. A few lines remain to correct (R1 to R3); they do not block building.

Checked versions:

```
4ac4141eb50bc794fe7ad4abd9aca8d1e4abba4d  docs/DECISIONS.md
697ccb29ff7f80734111facea0c75b369d5cb9c4  docs/DESIGN_LANGUAGE.md
bfd384e0d44cfdcf8e3686e1b9e9da6d57994586  docs/DESIGN_PROPOSAL.md
94c79917198ee0edb3941af9df8dcd26960849b7  docs/DESIGN_SYSTEM.md
90a962ecc5f7ae31cc87205d5e65694e933cd689  docs/PROJECT_STATE.md
28790383edbd7b10b020fabf31d5068afd96ab0b  docs/UX_PRINCIPLES.md
9656f84b39544f83354e887202a04123f53a802d  docs/specs/DESIGN_RESEARCH_PLAN.md
```

| Item | Result |
|---|---|
| C1 countdown | **Fixed.** Time only, four candidates (but see R3), none chosen or recommended; no hover card, click action or floating pill except where they are named as rejected; the unsourced motion values are gone |
| C2 sign-in | **Fixed.** Field and code box focus in `ink` (P). Continue is natively disabled, without focus or action, so the WCAG exemption for 2.06:1 applies; the field gives the explanation |
| C3 §10 | **Fixed.** Approved cases are named; Absences' three numbers are an open owner question (DESIGN_PROPOSAL §11, row 10) |
| C4 missing components | **Fixed.** §12.1 lists all of them with "stop and ask" |
| S1 four values | **Fixed** |
| S2 class code size, Flashcards | **Fixed.** 11 px; Study group only, marked P as a change to an approved screen |
| S3 keys | **Fixed.** §12.2 marks four keys as proposals for SHORTCUTS |
| S3 other documents | **Not fixed**, see R1 |
| S4 sign-in model text | **Fixed** |
| S5 contrast table | **Fixed.** Paper sheets included, missing surfaces added; values agree with section 3 |
| DECISIONS rows 80, 81 | Four cells, public-safe; row 80 accurate, row 81 accurate except the count of candidates, see R3 |
| PROJECT_STATE lines 24, 61 | **Accurate and public-safe;** they have two and three cells, as their tables require. See R2 |

Still open:

- **R1.** REUSE_MAP still says covers are left out (two places) and points to DESIGN_PROPOSAL §3 for widths; ASSESSMENT P-002 points there for window sizes; PLAN still lists the Banani plan and step S4 as work to do. The EDITOR §3 toolbar rightly waits for DESIGN_PROPOSAL §11 row 9.
- **R2.** PROJECT_STATE: the row right after line 61 still says concept generation is blocked until the "owner runs the prompts" in Banani, which line 61 contradicts. Delete it. Line 61 is itself no longer a blocker and can go too.
- **R3.** "Four drawn candidates remain" (DECISIONS row 81, DESIGN_SYSTEM §8.20, DESIGN_PROPOSAL §4.14 and §11) does not match the option sheet, which offers the owner **six**: also plain text left of "Saved", and a ring inside the Today row. List all six, or record who dropped the two.
