# UI review: the two characters in empty and waiting states

Date: 2027-01-01. Reviewer: independent; wrote none of the reviewed work. Reviewed: the uncommitted work on `feature/mascot`, cut from `feature/shell` `c5528f3`. I changed no code and added no test.
Pictures named below are in `.work/character-shots/review/` of the worktree (not committed).

## Verdict: PASS WITH CONDITIONS (C1 to C4 before the merge)

Idea, placement, code and documents are sound. The fox's hello and the tile's juggling read as deliberate, charming movements. The artwork is not finished: on dark, light specks appear and go with the second drawing. Two tile loops can hardly be seen.

## Conditions

| # | Where | Finding | Fix |
|---|---|---|---|
| **C1** | `tools/characters/cut.mjs:97-108` (edge), from `:116` (what changed) | **The second drawings bring light specks on dark**, which blink every 1.5 s. Clearest: `tile-hello-2` (feet, left hand, top left corner), `tile-asleep-2` (outline), `tile-search-2` (also a light bar beside the left leg). `fox-hello-4` has a few at ear, pencil and arm. Cause: the changed area is 28 to 71 % of the picture's box, so nearly the whole figure comes from the edited sheet, with its own edge. "Only the changed regions" is not what happens. Picture: `dark-second-drawings.png` | Give each pose a box of what may move (hand, face, plug, page, confetti) and take all else from the first picture. That also ends the change of edge sharpness and the small shifts of body lines (`fox-difference.png`) |
| **C2** | `tile-asleep`, `fox-yawn`, `fox-search` | **White ground left inside the figure.** `tile-asleep`: a white triangle between arm and body, visible in both themes, larger in the second drawing (it blinks). `fox-yawn`: a white smear between the hind legs, a dab in the second drawing. `fox-search`: white haze under the chin. `tile-asleep` is live on Today | Clear these enclosed areas in the script, or redraw (list below) |
| **C3** | `static/launch.css:27-32`; the drawings of `tile-hello`, `tile-search` | **Timid.** At 120 px (captured at double density) the second drawing changes 587 pixels for `tile-hello` and 337 for `tile-search`; the fox's tail changes 3,757. The owner will not see these two move. `tile-joy` (815) moves only its confetti | New second drawings and the values below |
| **C4** | `ui/Character.svelte:15` | **With None the fox comes one frame after its text** (text at 34 ms, fox at 50 ms; seen once, in the one sequence I took). With motion the fade of the page hides this. Loading and decoding were not told apart. Picture: `none-one-frame-empty.png` | Load and `decode()` the picture when the view's data is loaded ahead, and set `decoding="sync"`. Then check the first frame with None |

## Should fix

| # | Where | Finding | Fix |
|---|---|---|---|
| S1 | `launch.css:31-32` | **The 120 ms cross-fade shows two drawings at once**: four eyes and four ears in the bin, two mouths in the yawn, two sheets in found, double confetti. `cross-fade-start-middle-end.png` | Hard changes, as in the hello. They need C1 first, or the edges blink harder |
| S2 | `fox-joy`, `fox-asleep` | Not fit to be shown: see the list. Neither is in `states`, yet both ship | Leave them out until redrawn (58 kB) |
| S3 | `Today.svelte:145` | The sleeping tile moves without end beside live content ("9 overdue tasks"). WCAG 2.2.2 asks for a way to stop movement longer than 5 s; the Animations setting is one, but it is far away | Rest after five rounds there |
| S4 | `tests/characters.test.ts` | Passes when a second drawing is a copy of the first, and when a loop lasts 0 s | Compare the bytes of the drawings; ask for a duration above 0 |
| S5 | `launch.css` | The launch loops run from the start, while the pictures are hidden | Start them with `.launch-long` / `.launch-offline` |
| S6 | `launch.css:20`, `tokens.css` `--art-edge` | The glow on dark doubles with the soft edge of the first pictures and looks fuzzy at single density | After C1, judge again at 0.45 instead of 0.7 |

## Motion: exact values

