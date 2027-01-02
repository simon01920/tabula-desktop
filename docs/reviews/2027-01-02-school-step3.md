# School connections, step 3 (the base of syncing): independent review

Revision 0e3e4dd against c02190e, 2027-01-02. Depth: critical (every record of a student can pass through this).

**Verdict: PASS with conditions.** The ports are faithful and the store is sound. What is not finished is how Undo and refreshes without a step work together (1, 2). Nothing in the app can reach that today, because nothing calls `sync_school`. **1 to 3 have to be closed before step 4 makes the first call.**

## Findings

Before the first call of `sync_school` (step 4)

1. **Undo of "connect" after a refresh leaves live records of the school behind.** `crates/tabula-store/src/store.rs:446`, `apps/desktop/src-tauri/src/state/school.rs:42`. The step "connect" knows only the records that it made. What a later refresh added is no part of it. Measured: connect, one refresh that brings a lesson, a task and an exam, Ctrl+Z. The answer is "Done" with nothing skipped; the timetable and its subjects are deleted; one lesson, one task and one exam stay live in the deleted timetable. Connecting may be the last step of the student for weeks, so this is the usual case, not a rare one: one Ctrl+Z then also takes the whole timetable away, and the next refresh is refused with `timetableDeleted`. The same after "Replace": the own timetable comes back, and the lesson of the refresh stays behind. Simplest way: the first refresh that writes something takes the steps `school.*` out of the undo journal, in the same transaction; from then on the way back is "delete the connection with its data". Tests: `review_undo_of_connecting_after_a_refresh_leaves_nothing_behind`, `…_leaves_no_task_and_no_exam`, `review_undo_of_replacing_after_a_refresh_leaves_nothing_behind`.
2. **An undone deletion stays wrong for good.** The student deletes a lesson of the school, a refresh runs, the student presses Undo:
   - the school changed the room from A to B meanwhile: the lesson is back with room A, and no later refresh corrects it, because the last answer says B already;
   - the school removed the lesson meanwhile: it is back, without an end, and no later refresh removes it, because it is not in the last answer any more.

   On the phones a sync is a step itself, so Undo cannot jump over it; this comes from the desktop's own rule. The mobile specification calls "a device stuck on an old room for good" the thing to avoid. Simplest way, without touching the planner: when step 4 stores the last answer, an item whose record was deleted **before** this refresh keeps the form that the earlier last answer had. Then the first refresh after the Undo writes B, or ends the lesson. (One thing differs then from the phones: an item that the student deleted and that the school removes and brings back stays deleted.) Tests: `review_an_undone_deletion_has_what_the_school_changed_meanwhile`, `review_an_undone_deletion_does_not_bring_back_what_the_school_removed`.
3. **A timetable that was archived and then deleted can never be connected again.** `crates/tabula-school/src/sync.rs:146`: the record comes back with its `archivedAt`, and `set_active_timetable` refuses with `Archived`. The student cannot take a deleted timetable out of the archive. The phones do not refuse. Clear `archived_at` when `is_new`. Test: `review_a_deleted_archived_timetable_can_be_connected_again`. Likewise by reading: `delete_school_data` on an archived timetable is refused; say so to the student, or offer to take it out of the archive first.

These six tests are in `apps/desktop/src-tauri/src/commands/tests/school.rs`, marked `#[ignore]` with the number of the finding. Remove the mark with the fix.

Small

4. `apps/desktop/src/lib/shell/Sidebar.svelte:143`: the other timetables in the sidebar's menu still lead to "Earlier school years … will be here later". Step 2 asked for these rows too. The way through "Timetables…" works and the preview names it, so the trap is gone; the dead end at the place where a student looks first is not.
5. `tests/golden.rs` never runs `delete_school_data`, `previous_for_connecting`, `sync_retiring`, "Replace", nor `sync_into` for a connection just made: the phones' file has no scenario for them. They rest on the ported tests in `tests/sync.rs` and on this reading.

For step 4, from reading

6. Order of writing: first the database, then the connection file with the last answer. Broken off in between, the same answer is applied once more and changes nothing (but an item that is new at the school and that the student deleted in just that moment comes back once).
7. Restoring a backup puts the data behind the last answer of this device. Then the same happens as in finding 2, for everything changed since. Forget the last answer on a restore, or treat it as in 2.
8. The plan has to run also when the answer equals the last one: a change of the school that gave way to one of the student comes back only through that.
9. The step "connect" and the step "delete the data" keep grades and texts of the school in the undo journal for up to 30 days, although the records themselves are cleared. The model allows it (DATA_MODEL, "Undo."); the screen that deletes must not promise more.

