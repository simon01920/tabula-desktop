# QA review: P1 package, technical half

- **Reviewed tree:** `ea76ab7ce17c00d3561f28af296f19c784205bd5` (staged index; `git write-tree` returned the same id at start and end)
- **Reviewer:** independent Opus QA. None of the reviewed text was written by the reviewer.
- **Date:** 2026-12-29

## Scope and method

| Read | Files |
|---|---|
| Fully | build brief v4.2; ARCHITECTURE; ADR 0001–0005; DATA_MODEL; SYNC_CONTRACT; RECOVERY_AND_MIGRATION; SECURITY; PRIVACY; ENTITLEMENTS; AI_AND_COSTS; OWNER_GUIDES_OUTLINE; RELEASE_TEST_MATRIX; TESTING; DEVELOPMENT; SECRETS_MAP; PLAN; DECISIONS; P1_OWNER_SUMMARY; PROJECT_STATE; FLASHCARDS; research note 05 |
| Sampled | EDITOR, ASSESSMENT, DESIGN_PROPOSAL §8, UX_PRINCIPLES §15; research notes 01, 07, 08, 09 |

**Run by the reviewer**

- `bash .work/linkcheck.sh`: exit 0, no output.
- Search of all tracked files for absolute paths, e-mail addresses and key patterns: no hit in the technical files. gitleaks was not re-run.
- SYNC_CONTRACT examples recomputed: both entity payloads are canonical and match their SHA-256; both note byte strings match; the HLC milliseconds equal the stated UTC times.
- DATA_MODEL §3.2: all three UUIDv8 check values reproduce. The ISO weeks of §5.3 are correct.
- AI_AND_COSTS: reservation, unit, net-price and evaluation-cost arithmetic recomputed, plus one infrastructure row. All agree.

**Not checked:** external web sources, except one Supabase Storage point through its documentation; every SQL and Tauri statement (nothing exists to run); provider prices beyond comparison with research note 07.

### Mobile facts verified in the Swift source (mobile revision `5cc0ace`)

Paths: `Core/` = `Packages/TimetableCore/Sources/TimetableCore/`, `UI/` = `Packages/TimetableUI/Sources/TimetableUI/`.

| # | Claim | Evidence | Result |
|---|---|---|---|
| 1 | Merge is per top-level field; an absent key is a value; on a clock tie the greater canonical bytes win and absent loses | `Core/Sync/SyncRecord.swift:103-116, 178-185` | correct |
| 2 | Deleted if and only if delete clock ≥ live clock | `Core/Sync/SyncRecord.swift:118-125` | correct |
| 3 | `createdAt` and `updatedAt` = later; entries equal to `createdAt` omitted | `Core/Sync/SyncRecord.swift:126-128` | correct |
| 4 | Only `subtasks` and `attachments` merge by child | `Core/Sync/SyncMerge.swift:12-13, 78-80` | correct |
| 5 | Derived ID = UUIDv8 from the first 16 bytes of SHA-256 | `Core/Model/TaskRepetition.swift:112-118` | correct |
| 6 | Repeated task: one derived successor, date taken from the old deadline | `Core/Model/TaskRepetition.swift:73-107` | correct |
| 7 | Repeated-task IDs "must stay reusable" after a delete (SYNC_CONTRACT §5) | `Core/Model/TaskRepetition.swift:88-90`, `UI/State/CompletionMutations.swift:29-30` | **wrong**, see S7 |
| 8 | "Due next lesson" is resolved once to a date plus `linkedLesson` | `UI/Tasks/NextLessonResolver.swift:4-6, 26-29, 38-50` | correct |
| 9 | Backup: header line, manifest with byte count and SHA-256, JSON; 64 MB limit; no attachment bytes | `Core/Sync/BackupArchive.swift:5-13, 34-38`, `UI/State/BackupSupport.swift:63-68` | correct |
| 10 | Timetable delete cascade; links of tasks and exams cleared; synced active timetable moved | `UI/Editors/TimetableManagement.swift:101-134` | correct |
| 11 | Three clean-ups after a merge | `UI/State/DatabaseMutation.swift:140-160` | correct |
| 12 | First-sync choices; "Use iCloud" tombstones device-only records; a question only if both sides have live data | `Core/Sync/CloudSync.swift:283-346` | correct |
| 13 | 900,000-byte record limit; newer records hold back the sync state | `Core/Sync/CloudSync.swift:29, 152-154` | correct |
| 14 | Far-future clocks are accepted | `Core/Sync/HybridLogicalClock.swift:16-18` | correct |
| 15 | Fixed settings ID; untouched defaults carry a zero clock | `Core/Model/AppSettings.swift:10-16` | correct |
| 16 | School year 1 September–31 August | `Core/Model/Absence.swift:109-114` | correct |
| 17 | Reminders cover every live timetable | `UI/Reminders/ReminderInputBuilder.swift:3` | correct |
| 18 | CloudKit adapter compiled, never run; no merge vectors in the golden folder | `docs/RISKS.md:108`, listing of `android/golden/` | correct |

