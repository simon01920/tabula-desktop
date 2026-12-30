# QA review: editing commands of the desktop app

Date: 2026-12-30. Reviewer: independent QA; wrote none of the reviewed code. Scope: the uncommitted work in the feature/edit-commands worktree, on top of `4d2c9b2`. No code there was changed. My tests ran in an ignored copy.

## Verdict: PASS WITH CONDITIONS

The write path is sound. In 20,000 hostile requests nothing panicked, memory always equalled the file, and the reminders were told exactly when records changed. Conditions:

- **Before the merge:** F1, F2 and F6.
- **Before the first screen that edits:** F3 and F4.
- **Before sync writes records:** F5 (KI-32) and F7.

## Findings

| # | Rank | Finding |
|---|---|---|
| F1 | Should fix | A terms form can change and delete terms of another timetable, past the "in use" guard |
| F2 | Should fix | The source scan misses two of four ways round `change()` |
| F3 | Should fix | An opened form that is no longer valid loses the student's text |
| F4 | Should fix | Five rules of the command layer have no test |
| F5 | Before sync | KI-32: undo should not bring back references to skipped records |
| F6 | Minor | `commands.ts` still says that all commands only read |
| F7 | Minor, before sync | Undo does not report a subtask that was deleted since |
| F8 | Minor | After `StoreError::Changed` new records are loaded, but the reminders are not told |

**F1. Terms of another timetable.** `save_terms_command` (`commands/edits.rs:704`) passes on every term and break ID of the request, and `save_terms` in the core (`mutations/terms.rs:64`) does not check whose they are. Reproduced: a form for timetable A that contains a term of B renames it. A request with B's term in `opened` and not in `form` deletes it, although a lesson of B is limited to it. B's own form refuses that with `inUse`, because the count looks only at lessons of A. The interface does not send this by itself, but the web view is not trusted. Fix in the command: refuse a term or break that exists and belongs to another timetable. Then the core stays as it is.

**F2. The scan.** What really guarantees KI-26 is the compiler: `store` is a private field and no function hands it out. The test `nothing_but_change_writes` (`commands/tests/edits.rs:766`) is a reminder on top. I added four bypasses:

| Bypass | Test |
|---|---|
| `s.apply(…)` in a new function of `state.rs` | fails, as it should |
| `Store::apply(s, …)` in the same place | passes |
| `tabula_store::Store::open` in `tray.rs` | fails, as it should |
| `tabula_store::restore` in `tray.rs`, which replaces the whole file | passes |

While the app holds its store, `restore` is refused by the lock. Fix: outside `state.rs` allow only `tabula_store::Outcome` and `SearchResults` and its parts by name, and in `state.rs` count `Store::` as well.

**F3. A stale opened form.** `read_opened` (`edits.rs:403`) checks the opened form against the limits and the kinds, with only the **present** record as an exception. Reproduced: a task has a title of 600 characters from an import, a form is opened, the title is shortened elsewhere, the form is saved with new notes. The answer is the error `invalidArgument`, not a refusal, and the notes are lost. The same happens with a kind of a newer version. Fix: only parse the opened form, without limits and kinds. It is never written, and the new form keeps its own checks.

**F4. Rules without a test.** Of 21 deliberate errors 14 are caught. Two of the other seven are the bypasses of F2. The rest: the limit for lists, the range of the week offset, the limit of the bell name, the warnings in the answer to an undo, and the order given to `create_subject`. F8 has no test either.

**F7. Subtasks.** The edit renames a subtask, another device deletes the subtask, undo: the core renames the tombstone and returns an empty list, so the interface says `done`. Fix in `revert_children` (`mutations/undo.rs:222`): a child that is live in `after` and deleted now stays as it is, and counts as `changedSince`. This changes logic.

**F8.** `state.rs:230`. The author's comment says that it cannot happen with one writer, and I found no way to reach it. One more call of `data_changed()` makes it right anyway.

## The ten questions

**1. Can anything write without `change()`?** No. `AppState` uses the store in seven places: opening (with the import of a fixture into its own store), `change`, `undo_labels`, `search`, `maintain`, `close` and test helpers behind `cfg(test)`. `maintain` writes the search index and backups, no records. The expiry of the journal happens inside the store when it opens and with each edit; it deletes journal rows only. The tray, the reminders and the watchdog get copies of the records. See F2 for the test.

