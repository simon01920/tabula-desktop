# QA review: planner editing in the store (M2)

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

## Verdict: REJECT

One blocking finding with a small fix (B1). The transactions, the migration and the crash behaviour are sound: 480 kills of my own and 60 of the author's loop found nothing. S1 must be solved before an Undo button is built on this.

## 1. Reviewed content

`crates/tabula-store/**`, uncommitted over `fb348e2`, 13 files. SHA-256 over `<blob>  <path>`: `3dee41e974f237ed3aeb01dcc5a05dd9ef56e90f138fe149bdb994e254176438`. The core's `mutations` module, used but not reviewed: `f50786fa74d4c63d74da0e7f263a10753c9619bc3d653a66c6d9368eb6bbcdb3`.

```
7974bce51ea83da103487df813b4b258cebd0486  crates/tabula-store/Cargo.toml
b33d742d80bacbbecb2c0cb86504f77126cb6f41  crates/tabula-store/README.md
1e418da7ad38a316b154054168af71c3c198b82d  crates/tabula-store/examples/search_bench.rs
805d6e4cb55c59f74b1ab78f0d04df403673c419  crates/tabula-store/src/backup.rs
a41eb2c4fb5e8b09e5354e526b0770e2e6480d4e  crates/tabula-store/src/error.rs
c68a0c4412e47820e1fd2386f21f293a0c61dc73  crates/tabula-store/src/files.rs
4274356565d54b21919a83eb67c8f824e8c0f620  crates/tabula-store/src/journal.rs
869638f9e2db1fc620d7a98cea77f81f98b35fe1  crates/tabula-store/src/lib.rs
48cce85ba13c78df0fc1508304fce4f2d2378a55  crates/tabula-store/src/schema.rs
129042da567276850220016cba4729e40c2b38fd  crates/tabula-store/src/search.rs
60f3185bd42f4feddbe91ec509a6ff79eab0d7ca  crates/tabula-store/src/store.rs
3a0bfe10fb5999596126460ae276ad1289ac9e5b  crates/tabula-store/tests/journal.rs
76c6df319e25e0debd4e5180f5fa92efc7bf08a1  crates/tabula-store/tests/store.rs
```

Everything ran in a copy with its own build folder.

## 2. Results

| Check | Result |
|---|---|
| Suite, Clippy with warnings as errors, format | 63 tests pass, clean |
| Kills during random edits, undos and redos | 400: 328 times the last finished step, 72 times one whole step further, **0 in between**. Search against records after each: 0 differences in 12,000 comparisons |
| The author's loop | 60 kills, 0 failures |
| Kills during the step from version 1 to 2 (9,912 tasks) | 80: 73 version 1 without journals, 7 version 2 with both; integrity ok every time, and the next start gives the same content as an undisturbed one |
| Previous build on a version 2 store | refuses to open it ("schema 2 is newer than 1"), reads it, leaves the file byte for byte |
| Version 1 backup into version 2 | restored through the migration, 9,912 tasks, empty journals. Version 2 backups into version 2: covered by the suite |
| Failed migration | nothing changed, backup present (suite; the real step broken off at its end) |
| Stale session of the same store | refused with `Changed`, for saving and for undo |
| Undo against the undo of the core | same bytes for 76 of 76 edits: tasks, exams, subjects, lessons, archiving, resetting. They differ only in S1 |
| Search after 400 random edits, undos, redos and restarts | 0 differences |

**Cost**, release build, development PC, 9,984 records:

| | p50 | p95 |
|---|---|---|
| `save_edit` | 15 ms | **22 ms** |
| the same change without journal (`apply`) | 3.4 ms | 5.4 ms |
| `undo` / `redo` | 25 / 25 ms | 36 / 46 ms |
| `session()`, once | 327 ms | |

Most of the extra time is not the disk: `steps` takes the whole edit back once on a copy of the database, only to learn what belongs to it. After 10,000 edits on a store of 484 records the file is 1.6 MB (0.8 MB before), p95 7.8 ms. The journal does not grow.

## 3. What a student experiences with undo

| Case | Behaviour | Judgement |
|---|---|---|
| Another device changed the same field since | its value stays, the other fields go back | right |
| Newer values came by **import** | the journal is empty, nothing can be undone; the replaced values can be brought back one by one | defensible, if the interface says so before the import |
| Undo of a delete | the record is back with all its fields and newer clocks | right |
| Redo after a new edit | gone | as everywhere |
| Undo of my rename after another device deleted the task | says "changed", but nothing is visible, and the deletion gets a newer time | N1 |
| Undo that is refused | **stuck** | S1 |