## The store

- `save_edit` with and without a label goes through the same `finish_edit` and `write`: one transaction for records, clock and journal, the same check that the session is current, the same search marks. Nothing can break off between the save and the journal. Without a label only `journal::add_edit` is left out, as `save_notebook` did already.
- There is no second way to write: `sync_school` is a `Step::Edit` of `AppState::change`; nothing else calls `save_edit` outside tests.
- An older own edit undone after a refresh: a field that the school changed since keeps the school's value and is reported as skipped; the other fields go back. Records are judged one by one, which is why 1 and 2 exist. Redo stays possible over refreshes.
- Three refreshes in a row, one refused in between: file and memory equal after each, labels unchanged (`review_refreshes_are_on_the_disk_and_keep_undo_and_redo`). A refused plan leaves no trace.
- `once.rs` keeps answers of commands by the ID of the call. `sync_school` is no command; the same answer twice writes nothing (test of the implementer, by content).
- Broken on purpose: an unlabelled save that is journaled fails `an_edit_without_a_label_is_no_step_of_undo`; a refresh that gets a label fails two tests of the implementer and one of this review in `commands/tests/school.rs`.

## The ports

- Read side by side, rule by rule, with `SchoolSubjectMatch`, `SchoolSyncPlanner` and `SchoolSyncMutation` of the mobile main branch (unchanged since the revision in PROVENANCE). No difference that changes a result, apart from 3.
- All 161 scenarios of the phones' current file run here with equal plans, refusals and databases (742 steps). The 39 in the repository are among them, byte for byte. They can fail: the start of a new lesson not held at today, the match by code left out, the title of a removed task not cleared: each fails the golden test.
- Derived IDs: same text (`tabula.school.v1|source|scope|kind|external`), same SHA-256, same version and variant bits. A phone and two computers arrive at the same ID. Version 8 is what DATA_MODEL §1 names for derived IDs.
- Imported records have version 4 now. A file imported with step 2 keeps working: its timetable had a random ID then too, so it is not shown as "From your school", and the rule "version 8 = of the school" is asked only inside the timetable of a connection.

## The stored format

Unchanged. The diff touches no file of `tabula-core/src/model`, `json` or `sync`, no migration or `schema.rs`, no file of `mobile-golden`; DATA_MODEL is untouched.

What step 4 has to remember (the last answer after `keeping_unread`, `subject_matches`, the picks not applied yet) belongs in the connection file of this computer, as on the phones: not synced, not in backups. **No field of the data model and no decision of the owner is needed for it.** It holds grades in plain text, so PRIVACY has to name it, and it is written whole or not at all.

## Privacy

Every distinct text of the 14 new lines was listed (604; 264 that are not IDs, hashes, dates or times): invented subjects, codes such as `KX/ALG`, notes such as "moja poznámka". No person, no address, no token. One university's public short name stands inside a scope, as the README says.

## The conditions of step 2

Seen at 1440 and 600 px, both themes, English and Slovak, by keyboard alone (`apps/desktop/tests/timetables-review.mjs`):

- **"Timetables…"**: not offered with one timetable; with two and ten the active one is chosen, has the focus and is marked by the word, not by colour. Arrow keys choose, Enter makes it active, Escape changes nothing, the focus returns to "More". The message has Undo, and one Ctrl+Z takes it back. Ten with a very long name fit in 600 by 800 without scrolling sideways. Names read out: group "Timetables", "Zimný semester Active, 6 lessons".
- **The preview** says it in both languages and names the timetable that is kept.
- **The hand-picked subject** survives; read, and the implementer's test covers both ways. Not repeated in the app.

Only the remark 4 above is open.

## Gates, run here

Clean revision: Rust 770 passed, 19 ignored; clippy `-D warnings`, fmt, `check-deps`, `pnpm lint`, `pnpm check` clean; node 281 passed; the part "calendar import" of the render check passes. With the tests of this review the school tests give 7 passed and 6 ignored; clippy, fmt and lint stay clean.

App starts: 2 of 6, both ended by themselves. Twice ten minutes of waiting for the turn of other scripts; the app was not started then.

Tests added: seven `review_…` in `apps/desktop/src-tauri/src/commands/tests/school.rs` (six ignored, for findings 1 to 3) and `apps/desktop/tests/timetables-review.mjs`. Every line broken on purpose was put back; the working copy differs from the revision only by these and this file.

## Not checked

A screen reader (the names were read from the accessibility tree), macOS, two real devices that meet, a process killed in the middle of a refresh (by reading: one transaction), the two Kotlin files (the Swift left no doubt), a real answer of a school.