**2. Atomicity and order.**
- The records, the clock and the undo entry are one transaction. After the commit the store swallows failures of the index, so a saved edit is never reported as failed.
- A crash between commit and memory is harmless: the next start reads the file.
- The order is store, memory, reminders. So a scheduler that wakes up at once already sees the new records.
- `data_changed()` runs while the store lock is held. It takes only its own flag, and nobody takes the store lock while holding that. The locks are taken in the order store, records, flag; I found no reverse order.
- Four threads with 160 edits, two readers with search, history and reminders, and `maintain` at the same time: all edits kept, each clock different, one notice each, no deadlock.
- A possible race remains in the reminders: `reminder_status` can wait for the scheduler with older records and then plan with them. It needs a first call or a changed Windows switch at the same moment. Read the records after taking the lock when that module is next open.
- `daily_backup` holds the store lock, so an edit can wait for it. Commands do not run on the main thread, so the window does not freeze.

**3. Trust boundary.** 20,000 requests with random hostile values (200,000 characters, extreme numbers, wrong kinds, null characters, foreign and unknown IDs, lists of 1,500) in 13 commands with forms, mixed with deletions, ticks, undo and redo:

| Result | Requests |
|---|---|
| Not readable: Tauri refuses it before the command | 11,047 |
| Saved | 3,237 |
| Refused with fields | 3,471 |
| Error of the command | 396 |

The rest were undo and redo, or had no record to open. No panic and no new error in the data; after every step all views were computed too, for the years 0 and 9999 as well. The slowest command took 44 ms (debug build). IDs that are not in the profile are refused. Unknown keys are refused in forms.

**4. Undo and redo.** In the fuzz run no undo was refused or partial. A refused undo leaves the list, a new edit ends redo, and the list survives a restart. KI-32 is judged below.

**5. Did the core logic change?** No. In `crates/tabula-core/src` only `mutations/undo.rs` and an export in `mutations/mod.rs` differ. Changed functions: `undo`, `take_back`, `revert`, `revert_children`. New: `SkipReason`, `Skipped`. I ran the committed and the new version on the same 5,659 undos after merges with other devices: identical databases, clocks and warnings every time; 110 of them now report something skipped. So the comparison with the mobile core is **not** needed for this change. In the store, `journal::skipped` went away and `Undone` got `changed`.

**6. Ready for sync?** Yes, for what exists. Every edit goes through the core, which stamps per field, leaves tombstones and derives the IDs of absences and next tasks. Unsent records are found by their hash, so no command has to mark anything. The guard against clocks more than 5 minutes ahead (SYNC_CONTRACT §4.3) belongs to the sync work and does not exist yet.

**7. Fixtures.** They hold. A fixture opens its own folder in the temporary directory, the author's test compares every file of a real profile before and after, and removing the `TABULA_NOW` guard is caught. Release builds do not read the switches.

**8. Capabilities.** 30 new entries, one for each command, for the window `main` only. No plugin, no scope, no pattern was added. A test compares the list with the commands.

**9. Bindings.** They match: the test generates and compares them, with the names of the arguments. No existing one changed. The header of `commands.ts` (line 1) is wrong: F6.

**10. Gates.** `rust`: 333 passed, 0 failed, 7 ignored; format and Clippy clean. `frontend`: lint, type check, 16 tests and the build pass.

## The open decision: KI-32

**Yes, the core's `undo` should stop restoring references to skipped records.** It is not urgent: today it cannot happen. Only a write from outside can delete a record between an edit and its undo, sync does not exist, and an import empties the undo list. So it has to be done before sync writes records, not before the Undo button. The table in KNOWN_ISSUES can say so.

What would change, only in `take_back`:

1. First find the records of this undo that were deleted since. They are skipped, as now.
2. **Settings:** when the old `activeTimetableID` names one of them, the present value stays, and the settings are reported as skipped.
3. **Open revision sessions:** when one would come back and its `examID` names a skipped exam, it stays deleted and is reported.
4. A new reason, for example `refersToDeleted`, so that the interface can explain it.

Do not make a general rule for all references. A task that comes back with a deleted subject is worth more than no task; the warning is enough there.

**Can it diverge from the mobile core?** No. An undo is an ordinary local edit. The change writes fewer fields, and the merge decides per field by clock, whoever wrote it. Both sides get the same bytes from the same records. It even removes a conflict: today the undo writes the dead timetable with the newest clock, which wins on the phone too. Both apps then fall back to the first timetable in the list, which may not be the one in use. Mobile's own clean-up after a merge would delete the sessions again anyway.

The existing comparison covers undo only in Rust, because mobile has no such function. So this needs tests for the two cases and one run of the comparison to show that nothing else moved.

## Not checked

- The app was not started: no click, no real reminder, no second window.
- No crash was forced between commit and memory; that is judged from the code.
- A full disk and a damaged file were not tried here; the store reviews cover them.
- macOS and Linux.

---

# Re-review

