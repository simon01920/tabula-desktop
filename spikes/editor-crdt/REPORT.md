# Editor + CRDT validation spike (W8, M0)

Run on 2026-12-30. Question: is Tiptap 3 with the Yjs format (Yjs in the WebView, `yrs` in Rust) safe to build the notes editor on? Tests and criteria: [ADR-0001](../../docs/adr/0001-crdt-engine.md). This folder is disposable; `crates/tabula-notes` is kept.

## Verdict

**The stop rule is not triggered on Windows: T2, T10, T11 and T12 pass.** Loro does not need to be tried before M1. An independent review re-ran these tests and agrees.

**macOS was not tested. T2, T10, T11 and T12 must pass there, in WKWebView, before the note format freezes.** If one fails, the stop rule applies again.

T10 and T11 passed only after fixes made during the spike:

| Test | Failed at first because | Fix, now in place |
|---|---|---|
| T11 | `yrs` 0.28.2 kept operations "pending" although everything had arrived, and hid their text: 3 of 40 notes | `drain_pending` in `crates/tabula-notes` |
| T11 | operations given to an open editor before what they depend on: 15 of 40 notes ended different | `Replica` in `crates/tabula-notes` holds an operation until everything its writer had seen has arrived. **Needs a new field on each operation** |
| T10 | Tiptap's block-id extension gives random ids to repaired table cells, so two devices show different documents | own 25-line block-id extension |

**T6 and T7 fail, as expected.** Typed text is lost in concurrent merges, moves and joins. The recovery prototype listed the lost text in every scripted case, **but it is not complete**: see "What lost-text recovery misses".

## Results

All tests ran in the real WebView2 unless the row says native. "Pass" means the ADR criterion was met.

| # | Result | Numbers | Evidence in `results/` |
|---|---|---|---|
| T1 | **PASS** | 5,000 key presses through the browser's input pipeline, app killed, reopened: JSON identical, opening wrote nothing. "Saved" shown 50 times, never before the commit. Also passes with 40 ms commits and every 7th save failing | `T1`, `T1-reopen`, `T1-reopen-faults` |
| T2 | **PASS** | 200 kills at random points: 0 acknowledged operations missing, `integrity_check` ok every time, 753 operations at the end. 386 batches lost that were never acknowledged (other tests ran at the same time, so saves queued up), 5 were already committed. Task row and operation created together: abort at 4 steps, never only one of them | `T2` |
| T3 | **PASS** | newest snapshot damaged: older one used; both damaged: 735 operations replayed; same content each time. New server epoch: nothing skipped; a client that keeps its old cursor does lose text (control) | `T3` |
| T4 | **PASS** | exact round trip in toggle and callout; row edit and row deletion show in the block; stored attributes are only `blockId` and `taskId` | `T4` |
| T5 | **PASS** | 15 table commands, each with undo, redo and reload, then undo all and redo all, then app restart | `T5`, `T5-after-restart`; with Tiptap's ids: `T5-stock-ids` |
| T6 | **FAIL** (expected) | 8 cases, 4 orders each: all converge. Text lost in 2 cases. 2 stray columns in one case (limit 1) | `T6` |
| T7 | **FAIL** (expected) | 3 move cases: all converge, no text in the wrong block. Text lost in 1 case; both devices moving a block gives two copies | `T7`, `T7-extra-*` |
| T8 | **PASS** | placeholder when the file is deleted or late, picture appears when it arrives; only the id is stored | `T8` |
| T9 | **PASS** | scripted case, plus 200 seeds with 4,000 remote insertions: undoing everything local removed none of them | `T9` |
| T10 | **PASS** after the fix above | 500 seeds, 1,000 edits per device, then 50 more each and a second merge: editor A = editor B, Yjs A = Yjs B = `yrs`; no command threw. In 115 of 1,000 comparisons the editor shows a repaired table while Yjs and Rust both hold the ragged one, which ADR-0001 accepts | `T10`; before: `T10-default-code-mark`, `T10-stock-ids` |
| T11 | **PASS** after the fixes above | 40 notes, 19,552 operations, each delivered twice in random order over 5 app starts, 4 of them ended by a kill. Operations are stored on arrival and loading holds back what is not ready. Same content as in order, nothing waiting, for closed and open notes. Control without holding: 17 of 40 notes fail | `T11`, `T11-operations`; before: `T11-before-drain-fix`, `T11-yrs-pending-native` |
| T12 | **PASS** | editor: 2,000 comparisons, 0 mismatches; emoji-heavy: 800, 0; raw Yjs calls: 6,000, 0; 560 snapshots opened in both directions. Address sanitizer on Linux (native): 0 reports | `T12`, `T12-emoji`, `T12-raw`, `T12-asan` |
| T13 | **PASS** | older app gets no bytes and no editor, log unchanged. Newer operation arriving while open: local words kept, note becomes read-only | `T13` |
| T14 | **PASS** | edit in the same task as construction: stored content and the edit both kept; only opening writes nothing | `T14` |
| T15 | **PASS on this display only** | 10,021 words, 10 tables, 1,000 keys each, on a **145 Hz** display. Key to paint p95 **6.4 ms** in a paragraph, **5.3 ms** in a table; the work alone p95 3.6 and 3.2 ms. **Not shown for 60 Hz**, see below | `T15` |
| T16 | **PASS** | hashes of all note rows equal before and after; same search results; the indexer's connection was refused 3 kinds of write | `T16` |

