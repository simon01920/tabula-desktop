# QA review: editing commands, second batch

Date: 2026-12-30. Reviewer: independent QA; wrote none of the reviewed code. Scope: the uncommitted work on branch `feature/edit-commands-2`, on top of `3ad6680`. No code was changed; my tests ran in an ignored copy. First batch: [2026-12-30-edit-commands.md](2026-12-30-edit-commands.md).

## Verdict: PASS WITH CONDITIONS

The write path, the ownership checks, the grades and the single undo steps hold. **Before the merge:** F1, F2 and F3; all three are small. **Before the screens use the commands:** F4 and F5.

## Findings

| # | Rank | Finding | Place |
|---|---|---|---|
| F1 | Should fix | With free times, `save_bells` takes its limits from the opened form that the web view sends | `commands/edits.rs:1179` |
| F2 | Should fix | One bell form can make the app unusable | `commands/forms.rs:1686`, `:1739` |
| F3 | Should fix | A changed day change gets a new ID for no reason. That breaks links and doubles it across two devices | `commands/edits.rs:929` |
| F4 | Should fix | Finishing an exam twice with a result makes two grades | `commands/edits.rs:658` |
| F5 | Should fix | Four rules have no test | see below |
| F6 | Before sync | `set_active_timetable` writes the synced value | `commands/edits.rs:1295` |

**F1. Limits.** `read_both` checks a form against the opened one when there is no present record, because the core refuses such an edit anyway. For bell schedules that is not true: a timetable with free times is there and has no form. Reproduced: an invented opened form with a name of 300,000 characters, the same name in the new one, and it is stored. Kinds and numbers of periods pass in the same way. Fix: when `opened` is given and the timetable has no schedules now, read the form with `None`. The honest case (another window switched to free times) shows a second problem: with one more schedule for Friday the save silently turns free times back into bell schedules. So a refusal, or `changed`, is better there than saving.

**F2. Overlapping periods.** 200 periods for each schedule and 201 schedules are allowed, and every overlapping pair is a warning. 20 schedules of 200 overlapping periods were saved in 85 s (debug build), with 398,000 warnings and an answer of 90 MB. Each later edit checks the whole data twice, so I expect every edit and also the undo to be as slow; I stopped the run after several minutes without a result for the next steps. A student will not type this, but the web view is not trusted. Fix: about 40 periods and 20 schedules, and at most 100 warnings in an answer.

**F3. The new ID.** The comment says that the core has no form for a change. It does not need one: `add_day_change` with the **existing** ID writes the record in place. I ran it:

| | Delete and create (now) | Same ID |
|---|---|---|
| Records changed | 2, a tombstone each time | 1, only the field `change` gets a new clock |
| Occurrence ID of an extra lesson | new | stays |
| One undo | yes | yes |
| Two devices change it offline, then merge | **two extra lessons** | one |

The ID matters: DATA_MODEL §3.2 links notes to an extra lesson by `addedLesson{overrideID}`, and the reminder of the lesson has it in its ID. Fix: check that the record is live, then call `add_day_change(edit, old, timetable, date, &change)`. No change of the core. Tasks and absences name the lesson and the date and are not touched either way.

**F4. Twice.** A second `complete_exam` with a result finds the exam finished, changes nothing there and adds another grade. A double click is enough. Fix: when the exam is finished already, refuse the result, or answer as saved without it. `create_grade` is there for a second grade.

**F5. Tests.** Of 16 deliberate errors 12 are caught. Not noticed: the absence list ignores its period; weekdays given to the usual schedule; the number of schedules; the number of periods.

## What was checked

**1. Writing and telling.** `state.rs`, `tray.rs` and `reminders/` are untouched, so there is still one way to write. In 1,500 hostile requests over the new commands, mixed with undo and redo, memory always equalled the file, and the reminders were told once for each change and never otherwise. No panic, no new error in the data, and no undo was refused or partial.

**2. Hostile input.**
- *Grades:* `NaN`, `inf`, `-1`, `+1`, `1e3`, `0x10`, `.5`, `1.`, 1000.01, a 20-digit number, empty text; weights 0, 0.001, 100.01 and -1: all refused. 0 to 1000 and 0.01 to 100 pass, with a comma or full-width digits too.
- *Allowances:* 0 to 999; everything else is refused at its field.
- *Study sessions:* at most 20, of 5 to 600 minutes, none twice. The planner bounds its own options, also for 0 and the greatest numbers.
- *Periods:* see F1 and F2.

**3. Owners.** I put the ID of a timetable, a subject, an exam and a task into every command that takes another kind: `notFound` or a missing subject each time, not one byte changed.

| Case | Result |
|---|---|
| Schedules of timetable B in a form of A, seven combinations | refused |
| Period ID of B in a schedule of A | saved, harmless: periods count within their timetable, B stays as it was |
| Grade with the subject of A and an exam of B | saved, as on mobile, where the subject can be chosen freely |

**4. `complete_exam` with a grade.** One edit, one notice, one undo. The undo opens the exam and removes the grade, the redo brings both back. A bad grade leaves the exam open. The exam ID in the form is ignored in favour of the exam that is finished.

**5. `update_day_change`.** Atomic: four different bad replacements left the old change and told nobody. See F3 for the ID.

**6. Study plan.** The preview writes nothing: data, notices and undo list are the same before and after. A slot that a finished session holds gets a second session, as on mobile. A deleted exam is refused. Dates after the exam or in the past are accepted; the planner never proposes them, so the interface should not either.

**7. Archiving the active timetable.** The active value moves to the next one in use. When it is the last one, it stays and no timetable is shown until one is added or restored. The undo brings everything back. An archived one cannot be made active.

