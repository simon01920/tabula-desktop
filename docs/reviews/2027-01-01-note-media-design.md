# QA review: pictures, files and embeds in a note, the specification

Date: 2027-01-01. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: PASS WITH CONDITIONS.** The text describes the approved drawings faithfully. Make the changes C1 to C5 (text only), then these documents can be committed as the specification for the build. C1 changes one thing the owner saw in a drawing, so tell the owner.

Reviewed: the uncommitted changes in `docs/` on `feature/shell`: DESIGN_SYSTEM (§2, §3.5, §7, §8.12 to §8.16, §8.26, §9, §12.1), EDITOR §2.4 and §2.5, EDITOR_SCHEMA line 106, SECURITY §5 and §13, SHORTCUTS, one row of DECISIONS.

Method: the styles and markup of all four concept pages compared with the text, number by number; 10 of the 77 pictures looked at; contrast calculated; the built question before a program read on the branch `feature/attachments`. Nothing was started. Line numbers are those of the working copy.

## 1. Conditions

**C1 (high). Who asks before a program is opened? Two specifications disagree.** The new text describes a dialog drawn by our page (`DESIGN_SYSTEM.md:549`). The branch `feature/attachments` has the same row of SECURITY §5 with another rule, and has built it: "Rust asks in a dialog of the system, because a script in the page could answer one of ours". That reason is good: the question is the last barrier before a program runs, and the page is the part that shows foreign content. Both branches change the same line, so the reason could also be lost in the merge.

The new key rule cannot be kept there either. In a system dialog the first button, Cancel, has the focus, so Enter cancels and Esc cancels. But a student who tabs to Open and presses Enter opens the file, as in every program. That is a deliberate act and is also what a screen-reader user expects: an Open button that ignores Enter in silence would look broken.

*Keep the system dialog.* Replacement texts:

- `SECURITY.md:109`, from "with two buttons" to "asks again": *with the buttons **Cancel**, **Show in folder** and **Open**. **Rust asks, in a dialog of the system**, because a script in the page could answer one of ours. **The safe answer is the default:** Cancel has the focus, so Enter or Space pressed while the question appears, and Esc, never open the file. Open must be reached with Tab first. Cancel and Show in folder do not count as the answer: the next opening asks again. "File" means the exact content: after a change the app asks again.*
- `SECURITY.md:240`: *Enter, Space and Esc pressed at once in the question never open it*.
- `DESIGN_SYSTEM.md:549`: *the system's own dialog ([SECURITY §5](../specs/SECURITY.md#5-filesystem-links-attachments)) with one sentence, "*name* is a program. Open it?", and the buttons Cancel (focused), Show in folder, Open. The drawn dialog is not built: the page may not answer this question.* Mark **P**.
- `EDITOR.md:357`: *a system dialog with Cancel (which has the focus), Show in folder and Open ([SECURITY.md](../specs/SECURITY.md) §5, §5.1)*.
- `SHORTCUTS.md:42`: *Not the question before a program is opened: it is a dialog of the system and has no such key*.

If the owner wants the drawn dialog all the same, it needs a window of its own that notes and websites cannot reach. That is a separate task.

**C2 (medium). A video cannot be resized without dragging.** `EDITOR.md:365` says "side handle or menu" and `DESIGN_SYSTEM.md:930` "Everything a drag does is also in a menu", but the "⋯" menu of a file has no size (`:874`, and so in the drawing). The arrow keys on the handle do not replace this for someone who can only click (WCAG 2.5.7). *Add to `DESIGN_SYSTEM.md:883`:* *its "⋯" menu is that of a file, with **Size** after Save a copy: the size menu of a picture (P)*.

**C3 (medium). Selecting a picture would move the text.** `DESIGN_SYSTEM.md:858` shows "Add a caption" under every selected picture without one. That line is about 30 px high, so the text below jumps at each click, against §3.5 ("Blocks of a note move only to make room for what the student just put in or resizes"). The drawing has the field only after Caption was chosen. *Replace `:858`:* *Empty caption | nothing is shown, also when the picture is selected. **Caption** in the bar or the menu opens a text field (§8.15) under the picture with "Add a caption"* and in `EDITOR.md:349` the sentence "A selected picture without one shows …" by: *"Caption" in the bar or the menu opens a field with "Add a caption";*.

**C4 (medium). Focus and keyboard have gaps.** All of this fits into `DESIGN_SYSTEM.md:930` and SHORTCUTS §4.

| Gap | Text to add |
|---|---|
| On the dark video bar the focus ring `ink` cannot be seen: 1.05:1 in the light theme over a white picture. The drawing uses white, the text does not say so | `:881`: *focus on a control of the bar: 2 px white* |
| The ring "inside the website" lies under the site in the drawing, so the picture shows none | `:919`: *drawn over the frame, without taking the pointer* |
| No way is given to volume, full screen, speed, Open and "⋯" by keyboard | *Tab from the selected block goes through its controls in their order, then to its handle, then on. Esc goes back to the block. In a table cell the Tab after the last handle goes to the next cell* |
| "↑ ↓ always leave the block" (`SHORTCUTS.md:101`) contradicts the height handle (`:83`) | *↑ ↓ on the block itself always leave it; on the handle of a height they change it*. Also name Tab in this row: it indents a list and changes the cell elsewhere |
| "Named by kind and name" is not enough for a picture, which has no name | *"Picture: " and its description, else "Picture without a description"; "File: ", "Sound: ", "Video: " and the file's name. The caption belongs to the picture (`figure`, `figcaption`). "Copied", a refusal with its reason and "Waiting for sync" are announced politely, the progress is not* |
| The larger picture has no role | `:865`: *a dialog named "Larger picture"; the focus starts on Close, Tab stays inside, Esc and Space close it, and the focus goes back to the picture* |
| A handle is written "when the key is released" | *or when the handle loses the focus* |