T12 has one extra run that **does not agree**: `T12-raw-split-surrogates`. See defect 6.

**The raw part of T12 no longer compares anything.** `tabula-notes` now has an allow-list and refuses the made-up marks and attribute values of the raw runs. The 6,000 raw comparisons above were made before that and stand as evidence for `yrs` itself; run again, the raw part only shows that the allow-list refuses content the editor cannot write. T12 therefore rests on the editor and emoji parts, and the runner reports the raw part as refused, not as passed.

### Extra probes

Key press to paint, p95 in ms (start / middle / end of the note), 200 keys each:

| Blocks | Plain | With `content-visibility: auto` | Scroll frame p95, plain / with |
|---|---|---|---|
| 1,000 | 10.7 / 12.0 / 9.2 | 6.1 / 9.7 / 5.9 | 7.1 / 7.2 |
| 3,000 | 17.9 / 14.5 / 19.5 | 17.5 / 19.2 / 24.2 | 7.2 / 27.8 |
| 10,000 | **48.0 / 89.3 / 67.1** | **44.4 / 53.9 / 53.9** | 13.9 / **83.4** |

- **10,000 blocks miss the 16 ms target by three to five times**, and 3,000 is at the limit. The CSS hint does not fix it and makes scrolling much worse.
- Opening 10,000 blocks: under 0.5 s. Pasting 500 blocks into it: about 1 s.
- Save acknowledgement with full sync on this SSD: p50 4.0 ms, p95 8.7 ms; an earlier run gave 3.6 and 4.7 (`P6-save-acknowledgement`).

"Paint" is measured from the key event to the first task after the next animation frame. It leaves out the compositor and the screen. Other builds were running on the PC. One run per setting, so read these as rough sizes, for example "50 to 100 ms" at 10,000 blocks.

**The display matters.** The time includes the wait for the next frame: up to 7 ms at 145 Hz, up to 16.7 ms at 60 Hz. **Estimate, not measured:** on a 60 Hz display the same note would give a p95 near 20 ms, over the 16 ms target, although the work per key is only 3 to 4 ms. Repeat T15 at 60 Hz, and consider stating the target as work per key, for example under 8 ms.

## What lost-text recovery misses

The prototype (`web/recovery.js`) lists characters that were alive for their writer, are gone after the merge, and were never seen by the other side. In T6, T7 and the extra cases it listed every lost word. Those cases are small. `T7-extra-loss-rate` measures loss with the prototype itself, so it cannot show a miss.

