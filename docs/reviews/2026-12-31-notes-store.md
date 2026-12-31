# QA review: note storage (M1, step N4)

Date: 2026-12-31. Reviewer: independent QA; wrote none of the reviewed code. Reviewed: the uncommitted work on `feature/notes-store` on top of `b5f1719`, against the specifications frozen in `fa15a88`. The app was not started.

## Verdict: FAIL (not ready to merge; the fixes are small)

The core is sound. In 680 kills of my own nothing acknowledged was lost, the migration survives a kill at any point, note content has one write path, and every frozen name matches. But two faults can take a student's text away, and both are silent:

- **B1:** a page can be deleted for good one or two days after it was put into "Recently deleted", not after 30.
- **B2:** after one damaged operation, later text is offered back as single letters, with repeated letters missing.

B1 to B5 must be fixed before the merge. A short re-review of those five is enough.

## Blocking

Each has a test that fails today. They are marked `#[ignore = "fails: …"]` so that the gates stay usable: remove the mark with the fix.

| # | Where | Finding | Fix |
|---|---|---|---|
| **B1** | `crates/tabula-store/src/notes/mod.rs:626`, `expired_pages` | **A page is purged too early.** `page_trash` gets a page's time when the daily look first sees it deleted, and loses the row only when a look sees it live. A page that is restored and deleted again between two looks keeps the old time. Test T1: in the trash for 29 days, restored and deleted again on day 29, purged at the look on day 31. A purge cannot be undone. Undo and redo of a deletion do the same. The condition "a backup after the deletion" does not help, because the daily backup is taken just before the look. The existing test puts a look in between and so misses it | In `put` (`store.rs:1150`), delete the row of `page_trash` whenever a live page is written. That is one place, in the same transaction, and covers undo |
| **B2** | `apps/desktop/src-tauri/src/state/notes.rs:237`; `schema.rs:98` | **Text after a damaged operation is not usable.** Each operation is read alone, so typing comes back in pieces of one batch. Equal pieces are then dropped by the `UNIQUE` rule. Test T9: "Anna nesie banány na matematiku", typed letter by letter behind a damaged operation, is offered as 14 single letters. The note is read-only and the history shows only the part before the damage, so the student cannot reach the sentence at all. The bytes are still in the file | Read all lost operations in **one** scan of `check::outline`, which already joins what follows on. Do not drop equal pieces of one find |
| **B3** | `crates/tabula-store/src/backup.rs:318`, `restore_with` | **A restored backup can lose its trash at once.** The restored `page_trash` has old times, the age clock in the lock file has gone on. Test T2: a backup from day 1, restored on day 40 to rescue a page from its trash; the first look purges the page. No command calls `restore` yet, so nobody can meet it today | Empty `page_trash` in `restore_with` |
| **B4** | `state/notes.rs:574`, `keep_notes` | **A page back from the trash is not found by its text.** Only writing into a note clears `are_tended`. After a restore the text waits in `search_pending`, but nobody makes it until the next edit of any note or the next start. Test T7 runs the real thread: found after writing, not found 25 s after the restore. By reading, a search rebuild at the start can meet the same fault, when `keep_notes` finishes its first round before `maintain` has marked the notes. The existing tests call `tend_notes` by hand | Ask the store each round (`stale_notes` is a cheap query) and drop the flag, or clear it in `change` and after `catch_up_search` |
| **B5** | `commands/notes.rs:603`, `create_note_task` | **A task can lead to another page than the one with its block.** The page ID comes from the caller and is not compared with the page of the session. Test T8: stored | Take the page from the session and remove the argument |

## Should fix

| # | Where | Finding |
|---|---|---|
| S1 | `notes/pages.rs:793`, `revert` | Undoing "add word" deletes the record but keeps the word in the tombstone, which is never purged and will sync. DATA_MODEL §3.5a wants it emptied, because the list can hold names of people. Test T3 fails. Before sync at the latest |
| S2 | `notes/mod.rs:388` | A retry with the same ID and bytes but another `seen` is accepted. SYNC_CONTRACT §6.1 and ADR-0003 want `op_id_reused`. Test T4 fails. The app always sends an empty `seen` for an edit, so nothing is lost today |
| S3 | `notes/mod.rs:787` and `:315` | A part that has only an **unchecked snapshot** looks like a new, empty note and can be written to. Test T5 fails. It needs a file whose operations were pruned, so not today; before pruning, import or sync |
| S4 | `crates/tabula-notes/src/recovery.rs:31` | `REFERENCES` has `part`, which is no attribute, and lacks `inkId`: a swallowed drawing would not be offered back. Test T6 goes through all blocks of the list; only `inkBlock` is missed |
| S5 | `notes/mod.rs:561` | A quarantined operation is never tried again. ADR-0003 says "retry after an app update". If a build sets a good operation aside by mistake, the note stays read-only in every later build. Store the app version with the reason, or clear the mark once after an update |
| S6 | `store.rs:1228` | Pages that an older build kept as an unknown root value are listed and can be opened, but every write is answered with `pageMissing`, and after a purge they are back. Tried with a store written by the old build. No released build has made such data; moving them into `entities` once at the start is enough |
| S7 | `commands/notes.rs:618` | `create_note_task` answers an operation over 8 MiB with `malformed`, `write_note` with `tooLarge` |

