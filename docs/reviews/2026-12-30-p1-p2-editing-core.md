# QA review: P1 and P2, the editing logic in `tabula-core`

Date: 2026-12-30. Reviewer: independent Opus QA; wrote none of the reviewed code. Scope: the uncommitted `mutations` modules, their tests, the README section "Edits" and `tools/core-compare`, on top of `eefc1c0`.

## Verdict: REJECT, for one small fix (B1)

The edits themselves are right. In 2,000 random sequences on three devices, every edit that both cores accept gives the same bytes as the mobile Swift core. No edit gave a new clock to a field that it did not change. But undo of a deletion can be refused, and then nothing in the crate brings the data back. S1 to S4 should be fixed before the commands are built on this.

## Blocking

**B1. A deletion cannot be undone when the deleted record had an error before.** `finish` compares the errors with those of the state before the undo. There the record is a tombstone, and tombstones are not checked, so its old error counts as new. The answer is `Rejected`. `Editing::restore` fails in the same way.

- Reproduced with two ordinary devices: the phone puts a lesson into period 8 while the desktop removes the unused period 8. After the merge the lesson has the error `danglingReference`. Delete it on the desktop, undo: refused. A backup of such data brings the same state.
- One such record is enough to refuse the undo of a whole deleted subject or timetable.
- In my random data, which has many errors on purpose, 5,515 of 57,065 immediate undos were refused. In check 4 below, 1,539 of 1,546 refusals had such an old error as the reason.
- The helper `check_undo` in `tests/common/edits.rs` reads `editing.database()` and never calls `finish`, with the comment "It may bring back what was wrong before". So the comparison does not show the problem, and the README does not mention it.
- Fix: in `finish`, when records went from deleted to live, take the known errors from a copy of `before` in which these records are live. Let `check_undo` call `finish`. Add the case above as a test.

## Should fix

**S1. An archived timetable can block edits of an exam in another one.** `delete_exam` does not mark the finished sessions and grades that lose their link as `unlinked`. When the exam was moved to timetable B and A was archived, a finished session or a grade that stayed in A refuses the deletion with `Archived(A)`. The user must restore A to delete an exam of B. The same happens in `complete_exam`, `set_study_plan` and `save_exam` (earlier date) when an open session belongs to the archived timetable. All six cases reproduced. Fix: mark as `unlinked` what only loses the link, and leave open sessions of archived timetables alone, as `delete_obsolete_sessions` does.

**S2. After an error, `finish` still works and gives half of the edit.** `save_terms` with two renamed terms and one removed term that is in use returns `InUse`; `finish` on the same `Editing` then succeeds with two changed records. The documentation says that nothing changes after an error, but only a caller who uses `?` gets that. Fix: one entry that takes a closure and finishes only on `Ok`, or a flag that makes `finish` return the first error.

**S3. One item that another device deleted blocks the whole form for terms or bells.** `save_terms` and `save_bells` look up every item of the form, also those that the user did not touch. If the phone deleted term 3 meanwhile, renaming term 2 fails with `Deleted`, and the user has to open the form again and type the changes again. Fix: skip items that are equal in `opened` and `form`.

**S4. Many rules have no test that runs in CI.** Of 63 deliberate errors that compile, the unit tests catch 36. Two of the 27 others change no behaviour. The comparison with Swift would probably catch several of the 25 left (not measured), but it needs the mobile repository and is not part of CI. The ones that matter most:

| Not noticed | Module |
|---|---|
| any old error blocks every edit | `mod` |
| a field that was empty can be set in an archived timetable | `mod` |
| undo revives what a later edit deleted | `undo` |
| attachments that came in while the form was open are deleted | `tasks` |
| ticking a done subtask again changes its time | `tasks` |
| weekdays stay for daily repetition; an end equal to the due date is refused | `tasks` |
| a grade keeps the link to a deleted exam | `exams` |
| an absence loses its lesson type; a lesson that starts now cannot be marked; a stale form writes the period | `absences` |
| planning again loses the user's own reminder, or keeps the old topic; a session starts in the past | `study` |
| day changes of a deleted lesson stay | `lessons` |
| grades of a deleted subject, absences of a deleted timetable stay | `subjects`, `timetables` |
| a period shared by two bell schedules becomes two in a copy | `timetables` |
| stale weeks and a stale time structure are written | `lessons`, `bells` |
| borders of the warnings for spans, touching periods, and a clock before the creation | `validation` |