The independent review used its own markers (300 random merges):

| Finding | Number |
|---|---|
| Lost markers that were in no single entry | 97 of 759 (**13 %**). 69 were spread over two or three entries, 28 were cut and joined to other text |
| Homework blocks that disappeared **without any entry** | 390 of 1,616, in 220 of 300 merges. Images are affected the same way |
| Entries for text that is still visible, because a move copied it | 839 of 2,707 |

M1 must build:

1. Entries in the order of the writer's document, not of the CRDT clock.
2. Entries for lost blocks: homework, image, flashcard, exam.
3. No entry when the text survives next to its old neighbours.
4. Entries stored durably and offered once, with insert and dismiss.
5. The marker test above as acceptance, next to T6 and T7.
6. Removal of the second copy when both devices move a block.
7. An owner decision on the limit of 1 stray table column. Recovery does not fix that.

## Defects found, and what M1 should do

| # | Defect | Proposal |
|---|---|---|
| 1 | **`yrs` hides text after out-of-order delivery.** 170 of 4,000 random orders of real recordings; Yjs read the 3 failing notes completely (checked in Node) | Already reported and fixed upstream ([#779](https://github.com/y-crdt/y-crdt/issues/779), [#780](https://github.com/y-crdt/y-crdt/pull/780)), not yet in a release. Keep `drain_pending` until a release passes the shuffle test. A phone app that uses plain `yrs` must pass it too |
| 2 | **A mounted editor "repairs" a half-delivered note and the repair is saved.** A callout whose new paragraph has not arrived looks empty, so the binding deletes it. The review showed that **this deletion also reaches the author's own note** at the next sync. Yjs does not track what a deletion depends on | Every operation records what its writer had seen (`seen`: device → sequence number). `Replica` passes it on only when that is complete, on loading too. The editor closes its batch before it applies a remote operation. Add the field to DATA_MODEL and SYNC_CONTRACT **before** the format is frozen |
| 3 | **Merges lose text and blocks.** With random structural editing, 30 edits per device, 451 of 500 merges lost some text (`T7-extra-loss-rate`; far harsher than real use) | Build the recovery described above. It needs the `seen` field and a document kept without garbage collection. It also lists text typed into a block the other person deleted on purpose |
| 4 | `@tiptap/extension-unique-id`: random ids for repaired cells (two devices differ), duplicate ids after splitting a merged cell, and **writes when a note is only opened** (49 of 100 seeds) | Use our own `BlockId` (in `web/editor.js`): ids only on local structural edits. Readers must accept a missing id |
| 5 | Inline code excludes other marks, so code on one device and bold on the other merge into invalid text (6 of 500 seeds) and later commands throw | `Code.extend({ excludes: '' })` |
| 6 | Cutting an emoji in half (between its two UTF-16 units) makes **two Yjs replicas differ from each other** in 99 of 100 raw seeds. Not a `yrs` fault. No editor command in the tests did this | Snap every position computed by our code (find and replace, AI edits, import) to whole characters |
| 7 | Without the version gate an unknown block is deleted on opening (confirmed) | Keep the gate. Also set `enableContentCheck: true`: in the control it kept the block and made the editor read-only |
| 8 | Both devices splitting a header merged over 3 columns gives 2 extra columns; both moving a block gives two copies with the same id | Accept and offer clean-up, or store tables with row and column keys. Decide in M1 |
| 9 | Yjs and the binding create updates of their own while applying remote ones | Save every update whose origin is not "remote", not only those from typing |
| 10 | Seen once: after a kill a WebView2 process stayed half-dead and the app could not start with the same profile folder (`0x800700AA`). It did not happen in the 200 kills of T2 | On this error retry, then start with a new profile folder. Keep no user data in it |
| 11 | **`yrs` can be made to end the process.** It recurses once per nesting level: a 20 KB value or a deep element chain overflows the stack, which no handler catches. Ten bytes made the *next* call panic, 34 bytes that list one client twice corrupt memory, and 29 MB of nulls needed 4.2 GB (found by the review) | Fixed in `tabula-notes`: a reader without recursion checks the whole result before `yrs` sees it and refuses unknown content, other roots, more than 128 levels, gaps, circles, a client listed twice, and content estimated to need over 256 MiB. **The estimate is not a bound:** small allowed updates have needed gigabytes, so input from outside waits for a helper process ([ADR-0003](../../docs/adr/0003-editor-persistence-and-authority.md), KI-23). The workspace must keep `panic = "unwind"` |
| 12 | **The bytes alone cannot show that an operation is missing.** `yrs` integrates past a gap of the same device and reports nothing (found by the review) | `Replica` decides from `seq` and `seen`, and refuses a snapshot while anything waits. `Note` refuses bytes with a gap |

Also confirmed: the state vector does not change when text is deleted (unit test), so ADR-0003 is right to record coverage as `device → seq`.

## Environment and versions

Windows 11 Pro 10.0.26300, x64, AMD Ryzen 7 3700X, 32 GB RAM, WebView2 159.0.4402.78, Rust 1.101.0, Node 24.4.0, pnpm 12.31.0.

| Package | Version | Licence |
|---|---|---|
| `@tiptap/*` (core, pm, starter-kit, code, collaboration, details, list, table, unique-id) | 3.35.3 | MIT |
| `@tiptap/y-tiptap` | 3.3.3 | MIT |
| yjs · y-protocols · lib0 | 13.6.33 · 1.0.7 · 0.2.121 | MIT |
| prosemirror-tables · -model · -state · -view | 1.8.5 · 1.26.0 · 1.4.4 · 1.46.0 | MIT |
| esbuild (build only) | 0.28.2 | MIT |
| `@tauri-apps/api`, tauri, tauri-build | 2.13.0, 2.13.1, 2.8.1 | MIT or Apache-2.0 |
| yrs | 0.28.2 | MIT |
| rusqlite (bundled SQLite) · serde_json · sha2 | 0.44.0 · 1 · 0.10 | MIT · MIT or Apache-2.0 (both) |

No `@tiptap-pro` package. `tabula-notes` depends only on `yrs` and `serde_json`; everything below them is permissive. The Tauri tree contains a few MPL-2.0 crates.

## How it was run

- `build.sh` builds page and app. `node run.mjs` runs everything at full size (over an hour); `node run.mjs quick T5` runs one test small.
- `cargo test -p tabula-notes` includes hostile updates, each in a process of its own, and about 63,000 random, truncated or damaged ones. It also replays recordings of the real editor, including 100 shuffled orders each. New recordings: `node run.mjs record <folder> <seeds> <edits>`.
- `asan.sh` runs the sanitizer in WSL with a toolchain that lives only in `/tmp`.
- Windows were hidden except for T1, T15 and the block probes. Browser timer throttling was switched off by flags.
- Seeds, client ids and block ids are fixed. Kill timing and save batches depend on the clock, so T2 is not exactly repeatable.
- T5–T7 and T13 use editor commands, not mouse or keyboard. T1 and T15 use key events sent through the DevTools protocol.
- In T11 the receiving app was killed after finishing its share, not in the middle of an operation; T2 covers that.
- T10 also fails when an editor command throws. It also counts an invalid document as a failure, which the ADR does not ask for. The 6 failures of defect 5 were only that.

## Not verified

- **macOS and Windows on ARM64:** nothing ran there. WKWebView may behave differently, and `fullfsync` was not measured.
- **Input composition** (dead keys, CJK), mouse selection, real clipboard, Word and Excel paste.
- **Power loss:** T2 kills the process only. The database file itself was not damaged.
- A real server, real network, more than two devices in one test.
- Whether recovery entries are few enough to be useful to a student. Only the detection was tried.
- Memory use, slow disks and low-end PCs.
- `yrs` with garbage collection on. We never use it.