## The questions

**(a) Durability: good.** Beside the kills: a store written by the crate of `b5f1719` (84 records, 6 undo entries, an import) was opened by this build. Records, undo journal and import journal were equal, a backup was made, an old undo still worked, the device ID stayed. The old build refuses the new file (`NewerSchema` 3 over 2). The migration was killed 48 times (34 before the end of the step, 14 after it) without a change of content. A backup has every byte of the notes. These are kills of the process; **a power cut was not tested**.

**(b) Write path: single, as claimed.** I looked for another way through purge, trash, history, homework, dictionary, import, migration and restore. Content is written only by `write_notes`, by a purge and by the block of a new task, the last two in the transaction of the records. The migration and the replacement of a file are outside it, rightly. Going back in the history is a forward edit of the editor. Every change of records reaches `replace` and so the reminders. Undo of deleting, moving, creating and restoring works; an undo that names a purged page is removed.

**(c) Names: all match.** Tables, columns, `page` (16 fields), `dictionaryWord`, root keys, derived ID and engine were read against DATA_MODEL §3.1, §3.5a, §6.1 and §10.1. The allow-list is compared with EDITOR_SCHEMA by a test that reads the file: 39 elements (all 41 nodes but `doc` and `text`), 10 marks, the four common attributes, `targetPart` and `targetArea` included. The untracked copy of that file equals the frozen one. Content rules are not checked in Rust, as §6 there says. U+00AD and U+200B go before the hash; both check values are right. The gate works per part.

**(d) Known issues**

| # | State |
|---|---|
| KI-8 | closed for storage: `first_bad` finds the bad operation and sets it aside alone |
| KI-10, KI-12, KI-18 | closed with tests (own operations are not checked; 300 devices; `news`, `merge_snapshot`) |
| KI-19 | closed on this side: over 8 MiB is refused before storing. **The splitting is the editor's job** |
| KI-21 | safe, not solved: such a note opens read-only (`has_all`). Good while every operation is kept |
| **KI-7** | **not closed on paper.** No cause is written down, and the test still ignores the refusal (`let _ =`). I could not reproduce it: 0 refusals in 42,099 accepted sets. Make the test assert it, then close it |
| **KI-9** | **open.** Outside input can still take quadratic time. Own notes are fine: 32,000 changes of one attribute 0.16 s, 12,000 scattered deletions 0.58 s |

KI-7 and KI-9 were due "before M1 N4". I would accept moving both to KI-23, because nothing takes outside input: no command calls `restore`, `import` is only for test data, and unchecked operations are given to nobody. That is the lead's decision, and `KNOWN_ISSUES.md` must say so.

**(e) Hostile input: good.** 28,000 random requests in six runs, through all new commands but `dictionary_words`, with wrong IDs, numbers out of order, repeated IDs, changed bytes and pages in every state. No panic reached a command; every acknowledged operation was there with its bytes and page; no holes in the numbers; memory equal to the file.

**(f) Read-only stays read-only.** Newer, damaged, unchecked, foreign and deleted notes get no session, and the store refuses again on its own. Recovered texts are not shown twice; that they can be lost is B2. A piece once dismissed is also not offered if the same text is lost again later.

**(g) Commands: exact.** Handler, build list, capabilities and `commands.ts` name the same 94 commands. All 22 new ones are needed. B5 is the only argument that says too much.

**(h) Speed, release build, 10,000 blocks.** Other builds ran on the computer at the time.

| | Claimed | Two runs here |
|---|---|---|
| Open from a snapshot | 118 ms | 210 and 183 ms |
| Open with 500 later edits | 232 ms | 330 and 524 ms |
| Append, median / p95 | 3.8 / 5.1 ms | 4.2 / 5.2 and 4.4 / 5.4 ms |
| Search | 33 ms | 39 and 51 ms |