**S5. Undo treats fields that belong together one by one.** An exam moves from 11:00–12:00 to 9:00–10:00, the phone then changes the end to 10:30. Undo wants 11:00–10:30 and is refused with `invalidTimeRange`. With `due` and `linkedLesson` it gives back a link without a due date (harmless, readers ignore it). Fix: take back `start` and `end` together or not at all, and the same for `due` and `linkedLesson`.

## Notes

- **N1.** Undo of `add_timetable` can delete the last timetable, which `delete_timetable` forbids: add C, delete the others, undo the first step. Result: no live timetable. Only possible if the undo list is not used in order.
- **N2.** Undo of a creation deletes the record even when another device has added to it since. A new timetable that the phone has filled goes too, and its subjects stay behind without one (warning only). The README should say so.
- **N3.** Undo of a deleted subject whose timetable was deleted elsewhere succeeds and brings back lessons that no view shows. A warning is returned; the command should show it.
- **N4.** `Deleted` for deleting something that is already gone does not strand anyone: the record disappears at the next refresh. The command should treat it as done and not show an error. For a form, offer to save as new, or the text is lost.
- **N5.** A task with a repeat but without a due date can arise from a stale form or a merge. Both apps then ask for a due date at the next save. Same as mobile.
- **N6.** `save_subject` with an empty `shown` numbers subjects without a position by plain lower-case names. The caller must pass the real order.
- **N7.** The M2 editing rows P-048 to P-067 have their functions. Onboarding (P-005 to P-009) and "remove sample data" (P-011) also change planner data and have no function here. Decide where they belong.

## Decisions asked about

| Decision | Judgement |
|---|---|
| Undo of a completed repeating task keeps the next task | Right. Its tombstone would end the series, and completing again makes no second one |
| The last timetable in use can be archived, the synced active ID stays | Acceptable and per DATA_MODEL §7 ("the next live one"; there is none). The desktop then resolves no timetable and needs an empty state. A new timetable resolves at once |
| Editing something deleted is an error | Right for tasks and exams, as on mobile. For lessons, subjects and the rest, mobile's general `upsert` of a form that was opened before the deletion brings the record back; refusing is clearer. See N4 and S3 |
| Forms write only changed fields, mobile tidies all | No lasting difference: the merge is decided per field by clocks, and both sides get the same bytes. There is one loss that desktop code cannot prevent: if a phone tidies an old note (" x " to "x") while saving a title, that newer clock wins over an earlier desktop edit of the note. Mobile against mobile has it too. The desktop writes tidy values, so only old or imported ones can cause it |

## Method and numbers

Everything ran in a separate copy with its own target folder. The mobile repository was only read, at `5cc0ace`.

1. **Suite.** 190 tests pass, 2 ignored (the comparisons). Clippy with `-D warnings`, format and `cargo deny` (advisories, bans, licences, sources) are clean.
2. **Own comparison.** New generator, new Swift program and new Rust program; nothing shared with `tools/core-compare`. 2,000 databases with many errors in them, 45 steps each: form edits, new records, completions, deletions, raw deletions and restorations of any record, plans, absences, order. Three devices, merges in one direction at any time, clocks up to 10 days behind and 400 days ahead, and jumps back. Expected for a form edit: the stored record with exactly the changed JSON fields replaced, saved by the mobile layer.

| Result | Count |
|---|---|
| Steps with equal bytes and equal issues | 77,822, of these 12,691 merges and 51,849 edits that changed something |
| Refused by both | 4,633 |
| Refused only by the desktop | 2,648 |
| Different | 1, explained: mobile takes "today" for finished exams from the zone of the machine, which was not the zone of that case |

   The 2,648 are form rules that mobile has in its screens (title, times, ranges, grades, repeat without a due date), plus creating or saving something in a deleted timetable, where mobile only warns. I found no refusal that mobile has and the desktop lacks, apart from the stated time-zone warning.

