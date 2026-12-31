# Editor schema: the table both sides build from

Status: specification for the M1 freeze ([DATA_MODEL.md](DATA_MODEL.md) §10). **This file is the only list of names, attributes and content rules.** Behaviour and look: [EDITOR.md](EDITOR.md) §2. The Tiptap schema and Rust's allow-list (`crates/tabula-notes/src/check.rs`) are both built from the three tables below; a test reads this file and compares all three (EDITOR H13).

| Fact | Value |
|---|---|
| Engine of note text | `yjs-note`, `engineFormat` 1 |
| Block schema of M1 | **`blockSchema` 1.** The numbers of the M0 spike do not count: no student has such data |
| Yjs shape | one `XmlFragment` named `default`; a block = `XmlElement` with the node name; an attribute = an attribute of that element; text = `XmlText` with marks as formatting. A page has no other root type |
| Absent attribute | means the default (§2, "Defaults"). `null` is never stored: the Yjs binding leaves it out. **Tiptap's own defaults other than `null` are stored**, also for a block nobody touched, for example `colspan` 1. So a default value and an absent attribute mean the same; readers accept both and comparisons treat them as equal. Our own attributes have the default `null` |

## 1. How to read the tables

- **Content** is a ProseMirror content expression; `-` = no content (an atom). **Group** is the ProseMirror group. `cell` = what may stand in a table cell and below a homework title.
- `name:type`; `?` = may be absent. Every value is one string, number or boolean, except `ids` and `ints`.

| Type | Value | Limit |
|---|---|---|
| `uuid` | uppercase UUID text | 36 characters |
| `str` | any text | 4,096 UTF-16 units (EDITOR H14) |
| `name` | a word from an **open** list; an unknown value is kept and shown as the default | 40 characters |
| `int`, `bool` | whole number, true or false | range in §2 |
| `ids` | list of `uuid` | 64 entries |
| `ints` | list of numbers | 1,000 entries |

- **`+B`** in the column "Attributes" stands for the four attributes every block has: `blockId:uuid?` `aiMade:bool?` `sourceBlockIds:ids?` `sourceSegments:str?`.

| `+B` attribute | Meaning |
|---|---|
| `blockId` | set by our own extension after a local structural edit; readers accept missing and repeated ones (EDITOR §1) |
| `aiMade` | `true` on a block written by AI, else absent |
| `sourceBlockIds` | the note blocks it was made from |
| `sourceSegments` | the places in **files** it was made from: `<attachment ID>:<ranges>`, several files joined by `;`. Example: `0B9C…:3-5,9;77AF…:12`. Ascending ranges of whole numbers; at most 8 files, 64 ranges and 1,000 characters in all; of more, the first are kept |

A block may have both. What a number in `sourceSegments` counts depends on the file:

| File | Number |
|---|---|
| `lessonTranscript` | `n` of the segment; its time range is in the transcript (DATA_MODEL §3.7a) |
| PDF | page, from 1 |
| slides | position of the slide, from 1 |
| spreadsheet | sheet, from 1 |
| audio, video | whole second from the start, from 0 |
| any other file | `0` = the whole file |

The source opens through the page that owns the attachment. A number the file does not have opens its start.

## 2. Nodes

"First used" = the milestone whose build can make and use the block. Until then every build shows the placeholder of §5.

