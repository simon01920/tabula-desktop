# QA review: the schema batch (data format frozen with M1)

Date: 2026-12-31. Reviewer: independent QA; wrote none of the reviewed text. Documents only: nothing was built or started. Reviewed, uncommitted: [EDITOR_SCHEMA](../specs/EDITOR_SCHEMA.md) and the changes in [DATA_MODEL](../specs/DATA_MODEL.md), [EDITOR](../specs/EDITOR.md), [SYNC_CONTRACT](../specs/SYNC_CONTRACT.md), [RECOVERY_AND_MIGRATION](../specs/RECOVERY_AND_MIGRATION.md), [SECURITY](../specs/SECURITY.md) and [PRIVACY](../specs/PRIVACY.md), without the lines about plan limits.

## Verdict: PASS WITH CONDITIONS

The batch fits the existing rules, and the sources were carried over completely. "No `schemaVersion` bump" is right, checked against the mobile code. Four points must change before the first line of editor or storage code depends on them (C1 to C4), three more before the freeze (C5 to C7). All are small changes of text.

## Must be fixed before code depends on it

**C1. Content rules of `cueNotes` and `detailsContent` (EDITOR_SCHEMA §2).** Both say `block+`. When one device deletes one paragraph and another device the other one, nothing is left, the rule is broken, and the editor binding deletes the **whole** element. I built the schema from the table and ran the pinned binding on it, without a window:

| Two devices, each deletes one of two paragraphs | As specified | With `block*` |
|---|---|---|
| in the notes of a cue | the question is gone too | the question stays |
| in a toggle | the title is gone too | the title stays |

A changed content rule raises `blockSchema`, so this is free now and expensive later. Change both to `block*`; the editor adds an empty paragraph with the next local edit. `homeworkBlock` has `cell*` and is safe already. The same loss exists in a list item whose first paragraph is deleted while the second becomes another block; that rule is Tiptap's own, and lost-text recovery has to catch it.
Also write down as a hazard in EDITOR §8: the binding has the option `onInvalidContent`. With it the shared text is kept instead of deleted, but local edits are then **not** written, so the editor must lock and say so.

**C2. Default values (EDITOR_SCHEMA, first table).** "The editor never writes `null` or a default value it did not set" is not true for the shipped extensions. The binding leaves out only `null`, and Tiptap's defaults are `colspan` 1, `rowspan` 1, `start` 1, `level` 1 and `checked` false; I saw such values written for a cell nobody touched. Either set these defaults to `null` in our schema, or change the sentence. The fixture's "every attribute absent once" also needs an exception for the attributes that must be there (`level`, `kind`, all IDs).

**C3. The gate is per part, but not everywhere.** DATA_MODEL §3.6a and SYNC_CONTRACT §6.3 are right. These still describe one gate or one number per page: EDITOR §8 H1 ("the highest schema version on its operations and snapshot"), ADR-0003 where it describes the same gate, and ADR-0002 ("numbered per page and device"). Someone who builds from H1 would lock a whole note because of one newer drawing.

**C4. Copying an ink block (EDITOR_SCHEMA §4 and §5, EDITOR §9).** §5 and the acceptance test say that an M1 build can copy a block whose feature is not there yet. §4 says that copying an `inkBlock` copies its part. But an M1 build does not know the engine and must not open or write the part. A copy with the same `inkId` would show one drawing twice, and in another page none at all. Write: a build that cannot open the part does not copy the block; it can be moved within its note, cut and pasted there, and deleted.

## Must be fixed before the freeze date

**C5. A new version of a file (DATA_MODEL §3.1, `tabula.page.version.v1`).** Three gaps:

1. **Owner.** When two devices replaced the file, the losing file gets a new page. Its attachment still belongs to the first page, and attachments never change. Purging the first page then releases the file of the second. The new page needs its own attachment row, with a derived ID so that all merging devices make the same one. That name belongs into the list of frozen IDs.
2. **It comes back.** A derived ID that exists as a tombstone is restored by the general rule of §3.9. A student deletes the extra page, a third device merges later, and the page returns. Add it to the exception that repeated tasks have: if the ID exists, live or deleted, nothing is created.
3. **Marks on the wrong file.** One device replaces an unmarked file while another, offline, writes on the old one. After the merge the marks lie on the new pages. Only slides name the picture they were drawn on (`info.picture`). Say now that every surface names the attachment it was drawn on, and what happens when it is not the present one. The inside of `yjs-ink` is not frozen, so a sentence is enough.

**C6. Blocks made by AI from a file (EDITOR_SCHEMA §1).** AI_STUDY_TOOLS offers a summary from files, and every result must lead back to its source. A block can name note blocks or transcript passages, but not page 12 of a PDF. Cards and quiz questions can. The attribute is there already: define `sourceSegments` as `<attachment ID>:<ranges>`, where the numbers are segments for a transcript and **pages** for a document. Later this would be a new attribute and raise `blockSchema`.

**C7. A link to a page of a document.** `pageChip` can scroll to a block, but a document has no blocks. "See page 17 of the script" is an obvious wish once PDFs open. Add `targetPart:str?` (the part name, for example `pdf:17`) to `pageChip` and `documentBlock`, or decide on record that such a link will raise the number.

## Should fix

| # | Place | Point |
|---|---|---|
| S1 | DATA_MODEL §6.1, `crates/tabula-store/src/schema.rs`, `CONTENT` | The text says that the list of compared columns needs a rule for added columns, but only for `seen`. The same is true for `part`, in both tables: without it a lost or mixed-up part passes every check of a backup or migration |
| S2 | EDITOR §2, "no nested tables" | The schema allows a table in a list in a table cell; I tried it. ProseMirror cannot easily forbid it. Say that the editor prevents it when inserting and pasting, and that readers accept it |
| S3 | EDITOR §8 H13 | The test compares names and attributes. Say that content rules are compared between the file and the Tiptap schema only, because the Rust check does not know them |
| S4 | SECURITY §5.1 | `.py`, `.pyw` and `.pyz` run on a computer with Python, so "asks before scripts" is not true for them. The research says so and leaves it to the student's setting. Say it here too, and ask at least for `.pyw`. Also missing: `.chm`, `.wsc`, `.mst`, `.msu`, `.rdp` |
| S5 | SECURITY §5 | "The app asks only before running programs, scripts and shortcuts" is marked as an owner decision. [DECISIONS](../DECISIONS.md) records that every type opens in the default program, but not this exception. Record it |
| S6 | DATA_MODEL §3.5a | "1–40 characters": say what is counted (Unicode scalar values). Remove U+00AD and U+200B before hashing; both come with copied text and make a second, invisible entry |
| S7 | DATA_MODEL §10.2, "Mobile apps: none" | True for the file and for merges. But the phone's own iCloud sync sends one record for each entity it knows, so `pages` does not travel between two phones, and a restore with "replace" takes the unknown arrays from the backup. Add one sentence, so that nobody relies on the phone as a carrier |
| S8 | PLAN, N10 | "Only if approved" is out of date |

## The questions

**1. Data rules.**
- All six derived-ID check values are right; I calculated them. The word stands last in its name, so names cannot collide.
- Removing a word and adding it again merges correctly: the later clock wins for the deletion and for `word`.
- **Mobile, read at `5cc0ace`:** the decoder puts every root key it does not know into `unknownFields.root` and writes it back (`Model/TabulaDatabase.swift`, `init(from:)` and `encode(to:)`). Unknown fields of entities, subtasks and attachments go through `UnknownFieldsEnvelope`. `SyncMerge.mergeRoot` merges an unknown array record by record when every entry has `id` and `meta`. Keys inside embedded values are lost, as `Model/UnknownFields.swift` says; the batch adds none there. The Android core has the same rules.
- So no bump is needed. See S7 for the limit.

