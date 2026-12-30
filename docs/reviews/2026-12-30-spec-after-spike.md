# QA review: specification changes after the M0 spike

Date: 2026-12-30. Reviewer: independent Opus QA, who also reviewed the spike and the notes crate. Working tree over `66e02d5`, eight changed documents, uncommitted. Class: critical (sync protocol). Documents only; the notes crate is reviewed separately.

## Verdict: REJECT

The design is right. The short form of `seen` works, the identity decision is clear, and the results are reported honestly. Three rules are missing or contradict each other, and each can leave a student's edits unsynced or out of order. All three are fixed with a few sentences.

## 1. Blocking findings

### B1. "News since the previous operation" is not defined firmly enough, and one natural reading loses causality

DATA_MODEL §3.6 says `seen` lists what was taken in "since the writer's own previous operation". It does not say what counts as the previous operation if a batch is **refused** or never stored, or how the news is found **after a restart**. With the old full form a mistake healed itself in the next operation. With the short form it never does: an entry left out once is missing for good, and other devices apply the operation too early.

Tested against `Replica` (§3): when a refused batch's news is forgotten, 343 of 1,000 deliveries ended in an error, and in 238 an operation was released before something its writer had seen. ADR-0003 has such a refusal: "If the command is refused for a permanent reason, the editor undoes that one step".

**Text to add to DATA_MODEL §3.6, row "Meaning":**

> News = everything the live document contains from other devices, minus everything listed by this device's **stored** operations on this page. A batch that was refused or never acknowledged does not count: its entries, and its bytes, go into the next batch. After a restart Rust computes the same difference from its stored operations. If it cannot (rows missing, damaged or in doubt), the next operation lists the whole coverage. **Listing too much from the document is harmless; leaving something out is not.**

Say in ADR-0003, `/homework`, that the refused step's bytes are still saved, together with the undo: Yjs has already used up their numbers, and a gap would block every later operation of this device.

### B2. After a server restore, edits can stay unsent for ever, and nothing tells the student

`op_missing` refuses an operation whose `seen` names something the server does not hold; "if it does not have it, the operation stays unsent". This happens without any fault of the student:

1. Device Y writes 50 operations and is thrown away. A snapshot covers them.
2. New device X loads the snapshot. The covered operations are **skipped** (§8), so X never holds them.
3. X's first operation lists everything it contained: `{Y: 50}`.
4. The server is restored to a state before Y's work. X offers its operation: `op_missing` Y 50. X does not have it, and nobody else does.

Every later edit of X on this page waits behind that one. X does hold a snapshot that contains all of Y's text, but snapshots are pushed last, and nothing says that the server counts it. `op_gap` has the same hole for an operation Y 51 that X holds.

**Text for SYNC_CONTRACT §6.1:**

> An operation counts as held if its row exists, **or if a snapshot the server stores for this page covers its number**. The same holds for `expected` in `op_gap`: the higher of the last row and the highest covered number, plus one. If a client gets `op_missing` or `op_gap` for operations it does not have but its snapshot covers, it sends that snapshot first and then repeats. If it has neither, the page shows "Some changes to this page can't be synced yet", and the operations are offered again after every pull and epoch change.

Add the exception to the client order in §3 and this scenario to test F10.

### B3. The way out of a gap is forbidden by the new snapshot rule

§6.1: for a damaged or skipped operation "the client then sends a snapshot of its healthy document that covers the number". §6.2 now says: "A client makes a snapshot only when every operation it holds for the page is ready". The skipped operation sits in quarantine on exactly that device, so it and everything after it are **not** ready there. The snapshot that §6.4 waits for could never be made. After a restart the author's own later edits would also be hidden from the author.

**Text for §6.2 and ADR-0003, snapshot condition 1:**

