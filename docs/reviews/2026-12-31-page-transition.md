# QA review: the page comes in with a small movement

Date: 2026-12-31. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: PASS WITH CONDITIONS** (C1, C2: a test and two document rows; no change to the code is required).

Reviewed: uncommitted work on `fa15a88`: `Frame.svelte`, new `entrance.ts`, `logic.test.ts`, one row each in `DESIGN_SYSTEM.md` §3.5 and `KNOWN_ISSUES.md`.

Method: code read; the 36 held frames looked at and compared pixel by pixel; two starts of a fresh debug build through `scripts/test-copy.mjs`, with real mouse and key events sent through the debug protocol and the page area read in every frame. The first of the two measured the wrong scroll area (the sidebar's), so its numbers for opacity, movement and scrolling are not used.

## 1. Conditions

**C1. Nothing in the repository tests the wiring** (`Frame.svelte:122-133, 192, 207`). `logic.test.ts` tests the decision well, by its results and not by its inner state. But that the shell passes the right "keyboard" value, stops the old movement, and obeys reduced motion is checked by no test: each of these could break unnoticed. *Fix:* a short part in `render-check.mjs`: a mouse click on a subject gives one animation on `main > .scroll`; Enter on a row, Ctrl+3, a tab, and reduced motion switched on while running give none; after two clicks 90 ms apart the page stands at full opacity.

**C2. Two rows in the documents.**
- **KI-39: confirmed, but correct it.** Back returned to 0 where 300 was left (the row says 24; it depends on the page). It is not caused by the transition: it happened on a keyboard Back, where nothing moves. The position is set one step too early: the kept answers fill the page right afterwards, and in the first painted frame it already has its full height (778 px). So the cure is small: set the position again in the next frame, and wait longer only when the page is still too short.
- **§3.5 contradicts itself.** "Never moves" lists the now-line, the NOW marker and numbers; now they rise with their page. Add: "never by themselves; they come in with their page".

## 2. Does it feel right?

Yes. It is quiet, over before the eye reaches the heading, and in the same family as the start-up entrance (6 px) and the toast (160 ms).

| Question | Finding |
|---|---|
| Size and time | 6 px and 160 ms are right. Half visible after about 30 ms of movement, 90 % after about 65 ms: the rest is only a soft landing |
| Curve | the system's own `--out`, read from the tokens, so it cannot drift apart |
| Glass | no flash and no new blur in either theme. Brightness runs one way to its end value. Sidebar, title bar and inspector do not change with it: the page area holds no glass of its own |
| Text | no shimmer: from 180 ms on, the frames differ by at most 6 of 255, from 200 ms by at most 2 |
| A dialog that opens with the page ("New", then "Exam") | stands still and at full strength while the page is held half-way |

One matter of taste, for the owner's eye and not a condition:

| Before | After | Why |
| --- | --- | --- |
| `opacity: [0, 1]` | `opacity: [0.35, 1]` | The page area is completely empty for about 10 to 20 ms, one frame at 60 Hz. Between two subjects that look alike this can read as a tiny blink. Starting partly visible removes the empty frame and keeps the rise |

## 3. Correctness

| Check | Result |
|---|---|
| Properties | opacity and transform only |
| CSP | untouched: a script animation, not an inline style. The one CSP message is SvelteKit's known one |
| Old or full-strength frame first | none: the first frame with the new heading is at opacity 0 and 6 px in every animated case |
| Restart while data arrives | none: exactly one animation per navigation |
| Five clicks, 50 ms apart | one animation; ends on the fifth subject at full opacity |
| Second click after 90 ms | the first movement is dropped, the new page is there at once |
| Enter on a sidebar row, Ctrl+3, Alt+Left | no movement; the next mouse click moves again |
| Back button in the title bar, Back button of the mouse | movement, as for a click |
| Tab inside Exams; the same page again | no movement |
| One exam | counts as a page: movement |
| Reduced motion switched on while the app runs | none from the next page on; switched off, it is back |
| Focus | the same with and without movement |
| Layout shift | none from the transition. On the **first** visit to a subject the inspector's "Exam" block moves when its data arrives (0.004 and 0.010). Older; "no layout shifts" is therefore not quite right |

**Click or key:** the last input decides, `keydown` or `pointerdown` anywhere in the window. That is simple and sound. Edges, all harmless: a key pressed while the page is still loading cancels the movement; a screen reader's own "click" sends neither, so the input before it decides; an item of the tray menu likewise. The command palette does not exist yet; by this rule Enter in it will not move and a click will.

## 4. Performance

Click to the first frame with the new heading, 12 times each, debug build: 16.8 to 20.6 ms with, 15.7 to 22.1 ms without. No difference to be seen. The new content is readable about 30 to 40 ms later than without. Extra work per navigation: one media query and one style value.

## 5. Found on the way, older than this change

**A screen reader can hear the name of the page that was left.** The announcement is made before the subject's data has set the title. Seen three times: "Today" on the first subject opened, "Tasks" twice on going back to a subject, once by a route without any movement. *Fix with KI-39, it is the same moment:* set the title from the kept subject list at once. It deserves a row of its own.

## 6. Checks and limits

- `gates.sh frontend`: passed (51 tests). The full render check was not run again.
- Not checked: a real screen reader, macOS, a 60 Hz display, the look on the real screen.

## 7. Re-review (2026-12-31, same reviewer; the app was not started)

**FINAL VERDICT: PASS WITH ONE CONDITION.** The transition itself is approved, also with the new start at 0.35. One line of its new test does not test what it says.

| Item | State |
|---|---|
| C1, test of the wiring | **nearly closed.** Real mouse and key events, every movement held where it starts, so nothing depends on the clock. It fails if the click, the keyboard rule, the selector, the starting opacity or the dropping of the old movement breaks. **Reduced motion is not tested:** see below |
| Start at 0.35 | **approved.** In both themes the first frame shows the new heading, tabs and card, faint but readable. No ghosting: only the new page is there, its edges are clean, nothing of the old page shows through |
| DESIGN_SYSTEM §3.5 | **closed.** The row gives the new start, and "Never moves by itself" no longer contradicts it |
| KI-39, KI-40 | **closed.** Both say what was seen |
| Frontend gate | passed (51 tests) |

**Condition: the reduced-motion step passes for the wrong reason** (`render-check.mjs`, part "page transition", the last step). The step before sets the page's clock to 1 000 000 000 ms, and `Entrance` remembers that as the last navigation. With the real clock back, the next click seems to come *before* it, so it counts as "in a hurry" and never moves. Run with the real class: it refuses this click with no reduced motion at all. If the reduced-motion line were deleted from `Frame.svelte`, the test would still pass.

*Fix:* put the reduced-motion step before the two pages in a hurry. The step before it is then a normal click more than 250 ms earlier. Prove it once by taking the reduced-motion check out of `Frame.svelte`: the step must fail.