3. **Restamped fields.** 601,817 fields of changed records in these runs: a new clock without a new value, or the reverse, 0 times.
4. **Undo after a merge.** 15,470 cases (1,200 of the databases): 73,922 fields with a newer value from another device, 0 lost; all converge after the next exchange. 1,539 refused for an old error (B1), 7 because the other device had removed the period of the deleted lesson.
5. **Derived IDs.** Sessions, absences and next tasks are part of the comparison: equal. "Due next lesson" is covered by the W2 review and by the author's comparison, not by mine.
6. **Hostile input**, release build with overflow checks. No panic, also with clocks at both ends of the range and an interval of 2^63 − 1.

| Case | Time |
|---|---|
| Title of 30 MB, save | 0.1 s |
| 10,000 subtasks: create, tick, reverse | 0.7 s, 0.6 s, 1.7 s |
| 100,000 subtasks: create, tick | 29 s, 7 s |
| 10,000 lessons and 10,000 tasks: complete one, delete the timetable, undo | 0.05 s, 2.0 s, 2.3 s |
| Exam in the year 9999 with 200,000 topics, planner | 0.02 s |

   The form is quadratic in the number of subtasks. That does not matter up to some thousands; run edits off the interface thread.

## For the commands

The shape is good: typed errors without user text, changes and undo from one call, several functions in one transaction. Besides S2: `Editing::delete` is public next to `delete_lesson` and does not take the dependent records along, so let commands use it only for reminder rules. Do not keep an `Undo` across a restart (DATA_MODEL, "Undo").

## Not checked

- The author's 1,000 sequences were not run again. Archived timetables, `school`, `schoolYear` and `source_note` are unknown to the mobile core and were checked only by reading and by own cases.
- In my comparison, no `save_bells`, rotation change, `add_timetable`, `duplicate_timetable` or absence settings; there I read the code beside the Swift source.
- Peak memory was not measured. The conversion to the store's `Change` and `create_linked_task` do not exist yet.

**Reviewed content.** SHA-256 of the list below, one line per file as `<git blob hash>  <path>` with a line feed: `68b183a8a220a30dfc1167fd3325c3dec19e17261cb96d37ca27e877a114c5f9`.

```text
1a5c1d592798f4542124d892781e961dc9c17bde  crates/tabula-core/README.md
a1dc12936d997cae3c31c949c120a7a585ff2a9d  crates/tabula-core/src/mutations/absences.rs
fdd5f97e532045c3959c9cc7a57d6971b8ae93a0  crates/tabula-core/src/mutations/bells.rs
400fe93f2857d4a0a43b9cc4d9505bda805b6f55  crates/tabula-core/src/mutations/day_changes.rs
6ba114fc0c7b11dc77e9611a9eb396e155b07931  crates/tabula-core/src/mutations/exams.rs
d2166feaaf9667416b2caa4bc837ea04f4eafb59  crates/tabula-core/src/mutations/lessons.rs
e2853416059426f03a40c06213c718031d0b065d  crates/tabula-core/src/mutations/mod.rs
0019b48a09fcb1ed502121a89853a0b8bf55508c  crates/tabula-core/src/mutations/study.rs
d07f4a4b8fee89b668ea66a468153396e7b94690  crates/tabula-core/src/mutations/subjects.rs
9114642ed8c21716537f245e9cd262cc2f49c433  crates/tabula-core/src/mutations/tasks.rs
0fad3df1ec0c1735defe52359e04acd672add204  crates/tabula-core/src/mutations/terms.rs
1e243ba2a799d661a072f140622a5a256cf03c18  crates/tabula-core/src/mutations/timetables.rs
7264dbe517c794e54f8b9224abde341b1d717889  crates/tabula-core/src/mutations/undo.rs
2b92ede32529f4f5ee24f75b936c5824e460ab17  crates/tabula-core/src/mutations/validation.rs
aea69f3c2671d4614f6afe2a3bcf4336f77ed46b  crates/tabula-core/tests/common/edits.rs
fd13b82cac5072f593026fc42479ab8ded8d6612  crates/tabula-core/tests/compare.rs
a595e4b972f2fa158a780022a3929fdf5ea80690  crates/tabula-core/tests/mutations.rs
793589f48ba1ab30ce8a40d2fe1b277ed2448de7  tools/core-compare/Package.swift
0a7d7494d46cf0a98f32dfc41aa943d75af73eb1  tools/core-compare/README.md
c02c69673e6418ca1ccbcd10c5ce302859859a7f  tools/core-compare/Sources/CoreCompare/Columns.swift
38bb6e6bca8cf58fa9c37e48227e251b70f8b959  tools/core-compare/Sources/CoreCompare/CoreCompare.swift
42e9ed13a28885cd8230efc6df731084fd0e5c1e  tools/core-compare/Sources/CoreCompare/Edits.swift
42ac89c73586a246950674b28d3a80cdc83de959  tools/core-compare/generate.py
ffba15143d26ba4723ccc5bb142f1e2ff6f3ace7  tools/core-compare/run.sh
```

