# QA review: editor core (M1, step N5)

Date: 2026-12-31. Reviewer: independent QA; wrote none of the reviewed code. Reviewed: the uncommitted work on `feature/notes` with `feature/shell` b5f1719 merged in, against the specifications frozen in fa15a88. Windows 11, debug build, WebView2, dark and light.

## Verdict: PASS WITH CONDITIONS

The foundation is right: the schema equals the frozen table, 140 random editing sessions (5,579 steps) were read by the real `tabula-notes` with identical content, hostile paste brings nothing in, and the update contract holds in the running app. **C1 to C6 must be done before the merge**; all are small. The list under "Before the real commands are wired" must be done before a student's note goes through this code. Until then nothing in the app leads to `/page/…`, and note text lives in memory only.

## Before the merge

| # | Where | Finding | Fix |
|---|---|---|---|
| **C1** | `editor/actions.ts:213`, `place` | **After Ctrl+A (or at a gap cursor) every insert throws**: `$from.node(-1)` is asked of the whole document. Tried in the app: "Table" does nothing. "Make homework" is worse: the task is created in the planner, then the block fails, so a task without its block is left in Tasks and nothing is said. The buttons are enabled | Handle depth 0 (insert after the last selected block). Test `B1` in `editor-review.test.ts` |
| **C2** | `NoteEditor.svelte:75`, `Toolbar.svelte:146` | **The caret goes under the toolbar.** The bar is sticky, and the editor sets no `scrollMargin` or `scrollThreshold`. At 1024 × 640, going up with the arrow key, the caret was hidden after 24 of 40 presses (caret at 55 px, bar down to 100 px). The student types without seeing it; WCAG 2.4.11 | A top `scrollMargin` and `scrollThreshold` of about 64 px; the same for "scroll into view" of the outline |
| **C3** | `editor/keys.ts:52` | **A paste of many lines freezes the window**: 0.3 MB (3,750 lines) 2.4 s, 1 MB (12,501 lines) 19 s until painted. The number of lines decides, not the size. Main cause: `Order` gives each new block its ID in a step of its own, and the link extension then goes through all those steps again. With the IDs set before the insert, 8,000 lines took 2.5 s instead of 12.6 s (jsdom) | Set the IDs in the pasted slice, before it is inserted; then measure again. Bounds: see "Paste" below |
| **C4** | `editor/Handle.svelte:26`, `measure` | **The handle is not level with the first line** of list items (13 px too high), quotes (15), toggles (15) and checklist items (25). DESIGN_SYSTEM §8.12 has the position as fixed. `coordsAtPos(pos + 1)` is between the item and its paragraph | Measure at the first text position inside |
| **C5** | `tests/editor.test.ts:75` | **The gate does not run the schema test**: 107 passed, 1 skipped, not 108 passed. I ran it against the frozen file: it passes. A test that skips itself when its file is missing can stay silent for ever | Merge `feature/shell` first, then remove the skip |
| **C6** | `NOTICE`, `docs/PROVENANCE.md` | No entry for the bundled libraries: Tiptap, ProseMirror, Yjs and lib0, KaTeX with its fonts, highlight.js, lowlight, linkify. Their licences ask for the notice in every copy | Add them, with the licence of the KaTeX font files checked in the files themselves |

## Before the real commands are wired

| # | Where | Finding | Fix |
|---|---|---|---|
| **W1** | `session.ts:129`, `#renew`; `editor.ts:20` | **Another device's text can be deleted.** If a session is renewed while the note is frozen, the stored updates enter the shared document, but `Frozen` keeps them out of the editor. The two are apart, and the next key deletes the other device's text and stores the deletion. Test `S1`. It needs unsaved text, an ended session and a remote change, so nobody can meet it before sync; the pattern is dangerous all the same | Do not renew while held, and never filter a change that comes from the shared document |
| **W2** | `session.ts:119` | **`tooLarge` reaches nobody.** The batch is sent again every second for ever, everything typed later waits behind it, and the note says only "Not saved". I reached it by undoing the deletion of 9 MB of text. After `#renew` one operation holds everything, so it can pass 8 MiB as well. Test `S2` | Report it like the other final refusals (`onstop`), lock, and say that the text must be copied. Better: check the size before an undo |
| **W3** | `leaving.ts:20`; `updates.svelte.ts` | `settleNotes` and `freezeNotes` are called by nobody but the trial page. Until then the updater can close the app over a running composition: with a composition on the screen `drafts()` was 0 | Wire both; `settleNotes` first, then `drafts()`. Send what is waiting when the freeze begins |
| **W4** | – | Quitting: a key pressed directly before the window closes is not stored (tried). ADR-0003: "close is held until all batches are acknowledged; if that fails, the user decides" | Hold the close request, call `settleNotes`, ask when it answers false |
| **W5** | `routes/page/[id]/+page.svelte:18` | By reading: a page that is left before `openNote` has answered throws the session away without `closeNote`. Storage asks for it always | Close it when `live` is false |
| **W6** | `HomeworkForm.svelte:48` | Two writes for one homework. Use `create_note_task`, which now takes the editor's own ID; one undo must take back both | One command |
| **W7** | `editor/trial.ts` | The memory store and `window.trialNotes` are in the release build | The file goes with the wiring, as its first line says |