## VERDICT: REJECT

Six blocking findings. All are document edits; none needs new research. The foundation (field merge, compare-and-swap, one gapless change counter, append-only operations, contract/plan separation, reserve/commit/release) is sound.

## BLOCKING

### B1. Snapshot coverage becomes false after an epoch change, and text disappears
- **Where:** SYNC_CONTRACT §6.2, §8 ("Server restored from an older backup"), §12.2; DATA_MODEL §6.1 `note_snapshots.covers_seq`; RECOVERY §4 "Sync state damaged".
- **Problem:** Coverage is stored as a server change number. After a restore the server hands out numbers again from the older head. A client snapshot with `coversSeq` 413 then claims to contain new operations numbered 301–413 that it has never seen. They are skipped when loading, and by new devices pulling with `after: 0`; with pruning on they are deleted. The recovery rule resets cursors and row versions only. It does not reset `server_seq` or `covers_seq`, so operations missing from the server also count as sent. The same applies when a kept local copy joins another account. In a profile without an account there is no server number, so no snapshot covers anything.
- **Fix:** Define coverage by content: a map `device_id → highest device_seq`, or the CRDT state vector. Keep `coversSeq` only as a hint valid for one `epoch`. On any epoch or account change, clear `server_seq` on operations, reviews and attachments, and re-offer **all** held operations, including those of other devices. Add this case to M0 (T3) and M3.

### B2. First sign-in uploads local data without asking
- **Where:** SYNC_CONTRACT §12.1 ("If the cloud is empty, Merge runs without a question") against SECURITY §8 ("Never merge silently (on a shared computer it may be someone else's)").
- **Problem:** A new account always has an empty cloud, so the normal first sign-in never asks. On a shared computer one student's timetable, absences and notes go into another student's account. The rule was taken from mobile, where the cloud belongs to the device owner; that does not hold here. It also uploads data of minors without a decision.
- **Fix:** If the local profile has live content, always ask "Add this computer's data to my account" or "Keep separate", with counts. An empty cloud only removes the third option. Add a test.

### B3. PRIVACY states that nothing leaves without an account; that is not true
- **Where:** PRIVACY §1 principle 1 and "Network traffic that happens even without an account: the update check"; the tables in §2.
- **Problem:** ARCHITECTURE §1 and §8 and parity rows P-150, P-153, P-157 and P-164 (all REQUIRED, M2) add share-code upload and lookup, calendar-link import and holiday lookup. A share code uploads a timetable, optionally with open tasks and exams, to a separate service that keeps it 30 days. Holiday lookup sends country and years to third parties. None of these recipients is in the data map.
- **Fix:** Reword: "No school data leaves unless you start a share, link import or lookup." Add rows for the share service (content, 30 days, operator, region), the holiday sources and calendar hosts.

### B4. DECISIONS treats the CRDT deviation as delegated and covered by general approval
- **Where:** DECISIONS L3 ("choice delegated, ADR-0001") and the note under the ADR index ("decided by Fable and awaiting the P1 approval of the plan as a whole").
- **Problem:** ADR-0001 says the opposite: its option 1 is outside the lock and general approval "is not enough". DECISIONS is the declared source of truth, so a later session could read a general yes as approval. ADR-0001, P1_OWNER_SUMMARY, PLAN §13 and PROJECT_STATE are honest about it.
- **Fix:** Status of 0001: "Proposed, **outside L3 as written; needs a separate explicit owner answer**", and exempt it from the note. In ARCHITECTURE §2, mark `yrs` in the `tabula-notes` row "if option 1 is approved".