**2. `part`.** In protocol 1, required, in both unique keys, with the clash rule limited to one part as review point T4 asked. `seen`, coverage, snapshots, purge and "Recovered" pages are handled for each part. F12 has the right cases; add the same operation sent twice and the same `opId` with another `part`.

*Migration:* existing databases are at version 2, and no code has written to `note_ops` or `note_snapshots`. The step is version 3: create both tables anew with `part` and `seen` (and `checked_at_ms`), copy, drop, rename, and make the index `(page_id, part)`. It fits the migration code, which runs in one transaction and compares the content before and after. Together with S1 that is clean.

**3. The table of blocks.** 41 nodes and 10 marks. It builds as a ProseMirror schema, and an empty note starts with a paragraph. Every name is in EDITOR §2 except `doc`, `text` and `hardBreak`, which is right. No other document uses a block name that is missing here.

| Later feature | Covered? |
|---|---|
| Handwriting in a note, on PDFs, slides, pictures | yes; copying: C4 |
| Any file, spreadsheets, audio, video | yes: the viewer follows from the file |
| Slides | yes, with `slidePictures` |
| Recording and transcript | yes |
| AI page, audio, picture, quiz, mind map | yes |
| AI summary from a file | **no: C6** |
| Cue and notes | yes, with C1 |
| Spell-check languages, own words | yes |

**Riskiest guesses:** `cueBlock` as one row for each question instead of one block with two columns; `lessonChip` with only `lessonId`, which cannot name an extra lesson and takes its date from the daily note; one language pair for a whole page; no target inside a document (C7).

**4. Inner layouts not frozen: safe.** An older version stores, syncs, backs up and exports the bytes without reading them, never writes to such a part and never prunes it. It cannot check them, and the text says so. The only leak is C4.

**5. Added because missing:** all justified. `pageBreak`, the page link and the palette colours were in EDITOR already without a definition. `paper` is an approved part of the design. `webMark` and `derived` cannot be added later to records that never change. `sourceURL` belongs to `documentKind: link`.

**6. The cue block: the approval covers it.** DECISIONS says the P1 answer covers "every line of the checklist in P1_OWNER_SUMMARY §7 at its recommended default". Line E there is "the five recommended", and the table names the "cue column with hide-to-recall (M1)" first. The owner has seen no design of the block; its form is our choice.

**7. Security and privacy.** Accurate, with S4 and S5. The rules for the working copy, the check of name against content and "never the sound" agree in all documents.

**8. The fixture.** Complete, and usable by both sides after C2. It should also hold a cue and a toggle with empty content (C1). `linkcheck.sh` finds no dead link; it does not look into `docs/specs/prompts/` and does not check anchors.

## Not checked

No fixture exists yet, so none was run. The merge cases of C1 used the binding's own conversion functions, not a visible editor. The numbers for abuse ceilings, file sizes and costs were not reviewed.

Reviewed content (git blob hashes, first 12 characters): EDITOR_SCHEMA `96010f7df4e3`, DATA_MODEL `4dee758f8e68`, EDITOR `4e616f2de335`, SYNC_CONTRACT `3b091501f955`, RECOVERY_AND_MIGRATION `584f60d3a5ab`, SECURITY `57243f48c259`, PRIVACY `de3925dc0d91`.

---

# Re-review, 2026-12-31

## Final verdict: PASS WITH CONDITIONS

C1–C7 are resolved, S1–S8 too (S4 except `.mst`). The new text raises two points, **R1** and **R2**. Both are small now and expensive after the freeze: R1 would raise `blockSchema`, R2 is a field of a record that never changes. With both in the text the batch is ready to freeze.

## Conditions

**R1. `listItem` and `taskItem`: use `block+` (EDITOR_SCHEMA §2, §2.1).** "Recovery must catch it" is not good enough here, because the loss is larger than the document says and the schema can prevent it.

Tried with the pinned binding, two devices, item with two paragraphs (and, in the second case, a nested list):

