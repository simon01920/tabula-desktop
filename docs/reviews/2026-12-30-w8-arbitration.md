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