<!-- schema:nodes -->
| Node | Group | Content | Attributes | Since | First used |
|---|---|---|---|---|---|
| `doc` | - | `(block \| topBlock)+` | - | 1 | M1 |
| `text` | inline | - | - | 1 | M1 |
| `hardBreak` | inline | - | - | 1 | M1 |
| `paragraph` | block cell | `inline*` | +B `textAlign:name?` | 1 | M1 |
| `heading` | block | `inline*` | +B `level:int` `textAlign:name?` | 1 | M1 |
| `bulletList` | block cell | `listItem+` | +B | 1 | M1 |
| `orderedList` | block cell | `listItem+` | +B `start:int?` `type:name?` | 1 | M1 |
| `listItem` | - | `block+` | +B | 1 | M1 |
| `taskList` | block cell | `taskItem+` | +B | 1 | M1 |
| `taskItem` | - | `block+` | +B `checked:bool?` | 1 | M1 |
| `details` | block | `detailsSummary detailsContent` | +B | 1 | M1 |
| `detailsSummary` | - | `inline*` | +B | 1 | M1 |
| `detailsContent` | - | `block*` | +B | 1 | M1 |
| `callout` | block | `block+` | +B `kind:name` | 1 | M1 |
| `blockquote` | block | `block+` | +B | 1 | M1 |
| `codeBlock` | block cell | `text*` | +B `language:name?` | 1 | M1 |
| `inlineMath` | inline | - | `latex:str` | 1 | M1 |
| `blockMath` | block cell | - | +B `latex:str` | 1 | M1 |
| `image` | block cell | - | +B `attachmentId:uuid` `alt:str?` `width:int?` `textAlign:name?` | 1 | M1 |
| `fileAttachment` | block | - | +B `attachmentId:uuid` | 1 | M1 |
| `horizontalRule` | block | - | +B | 1 | M1 |
| `pageBreak` | topBlock | - | +B | 1 | M1 |
| `table` | block | `tableRow+` | +B | 1 | M1 |
| `tableRow` | - | `(tableCell \| tableHeader)*` | +B | 1 | M1 |
| `tableHeader` | - | `cell*` | +B `colspan:int?` `rowspan:int?` `colwidth:ints?` `align:name?` `background:name?` | 1 | M1 |
| `tableCell` | - | `cell*` | +B `colspan:int?` `rowspan:int?` `colwidth:ints?` `align:name?` `background:name?` | 1 | M1 |
| `cueBlock` | topBlock | `cuePrompt cueNotes` | +B | 1 | M1 |
| `cuePrompt` | - | `inline*` | +B | 1 | M1 |
| `cueNotes` | - | `block*` | +B | 1 | M1 |
| `lessonChip` | inline | - | `lessonId:uuid` | 1 | M1 |
| `pageChip` | inline | - | `pageId:uuid` `targetBlockId:uuid?` `targetPart:str?` `targetArea:str?` | 1 | M1 |
| `examLink` | block | - | +B `examId:uuid` | 1 | M1 |
| `homeworkBlock` | block | `cell*` | +B `taskId:uuid` | 1 | M1 |
| `flashcardBlock` | block | - | +B `cardId:uuid` | 1 | M2 |
| `quizBlock` | block | - | +B `quizId:uuid` | 1 | M2 |
| `mindMapBlock` | block | `bulletList*` | +B | 1 | M2 |
| `aiPageBlock` | block | - | +B `attachmentId:uuid` | 1 | M3 |
| `audioBlock` | block | - | +B `attachmentId:uuid` | 1 | M3 |
| `recordingBlock` | block | - | +B `transcriptId:uuid` | 1 | M3 |
| `documentBlock` | block | - | +B `pageId:uuid` `targetPart:str?` `targetArea:str?` | 1 | documents |
| `inkBlock` | block | - | +B `inkId:uuid` | 1 | handwriting |
<!-- /schema:nodes -->

| Attribute | Values |
|---|---|
| `level` | 1–3 |
| `start` | 0–999,999; absent = 1 |
| `type` (ordered list) | the HTML list types `1`, `a`, `A`, `i`, `I` |
| `textAlign`, `align` | `left`, `center`, `right`. Two names because the two Tiptap extensions use them; both are kept |
| `kind` (callout) | `note`, `definition`, `formula`, `exam-tip`, `warning` |
| `width` (image) | percent of the text column, 10–100; absent = natural size, at most the column |
| `colspan`, `rowspan` | 1–1,000 |
| `background`; `color` of the marks | a palette **name**, never a colour value |
| `targetBlockId` | the block in the target page to scroll to; missing there = the top of the page |
| `targetPart` | a page **inside a document**: the name of its part, for example `pdf:<ATTACHMENT>:17` (DATA_MODEL §3.6a). The part need not have content. If the file was replaced since, the named file is opened while it is kept, else the same page number of the present one |
| `targetArea` | a place on that page: `x,y` or `x,y,w,h`, whole numbers 0–1000, thousandths of the unrotated page from its top left corner. Only with `targetPart` |

**Defaults.** `level` 1, `checked` false, `start` 1, `colspan` 1, `rowspan` 1, `latex` empty, `kind` `note`; every other attribute `null`. An attribute without `?` must be written; if it is missing or unreadable in stored data, readers use the default, or for an ID the placeholder of §5, and change nothing.