---

# Re-review

Date: 2026-12-30. Same reviewer, new copy of the working tree, own target folder.

## Verdict: PASS

All findings are resolved. One new finding (S6) should be fixed before the undo button is connected.

| Finding | State | Evidence |
|---|---|---|
| B1 undo of a deletion refused | RESOLVED | My two-device case: undo and `Editing::restore` both succeed, the old `danglingReference` is in `warnings`. 34,000 immediate undos after random edits on data with many errors: none refused (before: 10 %) |
| S1 archive blocks an exam elsewhere | RESOLVED | All six cases pass. Open sessions of the archived timetable stay |
| S2 half an edit after an error | RESOLVED | After a failed `save_terms`, `add_timetable` and `save_subject` the session is byte for byte as before, an earlier edit in it stays, and `finish` stores only that one |
| S3 untouched deleted item blocks the form | RESOLVED | Terms and bell schedules: the other change is saved |
| S4 rules without a test | RESOLVED | Of my 63 deliberate errors 58 are caught (before: 36). Two of the other five change no behaviour. Ten new ones aimed at the fixes: all caught |
| S5 fields that belong together | RESOLVED | Exam times: no change instead of a refusal. No link without a due date |

## New: should fix

**S6. Undo can take back half of an edit, and the caller is not told.** "Records deleted since stay deleted" is the right rule, but the other records of the same edit are still taken back. Two reproduced cases, each with a deletion on another device between edit and undo:

- Undo of `archive_timetable`: the timetable stays deleted, but the synced `activeTimetableID` goes back to it, although another timetable is in use. DATA_MODEL says that this value must move to a live one.
- Undo of `complete_exam`: the exam stays deleted, but its open revision sessions come back.

The result is `Ok` with a warning `referencesDeletedEntity`. When every record was deleted since, it is `Ok` with no change and no warning, so the interface would say "undone". Fix: return the IDs that were skipped (for example in `Applied`), so that the command can say "partly undone" or "nothing to undo"; and do not bring back a reference to a skipped record: keep the active timetable, and leave sessions of a skipped exam deleted.

## Judgements

- **Bringing back a record with an old error, where mobile refuses:** right. Refusing would lose the data for good, and the record is no worse than before the deletion. It is only in the README. Add it as a known difference to the parity matrix, at P-050 and P-080, and also at P-059 and P-067, because one such record decides over a whole subject or timetable.
- **Limit of 1,000 parts:** fine. 1,000 is accepted, 1,001 refused; a task with 1,005 can be edited but not grow. A phone has no such limit, so this belongs in the matrix too.

## Notes

- **N8.** Three rules still have no test: undo of a subtask change leaves the subtask, or revives one that was deleted since; stale subtask order is written; the user's own colour name is lost with a new colour. The first was a deliberate error that did not compile in the first round; it survives now.
- **N9.** `Undo::from_json` does not compare the IDs of `before` and `after`. An edited file with two different IDs is applied to the record of `after`. Harmless for a list that the app writes itself.
- N1 to N3 are unchanged; N2 is now in the README.

## Method and numbers

