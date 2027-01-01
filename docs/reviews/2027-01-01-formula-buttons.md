# QA review: the formula box's buttons ("Buttons first")

Date: 2027-01-01. Reviewer: independent QA; wrote none of the reviewed code. Reviewed: the uncommitted work on `feature/formula`, on top of `0b05478`: `FieldForm.svelte`, `formula-input.ts`, their tests, the texts and the documents. The debug build was made again (the tooling refused the old one as stale); four starts, all through `scripts/test-copy.mjs`, second screen.

## Verdict: PASS WITH CONDITIONS

The three examples come out exactly as drawn, every piece renders, Tab never traps, and the box keeps to the drawing. One fault breaks a formula made only with the offered buttons (F1); it must be repaired before the commit.

## Findings

| # | Severity | Where | Finding | Fix |
|---|---|---|---|---|
| F1 | **Before the commit** | `formula-input.ts`, `insertSymbol` | A symbol pressed in front of a space gets no space of its own and the caret stays directly behind the command, so the next letter joins it. In the app: Integral, `0`, Tab, `1`, Tab, π, `r` gives `\int_{0}^{1} \pir \, dx`, and the box says "cannot be shown yet" and blames the braces. This is the normal place for an integrand, and holds for all symbols that are a command | Always add the space, whatever follows; one test for the integrand |
| F2 | Before the commit (small) | `EDITOR.md` §2.6 and the comment at `write` in `FieldForm.svelte` | "Ctrl+Z takes a piece back" is true in one step only without a selection. With a selection, one Ctrl+Z removed the piece and left the selected text missing (`abc`, `ab` selected, Fraction, Ctrl+Z: `c`). Typing over a selection did the same in the same run, so it may be the web view or the simulated keys, not this code | Try it once with a real keyboard. If it is real, say so in the document or file it; no undo stack of our own for this |
| F3 | May wait | `formula-input.ts`, `structures`, matrix | The matrix icon fills about 32 of the button's 36 px, its neighbours about half of that, and its button is 47 px wide | `\left[\begin{smallmatrix}…\end{smallmatrix}\right]` as the icon: 23 % lower, renders under the same options |
| F4 | May wait | `schema.ts`, `mathOptions`; not caused by this work | `\vec{}` in any note: the policy refuses the arrow's style attribute, and the arrow is 0 px wide, so **it is not seen at all**, not just logged. See the row below | see below |
| F5 | May wait | `insertPiece` | A selection that cuts through braces (`a}{b` in `\frac{a}{b}`) gives a formula that cannot be shown; the friendly line appears and undo is there | none needed now |
| F6 | May wait | `write` | At the limit of 4,096 characters a button does nothing and says nothing | Show the existing "too long" kind of message |

## What was checked

| Check | Result |
|---|---|
| Examples | `\frac{3}{4}` and the quadratic formula: unit test and `ONLY=formula`. The integral: unit test, and in the app with real mouse events on the button: `\int_{0}^{1} x^2 \, dx`, caret before ` \,`, preview shown |
| Insertion at the edges | Start, end, empty field, selections, nested and escaped braces (`\{ \}` is never a stop), unbalanced braces, `\\{`, environment names: right, except F1 and F5. Largest inputs: 0.3 s for 4,900 adjacent pairs (more than the field takes), 29 ms for a usual long formula |
| Undo without a selection | One step for a piece and for a symbol, and the typed text before it stays |
| Tab | From the last pair: "In the line of text", Cancel, Insert. Shift+Tab from the first pair: symbols, group, pieces. No trap |
| Enter, Escape | Enter stores `a+b`; Escape after a change stores nothing and leaves an existing formula as it was; the focus returns to the text |
| Keyboard and names | One Tab stop for each row; arrows wrap; Home and End work; no control without a name; the groups are real radio buttons, so the choice is announced; a focus ring of 1.6 px on every stop |
| Animations = None | Animation name `none`, 0 running animations |
| Marking | At scales 1, 1.25, 1.5 and 2, both themes, a formula of five lines with a long unbroken run: field and marks have the same size and metrics, and the marks lie on their text in the pictures. The box stays inside the window, nothing scrolls sideways |
| Look | Order, sizes and spacing match the drawing and DESIGN_SYSTEM in both themes at 1440 and 600 px, except F3 |
| Texts | 60 new keys, none changed or removed; total 853, as the list says; each has its row, `sk` in `review` and the 11 others in `untranslated`. English is plain. For the owner's Slovak review: "Vyplýva" (implies) and "Patrí" (element of) are short for a tooltip |
| Commands | `pnpm lint` and `pnpm check`: clean. `node --test`: 193 of 193. `ONLY=formula`: ok, no policy errors |

## Inline styles in KaTeX under `style-src 'self'`

KaTeX sets most styles through the style object, which the policy allows. Each piece, icon and symbol offered here was rendered in both display modes against a stand-in document that records `style` attributes: **none writes one**, also not with fractions, sums or a matrix inside the brackets and the matrix. Of what a student can type or paste, these do:

- `\vec`: the width of the arrow. Measured in the app: 0 px wide, so it is not seen;
- `\oiint`, `\oiiint`, and `cases` (its tall brace) from three rows on: also a width. What they look like without it was not tried;
- `\pmb`, `\fcolorbox`: by reading, only the hidden MathML copy, so a message in the log and nothing to see.

Proposed row for [KNOWN_ISSUES](../KNOWN_ISSUES.md) (take the next free number):

| # | Issue | Where | Proposed fix | Must be settled |
|---|---|---|---|---|
| KI-49 | A typed or pasted `\vec{}` shows no arrow: KaTeX gives it its width by a style attribute, which the content security policy refuses. `\oiint`, `\oiiint` and `cases` from three rows on lose a width the same way (look not tried); `\pmb` and `\fcolorbox` should only log a message. The Vector button writes `\overrightarrow{}` and is not affected | `apps/desktop/src/lib/editor/schema.ts`, `mathOptions`; [reviews/2027-01-01-formula-buttons.md](2027-01-01-formula-buttons.md), F4 | `macros: { "\\vec": "\\overrightarrow{#1}" }` in `mathOptions` (tried outside the app: no style attribute); look at the others in the app; the policy stays as it is | before M1 is accepted |

## Not checked

- A real screen reader, and a real keyboard (all keys were simulated through the debug protocol).
- macOS.
- The app's own zoom: scales were set through the debug protocol.
