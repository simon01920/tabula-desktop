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
| `image` | block cell | - | +B `attachmentId:uuid` `alt:str?` `caption:str?` `width:int?` `textAlign:name?` | 1 | M1 |
| `fileAttachment` | block | - | +B `attachmentId:uuid` `width:int?` | 1 | M1 |
| `embedBlock` | block | - | +B `url:str` `view:name?` `height:int?` `title:str?` | 1 | M1 |
| `horizontalRule` | block | - | +B | 1 | M1 |
| `pageBreak` | topBlock | - | +B | 1 | M1 |
| `table` | block | `tableRow+` | +B | 1 | M1 |
| `tableRow` | - | `(tableCell \| tableHeader)*` | +B | 1 | M1 |
| `tableHeader` | - | `cell*` | +B `colspan:int?` `rowspan:int?` `colwidth:ints?` `align:name?` `background:name?` `column:uuid?` | 1 | M1 |
| `tableCell` | - | `cell*` | +B `colspan:int?` `rowspan:int?` `colwidth:ints?` `align:name?` `background:name?` `column:uuid?` | 1 | M1 |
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
| `width` (image, file) | percent of the width the block has (the text column; inside a table cell, the cell; in a list, toggle, quote or callout, the room inside it), 10–100; absent = natural size, at most that width. On a `fileAttachment` it counts only while a video is shown in the page; a kind shown as a card, sound included, ignores it and keeps the value |
| `caption` (image) | plain text under the picture, one line of at most 500 UTF-16 units, cut at a whole character; line breaks become spaces; no formatting or links. Absent = none; an emptied caption is removed, not stored as `""`. Longer in stored data: shown cut, value kept. It is not the alt text: `alt` describes the picture for those who cannot see it |
| `url` (embed) | an `https:` address in its normal form (§2.2) |
| `view` (embed) | `frame` = the page itself in the note, `card` = a link card |
| `height` (embed) | height of the frame in CSS pixels, 160–2,000; absent = 16:9 of the block's width for a video site, else 480 |
| `title` (embed) | the page's title when the block was made or last refreshed: at most 300 UTF-16 units, cut at a whole character, without control and text-direction characters; absent = none known |
| `colspan`, `rowspan` | 1–1,000 |
| `column` (cells) | the name of the cell's column: the same value in every cell of one column of a table, a different one in each column; a merged cell has that of its first column. **Absent = the column is taken from the cell's position.** It names nothing outside its table and is no reference to a block. Approved by the owner 2027-01-01 (below, "Tables") |
| `background`; `color` of the marks | a palette **name**, never a colour value |
| `targetBlockId` | the block in the target page to scroll to; missing there = the top of the page |
| `targetPart` | a page **inside a document**: the name of its part, for example `pdf:<ATTACHMENT>:17` (DATA_MODEL §3.6a). The part need not have content. If the file was replaced since, the named file is opened while it is kept, else the same page number of the present one |
| `targetArea` | a place on that page: `x,y` or `x,y,w,h`, whole numbers 0–1000, thousandths of the unrotated page from its top left corner. Only with `targetPart` |

**Defaults.** `level` 1, `checked` false, `start` 1, `colspan` 1, `rowspan` 1, `latex` empty, `kind` `note`, `view` `card`, `url` empty; every other attribute `null`. An attribute without `?` must be written; if it is missing or unreadable in stored data, readers use the default, or for an ID the placeholder of §5, and change nothing.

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

**Why cells name their column** (approved by the owner 2027-01-01). A row is a list of cells. A column added on one device and a row added on the other meet in a row that is one cell short, and position alone cannot say which one is missing. Two devices, tried with the pinned binding in both orders:

| One device | The other | Without `column` | With it |
|---|---|---|---|
| inserts a column | inserts a row | the cells of the new row stand one column off | every cell in its column, an empty one in the new place |
| deletes a column | types in it | the column goes, the text is offered by recovery | the same |
| merges cells | inserts a row or column through them | the table gets columns nobody made, more with every repair | the merged cell covers what is left |
| both switch the header row, or merge the same cells | | every cell twice | once |

Rules for writers: a new table gets one new `uuid` per column, or none at all; a copy of a table gets new ones; cells put into a table take those of its columns. A writer that leaves it out is right too: the editor names the columns before the first command that changes rows or columns, by the `blockId` of each column's first cell, so that two devices choose the same name. `blockId` of a cell is never touched by this.

### 2.2 The embed block

A website or an online video in the note. Behaviour: [EDITOR.md](EDITOR.md) §2.4.