> Exception: the author's device may count its own skipped operation as covered if the document it makes the snapshot from contains that operation, which means the document was open when the damage was found, or was loaded from a snapshot that already covers it. The skip and the snapshot are then stored in one step, **before** the document is closed. If neither is possible, the page opens read-only with "One change in this page could not be read", and the server and the backups are asked for the operation (RECOVERY §4).

## 2. Should fix

| # | Finding | Fix |
|---|---|---|
| S1 | **Changing the device ID has three open edges.** (a) The old ID may be the 65th entry of the first renumbered operation. (b) The rule while pulling fires only for "this device's ID". After a restore the unsent operations stand under a **former** ID, so the same clash is not recognised and hits the UNIQUE rule. (c) Other unsent operations may list numbers that have just been renumbered; they would then point at somebody else's operation | (a) put an empty operation in front, as at the limit; (b) "any local operation with the same page, device and number but another `opId`"; (c) in the same transaction, replace renumbered numbers in the `seen` of all unsent operations and drop snapshots that cover them |
| S2 | **`Replica` needs one more function.** The author is right that the ready rule needs no change (§3). But §6.4 closes a gap by applying a **snapshot to a loaded note**, and `Replica` can take a snapshot only in `open`. The local and the downloaded snapshot may each cover something the other lacks, so opening again with one of them is not enough | see §3 |
| S3 | **§6.4 without a server.** Its stages start with "pull reached the head" and "24 hours with contact to the server". A student without an account who restores or imports a file with a gap would never be told | if there is no account, or the operation came from a file: show the message at once |
| S4 | **"Save what is readable as a new page"** leaves out the waiting edits without saying so. The student may then delete the old page, and those edits with it | state it: "2 changes are not included. They stay with the old page." Offer the text found in the waiting operations as recovered text, marked as incomplete |
| S5 | **Export and backup of a page with waiting operations** are not specified. RECOVERY §6 exports a snapshot, which may not exist while something waits. The exported snapshot also has no `coverage` listed, but "Restore my own export" needs it for the first `seen` | export the last ready state, the waiting operations with `seen`, and the coverage; name the page in the report |
| S6 | **8 MB or 8 MiB.** ADR-0003 and the crate say 8 MiB (8,388,608 bytes); SYNC_CONTRACT says 8 MB four times. If the server means 8,000,000, an operation in between is stored and then refused | write 8 MiB (8,388,608 bytes) everywhere, for operations and snapshots |
| S7 | **256 MiB of check memory applies to the resulting note, but own operations are not checked.** A very long note keeps growing on its own computer and is then refused on every other one | the writer's device runs the same estimate when it makes a snapshot and warns well before the limit; other devices say "too large for this check", not "damaged". Give the owner this figure with decision D |
| S8 | **The client cannot check a snapshot as written.** §6.2: "a client checks the same before it uses one". A new device does not hold the covered rows; the server skipped them | "as far as it holds the covered operations" |
| S9 | A pruned row must keep `seen`, as §6.1 says for skipped ones. Otherwise the server's closed-coverage check and the full sets fail after pruning | "void rows of both kinds keep `seen`"; also in DATA_MODEL §6.1 |
| S10 | ADR-0003 step 2 calls only "different bytes" under one `op_id` an error; SYNC_CONTRACT also "other `seen`" | "different bytes **or another `seen`**" |
| S11 | ARCHITECTURE §5 D shows `create_linked_task(draft, op_id, bytes)` | add `seen` |
| S12 | "The author's own number absent **or below** `deviceSeq`" allows what DATA_MODEL rules out ("The writer does not list itself") | "absent". Tighten `Replica` too |
| S13 | Device IDs are uppercase text in `seen` and `coverage`, but a Postgres `uuid` comes back in lowercase. A difference in case would give `op_id_reused` or `op_missing` | the server requires uppercase in both maps and compares after conversion |
| S14 | §6.4 names "the device that wrote the missing operation … if known". No record holds a device name | drop it, or add an optional name to the `device` item, with a line in PRIVACY |
| S15 | The new server table `devices` is missing in PRIVACY.md, and §3 does not place `device` in the client order | one line each |

