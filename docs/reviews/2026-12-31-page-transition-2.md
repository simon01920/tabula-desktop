# QA review: the slower page transition and the "Animations" setting

Date: 2026-12-31. Reviewer: independent Opus QA (wrote none of the reviewed content). Earlier review, of the rejected first version: [2026-12-31-page-transition.md](2026-12-31-page-transition.md).

**VERDICT: PASS WITH CONDITIONS** (C1 to C4, all small); after the fixes **PASS**, see "Re-review" at the end. The movement itself needs no change; section 2 has one recommendation for the owner's eye.

Reviewed: uncommitted work on `8135bd1`, branch `feature/shell`.

Method: code read; five starts of the debug build through `scripts/test-copy.mjs` (secondary-school sample, mouse and key events sent through the debug protocol); every page area read in every frame at 144 Hz; movements held every 20 ms and photographed (Default and Faster, light and dark, forward and Back at 1440 x 900; Default forward, light, at 800 x 600). I looked at four of these nine series closely. No code was changed and no test was added.

## 1. Conditions

**C1 (medium). "None" does not stop everything that reduced motion stops.** `apps/desktop/src/lib/updates/UpdateFoot.svelte:5,33,47` still takes the system's wish from `svelte/motion` (`prefersReducedMotion`). The download line should move in steps of 10 %. Measured at a download of 43 %: Default 43 %, **None 43 %**, system wish 40 %. The rule "nothing else asks" (`DESIGN_SYSTEM.md` §3.5) is therefore not true yet, and the test for it passes because it only looks for the text `prefers-reduced-motion`.
*Fix:* `steps(…, motionNow() === "none")` in both places, remove the import, and let the test in `logic.test.ts` also refuse `prefersReducedMotion`.

**C2 (medium). The copy has no upper limit.** `Frame.svelte:157, 167-178`. It copies the whole page, also what is scrolled out of sight, and no list in the app is windowed. Time from the click to the first frame with the new page, two runs each, with rows added to Tasks (5 elements per row):

| Rows added | None (no copy) | Default (copy) |
|---|---|---|
| 0 | 33–40 ms | 29–38 ms |
| 1,000 | 41–46 ms | 96–126 ms |
| 10,000 | 91–118 ms | **576–731 ms** |

`cloneNode` alone is 20 ms at 10,000 rows; most of the rest comes after it. Today's pages have 80 to 460 elements, so nobody sees this yet, but a long list would.
*Fix:* above about 3,000 elements make no copy and let only the new page move. Write the limit in a comment. The same exit suits a page with a canvas (its copy is blank), a video or an iframe (its copy would load again). None exists today; the note editor will bring some.

**C3 (low). The last copy stays in memory after the movement.** `Frame.svelte:158-164`: `turnPage` still holds it until the next change of page (checked with a weak reference after forced garbage collection: still there; gone after the next change). It is one page, not a growing leak: 20 changes left no more nodes or listeners than before.
*Fix:* `turnPage = () => {}` as the first line inside it.

**C4 (low). Documents.**
- `KNOWN_ISSUES.md`: close KI-39 (section 4).
- KI-40 is worse than its row says. In 4 of 10 changes the announcer kept the name of the page that was left: every time a subject was opened from Tasks or Exams. As the text does not change then, a screen reader probably says nothing at all. Changes between two subjects were right in both cases tried. This is older than the present work, so it does not block it, but it must stay on the list before M1.
- `tokens.css` and the study say that `--move` follows Apple's spring "to within 1 %". The largest difference is 1.9 %. Write 2 %.

## 2. Does it feel right?

**Default: yes, smooth and deliberate.** It starts softly, runs fastest at 80 to 100 ms and lands without a bounce. **Faster: quick, and clearly the same movement, but its slide is a little shy.**