| Rule | |
|---|---|
| What is stored | the address, the view, the height and the title. **Nothing of the page itself**, no site name (the host is read from `url` each time, so it cannot lie), no icon, and no address of a video site's player (made from `url` when shown, so a later build can correct it without touching notes) |
| Normal form of `url` | the student's text, trimmed; without a scheme `https://` is put in front, `http://` becomes `https://`; parsed by the WHATWG URL rules; user name and password removed; written back as the parser prints it. Query and fragment stay. Longer than 4,096 units afterwards: no embed is made, the text stays as it is |
| Where it may stand | group `block`, so also in lists, toggles, callouts, quotes and cues; not in a table cell and not under a homework title, like `fileAttachment` |
| Attributes a reader cannot use | `view` unknown: shown as `card`. `height` outside its range: shown at the nearest limit. `title` too long: shown cut. `url` missing, unreadable or not `https:`: a box "This link can't be shown" with the stored text and Copy; nothing is loaded. **In every case the stored value stays** |
| No ID | the block names no record. `url` is never rewritten by a copy (§4) |

**Two devices.** The four values merge one by one; of two changes to the same value one wins, the same on both devices. Every row was tried with the pinned binding in both orders, 2026-12-31 (conversion functions, no window). The binding can also write a pasted-over embed into the same element, so `url` and `title` of different edits can meet.

| One device | The other | Result |
|---|---|---|
| changes the height | changes the view | both changes |
| both change the same value | | one of them, the same on both devices |
| pastes another embed over the block | refreshes the title or changes height or view | new address with the old title, height or view. Nothing is lost, and the card always names the host of the real `url`; "Refresh title" repairs the rest |
| deletes the block or makes it a plain link | changes a value | the deletion wins; the plain link is there |
| both make it a plain link | | the link stands there twice |
| makes an embed out of a link | types before, behind or inside that link | the embed, and below it a paragraph with the typed text (rule below) |
| both make an embed out of the same link | | two equal embeds, one paragraph below |
| moves a block | changes its caption, title, height or view | the block stands at the new place with the old value; the change is lost and not offered, as with every attribute |

**Making an embed out of a link never removes the paragraph.** In one transaction the link's own text is deleted, the paragraph **stays the same element**, and the embed is inserted directly above it. The empty line that remains is where the caret goes. This guarantees that text the other device types in that paragraph at the same time survives. Putting the embed *in place of* the paragraph loses that text: tried both ways with the pinned binding, 2026-12-31, in five surroundings and both orders. What lost-text recovery still has to catch: an embed put into a toggle, callout or list that the other device deletes at the same time; it is offered back by its `url` (§6).

A `frame` that a site refuses is only an empty frame with its bar; "Show as card" is in the bar. No case breaks a content rule, because the block has no content.

**`caption` and the file's `width`** need no merge test of their own: both are single values on a block without content, the mechanism tried above, and they change no content rule. What follows from it: two devices that edit the same caption at the same time keep **one** of the two texts, as with `alt`; and a caption changed here while another picture is pasted over the block there stands under the new picture.

**Captions are plain text by decision** (lead, 2026-12-31). Formatting or links in them later would need another shape of the block and raise `blockSchema`.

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
| `column` | a column of its own table | new, one for each column; cells pasted into a table take the names there | new, or unchanged: nothing outside the table names it |
| `taskId`, `examId`, `cardId`, `quizId`, `lessonId` | planner or study record | same (a second view) | rewritten; no counterpart in the file = kept, shows the placeholder |
| `pageId`, `targetBlockId` | page, block | same | rewritten |
| `targetPart` | the first-original attachment ID or UUID inside the part name | same | rewritten |
| `attachmentId`, `transcriptId` | attachment record | in another page: that page's **own** attachment record for the same file, derived ID and `copyOf` (DATA_MODEL §3.7c) | rewritten |
| `inkId` | the part `ink:<inkId>` of the **same page** | new, and the part is copied under it; a build that cannot open the part: below | same: the part is copied with its page |
| `sourceBlockIds` | blocks | same | rewritten |
| `sourceSegments` | every attachment ID before a colon | same; "source removed" once it is gone | rewritten |

`embedBlock` holds no ID besides those of `+B`: copy, duplicate, template, "Recovered" page and "Add as a copy" take `url`, `view`, `height` and `title` over unchanged. The same holds for `caption` of a picture and `width` of a file; only their `attachmentId` follows the table.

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
| `embedBlock` whose `url` cannot be used | the box of §2.2 | nothing |
| ID with no record here (not synced, deleted, purged) | the placeholder of the block with Restore or "not here yet" (EDITOR §2) | nothing |

**This is why every row of §2 must be in the first build**, also those marked M2 and later: a later build that uses only these names leaves `blockSchema` at 1, and older builds keep editing.

**Raising the number.** A new node, mark or attribute, a changed content rule or a changed type raises `blockSchema`. A new value of a `name` attribute does not.