## 3. The short form of `seen`, tested

**Method.** 810 generated notes with real Yjs edits and 107,121 operations. Devices took in only part of what was available; some restored an older state and got a new ID. Each operation has its **true** full set beside the form under test. Every note was delivered 5 times, each operation twice, shuffled, in random portions, with restarts from a snapshot plus all stored operations. Checked at every step: nothing is released before its true predecessors; each snapshot is closed under the true sets; at the end the text equals Yjs and nothing waits. `Replica` as in the working tree, unchanged. Generated text edits, not the real editor.

| Case | Deliveries | Full form | Short form |
|---|---|---|---|
| 4 devices | 1,000 | 0 errors | **0 errors** |
| 4 devices with restores (up to 25 IDs) | 1,000 | 0 | **0** |
| refused batches, news carried on (B1 text) | 1,000 | 0 | **0** |
| refused batches, news forgotten | 1,000 | 0 | **343 refused, 238 released too early** |
| up to 409 device IDs in one note | 50 | 20 refused (over 64 entries) | **0**, with 9 empty carriers |

About 3,200 snapshots of the short form, all closed. About 10,200 restarts, all with the same coverage and the same waiting operations. Mean entries per operation: 0.7 to 1.0 instead of 2.6 to 4.3.

**Counter-examples tried**

| Case | Result |
|---|---|
| First operation of a device | sound: lists everything |
| Restored device with a new ID | sound: starts a new chain with everything, so the old chain is not needed |
| A snapshot cuts the chain | sound: coverage is closed, so everything below it is covered |
| Predecessor compacted away | sound if a stored snapshot covers it, and rows keep `seen` (S9). On the server: B2 |
| Carrier lost, repeated or late | sound: the edit waits for its number |
| Two devices waiting for each other | cannot arise from honest writers, because an operation can only name older ones. Forged ones are both refused with `op_missing`; from a file both wait, see S3 |
| A batch that was refused | **not sound as written: B1** |

**KI-12: I confirm the proposal**, with B1 and S1(a). Keep the last row of the table as a permanent test.

**What must change in `Replica`:**
1. No change to the ready rule, to `receive` or to `MAX_DEVICES`.
2. New: apply a snapshot to a loaded note. Merge the bytes, take the higher number per device as the new coverage (two closed coverages together are closed), drop held operations that are now covered, release what became ready, and return all of it as **one** step for an open editor.
3. New: a function that returns the news for the next own operation, with the B1 rule, cut into portions of 64.
4. Refuse an operation that lists its own device (S12). Correct the comment on `Operation::seen`, which still describes the full form.
5. The new allow-list must accept the empty update (`00 00`), because carriers are empty.

## 4. Snapshots and late operations

- **Can a snapshot claim too much?** Not from `Replica`: coverage grows only with released operations. The server check (`coverage_open`) is sufficient for rows it holds, also with the short form, because every covered row is checked. A claim beyond the rows the server holds must stay **allowed**: after a server restore it may be the only copy (B2). The spec should say so, so that nobody adds that check.
- **A late operation older than the snapshot** is applied, not refused and not re-based: its number is above the device's coverage, its predecessors are covered, and Yjs merges it. A unit test in the crate and T3 show it. Correct in the spec.

## 5. Missing predecessors, §6.4

The principle is right: stored at once, shown to nobody, never dropped, page stays editable, and own operations do not list what waits. The student sees a message after the pull and a stronger one after 24 hours. Silent loss remains possible in the cases of B2, S3, S4 and S5. The 24 hours are reasonable.

## 6. Identity table

Clear, and followed in all JSON examples. No clock node is left in note operations, coverage or `seen`; no device ID is in planner clocks. Mobile is not touched: the HLC strings and `.tabulabackup` are unchanged, and device IDs stay out of exports. ADR-0002's "clock and device ID" wording means the node inside the clock and is still true. Small: the `device` item uses `deviceId`, the operation uses `device`; the table explains it.

