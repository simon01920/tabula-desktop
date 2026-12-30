# ADR-0001: CRDT engine

> **Status: Accepted by the owner on 2026-12-30: option 1, the Yjs format.** The owner chose it explicitly ("Yjs engine included"). The M0 spike ran on Windows on 2026-12-30: the stop rule is **not triggered** (see [Spike outcome](#spike-outcome-2026-12-30-windows)). macOS is still open.
> The recommendation uses `yrs` **without** porting AppFlowy sync, which is outside the brief's original wording; the owner's answer replaces that wording.
>
> | Option | In the literal lock? | In one line |
> |---|---|---|
> | **1 (recommended): Yjs format** — Yjs in the editor, `yrs` in Rust, no AppFlowy code | **No** | The binding Tiptap itself maintains; two implementations that we must prove agree |
> | 2: Loro with our own fork of `loro-prosemirror` | Yes | One engine codebase; we become maintainers of the editor binding |
>
> If deferred: M0 can start on the scaffold and planner. The editor spike, and everything in M1, waits.

Date: 2026-12-29. Related: [ADR-0003](0003-editor-persistence-and-authority.md) (who owns the note), [ADR-0002](0002-sync-and-conflicts.md) (sync), [ARCHITECTURE](../ARCHITECTURE.md).

Evidence labels: **MEASURED** = run by us on 2026-12-29, or in the M0 spike and its reviews on 2026-12-30. **OBSERVED** = read at a source. **ASSUMED** = judgement or not checked.

## Context

A CRDT (conflict-free replicated data type) lets two devices edit the same note offline and merge later without a server deciding who wins. The engine choice is hard to undo: it fixes the bytes stored on every device and on the server.

**What the lock says:** "Use exactly ONE CRDT engine. Choose Loro, or choose yrs if porting AppFlowy sync. Record the decision in an ADR."

**Why the literal wording does not fit the evidence:**

| Route in the lock | Finding |
|---|---|
| yrs by porting AppFlowy sync | Not viable. The code is AGPL-3.0 (never allowed in `tabula-core`). It stores a flat map of blocks, a layout no Tiptap binding uses, so we would write a new binding. [AppFlowy-Cloud](https://github.com/AppFlowy-IO/AppFlowy-Cloud) is archived and does not target Supabase. OBSERVED |
| Loro | The engine itself is good. Its ProseMirror binding failed our tests: it **wiped a whole note** and synced the wipe ([#77](https://github.com/loro-dev/loro-prosemirror/issues/77), reproduced); concurrent table repair was worse; compacted history rejected late offline edits. MEASURED |

**How we read "one engine":** Yjs (JavaScript) and yrs (Rust) are two implementations of **one** format. One document never exists in two CRDT formats. The price is a conformance test between the two (T12). A reader who takes "engine" to mean "codebase" will see this as a second deviation; it is included in the decision asked for above.

## Test setup and its limits

MEASURED with Node 24.4 and jsdom, two headless editors: loro-crdt 1.21.4 with loro-prosemirror 0.4.4, against yjs 13.6.33 with @tiptap/y-tiptap 3.3.3; prosemirror-tables 1.8.5.

**Not tested:** a real WebView, input composition (IME), and **any Rust code**. Everything about `yrs` below comes from documentation and issue reports. That was the largest gap in this decision. The spike closed it on Windows; input composition and macOS remain.

## Comparison

| Topic | Loro | Yjs + yrs | Better |
|---|---|---|---|
| Licence (OBSERVED) | MIT | MIT | tie |
| ProseMirror binding (OBSERVED) | 0.4.4, last push 2026-08-22, 20 open issues and PRs | y-tiptap 3.3.3, 2026-12-18, in the Tiptap monorepo | Yjs |
| Tiptap integration (OBSERVED) | none official; the drag handle imports y-tiptap at runtime, so Yjs code would ship anyway or we write our own handle | official collaboration extension, MIT | Yjs |
| Edit before the binding is ready (MEASURED) | **whole note wiped, wipe synced** | kept | Yjs |
| Both devices change a table, both repair it (MEASURED) | 3 columns became **5**, stored | 3 shown; the stored table stays ragged | Yjs, with a caveat |
| Late offline edit after compaction (MEASURED) | shallow snapshot **rejects** it | still accepted (GC not tested separately) | Yjs |
| Bytes per key press (MEASURED) | 92 | 13 | Yjs |
| Stored size, 2,000 paragraphs + 20,000 edits (MEASURED) | 233 kB full, 154 kB shallow | 193–198 kB (v2), 395–402 kB (v1) | similar |
| Load that state (MEASURED) | 32 ms | 25–45 ms | tie |
| Duplicated and reordered delivery (MEASURED) | converged | converged | tie |
| Added JavaScript/WASM, gzip (MEASURED) | about 1,095 kB | 41 kB | Yjs; minor on desktop |
| Same code in the editor and in Rust (OBSERVED) | **yes** | no, two implementations | **Loro** |
| History and time travel (OBSERVED) | built in | replay of the operation log | **Loro** |
| Move and tree types (OBSERVED) | yes, but the binding does not use them | Yjs: only on a branch | **Loro, in theory** |

### Concurrent edits: neither option is lossless

Every case converged to a schema-valid document. Converged does **not** mean both users' intent survived. MEASURED.

| Device A / device B | Loro | Yjs |
|---|---|---|
| move a block / type in it | character lands in a **different block** | typed character **lost** |
| both move the same block | two copies, a neighbour damaged | one copy; B's move lost |
| move block 1 / type in block 3 | lands in block 4 | correct |
| merge cells / type in the cell being merged away | typing lost | typing lost |
| two overlapping cell merges | 5 stray cells | 1 stray cell |
| both split the same merged cell | 3 extra columns | 1 extra column |
| split a paragraph / type in its second half | lands in the first half | same |
| join paragraphs / type in the second | typing lost | typing lost |
| overlapping bold and italic | correct | correct |

So lost-text recovery ([ADR-0003](0003-editor-persistence-and-authority.md)) is required with **either** engine.

Also true for both (MEASURED): opening a note that contains a block type the app does not know **deletes that block and syncs the deletion**. The version gate in ADR-0003 prevents this.

## Decision (proposed)

**Option 1.** Yjs 13 with `@tiptap/y-tiptap` in the WebView; `yrs` in the Rust crate `tabula-notes`. No AppFlowy code. Confidence about 70 % (ASSUMED).

| Rule | Reason |
|---|---|
| Pin exact versions of yjs, y-tiptap and yrs; upgrade only with the conformance suite green | two implementations must keep agreeing |
| Stay on Yjs 13; do not adopt the Yjs 14 release candidate | no stable Tiptap binding for it |
| Run `yrs` with `skip_gc` | use-after-free reports with garbage collection on ([#676](https://github.com/y-crdt/y-crdt/issues/676), [#807](https://github.com/y-crdt/y-crdt/issues/807)) |
| Apply foreign bytes to a scratch document first | a failed apply can leave a partial change ([#811](https://github.com/y-crdt/y-crdt/issues/811)) |
| Never merge updates across a gap | silent loss ([#632](https://github.com/y-crdt/y-crdt/issues/632)) |
| Undo runs only in Yjs, never in Rust | open divergence reports in yrs undo ([#792](https://github.com/y-crdt/y-crdt/issues/792), [#796](https://github.com/y-crdt/y-crdt/issues/796)) |
| New random client id per editing session | reuse is unsafe ([#816](https://github.com/y-crdt/y-crdt/issues/816)) |
| Rust readers accept ragged tables | the repair happens only in the view |
| Hold an operation back until everything its writer had seen has arrived (`seen`, [ADR-0003](0003-editor-persistence-and-authority.md)) | without it an open editor "repairs" a half-delivered note and saves the repair |
| Keep the workaround `drain_pending` until a `yrs` release passes our shuffle test | hidden text in 0.28.2, see Spike outcome |
| Own block-id extension; inline code may be combined with other marks | [EDITOR](../specs/EDITOR.md) §1, §8 |
| The workspace keeps `panic = "unwind"` | otherwise a library panic ends the app |

Issue contents are the reporters' claims; we reproduced only Loro #77 and [y-prosemirror #293](https://github.com/yjs/y-prosemirror/issues/293).

### Option 2, honestly priced

| | |
|---|---|
| Gain | Inside the lock as written. One Rust codebase on both sides, so no conformance risk. Built-in history. A path to real block moves later. The engine core is fixed quickly. |
| Extra work | Fork and maintain the 1,342-line MIT binding: fix the wipe (#77), dropped image links ([#88](https://github.com/loro-dev/loro-prosemirror/issues/88)), per-key cost that grows with the note ([#87](https://github.com/loro-dev/loro-prosemirror/issues/87)) and table repair. Write our own drag handle or ship Yjs code beside it. Avoid shallow snapshots, or accept that a device offline for long loses its edits. |
| Effort | ASSUMED: 3–6 extra weeks before M1, then permanent upkeep. Not estimated from a prototype. |
| Risk | A solo developer owns the riskiest component. Engine churn: 5 releases in 17 days (OBSERVED). Recent undo corruption fixes, one report still open ([#1388](https://github.com/loro-dev/loro/issues/1388)). |

### Rejected

- **Port AppFlowy sync:** see Context.
- **y-octo** (AFFiNE's Rust implementation): far less used than yrs, no advantage found.
- **Loro in Rust with Yjs in the editor:** two formats for one document; forbidden.

## If `yrs` misbehaves in M0

Take the first step that makes the suite pass.

1. **Keep yrs, contained:** `skip_gc`, scratch-document validation, a crash in `tabula-notes` never touches stored operations.
2. **Yjs only:** Rust stores operation bytes without reading them. A WebView worker produces the text for search. Cost: indexing and validation need a running WebView, and incoming bytes are checked in the less trusted zone.
3. **Loro with a patched binding,** decided **before M1**. No user notes exist yet, so nothing is converted.

After M1, changing the engine means exporting and re-importing every note once; `engine` and `format_v` on each operation make that possible, not cheap.

## Consequences

**Good:** the maintained path for Tiptap; small updates; late offline edits still merge.

**Bad, and accepted if approved:**
- Two implementations to keep in agreement, tested on every dependency change.
- Text can be lost in concurrent moves, joins and cell merges until recovery exists.
- The Yjs 13 / y-prosemirror 1.x line gets only limited updates while its successor is written ([#241](https://github.com/yjs/y-prosemirror/issues/241)). We rely on Tiptap's fork.
- History depends on keeping the operation log.

**What would change this decision:**
1. M0 finds a Yjs/yrs mismatch or a yrs crash on our documents.
2. The owner requires lossless concurrent block moves.
3. loro-prosemirror fixes #77, #88 and [#91](https://github.com/loro-dev/loro-prosemirror/issues/91) and shows steady releases.
4. Yjs 13 loses maintenance before Yjs 14 and a Tiptap binding for it are stable.

## Spike outcome (2026-12-30, Windows)

Sources: [spike report](../../spikes/editor-crdt/REPORT.md), [reviews](../reviews/2026-12-30-w8-spike.md), [arbitration](../reviews/2026-12-30-w8-arbitration.md). Real WebView2 on Windows 11 x64; the address-sanitizer run on Linux. The reviewer re-ran most tests with smaller counts and agrees with the conclusion.

| Result | Tests |
|---|---|
| **Pass** | T1, T2, T3, T4, T5, T8, T9, T10, T11, T12, T13, T14, T16 |
| Pass **on this display only** (about 145 Hz) | T15: p95 6.4 ms in a paragraph, 5.3 ms in a table |
| **Fail, as expected** | T6, T7: every case converged, typed text was lost in 2 of 8 table cases and 1 of 3 move cases |

- **Stop rule: not triggered.** It asks for T2, T10, T11 and T12. All four pass; T10 and T11 only after fixes made during the spike, within the two days allowed. Loro does not have to be tried before M1.
- **T10 and T11 hold only with** the own block-id extension, inline code that allows other marks, `drain_pending` and the `seen` rule. The control without holding back failed in 17 of 40 notes (7 of 12 in the reviewer's run).
- **`yrs` 0.28.2 hides text** after some out-of-order deliveries: it keeps operations "pending" although everything has arrived. Yjs reads the same notes completely. Reported and fixed upstream ([#779](https://github.com/y-crdt/y-crdt/issues/779), [#780](https://github.com/y-crdt/y-crdt/pull/780)) but not in a release on that day. `drain_pending` in `tabula-notes` applies the pending part again until nothing changes. Any other client, a phone app included, needs the workaround or a fixed release, and must pass the shuffle test.
- **Hostile bytes can end the process inside `yrs`.** The crate `tabula-notes` therefore checks bytes first. That check has **not** passed review yet; it is being rebuilt as an allow-list ([ADR-0003](0003-editor-persistence-and-authority.md), Outside operations). This does not change the engine choice.
- **The recovery prototype is incomplete:** with the reviewer's own markers 97 of 759 lost pieces of text were in no single entry, and lost blocks such as homework were not listed at all. M1 builds the full feature.

**Still open**

| Condition | When |
|---|---|
| T2, T10, T11, T12 pass in WKWebView on macOS. If one fails, the stop rule applies again | **before the note format freezes** (M1) |
| Typing under 16 ms is **not shown at 60 Hz**. The work per key was 3 to 4 ms, but the wait for the next frame alone can take 16.7 ms there | M1, on a 60 Hz display |
| Input composition, power loss, slow disks, Windows on ARM64, more than two devices in one test | M1 and release matrix |
| Owner's answer on long notes ([ARCHITECTURE §9](../ARCHITECTURE.md#9-performance-design)) and on the limit of 1 stray table column (T6 gave 2 in one case) | before M1 N5 |

## Validation plan: the M0 spike

**Status: run on Windows (above), not on macOS.** The tests run in the real Tauri WebView on Windows, on macOS through CI, with the Rust side included, fixed random seeds and one fault-injection harness.

| # | Test | Pass |
|---|---|---|
| T1 | Type 5,000 characters, close, reopen | JSON identical; "Saved" never shown before the commit |
| T2 | Kill the process at 200 random points | database opens; every acknowledged operation present; `integrity_check` ok |
| T3 | Corrupt the newest snapshot, then both. Then simulate a new server epoch that reuses change numbers for other operations | same content from the older snapshot, then from operations; no operation skipped after the epoch change |
| T4 | Homework block nested in a toggle and a callout | exact round trip; a row edit shows in the block; no copied fields in the CRDT |
| T5 | Tables: merge, split, insert, delete, header toggle, each with undo, redo, reload | `doc.check()` passes; no text lost; undo restores the exact JSON |
| T6 | The concurrent table cases above, both sync orders | converged; no text lost without a recovery entry; at most 1 stray row or column |
| T7 | The three move cases | converged; no text in the wrong block; lost text offered for recovery |
| T8 | Insert an image, delete the file, sync before the file arrives | placeholder, no crash; the reference is an id, not a path |
| T9 | Local, remote, local edit, then undo twice | only local edits reverted |
| T10 | Two offline replicas, 1,000 random edits each, 500 seeds | identical JSON on both and in Rust |
| T11 | Every operation duplicated and shuffled, delivered across restarts | same state as in-order delivery; nothing left pending |
| T12 | Yjs against yrs: same operations, compare after every 100 | zero mismatches; zero crashes; one address-sanitizer run on Linux |
| T13 | An older schema opens a newer note | no operation written; read-only view |
| T14 | Edit dispatched before the binding is ready | content kept |
| T15 | 10,000-word note with 10 tables, p95 per key press | under 16 ms |
| T16 | Drop and rebuild search and link tables | stored CRDT bytes unchanged; search results equal |

- T6 and T7 are **expected to fail** with the stock binding until lost-text recovery exists. A prototype of it is therefore part of M0 (done, incomplete). The finished feature is built in M1 (note-storage workstream, Opus) with T6 and T7 as acceptance.
- T12 also covers the direction we depend on most: a snapshot written by yrs and opened by Yjs.
- T15 is not the 10,000-**block** target. That has its own probes in [ARCHITECTURE §9](../ARCHITECTURE.md#9-performance-design).
- T12 stays in CI permanently; T10 and T11 become the property tests in [TESTING](../TESTING.md).

**Stop rule:** if T2, T10, T11 or T12 fails and is not fixed within two working days, run the same suite on Loro with a patched binding before M1. Report the result to the owner either way.

If the owner picks Option 2, the same suite runs on the fork; T12 then checks one engine through its two language bindings.