## Should fix in N5 or soon after

| # | Where | Finding |
|---|---|---|
| S1 | `keys.ts:290`, `handlePaste` | A paste within half a second after typing, or the other way round, is one undo step with it: type "abc ", paste, Ctrl+Z, all gone. EDITOR §4: "one paste = one undo". Test `S3`. Call `stopCapturing` before and after |
| S2 | `keys.ts:123`, `undone` | Ctrl+Z goes on into the **planner** when the note has nothing left to undo. SHORTCUTS §2 gives the planner that key only when the focus is **not** in a text field. A student who holds Ctrl+Z in a note takes back changes to tasks or exams that are not on the screen. The lead decides; I would stop at the note |
| S3 | `code.ts:22` | One letter in a C block of 19,900 letters takes 2.6 s, in one of 12,000 letters of prose 0.9 s; an empty note 60 ms. Lower the limit to about 5,000, or colour after a pause |
| S4 | `schema.ts`, the list items | Lists can be nested deeper than the 128 levels that `tabula-notes` reads: with Tab I reached 153, and the crate refuses the note. By the rules of storage such a note is read-only at the next opening. Hardly met by typing, but final. Test `S5`. Refuse the indent above about 100 |
| S5 | `schema.ts` | Typing `99999999. ` stores a start above 999,999, and ```` ``` ```` with 60 letters a language above 40 (EDITOR_SCHEMA §1, §2). Rust takes both today. Test `S6` |
| S6 | `schema.ts:25` | `maxSize` of KaTeX limits only positive sizes: `\raisebox{-99999em}{x}` makes a block 1.6 million px high. Cut formulas off at a height, in CSS |
| S7 | `keys.ts:67` | Enter in the title of a toggle whose content is empty puts the caret below the toggle, not into it. Only after a merge |
| S8 | `cards.ts:36` | A ticked item inside the notes of a homework card is a checkbox without a name |
| S9 | `note.svelte.ts:96` | A note whose page was deleted while text was unsaved goes on trying every 2 s, and blocks updates until the app is closed, without saying which note it is |

## The questions

**(1) Schema: exact.** All 41 nodes, 10 marks, groups, content rules, attributes and defaults equal the frozen table. The sessions mixed some 30 actions: typing with Markdown shortcuts, every kind of block, move, copy, cut, paste, undo. No invalid document, no difference between screen and shared document except where my own test cut an emoji in half, which no caret can do. Rust accepted all 140 results. **The allow-list in this worktree is still the one of the spike**; I used the crate of `feature/notes-store`, so that branch must be merged first or together. Lists with `block+`: 300 comparisons with Tiptap's own rule for Backspace, Delete, Enter, Tab, shortcuts and undo, in all three lists; one wanted difference. The filler acts only on the student's own edit, click or Tab.

**(2) Data safety.** Batches, retry under the same ID, lost answers, ended sessions, a page left with unsaved text: right, and tested. Two windows: not possible (one instance, one window). A reload: loses what is not acknowledged, as with W4.

| The contract | Result |
|---|---|
| Ends the composition, closes the batch, waits for every answer | yes; tried in the app with a real composition |
| Until then, or on failure, in `drafts()` | yes, once `settleNotes` has been called (W3) |
| Not editable, no change from any source | yes in the app: keys, inserted text, a new composition, undo, title and star. In tests: paste, drop, timers, remote. Exception W1 |
| Afterwards editable, same selection | yes; the focus comes back too, and a line that arrived above does not move the caret out of its word |

**(3) Hostile input: good.** Scripts, handlers, `javascript:` links, remote images, SVG, `@import`, media, frames: nothing ran, no request left, no block of ours could be forged. Dropped files are refused. KaTeX 0.18.10 runs with `trust: false`; recursion ends, the worst formula of 4,096 characters took 1 s. It draws through the DOM, not through HTML text, so the CSP stays as it is: formulas and fonts were drawn in the app with no CSP error. No known advisories.

**Paste, which bound?** After C3, measure again. Then: over about 2,000 lines put the parts that `pasteLarge` already makes in one per frame, with the note locked and a line of progress; over 20,000 lines or 6 MB refuse and say so. A worker does not help: the time goes into the document and the screen, which are on the main thread.

**(4) Design: close to the approved pictures, calm, finished.** Type, colours, radii, sheet, chips, table, callout, menus and slash menu match in both themes.

| Before | After | Why |
|---|---|---|
| Handle 13 to 25 px above the line in lists | level with the line | C4 |
| 4 to 5 px between table, callout and homework card | 9 px, as drawn | The three boxes look stuck together |
| Disabled menu rows look like the others in a Windows contrast theme | `GrayText` | "Make flashcard" cannot be told from "Duplicate" |
| A selected card looks the same after Ctrl+A | the outline of a selected block | Otherwise it seems left out |

Differences that are acceptable: undo, redo and "⋯" in the toolbar (DESIGN_SYSTEM §8.13); no dots in Insert, because nothing can be dragged from there yet, and the hint says so; Toggle and Heading 3 added; Move up and down in the menu; no "⋯" at the end of the block, since handle and context-menu key open the same menu; no wrong shortcut labels from the drawing; chips on two lines with long names. Motion: 0.12 s fade, none with reduced motion.

**(5) Accessibility: good apart from C2 and S8.** Every command is reachable by keyboard; the toolbar is one tab stop; Escape, then Tab leaves the text; menus have roles, names and states; the focus is in the text again after every command I tried. Ten of the shortcuts pressed in the app match SHORTCUTS §4. Contrast is at least 4.5:1 on all papers, except superscript in a colour on a highlight (4.0). At 320 px and at 400 % nothing scrolls sideways. "Open task" is 20 px high (24 wanted).

**(6) Performance**, debug build, 144 Hz, other builds running on the computer, 200 keys at each place:

| Blocks | p50 | p95 | Opened in |
|---|---|---|---|
| 1,000 | 8 ms | 11 ms | 0.7 s |
| 10,000 | 45 to 71 ms | 63 to 88 ms | 1.5 s |

The 10,000 blocks stay within KI-11's 48 to 89 ms. About 49 ms of each key are the browser's layout, not the editor's code. **So it is KI-11, the owner's decision, not a defect of N5.** The editor's code is 1,087 kB (342 kB compressed) and 296 kB of fonts; it loads only when a note opens (first one 0.5 s). Nothing is added to the start.

**(7) Tests: good.** I broke 18 things in a copy; 17 were noticed. The one that was not (IDs of copies outside the touched range) looks harmless: I found no command that makes such copies. Missing was what the new tests cover. One weakness: when the splitting of batches is broken, the test fails and the run then hangs instead of ending.

**(8) Dependencies.** All MIT or BSD-3-Clause, all needed, none paid, versions pinned, nothing in `tabula-core`. Tiptap, KaTeX and highlight.js had releases this month, Yjs in September. `lowlight` had its last in December 2024: small and stable, watch it. KaTeX stays at 0.18 because of Tiptap's range. jsdom 26 is behind (31), for tests only, with the reason written down.

**(9) The review of the wiring must check:** W1 to W7; the merged allow-list with the `every-block` fixture and the fuzz as a **permanent** test between the editor and the crate (today it is a private script); kills of the app while typing through the real commands; `lastEditedAt` after a filled cell; order and IDs after a lost answer; recovered text; a real quit, a tray quit and an update with text on its way; before sync also `seen`, which `Operation` does not carry yet.

## What the author lists as not done

| Item | Judgement |
|---|---|
| Real commands not wired | acceptable for N5 |
| Quit does not wait | does not block the merge; blocks the wiring (W4) |
| Redo over 8 MiB | the same (W2) |
| Large paste freezes | **before the merge** (C3) |
| Exam, lesson and page links are placeholders; images and files disabled | later steps |
| Find, read-aloud, table commands, spell-check | later steps |
| Eleven languages show English | acceptable, marked as such; before a release |
| macOS, screen readers, real input methods | N9 and the release tests |
| Merge with 8135bd1 | four files; two of them (`logic.test.ts`, `render-check.mjs`) were changed on both sides. Run the full render check after it |

## Evidence

| Run | Result |
|---|---|
| Frontend gate | passed: 107 tests, 1 skipped (C5). After it I added `tests/editor-review.test.ts`: 7 tests, 6 marked `todo` because they fail today; lint and type check clean with it |
| Rust gate | passed for `tabula-core`, `tabula-store`, `tabula-desktop` and `tabula-notes`; `tools/update-server` was not in my scope |
| Licence gate | passed, no known advisories |
| App | 5 of 8 starts, all through `scripts/test-copy.mjs`. The first was cut off by my own time limit and so killed with its script; the others closed normally. None is left |

**Not checked:** a screen reader, a real input method, macOS, dragging with a real mouse, pastes over 1 MB in the app, the full render check, the storage branch's commands together with this editor.

---

# Re-review: conditions closed, editor on the real storage

Date: 2026-12-31. Same reviewer. Reviewed: the uncommitted work on top of c2ebb43 (697b26d with `feature/notes-store` merged in).

## Verdict: PASS WITH CONDITIONS

**It may be committed on `feature/notes` now. It may be merged into `feature/shell` once R1 to R4 are fixed and checked**, after the merge listed below. All four are small. The core of data safety is sound: I killed the storage process 175 times under the real editor, in four complete runs, and lost nothing that was acknowledged. Three of the four faults are in the new code around it, the fourth is a limit set too low.

## Must be fixed before the merge

| # | Where | Finding | Fix |
|---|---|---|---|
| **R1** | `src-tauri/src/quit.rs:39`, `begin`; `lib.rs`, `quit` | **The app can become impossible to close.** Once the page has answered "heard" or "asking", Rust waits without an end and asks nobody again. If the page is loaded again or its process dies then, every later close is refused silently, and Quit in the tray takes the same path. Tried: a note that cannot be stored, close, the question appears, the page is loaded again: the question is gone and the window no longer closes. The tooling had to kill the copy after 10 s. This is the fault of the two killed copies in another form | A further close asks the page again and starts the 3 seconds for "heard" anew. Test in `quit.rs`: `a_page_that_was_loaded_again_can_be_asked_again` (ignored, fails) |
| **R2** | `editor/Quit.svelte:15` | **After "Keep Tabula open" the note can lock itself.** The race gives up after 8 s, but `settleNotes().then(… freezeNotes(true) …)` goes on. With storage that answered after 10 s: the student stayed, could write, and two seconds later the note was locked with "Tabula is about to restart for an update", until the page is loaded again. Nothing is lost | Ignore the late answer: a number for each question, compared before `freezeNotes(true)` |
| **R3** | `editor/session.ts:198`, `#renew` | **A renewed session keeps only the first waiting homework.** Two that wait while storage fails, then an ended session: both blocks are stored, one task is made, and the second call never returns, so its form stays busy. This breaks "both or neither". One of my five kill runs ended in a homework that never got its answer, most likely this | Send one operation up to and including each block, or take the further blocks out and answer "refused". Test `R3` in `editor-review.test.ts` |
| **R4** | `editor/large.ts:16, 46` | **An ordinary spreadsheet is refused, with a reason that is not true.** A block may hold 1,000 blocks, but each cell counts as two and each row as one: 50 × 8 cells go in, 60 × 8 and 120 × 6 do not. The student reads "at most 20,000 lines or 6 MB". 50 × 8 cost 0.12 s, so the limit is far below what the window can bear | Count cells, allow about 5,000 (measure), and say it in its own words: "This table is too large to paste at once: at most … cells." Test `R4` there |

