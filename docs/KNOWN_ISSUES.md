# Known issues

No application code exists, so there are no product defects yet. This file tracks (1) open issues in the specifications found by review and (2) verification gaps that limit what can be claimed.

## Open specification issues

Found in the re-review of the technical specifications ([reviews/2026-12-29-p1-technical.md](reviews/2026-12-29-p1-technical.md)). None loses local data. None changes what the owner is asked to approve.

| # | Issue | Where | Proposed fix | Must be settled |
|---|---|---|---|---|
| KI-1 | Copied data folder: a sync round pulls before it pushes, so the other computer's operation with the same device number hits the local uniqueness rule, the pull fails, and the push that would detect the duplicate device is never reached | [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §6.1, [specs/DATA_MODEL.md](specs/DATA_MODEL.md) §6.1 | Treat a pulled operation with the own device ID, an already used number and a different operation ID as the duplicate-device signal: renumber the local unsent operations under a new device ID in the same transaction, then store the pulled one. Add the pull-first order to the fixtures | before the M1 storage schema is frozen |
| KI-2 | A file added again within 30 days of its release (or an upload that finished before the server confirmed it) leaves an object without a ready record; storage refuses the existing path and that file never syncs again. The local copy is safe | [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §11 | When a file is declared, check the stored object itself: if it exists with the declared size, mark it ready; if the size is wrong, delete it and ask for the upload | before M3 |
| KI-3 | The storage policy checks that space is reserved, not how much: a modified client can declare 1 byte for many files and upload 50 MB each, exceeding the allowance until the daily clean-up | [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §11, [PLAN.md](PLAN.md) §7 | Limit open reservations per user and add a per-user upload rate, or check sizes from a trigger or a frequent job | before M3 |
| KI-4 | If a damaged note operation's content exists nowhere and later operations depend on it, the page stays incomplete on other devices | [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §6.1 | State the way out: the student saves the last readable state as a new page | before M3 |
| KI-5 | A server restored from a backup older than an erasure or an account deletion brings the erased data back | [specs/RECOVERY_AND_MIGRATION.md](specs/RECOVERY_AND_MIGRATION.md) | Keep a separate list of erasures to apply again after any restore; describe it in the owner's M3 runbook | before M3 |
| KI-6 | Shortcut choices rest on documented system behaviour, not on a keyboard test | [specs/SHORTCUTS.md](specs/SHORTCUTS.md) §5 | Run the layout and screen-reader checks | M1 |
| KI-7 | About 5 % of accepted synthetic update sets make a note refuse later edits | `crates/tabula-notes`; [reviews/2026-12-30-w8-spike.md](reviews/2026-12-30-w8-spike.md), re-review | Find the cause; a note must never become uneditable through accepted input | before M1 N4 uses the crate |
| KI-8 | A waiting invalid operation gets its valid predecessor refused; with both stored, opening the replica fails | same | Set the invalid operation aside alone; opening must succeed without it | before M1 N4 |
| KI-9 | Repeated attribute writes take quadratic time (312 kB, 15 s) | same | Bound the work or fix the algorithm | before M1 N4 |
| KI-10 | Checking every small update costs 60 to 206 ms on notes of 3,000 to 10,000 blocks | same | Store this device's own operations first; check outside operations after storage, before display (ADR-0003 to be amended) | before M1 N4 |
| KI-11 | Typing in a 10,000-block note takes 48 to 89 ms at the 95th percentile (target 16 ms), and browser-level skipping of off-screen blocks does not help. Typing in ordinary notes was measured on a 143 Hz display only | [adr/0001](adr/0001-crdt-engine.md), `spikes/editor-crdt/REPORT.md` | Owner decision on long notes (split into pages, or a block limit); measure on a 60 Hz display | before M1 N5 |
| KI-12 | A map of all devices in every `seen` would hit its limit of 64, since every restore makes a new device ID, and the note would then refuse edits | [specs/DATA_MODEL.md](specs/DATA_MODEL.md) §3.6, `crates/tabula-notes` | **Written there and confirmed by review:** `seen` lists only what is new since the writer's own previous operation; more than 64 entries are spread over empty operations, so no edit is refused. Open until `tabula-notes` computes it (KI-18) and the test with several hundred device IDs is permanent | before the M1 note format freezes |
| KI-13 | **Closed 2026-12-30.** One device had two identities in the store and the contract | [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §2 | Decided by the lead: the UUID `device_id` is the identity; the clock node is only the tie-breaker in planner clocks | done |
| KI-14 | AI-made blocks carry `sourceBlockIds`, a list; Rust's allow-list accepted lists only for table column widths, so such a block would be refused on other devices | [specs/EDITOR.md](specs/EDITOR.md) §2, `crates/tabula-notes` | Allow a list of at most 64 block IDs of 36 characters for this attribute. Open until the crate's review confirms it | before the M1 schema freeze |
| KI-15 | The read-only M0 interface lacks data that no command returns yet: the holiday's end date on Today, a moved lesson's usual time and room, the default view, density and shown fields from the settings, wording by school type, attachments | [reviews/2026-12-30-w6-readonly-ui.md](reviews/2026-12-30-w6-readonly-ui.md) | Add to the commands when the production interface is built | M1 |
| KI-16 | Week view cuts subject codes when three lessons sit side by side; the spoken status can mislead ("No more lessons today" followed by the next day's subject) | same, re-review N1 and N2 | Fix in the production interface; test with a screen reader | M1 |
| KI-17 | Nothing in the interface has been checked with a real screen reader, real browser zoom, or on macOS and Windows ARM64 | all M0 reviews | Manual pass on each platform before the M1 interface is accepted | M1 |
| KI-18 | `Replica` in `tabula-notes` lacks two functions the specification now needs: merging a snapshot into a loaded note, and computing the news for the short `seen` | [adr/0003](adr/0003-editor-persistence-and-authority.md), Outside operations; [reviews/2026-12-30-spec-after-spike.md](reviews/2026-12-30-spec-after-spike.md) §3 | Build both, with the review's simulation as a test; also refuse an operation that lists its own device and accept the empty update | M1 N4, before the note format freezes |
| KI-19 | A batch of note operations over 8 MiB can never be saved as written | [reviews/2026-12-30-spec-after-spike.md](reviews/2026-12-30-spec-after-spike.md), re-review N1 | Split the batch on the writing device before it is stored; state the rule in SYNC_CONTRACT | before M1 N4 |
| KI-20 | When a sequence clash appears during a push, a later operation that names the clashing number can still be accepted | [reviews/2026-12-30-spec-after-spike.md](reviews/2026-12-30-spec-after-spike.md), re-review N2 | The server refuses the rest of the push after a clash; state it in SYNC_CONTRACT §6.1 | before M3 sync |
| KI-21 | Three places still assume two snapshots per note; loading ignores an older snapshot that is still needed | [reviews/2026-12-30-spec-after-spike.md](reviews/2026-12-30-spec-after-spike.md), re-review N3 | Load every snapshot that alone covers something; correct the three places | before M1 N4 |
| KI-22 | A shared notebook export would contain deleted text, because snapshots keep it | [reviews/2026-12-30-spec-after-spike.md](reviews/2026-12-30-spec-after-spike.md), re-review N4 (confirmed; older than this change) | Exports for other people are rebuilt from the visible content only, never from stored snapshots; state it in SYNC_CONTRACT §6.4, RECOVERY and PRIVACY | before any export or sharing feature ships |

## Verification gaps

| Gap | Affects | Needs |
|---|---|---|
| No Mac on hand | macOS behaviour, VoiceOver, performance on macOS | owner decision ([P1_OWNER_SUMMARY.md](P1_OWNER_SUMMARY.md) §4 T) |
| Windows-on-ARM device unknown | hands-on checks of the ARM build | same |
| No Rust code has been built or run | every Rust-side statement | toolchain install after approval, then M0 |
| Spellcheck for Slovak in the Windows and macOS web views | editing quality | check on a real build in M1 |

Details: [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md).

Status, 2026-12-30: KI-1 and KI-2 have proposed fixes written into [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §6.1 and §11; KI-3 is bounded there (a limit on open reservations and an hourly clean-up), not closed. All three stay open until their tests pass in M3. KI-4 and KI-5 are unchanged.