## 4. Findings

### BLOCKING

| # | Where | Problem | Fix |
|---|---|---|---|
| B1 | `store.rs`, `Session`, `require_current` | A session is recognised by the number of writes only. A session of **another store** with the same number is accepted. Tested: an edit made in profile B was stored in profile A, which then held B's task, and the returned session shows B's data as if it were A's. Small numbers are equal easily, and switching profiles is planned. | Give every opened `Store` a random or counted token, put it into the session and compare both. Test with two stores, and with a session from before a restore. |

### SHOULD FIX

| # | Where | Problem | Fix |
|---|---|---|---|
| S1 | `take_back` | A refused undo stays first in line for good. A new edit does not help: it is undone, then the same refusal comes again. Only `clear_undo` ends it and throws every older undo away. There is a **second way** into this beside archived timetables: an undo that brings back an error the edit had repaired is refused (`Rejected`); tested with a grade from an imported file. That way also exists in the core. | The core should offer its `Undo` in JSON form. Then the copied rule, `Step`, `steps` and the trial run disappear, links into archived timetables come back, and an edit gets cheaper. For any refusal that remains: remove the entry, say which edit could not be undone, and let the older ones through. |
| S2 | `clear` | The result of the checkpoint is ignored. While another connection reads, `clear_undo` waits 5 s, answers **Ok**, and the deleted text is still in the WAL file (found there 6 times). | Read the "busy" column of the answer; report that the text is not yet gone, and repeat at the next write or start. |
| S3 | `prune` | Expiry trusts the clock. An entry made while the clock was years ahead stays years: still there after 400 days. Undo and redo do not expire anything either; in an app left open an undo worked on an entry 200 days old. | Treat entries from the future as due: keep only what lies between now minus the limit and now plus one day. Prune in `take_back` and when labels or values are read, or once a day. |
| S4 | restore, README | After a restore the old database lies in `set-aside` with its undo journal, and nothing ever deletes it. "Clear" does not reach it. Tested: deleted text was still found there after both clears. | Empty the edit journal of the set-aside file when it is readable; give `set-aside` a time limit; name it in the README beside the older backups. |
| S5 | `overwritten_values` | No upper bound: six imports that change 9,912 tasks each left 118,944 rows and about 35 MB, copied into every backup. `restore_overwritten` reads them all for one value: 343 ms. | Read one row by its number. Set a size limit, or tell the student how much is kept. |
| S6 | schema V2, against the specifications | SYNC_CONTRACT §7 asks for both clocks, the table has the losing one. RECOVERY §"Undo import" needs to know which records an import **created** and which rows belong to one import; neither is stored. A later change needs another migration. | Decide now, while version 2 is unreleased: add the winning clock, a batch number and the created records. |

### NOTES

- N1. Undoing an edit of a record that was deleted elsewhere writes a new time on the tombstone, which could make the deletion win against a later revival on a third device. Better: treat it as "nothing left to take back".
- N2. `create_linked_task` is honest: the block type has no values, so nothing can be passed and nothing is pretended. The task part is tested, with one undo for the whole creation. It checks that exactly one task is new and names its note; other changes in the same edit pass unnoticed, although the README says "creates one task".
- N3. `label` has no length limit and is stored as given. The rule "a code, never a title" rests on the caller.
- N4. DATA_MODEL §6 and the recovery table still say that undo ends with the session. Correct them in the same change.

## 5. Privacy: what someone with the files can still find

| Place | Deleted or replaced text |
|---|---|
| Edit journal | readable for 30 days or 50 edits; longer in the cases of S3 |
| Replaced values | readable for 90 days, **also in every database backup** |
| After "clear" | overwritten in the database and the WAL when nothing else reads (tested: not found any more). `secure_delete` is on, so no vacuum is needed |
| Backups before an import, `set-aside` | complete old text until the file is deleted |
| Free pages of the search index | until used again; stated in the README |
| The drive itself | old blocks of an SSD cannot be overwritten by any program; only disk encryption helps |

**Is the journal in backups a problem?** These `.db` backups are for the student's own computer. Handing one to someone else would hand over up to 90 days of replaced text without a hint. The exchange format, `.tabulabackup`, comes from the core and does not contain the journal. So: keep it in local backups, never offer a `.db` file for sharing, and say so in the README.

