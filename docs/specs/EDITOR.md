# Editor specification

Status: approved specification. **The editor is not built**; the M0 spike tried the base on Windows ([report](../../spikes/editor-crdt/REPORT.md), tag `spike`). Related: [FLASHCARDS.md](FLASHCARDS.md), [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md), [SECURITY.md](SECURITY.md), [PRIVACY.md](PRIVACY.md), [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md), [READ_ALOUD.md](READ_ALOUD.md), [SHORTCUTS.md](SHORTCUTS.md) (the only table of key assignments), ADR-0001 (CRDT engine), ADR-0003 (persistence and authority).

**Fact tags.** **O** = observed on 2026-12-29 (source in brackets: `reg` = npm registry; `CRDT` = editor and CRDT study; `formats` = formats and performance study; `word` = word-processor behaviour study, ideas only; `UX` = public UX sources). **A** = assumed, verify before relying. **P** = proposed design. Untagged design rows are **P**.

## 1. Base (decided or pending)

| Item | Statement |
|---|---|
| Editor | Tiptap 3.35.x on ProseMirror; core and the extensions named here are MIT (O: reg, CRDT) |
| Document | Yjs format (Yjs 13 + `@tiptap/y-tiptap`), ADR-0001 approved by the owner 2026-12-30; spike passed on Windows, macOS open |
| Undo/redo | CRDT undo manager only; ProseMirror/Tiptap history off (O: CRDT). Undo reverts local edits only. **Grouping belongs to Yjs's undo manager alone:** keys typed in quick succession are one step (A: within 500 ms, its default), a command is one step together with the block ids it causes. Neither the save batches nor Rust, which applies every stored update in a transaction of its own, split or join steps; T5 and T9 gave the same steps with that change (spike) |
| Block ID | `blockId` (random UUID) on every block node, set by **our own small extension**, not by `@tiptap/extension-unique-id`. That one gave random ids to repaired table cells, so two devices differed; left duplicate ids after splitting a merged cell; and wrote into 49 of 100 notes that were only opened (spike). Ours sets missing or repeated ids only after a **local structural edit**: never on opening, on a remote change or while typing. A pasted or duplicated block gets a new id |
| Reading block ids | every reader accepts a missing id and, for a time, a repeated one: after two devices move the same block, both copies share it until the next structural edit, and the later one then changes. Card sources and links must tolerate that |
| Block properties and children | properties = node attributes; children = node content (list items, toggle body, callout body, cells) |
| Custom school blocks | hold only `blockId` + one row id (ADR-0003). Titles, dates and status are read live from the row |

## 2. Block families