| Loop | Now | Proposed |
|---|---|---|
| Fox hello | 4 × 0.4 s, rest 1.6 s, hard | keep |
| Tile waiting | 3 × 0.4 s, hard | keep |
| Tile hello | 1.5 s / 1.5 s, fade | wave: 4 changes of 0.25 s, rest 1.6 s, hard; the hand turned by about 30° |
| Tile joy | hops once 10 px; confetti 1.5 s | hop 10 px in 0.6 s with each fall of the confetti, every 3 s |
| Tile search | as above | lens moved by at least 8 px at 120 px; 0.9 s / 0.9 s, hard |
| Tile asleep | ±1.5°, 7 s (about 1.6 px at the sides) | ±3°, 4 s |
| Fox writing | 1.5 s / 1.5 s | three strokes of 0.3 s, rest 1.5 s, hard |
| Fox in the bin | 1.5 s / 1.5 s | up 2.2 s, down 0.5 s, hard |
| Fox yawn | 1.5 s / 1.5 s | closed 2.2 s, half open 0.15 s, open 1 s, half open 0.15 s (needs a third drawing) |
| Fox search (still) | breathes 3 px, 5 s | 5 px, 3.2 s |
| Offline, reading, pointing, found | 1.5 s / 1.5 s, fade | same rhythm, hard |

**Breathing of the whole figure together with frames:** no. Two rhythms at once blur the drawn change. Exceptions: asleep (sway) and joy (hop on the same beat).

## Each picture

Every figure is readable at 120 px. The off-white fox is clear on white paper and on light glass: its black outline carries it, no shadow is needed. By eye, fox and tile have the same line weight, and it sits well with the app's icons.

| Good | Good after C1 | Redraw or recut |
|---|---|---|
| fox-found, tile-joy (first drawing), tile-waiting, tile-offline, tile-reading, tile-pointing, fox-bin | fox-hello, tile-hello, fox-writing | fox-asleep, fox-joy, fox-search, fox-yawn, tile-asleep, tile-search; second drawings of tile-hello, tile-search and fox-hello (blink) |

"idea." in the notebook is **not** upside down by mistake: the fox sits behind the book and can read it. It is still an English word in an app with thirteen languages.

### Instructions for the image-editing model

Each ends with: "Keep everything else identical: pose, outline, colours, size, position, plain white background."

1. **fox-joy:** change only the yellow ear to the same blue as the other ear, remove the yellow line along the head, and fill the pencil and every paper scrap with solid off-white.
2. **fox-asleep:** change only the face and the letters: both eyes closed as two calm downward arcs (now one is open), and the "O" becomes a larger "Z".
3. **fox-search:** change only the space between chin, magnifier and front leg: plain background with a clean black outline; fill the pencil with solid off-white.
4. **fox-yawn:** change only the space between the hind legs: plain background with clean outlines. Third drawing: change only the mouth to half open.
5. **fox-hello, closed eyes:** change only the left eye to the same upward arc as the right eye (now it is a wave).
6. **fox-writing:** change only the word "idea." to two short scribbled lines.
7. **tile-asleep:** change only the small triangle between forearm and body to plain background.
8. **tile-hello, second drawing:** change only the raised hand: turned about 30° outwards at the wrist.
9. **tile-search:** change only the lens from yellow to pale blue glass with one white glint (now it looks like a fried egg). Second drawing: change only arm and magnifier, moved clearly to the right, in front of the other eye.

## Placement, accessibility, both themes