## 6. Not checked

- macOS and a real power cut (kills only end the process).
- The note tables, sync, and the conflict filter: not built.
- The core's `mutations` module itself.

## 7. Re-review (2026-12-30)

### Verdict: PASS

`crates/tabula-store/**`, still uncommitted, 13 files; SHA-256 over `<blob>  <path>`: `1cdd8bc63c7592c61ed46762dd25fc6f7db18a628c3e73331516273d9c7da3b5`. Checked in a fresh copy with its own build folder.

| # | Status | Evidence |
|---|---|---|
| B1 | **RESOLVED** | Two profiles with the same content and the same number of writes: `save_edit`, `undo`, `redo`, `restore_overwritten` and `create_linked_task` all refuse the foreign session. A session from before a restore or a restart is refused too (suite) |
| S1 | **RESOLVED** for the student | Both ways into the blocked state: archived timetable (suite), and an edit that repaired an error from an imported file (mine). The refusal names the edit, nothing changes, the older undo works, and redo stays correct. The copied revert rule remains until the core offers its undo as JSON; accepted, as it sits behind one function |
| S2 | **RESOLVED** | The text was searched in all files. Without a reader: `Gone`, not found. With a reader: `HeldByReader`, still found, as reported; gone after the next daily call, and after a restart |
| S3 | **RESOLVED** | Undo prunes first; entries from the future are dated anew (suite). See R1 for the opposite case |
| S4 | **RESOLVED** | Text that lay only in the undo journal is gone from `set-aside` right after a restore. Limits of 30 days and 10 folders: suite |
| S5 | **RESOLVED** | Limit of 16 MB in whole imports (suite); one value is read by its number. The 343 ms were not measured again |
| S6 | **RESOLVED** | Both clocks, `import_batches` and `import_created` are in version 2 and filled (suite). `file_sha256` waits for the importer |

**Tests:** 20 unit, 48 integration, 1 doctest pass; Clippy and format clean.
**Kills:** 100 of my own at random moments during edits, undos, redos, clearing and expiry; 40 each of the author's three loops (edit, first start, restore). No split state, integrity ok each time.

### New findings, not blocking

| # | Where | Problem | Fix |
|---|---|---|---|
| R1 | `prune`, `tidy_set_aside` | A clock that is far **ahead** for a single start deletes the undo journal and every folder in `set-aside`, so also the old database that a restore had just replaced. Tested with ten years: 1 folder before, 0 after. The README names only a clock set far back. | Always keep the newest folder in `set-aside`, and name this case in the README. |
| R2 | `finish_edit` | An edit made on store B but saved with A's **own** session is still accepted: the token is in the session, not in `Applied`. It takes a mistake in the caller. | Say in the documentation that `applied` must come from this session, or carry the token along when the core changes next. |

Not checked: macOS, a real power cut, the speed after these changes.

## 8. Second re-review (2026-12-30)

### Verdict: PASS

`crates/tabula-store/**`, uncommitted, SHA-256 over `<blob>  <path>`: `578481ffa0f9b4ada740cc688b8182b6f445652b096fac429563ac6c8cfb4fec`. Fresh copy, own build folder. The core's editing module was used, not reviewed.

| Claim | Status | Evidence |
|---|---|---|
| Undo as JSON, no second revert rule | **CONFIRMED** | The rule exists only in the core's `undo.rs`. The store reads the JSON just to name `skipped` records; `put_back` for imports sets one field and is no copy of the rule |
| R1 | **RESOLVED** | One start a year ahead, then back: 2 of 2 set-aside folders, the replaced value and the undo are still there. If the clock jumps again and again, each jump costs up to 14 days: the undo was gone at the third; the newest folder stays |
| R2 | **RESOLVED** | An edit made on B is refused by A although A's own session is valid. Also refused: an edit from before a restore, and the same edit saved twice |

**Tests:** 20 unit, 51 integration, 1 doctest pass; Clippy and format clean. **Kills:** 100 of my own over edit, undo, redo, clearing and expiry; 30 each of the author's edit, first-start and restore loops. No split state.

**R3, not blocking, `take_back`:** an undo entry that cannot be read, for example of a later JSON version, makes every undo fail with a decode error, and the older ones stay unreachable (tested). It cannot arise from today's code. Before the version is ever raised: drop such an entry and report it, as for `Refused`.

Not checked: macOS, a real power cut, speed.