## 7. Claims against the evidence

Checked against the spike report, its result files, my three reviews and the arbitration.

- **Correct:** T1–T16 results, 17 of 40 and 7 of 12, 97 of 759, 49 of 100, 48 to 89 ms, 60 and 206 ms, T15 6.4 and 5.3 ms at 145 Hz, save times, upstream issue and fix, "check not passed yet", macOS open. No result is claimed that the sources lack.
- The T15 and save figures are from the author's second run; I measured 5.4 to 8.4 ms with the first version. Same conclusion.
- ADR-0003 defines **MEASURED** as "headless test, 2026-12-29" but now also uses it for the spike. Extend the label.

**DATA_MODEL §6.1 against migration 1 of `tabula-store`:** every built table and column is listed, and nothing is listed as built that is not. Differences, all harmless:
- not mentioned: the CHECK rules that tie `void` and `quarantine_reason` to their times, the unique index for the one settings record, the key column `one` in the two one-row tables;
- "newest two per page kept" is a rule for later code; the store does not enforce it.

Debt row 5 can be closed when this is merged. For the later migration: `seen` as NOT NULL needs a default in SQLite, and the store compares content by columns that must exist in **every** version since the table was added, so `seen` cannot simply be appended to that list.

## 8. Limits

| Limit | Consistent? |
|---|---|
| `seen`: 64 entries, 4 KB | yes, in DATA_MODEL, SYNC_CONTRACT and the crate. 64 entries with 19-digit numbers need 3,777 bytes, so both fit together |
| `sourceBlockIds`: 64 × 36 characters | yes, in EDITOR, ADR-0003 and KI-14 |
| `coverage`: 1,024 devices | only in SYNC_CONTRACT; add it to DATA_MODEL |
| 8 MiB per operation | no: S6 |
| 256 MiB check memory | only in ADR-0003; follow-up in S7 |

## 9. ARCHITECTURE §9

Neutral: both fallbacks have the same rows, the drawbacks of both are named, nothing is decided, and it says that both give up the locked target. Two additions for a fair choice:
- "The two fallbacks named then" leaves out **collapsed sections**, which the old probe table and EDITOR §9 named. Either list it as C or say why it is gone.
- Name the option of doing nothing: long notes stay allowed and are slower.

## 10. Method and content

Read: the full diff, the surrounding sections of DATA_MODEL, SYNC_CONTRACT, RECOVERY_AND_MIGRATION, ARCHITECTURE and both ADRs, migration 1 and the README of the store, `replica.rs`. Simulation in a git-ignored folder. Nothing was edited but this file.

**Not checked:** the server side (it does not exist), the behaviour of the real editor with the short form, legal wording, and the changes to KI-15 to KI-17, which belong to another workstream.

`git hash-object`, paths sorted. SHA-256 over these lines (`<hash>`, two spaces, `<path>`, LF): `9c7b8e5fc7862cbed092c35079882305edc1571727035c3504679fd6ea9f73cf`.

```text
09176776589f1c091ec53dbab841de05affa7c47  docs/ARCHITECTURE.md
55b44f40a3fc3f956aea51a95fd9feab859eb260  docs/KNOWN_ISSUES.md
204d4ff2f8c35982ffdf47ddc67235bb29431f41  docs/TECHNICAL_DEBT.md
a2afc82292b17d9a55f6ca058f4ba01aad235974  docs/adr/0001-crdt-engine.md
5e08c304e08e1a454d53e596e8fc2b179e76d255  docs/adr/0003-editor-persistence-and-authority.md
262c4814b03f4d065fd3d0a64a4be9b0acf2c7d6  docs/specs/DATA_MODEL.md
69d7bb0a4aeb61d670c4658043a521b6d71112fa  docs/specs/EDITOR.md
7f837cb796b522ed630de91ab3f2db36acd968a9  docs/specs/SYNC_CONTRACT.md
```

