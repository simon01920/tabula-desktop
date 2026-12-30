# Arbitration: notes crate (W8), after two rejections

By the lead, 2026-12-30. Reviews: [2026-12-30-w8-spike.md](2026-12-30-w8-spike.md) (first review and re-review). The rule: after two rejection cycles the lead arbitrates; an independent QA pass stays mandatory before merge.

## What is settled

- The spike's **conclusion** passed twice (Windows only): the stop rule of ADR-0001 is not triggered; the Yjs format stays.
- Of the first three blockers, B2 (as reported) and B3 are resolved; the stack overflows of B1 are closed.
- Valid editor updates are never refused (0 of 37,290).

## Decision

1. **The implementer keeps the work.** The remaining defects are narrow and the implementer has the context; reassigning would cost more than it saves.
2. **Must be fixed before this crate is merged (M0):** anything that lets input kill or corrupt the process.
   - B1 remainder: a 34-byte update that lists one client twice passes the check and corrupts memory in the library. Refuse updates with repeated clients.
   - Memory: 29 MB of nulls needs 4.2 GB. Bound the memory an update can claim before the library sees it (declared lengths and run counts against a stated limit) and refuse with a typed error.
3. **Tracked, to be fixed before `tabula-store` or any import path uses the crate (M1, workstream N4):** recorded as KI-7 to KI-10 in [../KNOWN_ISSUES.md](../KNOWN_ISSUES.md).
   - About 5 % of accepted synthetic update sets make the note refuse later edits.
   - A waiting invalid operation gets its valid predecessor refused; with both stored, opening the replica fails.
   - Repeated attribute writes take quadratic time (312 kB, 15 s).
   - Checking every small update costs 5 ms on a small note but 60 to 206 ms on notes of 3,000 to 10,000 blocks.
4. **Design consequence for ADR-0003 (to be written into it before M1):** operations written by this device's own editor are stored first and are not re-validated per keystroke batch; the scratch-document check applies to operations that arrive from outside (sync, import, restore) and may run after storage, before they are shown.
5. **Third review:** limited to item 2 and to a repeat of the reviewer's attack set. If it fails again, the hostile-input layer is reassigned.

## Not affected

The spike stays disposable evidence. The conditions already recorded stand: the typing target is not shown met at 60 Hz; T2, T10, T11 and T12 must pass on macOS before the note format freezes; the recovery prototype is incomplete.

## After the third review (same day)

The third review rejected the crate again: the repeated-client crash is resolved, the memory bound is not (a 119 kB update is accepted and takes 13.7 GB and 23 s; an 8 MB binary value takes 799 MiB). Everything else in the pre-check held: no abort in 36 crafted cases and 1.6 million random sets, and no valid editor update refused (0 of 64,759).

As decided in item 5 above, **the hostile-input layer (`src/check.rs` and its tests) is reassigned** to a new implementer. The rest of the crate stays with its author's design.

Direction for the new work, following the reviewer's recommendation:

1. **Allow-list, not estimate.** The pre-check accepts only what the editor's schema can produce: its element names, its marks and attributes, text, and the embedded values those need. Everything else is refused before the library sees it: other element names, binary values, values and attribute contents above stated sizes, and marks placed in ways the editor never writes.
2. **Limit 256 MiB**, not 512, for the memory one accepted update may need.
3. **A fourth review** repeats the whole attack set and searches for the worst accepted input.

Recorded for M1 (ADR-0003, workstream N4): whether updates from outside should also be checked in a helper process with a memory limit set by the operating system, so that a miss in the pre-check cannot take the app down.

## After the fourth review: the guarantee moves to the operating system

The fourth review rejected the crate again. The allow-list works (the earlier recipes are refused, no valid editor update is refused), but allowed content alone still beats the memory limit: 142 kB takes 7.3 GB. This is the second time the sum of prices was fooled (the first round's failures were crashes, not memory).

The lead's conclusion: bounding memory by estimate before the library runs is the wrong tool, and a fifth attempt would buy no guarantee. Decision, recorded in [ADR-0003](../adr/0003-editor-persistence-and-authority.md) and as KI-23:

1. **Outside operations will be applied only in a helper process** with memory and time limits set by the operating system (M1, workstream N4). A miss in the check then costs one refused operation, never the app.
2. **The merge condition of item 2 above is replaced.** The crate may be merged for M0 as a crate that takes **no outside input**, if: the two rules the fourth review gives are added with its recipes as tests; the README says plainly that the crate must not be given outside input until KI-7 to KI-10 and KI-23 are closed, and never on the interface thread; the spike's runner no longer prints "pass" for a part that is refused completely. Soundness of the memory bound is **not** claimed.
3. **A fifth review** checks exactly those conditions and that nothing regressed (false refusals, the spike's tests). It does not search for new memory recipes: the helper process is the answer to those.

Why this is not lowering the bar: nothing in M0 or M1 before N4 gives the crate outside input, the spike's conclusion (the Yjs format, the stop rule not triggered) has passed four times, and the requirement on the shipped product becomes stronger, since a limit set by the operating system holds even against input nobody has thought of.