## Should be fixed

| # | Finding |
|---|---|
| R5 | Ctrl+Z on a new homework before storage has answered: the deletion of the task runs before the task exists, so the task stays in Tasks without its block. A few milliseconds wide, longer when storage is slow. Test `R5` there |
| R6 | A session that ends twice while text is being sent locks the note for good ("could not be stored, and trying again does not help"), although a third try would help. `sessionEnded` alone should never be final |
| R7 | The refusal does not say that the text is still on the clipboard. One half sentence takes the fright out of it |
| R8 | When W3 is wired: the copy of a page that is leaving can hold a form with `data-draft` (homework form open). For half a second the updater would count it. `drafts()` should skip what is inside the copy |

## The conditions

| # | Result |
|---|---|
| C1 | **closed.** All inserts after Ctrl+A and between two blocks |
| C2 | **closed.** 0 of 60 carets under the toolbar in the app |
| C3 | **closed.** Parts per frame, note locked, one undo step; survives a freeze and leaving the page. The limits of 20,000 lines and 6 MB are sane for text: a long article has a few hundred lines. Tables: R4 |
| C4 | **closed.** 0 px off on a bullet, a checklist item and a quote |
| C5, C6 | **closed.** The schema test runs in the gate; NOTICE is checked against the versions |
| W1 | **closed, twice over:** no renewal while held, and changes of the shared document always reach the editor. A freeze in the middle of a renewal lost nothing |
| W2 | **closed**, but R6 |
| W3 | open on the updater's side, as claimed |
| W4 | works; R1 and R2 |
| W5, W7 | **closed** (W5 also by reading only) |
| W6 | block and task in one command, the same IDs on a retry; R3 and R5 |
| Ctrl+Z in a new note | **closed.** The test fails without the fix |