### B5. The storage policy lets any user bypass the cloud allowance
- **Where:** SYNC_CONTRACT §2.1 policy `own_upload`, §11; AI_AND_COSTS §9.2 ("server reserves space before upload").
- **Problem:** The policy checks only bucket and folder. A signed-in user can call the Storage API directly and upload any number of 50 MB objects without an `attachment` item. The allowance check in `sync_push` is never reached. Files are the largest cost driver (AI_AND_COSTS §8.4), and the client key and code are public.
- **Fix:** Allow the insert only if a `pending` attachment row of that user names the hash and holds reserved space. Compare the real size before `ready`. Sweep objects without a row. Add the direct-upload case to F8.

### B6. PLAN lacks content the brief requires for each milestone
- **Where:** PLAN §5–§8.
- **Problem:** Brief §8 asks for "dependencies, parallel workstreams, file ownership" and "For each milestone, show what can run concurrently, what must finish first, and which evidence closes the milestone." Only M0 has all of it. M1 and M2 have no owned paths. M2 has no concurrency column. M3 has neither dependencies nor concurrency, although B2 needs B1 and B3, B5 needs B4, and B6 needs B1 and B4. M4 has no workstreams. Only M0 names its closing evidence.
- **Fix:** Add the missing columns, a workstream table for M4, and an "Evidence that closes" line for M1–M4.

## SHOULD FIX

### Sync and storage

| # | Where | Problem | Fix |
|---|---|---|---|
| S1 | SYNC_CONTRACT §3, §8; DATA_MODEL §6.1 `dirty` | Lost update: the student edits a record while its push is in flight; the reply clears `dirty`; the newer edit is never sent. Mobile avoids this by comparing payload hashes (`Core/Sync/CloudSync.swift:12-14, 240-246`) | Clear `dirty` only if the stored hash equals the pushed hash, or derive it from hashes as mobile does. Add to F7 |
| S2 | SYNC_CONTRACT §12.2 "Delete cloud data, keep account" against §8 | No column or response field carries "account marked empty". Clients see only a new `epoch`, and the general rule then pushes everything back, which undoes an erasure | Add a reset reason (`restored` or `erased`) to `sync_heads` and every response; on `erased`, ask before any push |
| S3 | SYNC_CONTRACT §4.3; ADR-0005 | The clock guard covers entities only. A review dated 2035 is append-only, sorts last in every replay, and a later "Start over" sorts before it and has no effect | Apply the 5-minute guard and the repair to `reviewedAt` before the first acknowledgement; test it |
| S4 | SYNC_CONTRACT §5 purge | Clients "drop the local copy" and rescue only "unsent text". A page restored or moved offline, without new text, is lost if the purge ran first | Treat any unsent operation **or page-row change** as a reason to keep the full document as "Recovered: …" |
| S5 | SYNC_CONTRACT §2.2 | Only `sync_push` is said to lock `sync_heads`. Purge, attachment `ready`, release and erase also assign change numbers. A pull that reads `head` after the rows can skip a commit | State that every writer of `seq` takes the lock, and that `next` comes from the same database snapshot as the rows |
| S6 | SYNC_CONTRACT §6.1 | Three ways to block a page for good: (a) an operation already stored under the old device is re-queued under the new one, answers `applied`, leaves no row for the new device, and the next one gets `op_gap` for ever; (b) an operation over 8 MB or in quarantine blocks its successors; (c) after pruning, `expected` can no longer be derived from the rows | (a) pull and match by `opId` before renumbering; (b) split large batches in the editor and define a skip marker; (c) keep the highest `device_seq` per page and device in its own table |
| S7 | SYNC_CONTRACT §5; DATA_MODEL §3.7 | "Derived IDs (… repeated tasks) must stay reusable" and "Creating a derived ID that already exists as a tombstone … (a restore)" contradict mobile: a tombstoned next occurrence is **not** re-created | Exclude repeated tasks in both places |
| S8 | SYNC_CONTRACT §8, §10 | A pull page holds 4 MB, one operation or snapshot 8 MB | "At least one item, then up to 4 MB" |
| S9 | SYNC_CONTRACT §2.1, §11 step 4 | "Upload again" cannot repair a damaged object: the path is the hash, clients have no update or delete right, and Supabase refuses an existing path. The server checks only size, so a damaged file of the right size becomes `ready` | On `blob_corrupt`, a server function checks and deletes the object, then sets the row to `pending` |
| S10 | ARCHITECTURE §6, SECURITY §5 against SYNC_CONTRACT §11, DATA_MODEL §6, RECOVERY §2 | Attachment files are "named by generated id" in two documents and by SHA-256 in three | Use SHA-256 everywhere |
| S11 | SYNC_CONTRACT §11 against AI_AND_COSTS §9.3 | Server file clean-up: 7 days after release in one, 30 days in the other | One rule, one place |
| S12 | SYNC_CONTRACT §10, §12.2 | Other devices must learn that the account is gone, but no error code says so; `unauthenticated` means "sign in again" | Add `account_deleted` and how it is established |