| Case | `paragraph block*` | `block+` |
|---|---|---|
| first paragraph deleted here, second turned into code there | item gone with the typed code | code kept |
| one paragraph deleted on each device, a **nested list** below them | **the whole nested list gone**, though nobody touched it | nested list kept |
| one paragraph deleted on each device, nothing else in the item | item gone | item gone, nothing in it to lose |

The reason given, that Tiptap's list commands need the rule, did not hold in my test. Tiptap 3.35.3 with both contents, bullet, numbered and task lists: make a list, split, indent, split a nested item, outdent, change the kind, switch off. Every result was the same. A new item still starts with a paragraph. The price: an item may now begin with another block, for example code; the renderer and the Markdown export must accept that. Remove the last row of §2.1 or give it the new result, and correct the fixture line "the last two rows give a recovered-text entry".

**R2. A copy of a copy loses its files (DATA_MODEL §3.7c, §3.6a).** Followed through the lookup rule, not run: page P owns attachment X. Its copy Q owns `copy(Q, X)`. A copy R of Q gets a record "for every attachment the source page owns", so `copy(R, copy(Q, X))`. A part copied byte for byte into R still says X. The lookup tries X (not owned by R), then `copy(R, X)` (does not exist), then X itself. That works until P is purged. After that the bytes are still here under R's record, but nothing finds them.