---

# Re-review, 2026-12-30

Same rules. Ten changed documents, uncommitted, over `66e02d5`.

## Verdict: PASS

All three blocking findings are resolved, and the new rules hold in the tests. The new findings below should be fixed before the M1 work that uses them; none of them has to hold up this change.

## Earlier findings

| # | State | Remark |
|---|---|---|
| B1 | **RESOLVED** | rule tested below: 0 failures, 0 early releases |
| B2 | **RESOLVED** | my scenario, step by step: X's operation gets `op_missing` for Y 50; X sends the snapshot it loaded; the server accepts coverage beyond its rows, counts Y 50 as held and takes X's operation. Y 51 passes `op_gap` in the same way. If Y comes back, its rows are stored below `expected`. If nobody has the content, the page says so. One leftover: N3 |
| B3 | **RESOLVED** | note open when the damage is found: skip and snapshot in one step. Found after a restart: possible only from a covering snapshot; otherwise read-only with a message, and server and backups are asked. No path is silent |
| S1 | **RESOLVED**, better than my text | see "Fresh device ID" |
| S2 | **NOT DONE**, planned | the two `Replica` functions are KI-18, due before the format freezes |
| S3, S4, S5 | **RESOLVED** | see "Silent loss" |
| S6 | **RESOLVED** | 8 MiB everywhere |
| S7 | **RESOLVED** | 192 and 224 MiB, marked PROPOSED; typing is never refused |
| S8, S9, S10, S11 | **RESOLVED** | |
| S12 | **HALF DONE** | the specification says "absent"; `Replica` still accepts it (KI-18) |
| S13, S14, S15 | **RESOLVED** | the PRIVACY text is accurate |

**The two that are not done** are S2 and the code half of S12. Both are crate work, both are in KI-18 with a deadline, and no code uses them yet. Acceptable.

The remarks outside the numbered list are done as well: evidence labels, collapsed sections and "do nothing" in ARCHITECTURE §9, the coverage limit in DATA_MODEL.

## Tests of the written rules

Same method as §3, with an unchanged `Replica`. News is now computed as written: the document minus what this device's **stored** operations list, from the log, also after a restart; refused batches pass their bytes on.

| Case | Notes, operations | Deliveries | Failed | Released too early | Wrong text or still waiting |
|---|---|---|---|---|---|
| 4 devices, restores, restarts, 10 % refused | 300, 36,225 | 1,500 | **0** | **0** | 0 |
| up to 387 device IDs in one note, 10 % refused | 10, 5,021 | 50 | **0** | **0** | 0 |
| clash after a copy and a restore, renumbered under a **fresh** ID | 300 | 1,500 | **0** | **0** | 0 |
| the same, renumbered under the **present** ID | 300 | 1,500 | **1,500** | – | – |

All 2,038 snapshots of the first three cases were closed.

## Fresh device ID

**The deviation is right, and my S1 was incomplete.** The first operation under the present ID lists everything the document contained, so also the operations that are to be renumbered. Under the same ID they would have to come after it. Each would wait for the other; the last row shows it in every case.

**KI-12 is not reopened.** A page gets one more ID per restore or clash that touches it, a handful in real life. The size of `seen` depends on news, not on the number of IDs, and beyond 64 entries carriers keep edits flowing (tested with up to 409 IDs). The first real limit is 1,024 devices in `coverage`; beyond it a page loads more slowly, and nothing is refused.

## Silent loss

| Path | Result |
|---|---|
| No account, or a gap from a file | message at once and in the import report. Closed |
| Save as a new page | count before and after, recovered text offered, warning again when the old page is deleted. Closed |
| Workspace export | ready state with coverage plus waiting and quarantined operations. Closed |
| Notebook export, Markdown, PDF, print | message with the count. Closed |
| Automatic backup | copies the database. Closed |

I found no path left on which an edit disappears without a message.