### Entitlements and quota

| # | Where | Problem | Fix |
|---|---|---|---|
| S13 | ENTITLEMENTS §4 steps 2–3 | An event is recorded, answered 2xx, then processed. If processing crashes, the provider's retry is dropped as a duplicate. A lost refund or revoke can wait for the weekly check | Retry worker over rows without `processed`; a duplicate stops only if the first was processed |
| S14 | ENTITLEMENTS §4 "Ordering" | "Retrieve the subscription inside the row lock" holds a database transaction open across a network call | Fetch outside, write with a version check, fetch again on conflict |
| S15 | ENTITLEMENTS §2 rule 4, §4 records, §5 | A purchase can be unlinked and claimed by another account, but `usage_period` is keyed by user. Each move gives five new generations. Row 39 carries the counter only after account deletion, and no record field stores it | Key the Pro counter by contract and month |

### Coverage of the brief

| # | Brief's sentence | Gap | Fix |
|---|---|---|---|
| S16 | "Clarify registration, sign-in, email verification, password recovery, and account linking as separate flows. Plan email templates and browser-to-desktop callbacks" | SECURITY §9 covers callbacks only. No document describes registration, linking Google or Apple to an existing e-mail account, or the templates. UX_PRINCIPLES §15 says "no password", while PLAN B3 and SECURITY §9 list password reset | Add a short auth-flow specification. Decide whether passwords exist; dropping password reset needs an owner decision because the brief lists it |
| S17 | "what each service retains" | PRIVACY §8 does not say that text deleted inside a note stays in the operation log: 90 days as proposed, without limit while pruning is off (ADR-0003 says so) | Add it to the retention list and the student text |

### Claims and evidence

| # | Where | Problem | Fix |
|---|---|---|---|
| S18 | ARCHITECTURE §9; owner decision D | The recommended `content-visibility` method is presented without the contrary evidence in research note 09 §6 ("One report: CSS skip hints did not help") | State it beside the recommendation; the owner decides on this |

### Plan realism

| # | Where | Problem | Fix |
|---|---|---|---|
| S19 | PLAN M0 criterion 2, W1–W2 | "Reminder plans equal the fixture outputs" is an M0 criterion, but no M0 workstream builds the reminder planner; P4 (M2) does | Add it to W2 or move the criterion to M2 |
| S20 | PLAN M0 criterion 7 | Omits the 1,000/3,000/10,000-block probes that ARCHITECTURE §9, PLAN §14 and owner decision D promise for M0 | Add P1, P2 and P6 to the criterion |
| S21 | PLAN §5 N4, M1 acceptance | Lost-text recovery is "finished M1" in ARCHITECTURE §10, but no M1 workstream or criterion names it. It mitigates the top-ranked content risk | Give it to N4 (Opus) with T6 and T7 as acceptance |
| S22 | PLAN §4–§7 | Unowned: `tabula-notes` crate; overwritten-values journal; quarantine UI; support report and log-redaction test; age gate, privacy notice and "Download my account data"; security tests SECURITY assigns to M0–M2; text rows P-131, P-132 and P-134 (M0 in the matrix, languages only in M2 P3) | Assign each to a workstream |
| S23 | PLAN W4; DEVELOPMENT | The merge-vector generator needs a Swift toolchain, which is in neither the tool list nor the installs to approve | Add it |
| S24 | PLAN W7 against ARCHITECTURE §5 | M0 tray: popover in one, native menu and tooltip in the other | Choose one |

## NOTES