### 2.1 What happens when a content rule breaks

Two devices can each make a valid change that together break a rule. The editor binding then **deletes the whole element**, with everything still in it, and syncs that. So a `+` or an exact number is allowed only where nothing worth keeping can be lost. Tried with the pinned binding, 2026-12-31 (conversion functions, no window): two devices each delete one of the two children.

| Rule | Result | Decision |
|---|---|---|
| `detailsContent`, `cueNotes` with `block+` | the title or question goes too | **`block*`** |
| `tableCell`, `tableHeader` with `cell+` | the cell goes, its neighbours move into the wrong column | **`cell*`** |
| `mindMapBlock` with exactly one `bulletList` | two devices that each rebuild the map leave two lists: the whole map goes | **`bulletList*`**; several lists are drawn one after another |
| `callout`, `blockquote` with `block+` | an empty box goes; only the kind of the callout is lost | safe, kept |
| `bulletList`, `orderedList`, `taskList` with `+`, `table` with `tableRow+` | an empty list or table goes | safe, kept |
| `doc` with `+` | the root cannot be deleted; an empty note shows a paragraph that is not stored | safe, kept |
| `details`, `cueBlock` with two named children | no command deletes one child alone. Dissolving the block on one device while the other types in it can lose that text | kept; lost-text recovery (ADR-0003) |
| `listItem`, `taskItem` with `paragraph block*` (Tiptap's own rule) | the first paragraph deleted here, the second turned into code there: the item goes with that text. One paragraph deleted on each device: an untouched **nested list** below them goes too | **`block+`**: both survive. An item left with nothing goes, and nothing is lost. No case of this kind is left for lost-text recovery |

**List items.** A new item still starts with a paragraph, but one may begin with any block; the view and the Markdown export must accept that. The independent review compared Tiptap's commands (make, split, indent, outdent, change the kind, switch off) for all three lists under both rules: same results. **Backspace, Delete, Markdown shortcuts and undo were not compared; the editor's own tests must cover them**, at the start of an item, in nested and in task lists.

**The empty paragraph.** Because these elements may now be empty, our own extension puts one empty paragraph into every empty `detailsContent`, `cueNotes`, `tableCell` and `tableHeader` in two cases only: in the same transaction as a structural edit **the student makes** (inserting a table included), and when **the student's own click or key press** puts the caret into one. Never on opening, on a focus change, on a selection set or restored by the program, or on a remote change. It does not change `lastEditedAt`. `homeworkBlock` may stay empty.

**Tables.** The rules allow a table inside a list inside a cell. The editor prevents it when inserting and pasting; readers accept it.

## 3. Marks

<!-- schema:marks -->
| Mark | Attributes | Since |
|---|---|---|
| `bold` | - | 1 |
| `italic` | - | 1 |
| `underline` | - | 1 |
| `strike` | - | 1 |
| `code` | - | 1 |
| `link` | `href:str` `target:str?` `rel:str?` `class:str?` `title:str?` | 1 |
| `highlight` | `color:name?` | 1 |
| `textStyle` | `color:name?` | 1 |
| `superscript` | - | 1 |
| `subscript` | - | 1 |
<!-- /schema:marks -->

`code` allows other marks beside it (`excludes: ''`, EDITOR H10), so the Yjs binding stores it as `code--` plus a hash; the allow-list knows both spellings. All other marks keep Tiptap's default and are stored under their plain name.

## 4. Which attributes hold an ID

Needed wherever content is copied under new IDs (block copy, notebook import "Add as a copy", "Recovered" pages). An attribute missing here would point into the old data.

| Attribute | Names | On copy inside the workspace | On "Add as a copy" |
|---|---|---|---|
| `blockId` | the block | new | new |
| `taskId`, `examId`, `cardId`, `quizId`, `lessonId` | planner or study record | same (a second view) | rewritten; no counterpart in the file = kept, shows the placeholder |
| `pageId`, `targetBlockId` | page, block | same | rewritten |
| `targetPart` | the first-original attachment ID or UUID inside the part name | same | rewritten |
| `attachmentId`, `transcriptId` | attachment record | in another page: that page's **own** attachment record for the same file, derived ID and `copyOf` (DATA_MODEL §3.7c) | rewritten |
| `inkId` | the part `ink:<inkId>` of the **same page** | new, and the part is copied under it; a build that cannot open the part: below | same: the part is copied with its page |
| `sourceBlockIds` | blocks | same | rewritten |
| `sourceSegments` | every attachment ID before a colon | same; "source removed" once it is gone | rewritten |

**An `inkBlock` whose part this build cannot open** (every one in M1). A second block with the same `inkId` is never made: one drawing would stand in two places, and in another page the reference would dangle.

| Action | Rule |
|---|---|
| Move, drag, or cut and paste **within the note** | allowed; the block keeps its `inkId`. A paste checks that no block with this `inkId` is in the note |
| Copy, duplicate, or paste a second time | the block is left out, everything else is pasted, and one line says: "Everything was pasted except the drawing. This version of Tabula can't copy drawings. The original is unchanged." |
| Cut here, paste in **another page** | left out there, with the line "Everything was pasted except the drawing. This version of Tabula can't move a drawing to another note. To get it back, undo in the first note or open its history." |
| Delete | allowed; undo and history bring it back, the part stays until the page is purged |
| Save the selection as a template | as copy |
| Copy of a **whole page** ("Recovered", duplicate) | all parts are copied byte for byte under their old names, also those this build cannot open. Attachment IDs inside them still work through DATA_MODEL §3.7c |

The other blocks of later features hold only the ID of a record and are copied by the table above.

## 5. Unknown and not yet usable blocks

| Case | What the student sees | Writes |
|---|---|---|
| Block known to the schema, its feature not built yet | the box "Made with a newer version" with the block's name; any text in it stays readable. It can be moved, copied (except `inkBlock`, §4) and deleted like a block and is offered in no menu | the rest of the note stays editable; the block's attributes and content are kept as they are |
| Note with a `blockSchema` above this build's | the **whole note** in the read-only view; an unknown block is the same box, its text is shown as plain text, an unknown mark is ignored | nothing (EDITOR H1) |
| Unknown value of a `name` attribute | the default look | value kept |
| ID with no record here (not synced, deleted, purged) | the placeholder of the block with Restore or "not here yet" (EDITOR §2) | nothing |

**This is why every row of §2 must be in the first build**, also those marked M2 and later: a later build that uses only these names leaves `blockSchema` at 1, and older builds keep editing.

**Raising the number.** A new node, mark or attribute, a changed content rule or a changed type raises `blockSchema`. A new value of a `name` attribute does not.

## 6. The fixture with every block

`every-block`, synthetic content, made by the real editor. It is the M1 acceptance of [PLAN.md](../PLAN.md) §5 and stays for every later build.

| Part | Content |
|---|---|
| Nodes | every row of §2 at least once; a toggle, a cue, a table cell, a mind map and a homework block with **no** content; a mind map with two lists; nested: list in list, table with merged cells inside a toggle, list with a formula in a cell, notes under a homework title |
| Attributes | every attribute set once; every one with `?` absent once; `aiMade` with `sourceBlockIds` (64 entries), with `sourceSegments` (8 files, 64 ranges) and with both; `targetPart` with a point and with an area; one unknown value of each open list |
| Marks | every mark, all of them on one run of text, `code` with `bold` |
| References | one ID with a record and one without for each ID attribute |

| It must survive unchanged | Compared |
|---|---|
| editor → operations → Rust check → database → reopen → editor | editor JSON |
| snapshot, then reopen from the snapshot only | editor JSON |
| two devices, edits in both, either order of delivery | equal content, nothing of the fixture missing |
| two devices, each case of §2.1 | as decided there; dissolving a toggle or cue while the other device types in it gives a recovered-text entry |
| backup and restore; workspace export and "Restore my own export" | content and all IDs |
| "Add as a copy" | content; every ID of §4 rewritten, none left from the file |
| build whose schema lacks one node, one mark and one attribute | read-only, zero operations |
| each limit of §1 plus one | refused by the editor, and by Rust when it comes from outside |

"Unchanged" treats an absent attribute and its default as equal. The test that compares this file, the Tiptap schema and the Rust allow-list (EDITOR H13) compares **content rules only between this file and Tiptap**, because the Rust check does not know them.

Records and parts have their own fixtures: [SYNC_CONTRACT.md](SYNC_CONTRACT.md) §13, F12 and F13.
