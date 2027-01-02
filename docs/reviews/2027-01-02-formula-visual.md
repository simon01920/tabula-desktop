# Review: the visual formula field

Reviewed: branch `feature/formula-visual`, uncommitted work on top of its HEAD, 2027-01-02. Independent review; no product code changed. Starts of the app: 3 of 10 (one was refused as stale before it started, because this review's own `pnpm build` had renewed the bundle; the debug app was then rebuilt).

**Verdict: FAIL (REJECT), for two small and local reasons.** F1: pasted LaTeX can set any CSS in the field, which SECURITY §4 says cannot happen. F2: a formula wider than the field runs out of it and the caret is lost. The look, the keys, the tabs and the accessibility tree are good.

## Must change before the merge

### F1. Pasted LaTeX chooses its own style (security, high)

`formula-visual.ts:35` renames MathLive's `style` to `data-style`; line 47 sets every `[data-style]` by script. MathLive's `\htmlData{key=value}` writes `data-<key>="<value>"`, so `\htmlData{style=…}` produces exactly the name that our code trusts. MathLive 0.112.1 checks `\htmlStyle`, colours, `\bbox` and `\enclose` against a list; **this route goes past all of it, and it is our own code that opens it**. The value also stands first in the tag, so it wins.

`isForbidden` (line 66) is meant to stop it on paste (`VisualField.svelte:94`), but it reads the raw text:

| Pasted | Guard | Result |
|---|---|---|
| `\htmlData{style=…}{x}` | stopped | – |
| `\csname htmlData\endcsname{style=…}{x}` (also `Style=`) | **passes** | arbitrary CSS |
| `application/json+mathlive` with `"\u005chtmlData"` | **passes** | arbitrary CSS (tried in a headless browser under the app's policy) |
| `\csname href\endcsname`, `\csname class\endcsname`, `\csname cssId\endcsname` | **passes** | an inert `href` on a `<span>`, a class or an id inside the field; no harm found |

Seen in the real app: `position:fixed` with a large size hides the **whole formula box**, with Insert and Cancel, behind any text and colour (`elementFromPoint` at Insert gives the field). It does not get past the box: the popover holds and clips it, also with negative offsets. A `url(https://…)` in the style is refused by `img-src`; `data:` pictures are allowed, so a drawn fake button is possible. No script, no navigation.

Fix, both parts:
1. In `createHTML`, remove what arrives under that name before renaming: `tag.replace(/ data-style="[^"]*"/gi, "")`. Tried in the headless browser: the attack sets nothing, and a fraction keeps its styles. A random name for each start would do as well.
2. Judge a paste by what was understood, not by its text: after it, if `isForbidden(read(field))`, undo it. `read` gives the plain `\htmlData{…}` back for every spelling above.

Then correct the sentences in `SECURITY.md` §4 ("The values come from MathLive's own layout … also not by pasting").

Test added by this review: `apps/desktop/tests/formula-visual-review.test.ts`. **Two of its three cases fail today and must pass after the fix.**

### F2. A long formula runs out of the field (high)

At 1440 px, both roots of a quadratic equation in one line: the caret is at x = 1081, the field ends at 909. The formula is drawn over the field's border, the whole box gets a scroll bar, and the student types without seeing it. At 600 px the box scrolls 830 px sideways. The render check only tries short formulas.

Cause: the field's own grid column grows with its content (`VisualField.svelte:114`, `display: grid` without a column). Fix, tried in the headless browser: `grid-template-columns: minmax(0, 1fr)` on `math-field`. The formula then stays inside, and MathLive scrolls to the caret when typing and with Home. Add a long formula to the render check.

## Should change; may wait

- **F3, medium. `30^\circ` is refused** ("can only be edited as LaTeX"), as is `9{,}81\ \mathrm{m/s^2}`. For the first, KaTeX draws the same picture; only a class differs (`mbin` against none, inside an exponent), and `drawn` (line 73) compares it. Degrees are everywhere in school notes. Ignore the spacing classes inside `mtight`.
- **F4, medium. A giant formula from a note makes a giant field.** `\rule{900em}{900em}` passes, because KaTeX caps sizes and MathLive does not: Save then lies 23,700 px down. Escape still works. Give `.holder` a `max-height` with scrolling.
- **F5, low. Keys before the first caret.** With a key every 30 ms after Enter, the first 4 of 9 were lost at the first opening after a start; none at later openings. A fast typist loses one character, once. Loading the file when the slash menu opens would remove it.
- **F6, low. Undo after `1/2`** goes through a state that shows `1/` as plain characters.
- **F7, low.** The line `editor.formula.unfit` is a live region that is `display: none` while empty (`.hint:empty`); some screen readers do not announce such a region when it appears.

## Security, the rest

- **From a note: safe.** `\verb|\csname htmlData…|`, `\htmlData`, `\csname htmlData…` and a line break with a comment: every one opens on LaTeX, and no frame showed a fixed element (watched frame by frame). `show` compares after reading, which is why it holds where the paste guard does not.
- **In a note** KaTeX draws with `trust: false`, `maxExpand`, `maxSize`, unchanged. The stored attack shows a red `\htmlData` and nothing else.
- MathLive starts only when the student opens the box. After loading: no new element, style sheet or adopted sheet on the page; `window` gains `MathfieldElement` and `mathVirtualKeyboard`; the on-screen keyboard is not visible; the menu is empty, also after a right click; the key list holds only moving, selecting and deleting. Its listener for window messages accepts only the app's own origin (read in the source).
- No refusal by the policy in any run, except SvelteKit's known one. No request to another address except the blocked one of the attack.
- Typing `\` starts no LaTeX mode.

## Dependency

MIT (LICENSE.txt and package.json), no dependencies, version pinned, NOTICE and PROVENANCE updated. 809 KB (223 KB gzipped) in a file of its own that only the note page names, in a dynamic import; it is not in `index.html`. `check-deps` accepts it. Its release date is taken from the implementer's notes, not checked.

## Against the drawing

Seen at 1440 and 600 px, light, dark and dark paper, also in Slovak.

| Drawing | Built | Judgement |
|---|---|---|
| Title left, [Visual / LaTeX] right, small radius | same place; the app's rounder control | right: one control in the whole app |
| Twelve buttons, groups, symbols | same order and sizes | matches |
| The button in use marked | same | matches |
| Field at least 84 high, blue border, 26 px | same | matches |
| The place being edited tinted, empty places dashed | same | matches |
| Hint with keys, in one line of text | same words; wraps to two lines | fine |
| Hand-drawn letters | KaTeX's, as in the note | better: what you see is what the note shows |
| `a` over `b` at 11 px | smaller, hard to read | polish; from the earlier step |
| Cancel as a filled button | the app's quiet button | fine |
| Chemistry as a piece | a switch for upright letters | see below |

**Chemistry is acceptable, no condition.** `2H₂ + O₂ → 2H₂O` typed by keys looks right in the field and in the note. In Markdown `\mathrm{}` is understood more widely than `\ce{}`; HTML gives clean MathML. Word gets the LaTeX as text either way, which is not new. `\ce{}` formulas are kept and can be edited in the LaTeX tab.

## Behaviour

- The three examples by presses and by keys, Tab through the places and out, Shift+Tab, Escape, Enter: the render check covers them and passes. Confirmed again here: a selection becomes the argument (`\frac{a+b}{2}`, `a\sqrt{b}`), a matrix with Tab, undo and redo inside the field, the focus returns to the note.
- Opening an old formula and saving it unread, or typing, undoing and cancelling, leaves it as it was (`x = {a} ^ 2`).
- Just over 100 formulas were put through both ways: matrices, cases, limits, sums, `\text{}` with Slovak letters, `3{,}14` and `3,14`, units, accents, `aligned`. Accepted ones come back with the same meaning; the differences are added braces. Refused ones say so and are not touched. No silent change was found.
- To know, not to fix: `x^2+1` typed straight on stays in the exponent (the arrow leaves it, as the hint says); `(a+b)/c` keeps its brackets in the numerator, Word drops them; plain text pasted loses its spaces.

## Accessibility and texts

Tab list, tab panel, names, and the field as a text box with its formula read out are in the tree (render check). Order: field, checkbox, Cancel, Insert. The caret stands still with reduced motion. MathLive reads formulas in English, also in Slovak. Slovak texts are informal and read well; the counts in `UNTRANSLATED.md` match the seven new texts.

## Gates

`pnpm lint`, `pnpm check`, 263 tests, `pnpm build`, `node scripts/check-deps.mjs`, `ONLY=formula` of the render check: all pass (before this review's test was added).

## Not checked

A real screen reader, a real keyboard with a dead `^`, macOS, and Animations None as the app's own setting (only the system's reduced motion). The clipboard was simulated: that a website can hand over `application/json+mathlive` through the real one was not tried; plain text is enough for F1.

---

# Re-review

Same worktree, still uncommitted, 2027-01-02. Starts of the app: 2 of 5. No product code changed.

**Verdict: PASS WITH CONDITIONS.** F1 and F2 are repaired. The lead may commit now, and merge `feature/formula-visual` into `feature/shell` once R1 to R3 are in: a few lines in `formula-visual.ts`, each with a test. No third review is needed for them.

## Conditions

- **R1. A paste with very deep nesting leaves a field behind.** `paste` puts its throwaway field into `document.body` and calls `trial.insert`, which throws beyond 128 levels; `trial.remove()` is then never reached. Seen in the app: after two such pastes two stray fields stood in the page, below the window's edge and outside the box that contains drawing; the error was not caught and the student was told nothing. Use `try … finally { trial.remove(); }` and answer `false` when it throws.
- **R2. A very long paste freezes the app.** 12,000 characters took 26 s, and only Insert then says that the formula is too long. Up to 4,096, the limit that exists already, a paste takes about 0.1 s (headless). Refuse `text.length > LONGEST` before anything is read.
- **R3. `/` splits a decimal number with a comma.** `3,5/2` typed in the visual field gives `3,\frac{5}{2}`, and `0,25/x` gives `0,\frac{25}{x}`: a different number, from the key that the hint recommends. The first review missed this. `MathfieldElement.decimalSeparator = ","` gives `\frac{3{,}5}{2}` (tried in the headless browser); set it from the interface language. `9{,}81` and `3,14` still open in Visual with it.

## The style path, attacked again

About 50 spellings, each three ways: pasted, put into the field past every guard, and opened as a note's formula. In a headless browser under the app's policy; the main ones again in the app.

| Attempt | Result |
|---|---|
| `\csname`, also with character codes inside; `^^5c`, `^^^^005c`; `\noexpand`; `\bgroup` | refused, field unchanged |
| `\def`, `\newcommand`, `\renewcommand`, `\let` | refused: MathLive defines nothing, it sees the plain command |
| Nested groups, matrix, exponent, root index, arrows, `\phantom`, tooltips, inside `\ce{}` and `\text{}` | refused |
| `\char`, `\unicode`, `\string`, split `\csname`, the optional part of `\placeholder` | accepted as harmless text; no style |
| HTML with `data-style`; MathLive's own JSON | never read; only LaTeX and plain text are |
| Drag and drop; text inserted as typed | nothing arrives; arrives as plain characters |
| LaTeX tab to Visual; a formula from a note | stays on LaTeX |
| Redo after a refusal | does not bring it back |

- **Colours and sizes carry nothing else.** `url(`, `;position:fixed` and the like in `\textcolor`, `\colorbox`, `\fcolorbox`, `\bbox`, `\enclose` and `\fontfamily` never reached a style, and no request left. `var(--btn)` is accepted as a colour: harmless. Huge sizes are possible, but `contain` and the largest height hold: with seven giant formulas, Insert stayed visible and could be clicked.
- **Is the random name protection or noise? A real second wall, for this attack.** A formula is fixed text: it can neither read the page nor guess 122 random bits. With the stripping removed, the style attack still failed; with a fixed name and no stripping it worked. It would not help against script in the page, but that would have won already.
- **The tests notice.** Tried on copies outside the worktree: without the stripping one test fails, on `\cssId` (not on a style, because of the second wall); without both, three fail, two of them this review's. With only the random name gone nothing fails, so no test guards it; acceptable, as the stripping alone is enough.

## The other claims

- **Long formulas:** at 1440 and 600 px the caret stays inside the field at the end, at the start and after 25 steps to the right; the box does not scroll sideways.
- **Height:** giant formulas stop at 40 % of the window and scroll.
- `30^\circ` opens in Visual. Ctrl+Z takes back the paste alone.
- **`9{,}81\ \mathrm{m/s^2}` on LaTeX is acceptable, not a condition.** The comma is not the cause: `12{,}5\ \mathrm{km/h}` opens in Visual. The cause is a power inside `\mathrm{}` after other signs, which MathLive moves outside. The box says so and changes nothing, and every unit typed in Visual in this review opened in Visual again. It concerns formulas from elsewhere. Worth a later step, since `m/s^2` and `kg/m^3` are common.

## Gates

`pnpm lint`, `pnpm check`, 269 tests, `pnpm build`, `node scripts/check-deps.mjs` and `ONLY=formula` in the app: all pass. The first opening took 430 ms to the caret this time, on a busy computer.

Still not checked: a real keyboard with a dead `^`, a screen reader, macOS, the real clipboard (pastes were simulated).