| Question | Finding |
|---|---|
| Too slow for fifty changes a day? | No. The new page is 80 % visible after 255 ms, whole after 300 ms, and less than 2 px from its place after 380 ms. It takes clicks from the start. Whoever is in a hurry, or uses the keyboard, waits for nothing |
| The exit at 130 ms | right. Earlier would be a cut, later would put two texts over each other |
| Two headings at 100–120 ms | can be seen in held pictures, for two to three frames at 60 Hz. The two pages have 23 % and 9 % of their strength at 100 ms, 8 % and 18 % at 120 ms. In motion it should read as a soft change. Moving the ends apart would leave the area empty. Keep it |
| Text | sharp at every step looked at, no scaling. The last moving frame and the page at rest are almost the same (mean difference 0.006 of 255) |
| 56 px | right at 1440. At 800 the button at the right edge is cut by the window until about 240 ms, while it is faint. Acceptable |
| Back | mirrored. The new page's left edge is cut at the sidebar for the first 150 ms or so, at under a third of its strength. Acceptable |
| Direction | one rule everywhere: from the right for the sidebar (up or down the list) and for Forward; from the left for Back and for the link with a back arrow. Right: the list has no left and right. The search palette does not exist yet |
| The inspector | its content changes at once while the page still slides. This follows the rule that it stays still, but it is the first thing the eye sees at 1440. Worth the owner's look |

**Recommended, not required.** Much of the slide happens while the new page is still faint. When it is half visible, this much of the way is left: Default 17 px, Faster **10 px**, the version B that the owner liked 16 px. So Faster shows less slide than B, although it was asked for as "like the one we have right now … obvious to see".

| Before | After | Why |
| --- | --- | --- |
| new page whole at `offset: 0.6` (`entrance.ts`) | `offset: 0.5` | Default shows 21 px instead of 17 and can be read 50 ms sooner |
| Faster `distance: 32` | `distance: 40` | with the line above, 15 px of visible slide: as much as B |

These are computed values that nobody has looked at. The owner should judge them in the app.

**The first visit to Timetable after a start** has a standstill of 146 to 153 ms just after the movement begins; most of the old page's exit falls into it. The transition is not the cause: with reduced motion the same visit stands still for 125 ms. It is no script (the long frame has none); it looks like the first painting of the grid, which I did not prove. It happens once per start, and the second visit has no such gap. It deserves a row of its own in the performance list, not a change here.

**Against the study.** Checked again in the sources: Material (30 dp, 450 ms, fade threshold 35 %), Flutter (500 ms, a third), Ionic (540 ms, the curve, 0.8, 33 %), Apple's default duration 0.5 and "no bounces" at bounce 0. All correct. Microsoft's curve was found; its 300 ms, 150 ms and 150 px were not found again by my quick search. Figures from memory are marked as such.

## 3. The copy

| Check | Result |
|---|---|
| Lifeless | inside a box with `inert`, `aria-hidden` and `pointer-events: none`; dialogs are taken out |
| Double IDs | none on Today, Timetable, Tasks and Exams. By design the copy lies outside `main` and after it, so the real page is found first |
| Scroll position | the copy stands where the page stood (150 of 150) on all four pages tried |
| Removed | at the end, on a hurried click, with the keyboard, on None and on the system's wish. While the window is hidden it may stay until the window is shown again (read in the code, not tried) |
| Listeners | none are copied |
| Stale content | it shows the page as it was at the click, for 130 ms. Correct |

## 4. Correctness

| Check | Result |
|---|---|
| Only opacity and transform | yes |
| Layout shift, width | none; the page stayed 874 px wide in every frame |
| Length | 507 to 583 ms from the first to the last frame, including the wait for the first one (667 ms on the very first Timetable visit) |
| A click on the new page 90 ms after the change | works at once. It hits what is under the pointer then, and the page still stands up to 37 px to the right |
| Alternating between two subjects every 90, 180, 300 and 420 ms | ends with one whole page, no copy, no running animation, no jump in opacity |
| Ctrl+3, Alt+Left | no movement |
| Focus | stays on the sidebar link after a click, without a ring. After the back-arrow link it goes to the document, as SvelteKit does |
| KI-39 | **fixed.** Back found its place on four pages, by mouse and by key: 8 of 8 |
| KI-40 | open, see C4 |
| Script errors | none in five starts |

## 5. The setting

