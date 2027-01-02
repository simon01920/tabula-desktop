State: 1. Re-review passed; `feature/shell` merged (3622a0d); its three conditions and the three extras are done on top, uncommitted, all gates pass.
2. Built: `formula-visual.ts`, `VisualField.svelte`, the two tabs in `FieldForm.svelte`, `panel` in `Segmented.svelte`, unit tests, the render-check part `formula`, texts, documents.
3. Pictures: `.work/formula-visual-shots` (not committed).
4. Starts of the app used: 8 of 25 for the build, 3 of 10 and 3 of 8 for the repairs.
5. Open: see "Not checked" below.

# The visual formula field: the trial and the choice

Candidate: `mathlive` 0.112.1, MIT, released 2026-12-29, no dependencies; `scripts/check-deps.mjs` accepts it. Tried in a headless browser with the app's own policy, then in the built app's web view (WebView2 159).

| Question | Result |
|---|---|
| (a) Under `style-src 'self'` | Refused: only `style="…"` attributes in the markup that MathLive writes through `innerHTML` (`style-src-attr`): 7 for an empty field, 42 once the quadratic formula is in it. The formula collapses. **Not** refused: its five constructed style sheets. It adds no `<style>` element |
| (b) Served from the app, nothing else | Yes. One file is asked for, the program itself. Its fonts are KaTeX's, which the page has already under the same names; sounds `null`; on-screen keyboard `manual`, menu empty, LaTeX mode off. No `eval`, no `new Function` in the source |
| (c) Keyboard | `^`, `_` by character. `/` only by the key's place on a guessed keyboard layout: on a Slovak one that is another key, and Ctrl+Z can become redo. Both replaced by our own. Its Tab only finds empty places and otherwise leaves the field, so Tab is ours too. Its `focus()` waits for a timer; the browser's own is used. Screen reader: a text box with our name and the formula read out, and the caret's place as a live message, in English only |
| (d) LaTeX both ways | The three examples and every button's piece survive, also empty. `\ce{}` is shown and kept but cannot be typed into. Changed or lost (and so refused): `\boldsymbol`, `\pmb`, `\middle`, `\tag`, `array` with `\hline` |
| (e) Weight | 790 KB (216 KB gzipped) in a file of its own, loaded when the box first opens; 144 to 188 ms from Enter to the caret the first time (three runs, debug build) |

**Choice 1: under the policy as it is.** MathLive offers a hook for its markup (`MathfieldElement.createHTML`, meant for Trusted Types). There every attribute that a formula can write is removed, the style attribute gets a name that is random at each start, and the value is set through `element.style` in the same step, before MathLive measures. The policy allows that, and KaTeX works the same way. No frame (choice 2) is needed, and the page's policy did not change.

Fragile spot: the value is set by an own `innerHTML` setter on the field's `content` part. A new MathLive version may draw differently; the version is pinned, and the render check fails on any refusal by the policy.

## Repairs after the review

- F1: SECURITY §4 says what was open and how it is closed. A paste is first read by a field of its own, which is removed before anything is drawn, so there is nothing to undo and nothing for redo to bring back.
- F2: the field's column no longer grows; a long formula scrolls inside, with the caret in view.
- F3 in part: `30^\circ` opens in the visual tab. `9{,}81\ \mathrm{m/s^2}` is still refused.
- F4: the field is at most 40 % of the window high and scrolls.
- Found on the way: one Ctrl+Z took back a pasted or inserted piece together with the letters typed before it. Each is its own step now.

## Different from the drawing

- Chemistry is a switch for upright letters in the visual tab, because `\ce{}` cannot be typed into. Stored: `\mathrm{H_{2}O}`.
- The buttons' pictures, "Cancel" and the letters are the app's own (KaTeX's letters, as in the note), not the hand-drawn ones.

## Not checked

- A real screen reader and a real keyboard, a dead `^` key in particular (its text was sent, not the key).
- macOS: the web view there has constructed style sheets, but nothing was run.
- A key typed within the first 150 ms after the box opens for the first time is lost.