- 206 tests of `tabula-core` and 69 other tests in the same run (store and documentation) pass. Clippy with `-D warnings`, format and `cargo deny` are clean.
- **Own comparison**, 1,200 new sequences on three devices, now with bell schedules (names, labels, periods, weekdays), rotation, free times, adding and copying timetables, and absence settings: 45,261 steps equal in bytes and issues, of these 5,555 merges and 32,966 edits that changed something. 10 sequences differ, all for one reason: adding a timetable with the lesson times of a timetable that is already deleted. Mobile copies them, the desktop uses free times; no screen offers a deleted one. Restores that bring an old error back were counted as refused, as on mobile. After a difference the rest of that sequence is not compared.
- **Restamped fields:** 0 in every batch.
- **`Undo` as JSON:** every undo of the comparison went through it. Refused with a clear error: other version, version as text or as 1.0, missing version, steps or `after`, unknown or wrong type, missing field, bad ID, a list instead of a record, 100,000 levels. Accepted without a panic: a title of 20 MB, a clock at the end of the range, 20,000 copies of the steps (1.6 s).
- Not checked: the author's 600 sequences and 45 deliberate errors were not run again; the time of large edits was not measured again, and each function with several steps now copies the database once more.

**Reviewed content.** SHA-256 of the list below, one line per file as `<git blob hash>  <path>` with a line feed: `df386011df074c233a87ffafc2b4b5aae1eebee65319b7206f5be7ec48928b9c`.

```text
3a1dc75aa12e7d3789b1119b76357119a59e9cba  crates/tabula-core/README.md
533f174fb37764087bbdabcd040beb69c57a711d  crates/tabula-core/src/mutations/absences.rs
1124933199a2bd4f3db474882d3b35c2a03963c3  crates/tabula-core/src/mutations/bells.rs
400fe93f2857d4a0a43b9cc4d9505bda805b6f55  crates/tabula-core/src/mutations/day_changes.rs
83848a499cce7ad147b30512ce8d0d5ce81ff9e7  crates/tabula-core/src/mutations/exams.rs
ec68bdb4f62db18a1d9c9e9b0c012bec03af5b15  crates/tabula-core/src/mutations/lessons.rs
21819dbd24b7b0542c51b654462ad0ed78f21c40  crates/tabula-core/src/mutations/mod.rs
f40f3fdffe96a71e487258116fe419ad5f389415  crates/tabula-core/src/mutations/study.rs
504e386a1932e97c8b7741f8ebc90f1874bc98af  crates/tabula-core/src/mutations/subjects.rs
a513a94d2d5e8b75e970d5f8a699c198850884b3  crates/tabula-core/src/mutations/tasks.rs
60bfadea23e89d9b2a094bc722628c5eb54391d0  crates/tabula-core/src/mutations/terms.rs
51312d53c55672462a4bb325fae3b3ad8d6ac837  crates/tabula-core/src/mutations/timetables.rs
b923cb3a2c0c2a1d94401d39ccd29cadd5f23d25  crates/tabula-core/src/mutations/undo.rs
2b92ede32529f4f5ee24f75b936c5824e460ab17  crates/tabula-core/src/mutations/validation.rs
1b004d84bb674cfe52b244825edd4ea6d949a925  crates/tabula-core/tests/common/edits.rs
fd13b82cac5072f593026fc42479ab8ded8d6612  crates/tabula-core/tests/compare.rs
b7062395e094f3c7ca2f85dc3d555e8813b5fc2b  crates/tabula-core/tests/mutations.rs
793589f48ba1ab30ce8a40d2fe1b277ed2448de7  tools/core-compare/Package.swift
4a3158b6249ae191f3c38b9b99c5deafb20832a7  tools/core-compare/README.md
c02c69673e6418ca1ccbcd10c5ce302859859a7f  tools/core-compare/Sources/CoreCompare/Columns.swift
38bb6e6bca8cf58fa9c37e48227e251b70f8b959  tools/core-compare/Sources/CoreCompare/CoreCompare.swift
31648478864d89debc20bca4fdac69840d5fdc84  tools/core-compare/Sources/CoreCompare/Edits.swift
266f263c5068cbc62d41be6be2fe75b3df15a478  tools/core-compare/generate.py
ffba15143d26ba4723ccc5bb142f1e2ff6f3ace7  tools/core-compare/run.sh
```