## New findings, SHOULD FIX

| # | Finding | Fix |
|---|---|---|
| N1 | **A batch over 8 MiB can never be saved as written.** It "counts as refused (its news and bytes go into the next batches), and the editor splits it into several transactions". One transaction gives one update; its bytes already exist and cannot be split into transactions afterwards. Passed on, they make the next batch too large again. It takes a paste of more than 8 MB of text in few blocks, which stays below the 224 MiB check. The student sees "Not saved", but cannot get out of it | the editor estimates bytes as well as memory **before** a paste or import, and inserts large content in several transactions. An update that is still too large is cut by Yjs into consecutive updates (by clock ranges), sent as several operations |
| N2 | **"Nothing that names them has been sent" is not guaranteed** (§6.1, step 4). Push handles items one by one. If the clash appears during a push, the clashing operation is refused, but a later one in the same request that names its number is **accepted**: the server does hold a row with that number, the other copy's. It can then no longer be changed | server: after a refused `noteOp`, the remaining `noteOp` and `noteSnapshot` items of that page in the same request are not processed (`skipped_after_error`). Add it to F7 |
| N3 | Three places still say "two snapshots": DATA_MODEL §6.1 ("newest two per page kept"), §6.4 ("both snapshots"), and ADR-0003 **Load**, which reads only the newest one. An older snapshot that alone covers something would be kept but not used at loading, and operations would wait although the content is there | "the kept snapshots" in all three; Load merges every kept snapshot that covers something the newest does not |
| N4 | **A shared notebook export would contain deleted text.** RECOVERY §6.2 shares pages in the same container, by default "without history". The CRDT snapshot keeps deleted text, because the crate runs without garbage collection: I typed a word, deleted it, and found it in the snapshot bytes. It would also carry the device IDs in the coverage. This is older than the present change, but the new coverage line extends it | for notebook export and "Add as a copy", write a **new** document with only the visible content: no coverage, no device IDs, no deleted text. Say so in PRIVACY. Before any export is built |

**NOTE.** "Fresh" could mean "fresh for this page": an ID that no operation or `seen` of the page contains. When a copied folder clashes on many pages, the second page could then use the ID the first one took, and the account would not collect one device record per page.

## Limits

Consistent in all documents: 64 entries and 4 KB for `seen`; 64 × 36 for `sourceBlockIds`; 1,024 devices for `coverage`; 8 MiB per operation and snapshot; 256 MiB check memory, with 192 and 224 MiB named only in ADR-0003, which is enough.

## Content

SHA-256 over the list, same method: `dba58ae51d39fa86a2c05b7830133771b572eb5e2e22df797a478373e4cfa0b0`.

**Not checked:** a real server, the real editor with the short form, the wording of messages with students, legal wording.

```text
48ab4b1cbb649f9d68176a956e283b45fcf52ce1  docs/ARCHITECTURE.md
33a21037f8e639f18196bb8a95d49e5a5c30d99c  docs/KNOWN_ISSUES.md
204d4ff2f8c35982ffdf47ddc67235bb29431f41  docs/TECHNICAL_DEBT.md
b25e4e5e70bd3669aea54a79c8c3058431453540  docs/adr/0001-crdt-engine.md
80869ccf81b272b3074070066a7ec3c4764f0062  docs/adr/0003-editor-persistence-and-authority.md
aa1726ed83f4300483cec62b642fb7d395c856ae  docs/specs/DATA_MODEL.md
69d7bb0a4aeb61d670c4658043a521b6d71112fa  docs/specs/EDITOR.md
5aa964335575576ebcf7b32eb3c2fc901b5f831c  docs/specs/PRIVACY.md
0ea5d279042cf5654e90d735682b9c6e48b9a376  docs/specs/RECOVERY_AND_MIGRATION.md
0f62c6870a46963f99aa47091a9252598ab81000  docs/specs/SYNC_CONTRACT.md
```