The same gap touches documents with marks even earlier. In R the part `pdf:X:3` no longer resolves to R's present file, so its marks would show as "Earlier version with your marks". And in Q new marks go to `pdf:<Q's own ID>:3` beside the copied `pdf:X:3`: two parts for one page.

Proposed: an attachment gets an optional, immutable `copyOf` = the ID of the **first** original. The derived ID is always made from that ID, and part names and IDs inside parts always use it. Blocks name the page's own record, as now. Then every copy, however far down, finds its file with one step. Add to F12: a page copied twice, then the first two pages purged.

## Earlier findings

| # | Result | Evidence |
|---|---|---|
| C1 | resolved | rerun of all cases: question and title survive; the table cell stays, so its neighbours keep their column; two lists in a mind map survive |
| C2 | resolved | defaults are defined, equal in comparisons, and allowed to be stored |
| C3 | resolved | EDITOR H1, ADR-0002 and ADR-0003 speak of the part; a closed drawing no longer locks the text |
| C4 | resolved, see R4 | no second block with the same `inkId`; the part stays until the page is purged |
| C5 | resolved, see R2 | own record for each kept version, "nothing is created or restored" for a deleted one; F13 tests both |
| C6, C7 | resolved | `sourceSegments` names the file; `targetPart` and `targetArea` exist on both blocks |
| S1–S3, S5–S8 | resolved | in the places named by the first review |
| S4 | mostly | `.mst` is still missing from the list |

**The filling extension causes no loss.** Nine cases with two devices, both ending equal: each deletes one paragraph (cue, toggle, cell); both empty the same cue or the same cell and fill it; one empties and fills while the other types; both place the caret, without and with typing; filling after a merge that left the cue empty. All typed text survived. With `*` any number of paragraphs is valid, so a filler cannot break a rule. The worst result is a second empty paragraph. See R3.

**`task.sourceDocument` and `generated.sourceSegments`.** The phones keep the first as an unknown field of the task, whole, by its own clock; this is the rule checked in the first review. No planner logic changes. The successor of a repeating task gets it neither on the phone (`TaskRepetition.swift`, `nextOccurrence`) nor here (`next_task` starts with empty `extra`), which matches `sourceNote`. `generated` is not in the mobile document at all.

**IDs.** I recalculated the new check value `0108C897-…` and the version page's: both right. The longest part name, a slide with its UUID, leaves 21 characters for the slide's own ID.

## Should fix

| # | Place | Point |
|---|---|---|
| R3 | EDITOR_SCHEMA §2.1, "The empty paragraph" | Filling "when the caret is placed in one" writes an operation although the student only looked. Limit it to a click or key of the student in that element, never when the editor sets or restores the caret itself, and let it not change `lastEditedAt` |
| R4 | EDITOR_SCHEMA §4, cut and paste into another page | "The drawing stayed in the first note" is not what the student sees: the block was cut and is gone there. Undo is also gone once that note is closed, while the history still has it. Proposed: "This version can't move a drawing to another note. To get it back, undo in the first note or open its history." |
| R5 | DATA_MODEL §2 | When `sourceDocument` is built it must be a typed field, like `sourceNote`: a field that the desktop also clears cannot live in `extra`. `next_task` must then reset it |
| R6 | SECURITY §5.1 | add `.mst` |

## Not checked

The list commands ran in Tiptap without a window. Keyboard handling at the start of an item (Backspace, Delete), Markdown shortcuts and undo were not compared. The filling extension does not exist yet; I tested its written rule. R2 is reasoned from the text. `linkcheck.sh` finds no dead link.

Reviewed content (first 12 characters): EDITOR_SCHEMA `906be71f2ed4`, DATA_MODEL `508856c93678`, EDITOR `2f353abc6efd`, SYNC_CONTRACT `6c41dd9997fc`, RECOVERY_AND_MIGRATION `0385c0a08b67`, SECURITY `4ef7575c22af`, PRIVACY `de3925dc0d91`.

---

# Re-review 2, 2026-12-31

## Final verdict: PASS

R1–R6 are fixed in the text. **The lead may confirm the freeze after adding the two lines F1 and F2 below.** Neither needs another review.

| # | Result | Evidence |
|---|---|---|
| R1 | fixed | `listItem` and `taskItem` are `block+`. Rerun from the present table: the nested list and the typed code survive in bullet, numbered and task lists (six cases, both devices equal). The nine filling cases still lose nothing |
| R2 | fixed, see F2 | Followed through the text, not run: after P and Q are purged, R finds its own record through `copyOf` = X, the bytes stay because R names the same hash, and `pdf:X:3` counts as a mark on R's present file. New marks go into the same part. Both check values are right. F12 has the case; the server table and the list of compared columns have the field |
| R3 | fixed | only the student's own structural edit, click or key; not on focus or a restored selection; `lastEditedAt` stays |
| R4 | fixed | both messages say what was left out and how to get it back |
| R5 | fixed in the text | typed, and repeats do not inherit it, as on mobile. **Open in code:** `source_document` in `tabula-core`, reset in `next_task`, with the comparison against mobile |
| R6 | fixed | `.mst` is in the list |

**The freeze section.** Compared by script: all 41 blocks and 10 marks match EDITOR_SCHEMA. Read against DATA_MODEL: the fields of `page` and `pageLink`, the attachment and the six new derived IDs are complete.

## Add before confirming

| # | Place | Point |
|---|---|---|
| F1 | DATA_MODEL §10.1 | The new fields on phone records are missing: `timetable.archivedAt`, `schoolYear`, `school` and `subject.continuesSubjectID` (§2). DM-4 is called part of the freeze, so the last one must be there. Also, `sourceNote` is already a typed field in the core; "with documents" is true only for `sourceDocument` |
| F2 | DATA_MODEL §3.7, §3.7c | One ID is still keyed by the wrong generation: `generated.recheckOf` names "the first row". In a copied page the block names the page's own record, so the newer check result is not found and the page is checked again. No data is lost. Add `recheckOf` to the row "always the **first original**" and look it up that way |

## Not checked

No fixture exists yet. Backspace, Delete, Markdown shortcuts and undo in lists are left to the editor's tests, as §2.1 now says. `linkcheck.sh` finds no dead link.

Reviewed content: EDITOR_SCHEMA `c9b9ed6adf15`, DATA_MODEL `df898fcd5d9a`, SYNC_CONTRACT `728f4ec3d647`, SECURITY `d7daa4d1a8c9`; EDITOR, RECOVERY_AND_MIGRATION and PRIVACY unchanged since the last review.