1. **CRDT ADR.** The deviation, the second reading of "one engine", the in-lock Loro option with its cost, and the missing Rust evidence are all stated openly. The MEASURED labels match research note 05.
2. **Licensing.** `tabula-core` has no path to AGPL code. `fsrs` (BSD-3-Clause) is on the allow list. `yrs` stays outside core. Paid Tiptap packages are banned with a CI check (EDITOR H4). Whether one person holds all rights in the Swift core is correctly left open in ADR-0004.
3. **Edge Functions.** ARCHITECTURE §2 lists them under the public `supabase/` folder; ADR-0004 puts billing and AI functions in a private repository. Say so in the table.
4. **Files and server AI.** PRIVACY §2 says a selected "file" leaves; AI_AND_COSTS §4 sends only extracted text. Use the narrower wording.
5. **Trash without an account.** SYNC_CONTRACT §5 gives purging to a server job. Say who purges in a local-only profile.
6. **Snapshots in the gate.** A newer app raises `block_schema` for every page it edits, so older devices lose write access to those pages even without new blocks. Safe, but worth a line in the update text.
7. **Retry after release.** ENTITLEMENTS §5 does not say what the same request ID returns once its reservation was released.
8. **Usage arithmetic.** PLAN §12 says no milestone fits one 5-hour window. By its own calibration (4.9 M tokens = 17 points, about 29 M per window) Track S and M4 would.
9. **TESTING** starts performance tests at M1; PLAN W9 starts them at M0.
10. **Daily notes.** DATA_MODEL §5.1 creates lesson links on creation; EDITOR §2.1 says nothing is written until the student types. Clarify that this means note content.
11. **Legal wording.** The specifications flag tax and trade-licence questions without concluding. P1_OWNER_SUMMARY §2 item 7 ("very probably needs a trade licence") is stronger than OWNER_GUIDES_OUTLINE §1 ("Flagged, not decided"). Align it, and consider whether the owner's business situation belongs in a public file.
12. **UX_PRINCIPLES §15** says accounts are "still undecided"; the brief requires them as an optional feature. Passed to the second reviewer.
13. **SECRETS_MAP** contains names and procedures only. The `PUBLIC_` prefix is a leftover from a WebView client; networking is in Rust.

## Re-review

Send the new tree id with a list of changed sections. B1, B2 and B5 change protocol or policy text and need a full re-read of SYNC_CONTRACT §2, §6, §8, §11 and §12. The others need a check of the changed lines.

---

# Re-review of tree 63e6ada026dc750262d98196b0fba5071b7b4f7f

- **Date:** 2026-12-29. `git write-tree` returned this id. The verdict above stays as history.
- **Read fully:** SYNC_CONTRACT (all sections), PLAN §2–§14. **Read as diff against the first tree:** all other files in the technical scope, plus P1_OWNER_SUMMARY and PROJECT_STATE. **Not reviewed here:** SHORTCUTS and the design documents (second reviewer).
- **Run:** link checker, exit 0; search for absolute local paths, no hit; recomputation of the SYNC_CONTRACT payload and byte hashes and the DATA_MODEL check IDs, all still match.
- **Limits:** still nothing to execute. SQL, the Storage policy and all Supabase behaviour are judged on paper. gitleaks was not re-run by this reviewer.

## VERDICT: PASS

All six blocking findings are resolved. Three new should-fix findings remain. None loses local data or changes what the owner is asked to approve. N1 must be settled before the M1 storage schema is frozen, N2 and N3 before M3.

## Blocking findings

| # | Status | Evidence |
|---|---|---|
| B1 | RESOLVED | Coverage is a map `device_id → device_seq` in SYNC_CONTRACT §6.2, DATA_MODEL §6.1 and ADR-0003; `coversSeq` never skips or deletes. §8 clears every server number and re-offers operations of all devices. Tests T3 and F10. `epoch_changed` on push is a sound addition: a reused row version could otherwise pass the compare-and-swap |
| B2 | RESOLVED | §12.1 always asks when the local profile has live content; closing the dialog uploads nothing; agrees with SECURITY §8; F10 |
| B3 | RESOLVED | PRIVACY §1–§2 names share codes, holiday lookup and calendar links, with recipients; unknown items are marked UNKNOWN |
| B4 | RESOLVED | DECISIONS L3, ADR index and approvals log require a separate answer; ARCHITECTURE marks `yrs` as conditional |
| B5 | RESOLVED | The insert policy needs an own `pending` row with this hash and live reserved space; size check and sweep; F8. A smaller gap remains, see N3 |
| B6 | RESOLVED | PLAN §3–§8: prerequisites, owned paths, concurrency and closing evidence for every milestone; M4 has workstreams |

## Should-fix findings