**8. Fields left alone.** 3,000 random cases on exams with changes from elsewhere between opening and saving, long texts and unknown kinds included: 2,473 saved, 27,203 fields compared. Each had the student's value where the student changed it, and the present value everywhere else. No needless `changed`. The other 527 were refused for the student's own too long text. Rebasing cannot hide a conflict: it touches only fields that are equal in both forms.

**9. `AnyForm.ts`.** Three more cases in the union. Nothing in the interface uses the type yet, so nothing can break.

**10. Core and store.** `git diff feature/shell -- crates` is empty. That branch has moved on by one commit, documents only.

**11. Gates.** `rust`: 347 passed, 0 failed, 7 ignored. `frontend`: 26 tests, lint, types and build pass.

## Open decision: `set_active_timetable`

**Keep the command, but do not let it write the synced value once sync exists.** P-065 needs it now, mobile does the same, and without sync no phone can switch. But DATA_MODEL §7 is right in the end: a student who looks at last year's timetable on the computer does not want the phone to follow. A choice made now also has the newest clock and would switch the phone at the first sync.

- Keep the name and the arguments. Later the same command writes a value of this computer, and the interface stays as it is.
- The value belongs in the store as a setting of the device, never synced and not in the undo list. All views read "device value if set and in use, else the synced one".
- A new timetable is the one case that should go on writing the synced value, as the core says. Archiving and deleting move it, as now.
- Put it into KNOWN_ISSUES with "before sync writes records". Until then say "on all devices" nowhere in the interface.

## Needs core work

**Ticking exam topics (`examTopicCheck`, DATA_MODEL §3.3).** The core must gain:

1. a record type with `examID`, `topic` and `doneAt`, its root key `examTopicChecks`, and its place in merging, validation, the changed records and undo;
2. the derived ID `tabula.examTopic.v1|…`, tested with the value in DATA_MODEL;
3. an edit that sets or clears a check, only for a topic that the exam has. Clearing empties `doneAt` and keeps the record;
4. moving the check when a topic is renamed, see below.

It does not touch what the mobile apps store: the exam stays as it is, and mobile keeps root keys that it does not know and writes them back. The phone does not show the checks. The type must also be stored by `tabula-store` and be covered by the merge vectors.

**Renaming a topic.** Topics are plain strings without IDs, so the core cannot tell a rename from "one removed, one added". The form has to say it: `save_exam` needs a list of pairs, old and new text. With it:

- the check moves: a tombstone for the old ID, a new record for the new one;
- **open** sessions whose title is the old topic get the new one. Finished ones keep it.

The second point writes `title` of tasks that mobile stores and shows. The data format does not change and the merge treats it as an ordinary edit, but it differs from mobile on purpose: there a topic in a title stays. Without it, a session with the old title counts as renamed by hand and keeps it when the plan is made again. When the list is empty, `save_exam` must give exactly today's result, so that the comparison with the mobile core still holds. Both are edit logic: run that comparison.

## Not checked

The running app, macOS and Linux. The comparison with the mobile core is not needed, because the core is unchanged. F2 was measured in a debug build only.

---

# Re-review

Date: 2026-12-30. Same reviewer, still uncommitted. No code was changed; my tests ran in an ignored copy.

## Verdict: PASS

F1 to F5 are resolved. F6 stays for the sync work. Nothing stands in the way of the merge.

| # | State | Evidence |
|---|---|---|
| F1 | RESOLVED | The 300,000-character case answers `changed` and stores nothing. I read every use of the opened form: it only decides between "refused" and "changed" and is compared, never a source of a limit. 111 invented opened forms for tasks, exams, grades, lessons, subjects and timetables, each on a live, a deleted and a missing record: nothing long was stored. Terms and absence settings hold too. A timetable that has free times now keeps them |
| F2 | RESOLVED | My worst forms are refused in at most 15 ms. The heaviest that I could save, 20 schedules of 14 periods that all overlap, takes 0.26 s in a debug build with 100 warnings in the answer; the next edit takes 0.45 s |
| F3 | RESOLVED | The ID and the occurrence of the extra lesson stay, there is no tombstone, and one undo is enough. Merge of two replicas, one changed by the command and one offline: the same bytes in both directions and **one** lesson, with the newer date and content. A deletion that is newer wins |
| F4 | RESOLVED | A second click changes nothing and tells nobody. A finished exam without a grade gets one; that undo removes the grade only and leaves the exam finished |
| F5 | RESOLVED | The four errors that nothing caught before are caught, and so are six new ones aimed at the fixes |

**Limits of F2.** Mobile's `ShareLimits` is the right source: 20 schedules and 40 periods are what a shared timetable can hold there, so a larger one could not be shared with a phone anyway. Real timetables are safe: mobile makes at most 14 lessons a day, with every break as a period of its own that is 27. What is stored already may be larger and stays editable.

**The rule of F4** is right. A result often comes days after the exam, so "finished without a grade" must accept one.

**The comments** in `Saved.ts` and `Refusal.ts` are generated from the Rust types; the test that compares every binding byte by byte passes.

## Notes, none blocking

- **N1.** A different result for an exam that has a grade is dropped, and the answer is `saved` with nothing changed. Do not offer the result there; open the grade instead.
- **N2.** Finish with a result, open again, finish with a result: two grades. As on mobile.
- **N3.** The limit for overlaps is not checked for a schedule with more than 40 periods. That is possible only where an import has brought such a schedule. Dropping the condition `periods.len() <= PERIODS` in `BellInput::read` closes it.

## Gates, run again

Rust: 352 passed, 0 failed, 7 ignored. Frontend: 26 tests, lint, types and build pass. `git diff feature/shell -- crates` is empty. 1,500 more hostile requests: no panic, memory equals the file, one notice for each write.

Not checked: the running app, macOS and Linux.