**C5 (low). Small corrections.**

| Where | Change |
|---|---|
| `EDITOR.md:365` | "in percent of the text column" → *in percent of the width the block has*, as in EDITOR_SCHEMA line 106. In `EDITOR.md:344` and the schema add that in a list, toggle, quote or callout this is the room inside it |
| `DESIGN_SYSTEM.md:881, 884` | the track is 6 high with a 12 px dot: *clickable 24 high*. The same for the word Open on cards: *clickable 28 high*. §9 asks for at least 24 |
| `DESIGN_SYSTEM.md:885` | "below 860" is a width of the window. Use the rule of the website bar: *at a block narrower than 600* (P) |
| `DESIGN_SYSTEM.md:199` | only the picture and the page say how they land. Add what was drawn: *a file card fades in and comes down 14 px* |
| `DESIGN_SYSTEM.md:891` | the "⋯" menu of a link card is not described: *as for a website, with Show as page in place of the three heights* (P) |
| `DESIGN_SYSTEM.md:860` | add: *when neither edge of the picture can be seen, 12 inside the visible part* (P). Otherwise a tall picture hides its own bar |
| `DESIGN_SYSTEM.md:932`, "Not drawn" | add the volume control, the choice of the speed, and the player on macOS |
| `DESIGN_SYSTEM.md:906` | the branch `feature/attachments` also gives a file card to a picture above 200 MB and an SVG above 10 MB: the reason then names the size |
| `PLAN.md:112` | N13 still waits for "the look of these blocks (DESIGN_SYSTEM §12.1)". It is §8.26 now |

## 2. Fidelity

Every size, radius, padding, width and wording compared agrees with the drawings: picture bar, size menu, "⋯" menus, handles, number, guides, file sheet, file card, sound, video, link card, website bar, `/embed`, the menu after pasting, all states, drop place, slash and insert rows. The motion values agree with the motion page and with §3.5; Faster changes only the landing; None and reduced motion keep what informs.

- In the text but not in a drawing: C3, and what is marked P. In a drawing but not in the text: the white focus ring and the landing of a file card (above), and the play button that darkens under the pointer (`rgba(16,18,26,.88)`; add it to `:880`).
- The only new colour is `media-bar`, and it is named. Everything else uses existing tokens. The label on the drop line, the number and the handles use `btn`, as they should.

**Contrast**

| Pair | Value | |
|---|---|---|
| White on `media-bar` | 8.09 over white, 19.37 over black | correct as written |
| White on a control of the bar under the pointer | 5.00 at worst | enough |
| Empty part of the video track on the bar | 2.28 to 2.84 | allowed as for the progress bars of §8.15: the time stands beside it. Say so |
| Handle | its white ring and the blue have 6.05 in light and 4.82 in dark | visible on any picture |
| Dashed `edge` on the page | 3.93 light, 4.64 dark | enough |

## 3. The schema

Nothing in the four documents needs an attribute that the schema lacks. A file has no alignment and there is no row of pictures; both are said openly.

**Height of a picture: I propose a cap when it is put in.** A phone photo in portrait (3:4) at full width is 853 px high, a phone screenshot about 1,390: taller than the window. A cap when drawing, as for videos, would change what an absent `width` means. So write a `width` at the moment of insertion instead, which needs no change of the schema. *Text for `EDITOR.md:344`:* *A picture that would stand higher than 640 px gets, when it is put in, the `width` that makes it 640 high (3:4 in the full column: 75 %). "Natural size" removes it.* Recommended before N13 is built, not a condition.

## 4. The designer's decisions

| Decision | Opinion |
|---|---|
| A file card is selected by one click; Open or a double click opens | **agreed.** It matches the picture, and a card can be moved or deleted without starting another program. For a video say what a double click on its picture does; I propose full screen, because Open is written right below |
| A link card opens the browser with one click | keep, but note that it is the one card that does. It can still be selected with the arrow keys and through "⋯" |
| "Replace" | the documents offer it for **pictures only**, not for files as the review request said. Pictures only is right: for a file, delete and drop do the same. Say in `DESIGN_SYSTEM.md:861` that it is left out for a picture made by AI, not greyed |

## 5. Shortcuts

No clash with the application's keys or with the rules of §1. Space, Enter and the arrows count only while the block itself is selected, and a letter key is used nowhere. The one contradiction and the missing Tab are in C4. The rows are rightly marked as proposed.

## 6. Embedded websites and the keyboard

Good as written: Tab never falls into a frame, Enter goes in, there are stops before and after it, leaving the window and coming back frees the student from a page that keeps Tab, and the bar has Leave. Whether the two stops really work in WebView2 and WebKit can only be seen in the built app.

## 7. Not checked

67 of the 77 pictures (their pages were read as code); how the handles and menus of the concept feel in use; macOS; a screen reader; Slovak wording, which is not drawn.