## The questions

**(1) Data safety.** New: `tests/kill-check.ts` with the helper `storage_over_a_pipe` in `commands/tests/notes.rs`. The real editor session writes through the real commands in a process of its own, which is killed while letters, line breaks, undo and homework are on their way. 175 kills in four complete runs with 148 of them in the middle of sending, 42 homework blocks and exactly their 42 tasks; every fifth time the note was opened from the disk as after a crash, and it was what "Saved" had promised. A fifth run, of 150 kills, stopped at the homework of R3. It is run by hand, and it is worth running again after the fix. Not tried: killing the app itself, which the rules of the tooling do not allow; a power cut.

| Case | Result |
|---|---|
| Storage never answers when quitting | after 8 s the window comes forward and names the notes; "Keep open", "Quit anyway", "Try again". Good words. A page that does not even hear the question is given 3 s |
| `tooLarge` | said once, the note is locked, its text stays on the screen and is reported until the student lets it go |
| Two notes in turn, twelve quick changes | one editor, right page, nothing left behind |
| Undo after the page is loaded again | nothing to undo; the text stays |
| `isEdit: false` | only from the filler; Rust looks at the bytes as well |
| `idReused` for a homework | the block is taken out, the line comes back, nothing is made |

**(3) The quit path.** Closing the window first, so that the web view lets go of its files, is sound; a normal close with text just typed ended the copy at once. Quit in the tray takes the same function; by reading it is right, but no test copy has a tray, so the owner should try it once. A note can keep the app alive for ever: R1.