Appending is confirmed. The opening times are not; measure them again on a quiet computer before the editor's budget is built on them. After a kill the index catches up, because the mark is in the transaction of the write.

**(i) The three assumptions**

| Assumption | Judgement |
|---|---|
| No archive or cover on a page | right: §3.1 says "a page has no archive field", and there is no cover in the frozen list |
| Restoring this profile's own backup keeps notes readable | sensible, otherwise every restore would close every note until KI-23 is built. But DATA_MODEL §6.1 and ADR-0003 say NULL. **The lead has to decide and change the text.** "Own" means only "lies in the profile's folder" |
| Updates travel as base64 | fine for typing. An own choice of the interface, no stored format |

**The author's explanation of the failed kill batch** (his `timeout` ended the helper) is plausible, but I could not confirm it: 18 attempts with `timeout` did not show the message. None of my 680 kills showed it either.

## What is not done

| Item | Judgement |
|---|---|
| Nothing calls `lost_content` before sync | acceptable: nothing is merged before. The list-item case of the schema review is a test, made with the editor's own binding. S4 first |
| No `attachments` table | acceptable for N4; must exist before the editor offers images or files |
| No daily notes, no page links | acceptable for N4; both are in the M1 freeze and need an owner in the plan |
| Export is content and text only | acceptable |
| Helper process (KI-23) | acceptable while restore, import and sync have no command |
| `KNOWN_ISSUES.md`, ADR-0003 and DATA_MODEL §6.1 ("not yet built") unchanged | update with the merge |

`icu_normalizer` is justified. The lock file also gains `utf16_iter` and `write16`; the licence gate passes.

## For the author of the editor

1. Only `stored` means saved. Keep operations until then and send them again with the **same IDs**, one call at a time.
2. Send **every** update that is not remote, also those the binding makes itself. A hole makes the note read-only at the next opening.
3. **Split a paste before it is applied.** One update over 8 MiB is refused for good. Limits per call: 32 operations, 16 MiB.
4. After `sessionEnded`, open the note again and send only what it does not have.
5. Storage does not check the content of own operations. What the check does not know leaves the note editable but without snapshots; what it finds malformed closes the note at the next opening.
6. Two sessions of one note are possible here. "One editor per note" is the editor's rule to keep.
7. Insert a recovered text and wait for `stored` **before** calling `settle_recovered_text`.
8. Always call `close_note`: it writes the last `lastEditedAt`.
9. `isComplete` of the search is false while a note is being written and for about 15 seconds after. Do not show that as a fault.

## Evidence

| Run | Result |
|---|---|
| Rust tests | notes 40, store 100, app 145 passed, my tests that pass included. Run crate by crate; `tabula-core` and the other unchanged crates were not run |
| Kills while writing, release | 80 + 600, 0 lost; 260 between commit and answer, 619 notes opened from a snapshot |
| Kills in the migration | 12 in debug, 36 in release |
| Format, Clippy, frontend, licence, secret gates | passed |
| **Unsteady test, not from this change** | `a_newer_version_with_right_signatures_becomes_ready_and_survives_a_restart` (updates) failed in one of five runs, while the computer was busy |

Tests added: in `tabula-store` `notes/tests.rs` T1 to T5, in `tabula-notes` `tests.rs` T6, in the app's `commands/tests/notes.rs` T7 to T10. T1 to T9 fail and are ignored. T10 (`random_requests_never_panic_and_lose_nothing_acknowledged`) passes and runs with 1,500 requests; `TABULA_NOTE_REQUESTS` and `TABULA_NOTE_SEED` change it, and in release it needs `--features dev-switches`.

**Not checked:** a power cut, macOS, a full disk while a note is written, the real editor, the author's 2,600 kills (680 of my own instead), and memory use beyond the check's own limit.

---

# Re-review, 2026-12-31

## Final verdict: PASS WITH CONDITIONS

B1 to B5 and S1 to S7 are fixed. Nothing blocks the merge. Conditions:

1. **With the merge:** `the_list_is_the_specification` must be green once `feature/shell` brings `EDITOR_SCHEMA.md`. It fails here only because the file is missing; with the frozen file put in place for one run it passes.
2. **With the merge:** bring `KNOWN_ISSUES.md` and the README of `tabula-notes` up to date (KI-7 to KI-10 below), and add the sentence on the trash to RECOVERY_AND_MIGRATION.
3. **Before any screen offers a restore:** R1.