Date: 2026-12-30. Same reviewer, same worktree, still uncommitted. No code was changed; my tests ran in an ignored copy.

## Verdict: PASS

F1 to F4 and F6 to F8 are resolved. F5 (KI-32) stays open by decision. Nothing stands in the way of the merge.

| # | State | Evidence |
|---|---|---|
| F1 | RESOLVED | 20 combinations of renaming, deleting, adding and moving a term or a break of timetable B through a form of A, at the front and at the end: always `notFound`, not one byte changed. An ID in lower case and a break ID used as a term are refused too. B's own form still works |
| F2 | RESOLVED | All four bypasses make the test fail, also when I add them to the real files. Its comment now says what it is |
| F3 | RESOLVED | See below |
| F4 | RESOLVED | The five errors that nothing caught before are caught. Of 28 deliberate errors, 10 of them new and aimed at these fixes, all are caught |
| F5 | OPEN | By decision; see KI-32 below |
| F6 | RESOLVED | The header of `commands.ts` is right |
| F7 | RESOLVED | A changed subtask that was deleted since is reported as `changedSince`. Removing that line makes a core test fail |
| F8 | RESOLVED | `replace()` is the only place that sets the records and tells the reminders. Taking the notice out of the reload is caught |

**The scan (F2).** Privacy is still the real guarantee: outside `state.rs` nobody can reach the open store. The scan covers what the compiler allows. Its limit: in `state.rs` it knows the names of today's writing functions of the store. A new one in `tabula-store` has to be added to the list by hand.

**Stale forms (F3).**

- *Another field changed meanwhile:* both values stay.
- *The same field changed:* the student's value wins. That is right and agrees with the rule of the data model, because saving is the newest edit of that field, also after a merge. Undo brings the other value back.
- *No merge possible:* the answer is `changed` with both forms, nothing is written, and a second save with `current` as the opened form works.
- *Deleted meanwhile:* `deleted`, and the interface still holds the form.
- *A web view that lies about the opened form* does not get past a limit.

So no path in the commands loses the student's text. Two notes, neither blocking:

- **N1.** `changed` also comes when the outdated value is in a field that the student did not touch, for example a long imported title that was shortened. That could be merged, because untouched fields are never written. It costs a needless question, no text.
- **N2.** When the same field changed, the answer is a plain `saved`. The value that lost is only in the undo list. With sync, the loser can come from another device; SYNC_CONTRACT §7 records such losses for merges, not for forms. Decide with the sync work whether the answer should name these fields.

## Numbers

- **Gates, run again:** Rust 340 passed, 0 failed, 7 ignored; frontend lint, types, 16 tests and build pass.
- **Undo, committed core against this one:** 8,569 undos after merges on three new sets of databases. Databases, number of changes and warnings are identical every time; 203 report something skipped. The logic is unchanged, so this still needs no comparison with the mobile core.
- **Hostile requests:** 6,000 more. No panic, memory equals the file, one notice for each write.

## KNOWN_ISSUES

Both rows are out of date. Replacement text for the lead:

```text
| KI-26 | **Fixed and reviewed 2026-12-30.** Nothing guaranteed that a write tells the reminder scheduler that data changed | [reviews/2026-12-30-edit-commands.md](reviews/2026-12-30-edit-commands.md) | The store is a private field of `AppState`, so the compiler lets nothing outside `state.rs` write to it. `change()` is the only function that writes records, and `replace()` the only place that sets them in memory and tells the scheduler. The test `nothing_but_change_writes` looks for ways round this; a new writing function of `tabula-store` must be added to its list | done |
| KI-32 | Undo after a deletion on another device takes back only a part. **Reported since 2026-12-30:** core, store and command return what was skipped and why, and a dangling reference as a warning. **Open:** the reference itself. Undoing an archive points the synced active timetable at the deleted one, and undoing an exam's completion revives the deleted exam's sessions. It cannot happen before sync, because an import empties the undo list | [reviews/2026-12-30-edit-commands.md](reviews/2026-12-30-edit-commands.md), F5; [reviews/2026-12-30-p1-p2-editing-core.md](reviews/2026-12-30-p1-p2-editing-core.md), re-review S6 | In the core's `undo`: collect the records of the undo that were deleted since. If the old active timetable is among them, keep the present value. A deleted open study session whose exam is among them stays deleted. Report both as `refersToDeleted`. No other references. This is edit logic, so run the comparison with the mobile core | before sync writes records |
```

The rule in KI-32 is the one of F5 above; my text there needs no correction. The last column is my proposal: the row says "before an Undo button exists (M2)" now.

## Not checked

The running app, a forced crash, macOS and Linux, as before. The author's 8,470 undos were not run again; the numbers above are my own.
