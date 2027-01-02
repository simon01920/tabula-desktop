# Keyboard shortcuts (single table)

Status: **PROPOSED.** This is the only place where shortcuts are assigned. [../DESIGN_PROPOSAL.md](../DESIGN_PROPOSAL.md), [EDITOR.md](EDITOR.md), [FLASHCARDS.md](FLASHCARDS.md), [../DESIGN_LANGUAGE.md](../DESIGN_LANGUAGE.md) and [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) link here and assign nothing themselves.

Part of the application keys is built (sidebar, inspector, regions, back and forward, the first four views, settings, zoom, the command palette, the new page, and F2, Delete and the arrows in the sidebar tree and the page lists); the global hotkey is not. The choices rest on documented system behaviour; the checks in §5 run at M1 (editor) and M2 (global hotkey) and may change rows.

## 1. Rules used to choose them

1. **No Ctrl+Alt combinations on Windows.** Ctrl+Alt is AltGr, which Slovak, Czech and German layouts need for ordinary characters.
2. **No Control+Option combinations on macOS.** That pair is the VoiceOver modifier.
3. **No keys that need AltGr or Option on Central-European layouts** (`\`, `[`, `]`) as the only way to reach a command.
4. **No macOS system shortcuts**: Cmd+Period (cancel), Cmd+Comma (settings, used for exactly that), Control+Cmd+F (full screen), Cmd+Shift+3, 4, 5 (screenshots).
5. **F11 stays full screen** on Windows.
6. **Zoom keeps its usual keys**, because zoom is an accessibility need (WCAG 1.4.4): Ctrl/Cmd with `=`, with `+`, with `−`, with `0`, and the number pad.
7. **Digit shortcuts bind to the physical key**, so they work on layouts where digits need Shift.
8. **Single-key shortcuts work only while their list or grid has focus**, never while typing, and can be switched off in Settings (WCAG 2.1.4).
9. One command, one shortcut. The same keys never mean two things in the shell and in the editor.
10. **Every command is also in the command palette**, so no command depends on a shortcut that a layout or a system setting might take away.

## 2. Application

| Command | Windows | macOS |
|---|---|---|
| Command palette: finds notes, subjects, tasks and exams; the same keys close it | Ctrl+K | Cmd+K |
| New page, under the subject that is open (else unfiled), with its title ready to type. One page for each press | Ctrl+N | Cmd+N |
| Make homework (from the selection, or add one when nothing is selected) | Ctrl+Shift+M | Cmd+Shift+M |
| Global quick add, system-wide. **Off until enabled in Settings**, configurable, reports a conflict instead of failing silently | Ctrl+Shift+Space | Cmd+Shift+Space |
| Go to Today, Timetable, Tasks, Exams (built), Review (Ctrl/Cmd+5, **not built**) | Ctrl+1 … Ctrl+5 | Cmd+1 … Cmd+5 |
| Move focus between sidebar, page and inspector | F6, Shift+F6 | F6, Shift+F6 |
| Show or hide the sidebar | Alt+Shift+S | Control+Cmd+S |
| Show or hide the inspector | Alt+Shift+I | Option+Cmd+I |
| Back, forward | Alt+←, Alt+→ | Cmd+[ , Cmd+] and Control+Cmd+←, Control+Cmd+→ |
| Find in page | Ctrl+F | Cmd+F |
| Replace in page | Ctrl+H | Option+Cmd+F |
| Focus mode | Ctrl+Shift+F | Cmd+Shift+F |
| Read aloud: start or pause (the note or the selection); Esc stops | Ctrl+Shift+U | Cmd+Shift+U |
| Print the open note, with the system's print dialog. With no note open the keys do nothing. Every export, PDF and Markdown too, is in the page's menu and the palette, without keys | Ctrl+P | Cmd+P |
| Settings | Ctrl+, | Cmd+, |
| Zoom in, out, reset. **Built:** the web view's own zoom, tried with real keys on Windows; macOS not checked | Ctrl+= or Ctrl++, Ctrl+−, Ctrl+0 | Cmd+= or Cmd++, Cmd+−, Cmd+0 |
| Undo, redo the last change to the planner, when the focus is **not** in a text field (a text field keeps its own undo). In progress | Ctrl+Z; Ctrl+Shift+Z or Ctrl+Y | Cmd+Z; Cmd+Shift+Z |
| Move focus to a toast while one is shown: it joins the regions of F6. **Proposed** | F6, Shift+F6 | F6, Shift+F6 |
| Confirm a dialog or an editing form. Not the question before a program is opened: it is a dialog of the system and has no such key | Ctrl+Enter | Cmd+Enter |
| Close an overlay, cancel chips or a form, leave focus mode | Esc | Esc |
| **Context menu** for whatever has focus: pages, subjects, lessons, tasks, exams, absences, rows of the trash and of search, and in an empty view what can be made there (built; a right click does the same). A field for words has the web view's edit menu (without redo, which WebView2 never shows); in an embedded website only selected words have one, with Copy (Windows; macOS is open, KI-56). In the editor it is one menu holding the block commands and, inside a table, the table commands | Shift+F10 or the menu key | Shift+F10 |

## 3. Lists and grids (only while the list or grid has focus)

| Where | Keys |
|---|---|
| Any list | ↑ ↓ move; Enter open; Delete or Backspace delete, with Undo |
| Page lists, sidebar tree | F2 rename; Delete or Backspace (tree: Delete) moves to Recently deleted, with Undo. In the tree also Home, End, → open, ← close or to the parent, Shift+F10 or the menu key for the page's menu |
| Page lists. **Proposed** | Shift+↑, Shift+↓ extend the selection |
| An editable chip with the focus (quick add, homework). **Proposed** | Backspace back to the guessed value |
| Tasks | N new task; Space complete or reopen |
| Timetable | arrows move between cells; Enter on a lesson opens its notes; Enter on a free cell starts quick add; Space shows the lesson in the inspector |
| Flashcard preview | ↑ ↓ move; A accept; E edit; R reject |
| Review | Space or Enter reveal; 1 2 3 4 grade (Again, Hard, Good, Easy); E edit; S suspend; O open source; Ctrl/Cmd+Z undo the last grade; Esc leave |

## 4. Editor

| Command | Windows | macOS | Note |
|---|---|---|---|
| Bold, italic, underline | Ctrl+B, Ctrl+I, Ctrl+U | Cmd+B, Cmd+I, Cmd+U | required by the brief |
| Strikethrough | Ctrl+Shift+S | Cmd+Shift+S | Tiptap default |
| Inline code | Ctrl+E | Cmd+E | Tiptap default |
| Highlight | Ctrl+Shift+H | Cmd+Shift+H | Tiptap default |
| Link | Ctrl+Shift+K | Cmd+Shift+K | Ctrl/Cmd+K is the palette |
| Link to a page | `[[` then its name; in the menu ↑↓, Enter, Esc | same | a selected link: Enter opens it, Delete removes it |
| Heading 1, 2, 3 | Ctrl+Shift+1, 2, 3 | Option+Cmd+1, 2, 3 | replaces Tiptap's Ctrl+Alt on Windows (rule 1); avoids the screenshot keys on macOS (rule 4) |
| Normal text (turn the block into a plain paragraph) | Ctrl+Shift+N | Option+Cmd+0 | Windows: as "Normal" in Word |
| Numbered list, bullet list, to-do list | Ctrl+Shift+7, 8, 9 | Cmd+Shift+7, 8, 9 | Tiptap default |
| Quote | Ctrl+Shift+B | Cmd+Shift+B | Tiptap default |
| Move the block up, down | Alt+Shift+↑, Alt+Shift+↓ | Control+Cmd+↑, Control+Cmd+↓ | also "Move block up/down" in the palette and the context menu; the keyboard alternative to dragging (WCAG 2.5.7) |
| Indent, outdent a list item | Tab, Shift+Tab | Tab, Shift+Tab | on the first item, which has nothing to go under, Tab does nothing |
| Tab in code | Tab, Shift+Tab | same | two places (Python four) at the caret, or for every selected line; Shift+Tab takes them away |
| Tab in other text | Tab, Shift+Tab | same | a tab at the caret, or in front of every selected line, as in Word; Shift+Tab takes it away |
| Leave the text by keyboard | Escape, then Tab | same | **Tab alone never leaves the text while the caret is in it** (owner, 2027-01-01). Keyboard-only users need this way out (WCAG 2.1.2) |
| Select cells | Shift+arrows; Escape ends it | same | at the edge of the table nothing further happens |
| Next, previous table cell; Tab in the last cell adds a row | Tab, Shift+Tab | Tab, Shift+Tab | |
| Formula box, in the visual field: next, previous place of the formula; with none further, the next control | Tab, Shift+Tab | Tab, Shift+Tab | `/` makes a fraction, `^` a power, `_` an index; the arrows move through the formula and stop at its ends; Ctrl+Z undoes inside it. Enter inserts, Esc cancels ([EDITOR §2.6](EDITOR.md#26-formulas-the-formula-box)) |
| Formula box, in the LaTeX field: next, previous pair of braces; with none further, the next control | Tab, Shift+Tab | Tab, Shift+Tab | Enter saves, Esc cancels ([EDITOR §2.6](EDITOR.md#26-formulas-the-formula-box)) |
| Formula box, a row of buttons (one Tab stop) | ← →, Home, End; Enter or Space presses | same | |
| Paste without formatting | Ctrl+Shift+V | Cmd+Shift+V | |
| The menu of the misspelt word at the caret: suggestions, Add to dictionary, Ignore. Without one the key does nothing | F7, or the menu key | F7 | as in Word; taken from the web view, which would ask about browsing with a caret ([EDITOR §2.2](EDITOR.md#22-spellcheck-and-text-direction)) |
| Undo, redo | Ctrl+Z; Ctrl+Y or Ctrl+Shift+Z | Cmd+Z; Cmd+Shift+Z | |
| Embedded website or video, selected: go into the page; a card opens in the browser. **Proposed** | Enter; out again with Tab past the last control or Shift+Tab before the first | same | keys inside a page of another site do not reach the app ([EDITOR §2.4](EDITOR.md#24-websites-and-online-videos-embedblock)) |
| Menu after pasting an address: Embed, Link card, Plain link. **Proposed** | ↓ enters it, Enter chooses, Esc or typing keeps the link | same | |
| Picture, selected. | Enter goes into its bar (← → inside, Esc back to the picture); Space shows it larger, Space or Esc closes | same | built (N13); ↑ ↓ leave the block, as for every block ([EDITOR §2.5](EDITOR.md#25-pictures-and-files-in-the-page)) |
| File card, selected. | Enter opens it | same | before a program the question comes first |
| Sound or video, selected. | Space plays or pauses; ← → 5 seconds back, forward; Enter opens the file | same | |
| Handle of a picture or video (Tab from the selected block). | ← → 1 %, with Shift 10 % | same | written once, when the key is released or when the handle loses the focus |
| Handle of a website's height (Tab from the selected block). **Proposed** | ↑ ↓ 80 px | same | the step of Smaller and Larger |
| Slash menu | / at the start of a line or after a space | same | |
| Clear formatting (character formatting only; never changes the block type) | no shortcut: toolbar or palette | same | |
| Code block, formula, table, callout, toggle | no shortcut: slash menu, Markdown shortcut or toolbar | same | Tiptap's Ctrl+Alt+C is dropped (rule 1) |
| Superscript, subscript | no shortcut: toolbar or palette | same | Tiptap's Ctrl/Cmd+Period and Comma are dropped (rule 4); Ctrl/Cmd+= stays zoom (rule 6) |
| Text alignment | only if alignment is approved: Ctrl/Cmd+Shift+L, E, R, J | same | Tiptap default |

Markdown shortcuts and slash commands are listed in [EDITOR.md](EDITOR.md).

### Clashes checked when the last rows were added (2026-12-30)

| Key | Also used for | Rule |
|---|---|---|
| Ctrl/Cmd+Z | undo in the editor; undo the last grade in Review | the innermost place wins: text field or editor, then a review session, then the planner. Everywhere it means "undo", so rule 9 holds |
| Ctrl+Y, Ctrl/Cmd+Z | Y and Z change places on Slovak, Czech and German keyboards | bound to the letter, not to the physical key (the opposite of rule 7, which is for digits) |
| Backspace | deletes the item in a list | a chip is not a list item. Where chips stand inside a list, Backspace on the chip must not reach the list |
| Shift+↑, Shift+↓ | selecting text in the editor | only in page lists; Alt+Shift+↑ ↓ still moves a block |
| F2, F6, F7 | nothing else (F7 only in the text of a note) | – |
| Space, Enter, ← →, Tab on a selected block (2027-01-01) | typing, a new line, the caret; Tab indents a list, changes the cell, or is a tab in the text elsewhere | only while the block itself is selected, never with the caret in text; ↑ ↓ on the block itself always leave it; on the handle of a height they change it |

## 5. Checks before these are final

| Check | When |
|---|---|
| Every row typed on Slovak, Czech and German layouts on Windows and macOS | M1 |
| No row is swallowed by WebView2 or WKWebView, by Windows, or by macOS | M1 |
| Narrator, NVDA and VoiceOver still receive their own commands | M1 |
| Global quick add: registers, detects a taken combination, can be changed, stays off until enabled | M2 |
| Editor, application and global shortcuts never overlap (automated test over this table) | M1, repeated at M4 |

Known weak spots to test first:

- **Alt+Shift and Ctrl+Shift on Windows.** With several input languages installed, Windows can use Alt+Shift or Ctrl+Shift (alone, and Ctrl+Shift with a digit if the user assigned one) to switch language. The rows that use them (sidebar, inspector, move block, headings) are the first to replace if the M1 check shows interference; rule 10 keeps the commands reachable meanwhile.
- **Ctrl+= on a German layout** is typed as Ctrl+Shift+0. Nothing else uses that combination, so zoom keeps it.
- **Ctrl/Cmd+Shift+Space** is a non-breaking space in Word and a common password-manager key. That is why the global quick add is off until the student enables it and can be changed.