| # | Status | Remark |
|---|---|---|
| S1 | RESOLVED | "Unsent" is derived from hashes; §8 still says "push dirty records" in one line (wording only) |
| S2 | RESOLVED | `epochReason`; `erased` is not replaced by a later `restored` |
| S3 | RESOLVED | Guard and order-keeping shift for reviews, undos and resets |
| S4 | RESOLVED | An unsent page-row change also saves the full document |
| S5 | RESOLVED | Every writer of `seq` takes the lock; `head` is read first, in one snapshot |
| S6 | RESOLVED, except N1 | The emptied `void` rows are sound: they keep numbering and `opId` idempotency without a second table, and `pruned` needs a covering snapshot first |
| S7 | RESOLVED | Repeated tasks excluded in both documents; matches the Swift source |
| S8 | RESOLVED | At least one item per page |
| S9 | RESOLVED | Server checks the hash, deletes the object, resets the rows |
| S10 | RESOLVED | SHA-256 names everywhere |
| S11 | RESOLVED | 30 days, defined only in SYNC_CONTRACT §11 |
| S12 | RESOLVED | `account_deleted` through `account-status`; it reveals only whether a random ID exists |
| S13 | RESOLVED | Unprocessed events are retried by worker and by duplicate delivery |
| S14 | RESOLVED | Fetch without a transaction, version check on write |
| S15 | RESOLVED | Pro counter belongs to the contract; T8a, T8b |
| S16 | RESOLVED | SECURITY §9 has the flows and templates; optional password keeps the brief's password reset |
| S17 | RESOLVED | Deleted text in history is disclosed in PRIVACY §4 and §8 |
| S18 | RESOLVED | Contrary report stated in ARCHITECTURE §9 and in owner decision D |
| S19–S24 | RESOLVED | Reminder planner in W2; block probes in criterion 7; lost-text recovery in N4 with T6 and T7; owners assigned; Swift toolchain listed; tray consistent |

Notes 3–6 and 8–13 are addressed, and note 7 in ENTITLEMENTS §5. Notes 1 and 2 needed no change.

## New findings

### SHOULD FIX

| # | Where | Problem | Fix |
|---|---|---|---|
| N1 | SYNC_CONTRACT §6.1 `device_seq_taken`; DATA_MODEL §6.1 UNIQUE (`page_id`, `device_id`, `device_seq`) | Copied data folder: every round **pulls before it pushes**. The second computer therefore receives the first one's operation number 7 while its own, different number 7 is still stored. The local UNIQUE rule rejects it, the pull fails, and the push that would report `device_seq_taken` is never reached. The repair itself also starts with a pull | Treat a pulled operation with the own device ID, a number already used locally and another `opId` as the same signal. In that transaction renumber the local unsent operations under a new device ID first, then store the pulled one. Add the pull-first order to F7 |
| N2 | SYNC_CONTRACT §11 steps 2 and 4, release and sweep rules | An object can exist without a `ready` row: a file added again within 30 days after its release, or an upload that finished before the server confirmed it. The server answers `upload`, Storage refuses the existing path, and the row stays `pending`. In the first case neither job helps: the `pending` row blocks the release deletion, and the sweep needs **all** rows to be `pending`. That file never syncs again; the local copy is safe | In step 2, check the object itself. If it exists with the declared size, set the row to `ready`; if the size is wrong, delete it and answer `upload` |
| N3 | SYNC_CONTRACT §11; PLAN M3 acceptance ("cannot exceed the allowance") | The policy checks that space is reserved, not how much. A modified client can declare 1 byte for many hashes, upload 50 MB for each and never confirm. The objects stay until the daily sweep after the 24-hour reservation | Limit open `pending` reservations per user and add a per-user upload rate, or check sizes from a trigger or frequent job. Word the acceptance as "beyond a stated temporary limit". Add the case to F8 |

### Notes

1. **Skipped operation.** If the damaged operation's content exists nowhere, no healthy snapshot can cover it when later operations depend on it. The page then stays incomplete. Name the way out: the student saves the last readable state as a new page.
2. **Server restore older than an erase or an account deletion.** The restored database has lost that fact, so erased rows or deleted accounts return. The restore procedure needs a separate list of erasures to apply again; the owner's M3 runbook is a suitable place.
3. **P1_OWNER_SUMMARY §1** says "the fixes were re-reviewed". For the technical half this is true as of this section.
4. **PLAN.** N6 and N10 own folders inside the N5 path. N5 finishes first, so one writer per path holds; task briefs should name the split.