| Family | Tiptap/ProseMirror node(s) | Source | Attributes (besides `blockId`) | Markdown shortcut | Slash | Notes |
|---|---|---|---|---|---|---|
| Paragraph | `paragraph` | StarterKit | alignment (candidate) | — | `/text` | marks: B, I, U, strike, code, link, highlight |
| Headings | `heading` | StarterKit, levels 1–3 | level | `#`, `##`, `###` + space | `/h1` `/h2` `/h3` | H4+ on import becomes H3 |
| Lists | `bulletList`, `orderedList`, `listItem` | StarterKit | start | `-` or `*`, `1.` + space | `/bullet` `/numbered` | Tab/Shift+Tab nest |
| To-dos | `taskList`, `taskItem` | list extension (MIT) | checked | `[ ]` + space | `/todo` | plain checkbox; no due date (that is `/homework`) |
| Toggles | `details`, `detailsSummary`, `detailsContent` | `extension-details` (O: reg MIT) | none in the document; open/closed is per device | `>>` + space (**owner selects**: Notion uses `>` for toggle, which clashes with Markdown quote) | `/toggle` | summary → body feeds flashcards |
| Callouts | `callout` | **CUSTOM** | kind: note, definition, formula, exam-tip, warning | `> [!note]` + space | `/callout` | fixed presets; kind shown by text and icon, not colour alone |
| Quotes | `blockquote` | StarterKit | — | `>` + space | `/quote` | |
| Code | `codeBlock` | `code-block-lowlight` (MIT) | language (short list) | ```` ``` ```` + Enter | `/code` | no run button |
| Math | `inlineMath`, `blockMath` | `extension-mathematics` (MIT) + KaTeX; mhchem contrib (A: ships with KaTeX, confirm M0) | LaTeX source | `$…$` inline, `$$` + space block (A: configure input rules) | `/math` `/chem` | store source, never rendered HTML |
| Images, files | `image`; `fileAttachment` | `image` + `file-handler` (MIT); file card **CUSTOM** | attachment id, alt text, width | — | `/image` `/file` | never a path or remote URL |
| Divider | `horizontalRule` | StarterKit | — | `---` | `/divider` | |
| Tables | `table`, `tableRow`, `tableHeader`, `tableCell` | `extension-table` (MIT) + prosemirror-tables; extras **CUSTOM** (§5) | colspan, rowspan, colwidth, align (O: CRDT) | — | `/table` (size grid) | no nested tables |
| Homework/task | `homeworkBlock` | **CUSTOM** node view | `taskId`; content: optional free notes | — | `/homework`; command "Make homework" | creation: see below; confirming creates row + block atomically |
| Flashcard | `flashcardBlock` | **CUSTOM** node view | `cardId` | — | `/flashcards` | menu: New card (manual, free) or Make cards from… ([FLASHCARDS.md](FLASHCARDS.md)) |
| Exam link | `examLink` | **CUSTOM** node view | `examId` | — | `/exam` | link an existing exam or create one |
| Quiz | `quizBlock` | **CUSTOM** node view | `quizId` | — | `/quiz` | menu: From my cards (on device, free) or Write with AI; questions (choice, recall) and attempts are rows ([FLASHCARDS.md](FLASHCARDS.md) §9) |
| Mind map | `mindMapBlock` | **CUSTOM** node view | content: a nested bullet list (the tree), stored in the note, no separate record; AI-made: `aiMade`, `sourceBlockIds` | — | `/mindmap` | menu: From headings and lists (on device, free) or AI-structured; drawn locally as read-only SVG, **edited as an outline** |
| AI learning page | `aiPageBlock` | **CUSTOM** node view | attachment id | — | `/page` (**Ultra**) | see below |
| AI audio | `audioBlock` | **CUSTOM** node view | attachment id | — | `/audio` (**Ultra**) | see below |
| AI infographic | `image` | `image` | attachment id, alt text, width | — | `/infographic` (**Ultra**) | "made by AI" caption comes from the attachment record |
| Lesson link chip | `lessonChip` (inline atom) | **CUSTOM**, on `suggestion` (MIT) | `lessonId` | `@` then lesson name | `/lesson` | a lesson repeats weekly; the date comes from the daily-note row, not the chip |

The note families are REQUIRED baseline (lesson chip and exam link serve daily notes and `/exam`). Quiz and mind map work on device in M2, their AI options and the three Ultra outputs in M3; **all of these nodes and attributes are added to the schema before the M1 schema freeze**, so that no older build deletes them (§8 H1).

**AI results in a note** (behaviour, gates and charging: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md)). `/summary` adds no block type: the on-device outline or AI summary is inserted as ordinary blocks. AI-inserted blocks carry `aiMade` and `sourceBlockIds` attributes (the second is a list of at most 64 block IDs, each a UUID text of 36 characters; of more sources the first 64 are kept), show an "AI" label and offer "open source". In the three attachment blocks the document holds only the id; the attachment record holds the rest ([DATA_MODEL.md](DATA_MODEL.md)).

| Result | In the note | Stored |
|---|---|---|
| Learning page | card with title; opening it shows the page **in the normal page area**, same header and breadcrumb, inside its locked frame (never inline in the editor, never handed to the OS) | rebuilt page, server signature, model, prompt version, source block list |
| Audio | small player (play/pause, seek, speed) with transcript; works offline | MP3, transcript, models, source block list |
| Infographic | image block with a visible "Made by AI. Check the facts." caption that cannot be edited away | PNG, brief (also the alt text), model, source block list |

Free and Pro see the three commands marked "Ultra" with one line on what they make; nothing is sent. Results already made stay usable. A record or file not yet synced shows the placeholder (H7).

**If the owner approves education proposal #4** (cue column with hide-to-recall, [EDUCATION_PROPOSALS.md](EDUCATION_PROPOSALS.md)), it needs a two-column block: that node must be in the block schema before the M1 schema freeze.

**Creating a homework block**

| Path | What happens |
|---|---|
| Caret in a line: `/homework` (menu opens at line start or after a space) | **that line** becomes the task block; its text (without the typed command) is the task title; an empty line gives an empty title to type |
| Selection: "Make homework" (context menu, toolbar, [SHORTCUTS.md](SHORTCUTS.md)) | the selected sentence stays unchanged; a task block is inserted directly below its paragraph, with the selection as title |

In both paths editable chips (title, subject, due = next lesson, type) show **before** Enter confirms. Esc cancels and changes nothing in the note or in Tasks. One undo reverts the whole creation.

**Shared rules for school blocks** (homework, flashcard, quiz, exam). Delete block → no question, the row stays (homework: toast "Task kept in Tasks · Undo"); undo restores the reference. Row missing or not yet synced → placeholder with Restore, node never auto-removed. Copy/paste → same row id, new `blockId` (a second view). Export and search resolve the row when they run. (P, ADR-0003.)

### 2.1 Editing shell (REQUIRED baseline)

| Behaviour | Rule |
|---|---|
| Slash menu | `/` at line start or after a space; filters as typed; ↑/↓, Enter, Esc; `+` button opens the same list; table commands appear only in tables; `/` stays literal in code blocks. Includes `/summary`; `/page`, `/audio`, `/infographic` are marked "Ultra" |
| Drag handle | `extension-drag-handle` (MIT); keyboard move commands and one context menu holding the block and table commands for the caret position (block: Turn into, Duplicate, Move to, Delete) |
| Shortcuts | all assignments are in [SHORTCUTS.md](SHORTCUTS.md); where a Tiptap default differs (headings, sub/superscript and others), the default is overridden. Markdown shortcuts and slash commands are in §2 |
| Pages | pages under subjects, with subpages; a page link is an inline reference by page id; backlinks list is derived from the index, never stored in the document. Pages of an archived timetable stay editable; only its planner data is read-only |
| Open notes (from a lesson) | **never creates content.** Opens the page linked to that lesson. With no linked page, opens the subject's most recently edited page with a one-line bar: "Link this page to today's lesson" · "New page". A subject with no page shows an empty state with "New page" (P) |
| Daily notes | one per local date; lists that day's lessons as chips the student can use; created only when the student opens it. Creation writes the page row and lesson links (metadata, [DATA_MODEL.md](DATA_MODEL.md) §5.1) but **no note content** until the student types |
| Templates | user-picked block snapshots; inserting is one undo step, new `blockId`s; applied only when the student chooses one |
| Focus mode | a key combination ([SHORTCUTS.md](SHORTCUTS.md)) hides sidebar and chrome; the toolbar fades but stays reachable by pointer or keyboard; Esc leaves; optional paragraph dim; no layout jump |

### 2.2 Spellcheck and text direction

The editor uses the WebView's own spellchecker: no bundled dictionary, no cloud service added by Tabula.

| Topic | Windows (WebView2) | macOS (WKWebView) |
|---|---|---|
| What checks | Chromium-based checker of the runtime. Default state and dictionary source **UNVERIFIED** | system spell checker (A). Apple's [`NSSpellChecker`](https://developer.apple.com/documentation/appkit/nsspellchecker) offers a language list, preferred languages and automatic identification (O); that WKWebView follows it is **UNVERIFIED** |
| Language choice | the environment [`Language`](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2environmentoptions) option is documented for UI and `accept-languages`, not spelling (O). A user report says spelling follows it and ignores `lang` ([WebView2Feedback #5294](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5294), title only). No spellcheck setting found in the [settings API](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2settings) (O) | the student's macOS keyboard spelling settings (A) |
| Slovak | **UNVERIFIED** | **UNVERIFIED** |

| Rule | |
|---|---|
| Language | set `lang` from the app language as a hint; do not promise per-note or mixed-language checking |
| Slovak | M1 manual test on both OSes, with and without the Slovak system language installed. If no Slovak checking is available, say so in Settings; underlining correct Slovak as wrong is a reason to turn checking off (per-device setting) |
| Off | `spellcheck="false"` on code blocks, inline code and formula source. It is a hint browsers may ignore ([MDN](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/spellcheck), O): verify in M0 |
| Right-to-left readiness | logical CSS properties (`margin-inline-start`, `text-align: start`); block text takes its direction from its content (`dir="auto"`), so mixed-direction notes read correctly; code and formulas stay left-to-right. No RTL interface language is promised. Tests: [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) |

### 2.3 Read aloud

Free, unlimited, on every plan, **natural local voices only**: never the plain system voice, not even as a fallback. Voices, download, licences and engine: [READ_ALOUD.md](READ_ALOUD.md) (voices accepted by the owner 2026-12-30). Numbers, dates and abbreviations are spoken as words; the note is not changed. M2.

| Editor requirement | Rule |
|---|---|
| Start | "Read note" or "Read selection": button, context menu, palette. Never starts by itself |
| Availability | hidden for a language that is not ready (READ_ALOUD §3.4); M2: Slovak, Czech, English |
| Highlight | current **sentence**, drawn as a decoration: no document change, no CRDT operation, no undo step; follows its text through local and remote edits; a deleted sentence is skipped |
| Text | title and blocks in reading order; code blocks skipped, inline code read as text; a formula or a bare web address said as one short word, a link with words read as its words; school, quiz and attachment blocks skipped (P) |
| Controls | pause, stop, previous/next sentence, speed; all keyboard reachable and labelled; Esc stops (P: an open menu or overlay closes first); leaving the note stops |
| Scrolling | keeps the sentence in view unless the student scrolls; no animation under reduced motion |
| Screen readers | a listening aid, not a screen reader; does not announce each sentence |

## 3. Toolbar

One row, always visible, styles first, no ribbon tabs (grouping informed by O: word; no code or icons reused).

| # | Group | Contents | Active indicator |
|---|---|---|---|
| 1 | History | Undo, Redo | disabled when the stack is empty |
| 2 | Block style | Text, H1, H2, H3, Quote, Code | shows current type; "Mixed" for a mixed selection |
| 3 | Text | B, I, U, Strike, Highlight, Colour, Clear formatting; More: sub, super, inline code | pressed + `aria-pressed`; mixed selection = not pressed |
| 4 | Lists | Bullets, Numbers, To-do, Outdent, Indent | pressed for current list type |
| 5 | Align | Left, Centre, Right | one pressed; none if mixed |
| 6 | Insert | Table, Link, Image/File, Formula, Divider, Callout, Homework ("Make homework" when text is selected) | — |
| 7 | End | Read aloud (§2.3), Find, Export/Print | pressed while reading |

**Disable rules** (one `isEnabled` per command, using editor `can()`; disable rather than hide, with a tooltip naming the reason):

| Selection | Disabled |
|---|---|
| Caret/selection in code block | all marks, alignment, lists, formula, homework, callout |
| Math node or image/file selected | marks, block style, lists (align stays for images) |
| School, quiz, page or audio block selected | marks, block style, lists, align |
| Cell selection (several cells) | block style, link, Insert group |
| Inside a table | Insert table, divider |
| Toggle summary | block style, lists, alignment, Insert |
| Read-only note (newer schema, §8 H1) | everything except Read aloud, Find, Export, copy |

**Contextual table toolbar** appears only with the caret or selection in a table, as a floating bar (row 1 never shifts): row above/below, column left/right · delete row, column, table · merge, split · header row · equal widths · cell colour (if approved). The same commands are in the right-click menu and reachable by keyboard through the context-menu command ([SHORTCUTS.md](SHORTCUTS.md)).

**Narrow window:** groups move into a "More" menu from the right end, whole group at a time, order 7 → 6 → 5 → 4. History, block style and B/I/U never move. No horizontal scrolling, no second row. Overflow items keep pressed and disabled states.

## 4. Writing candidates

"Include"/"defer" are PROPOSED. **Owner selects** = real scope or UX trade-off.

| Candidate | Existing support | Custom work | Scope | Fidelity limits | Keyboard test | Undo test |
|---|---|---|---|---|---|---|
| Font family and size | `extension-text-style` family (O: reg MIT) | pickers, bundled fonts, export mapping | PROPOSED defer — **owner selects** (Word habit vs consistent, accessible typography) | missing fonts substitute in DOCX/PDF; Markdown drops | pick size from toolbar by keyboard, type, caret keeps size | apply to 3 paragraphs, one undo restores all |
| Text and highlight colours | `text-style` colour, `extension-highlight` (MIT) | fixed named palette that adapts to dark theme | PROPOSED include (highlight drives cloze cards); free colour picker: **owner selects** | store palette name, not hex; Markdown keeps highlight only as `==…==` (non-standard) | select word, open palette, arrows, Enter | one undo removes colour, text intact |
| Alignment | `extension-text-align` (MIT) | — | PROPOSED include left/centre/right; justify defer | lost in Markdown | align 3 paragraphs by shortcut | undo restores previous alignment per block |
| Paragraph and line spacing | line height in text-style kit (A) | paragraph spacing attribute | PROPOSED defer: one comfortable default + view setting — **owner selects** | print only approximates screen | — if deferred; else choose 1.5 by keyboard | one undo step |
| Indentation | list nesting (StarterKit) | paragraph indent attribute | include list indent; defer paragraph indent | paragraph indent lost in Markdown | Tab/Shift+Tab in list; Esc then Tab leaves editor | undo restores level and children |
| Superscript, subscript | `extension-superscript`, `-subscript` (MIT) | — | PROPOSED include (units, formulae); use `/chem` for chemistry | Markdown needs `<sup>/<sub>` | toggle each from toolbar or command palette by keyboard | toggle then undo |
| Clear formatting | ProseMirror unset-marks commands | toolbar or palette, no shortcut ("Normal text", which makes the block a plain paragraph, has one); removes character formatting only | PROPOSED include | never changes block type or removes math/links text | clear a mixed selection from the palette | one undo restores every mark |
| Rich and plain paste | ProseMirror clipboard parser | sanitiser (§8 H6); separate "paste without formatting" command | REQUIRED baseline (clipboard tests) | unknown styles dropped; remote images not fetched | copy heading+list+table, paste both ways | one paste = one undo |
| Find/replace | `extension-find-and-replace` (O: reg MIT) | panel; open closed toggles on match; labelled "This page" | PROPOSED include | does not search inside school-row fields or files | open by shortcut, next/previous match, Esc returns caret | Replace all = one undo |
| Word and character counts | `CharacterCount` in `@tiptap/extensions` (MIT, A) | debounced count, selection count | PROPOSED include | counting differs from Word; math, code and school blocks excluded (say so) | counter readable by screen reader, not announced per key | count returns after undo |

## 5. Tables

### 5.1 What exists vs gaps

| Exists free (O: CRDT) | Must build (O: CRDT) | Open prosemirror-tables bugs to test (O: CRDT) |
|---|---|---|
| rectangular `CellSelection`, merge/split, add/delete row and column, header toggles, Tab/Shift+Tab, column resize, row/column move, `fixTables` | cell background and row height (seen only in a 3.36 candidate), borders, vertical alignment, equal widths, multi-insert UI, delete cells with shift, repeating header in print | #305/#306 row move with merged cells, #290 paste splits merged cells, #222 non-rectangular selection, #121 resize with merged cells, #363 cut then paste, #210/#148 performance |

### 5.2 Behaviour rules (REQUIRED baseline)

Verify each against prosemirror-tables defaults before writing code (A: most match).

| Action | Rule |
|---|---|
| Tab / Shift+Tab | next/previous cell, merged cell once; Tab in last cell appends a row (own undo step); Shift+Tab in first cell does nothing |
| Tab in a list inside a cell | indents the item first; arrows move to another cell. Esc leaves table editing so keyboard users are never trapped |
| Selection | across cells = rectangle, auto-expanded to cover partly included merged cells. So an invalid (non-rectangular) selection cannot be made; if a remote edit leaves one, merge is disabled with the reason |
| Typing on a cell selection | replaces the first selected cell only |
| Delete / Backspace on a cell selection, including whole table | **clears contents; keeps rows, columns, merges, widths**. Structure is removed only by Delete row/column/table |
| Backspace at cell start / Delete at cell end | nothing |
| Delete row/column | every row/column the selection touches; crossing merged cells shrink and keep content; deleting the last one deletes the table |
| Merge | ≥2 cells in a rectangle; contents appended in reading order into top-left, empty paragraphs dropped, all empty → one paragraph. **Nothing is discarded** |
| Split | merged cell only; un-merges to grid cells; all text stays top-left; no N×M dialog |
| Header row | toggle on row 1; a row inserted above does not inherit it |
| Column resize | drag trades width with the neighbour; only the outer edge changes table width. Keyboard: "Column width" command in the menu |
| Each command | one transaction, one undo restoring content, merges, widths and selection |

### 5.3 Candidates

| Candidate | Existing support | Custom work | Scope | Fidelity limits | Keyboard test | Undo test |
|---|---|---|---|---|---|---|
| Clear selection | cell selection delete | verify behaviour | REQUIRED baseline | cleared images/math are removed with text | select 2×2, Delete: grid intact | undo restores all cell content |
| Delete complete rows/columns | commands exist | merged-cell tests | REQUIRED baseline | merged span shrinks | menu key → Delete row | undo restores merges and widths |
| Delete single cells, shift neighbours | none | large; creates ragged grid and concurrent-edit damage | REJECT — **owner selects** (Word has it). Instead: clear, or move content | — | — | — |
| Multi-row/column insert | single insert | "insert N = rows selected" | PROPOSED include | insert across a merged span widens it | select 3 rows → Insert above adds 3 | one undo removes all 3 |
| Equal widths | `colwidth` attribute | command | PROPOSED include | Markdown loses widths | run from menu on selected columns | undo restores old widths |
| Vertical alignment | none | attribute + UI | PROPOSED defer — **owner selects** | lost in Markdown | set middle from menu | one undo |
| Cell backgrounds | none in 3.35 | palette attribute | PROPOSED include (small named palette) — **owner selects** | lost in Markdown; print needs background graphics | colour selected cells by keyboard | one undo for all cells |
| Borders | default grid only | per-edge model and UI | PROPOSED defer — **owner selects** | Word border styles dropped on import/paste | — | — |
| Rectangular copy/paste | prosemirror-tables paste | grow table, merged-cell cases | REQUIRED baseline | #290 may split merged cells | select cells by keyboard, copy, paste at target | one undo restores overwritten cells and size |
| Word and Excel paste | HTML paste (A: partial) | clean-up of Office HTML, fixtures | PROPOSED include: text, grid, spans, bold/italic. Untested | no formulas, fonts, borders, Excel formats beyond shown text | paste fixture by keyboard, check spans | one undo removes whole paste |
| Rich content in cells | cells accept blocks | restrict schema: paragraphs, lists, to-dos, math, image, code | PROPOSED include; no headings, tables, school, quiz, mind map, page or audio blocks in cells | GFM flattens to one line or HTML | build list + formula in a cell | undo steps stay inside cell |
| Narrow-window overflow | wrapper needed | table scrolls inside its own box, header visible | REQUIRED baseline; long words wrap, minimum column width | print must fit page width: scale down, warn below 70 % | Tab to off-screen cell scrolls it into view | scroll position is not an undo step |
| Text on merge / split | — | see §5.2 | REQUIRED baseline | split does not redistribute text | merge then split by menu | two undos give the original JSON |
| Invalid selections | auto-expand, `fixTables` | tooltip reasons | REQUIRED baseline | remote edits can leave a ragged stored table (O: CRDT) | disabled Merge announces reason | repair must not add an undo step |

### 5.4 Test script: merged header, undo, reload, offline (M0, repeat M1)

Fixture: 4×4 table in a "Tidal Civics" page, header row 1 with cells 2–4 merged as "Readings", unique text `r{row}c{col}` in every other cell.

| Step | Action | Pass |
|---|---|---|
| 1 | Save JSON as S0. Insert column inside the merged span | header colspan 4; no text changed |
| 2 | Undo, redo, undo | equals S0 exactly |
| 3 | Delete the column under the header's first spanned cell; undo | span 2 then S0 |
| 4 | Split header, merge again, undo twice | S0 |
| 5 | Delete row 1; undo | header flag, merge and text back |
| 6 | Insert row, close app, reopen offline | JSON equals pre-close; `doc.check()` passes |
| 7 | Two offline copies: A inserts a column in the span; B types in r3c2 and inserts a row. Reconnect in both orders | both converge; all typed text present; at most 1 stray row or column; any lost text offered as "Recovered text" |
| 8 | Both split the same merged header offline | converge; known extra-column defect (O: CRDT, 1 extra) is reported, no text lost |
| 9 | On each device: undo once | only that device's last edit reverts |

Offline merges, splits and moves **can lose typed text** with the shipped bindings (O: CRDT). Lost-text recovery (ADR-0003) is required; steps 7–8 are expected to fail without it.

## 6. Page layout

**Recommendation (P):** continuous editing; paper exists only at print/PDF export. Page setup, repeating header rows, page numbers and pagination are pure functions of document + export settings (O: word; matches its boundary advice). Do not promise screen = paper.

| Candidate | Existing support | Custom work | Scope | Fidelity limits | Keyboard test | Undo test |
|---|---|---|---|---|---|---|
| Continuous writing | editor default | — | REQUIRED baseline | — | arrows cross blocks without traps | n/a |
| Fixed-width vs full-width view | CSS | per-device view setting | PROPOSED include both, readable fixed width default — **owner selects** default | does not affect export | toggle from command palette | view setting never enters undo stack |
| Print preview (export dialog) | system print dialog | preview pane | PROPOSED defer (use system preview) — **owner selects** | preview engine differs per OS | open, page through, Esc | n/a |
| A4 pagination (and Letter) | CSS `@page` | print stylesheet | PROPOSED include at export only | line breaks differ Windows vs macOS | print command → paper choice | n/a |
| Live on-screen pagination | paid Pages only (O: CRDT) | very large | REJECT | — | — | — |
| Page breaks | none | visible, deletable `pageBreak` node | PROPOSED include — **owner selects** (slight clutter) | `---`-like comment in Markdown | insert from the command palette by keyboard; not inside code or tables | undo removes break |
| Margins | `@page` margin | 3 presets in export dialog | PROPOSED include at export | printer may clip | choose preset by keyboard | n/a |
| Headers and footers, page numbers | `@page` margin boxes: Chrome 131+, **Safari none** (O: formats) | macOS needs native print work | PROPOSED defer — **owner selects** | cannot be identical on both OSes with CSS | — | — |
| Repeating table header rows | `<thead>` | export markup | PROPOSED include | A: test on each OS; multi-row headers not supported | print a 3-page table | n/a |

## 7. Document formats

**Only Markdown import/export is committed scope (required baseline). DOCX and PDF rows are recommendations and stay out of committed scope until the owner approves them.** Native database + lossless `.json` export is the backup format; Markdown and DOCX are interchange.

### 7.1 Recommendations

| Format | Recommend | Effort | Libraries (licence) | Fidelity limit |
|---|---|---|---|---|
| Markdown import/export | **Committed (v1)** | M | `@tiptap/markdown` (MIT, tagged Beta) with custom serialisers; fallback `prosemirror-markdown` (MIT) (O: formats) | table below |
| PDF export | **IN v1** — owner selects | S via print dialog ("Save as PDF"); M later for one-click native | platform WebView print; alternative Typst (Apache-2.0), L | pagination differs per OS |
| DOCX export | **LATER** — owner selects (strongest alternative: IN v1 if handing in Word files is common) | M; L with native equations | `docx` (MIT), own mapper | equations become LaTeX text unless converted to Word math |
| DOCX import | **LATER** — owner selects | S–M | `mammoth` (BSD-2) → HTML → editor parser | structure only; styling dropped |
| DOCX/Markdown via paid Tiptap Conversion | **NO** | — | proprietary, cloud | — |

`S` ≤3 days, `M` 1–2 weeks, `L` >2 weeks. Text extraction from DOCX/PDF for flashcards is separate from document import ([FLASHCARDS.md](FLASHCARDS.md)).

### 7.2 Markdown mapping

| Block | Export | Import | Lossy |
|---|---|---|---|
| Paragraph, H1–H3, lists, quote, code, divider, link, B/I/strike/code | standard | standard | H4+ → H3 |
| Underline, sub, super | `<u>`, `<sub>`, `<sup>` | same allow-listed tags | other apps may show tags |
| Highlight | `==text==` | same | non-standard |
| Colour, alignment, font, widths | dropped | — | yes |
| To-do | `- [ ]`, `- [x]` | same | none for nesting |
| Toggle | `<details><summary>` | same | open state |
| Callout | `> [!note]` | same; unknown kind → note | other apps show a quote |
| Math | `$…$`, `$$…$$`, `\ce{}` inside | custom tokenizer | a literal `$` must be escaped |
| Image, file | copied to an `assets/` folder, relative link | files imported, new attachment ids; remote URLs stay links | ids change |
| Simple table | GFM | GFM | alignment only |
| Merged or multi-paragraph table | HTML `<table>` fallback | allow-listed table parser | widths, colours |
| Homework, exam, flashcard, lesson chip | readable text resolved from the row (e.g. `- [ ] Read ch. 3 (due 2027-02-10)`) | plain text or to-do; **no row recreated** | link, ids, review state |
| Quiz | questions, options and answers as lists | plain lists; **no quiz recreated** | rows, attempts |
| Mind map | nested list | list | the drawing |
| Learning page | separate HTML file in `assets/`, **with its security policy inserted**, linked | a link or file; **never recreated as a page block** | frame label, signature use |
| Audio; infographic | MP3 and transcript; PNG with its "Made by AI" caption | ordinary file and image | link to sources |
| Block ids, comments | dropped | — | yes; backlinks rebuilt from titles only if unambiguous |

Export warns once, listing what this page will lose.

### 7.3 Round-trip loss examples (A: from how the libraries work; turn into fixtures)

| Feature | DOCX out → back | Markdown out → back | PDF (one way) |
|---|---|---|---|
| Merged header "Readings" | spans mostly kept; widths, shading lost | kept only via HTML fallback | kept visually |
| `$v = d/t$` | returns as plain text, or vanishes if exported as Word math (mammoth drops it) | survives | image of math; not editable |
| Callout "Exam tip" | 1-cell table or plain paragraph; kind lost | survives with `[!note]` convention | kept visually |
| Toggle "What is a tide?" | heading + body; folding lost | survives as `<details>` | printed expanded |
| To-do | ☐/☒ characters, plain list | survives | kept visually |
| Homework block | static text; task link lost | static text; task link lost | static text |

## 8. Hazards and rules

| # | Hazard (O: CRDT unless noted) | Rule |
|---|---|---|
| H1 | Opening a note with node types an older app lacks **deletes them and syncs the deletion**; unknown marks drop text | Check the note's minimum reader schema **before creating the editor**: the highest schema version on its operations and snapshot, computed in Rust; never a synced page field ([ADR-0003](../adr/0003-editor-persistence-and-authority.md)). Newer → read-only rendering + update prompt, no operation written. Bump the schema version for any new node, mark **or attribute**. A placeholder "unknown block" inside the live editor is not sufficient protection |
| H2 | Seeded default content duplicates or wipes on sync | Never write content on open, including "Open notes" and daily notes (metadata rows are allowed, §2.1); empty note stays empty |
| H3 | Edit before the binding is ready | Editor is non-editable until the binding reports ready |
| H4 | Paid Tiptap packages in a public repo | Banned: the whole `@tiptap-pro/*` scope and paid Pages, Conversion, AI/AI Toolkit, Comments, Snapshots, Paste handler, Diagrams, Whiteboard, Footnotes, Notion-like and DOCX editor templates; no copied template source. CI fails if `@tiptap-pro` or `registry.tiptap.dev` appears in any `package.json`, lockfile or `.npmrc` |
| H5 | KaTeX 0.19.5 is outside `extension-mathematics` peer range `^0.16.4 … ^0.18.0` (O: reg) | Pin KaTeX **0.18.x** for now, because the Tiptap mathematics extension's peer range ends at ^0.18; revisit when it widens (one exact version). Bundle woff2 fonts locally; `trust:false`, `throwOnError:false`, finite `maxExpand` |
| H6 | Hostile pasted or imported HTML | Keep only schema-known nodes, marks, attributes; strip scripts, handlers, iframes, forms, SVG, styles outside allowed formatting, unsafe link schemes, remote images ([SECURITY.md](SECURITY.md)). Copy puts no internal ids on the clipboard for other apps |
| H7 | Broken or leaked file paths | Attachments referenced by id only; missing blob → placeholder with name and Retry |
| H8 | Unmaintained binding (y-tiptap on Yjs 13) | Pin versions; upgrades re-run the M0 suite |
| H9 | "Saved" shown too early | Show only after the database commit is acknowledged |
| H10 | Inline code excludes other marks by default; code on one device and bold on the other then merge into invalid text, and later commands fail (spike) | Inline code allows other marks (`excludes: ''`) |
| H11 | An emoji cut between its two UTF-16 halves makes two Yjs replicas differ (spike; no editor command did it) | Every position our code computes (find and replace, AI edits, import) is moved to a whole character |
| H12 | Tiptap's trailing-node helper writes a paragraph into every note that ends with another block | Switched off |
| H14 | A link address or any other single text attribute longer than 4,096 UTF-16 units is refused by Rust's check on other devices, and that device's later operations then wait behind it (fourth review of the notes crate) | The editor caps every text attribute at 4,096 units when it is typed, pasted or imported, and says so; a longer address is not stored. Test with a pasted ordinary address of 5,000 characters (Tiptap already drops `data:` addresses, so those test nothing) |
| H13 | A block, attribute or mark that Rust's allow-list does not know is refused when it arrives from another device ([ADR-0003](../adr/0003-editor-persistence-and-authority.md)) | Add it to the allow-list in the same change; a test compares the two lists |

## 9. Test plan

Automated unless marked manual. Performance thresholds and hardware: [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) §3.

| Area | Procedure | Pass | Milestone |
|---|---|---|---|
| Long documents | seeded fixtures 1k, 3k, 10k blocks; open, 200 keys at start/middle/end, scroll, select-all, paste 500 blocks, find, undo | matrix §3 targets; 10k text identical after save/reopen. M0 result: typing misses the target at 10,000 blocks and is at the limit at 3,000. The way forward is an open owner decision ([ARCHITECTURE §9](../ARCHITECTURE.md#9-performance-design)) | M0 (measure), M1 |
| Cross-block selection | select from mid-heading through list, toggle, table into code, by Shift+arrows and drag; bold, delete, undo | no orphan nodes; `doc.check()` passes; undo restores exact JSON | M1 |
| Clipboard | copy/cut/paste within a page, across pages, to and from fixture Word/Excel/web HTML and plain text; manual on each OS | structure and text kept per §4–5; new `blockId`s; hostile fixture leaves nothing executable | M1 |
| IME composition | manual: Slovak dead keys and a CJK IME in paragraph, table cell, slash menu, toggle summary; a remote edit arrives mid-composition | no duplicated or lost characters; composition not cancelled; shortcuts and input rules do not fire mid-composition | M0 |
| Keyboard only | manual walkthrough: insert every family via `/`, move a block, edit a table, leave the editor | no mouse needed; no focus trap; visible focus | M1 |
| Attachment availability | delete the blob; sync a reference before its blob; open offline | placeholder, no crash, reference kept; image appears when blob arrives | M0, M1 |
| Crash recovery | kill the process at 200 random points while typing and during table commands | database opens; every acknowledged operation present; at most the last unacknowledged batch (~100 ms) lost | M0 |
| Offline reopen | fixture with all families, network off, restart | editor JSON identical; KaTeX fonts and images render; no network request | M0, M1 |
| Undo ownership | local, remote, local edits; undo twice | only local edits revert | M0 |
| Schema gate | older build opens a newer note | read-only view; zero operations written | M0 |
| Tables | §5.4 plus one test per command × undo × reopen | as §5.4 | M0, M1 |
| Markdown | export → import golden fixtures | only the losses listed in §7.2 | M1 |
| School blocks | both homework paths incl. Esc, delete, undo, copy, missing row, export | rules of §2 | M2 |
| New node schema | fixture with quiz, mind map, page, audio, AI image and `aiMade` blocks: save, reopen, undo; open in a build with an older schema | exact JSON; older build is read-only and writes nothing | M0, M1 |
| Quiz and mind map blocks | insert by slash, delete, undo, copy; edit the outline; offline edits on two devices; export | drawing matches outline; quiz rows kept; no network on the device path | M2 |
| AI attachment blocks | missing file or record, Free and Pro view, export, offline reopen | placeholder, no crash; no request sent without Send; exported page carries its policy. Frame tests: AI_STUDY_TOOLS §5.5 | M3 |
| Read aloud | read note and selection; edit and receive remote edits while reading; keyboard only; language without a voice; network off after download | highlight stays on the spoken sentence; zero operations and undo steps from reading; control hidden; no system voice used; no network request | M2 |

## 10. Owner selects (summary)

| Choice | Recommended default | Strongest alternative | If deferred | Latest useful point |
|---|---|---|---|---|
| Font family/size | defer | include | fixed styles | before M1 toolbar |
| Free colour picker | palette only | free picker | palette | before schema freeze (M1) |
| Paragraph/line spacing | defer | include | one default | M1 |
| Toggle shortcut | `>>` | `>` (Notion habit) | `>` stays quote | M1 |
| Cell-shift delete | reject | build | not available | M1 |
| Vertical alignment, borders | defer | include | plain grid | schema freeze |
| Cell backgrounds | include palette | defer | no shading | schema freeze |
| View width default | fixed | full | fixed | M1 |
| Print preview; headers/footers | defer | include | system preview, none | before export work |
| Manual page break | include | omit | no forced breaks | schema freeze |
| PDF export | v1 | later | not committed | before M1 planning |
| DOCX export / import | later / later | DOCX export in v1 | not committed | before M2 |
