# QA review: attachment storage (M1, step N12)

Date: 2027-01-01. Reviewer: independent QA; wrote none of the reviewed code. Reviewed: the uncommitted work on `feature/attachments` on top of `c4e9eba`, against the specifications on `feature/shell` (`0189e97`). The app was not started, no real dialog was shown and no file was opened in another program.

## Verdict: FAIL (not ready to merge; the fixes are small)

**The storage itself is sound.** In 120 kills of my own no acknowledged file was lost and no record was without its file. 18,000 random requests caused no panic in this code. The release rule held against every holder I tried, with one exception that nobody can reach yet (S5). The protocol gives out nothing but pictures, sound and video.

**The working copies are not.** Three faults delete or hide work that a student did in another program (B1 to B3), and one key press too many can run a program (B4). Fix B1 to B4 before the merge; a short re-review of those four is enough.

## Blocking

B1 to B3 have tests that fail today. They are marked `#[ignore = "fails: …"]`; remove the mark with the fix.

| # | Where | Finding | Fix |
|---|---|---|---|
| **B1** | `apps/desktop/src-tauri/src/files/working.rs:77`, `folder` | **After "Keep the new version" the old file and the new one share one working copy.** The folder is handed to the new record, but the old ID still leads to it. The old block comes back with one undo in the editor, or is seen in the history. Then (a) opening it opens the **new** content, and the old content cannot be reached; (b) it says "changed", and "discard" there deletes the copy that belongs to the new file, with everything saved since. Tests: `review_the_old_file_can_be_opened_after_a_new_version_was_kept`, `review_discarding_at_the_old_file_leaves_the_work_on_the_new_one` | When `<ID>.next` exists, that folder is no longer the one of `<ID>`: give the old record another folder |
| **B2** | `working.rs:181`, `tidy` | **A changed copy is deleted at the next start if its name ends in `.partial`.** The app's own leftovers have that ending, and the content is not looked at. The student's changes are gone without a message. Test: `review_a_changed_copy_named_partial_survives_a_start` | Write leftovers under a name no student file can have, or outside the folder of the copy. `write` also overwrites and then removes an existing `<name>.partial` beside the target of "Save a copy" (by reading): same fix |
| **B3** | `working.rs:158`, `remove` | **"Discard the new version" deletes the whole folder.** Office and many other programs save an exported PDF beside the document. It goes too, without a word. `tidy` already knows that such files must stay. Test: `review_discarding_a_version_leaves_other_files_beside_it` | Discard: delete the copy only, and the folder if it is empty. A purge may take everything |
| **B4** | `files/system.rs:77`, `ask` | **Enter or Space answers "Open".** The pinned `rfd` sets no default button, and Windows then takes the first one ([Microsoft](https://learn.microsoft.com/windows/win32/api/commctrl/ns-commctrl-taskdialogconfig), `nDefaultButton`); the first one is "Open". The page decides when the question appears, so it can come up while the student is typing. By reading; no dialog was shown, so there is no test | Put "Cancel" or "Show in folder" first. It is the order of three arguments and of the match below. Check macOS when there is a Mac |

## Should fix

| # | Where | Finding | When |
|---|---|---|---|
| S1 | `files/mod.rs:252`, `clean_name` | Cutting a long name takes quadratic time: 1.0 s, 3.8 s and 15 s for 20,000, 40,000 and 80,000 letters (debug build). `begin_upload` does it **while it holds the lock of all uploads** (`state/files.rs:277`). Only a hostile page sends such a name. Test: `review_an_endless_name_is_cut_at_once` | with B1–B4: cut the input first |
| S2 | `state/files.rs:450`, `open_file` | The "yes" is looked up by the hash of the **stored** file, but the working copy is what runs. A script that was changed in between runs without a question. SECURITY §5.1 says "once per file"; other bytes are another file. Test: `review_a_changed_script_is_asked_about_again` | with B1–B4: use the hash of the copy |
| S3 | `state/files.rs:543`, `tidy_copies` | "Its content is stored" is answered from the records alone. If the stored file is missing (virus scanner, disk fault), the start deletes the last copy. Test: `review_a_start_keeps_the_last_copy_of_a_missing_file` | with B1–B4: ask for the file, too |
| S4 | `attachments/mod.rs:211`, `release_page` | A block in page Q that names the record of page P, without `copy_files`, shows the file until P is purged; then record and file are gone, although a live page names them. By DATA_MODEL §3.7c the editor must make the copy record, so this is its duty, but one forgotten path loses a picture weeks later. Test: `review_a_purge_takes_the_file_of_a_block_in_another_page` | before N13 is accepted: the daily look could make the missing copy records. At the least the rule below |
| S5 | `attachments/mod.rs:434`, `clean_attachments` | A database in `set-aside` that cannot be read counts for nothing. Files added after the restored backup are named only there, and are deleted at the first look after the damage, while the database is kept for thirty days to be rescued from. The comment says it "must not keep every file for good": right for the newest folder, which stays; not for the first thirty days. Test: `review_a_damaged_database_set_aside_today_still_holds_its_files`. No command calls `restore`, so nobody can meet it today | before any screen offers a restore (with KI-41): stop the clean-up for thirty days |
| S6 | `working.rs:132`, `write_partial` | "Save a copy" fails where the mark "from the internet" cannot be written. FAT32 and exFAT have no alternate data streams, so **every dropped or pasted file cannot be saved to an ordinary USB stick**. By reading; no such drive was there to try | before N13: when the student saves a copy, a mark that cannot be set is no failure. For working copies it may stay one |
| S7 | `state/files.rs:524`, `forget_copies` | The automatic purge after thirty days also deletes a **changed** working copy. SECURITY §5: "never deleted unasked" | lead decides; at the least, the delete dialog names changed files |
| S8 | `files/protocol.rs:90` | Headers of a framed site cannot be told from those of the page: the window label is the same. Such a site can show a picture whose ID it knows, not read it. IDs are random, so this is acceptable | N14: test it, as SECURITY §13 says |

## The questions

**(1) Durability: good.** Temporary name, hash while copying, flush, rename, then the record, under the one writer. My kills: 51 hit the middle of a file; files without a record were found (54, counted again at each start), a record without its file never. Eight uploads of the same bytes beside three readers and 20,000 pieces: stored once, whole (`review_uploads_side_by_side_with_readers`). 2 GB from a path took 8.5 s; I read the code for its memory (one buffer of 1 MB) and did not measure it. The step from version 3 to 4 was killed 12 times by the author's test, which I ran; it refuses a newer store. **A power cut was not tested.** Windows has no flush for a folder; that is the same limit as for the database.

**(2) The release rule**

| Holder | Result |
|---|---|
| Block in a live page, page in the trash, history, snapshot | held: the record lives as long as the page |
| Undo of a file addition; undo after a purge | held while the journal has it; the purge removes the entry |
| Kept backup; a restored backup that names a released file | held; the file is still there. What is not, `missing_attachments` names |
| Set-aside database | held, also when the rows are only in its WAL (`review_the_wal_of_a_database_set_aside_counts`). Damaged: S5 |
| Upload in progress | safe: its name is no hash, and only a start clears it |
| Changed working copy | never touched by this clean-up; see B1 to B3 and S7 |
| Copy of a copy after both first pages are purged | held, and the IDs are those of §3.7c |
| Picture pasted, note saved 31 days later | the record is gone, the block shows a gap. Only possible if the editor keeps an operation back for a month; it must not (below) |
| Clock far ahead and back | one jump counts at most 14 days (`review_a_jumping_clock_deletes_nothing_early`). By reading, three jumps could age a file that was **never placed**; acceptable |

**"An unreadable backup stops the clean-up": for ever?** No. It ends when the backup expires, after six months at the latest, because newer ones push it out. Nothing is lost, only space. Nobody is told: one line goes to the error output, without the reason. Acceptable for N12; write the reason to the log, and let the later backup settings show a damaged backup.

**(3) The protocol: good.** An ID only; no path, no query. Label, method and purpose are checked. Headers are those of SECURITY §4, without `Access-Control-Allow-Origin`. Tauri 2.13.1 counts every registered protocol as local (`is_local_url`, read), so a page there **would** have the app's commands. Two things prevent it: HTML is refused by its bytes, and the `sandbox` policy gives an SVG that is opened as a page an opaque origin and no script. Today `frame-src 'none'` stops frames as well. **Both must be seen once in the built app** (below). Ranges are right at every edge; a part is at most 1 MB, a whole answer at most 200 MB, four at a time. The change of the policy in `tauri.conf.json` is exact: `asset:` out, `tabula-file:` into `img-src` and `media-src`, nothing else.

**(4) Opening: the list is complete,** name by name on Windows and macOS. Double endings, trailing dots and spaces, device names, direction characters, streams, length and case are handled. A `.jpg` that is a program asks. `show_file` takes an ID, never a path. Faults: B1 to B4, S2. The mark "from the internet" for dropped and pasted files is **right**: the page cannot know the source, and the mark only adds the system's own protection.

Windows itself calls more types dangerous than the list (`AssocIsDangerous`, asked only, nothing opened), among them `.vb .ws .ps1xml .psc1 .msh .gadget .hlp .bas .csh .ksh .shb .shs .prg .website .theme .appcontent-ms`. SECURITY §5.1 says this check "may add types"; the code does not use it. Proposal to the owner: use it, without disk images, certificates and `.tmp`. `.pyzw`, `.appinstaller` and `.wsb` are in neither list; add them.

**(5) Uploads: good.** Place, repetition, size, base64 and the number of uploads are checked; no size is declared, so none can lie. An abandoned one goes after ten minutes, at the daily look or the next `begin_upload`. Fault: S1.

**(6) Records: good.** One way to write, through `AppState::change`; a test guards it. Exceptions, both fine: the clean-up and "may be run". All names match, `copyOf` and the two sizes included. The five points of "Stored dimensions": one alone cannot be written by type, out of range is refused, odd values read as absent, no `CHECK` in the table, and the file decides the limit of 100 megapixels. Headers only, never more than 64 KB at a time. The height of the placeholder and the size of the card are for N13. An orientation in WebP or PNG is not read; the page may then move once.

The two device-local tables are allowed (§10 does not freeze such tables). Rows for DATA_MODEL §6.1:

| Table | Key and main columns | Status |
|---|---|---|
| `attachments` | **Built** (M1 N12, schema version 4). `id`; `kind`, `sha256`, `byte_count`, `mime_type`, `file_name`, `owner_type`, `owner_id`, `copy_of`, `web_mark`, `pixel_width`, `pixel_height`, `generated`, `derived`, `state`, `server_seq` | **authoritative** |
| `unplaced_attachments` | **Built** (version 4). `attachment_id`; `age_ms` (age clock). Records that no note has named yet | device-local, never synced |
| `run_allowed` | **Built** (version 4). (`sha256`, `ending`): what the student has let run here. Emptied by a restore | device-local, never synced |

**(7) Planner Undo of a file addition: remove it.** The student would press Undo, read that something was undone, and see nothing change: the picture stays. To take back a deleted task they would have to press it once more. Adding a picture also empties Redo of the planner. What the student means, "take the picture out", is the editor's own undo. The thirty-day rule needs no journal. So write no entry, and drop `Journaled::Attachments`, before this format is in students' files.

**(8) Commands: exact.** Handler, build list, capabilities and `commands.ts` agree on the 13 new ones, and N13 needs all of them. Refusals are typed. `save_file` to a place that refuses the file ends as a general storage failure; a reason of its own would help.

## What is not done

| Item | Judgement |
|---|---|
| Size of videos and AVIF | acceptable for N12: absent is allowed. Videos move the page once; say so in PLAN |
| Monthly hash check | acceptable; RECOVERY §4 needs an owner for it in the plan |
| Real dialogs, opening through the file manager, playback, policy in a real web view | with N13, in the built app, **before N13 is accepted**. Include names with `%`, `,` and `&`, an SVG with a script as the address of the window, and Enter in the question |
| macOS | with the first Mac; the quarantine mark is untested |
| Power cut | known limit, as for the database |
| Native review of the dialog texts | with the other texts, before a release |
| Rows of DATA_MODEL §6.1 | **with the merge**: see (6) |
| KI-2, KI-3 | M3. The local states `pending`, `ready`, `released` do not contradict SYNC_CONTRACT §11 |
| KI-41 | the purge part is done and tested; rightly still open |

## For the author of the interface (N13)

1. Insert a block only after `added`. Store its operation at once; never keep it back.
2. **Every** way a block gets into another page (paste, drag, duplicate, move) goes through `copyFiles` first, and the block names the returned ID. Otherwise S4.
3. After `keepNewVersion` put the new ID into the block as one undo step. The old ID stays valid for the history.
4. Undo of an insertion is the editor's undo.
5. Send pieces one at a time; after `wrongPlace` ask `uploadProgress` for the place. Cancel uploads when the note closes, also files of `pickFiles` that are not wanted.
6. Ask with a player's own range requests: above 200 MB an answer without a range is refused.
7. `tooLarge`, `isMissing` and a height beyond a set ratio get the size of a card.
8. Show names with isolated direction.
9. The dialog that deletes a page for good must name files with `hasNewVersion`.

## Evidence

| Run | Result |
|---|---|
| Rust, crate by crate | core 210, notes 47 (release), store 132, app 214 passed; 0 failed. My 3 passing tests included, my 9 failing ones ignored |
| Kills while copying | 2 × 60 and the usual 8: 0 lost |
| Random requests | 3 × 6,000, seeds 11, 222, 3333: clean |
| Secrets, frontend (61), licences, format, Clippy | passed |
| Not run | app, real web view, real dialogs, macOS, FAT or exFAT drive, memory measurement |

# Re-review, 2027-01-01

Reviewed: the corrected work in the same worktree, still uncommitted on `c4e9eba`. Same limits: the app was not started, no real dialog was shown, no file was opened in another program.

## Verdict: PASS with conditions

**The lead may commit this and merge it into `feature/shell`,** together with the three rows for DATA_MODEL §6.1. The other conditions belong to N13 and to the first restore screen, not to the merge.

## The findings

| # | Result |
|---|---|
| B1 | **fixed.** A mark beside each folder names its one owner. My new test follows three versions over a restart and a purge: each opens its own bytes, changed copies stay (`review_three_versions_keep_their_copies_over_a_restart_and_a_purge`) |
| B2 | **fixed.** Unfinished files lie in a folder of their own, or beside the target of "Save a copy" under a random name |
| B3 | **fixed.** Only the copy is deleted; other files stay and are named in the answer. The sentence is right: "Your changes were discarded. Other files you saved in the same folder are still there: essay.pdf." with "Show in folder" |
| B4 | **fixed by reading and by test** (`enter_and_esc_never_open_a_program`): Cancel is the first button, and only the word "Open" opens. See it once in the real dialog, in N13 |
| S1 to S4 | **fixed.** S4: a page that names a foreign record gets its own at the purge; tried with a page and its subpage that name each other's files (`review_a_family_goes_and_the_page_that_names_its_files_keeps_them`) |
| S5 | **open, rightly still ignored.** Before any screen offers a restore, with KI-41. Put it into KNOWN_ISSUES, so that it is not only a mark on a test |
| S6 | **fixed by a simulated disk** (`a_copy_is_saved_where_no_mark_can_be`). Try a real USB stick in N13 |
| S7 | **half done,** see "Changed copies of a deleted page" |

Eight of my tests lost their `ignore` mark. None is weaker; the one for B3 also checks the answer now.

## The lead's two decisions

**(a) Adding a file is no step of the planner's Undo: right, and safe for the editor's undo.** A record is released only if **no stored operation ever named it** for thirty days, or if its page is purged. Operations are never pruned, so one stored insertion holds the file for the life of the page, whatever undo and redo do later. The one gap is a block that was put in and taken out before its operation was stored; it has thirty days to come back.

**(b) Nothing automatic deletes a changed copy: right.** The comparison is by hash. A copy that another program locks completely counts as changed; "keep" and "discard" then answer with a reason, and nothing is lost.

## Changed copies of a deleted page

Today they stay in the profile after the purge, where the app no longer leads to them. Nothing is lost, so this does not stop the merge. As a final rule it is wrong: the student does not find the work, and "Delete permanently" leaves content on the disk that nobody can remove.

**Rule: ask before the purge.**

- **By hand:** the question names the files of the page and of its subpages. After "Delete", the changed copies go too, because the student said so. Other files beside them stay.
  > You changed "essay.docx" in another program and have not kept the new version. If you delete this page for good, your changes are deleted too.

  Buttons: **Cancel** (first), **Show in folder**, **Delete page and changes**.
- **Automatic, after thirty days:** a page with a changed copy is passed over, as one with unchecked notes is. It stays in "Recently deleted" and says why: "Not deleted yet: you have unsaved changes in "essay.docx"."

This needs Rust first: `purge_page` must refuse with the list of changed files unless the call confirms them. The dialog cannot find them itself, because it does not know the IDs in the notes. **Before any screen offers "Delete permanently".**

## DATA_MODEL §6.1

The three proposed rows are right and may be written in as they are.

| | Against the main checkout |
|---|---|
| Names | `id`, `kind`, `sha256`, `byte_count`, `mime_type`, `file_name`, `copy_of`, `web_mark`, `pixel_width`, `pixel_height`, `generated`, `derived` are the fields of §3.6 in the spelling of columns; `owner_type` and `owner_id` are `owner{type,id}`. `state` and `server_seq` are sync state (SYNC_CONTRACT §11), not part of the record |
| `web_mark` | **permitted, no amendment.** `webMark` is in §3.6 and in the frozen list of §10.1. 0 stands for "absent" and must be left out of the wire form |
| `unplaced_attachments`, `run_allowed` | **permitted, no amendment.** §10.1 says that local tables marked device-local are not frozen. They must carry that mark in §6.1, and never sync |

Remove `attachments` from the row of planned tables. SECURITY §5.1 should say that the yes is for the **bytes**: a changed script is asked about again.

## For the author of the interface (N13), in addition to the list above

1. A file is no step of the planner's Undo. Taking a picture out is the editor's undo.
2. `discardNewVersion` answers with `beside`; show the sentence of B3 if it is not empty.
3. Still call `copyFiles` for every paste, drag and duplicate. The repair at the purge is a safety net and reads all notes.
4. Offer "Delete permanently" only after the rule above is built.
5. Look at the real run question, a USB stick, an SVG with a script opened as a page, and playback in the built app.

## Evidence

| Gate | Result |
|---|---|
| Secrets, frontend (61), licences, format, Clippy | passed |
| Rust, crate by crate | app 226, store 134, core 210, notes 47 (release); 0 failed. One more in app and store than claimed: my two new tests |
| Kills while copying, random requests | 60 and 6,000 (seed 4444): nothing lost, no panic |
| Not checked | real web view and dialogs, real USB stick, macOS, power cut, time of the walk through all notes at a purge |

# Re-review 2, 2027-01-01

Reviewed: the uncommitted rule for changed working copies on top of `006fc2b`. Same limits as before.

## Verdict: PASS

**The lead may commit this and merge it into `feature/shell`.** That branch has moved on since the last merge; take it in first and run the gates on the result. Two points below are conditions for the first trash screen, not for the merge.

| Question | Result |
|---|---|
| **A save between `changed_files` and `purge_page`** | **safe.** `purge_page` reads every copy again and compares the exact content. Another content is answered with `unconfirmed` and the new list; nothing has changed then. No copy can be opened, kept or discarded through the app meanwhile, because one lock is held to the end |
| A save during the purge itself | the later content is not the confirmed one, so it stays on the disk. The page is gone by then and the app does not lead to it any more. A matter of milliseconds; accepted |
| **A file held by another program (`change: null`)** | **the page is not purged and the question cannot be answered with yes.** The answer is `unconfirmed`; after the program is closed the earlier confirmation counts again, if the content is the same. Tried with a really locked file: `review_a_held_file_stops_the_purge_until_it_is_free` |
| **A purge cut off by a kill** | **cannot take later work.** The yes is stored as the hash of the content. A start deletes a copy only if it has exactly this hash **and** the record is gone. Killed before the purge: everything is there and the app asks again. Tests: `a_start_finishes_what_was_confirmed`, `review_a_start_keeps_what_was_saved_after_the_purge` |
| **The automatic purge** | keeps the whole family, as often as it looks; after a discard the family goes. **The student is not told yet:** the list of skipped pages ends as one line in the error output, and `DeletedPage` does not carry the reason. No screen shows the trash today |
| The changed `review_three_versions…` | not weakened: it expects the refusal and still finds both changed copies |
| One way to purge | yes, `AppState::purge`; a test looks for a second one |

## Before the first trash screen

1. **Say why a page stays.** For a page past its thirty days ask `changedFiles` and show: "Not deleted yet: you have unsaved changes in "essay.docx"." This text is not in the catalogue yet.
2. **A second sentence for `change: null`.** `pages.purge.changed` is wrong there, because nobody knows whether the file was changed: ""essay.docx" is open in another program. Close it, then delete the page." Offer no "Delete" while one file has `null`.

## Small, no condition

An **unchanged** copy that a program holds during the purge is tried again at the next start, but only goes if its stored file is still there. If not, it stays in the profile for good (by reading). `tidy` could also let an unchanged copy go when its record is gone.

## The documents

They match what is built: the three rows of DATA_MODEL §6.1 and the planned row without `attachments`; KI-43 (S5) and KI-44; PLAN; SECURITY §4, §5 and §5.1 with "exact content"; the limits in EDITOR §2.5. EDITOR §2.5 still says "asks once per file"; SECURITY defines "file" as its content, so this is no contradiction.

## Evidence

| Run | Result |
|---|---|
| Rust, changed crates | app 231 (claimed 229, and my two new tests), store 134; 0 failed |
| Format, Clippy for the workspace | passed |
| Secrets | passed |
| Not run again | core, notes, frontend, licences: claimed by the author |
