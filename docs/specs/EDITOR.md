# Editor specification

Status: approved specification. **The editor is not built**; the M0 spike tried the base on Windows ([report](../../spikes/editor-crdt/REPORT.md), tag `spike`). Related: [FLASHCARDS.md](FLASHCARDS.md), [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md), [SECURITY.md](SECURITY.md), [PRIVACY.md](PRIVACY.md), [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md), [READ_ALOUD.md](READ_ALOUD.md), [SHORTCUTS.md](SHORTCUTS.md) (the only table of key assignments), ADR-0001 (CRDT engine), ADR-0003 (persistence and authority).

**Fact tags.** **O** = observed on 2026-12-29 (source in brackets: `reg` = npm registry; `CRDT` = editor and CRDT study; `formats` = formats and performance study; `word` = word-processor behaviour study, ideas only; `UX` = public UX sources). **A** = assumed, verify before relying. **P** = proposed design. Untagged design rows are **P**.

## 1. Base (decided or pending)

| Item | Statement |
|---|---|
| Editor | Tiptap 3.35.x on ProseMirror; core and the extensions named here are MIT (O: reg, CRDT) |
| Document | Yjs format (Yjs 13 + `@tiptap/y-tiptap`), ADR-0001 approved by the owner 2026-12-30; spike passed on Windows, macOS open |
| Undo/redo | CRDT undo manager only; ProseMirror/Tiptap history off (O: CRDT). Undo reverts local edits only. **Grouping belongs to Yjs's undo manager alone:** keys typed in quick succession are one step (A: within 500 ms, its default), a command is one step together with the block ids it causes. Neither the save batches nor Rust, which applies every stored update in a transaction of its own, split or join steps; T5 and T9 gave the same steps with that change (spike) |
| Block ID | `blockId` (random UUID) on every block node, set by **our own small extension**, not by `@tiptap/extension-unique-id`. That one gave random ids to repaired table cells, so two devices differed; left duplicate ids after splitting a merged cell; and wrote into 49 of 100 notes that were only opened (spike). Ours sets missing or repeated ids only after a **local structural edit**: never on opening, on a remote change or while typing. A pasted or duplicated block gets a new id. |
| Reading block ids | every reader accepts a missing id and, for a time, a repeated one: after two devices move the same block, both copies share it until the next structural edit, and the later one then changes. Card sources and links must tolerate that |
| Block properties and children | properties = node attributes; children = node content (list items, toggle body, callout body, cells) |
| Custom school blocks | hold only `blockId` + one row id (ADR-0003). Titles, dates and status are read live from the row |

## 2. Block families

**Exact names, attributes, types, content rules and limits are in [EDITOR_SCHEMA.md](EDITOR_SCHEMA.md) and only there.** This table says what each block is for and how it behaves.