## The findings

| # | State | Checked |
|---|---|---|
| B1 | fixed | `put` drops the row of `page_trash` with every write of a page, in the same transaction; undo and redo go the same way. T1 now has them too |
| B2 | fixed | the operations are read together. T9 gives the whole sentence; equal paragraphs are joined to the one before, so none is dropped |
| B3 | fixed | T2, and the page goes 30 days after the restore |
| B4 | fixed | T7 with the real thread. Every change of records and every search that waits for text wakes it |
| B5 | fixed | refused in the app (`invalidArgument`) and again in the store; the number of the session is not used up |
| S1–S7 | fixed | T3 to T6 and the new tests. My T12: a word survives three rounds of undo and redo |

**My tests were not weakened.** T1, T2 and T8 got stricter, the others are the same. The changed older expectations are right:

- **Order of recovered text, `Xabcd`:** right. The X was typed in front of "abcd"; this is how the text reads. The old value was the order of typing.
- **Restore of an own backup:** follows the lead's decision. The test proves that only the marks differ: with them set again, the fingerprint over all content is the same.
- **Linked task:** the old one allowed a second task for one block. Now refused.

## The lead's decisions

**After a restore every note is read-only and unread.** Nothing is lost: bytes, numbers, device IDs and snapshots stay, no snapshot can be made over them, and the store refuses writes. Nothing marks them as deleted, so sync would offer them like any stored operation. A purge takes only pages in the trash. One gap remains:

**R1. The trash can take a note that nobody could read.** A restored note opens empty, so it looks as if it could go. If the student deletes the page, it is purged 30 days later although its text is there. T13 shows it (ignored, because no command restores yet). Let `expired_pages` leave out pages with unchecked operations or snapshots. The screen must say "kept, but cannot be shown yet", never show an empty note.

Proposed sentence for RECOVERY_AND_MIGRATION §7: "The 30 days of a page in Recently deleted begin again at the moment of a restore. A page whose content has not been checked yet is not purged automatically."

**KI-7: may be closed.** The test now demands that an accepted note takes an empty edit and a real one, before and after it is reopened. 0 refusals in 20,883 accepted sets here, in the release build, beside the implementer's run. Write down that the cause was never named, only that it no longer happens. **KI-9 with KI-23: agreed.** `what_nobody_has_checked_is_never_read` covers opening, history, search, recovered texts and writing. KI-8, KI-10, KI-12, KI-18 and KI-19 can be closed; KI-21 stays until pruning.

## The additions for the editor

| Addition | Result |
|---|---|
| `taskId` | Good. Upper case and version 4 as DATA_MODEL §1 and ADR-0003 say; a derived ID cannot be taken. An ID that exists, also deleted, is refused unless page, block and operation are the same; then nothing is created. No record can be overwritten or linked. **For the editor:** a retry with another title is answered with the first task; the new title is not stored |
| `isEdit` | Good. I tried text, a mark of alignment, a move, a deletion, a block in the new paragraph, and a filler together with an edit: all count as edits. History, undo and sync see every operation. **R2, small:** an empty paragraph before the **first** block of the note passes as filling, although the comment says "nothing at the top". Only `lastEditedAt` is affected. Correct the rule or the comment |
| `page(id)` | Good. It shows nothing that `pages` and `deleted_pages` do not. Handler, build list and capabilities: the same 95 commands |

## Evidence

| Run | Result |
|---|---|
| Rust, all crates | 515 passed, two of them new and mine; the one failure is the missing specification file, and that test passes with it. The notes crate ran in release |
| Kills on the new code | 250, 0 lost |
| Random requests | 10,000 with two new seeds, no panic, nothing lost |
| Format, Clippy, frontend, licences, secrets | passed |
| Release, 10,000 blocks | open 104 ms, with 500 edits 212 ms, append 3.2 ms (p95 4.1), search 31 ms. **The claims are confirmed**; my higher values before came from a busy computer |

**The updater test is still unsteady.** One of 21 runs of the updater tests failed here, against 0 of 48 claimed. I did not catch which test it was. It is not part of this change, but a gate that fails now and then needs an owner.

Tests added: T11 `nothing_with_content_passes_as_filling` (notes), T12 `a_word_goes_and_comes_with_undo_and_redo` and T13 `the_trash_never_takes_a_page_that_could_not_be_read` (store, ignored until R1).

Not checked: as in the first review.