**The one amendment before the first release, 2026-12-31.** After the freeze of the same day three things were added together and the number stayed 1: the node `embedBlock`, the attribute `caption` of `image`, and the attribute `width` of `fileAttachment`. (The same amendment covers two fields of the attachment **record**, `pixelWidth` and `pixelHeight`, DATA_MODEL §3.6; they are deliberately not attributes of a block and do not count for this number.) By the rule above it should have become 2. The lead decided otherwise, on the owner's request of 2026-12-31 ([DECISIONS.md](../DECISIONS.md), "pictures, files and embeds in the page"), because the reason for the rule is missing: no build with an editor has been given to anyone, so no note exists that an older build could damage. This is the only such exception. Notes written by development builds are not student data. From the first build that leaves the project, the rule has no exception.

**Part of the same amendment, approved by the owner 2027-01-01.** The attribute `column` of `tableCell` and `tableHeader` (§2). The number stays 1 for the same reason. Notes without it stay valid.

## 6. The fixture with every block

`every-block`, synthetic content, made by the real editor. It is the M1 acceptance of [PLAN.md](../PLAN.md) §5 and stays for every later build.

| Part | Content |
|---|---|
| Nodes | every row of §2 at least once; a toggle, a cue, a table cell, a mind map and a homework block with **no** content; a mind map with two lists; nested: list in list, table with merged cells inside a toggle, list with a formula in a cell, notes under a homework title |
| Attributes | every attribute set once; every one with `?` absent once; `aiMade` with `sourceBlockIds` (64 entries), with `sourceSegments` (8 files, 64 ranges) and with both; `targetPart` with a point and with an area; one unknown value of each open list; three `embedBlock`s: every attribute set (`view` `frame`, `height` 160, a `title` of 300 units), `url` alone, and `view` unknown with `height` 2,000; an `image` with a `caption` of 500 units and one without; cells with `column` and cells without in one table; a `fileAttachment` of a video with `width` 10, one of a PDF with `width` 100 (ignored, kept) and one without |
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
| two devices, each row of §2.2 | as decided there; the typed text of "makes an embed out of a link" is in the note, not in recovery; an embed in a deleted toggle gives a recovered entry |

"Unchanged" treats an absent attribute and its default as equal. The test that compares this file, the Tiptap schema and the Rust allow-list (EDITOR H13) compares **content rules only between this file and Tiptap**, because the Rust check does not know them.

**What a new row of §2 needs, in one commit** (EDITOR H13). For the amendment of 2026-12-31 (`embedBlock`, `caption`, the file's `width`):

| Place | Change |
|---|---|
| this file | the three rows of §2. **They stand here since 2026-12-31, so the Rust test below fails until its list agrees: commit both together** |
| Rust, `crates/tabula-notes/src/check.rs`, `allowed::ELEMENTS` | `("embedBlock", &["blockId", "url", "view", "height", "title"])` after `fileAttachment`; `"caption"` in the list of `image`; `"width"` in the list of `fileAttachment`. `the_list_is_the_specification` fails without it. The check knows neither ranges nor address rules: a bad `url`, `height`, `width` or `caption` from outside is accepted and handled by the reader (§2.2) |
| Rust, text for search and history, `Note::plain_text` | `title` and `url` of `embedBlock`, `caption` of `image`, each on a line of its own; a test finds a note by each |
| Rust, `crates/tabula-notes/src/recovery.rs`, `REFERENCES` | `"url"`; the test `every_reference_inside_a_moved_block_is_offered_back` also picks `url` |
| Tiptap schema of the editor | an atom in group `block`, draggable, the four attributes with default `null`, **not rendered to HTML** and with **no parse rule**, so no pasted HTML can make one. For other programs it is written as a paragraph with a link: text = title or address. `caption` on `image` and `width` on `fileAttachment`: default `null`, not rendered to HTML, no parse rule |
| the test that compares the three | nothing: it reads the tables |
| editor fixture `every-block` | the embeds, pictures and files of the table above; every reader of the fixture (Rust check, reopen, export, "Add as a copy") runs over it |
| Rust fixture `editor-schema.yjs` | made again once its generator uses the editor's real schema; until then a hand-made operation with an `embedBlock` in the Rust tests: accepted; with a fifth attribute: refused; with a `url` of 4,097 units: refused; an `image` with `caption` and a `fileAttachment` with `width`: accepted |
| `column` of table cells (approved 2027-01-01) | `check.rs`: `"column"` in the lists of `tableHeader` and `tableCell`. Tiptap: default `null`, not rendered to HTML, no parse rule, taken out of copied content like `blockId`. Markdown import, templates and AI-made tables may leave it out. `recovery.rs`, `plain_text`: nothing |
| attachment record, not a block: `crates/tabula-store`, table `attachments` | `pixelWidth`, `pixelHeight` = columns `pixel_width`, `pixel_height` (DATA_MODEL §3.6): read when the file is added, carried over by copy records, compared by backup and migration, given to the editor with name, size and kind. Nothing to do in `check.rs` or the Tiptap schema |
| words | name of the block, its commands and the lines of EDITOR §2.4; "Add a caption" and the width commands for a video; in all languages |

Records and parts have their own fixtures: [SYNC_CONTRACT.md](SYNC_CONTRACT.md) §13, F12 and F13.