| Family | Tiptap/ProseMirror node(s) | Source | Holds (besides `blockId`) | Markdown shortcut | Slash | Notes |
|---|---|---|---|---|---|---|
| Paragraph | `paragraph` | StarterKit | alignment | — | `/text` | marks: B, I, U, strike, code, link, highlight and text colour from the palette, sub, super |
| Headings | `heading` | StarterKit, levels 1–3 | level, alignment | `#`, `##`, `###` + space | `/h1` `/h2` `/h3` | H4+ on import becomes H3 |
| Lists | `bulletList`, `orderedList`, `listItem` | StarterKit | start | `-` or `*`, `1.` + space | `/bullet` `/numbered` | Tab/Shift+Tab nest |
| To-dos | `taskList`, `taskItem` | list extension (MIT) | checked | `[ ]` + space | `/todo` | plain checkbox; no due date (that is `/homework`) |
| Toggles | `details`, `detailsSummary`, `detailsContent` | `extension-details` (O: reg MIT) | none in the document; open/closed is per device | `>>` + space (**owner selects**: Notion uses `>` for toggle, which clashes with Markdown quote) | `/toggle` | summary → body feeds flashcards |
| Callouts | `callout` | **CUSTOM** | kind: note, definition, formula, exam-tip, warning | `> [!note]` + space | `/callout` | fixed presets; kind shown by text and icon, not colour alone |
| Quotes | `blockquote` | StarterKit | — | `>` + space | `/quote` | |
| Code | `codeBlock` | `code-block-lowlight` (MIT) | language (short list) | ```` ``` ```` + Enter | `/code` | no run button |
| Math | `inlineMath`, `blockMath` | `extension-mathematics` (MIT) + KaTeX; mhchem contrib (A: ships with KaTeX, confirm M0) | LaTeX source | `$…$` inline, `$$` + space block (A: configure input rules) | `/math` `/chem` | store source, never rendered HTML |
| Images, files | `image`; `fileAttachment` | `image` + `file-handler` (MIT); file card **CUSTOM** | attachment id; image also alt text, caption, width, alignment; file also the width of a video | — | `/image` `/file` | never a path or remote URL. `fileAttachment` is the card of **any** file, also audio, video, a table or slides: name, size and kind come from the attachment record, the viewer from the type of the file. Rules: §2.5 |
| Website or online video | `embedBlock` | **CUSTOM** node view | address, view (page or card), height, title | — | `/embed` | §2.4. Pasting an address offers it |
| Divider | `horizontalRule` | StarterKit | — | `---` | `/divider` | |
| Page break | `pageBreak` | **CUSTOM** | — | — | — (palette) | visible, deletable; only at the top level of a note (§6) |
| Tables | `table`, `tableRow`, `tableHeader`, `tableCell` | `extension-table` (MIT) + prosemirror-tables; extras **CUSTOM** (§5) | colspan, rowspan, colwidth, align (O: CRDT), background from the palette | — | `/table` (size grid) | no nested tables |
| Homework/task | `homeworkBlock` | **CUSTOM** node view | `taskId`; content: optional free notes, the same blocks as in a table cell | — | `/homework`; command "Make homework" | creation: see below; confirming creates row + block atomically |
| Flashcard | `flashcardBlock` | **CUSTOM** node view | `cardId` | — | `/flashcards` | menu: New card (manual, free) or Make cards from… ([FLASHCARDS.md](FLASHCARDS.md)) |
| Exam link | `examLink` | **CUSTOM** node view | `examId` | — | `/exam` | link an existing exam or create one |
| Quiz | `quizBlock` | **CUSTOM** node view | `quizId` | — | `/quiz` | menu: From my cards (on device, free) or Write with AI; questions (choice, recall) and attempts are rows ([FLASHCARDS.md](FLASHCARDS.md) §9) |
| Mind map | `mindMapBlock` | **CUSTOM** node view | content: a nested bullet list (the tree), stored in the note, no separate record; AI-made: `aiMade`, `sourceBlockIds` | — | `/mindmap` | menu: From headings and lists (on device, free) or AI-structured; drawn locally as read-only SVG, **edited as an outline** |
| AI learning page | `aiPageBlock` | **CUSTOM** node view | attachment id | — | `/page` (**Ultra**) | see below |
| AI audio | `audioBlock` | **CUSTOM** node view | attachment id | — | `/audio` (**Ultra**) | see below |
| AI infographic | `image` | `image` | attachment id, alt text, width | — | `/infographic` (**Ultra**) | "made by AI" caption comes from the attachment record |
| Cue and notes | `cueBlock`, `cuePrompt`, `cueNotes` | **CUSTOM** | — | — | `/cue` | one row: a question beside the notes that answer it; rows that follow each other are drawn as one two-column sheet, stacked in a narrow window. Hide and reveal is view state, never stored (N10) |
| Page link | `pageChip` (inline atom) | **CUSTOM**, on `suggestion` | `pageId`, optionally the block to scroll to, or a page and place inside a document | `[[` then page name | `/link`, Insert panel | **built** for whole pages: title and subject emblem read live; a click or Enter on the selected chip opens the page; a page in "Recently deleted" reads "Deleted page", an unknown one "Page not found". The `[[` menu offers at most 8 rows (never the note itself), the last one "New page: …" (under the note's subject, one undo step with the link: undo says that the page moved to "Recently deleted", and leaves a page that was changed since; redo restores it); with no match, Enter stays the line's until the arrows choose that row. Escape leaves the typed text. From a command, selected words give way to the title. Links to a block, "Copy link" and `targetPart`/`targetArea` are not built. Not the record `pageLink`, which joins a page to a lesson or exam |
| Lesson recording | `recordingBlock` | **CUSTOM** node view | `transcriptId` (attachment id) | — | `/record` (**Ultra**) | recording, transcribing, waiting, "Make notes", "Transcript" ([VOICE.md](VOICE.md)) |
| Document | `documentBlock` | **CUSTOM** node view | `pageId` of a page of kind `document`, optionally a page and place in it | — | `/document` | card that opens the document, there if named; its title, kind and file are the page's ([DATA_MODEL.md](DATA_MODEL.md) §3.1) |
| Handwriting | `inkBlock` | **CUSTOM** node view | `inkId` | — | `/ink` | a drawing area in the note; the strokes are in the part `ink:<inkId>` of the same page, paper and size too (DATA_MODEL §3.6a) |
| Lesson link chip | `lessonChip` (inline atom) | **CUSTOM**, on `suggestion` (MIT) | `lessonId` | `@` then lesson name | `/lesson` | a lesson repeats weekly; the date comes from the daily-note row, not the chip |

The note families are REQUIRED baseline (lesson chip and exam link serve daily notes and `/exam`). Quiz and mind map work on device in M2, their AI options, the three Ultra outputs and lesson recording in M3, documents and handwriting after the notes milestone. **All of these nodes, marks and attributes are in the schema of the first build** (M1 freeze, DATA_MODEL §10), so that a later version can use them without making notes read-only on older ones (§8 H1). Until a feature is there, its block is a box that can be moved and deleted (EDITOR_SCHEMA §5).

**AI results in a note** (behaviour, gates and charging: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md)). `/summary` adds no block type: the on-device outline or AI summary is inserted as ordinary blocks. AI-inserted blocks carry `aiMade` and `sourceBlockIds` (made from note blocks), `sourceSegments` (made from files: pages of a document, passages of a lesson's transcript) or both; form and limits: EDITOR_SCHEMA §1. Of more sources the first 64 are kept. They show an "AI" label and offer "open source"; for a file that is the page or passage. In the three attachment blocks the document holds only the id; the attachment record holds the rest ([DATA_MODEL.md](DATA_MODEL.md)).

| Result | In the note | Stored |
|---|---|---|
| Learning page | card with title; opening it shows the page **in the normal page area**, same header and breadcrumb, inside its locked frame (never inline in the editor, never handed to the OS) | rebuilt page, server signature, model, prompt version, source block list |
| Audio | small player (play/pause, seek, speed) with transcript; works offline | MP3, transcript, models, source block list |
| Lesson recording | the recording block with its state and actions. No transcript here yet: "The transcript is being made on another computer" | transcript file; **never the sound** |
| Infographic | image block with a visible "Made by AI. Check the facts." caption that cannot be edited away | PNG, brief (also the alt text), model, source block list |

Free and Pro see the three commands marked "Ultra" with one line on what they make; nothing is sent. Results already made stay usable. A record or file not yet synced shows the placeholder (H7).

**Cue column with hide-to-recall** (education proposal #4, [EDUCATION_PROPOSALS.md](EDUCATION_PROPOSALS.md)): one of the five recommended features the owner approved with the P1 package on 2026-12-30 ([DECISIONS.md](../DECISIONS.md), "every line of the checklist … at its recommended default"). Its block is therefore in the schema. While notes are hidden they are hidden from screen readers too, and revealed by keyboard.

**Deleting a later block** never deletes what it points to: a document page, a quiz or a card stays under its subject; a drawing and a transcript return by undo or history, and are released with the page. A recording that has no finished transcript is asked about first (VOICE §4.2).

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
| Pages | pages under subjects, with subpages; a page link is an inline reference by page id; backlinks list is derived from the index, never stored in the document ("Linked from" in the Info tab: pages with a `pageChip` or a `documentBlock` for this page, a link to one of its blocks too, once each with a count, the last edited first; pages in "Recently deleted" are left out; the rows are in the table `search_links`, which is rebuilt with the search index, and follow a stored note within a few seconds). Pages of an archived timetable stay editable; only its planner data is read-only |
| Open notes (from a lesson) | **never creates content.** Opens the page linked to that lesson. With no linked page, opens the subject's most recently edited page with a one-line bar: "Link this page to today's lesson" · "New page". A subject with no page shows an empty state with "New page" (P) |
| Daily notes | one per local date; lists that day's lessons as chips the student can use; created only when the student opens it. Creation writes the page row and lesson links (metadata, [DATA_MODEL.md](DATA_MODEL.md) §5.1) but **no note content** until the student types |
| Templates | user-picked block snapshots; inserting is one undo step, new `blockId`s; applied only when the student chooses one |
| Focus mode | a key combination ([SHORTCUTS.md](SHORTCUTS.md)) hides sidebar and chrome; the toolbar fades but stays reachable by pointer or keyboard; Esc leaves; optional paragraph dim; no layout jump |

### 2.2 Spellcheck and text direction

**Requirement** (owner, 2026-12-30: spell-check "for at least all supported languages"; M1). **The Rust side is built (2027-01-01)**: worker, commands, packs and the tool that makes them (`spell/`, `packs/`, `crates/tabula-helper`, `tools/dictionaries`). **The interface is built (2027-01-02)**: marks, menu and Settings, see "Built in the editor" below. No pack is published. The trial: [spikes/spell/REPORT.md](../../spikes/spell/REPORT.md).

| Requirement | Rule |
|---|---|
| Languages | the 13 interface languages: en, sk, cs, de, fr, hu, ja, pl, ro, sr, sr-Latn, uk, zh-Hans. Slovak and Czech matter most. ja and zh-Hans: decision S1; uk: not shipped until its licence is confirmed (below) |
| Language of a note | each note has one, and an optional second one for mixed notes. A new note takes the app language; the student changes it from the note's menu or the palette |
| Suggestions | on a marked word, in the app's own menu, by mouse and keyboard |
| Dictionary | "Add to dictionary" and "Ignore" (until restart); added words can be listed and removed in Settings |
| Off | one switch per device in Settings; a note can be set to "No spell-check" |
| Never checked | code blocks, inline code, formulas, web and mail addresses, words with digits, text a school block reads from its row |
| Delivery | **downloadable dictionary packs per language** (owner, 2026-12-30: "use packs for dictionaries"); none in the installer |
| Privacy | note text and words never leave the computer; typing never starts a download |
| Offline | works with no network once the pack is there |
| Never harmful | no word, however odd, may block typing, hang or close the app |

#### Findings (all sources read 2026-12-30)

**VERIFIED** = stated by the cited primary source, or read in the pinned source code. A report on a vendor's tracker is verified as *a report*, not as behaviour we have seen. Nothing here was tried on a machine.

| # | Finding | Status | Source |
|---|---|---|---|
| F1 | Chromium on Windows chooses at run time: the Windows spell checker, and Hunspell for languages it cannot cover. The Windows checker needs the user's installed language packs | VERIFIED (Chromium); that WebView2 is the same: F5 | [spellcheck.md](https://chromium.googlesource.com/chromium/src/+/main/components/spellcheck/spellcheck.md) |
| F2 | Chromium's Hunspell list has cs, de, en, fr, hu, pl, ro, sh (Serbian Latin), sk, sr, uk; no Japanese or Chinese | VERIFIED | [spellcheck_common.cc](https://chromium.googlesource.com/chromium/src/+/main/components/spellcheck/common/spellcheck_common.cc) |
| F3 | Windows "Basic typing" (`Language.Basic~~~xx-XX`) carries spell checking "if available for the language" | VERIFIED; which of the 13 have it: UNVERIFIED | [Language FODs](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/features-on-demand-language-fod) |
| F4 | WebView2 checks one language, the environment `Language`; the element's `lang` is ignored (Microsoft reproduced it); there is no API to set spelling languages | VERIFIED as open reports | [#5294](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5294), [#5817](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5817); [environment options](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2environmentoptions) document `Language` for UI and `accept-languages` only |
| F5 | WebView2 downloads a Hunspell dictionary from Microsoft's server when Windows has no checker. With runtime 159 the download fails silently for de, en-US, en-GB, fr, hu, ro and others (sk, cs, pl, sr, uk not mentioned) | VERIFIED: open report of 2026-12-24; our [review](../reviews/2026-12-30-spellcheck-spec.md) requested the de, hu and en-US files and got HTTP 400 | [#5868](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5868) |
| F6 | A contenteditable focused from script gets no underlines until clicked again (names ProseMirror and Tiptap) | VERIFIED as an open report | [#5728](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5728) |
| F7 | Tauri's web view library sets `Language` to the Windows display language; neither Tauri 2.13.1 nor wry 0.58.2 has a spell-check setting on either OS | VERIFIED in the pinned sources | [wry `webview2/mod.rs`](https://github.com/tauri-apps/wry/blob/dev/src/webview2/mod.rs) (read in the 0.58.2 crate) |
| F8 | A `--lang` browser argument changes the spelling language | UNVERIFIED (other projects' claims; [#5817](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5817) found `--accept-lang` does not) | — |
| F9 | The page cannot read the native checker's errors or suggestions. The host can read WebView2's context menu items (seen 2027-01-02). Spelling rows come when the field's `spellcheck` is on; they are named `spellcheck` (Microsoft's reference writes `spellCheck`) and had empty labels, so a suggestion cannot be told from "Add to dictionary". The app takes them out ([SECURITY §4.2](SECURITY.md)) | VERIFIED | [context menus](https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/context-menus) |
| F10 | The `spellcheck` attribute is only a hint, and checking may send content to a third party | VERIFIED | [MDN](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/spellcheck) |
| F11 | Windows ARM64 differs | UNVERIFIED (nothing found either way) | — |
| F12 | macOS's `NSSpellChecker` has a list of available languages, the user's preferred ones, automatic identification and `learnWord` | VERIFIED; that WKWebView follows them, and what `lang` does: UNVERIFIED | [NSSpellChecker](https://developer.apple.com/documentation/appkit/nsspellchecker) |
| F14 | A macOS web view showed no underlines although Safari did | UNVERIFIED (one forum report) | [ProseMirror forum](https://discuss.prosemirror.net/t/local-spell-check-in-macos-webview/8256) |

**The web view's own checker, per language** (what a student would get today; every cell is UNVERIFIED on a machine):

| Language | Windows installed in that language | English Windows | macOS |
|---|---|---|---|
| en | expected to work | expected to work | unknown until a Mac is asked |
| sk, cs, pl | expected if Basic typing is present, else a download | not checked: the English checker marks the words wrong (F4) | unknown |
| de, fr, hu, ro | as sk; the download fallback is broken (F5) | as sk | unknown |
| sr, sr-Latn, uk | as sk | as sk | unknown |
| ja, zh-Hans | no Hunspell (F2); the Windows checker unknown | nothing useful | unknown |

So on Windows the only safe expectation is one language: the display language of the computer.

Note, not a design input: a [third-party article](https://macreports.com/how-to-add-a-new-language-to-macs-spell-check/) (January 2024, several macOS versions old; no Apple list found) names 24 macOS spelling languages without sk, sr, uk, ja or zh, and says Hunspell files can be added in `~/Library/Spelling`. The recommendation below stands even if macOS has all of them; `availableLanguages` on a Mac answers it.

#### Editor-level checkers

| Candidate | What it is | Licence, state | Verdict |
|---|---|---|---|
| [`spellbook`](https://github.com/helix-editor/spellbook) | Rust, reads Hunspell files, check and suggest; a rewrite of Nuspell | MPL-2.0; 0.4.2 (2026-06-03, [crates.io](https://crates.io/crates/spellbook)); **alpha**; can hang or crash (below) | **PROPOSED**, only inside the worker process; MPL-2.0 is already allowed in `deny.toml` |
| [`hunspell-rs`](https://crates.io/crates/hunspell-rs) | bindings to C++ [Hunspell](https://github.com/hunspell/hunspell) | wrapper Apache-2.0, library LGPL/GPL/MPL; wrapper last released 2022 | fallback (numbers below); adds a C++ build on three targets |
| The systems' native APIs, called from Rust | Windows [`ISpellCheckerFactory::CreateSpellChecker`](https://learn.microsoft.com/en-us/windows/win32/api/spellcheck/nf-spellcheck-ispellcheckerfactory-createspellchecker) and macOS [`NSSpellChecker`](https://developer.apple.com/documentation/appkit/nsspellchecker) take a language and return suggestions, so they could feed our decorations (F4 and F9 limit only the web view) | part of the system | not the main path: results depend on installed language packs and the OS version, coverage of the 13 is unproven, two more code paths to test (no Mac), and our own path is needed anyway. **Kept as the fallback for a language our engine fails** |
| [`nspell`](https://www.npmjs.com/package/nspell), [`hunspell-asm`](https://www.npmjs.com/package/hunspell-asm) | JavaScript; Hunspell as WebAssembly | MIT wrappers | not needed: the Rust side is there |
| [`harper`](https://github.com/Automattic/harper) | grammar checker | Apache-2.0; English only | no |

**`spellbook` can hang or crash its process.** Its open issue [#22](https://github.com/helix-editor/spellbook/issues/22) reports stack overflows, exponential time and a panic. Our [review](../reviews/2026-12-30-spellcheck-spec.md) measured one 96-letter nonsense word taking **26 s to check** with the published Hungarian dictionary, its suggestions unfinished after 60 s. A pasted string is enough. Issue [#21](https://github.com/helix-editor/spellbook/issues/21): split words can rank above the right one.

Speed, MEASURED by that review (single runs, development PC, older dictionary files): 10,000 words checked in 2 to 390 ms; a dictionary loads in 28 to 554 ms and takes about 2 to 25 MB (150 MB with all loaded); suggestions usually 20 to 700 ms, but up to 2.6 s for long Czech and German words. Quality was a first impression only, not a test.

#### Recommended design (PROPOSED)

**One editor-level checker on both platforms; the web view's checker off in the editor.** A mix (system checker where good, ours elsewhere) is rejected: behaviour and coverage would differ per OS and per installed language pack, every path needs its own tests, and ours would still be needed.

| Part | Design |
|---|---|
| Engine | `spellbook` in a **worker process of its own**: the app binary started as `--spell-worker`, talking over standard input and output; never in `tabula-core`. A thread is not enough: a hung thread cannot be stopped, and a stack overflow, which `catch_unwind` does not catch, closes the whole process |
| Limits | **counted as processor time of the worker** (the trial: by the clock, a busy computer kills healthy workers), with an outer bound by the clock for one that sleeps. A word 500 ms (5 s by the clock), suggestions 3 s (10 s). A whole check request has 2 s of work (10 s by the clock), a suggestion request 3 s (10 s) in all its steps; words not reached come back as `unchecked`, neither right nor wrong. A word over 40 letters is not checked. Past a limit, or if the worker dies, it is replaced, that word stays unmarked and is not sent again until restart. After more than 3 such words in a minute the language pauses until the app is restarted. **A late or failed suggestion means "No suggestions" and changes nothing else**: not the mark, not the count towards the pause (built) |
| Load limit | loading a dictionary has its own limit, 10 s of processor time (30 s by the clock), and the worker's memory is capped at 300 MB; past either, that language is shown as damaged (built) |
| How many workers | one for each language, **at most two at a time**, because a note has at most two languages; a third ends the one not used longest. Each ends 5 minutes after the last question to it (built) |
| Worker start | `--spell-worker` branches off first in `main`, before Tauri, the store and the single-instance check. No window and no console, in development builds too (on Windows no console window may ever flash), and a crash opens no system error dialog. If it cannot start, the app runs without marks |
| Worker end | it exits when its input closes; on Windows it is also in a job object that ends it with the app. It runs from the installed program file, so the "come to rest" step before an install stops it: nothing of ours may hold files then ([UPDATES.md §5.3](UPDATES.md)). Built: `AppState::pause` and `close` end it at once, whatever it does. |
| Never blocking | all calls are asynchronous; the editor never waits for the worker and keeps working without it |
| Words | split with `Intl.Segmenter`; NFC, typographic apostrophe treated as `'`; a word is right if either of the note's two languages or the personal list accepts it; a word in a script that neither language uses is not checked (Japanese or Cyrillic words in a Slovak note). English accepts both British and American spellings. **Built so:** a word is wrong only when every language of the note that uses its script has refused it. A language that cannot judge (no pack, paused) refuses nothing, so a Slovak and Czech note without the Czech pack shows no marks. An own word counts in the language it was added for (DATA_MODEL §3.5a), an ignored one in all until restart. **For the interface:** a Slovak note with English as its second language shows no marks while the English pack is missing, and the interface must say why (`states` names it). A word is also right if the dictionary knows it with a full stop ("atd."). |
| Marking | ProseMirror decorations only: no document change, no CRDT operation, no undo step. **Only visible and changed text blocks are checked**; existing marks are mapped through edits, never rebuilt for the whole note; results cached per word; after a short pause; the word being typed is not marked; nothing during IME composition. "Next misspelling" checks onwards on demand |
| Suggestions | the menu opens at once with "Add to dictionary" and "Ignore"; up to 5 suggestions arrive when ready; closing the menu drops the request. Built in two steps: changed letters first; the slow search for similar words only if that finds nothing. None for a single letter. |
| Memory | only the dictionaries of open notes; released 5 minutes after the last such note closes (PROPOSED). Two loaded (about 50 MB at most) count against the 250 MB idle target |
| Web view | `spellcheck="false"` on the editor, the title and, through `body`, every other field, so no second underline, no download (F5) and nothing sent anywhere (F10). The title is not checked in M1, nor are the notes of a task or an exam (KI-59) |
| Note language | the page fields `spellLanguage` and `spellLanguage2` ([DATA_MODEL.md](DATA_MODEL.md) §3.1); not in the document, no block attribute |
| Personal dictionary | the record `dictionaryWord` (DATA_MODEL §3.5a), with tombstone from the start, so that a removed word cannot come back once it syncs (S3) |
| Accessibility | wavy underline (shape, not colour alone), 3:1 contrast in both themes; `aria-invalid="spelling"` on the mark (screen-reader support UNVERIFIED); menu from the context-menu key, plus "next misspelling" (keys go into [SHORTCUTS.md](SHORTCUTS.md)); menu items are words with accessible names, focus returns to the text |

**The spike falls back to C++ Hunspell** (same worker process) if, on the fixtures, any of these holds (PROPOSED): a listed right word is refused; the intended word is among the first five suggestions for under 90 % of the typos; a dictionary loads in over 600 ms; 10,000 words take over 500 ms; the 95th percentile of suggestions is over 2 s; an ordinary word hits a limit.

#### Built in the editor (2027-01-02)

Code: `lib/editor/spell.ts`, `SpellRows.svelte`, `SpellLine.svelte`, `lib/views/SpellSettings.svelte`. Tests: `tests/spell.test.ts`, `tests/spell-in-app.mjs`.

| Topic | Rule |
|---|---|
| When | 1 s after the last change or move of the caret, 0.4 s after scrolling; never on the way of a key. Drawing the marks is one update of the view, which in a note of 10,000 blocks takes about 55 ms; that is why it waits for a real pause. Undo and changes from other devices replace the text in the editor, so their marks are drawn again at once |
| What is asked | only the blocks in the window, and of them only words that have no answer yet; each word once for the note; at most 2,000 at a time, one question at a time. A paragraph over 100,000 characters is left out |
| Left out | code, linked text, addresses (also "sme.sk"), words with a digit or "_", what a school block shows |
| Late answers | an answer belongs to a word, not to a place, and the marks are made from the text as it is when they are drawn. So an answer about text that is gone marks nothing. After Add, Ignore, Remove or Undo of these, an answer from before is thrown away |
| `unchecked` | no mark; asked once more, at most 200 at a time; then not again until the note is opened anew |
| The word at the caret | gets no new mark while the caret is in or at it, the text has the focus and the last change was the student's own writing (not Undo, not the opening of the note). A mark that is there stays until the word is changed |
| While a word is composed | nothing is drawn |
| A language that cannot judge | no marks where it might have known the word, and one line under the text says which language and why, with a link to Settings. Its "×" hides it for good for this reason and language; Settings still says it. A note with "No spell-check" has no line, and "not available yet" is said only by a version that can fetch dictionaries at all |
| Menu | the menu of the block, or of the table, at the word, with its own rows unchanged and above them: up to five suggestions, Add to dictionary (in the note's **first** language), Ignore for now. By right click, the menu key and F7. Until the suggestions come, one row says so and has the focus; then the first suggestion gets it. The menu stands beside the word and grows upwards as the suggestions come, so the rows below stay where they were; where the window is too low or too narrow for that they move, and a click within 300 ms of the move is ignored. A longer word is cut, with its whole text in the tooltip |
| A suggestion | keeps the formatting; one step of undo of its own; does nothing if the word has changed meanwhile |
| Screen readers | `aria-invalid="spelling"` on the mark: ARIA has the value for exactly this, and it needs no text of ours in the note. **Checked** in Edge, which has the web view's engine: its accessibility tree (`edge://accessibility`) then carries the same "spelling" marker on the words as the browser's own checker sets, without a role or a name of ours. **Not checked:** what a screen reader says. Live messages for each wrong word were rejected: they would speak into the typing |
| Settings → Spell-check | the switch; a row for each language with a dictionary: size, licence, source, and one button that follows the state (Download, Cancel, Remove, Try again, Update), so that the focus stays on it; the languages without one in one sentence; own words by language. The state is asked every half second only during a download |
| The language of a note | panel, tab Info, "Language": a first one (the 13 and "No spell-check") and an optional second one; each says if it has no dictionary here. Stored by `set_page_languages` like every change of the page's record, one step of Undo ("Language of the note changed"). Marks and the `lang` of the text follow at once. A new note has the app's language. An own word is stored for the first language at that moment |
| **Not built** | the choice of the language in the palette. "Next misspelling". The offer of a pack at the first note (the line leads to Settings instead) |

#### Dictionary packs

| Topic | Rule (the pattern of [READ_ALOUD.md §5.3](READ_ALOUD.md)) |
|---|---|
| What a pack is | per language: `.aff`, `.dic`, the licence text, the README and our note of any conversion (UTF-8 is made when the pack is built). Plain files, no archive unpacked. `en` holds US and British; `sr` and `sr-Latn` are separate |
| Who starts a download | the student. At the first note, one quiet line offers the app language's pack with one click and its size: "Slovak spell-check: 4 MB, once. Works offline afterwards." Dismissed, it does not return. Choosing another note language shows "Download (size)" in the menu (owner choice S4) |
| Hosting | our own GitHub Release assets, a release of their own (`dictionaries-1`). The host sees the IP address and which files were asked for. **The address is open**; the app's list is empty until the owner decides. Names are flat, `<language>-<version>-<name>`. |
| Source archives | each dictionary's source archive is hosted in the same release, beside its pack (licence obligation; an upstream address can vanish). The manifest and Settings link to it |
| Integrity | a manifest compiled into the signed app lists files, sizes, SHA-256, address, version, licence and source address. HTTPS only, also after a redirect; stops at one byte over the stated size, and never over 20 MB per file; written to a temporary name, hashed, then renamed; hashed again at each load; a wrong file is deleted. **Built in two levels:** a catalogue compiled into the app names each pack with the hash of its `manifest.json`; the manifest comes with the pack and names every file with size and hash. At each load the manifest is compared with the catalogue (an older version, which the app no longer knows, only with itself) and the files with the manifest. **Every new dictionary version therefore needs an app update.** A new pack counts only after the worker could load it. |
| States | not downloaded; downloading (progress, cancel, resume); ready; failed (plain words, "Try again": no connection, disk full, file damaged); damaged (offered again). Built: a download that was stopped keeps its finished files and fetches the unfinished one anew. |
| No pack | no underlines and no nagging: one quiet line in the note's language menu, "Not downloaded" with the button, or "Connect once to download" offline |
| Storage, removal | app local data, `dictionaries/<language>/<version>/`; not synced, not in backups. Settings lists packs with size, licence, source and **Remove**; uninstalling removes all |
| Updates | only through a new manifest in an app update. The old pack keeps working; Settings offers "Update (size)"; it is deleted after the new one verifies |
| Shared downloader | built here in M1; the read-aloud packs (M2) use it |

For comparison, bundling all 11 would add about **6 to 8 MB compressed** to the installer and to every update (the review measured 6.2 MB with xz, 8.1 MB with gzip; 37.9 MB is the unpacked size). Packs are plain files, so a download is the unpacked size.

**Sources** (checked 2026-12-30; the version is pinned in the manifest). The [wooorm](https://github.com/wooorm/dictionaries) collection is not used: last pushed 2024-09, and its Slovak file is from 2011. Every file is a **separate data file** read at run time and replaceable, never compiled in (no `include_str!`) and **never in `tabula-core`** (MIT/Apache). We read that as mere aggregation beside an AGPL-3.0 app. GPL, LGPL and MPL also require the **source**: the manifest and Settings give the pinned source address of each. A gate checks the manifest (source, version, hash, licence), since `deny.toml` sees only crates. **All licence readings here need professional review.**

| Language | Source, version, date | MB unpacked | Licence | Fit |
|---|---|---|---|---|
| sk | [sk-spell/hunspell-sk](https://github.com/sk-spell/hunspell-sk/releases/tag/v2.4.9) v2.4.9, 2026-09-25 | 3.6 | MPL-2.0 | compatible |
| cs | [LibreOffice `cs_CZ`](https://github.com/LibreOffice/dictionaries/tree/master/cs_CZ), M. Pošta's revision of 2021-02, last commit 2021-07-28 | 3.8 | "GNU/GPL" (below) | compatible on our reading |
| en (US, GB) | [en-wl/wordlist](https://github.com/en-wl/wordlist/releases/tag/rel-2026.02.25) (SCOWL), 2026.02.25 | about 2 | SCOWL permissive terms (MIT and BSD) | compatible |
| de | [LibreOffice `de`](https://github.com/LibreOffice/dictionaries/tree/master/de) frami, igerman98 20161207 (newest [upstream](https://www.j3e.de/ispell/igerman98/dict/)), last commit 2024-12-09 | 4.4 | GPL-2.0 or GPL-3.0 | compatible (GPL-3.0) |
| fr | [LibreOffice `fr_FR`](https://github.com/LibreOffice/dictionaries/tree/master/fr_FR), Grammalecte "classique" 7.7 | about 1.4 | MPL-2.0 | compatible |
| hu | [LibreOffice `hu_HU`](https://github.com/LibreOffice/dictionaries/tree/master/hu_HU) 1.9, 2025-12-16; not UTF-8, converted | 4.1 | MPL-2.0 or LGPL-3.0+ | compatible |
| pl | [sjp.pl](https://sjp.pl/sl/ort/) `sjp-hunspell-pl-20261204`, 2026-12-04 | about 5 | GPL-2.0, LGPL-2.1, CC BY 4.0, MPL-1.1 or Apache-2.0: we take Apache-2.0 | compatible |
| ro | [LibreOffice `ro`](https://github.com/LibreOffice/dictionaries/tree/master/ro) rospell 3.3.10, committed 2026-07-27 | 2.3 | GPL-2.0+, LGPL-2.1+ or MPL-1.1+ | compatible |
| sr, sr-Latn | [LibreOffice `sr`](https://github.com/LibreOffice/dictionaries/tree/master/sr), M. Smiljanić, last commit 2019-04-20 | 6.8, 4.5 | LGPL-3.0+, MPL-2.0+ or GPL-3.0+ | compatible |
| uk | [dict_uk](https://github.com/brown-uk/dict_uk/releases/tag/v6.8.6) v6.8.6, 2026-09-19 | about 9 | [MPL-1.1](https://github.com/brown-uk/dict_uk/blob/master/distr/hunspell/README.md) for the built files | **not shipped yet** |
| ja, zh-Hans | no dictionary | — | — | — |

- **Czech, the text found** ([README](https://github.com/LibreOffice/dictionaries/blob/master/cs_CZ/README_en.txt)): "This dictionary is licensed under the GNU/GPL license", with the GPL version 2 text attached and no version chosen. Section 9 of that text then lets the recipient choose any version, and the older source it grew from, [ispell_czech](https://github.com/tvondra/ispell_czech), states GPL-3.0. Taken as GPL-3.0 it can be distributed beside an AGPL-3.0 app. No file says "GPL-2.0 only" (that was a packager's label). Ask the 2021 author for one confirming sentence. A CC0 rewrite ([ceskeslovniky.cz](https://ceskeslovniky.cz/)) calls itself experimental.
- **Ukrainian is blocked.** The project's [word data](https://github.com/brown-uk/dict_uk) is CC BY-NC-SA 4.0, and non-commercial terms are unusable because **the app has paid tiers**. The same README says the builds under `distr/` have their own licences, and `distr/hunspell` states MPL-1.1, which supports the built files being free of that term. No pack until the maintainers confirm it **in writing**. Until then a Ukrainian note shows "Spell-check for Ukrainian is not available yet", with no underlines; a second language of the note is still checked. MPL-1.1 alone is not GPL-compatible, so it depends on staying a separate data file.

The page fields and the word record are written in [DATA_MODEL.md](DATA_MODEL.md) §3.1 and §3.5a, with the seven additions of the [re-review](../reviews/2026-12-30-spellcheck-spec.md).

#### Decisions for the owner

| # | Question | Recommendation | Alternative and cost | If deferred |
|---|---|---|---|---|
| S1 | **Needs an explicit yes:** spell-check in 11 of 13 languages (10 until Ukrainian is confirmed). Japanese and Chinese users get the input method's own character choice, a "Spell-check is not available for this language" line, and checking of a second language (for example English words) | accept | research a separate checker for each: unbounded, no candidate known | **open**: the recorded requirement says all 13, so M1 cannot close without the answer |
| S2 | Packs or installer | **decided: packs** (owner, 2026-12-30) | bundling would be about 6 to 8 MB compressed, with no downloader in M1 | — |
| S3 | Do added words sync? | yes, with the account from M3: the records are ready for it | per device only: less M3 work, words added again on each computer | local until M3 |
| S4 | May the app fetch a pack without a click? | **no**: one click on the offer, size shown | fetch the app language's pack at the first note: one click fewer, but network traffic the student did not ask for | no |

**Open questions** (answered by work, not by the owner): Slovak and Czech quality and speed in `spellbook`; the Czech and Ukrainian confirmations; whether a subject should give its notes a default language (for language lessons). Native speakers check Slovak and Czech; the other languages have fixture-level assurance only.

| Text direction | |
|---|---|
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

### 2.4 Websites and online videos (`embedBlock`)

Owner, 2026-12-31: "embedding of the a website or a video for example similarly how notion does it". Attributes, limits and merge cases: [EDITOR_SCHEMA.md](EDITOR_SCHEMA.md) §2.2. Security: [SECURITY.md](SECURITY.md) §4.2. Look, approved by the owner on 2027-01-01: [DESIGN_SYSTEM §8.26](../DESIGN_SYSTEM.md#826-pictures-files-and-embeds-in-a-note). Built on 2027-01-01; on Windows only so far tried. **O** here = observed 2026-12-31.

#### Making one

| Way | Rule |
|---|---|
| Paste an address | it is pasted as a link, at once. If the address is `https:` or `http:` and is now the only thing in a paragraph where a block may stand, a small menu opens below it: **Embed**, **Link card**, **Plain link**. The caret stays in the text: ↓ enters the menu, Enter chooses, Esc or typing on keeps the plain link. In running text, in a cell, under a homework title and in code there is no menu |
| `/embed`, and "Website or video" in the Insert group | a field for the address with the buttons Embed and Link card |
| Existing link or embed | context menu: "Turn into" Embed, Link card or Plain link; for a link only when it is alone in its paragraph, as after pasting |

**Before the student chooses Embed or Link card, nothing is requested.** Pasted HTML never makes an embed, whatever it contains (H6): only an address and the student's own choice do. Pasted embed code (`<iframe …>` as text) stays text.

After the choice the link stays and shows "Checking…" (view state, not stored) until the answer comes, at most 5 seconds; Esc stops it and keeps the link. Then **one transaction** deletes the link's text and inserts the finished block above the paragraph, which stays as an empty line with the caret: one undo gives the link back. The paragraph is never replaced, so that nothing typed there on another device is lost (EDITOR_SCHEMA §2.2). If the link is no longer alone in its paragraph or is gone, nothing is inserted.

#### Page or card: how the app finds out

A page cannot see whether another site refused to be framed: the browser shows an error page inside the frame, and the headers of another origin cannot be read. So **Rust asks once, when the block is made**; `load` and `error` events of the frame are not used for this.

1. **Address of a known video site** (table below): `view` = `frame`. The watch pages refuse framing, but the site's player address is made for it, so no headers are looked at. The title comes from the site's oEmbed address (O: both answer without a key).
2. **Any other address:** one `GET` by Rust, following at most 5 redirects, `https:` only, without cookies, at most 512 KB of the body, 5 seconds in all. The User-Agent is `Mozilla/5.0 (compatible; TabulaDesktop/<version>)`; no language, account or device value is sent. A wrong certificate counts as "no answer", and there is no way round it. The request asks for an answer that is not packed, and nothing is ever unpacked: a server that packs it all the same gives no title. What is beyond 512 KB is not read. The last answer decides:

| Answer | `view` |
|---|---|
| status 2xx, `text/html` or `application/xhtml+xml`, no refusal in the headers | `frame` |
| a refusal in the headers | `card`, with the line "This site can't be shown inside another app, so it's a link card." |
| no answer, another status, another type (a PDF, a picture) | `card`, with the line "Tabula couldn't check this page, so it's a link card. You can try Show as page." |

**A refusal** ([CSP](https://www.w3.org/TR/CSP3/#directive-frame-ancestors) and [HTML](https://html.spec.whatwg.org/multipage/speculative-loading.html#the-x-frame-options-header) standards):

- If any enforced `Content-Security-Policy` header has `frame-ancestors`, only these directives count and `X-Frame-Options` is ignored. Each one must contain `*` or `http:`; everything else (`'none'`, `'self'`, any list of sites, `https:`) refuses, because the app's own address is `http://tauri.localhost` on Windows.
- Otherwise `X-Frame-Options`, all values together in lower case, without duplicates: one value `deny` or `sameorigin` refuses; several values refuse if one of them is `deny`, `sameorigin` or `allowall`; anything else does not.
- `Content-Security-Policy-Report-Only` and `<meta>` elements do not count.

This is an answer about one request, not a promise: a site can change its mind or answer a program differently from a browser. So the student can always change it by hand, and nothing is asked again unless the student does so. The line that gives the reason is view state: it stands under the card until the note is left and is not stored.

The title is the `og:title`, else the `<title>`, of the same answer. Character set: from the `Content-Type` header, else a byte order mark, else `<meta>` in the first 1,024 bytes, else UTF-8; if it is unknown or the title does not decode cleanly, the title is left out. Without a title the card shows the host. **No icon is fetched or stored**: a card has one of our own signs, a play sign for a known video site and a globe for the rest.

| Known video site | Recognised (host also with `www.` or `m.`) | Shown in the frame |
|---|---|---|
| YouTube | `youtube.com/watch?v=ID`, `/shorts/ID`, `/live/ID`, `/embed/ID`; `youtu.be/ID`; `youtube-nocookie.com/embed/ID`. `ID` = 11 characters `A–Z a–z 0–9 _ -` | `https://www.youtube-nocookie.com/embed/ID`, with `?start=` in seconds from `t` or `start` (`90`, `90s`, `1m30s`) |
| Vimeo | `vimeo.com/ID`, `vimeo.com/ID/HASH`, `player.vimeo.com/video/ID?h=HASH`. `ID` = digits, `HASH` = letters and digits | `https://player.vimeo.com/video/ID?dnt=1`, with `&h=HASH` if there is one |

The list is one table in the frontend (`playerOf` in `embed.ts`), used when the block is made and each time it is shown. For the title it hands Rust the oEmbed address, whose JSON answer has a `title`. Any address that does not fit exactly goes through step 2. Other video and learning sites need no entry if they allow framing; an address from a site's own "Embed" or "Share" dialog is made for that and works through step 2. New entries need no schema change.

#### What the student sees

| State | Shown |
|---|---|
| Page | the site in a frame as wide as the block, with a quiet bar: title, host, "Open in browser", "Show as card", "⋯". Loaded when the block is near the visible part (`loading="lazy"`), without a click |
| Card | sign, title (two lines at most), host and path, both read from `url`; no site name is stored. A long host is cut at its **start**, everywhere: its end says whose site it is. A click opens the address in the system browser |
| Setting "Load embedded pages only when I click them" is on | a frame shows the card with "Load"; a click loads it until the note is left |
| Offline | the card with "You're offline" instead of the frame; when the connection is back, the frame loads. A connection that only seems to work shows the browser's own error page in the frame; the bar stays usable |
| Address on the local network | card only (SECURITY §4.2) |
| Preview of an old version, read-only view of a newer note, print | the card, never a frame |

- **Height:** drag the lower edge, or the context menu: Smaller, Larger (80 px a step), Automatic. Written once, when the drag ends. A frame is never drawn taller than the visible note area minus 96 px, so the page can always be scrolled past it. The drag stops at that height too.
- **Drags never end in a website.** A frame takes no pointer events (`pointer-events: none`) until the pointer moves over it without a pressed button; then it does. It is covered again as soon as the pointer is over anything else, when Tabula is no longer the active window, and at the start of any drag, the drag of a height included. Because a drag sends no such movement, a file or block dropped there always goes into the note, also when it comes from outside straight onto the frame. It lands directly above or below the block, whichever edge is nearer, and a line shows the place before the drop. With touch the first tap only uncovers it.
- **"Show as page"** on a card repeats the check. A refusal keeps the card and says so; without an answer the frame is tried anyway. **"Refresh title"** repeats the request for the title only. **"Show as card"** asks nobody.
- **Video:** never starts by itself; no autoplay parameter is ever added and `allow` does not name `autoplay`; the web view is started without the switch that lets sound begin without a press (wry sets it otherwise). Full screen is offered, to the video sites of the table only (SECURITY §4.2), never to another website; on Windows the video may fill only Tabula's window (wry 0.58.2 has no handling for it; test).
- **YouTube on macOS:** its player demands a referring address ([YouTube](https://developers.google.com/youtube/terms/required-minimum-functionality)). On Windows the app's page sends `http://tauri.localhost/`; on macOS its address is `tauri:`, which probably sends none (A). If the test shows a refusal, the macOS build draws YouTube blocks as cards; the stored `view` does not change.
- **Frames cost memory.** A frame is removed when the note is left, when its toggle is closed and when the window is hidden to the tray, so nothing plays on unseen. Moving the block loads the page again. The page transition makes **no copy** of a page that holds a frame, a video or an audio player: the old page leaves at once (its copy would load everything again).
- **Reduced motion or Animations "None":** loading and resizing without movement. Otherwise a link unrolls into its page in the time DESIGN_SYSTEM §3.5 gives; the finished block is inserted at once, and only its picture on the screen moves. What the site does inside is the site's; most honour the system's wish.

#### Keyboard, focus and screen readers

| Rule | |
|---|---|
| Tab never falls into a frame | the frame has `tabindex="-1"` and is not on the way through the note |
| In | select the block, Enter. On a card Enter opens the browser |
| Out | a focus stop directly before and directly after the frame exists while the frame has the focus: Tab past the last control, or Shift+Tab before the first, lands on it, and it selects the block again; letters typed then are ignored, they do not replace the block. For the pointer the bar has **Leave** while the frame has the focus; it does the same |
| Out of a page that holds Tab itself | keys pressed in a page of another site never reach the app, so neither Esc nor F6 can work there. Leave Tabula and come back (Alt+Tab, Cmd+Tab): when the window becomes active again after a frame had the focus, the app selects the block, not the frame. This works for every page (the page looks at `document.hasFocus()`, no key needed). The help text of the block says so |
| A page that grabs the focus | if a frame gets the focus without Enter and without the pointer over it, the focus goes straight back to where it was. With the pointer over it, it needs a press as well (Windows). The web view reports presses in the note and in a frame alike, for 5 s: so within 1 s of a letter typed in the note no frame gets the focus. A site that takes it once without a press is shut (`inert`) until the note is left: the focus is back after about 30 ms (a letter typed in that moment goes to the site), and the next press on it comes to the app, which brings the student in, and only the one after that reaches the site. The same holds for a site in which the student has been, for 5 s after every press in Tabula; before the first visit the web view itself keeps a site from taking the focus (Chromium). A site that takes it a second time without a press is closed to its card, with "This page kept taking the keyboard, so Tabula closed it." and **Load**: giving the focus back is not enough, because the keys then sometimes still go to the site (seen). The players of the known video sites are not shut, so that one press pauses a video |
| Links that open a window | only after the student entered the frame, one for each press in it (macOS: for each entry); the rule is in SECURITY §4.2. Held back, the bar shows "This page wants to open *host*" with Open and Not now, so no link is dead |
| Names | the block is a group "Website: *title*, *host*" or "Video: …"; the frame's `title` is the same; "Checking…", the refusal lines and "You're offline" are announced politely. Everything in the bar is also in the context menu |

#### Elsewhere

Search finds title and address. Read aloud skips the block. **AI features get neither the page nor the block.** Export: §7.2. Copying to another program gives a link.

### 2.5 Pictures and files in the page

Owner, 2026-12-31: pictures "placed there in the document and shown there"; a file "lays there" also when it is not supported. Both blocks hold an attachment ID and how it is shown, nothing else about the file ([DATA_MODEL.md](DATA_MODEL.md) §3.6, §3.7c). Look and every state, approved by the owner on 2027-01-01: [DESIGN_SYSTEM §8.26](../DESIGN_SYSTEM.md#826-pictures-files-and-embeds-in-a-note). **Built** (N13, 2027-01-01, [review](../reviews/2027-01-01-media.md)). Open: a record that cannot be read says "Waiting for sync" and has no "Try again"; a note that is only read shows no pictures or file names; "Waiting for sync" is not announced. A description is stored however its popover is closed, Esc throws it away; discarding a changed working copy asks first.

| | Picture (`image`) | Any file (`fileAttachment`) |
|---|---|---|
| Ways in | drop, paste, `/image`, Insert | drop, paste, `/file`, Insert |
| Which block | a kind the web view shows: PNG, JPEG, WebP, GIF, AVIF, BMP, SVG. Always through `<img>`, never put into the page, so nothing inside an SVG runs or loads | everything else, and a picture chosen with `/file` |
| Shown | in the page, upright by its EXIF note; `width` in percent by dragging the side handle or from the menu; alignment; alt text from the menu ("Describe this picture"); caption below | card: icon by kind, name with its real ending, kind, size. A sound has its player inside the card; a video stands by itself, with a line for name, kind and size below it |
| Click | selects: bar and handles appear. **Double click: larger in the page area** (also in the menu) | on the card selects; **Open** or a double click opens (below). In the player it does what the control says. Menu: Open, Show in folder, Save a copy |
| Alignment | left, centre, right | **none**: a file has no such attribute, so a card fills the column and a smaller video stands at the left |
| In a table cell, under a homework title | yes | no |

- **Width:** whole percent, 10–100, written once when the drag ends; while dragging it catches at 25, 50, 75 and 100. In a table cell the cell takes the place of the text column; in a list, toggle, quote or callout the width is of the room inside it. "Natural size" removes the value. A picture that would stand higher than 640 px gets, when it is put in, the `width` that makes it 640 high (3:4 in the full column: 75 %). "Natural size" removes it.
- **Side by side:** two pictures stand side by side only in the cells of a table (owner, 2027-01-01). A row of pictures would be a new block and a new schema number.
- **Replace** (pictures): the same block gets another picture. The dialog offers only kinds the page can show, and refuses one above 100 megapixels with the reason. The new file is copied in as its own attachment; only when its row exists does **one undo step** change `attachmentId`. Alt text, caption, width and alignment stay. The old picture stays until then, and when the copying fails or is cancelled. The old file is kept for undo and history like that of a deleted block; marks made on it stay with it (DATA_MODEL §3.6a). Not offered for a picture made by AI, because the block would go on saying so.
- **Keys** for a selected picture, file, sound or video: [SHORTCUTS.md](SHORTCUTS.md) §4.
- **A paste with picture bytes** (a screenshot, "Copy image" in a browser) uses the bytes, also when the clipboard has HTML with a single `<img>` beside them. A picture that is only named by an address in pasted HTML is not fetched; its alt text stays.
- **Caption** (pictures only): one line of plain text under the picture, at most 500 units, in the soft text style, wrapping, aligned with the picture. "Caption" in the bar or the menu opens a field with "Add a caption"; Enter or leaving the field stores it as one undo step, Esc cancels, an empty field removes it. Search finds it; a screen reader reads it as the picture's caption, beside the alt text. The label "Made by AI" of an infographic is not the caption: it stays, and a caption stands below it. Files have no caption. Captions are not spell-checked in M1.
- **Several files at once** make several blocks in their order, in one undo step. A drop between blocks inserts there.
- **HEIC, and TIFF on Windows:** a file card, until the converted preview (`imagePreview`, documents stage) exists. The block is then still a file card; "Turn into picture" comes with the preview.
- **How bytes arrive.** `/image` and `/file`: Rust opens the dialog and copies the file itself. Drop and paste: the page has the bytes but no path; it hands them to Rust in pieces of 4 MB (begin, piece, finish, cancel). Rust hashes while writing to a temporary file, renames, and writes the attachment row. **The block is inserted only when the row exists**; until then a placeholder with progress and Cancel, which is not in the document. It stands in its final place at its final size; of a picture the page shows the picture itself, from the bytes it has. A refusal stands there too, with one reason and Dismiss, and goes when the note is left. Closing the note cancels; leftovers are deleted at the next start.
- **A file that is not here yet keeps its place.** For a picture, or a video this computer can play, the placeholder has the final size: the shape from `pixelWidth` and `pixelHeight` of the attachment record (DATA_MODEL §3.6), the width by the same rules as the file itself (`width` in percent, else the natural size, at most the column; a video without `width` at most 480 px high). So nothing jumps when it loads. Without the two values: as wide as `width` says, else the column, in the shape 16:9; then the page may move once. Everything else has the size of its card. The same place is kept while a file that is here is still loading. A picture that has more than 100 megapixels by these two values gets the place of a file card instead, because it will be one.
- **Limits:** 2 GB per file on the computer: "3.4 GB. A file can have at most 2 GB. Shorten it, or paste a link to it." An empty file: "This file is empty, so there is nothing to keep." A folder: "This is a folder. Drop the files inside it instead." A full disk leaves nothing behind: "There is not enough space on this computer. Nothing was copied." A picture above 100 megapixels gets a file card with the reason under it, so does one above 200 MB and an SVG above 10 MB. Pictures load only near the visible part (one of 100 megapixels takes about 400 MB while shown).
- **The file stays as it is.** Nothing is taken out of a picture, also not the place where it was taken, neither in the store, nor in sync, nor in "Save a copy" and exports. Only a copy sent to AI loses it ([PRIVACY.md](PRIVACY.md) §2).

**Opening a file.** Inside Tabula: pictures, and sound and video in the note, from M1; with the documents stage PDF, slides (`.pptx`), spreadsheets (`.xlsx .xlsm .xls .xlsb .ods .csv .tsv`), text and code files ([research](../research/2026-12-30-documents-and-ink.md) §19.1). **Everything else, and until then these too, opens in its default program**, from a working copy; Tabula asks once per file before programs, scripts and shortcuts only: a system dialog with Cancel (which has the focus), Show in folder and Open ([SECURITY.md](SECURITY.md) §5, §5.1).

**Sound and video files need no further node.** The card shows a player when the web view can play the file; this is a rule of display, not stored:

| | |
|---|---|
| Decided | on each device when the card is drawn: `canPlayType` for the type in the attachment record is not empty, and the player reports no error. Else, or after an error, the plain card. Nothing is stored |
| Sound | play, pause, position, speed. Windows: MP3, M4A, WAV, FLAC, Ogg (reported by headless Edge). macOS: the same (A); Ogg from Safari 18.4 on macOS 15.4 ([WebKit](https://webkit.org/blog/16574/webkit-features-in-safari-18-4/)) |
| Video | the first picture, play, position, volume, full screen, in the shape of the video; the controls lie on the picture. **Resized like a picture** (side handle or menu), stored as `width` in percent of the width the block has; without it natural size, at most the column and 480 px high. If the same file is a card on another computer, `width` is ignored there and kept. Windows: MP4 with H.264, WebM. HEVC and `.mov`, the usual iPhone video, were reported as not playable there: card. macOS: MP4 and MOV with H.264 or HEVC, WebM (A, no Mac tried) |
| Loading | only the head of the file, when near the visible part; never starts by itself; stops when the note is left |

No separate subtitle files in M1. What this rule cannot do: "card instead of player" cannot be remembered; that would need an attribute.

### 2.6 Formulas: the formula box

Built (the LaTeX field 2027-01-01, the visual field 2027-01-02). The box holds, from the top: the tabs **Visual** and **LaTeX**; a row of structure buttons (fraction, power, index, square root, n-th root, brackets, sum, integral, limit, vector, 2 × 2 matrix, chemistry); symbol groups (Basic, Greek, Sets, Arrows, Geometry) with one row of symbols; the chosen tab's field; "In the line of text", Cancel and Insert (Save for an existing formula). Visual is the default; the last choice is remembered on this computer. The note stores only `latex` in `inlineMath` or `blockMath`, whichever tab wrote it.

**Visual.** The formula is edited as it will look. The field is the open-source MathLive (`mathlive`, MIT), loaded when the box first opens; its LaTeX mode, menus, on-screen keyboard and sounds are off. No inline style reaches the page's markup ([SECURITY §4](SECURITY.md#4-content-security-policy-proposed)).

- A button acts on the field: its piece appears with the caret in the first empty place; a selection becomes the argument described below. Empty places are dashed boxes, the place being edited is tinted, and the button of the piece around the caret is marked.
- **Chemistry** is different here: a switch for upright letters (`H`, `_`, `2`, →, `O` gives `\mathrm{H_{2}O}`). MathLive shows `\ce{}` but treats it as one piece that cannot be typed into; such a formula keeps its `\ce{}`, and its inside is edited in the LaTeX tab.
- `/` makes a fraction of what stands before it, `^` a power, `_` an index. `*`, `+-`, `<=`, `>=`, `!=`, `->` and the names of functions (`sin`, `log`, `tg`, …) become what they mean. Keys are read by their character, so a Slovak or German keyboard works too.
- The decimal sign is the one of the note's language (its first language, else the app's): in a Slovak note `3,5/2` is three and a half over two, stored as `\frac{3{,}5}{2}`. A comma with anything but a digit after it separates: `(3, 5)`, `f(3, x)`. A space leaves a power or an index and does nothing anywhere else.
- Pasted text over 4,096 characters or nested too deeply is refused before it goes in, with a message.
- Tab goes to the next place and after the last one to the next control; Shift+Tab goes back. The arrows move through the formula. Enter inserts, Escape leaves everything as it was. Backspace on the last character of a place leaves the empty box.
- What comes out is written as the buttons of the LaTeX tab write it: `\frac{3}{4}`, `x=\frac{-b\pm\sqrt{b^{2}-4ac}}{2a}`, `\int_{0}^{1}x^{2}\,dx`.
- A screen reader gets the field's name and hears where the caret is ("end of numerator"); MathLive says this in English only.

**Between the tabs** there is one formula, as LaTeX. Opening the visual field or looking at it changes nothing: the text is rewritten only when something is edited there. When the field would change or lose anything, the box stays on (or opens on) LaTeX and says so. The test for that: KaTeX must draw the same from what went in and from what the field gives back. Refused today, among others: `\boldsymbol`, `\pmb`, `\middle`, `\tag`, `array` with `\hline`, unfinished LaTeX, and every command that reaches out of the formula (`\href`, `\htmlStyle`, …), which cannot be pasted into the field either (it says so). A formula wider or much higher than the field scrolls inside it.

**LaTeX.** The field with marked braces, its preview and one line of help.

- A button writes its piece at the caret (chemistry: `\ce{}`), with the caret in the first empty place. A selection becomes the first argument and the caret goes to the second. Three differ: for Power and Index the selection is the base; for the n-th root it is what stands under the root and the caret goes to the degree; for sum, integral and limit it is the body and the caret goes to the first limit. Ctrl+Z in the field takes a button’s piece back; when a selection was replaced, a second Ctrl+Z brings the selected text back (seen with simulated keys; to be confirmed on a real keyboard).
- Tab goes to the next pair of braces (and, in an integral, to the integrand before `\,`), Shift+Tab to the one before; where there is none further, Tab leaves the field as usual. Enter saves from the field, Escape leaves everything as it was.
- The command and braces of the piece around the caret are marked behind the text.
- A formula that cannot be shown yet says so in one line instead of an error.
- Each row of buttons is one Tab stop (arrows, Home, End).
- Code: `editor/FieldForm.svelte`; LaTeX: `editor/formula-input.ts`; visual: `editor/VisualField.svelte`, `editor/formula-visual.ts`.

## 3. Toolbar

One row, always visible, styles first, no ribbon tabs (grouping informed by O: word; no code or icons reused).

| # | Group | Contents | Active indicator |
|---|---|---|---|
| 1 | History | Undo, Redo | disabled when the stack is empty |
| 2 | Block style | Text, H1, H2, H3, Quote, Code | shows current type; "Mixed" for a mixed selection |
| 3 | Text | B, I, U, Strike, Highlight, Colour, Clear formatting; More: sub, super, inline code | pressed + `aria-pressed`; mixed selection = not pressed |
| 4 | Lists | Bullets, Numbers, To-do, Outdent, Indent | pressed for current list type |
| 5 | Align | Left, Centre, Right | one pressed; none if mixed |
| 6 | Insert | Table, Link, Image/File, Website or video, Formula, Divider, Callout, Homework ("Make homework" when text is selected) | — |
| 7 | End | Read aloud (§2.3), Find, Export/Print | pressed while reading |

**Disable rules** (one `isEnabled` per command, using editor `can()`; disable rather than hide, with a tooltip naming the reason):

| Selection | Disabled |
|---|---|
| Caret/selection in code block | all marks, alignment, lists, formula, homework, callout |
| Math node or image/file selected | marks, block style, lists (align stays for images) |
| School, quiz, page, audio, file or embed block selected | marks, block style, lists, align |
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
| Word and Excel paste (text with tabs but without HTML goes into one cell; later) | HTML paste (A: partial) | clean-up of Office HTML, fixtures | PROPOSED include: text, grid, spans, bold/italic. Untested | no formulas, fonts, borders, Excel formats beyond shown text | paste fixture by keyboard, check spans | one undo removes whole paste |
| Rich content in cells | cells accept blocks | restrict schema: paragraphs, lists, to-dos, math, image, code | PROPOSED include; no headings, tables, school, quiz, mind map, page, audio, file or embed blocks in cells | GFM flattens to one line or HTML | build list + formula in a cell | undo steps stay inside cell |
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

### 5.5 How a table survives two devices

A row is a list of cells. A column added on one device and a row added on the other meet in a row that is one cell short. Which cell is missing says the attribute `column` ([EDITOR_SCHEMA §2](EDITOR_SCHEMA.md#2-nodes), approved by the owner 2027-01-01): the same in all cells of a column. Cells without it count by their position; before the first command that changes rows or columns the editor gives them one, in a step that undo leaves alone. A cell's `blockId` is an ID like every other and never changes.

After a change that came from outside (another device, undo) the editor puts each cell back in its column, fills gaps with empty cells and lets a merged cell reach over what was merged into it. The result depends on the table, so every device arrives at the same one. It is stored with the next thing that happens in the note; if two devices store it, the second copy is recognised and dropped. Of two copies of one block the one with more words stays; if each has words of its own, the first stays and recovery offers the others.

| Both change one table apart | Result |
|---|---|
| insert column, insert row | every cell in its column; the new row gets an empty cell in the new column |
| delete column, insert one row | the column stays deleted. If something was written into it in the new row, it stays, empty elsewhere. Several rows added at once bring it back empty |
| merge, insert or delete a row or column through it | the merged cell covers what is left; a cell with words in between ends it there |
| the same merge, or header row, on both | once |
| delete a row or column, merge, switch a header; typing in those very cells | the typed text is gone from the table and **offered as recovered text** |
| paste over cells, clear them or colour them; typing in them | the typed text stays |

Evidence: `apps/desktop/tests/tables.test.ts` and `tables-review.test.ts`, read with the real check in `crates/tabula-notes/tests`.

**Where merging and colours are** (owner, 2027-01-01). Merge and Split stand first in the menu of the cells (right click, Shift+F10, or the table button of the toolbar, which opens this menu while the caret is in a table), in the menus of the row and column grips, and in the block menu. "Colour" there paints the selected cells, the row, the column, the header row or the whole table, each in one undo step. In a table "insert above" and "insert below" of the block menu say **Insert row above / below** and add a row; a line around the table is made with "+" or the arrow keys.

**Widths** stand in the cells of the first row. Changing them writes one row, whatever the size of the table.

**Large tables** (above 400 cells): the columns are equally wide until their widths are set, and do not follow the text, because every letter would otherwise measure the whole table. Without merged cells, rows out of sight are not drawn. Rows are always as high as their text.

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

**Built: print and PDF** (2027-01-02, `formats/print.ts`, `crates/tabula-print`). Ctrl+P, "Print…" in the page's menu, the note's panel and the palette open the system's print dialog; "PDF" in "Export as…" writes a file without it. Both print the same pages. "Paper and margins…" chooses A4 or Letter (first by the system's region) and the margins (normal 20 mm, narrow 12.7 mm, wide 30 mm); the choice is kept on this computer. No sheet comes up before each export.

- **How the page is made.** The HTML export (§7.4) of the note is put into the window's own page, in a shadow root, so neither the app's styles nor those of the export reach each other. It is never on the screen; with `print` media it is all there is. It is a copy: the student can go on writing while a PDF is made (a note of 10,000 blocks, 458 pages: 6 s, of which the window stands still for 2.5 s). It goes when it was printed. On macOS it stays, hidden, until the next one: nobody has seen yet when `afterprint` comes there.
- **Layout.** White paper and black text in every theme; the title first; toggles open, hidden cue answers shown; addresses after the words of a link; a website as title and address; a file as its name. Cell colours and highlights are printed.
- **Breaks.** A header row (or header rows that merged cells join) is repeated on every page; rows that a merged cell joins stay together; headings stay with what follows; pictures, formulas, code and callouts are not cut. What is taller than a page is cut all the same, except pictures: they are made smaller, and leave room for a heading before them.
- **Long formulas** (`formats/fit.ts`) cannot be scrolled on paper. One that is wider than its place is broken before its signs and after commas; what has no such place (a fraction, a matrix) is made smaller. Below half its size the closing message names it.
- **Direction** of a paragraph, heading or toggle follows its text, as in the editor.
- **Size.** The PDF goes from the web view through the page to `export_file` as base64 and is not unpacked on the way (tried to 188 MB). Pictures of over 200 MB together, or a PDF over it, are refused with the message of every export; printing has no such limit.
- **While the print dialog may be open** no other export or print starts, for at most two minutes.
- **Not built:** headers, footers and page numbers; a preview of our own.
- **macOS:** the code is written and type-checked, **never run**. WebKit makes no paged PDF without its print operation, so "PDF" opens the print dialog there and says to choose "Save as PDF".

## 7. Document formats

**Committed scope: Markdown import and export, and export as Word (DOCX), plain text and HTML (owner, 2027-01-02; §7.4). PDF and printing: §6. DOCX import stays a recommendation.** Native database + lossless `.json` export is the backup format; Markdown and DOCX are interchange.

### 7.1 Recommendations

| Format | Recommend | Effort | Libraries (licence) | Fidelity limit |
|---|---|---|---|---|
| Markdown import/export | **Committed (v1)** | M | `@tiptap/markdown` (MIT, tagged Beta) with custom serialisers; fallback `prosemirror-markdown` (MIT) (O: formats) | table below |
| PDF export | **Committed** (owner, 2027-01-02), built on Windows; macOS through the print dialog | S | the system's web view (§6); alternative Typst (Apache-2.0), L | pagination differs per OS |
| DOCX export | **Committed** (owner, 2027-01-02) | M; L with native equations | own writer (`formats/docx.ts`, `zip.ts`); no package | equations are LaTeX text; Word equations come later |
| HTML export | **Committed** | S | own writer; KaTeX writes MathML | folding kept; attached files by name |
| Plain text export | **Committed** | S | own writer | words and structure only |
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
| Image, file | copied to an `assets/` folder, relative link | files imported, new attachment ids; remote URLs stay links | ids change; a caption is written as a paragraph below the picture and comes back as one |
| Website or online video | a paragraph with a link: title, else the address; the full address in PDF and print | a link; **no embed recreated** | page or card, height |
| Simple table | GFM | GFM | alignment only |
| Merged or multi-paragraph table | HTML `<table>` fallback | allow-listed table parser | widths, colours |
| Homework, exam, flashcard, lesson chip | readable text resolved from the row (e.g. `- [ ] Read ch. 3 (due 2027-02-10)`) | plain text or to-do; **no row recreated** | link, ids, review state |
| Quiz | questions, options and answers as lists | plain lists; **no quiz recreated** | rows, attempts |
| Mind map | nested list | list | the drawing |
| Cue and notes | the question in bold, the notes below | paragraphs | the two columns |
| Page link | its title (named as lost: where it led) | text | id |
| Lesson recording | link to the exported transcript as text | link or file | states |
| Document | link to the original file | file | marks and handwriting |
| Handwriting | PNG image | image | strokes |
| Page break | `<!-- pagebreak -->` | same | non-standard |
| Learning page | separate HTML file in `assets/`, **with its security policy inserted**, linked | a link or file; **never recreated as a page block** | frame label, signature use |
| Audio; infographic | MP3 and transcript; PNG with its "Made by AI" caption | ordinary file and image | link to sources |
| Block ids, comments | dropped | — | yes; backlinks rebuilt from titles only if unambiguous |

Export warns once, listing what this page will lose.

**Known limit of this step:** import does not read the files beside a Markdown file (`assets/` or any other folder). The system dialog gives the app that one file, and reading its neighbours needs rules of its own (which paths, what may leave the folder); until then a relative picture or file link comes in as its words and path.

### 7.3 Round-trip loss examples (A: from how the libraries work; turn into fixtures)

| Feature | DOCX out → back | Markdown out → back | PDF (one way) |
|---|---|---|---|
| Merged header "Readings" | spans mostly kept; widths, shading lost | kept only via HTML fallback | kept visually |
| `$v = d/t$` | returns as plain text, or vanishes if exported as Word math (mammoth drops it) | survives | image of math; not editable |
| Callout "Exam tip" | 1-cell table or plain paragraph; kind lost | survives with `[!note]` convention | kept visually |
| Toggle "What is a tide?" | heading + body; folding lost | survives as `<details>` | printed expanded |
| To-do | ☐/☒ characters, plain list | survives | kept visually |
| Homework block | static text; task link lost | static text; task link lost | static text |

### 7.4 Word, plain text, HTML and PDF out

One list (`formats/ui.ts`) feeds "Export as…" in the page's menu and the palette; Rust's `export_file` writes every kind. The title of the note is the first line. The message afterwards names every loss. A long export says that it runs; a failure says its cause (file open elsewhere, over 200 MB, disk). In Word a turned phone photo is drawn upright, no picture is narrower than its room allows, and the finished document is checked (sizes above zero, every relation there) before it is written. Word and HTML keep only `https:` and `mailto:` addresses and name the others.

| Block | Word | HTML (one file, no script, nothing loaded) | Plain text |
|---|---|---|---|
| Headings, paragraphs, marks, links | heading styles, real formatting, colours | elements | lines; a link is its text and the address |
| Lists, checklists | Word lists from their start; ☐ ☒ | lists with disabled checkboxes | markers, numbers, `[ ]` `[x]` |
| Toggle | Heading 4 and its body (folding lost) | `details`, open | title and indented body |
| Table | header row, merged cells, cell colours, widths | `colspan`, `rowspan`, colours | rows with `\|` |
| Picture | inside the file at its width, with caption; WebP, AVIF and SVG drawn as PNG | inside as a `data:` address | its name |
| Code; formula | monospaced; LaTeX text (named) | `pre`; MathML | as it is; LaTeX |
| Callout, quote | indented with a bar | `aside`, `blockquote` | indented, `>` |
| Cue and notes | table of two columns | two columns | one below the other |
| Website, video | a link | a link and the address | title and address |
| Attached files, recordings | name (named) | name (named) | name (named) |
| Homework, exam, chips, other blocks | readable text (named) | readable text (named) | readable text (named) |

PDF is the HTML column on paper (§6), with the address of each link in the text. Lost and named: folding, live websites and videos, the content of files. It is made first, then the save dialog asks where, as for every format.

## 8. Hazards and rules

| # | Hazard (O: CRDT unless noted) | Rule |
|---|---|---|
| H1 | Opening a note with node types an older app lacks **deletes them and syncs the deletion**; unknown marks drop text | Check the gate **of each part** (DATA_MODEL §3.6a) **before creating the editor**: engine and highest schema version on the operations and snapshots of that part, computed in Rust; never a synced page field ([ADR-0003](../adr/0003-editor-persistence-and-authority.md)). The **main part** newer → the note in the read-only view + update prompt, no operation written. Another part newer, for example one drawing → only its block is closed, the text stays editable. Bump the schema version for any new node, mark **or attribute**. A placeholder "unknown block" inside the live editor is not sufficient protection |
| H2 | Seeded default content duplicates or wipes on sync | Never write content on open, including "Open notes" and daily notes (metadata rows are allowed, §2.1); empty note stays empty |
| H3 | Edit before the binding is ready | Editor is non-editable until the binding reports ready |
| H4 | Paid Tiptap packages in a public repo | Banned: the whole `@tiptap-pro/*` scope and paid Pages, Conversion, AI/AI Toolkit, Comments, Snapshots, Paste handler, Diagrams, Whiteboard, Footnotes, Notion-like and DOCX editor templates; no copied template source. CI fails if `@tiptap-pro` or `registry.tiptap.dev` appears in any `package.json`, lockfile or `.npmrc` |
| H5 | KaTeX 0.19.5 is outside `extension-mathematics` peer range `^0.16.4 … ^0.18.0` (O: reg) | Pin KaTeX **0.18.x** for now, because the Tiptap mathematics extension's peer range ends at ^0.18; revisit when it widens (one exact version). Bundle woff2 fonts locally; `trust:false`, `throwOnError:false`, finite `maxExpand` |
| H6 | Hostile pasted or imported HTML | Keep only schema-known nodes, marks, attributes; strip scripts, handlers, iframes, forms, SVG, styles outside allowed formatting, unsafe link schemes, remote images ([SECURITY.md](SECURITY.md)). An `iframe` stays stripped although embeds exist: `embedBlock` has no parse rule, so only an address and the student's choice make one (§2.4). Copy puts no internal ids on the clipboard for other apps |
| H7 | Broken or leaked file paths | Attachments referenced by id only; missing blob → placeholder with name and Retry |
| H8 | Unmaintained binding (y-tiptap on Yjs 13) | Pin versions; upgrades re-run the M0 suite |
| H9 | "Saved" shown too early | Show only after the database commit is acknowledged |
| H10 | Inline code excludes other marks by default; code on one device and bold on the other then merge into invalid text, and later commands fail (spike) | Inline code allows other marks (`excludes: ''`) |
| H11 | An emoji cut between its two UTF-16 halves makes two Yjs replicas differ (spike; no editor command did it) | Every position our code computes (find and replace, AI edits, import) is moved to a whole character |
| H15 | Two valid edits on two devices can together break a content rule; the binding then deletes the whole element and syncs that | The rules of [EDITOR_SCHEMA.md](EDITOR_SCHEMA.md) §2.1. The binding's option `onInvalidContent` keeps the shared text instead, but local edits are then **not** written: if it is used, the editor must be locked at once and say so (H9) |
| H12 | Tiptap's trailing-node helper writes a paragraph into every note that ends with another block | Switched off |
| H14 | A link address or any other single text attribute longer than 4,096 UTF-16 units is refused by Rust's check on other devices, and that device's later operations then wait behind it (fourth review of the notes crate) | The editor caps every text attribute at 4,096 units when it is typed, pasted or imported, and says so; a longer address is not stored. Test with a pasted ordinary address of 5,000 characters (Tiptap already drops `data:` addresses, so those test nothing) |
| H13 | A block, attribute or mark that Rust's allow-list does not know is refused when it arrives from another device ([ADR-0003](../adr/0003-editor-persistence-and-authority.md)) | Change [EDITOR_SCHEMA.md](EDITOR_SCHEMA.md), the Tiptap schema and the allow-list in the same commit; a test compares all three |

## 9. Test plan

Automated unless marked manual. Performance thresholds and hardware: [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) §3.

| Area | Procedure | Pass | Milestone |
|---|---|---|---|
| Long documents | seeded fixtures 1k, 3k, 10k blocks; open, 200 keys at start/middle/end, scroll, select-all, paste 500 blocks, find, undo | matrix §3 targets; 10k text identical after save/reopen. M0 result: typing misses the target at 10,000 blocks and is at the limit at 3,000. The way forward is an open owner decision ([ARCHITECTURE §9](../ARCHITECTURE.md#9-performance-design)) | M0 (measure), M1 |
| Cross-block selection | select from mid-heading through list, toggle, table into code, by Shift+arrows and drag; bold, delete, undo | no orphan nodes; `doc.check()` passes; undo restores exact JSON | M1 |
| Clipboard | copy/cut/paste within a page, across pages, to and from fixture Word/Excel/web HTML and plain text; manual on each OS | structure and text kept per §4–5; new `blockId`s; hostile fixture leaves nothing executable | M1 |
| IME composition | manual: Slovak dead keys and a CJK IME in paragraph, table cell, slash menu, toggle summary; a remote edit arrives mid-composition | no duplicated or lost characters; composition not cancelled; shortcuts and input rules do not fire mid-composition | M0 |
| Keyboard only | manual walkthrough: insert every family via `/`, move a block, edit a table, leave the editor | no mouse needed; no focus trap; visible focus | M1 |
| Attachment availability | delete the blob; sync a reference before its blob; open offline | placeholder, no crash, reference kept; image appears when blob arrives; with `pixelWidth` and `pixelHeight` nothing below it moves then (a photo turned by EXIF, a rotated video, with and without `width`), without them the place is 16:9 | M0, M1 |
| Pictures and files | drop, paste and pick each kind of §2.5, several at once; a screenshot; a 2 GB file; cancel, close the note, kill the process and fill the disk while copying; `.py`, `.docm`, an unknown type; resize, describe and caption by keyboard (501 units, a line break, emptied again); copy into another page and purge the first; a note with 20 photos of 48 megapixels; a photo with its place, saved again | the saved file has the same hash; shown or card as in §2.5; no block without a row, no row without a file; undo is one step; the copy still opens | M1 |
| Sound and video files | each format of §2.5 on each platform; a file with a wrong ending; a damaged one; a video resized, reopened, and opened where it is a card | player or card, never an empty box; nothing starts by itself; seeking works in a 1 GB file | M1 |
| Embeds | a local test server that answers with each header case of §2.4 (none; `deny`; `sameorigin`; two values; an unknown value; `frame-ancestors` with `*`, `'none'`, a list, `https:`; both headers; report-only), redirects, no answer, a PDF; every address form of the table, and near misses (`youtube.com.example.org`, an `ID` of 12 characters); offline; undo and redo; the setting; closed toggle, hidden window; a page that holds Tab and one that grabs the focus; a file dropped on a frame, slowly and straight from outside, and a height dragged across it; a wrong certificate; a small compressed answer that unpacks to 1 GB; titles in windows-1250 and in an unknown character set; the merge cases of EDITOR_SCHEMA §2.2; hostile HTML with `iframe`, `embed` and look-alike attributes. Manual: a real YouTube and Vimeo video on each platform | the view of §2.4; no request before the choice, none later without the student; focus always gets out; no pasted HTML makes an embed; the video plays | M1 |
| Crash recovery | kill the process at 200 random points while typing and during table commands | database opens; every acknowledged operation present; at most the last unacknowledged batch (~100 ms) lost | M0 |
| Offline reopen | fixture with all families, network off, restart | editor JSON identical; KaTeX fonts and images render; no network request | M0, M1 |
| Undo ownership | local, remote, local edits; undo twice | only local edits revert | M0 |
| Schema gate | older build opens a newer note | read-only view; zero operations written | M0 |
| Every block | the fixture and paths of EDITOR_SCHEMA §6 | unchanged on every path | M1 |
| Reserved blocks | in the M1 build: move, copy, delete and undo each block whose feature comes later; edit the text around it; copy, duplicate, cut and paste an `inkBlock` in the note and into another | attributes and content unchanged; the note stays editable; never two blocks with one `inkId`, the lines of EDITOR_SCHEMA §4 appear | M1 |
| Tab | in text, in a list, in a cell, in code, in code in a cell, with one line and several selected; Escape, then Tab | the focus stays in the text until Escape; nothing selected is replaced | M1 |
| Tables | §5.4 plus one test per command × undo × reopen; merge and split from every menu; colour of cells, row, column, header row and table | as §5.4 | M0, M1 |
| Markdown | export → import golden fixtures | only the losses listed in §7.2 | M1 |
| Spellcheck | fixtures per language (right words, wrong words, diacritics, a two-language note, code, formula, link); decorations through edits, remote edits and undo; personal list; the 96-letter Hungarian word and other hostile words; a killed worker; only visible and changed blocks checked in a 10,000-block note; every pack state (§2.2); a test-only hang and stack overflow, and a word of at most 40 letters that exceeds the time limit; the load limit; the worker's start (second instance, no window or console) and end (app exit, update while hanging); network off. Manual: [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) §6.2 | §2.2: nothing marked in excluded text; zero operations and undo steps; no hostile word blocks typing or closes the app; no request except a started pack download | M1 |
| School blocks | both homework paths incl. Esc, delete, undo, copy, missing row, export | rules of §2 | M2 |
| New node schema | fixture with quiz, mind map, page, audio, AI image and `aiMade` blocks: save, reopen, undo; open in a build with an older schema | exact JSON; older build is read-only and writes nothing | M0, M1 |
| Quiz and mind map blocks | insert by slash, delete, undo, copy; edit the outline; offline edits on two devices; export | drawing matches outline; quiz rows kept; no network on the device path | M2 |
| AI attachment blocks | missing file or record, Free and Pro view, export, offline reopen | placeholder, no crash; no request sent without Send; exported page carries its policy. Frame tests: AI_STUDY_TOOLS §5.5 | M3 |
| Read aloud | read note and selection; edit and receive remote edits while reading; keyboard only; language without a voice; network off after download | highlight stays on the spoken sentence; zero operations and undo steps from reading; control hidden; no system voice used; no network request | M2 |

**Pictures and files, tested on Windows in the built app (2027-01-01):** drop, progress, leaving the note while copying, undo, copy into another page, purge with a changed working copy, widths, bar, caption, description, larger view, video controls, 20 photos and 50 pictures in a note. Landing 500 ms (Faster 320 ms, None 0; only the default was run), a size from the menu 200 ms, the catch 80 ms. **Not tried:** real dialogs, a real drag from the file manager, opening in another program, a USB stick, macOS, a screen reader, a 2 GB file.

## 10. Owner selects (summary)

The recommended defaults were accepted with the P1 package (2026-12-30, [DECISIONS.md](../DECISIONS.md)); the schema contains exactly what they need. Later owner decisions on Word files and export formats replace the last rows of this table.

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