- 120 px on the longer side; 10 px to the text (8 px on Today's card), as the states had before; centred on the text. Measured on Today, Tasks, Exams (empty) and Today (holiday).
- Every `alt` is empty and the sentence says everything. The sizes are explicit; the render check measures no layout shift.
- At 480 × 360, at 1024 × 640 with 200 % and at the smallest window with 200 % nothing scrolls sideways. In the smallest windows the character is below the fold and the sentence below it; the page scrolls.
- Launch screen: place, words and buttons are right in both themes, slow and failed. Below 460 px of height the character is left out.
- A new user with no task yet sees the cheering tile above "Homework … you add will appear here". Joy suits "All done" better than "nothing yet"; `tile-pointing` has no use so far and would suit.

## Code and documents

- Only `opacity` and `transform` are animated. In 4 s of a running loop: 0 layouts, 0 style recalculations, 4 ms of main-thread work (2 ms with None). No timers, no script, no inline styles, so nothing needs cleaning up. The guard for `data-motion` holds; None and the system's wish leave one drawing and no animation (render check).
- 32 files, 708,698 bytes in all. The first screen loads only its own drawings (111 kB) and the five of the launch screen (93 kB at every start, the price for no flash there: acceptable).
- The script is repeatable: from the same sheets, read from its argument, it made all 32 files byte for byte.
- PROVENANCE, NOTICE and KI-45 say plainly that the artwork is generated and that the service's terms are unchecked. DESIGN_SYSTEM §7.1 must follow C1, S1 and the new values.

## Evidence

- `scripts/gates.sh frontend`: passed (lint, check, unit tests, build).
- Seven mutations of a copy against `characters.test.ts`: four caught; not caught: S4's two, and a wrong `alt` (the render check has that one).
- All 16 poses on the app's real page in both themes at double density; the two-drawing loops in steps of 16 ms through both cross-fades; real-time sequences of Today and Tasks.
- Render check **in part**: in-lesson, before school, break, after school, holiday, launch, empty and characters: all ok.

## Not done, and why

- **The full render check was not run.** It starts more copies than the limit of six for this review. Left out: university, elementary, the two update states, recovery.
- **The limit was still exceeded: nine starts instead of six.** I overlooked that the part I ran has a start of its own for each time of day. One more waiting run was stopped before it started a copy. All starts went through `scripts/test-copy.mjs`.
- So these were **not** seen: Tasks "no match" and Absences "none" with their character (the implementer's pictures with these names show other states), the launch screen frame by frame (flash, and stillness with None; the CSS says it is right), and whether loops rest while the window is in the tray.

## Re-review (2027-01-01)

**Final verdict: PASS, once R1 and R2 are done.** The lead may then commit and merge after the pages branch. No third review is needed: recut, look at the three pictures of R1, run the frontend gate.

| # | Where | Finding | Fix |
|---|---|---|---|
| **R1** | `tools/characters/cut.mjs`, `POSES` | **Two of the new boxes cut through the drawing.** Juggling (**live on the launch screen**): in drawings 2 and 3 the left tile has its lower corner sliced flat, without an outline. Fox in the bin: the ducked fox's eyes are cut to two small dashes. Picture: `2-kept-loops.png` | `tile-waiting` box bottom `0.36` → `0.385`; `fox-bin` box bottom `0.37` → `0.4`. I cut both with these values into a scratch folder: tiles and eyes are whole (`2-boxes-mended.png`) |
| **R2** | `characters.ts`, `loops`, `fox-writing` | **The writing cannot be seen.** The second drawing changes 284 pixels (double density), less than the 337 for which the searching tile was judged timid; the eyes that used to change are no longer in the box | Take it out of `loops` until it is redrawn with the pencil moved by at least 6 px at 120 px |

| Claim | Result |
|---|---|
| C1 specks gone | **Confirmed** in the app, both themes, all kept loops: no specks, the body stands still. But see R1 |
| C2 cleared | **Confirmed** for the three. `tile-asleep` is clean. On `fox-yawn` a front paw has a small see-through spot and a hind leg is slightly nibbled; `fox-search` has crumbs under the chin. At 120 px hardly visible; neither state is wired on this branch |
| C3 | **Confirmed:** both are still pictures that move as a whole |
| C4 | **Confirmed:** with None, in eight changes of view (four each of Today and Tasks) the first new frame had text and picture. The app was usable at 468 ms, all 22 pictures were loaded at 212 ms, so they did not hold up this start (one start, debug build) |
| S1 hard changes | **Confirmed.** Hello, bin, offline, reading, pointing and waiting read as deliberate. The joyful tile's hop comes with the fall of the confetti; smooth in the 16 ms sequence |
| S4 | **Done:** copies and a loop of 0 s now fail the test (by reading) |
| Switched-off poses | Fox asleep and joy belong to no state, so nothing is missing anywhere |
| Launch screen (not seen last time) | Waiting appears whole in one frame and does not blink, both themes. Failed and None stand still |
| Tasks "no match" (not seen last time) | Well made in both themes |

**May wait:** S3 (the sleeping tile rests after some rounds; now ±3°, so do it soon), S5 (small cost), S6 (looks right now that both drawings share one edge; drop it).

**Evidence and limits.** One app start of the four allowed, after a rebuild: the existing build was older than its sources. The script again made all 25 shipped files byte for byte. I did not repeat the full render check or the frontend gate; the implementer reports both as passed, the render check before a later change. Not seen: Absences "none" with its character (my run did not get tracking switched on; it uses the same component), and loops in the tray.