**(5) Tests.** I broke 13 things in a copy: 12 were noticed. The one that was not (renewing while held) is caught by the second safeguard of W1. `interop.test.ts` compares fixtures with today's schema and does not notice a change in what the editor writes for the same blocks; acceptable beside the kill check.

**(6) What the merge must watch**

| Point | Finding |
|---|---|
| Files changed on both sides | `Frame.svelte`, `desktop.json`, `UNTRANSLATED.md`, `logic.test.ts`, `render-check.mjs` |
| The copied page | safe. I put a copy of an open note beside it and went on writing: only the real editor changed, focus and selection stayed there, no error, one editor and no form left after leaving. The copy must stay inert and hidden from screen readers; only R8 |
| Length | the limit of 1,500 elements keeps long notes from being copied. With embeds a copy would load the page or video a second time: no copy when the page holds an `iframe` or `video` |
| Animations setting | `At.svelte:48` still asks the system itself; it has to follow the new setting, and the test of `logic.test.ts` will say so |
| `embedBlock`, `caption`, `width` | table, Tiptap schema, Rust's allow-list and both fixture sets in **one** commit, before the first build. A cut `caption` or `title` must not split a character. The `frame-src 'none'` of the CSP changes with it: that needs its own security review |
| After the merge | the whole gate, the full render check, the kill check, and one real Quit from the tray |

## Evidence

| Run | Result |
|---|---|
| Frontend gate with my tests | passed: 130 tests, 127 passed, 3 `todo` (R3, R4 and R5 of `editor-review.test.ts`), none skipped |
| Rust gate, `tabula-desktop` and `tabula-notes` | passed: 202 tests, none failed; with the ignored one for R1 |
| App | 2 of 6 starts. The first was killed by the tooling, which is finding R1; the second closed normally |

Not repeated: the typing and paste measurements, the licence, secret and full render checks (the author's logs show them passed). Not checked: tray Quit, macOS, screen readers, real input methods.