- The control is the design system's segmented one, 32 px high like its neighbours. It is a radio group with a name, one tab stop and a description. It works at 1440, 1024, 800 and 420 px, in both themes and in Slovak.
- When the system asks for less motion, the choice stays visible and can still be changed, and the note says that animations are off. This is right: the choice is kept for later, and nothing pretends to work.
- It is remembered across a reload and read before the first paint. A restart of the process was not tried, because a test copy gets a new profile each time; the place is the same as for the theme.
- Slovak is correct and agrees in gender and number ("Animácie: Predvolené, Rýchlejšie, Žiadne"). A native check of Slovak and Czech is still due.
- English, optional: "How quickly one page follows another. None turns all animations off." could be "How fast pages change. None turns off all animations."

## 6. The conversion

- Remaining uses of the media query: `motion.svelte.ts` and `launch.js`, as intended. The one that was missed is C1. The other `matchMedia` calls ask for colours, transparency and contrast.
- None: the drawer, a menu, row colours and the page change started no animation or transition. Default: the same steps started all of them.
- Launch screen: with None, and with the system's wish, the mark stood still from the first frame (no animation, no transform). With Default it swiped and the lessons lit up as before.
- The spinner, toasts and smooth scrolling are covered by the one rule; I read this in the code and did not see each of them.

## 7. Tests

- `bash scripts/gates.sh frontend`: passed (54 tests, check, lint, build).
- The new checks look at behaviour: which movement starts, what is visible, where the focus is, what a click hits. The unit test for the cold start is enough, because the render check also proves that a click during the entrance starts no second movement.
- Missing: C1 (the test's blind spot), and a check for the limit of C2.
- I did not break the build again to see the tests fail; that claim is the implementer's.

## 8. Not checked

The full `render-check.mjs` (it would have gone over the allowed number of starts) and the Rust gate; macOS and WebKit; a real 60 Hz screen; a real screen reader; the window hidden during a movement. The feel is judged from pictures and numbers, not from watching the screen.

## Re-review

Date: 2026-12-31, the same reviewer, on the uncommitted fixes. No app start: code, tests, documents and the implementer's held frames read; the frontend gate run again (passed, 54 tests).

**FINAL VERDICT: PASS**, with one number to change before the commit (`MOST_COPIED`, below). It needs no further review.

| Point | Result |
|---|---|
| C1, None and the download line | **done.** `UpdateFoot.svelte` asks `motionNow()` in both places. The guard now also finds Svelte's own answer, its `MediaQuery`, its motion modules, `.animate(` and `behavior: "smooth"`. Two ways still slip past: `startViewTransition` and smooth scrolling written with other quotes or through a variable. Neither is used today; adding `startViewTransition` to the second pattern is enough |
| C2, the limit | **works, but is too high.** See below |
| C3, the last copy | **done.** Released as soon as it is used; the render check proves it with a weak reference |
| C4, documents | **done.** 2 % in the tokens and the study, the limit in `DESIGN_SYSTEM.md` and the study, KI-39 closed, KI-40 says what was seen |
| The values | **done, and better.** In the frames Faster is quick but obvious: from 100 ms on only the new page is there, clearly to the side of its place, and it settles visibly until about 200 ms. Back is the mirror image. The two headings overlap in two held frames (60 and 80 ms), as before |

**The limit: 1,500 instead of 3,000.** The implementer measured, with Default, 37–58 ms at 460 elements and 98–126 ms at 3,000: just under the limit a click already misses 100 ms on this fast PC. A straight line between the slowest values gives about 85 ms at 1,500 and 100 ms at about 2,000 (calculated, not measured). 1,500 is still three times today's largest page and leaves a little room for slower computers. *Change:* `entrance.ts` `MOST_COPIED`, the two numbers and the comment in `render-check.mjs`, and the number in `DESIGN_SYSTEM.md` and the study.

Counting with `getElementsByTagName("*").length` needs no layout and no style calculation; it only walks the elements. The `getComputedStyle` just before it can cause one, but it was there before and is needed for the start of an interrupted movement.

Not checked again: the Rust tests, the full render check and the reported click times (the implementer's figures).
