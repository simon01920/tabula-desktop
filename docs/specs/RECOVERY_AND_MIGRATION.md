# Recovery, export and migration

Status: P1 proposal, nothing implemented. Related: [DATA_MODEL.md](DATA_MODEL.md), [SYNC_CONTRACT.md](SYNC_CONTRACT.md), [SECURITY.md](SECURITY.md), [PRIVACY.md](PRIVACY.md), [../TESTING.md](../TESTING.md). **CONFIRMED** = read in the mobile repository (`Core/` = `Packages/TimetableCore/Sources/TimetableCore/`). Everything else is **PROPOSED**. The one-time import design here is the outline for the later `MOBILE_MIGRATION.md` (M3).

## 1. Ways back, from smallest to largest

| Mistake or fault | Way back | Reach |
|---|---|---|
| Wrong keystroke or action | Undo | this session |
| Another device replaced my value | overwritten-values journal, Restore | 90 days, merging device |
| Page or record deleted | Recently deleted | 30 days for pages |
| Page changed for the worse | note history | 90 days |
| Something disappeared that nobody noticed | automatic local backup | up to 6 months |
| Computer lost or replaced | sign in again, or a workspace export | all synced or exported data |

## 2. Automatic local backups

| Topic | Design |
|---|---|
| Content | the profile database (planner, notes with history and **all their parts**, also those this version cannot open, quizzes, reviews and quiz attempts, own spelling words, settings) plus a list of attachment hashes |
| Method | SQLite online backup to a temporary file → `integrity_check` → compare record counts → flush → rename. An unverified copy never replaces a good one |
| Lesson recordings | the copy holds the rows `lesson_recording` and `lesson_notes_draft`. **The sound of a waiting recording is not in it**, nor in any export |
| When | first start of the day; **before** every migration, import, "replace", first-sync choice, clock repair of more than one day and app update |
| Kept | 7 daily, 4 weekly, 6 monthly; the event-based ones 30 days. At most 2 GB together; the oldest go first, the newest three always stay |
| Attachments | not copied. Files are named by hash and never change; one is deleted only when no live record, no history and **no kept backup** names it |
| Where | app data folder, per account profile |
| Low disk space | keep the newest three, skip the new one, show a warning |

**Said plainly in Settings:** these backups are on the same disk. They help against mistakes and damaged files, not against a lost or broken computer. Next to the text: "Export now" and an optional second folder chosen by the student.
A page deleted permanently disappears from the server at once but can remain in local backups for up to 6 months; the delete dialog says so and offers to delete those backups too. Backups are not encrypted (SECURITY §10) and are removed by "Remove this account's data from this computer".

## 3. Notes and pages

| Feature | Design |
|---|---|
| History | versions by editing session (a pause of 10 minutes or another device). Built by replaying operations into a scratch document. View, compare, copy a part, restore |
| Restore a version | writes **new forward operations**; the version before stays in the history |
| Beyond 90 days | only the content of kept snapshots and backups |
| Recently deleted | pages for 30 days with days left; planner records without a time limit, in one list "Deleted" per type. Subpages return with their parent (`deletedWith`). In a profile without an account the app purges the page trash itself at start-up (SYNC_CONTRACT §5) |
| Delete permanently | purge at once, on the server or in a profile without an account locally; needs confirmation; cannot be undone except from a backup or export, as a new page |

## 4. Faults

| Fault | Detection | Automatic response | The student sees |
|---|---|---|---|
| Crash or power loss while saving | SQLite WAL | uncommitted transaction rolled back; every acknowledged save is present | nothing; at most the last ~100 ms of typing is missing |
| Save fails (disk full, locked) | command error | the editor keeps the batch and retries with the same operation ID; closing the window is held back | "Not saved yet. Free up space", Copy text |
| Database damaged | `quick_check` at start, `integrity_check` before backups and after an abnormal exit | open nothing for writing; keep the damaged file; offer the newest good backup, then sync forward. Unsent operations readable in the damaged file are extracted first | recovery screen with dates and what would be missing |
| Search index damaged | FTS5 integrity check, version mismatch | drop and rebuild in the background | "Rebuilding search" |
| Snapshot damaged | hash | previous snapshot + operations; then all operations | nothing |
| Operation damaged | hash, scratch import | quarantine; ask the server for the same `opId`; look in backups | "One change in this page could not be read", Details |
| AI-written page fails its check | hash and signature before every display (SYNC_CONTRACT §11.1) | not shown, kept; look for a good copy on the server | "Tabula can't confirm where this page came from" |
| Attachment missing or changed | hash on open, monthly check | download again; else look at the task's other device | placeholder with file name |
| Sync state damaged or doubtful | cursor beyond `head`, changed `epoch`, unknown versions | full resynchronisation (SYNC_CONTRACT §8): clear `sync_state` except the device ID, row versions and the server numbers of all operations, reviews, quiz attempts, attachments and snapshots; pull from 0, merge, offer everything missing, also other devices' operations. After an erase, ask first | "Checking your data", then done |
| Data folder copied to a second computer | `device_seq_taken`, or a pulled operation with an own number and another `opId` | new device ID and renumbering of what is really unsent (SYNC_CONTRACT §6.1) | nothing |
| Clock wrong | `clock_ahead` | repair (SYNC_CONTRACT §4.3) | notice only if more than a day |

"Reset sync" in Settings does the sync-state row by hand. It never deletes user data and says so.

After **any** database file is put back from a backup, the app takes a new device ID before the first edit. Otherwise it would number new operations like old ones that other devices already have.

## 5. App and schema upgrades

1. Check the versions (DATA_MODEL §6.2) and free space of at least twice the database size.
2. Verified backup, marked "before update to X".
3. All migration steps in one transaction. Steps are ordered, never changed after release, and tested from **every** released version.
4. Check before commit: integrity, foreign keys, record counts per type, and hashes of `entities`, `note_ops`, `reviews`, `quiz_attempts`, `attachments` unchanged unless the step declares the change.
5. Commit; derived tables are rebuilt afterwards in the background.

| Outcome | Response |
|---|---|
| Step fails | roll back; the file is as before. Recovery screen: Try again, Export workspace, Save support report. The new app does not write to the old schema |
| Killed during migration | rolled back by SQLite; starts again |
| Fault found after commit | restore the marked backup into a second profile, compare, then choose |
| Older app opens a newer database | read-only: view and export work. The updater never offers a downgrade |
| Editor schema change | runs per page on opening, as normal forward operations; must give the same result if two devices do it at the same time |
| Domain `schemaVersion` | changed only together with mobile |

## 6. Export

### 6.1 Workspace export: `.tabulaworkspace` (a ZIP file)

```
manifest.json            format "tabula.workspace", formatVersion 1, scope, createdAt, versions,
                         counts per type, list of files with byte count and SHA-256
planner.tabulabackup     mobile format, all record types incl. pages, links, decks, cards, quizzes, tombstones
notes/<PAGE-ID>.snapshot main part: CRDT document with its coverage; notes/<PAGE-ID>.ops if "Include history"
                         is on, and always for changes that wait or are quarantined
notes/<PAGE-ID>/<n>.*    every other part, same two files; the manifest maps n to part name, engine and versions
                         (part names contain ":", which Windows does not allow in file names)
reviews.ndjson           full review log; quiz-attempts.ndjson likewise
attachments/index.json   records incl. kind and generated data (sources, model, signature); attachments/files/<sha256>
readable/                Markdown by year / subject / page, tasks and exams as CSV, timetable as .ics,
                         quizzes as lists, transcripts (audio: text; lessons: text and .vtt),
                         infographics with their caption, the files of each subject under their real names
```

- `planner.tabulabackup` follows the mobile layout: header line, manifest line with byte count and SHA-256, JSON (CONFIRMED `Core/Sync/BackupArchive.swift`). Mobile keeps unknown root arrays, so the file stays readable there. Mobile accepts files up to 64 MB; "Export for the Tabula app" leaves out the desktop-only arrays.
- `readable/` is for people and other programs. It is never read back; CRDT content and JSON are.
- Pages with changes that wait for a missing part: what goes into each kind of export, and what the student is told, is defined in [SYNC_CONTRACT.md](SYNC_CONTRACT.md) §6.4. Nothing is left out silently.
- A part this version cannot open is exported with **all its operations and snapshots as stored**, whatever "Include history" says, and named in the report.
- Waiting lesson recordings are listed by date as "not included".
- Never included: tokens, the account ID, the sync state (the random device IDs inside note coverage and operations are included, because a restore needs them), cursors, entitlements, the 18+ confirmation, logs.
- AI-written pages are in `attachments/` as signed files; `readable/` lists them by title only. A copy for a browser is a separate action and always carries the security policy (AI_STUDY_TOOLS §5.1).
- Written to a temporary file, opened again and checked against the manifest, then renamed. Attachments that are not on this computer are downloaded first or listed as missing by name.
- Before saving: "This file contains your grades, absences and notes in readable form."

### 6.2 Notebook export

Same container with `scope: "notebook"`: chosen subjects or pages with subpages, their links, attachments incl. AI artefacts, decks and quizzes, plus the minimum context (subject, timetable name, linked lessons and exams). Default for sharing: **without** absences, grades, tasks, reviews, quiz attempts, history and teacher names; each can be added. Pages with waiting changes: SYNC_CONTRACT §6.4.
Import asks one question: **"Add as a copy"** (default; new IDs everywhere, references rewritten: the list of attributes is in [EDITOR_SCHEMA.md](EDITOR_SCHEMA.md) §4, and attachment IDs in part names are rewritten too). A page with a part this version cannot open is not copied, because the references inside it cannot be rewritten; the report names it and suggests an update or **"Restore my own export"** (same IDs, merge). A copied AI-written page keeps its signature, which covers the bytes, not the IDs.

## 7. Restore

### 7.1 Dialog

1. Choose the source: automatic backup, export file, `.tabulabackup`.
2. Check: format, versions, checksums, limits. A damaged file is refused with the reason; nothing has changed yet.
3. Preview: counts per type and year, what is newer here, what is missing (attachments).
4. Choose the mode:

| Mode | Meaning | Default for |
|---|---|---|
| **Bring back selected items** | chosen pages or records return as new mutations; everything else stays | automatic backups |
| **Merge** | field merge. Records deleted later **stay deleted** (mobile rule); the preview counts them and offers "bring these back too" | files |
| **Replace everything** | the workspace becomes the file's content, as new mutations; the rest goes to Recently deleted (CONFIRMED mobile mode `replace`) | never a default; second confirmation |

5. Safety backup, one transaction, result report, "Undo restore" until the next sync push. Sync pauses from step 4 until the student confirms the report.

In every mode the table `lesson_recording` of the file is ignored (its sound is gone), so no recording appears that does not exist.

In every mode an AI-written page is **verified again before it is shown** (SYNC_CONTRACT §11.1). One that fails is kept but not displayed. The check works offline.

The 30 days of a page in Recently deleted begin again at the moment of a restore. A page whose content has not been checked yet is not purged automatically.

### 7.2 Clean installation

Install → "Restore from a file" (no account needed) → new device ID → report. With an account: sign in instead; if both exist, restore first and then choose Merge.

Test: export the typical data set of the release matrix, restore on a clean Windows user profile, compare.

| Compared | Equal |
|---|---|
| Records | canonical bytes per ID, incl. archived timetables, tombstones and unknown fields |
| Notes | content of every page and part, unknown parts byte for byte; with history: number of versions |
| Links | every page link, `sourceNote`, backlink, card, quiz and artefact source resolves as before |
| Attachments | every hash present and opens; kind and generated data identical; every AI-written page verifies again and shows, an altered one does not |
| Reviews, quiz attempts | logs identical; recomputed due dates and scores identical |
| Search | fixed query set gives the same hits |

### 7.3 Recovery after a deletion reached every device

Synthetic case: on 1 March the student deletes the archived timetable "2025/26" and the page "Vectors". All devices sync.

| When | Way | Mechanics |
|---|---|---|
| 5 March | Recently deleted → Restore page | new mutation, newer clock than the tombstone; next pull brings it back on every device. Content was never touched |
| 5 March | Deleted → Restore timetable | the timetable plus a **preview** of what went with it: records of that timetable tombstoned within 10 seconds of it by the same device, and absences and grades removed by the later clean-up. The student confirms the list. The tombstones still hold all values |
| 5 March | links of tasks | mobile's delete clears `subjectID`, `timetableID`, `linkedLesson` on tasks and exams. These values come from a backup from before 1 March; without one they stay empty, and the report says so |
| 20 April | page purged on the server | "Bring back selected items" from a backup of February: a **new** page ID with the same content, links re-created; cards, quizzes and artefacts re-pointed |
| later, or on a new computer | workspace export | as in 7.2, selected items |

Test: two desktop profiles and the simulated mobile client all synced past the deletion; run every row; all three converge, and no later pull deletes the result again.

## 8. Mobile compatibility matrix

What each stage can honestly claim:

| Stage | Proves | Does not prove |
|---|---|---|
| **S** simulated client | our contract is consistent and mobile-shaped data survives | that the real apps implement it |
| **P** provider sandbox | provider formats and signatures (StoreKit, Google Play, Stripe test mode) | real accounts, store review, live keys |
| **L** live device | the tested app build, OS and flow | other versions |

| Capability | S (M3) | P (M3) | L | At desktop release |
|---|---|---|---|---|
| Record encoding, `.tabulabackup` reading and writing | golden files | – | import on a real phone possible **today** through a file, manual | "Import and export Tabula backup files". Claim it for mobile only after the manual check |
| Timetable rules, reminders planning | golden results and plans | – | – | "same rules, tested with the same data" |
| Field merge, tombstones | generated vectors, simulated client | – | mobile project | "desktop to desktop" only |
| Unknown desktop fields survive mobile edits | simulated client; mobile unit tests exist (CONFIRMED) | – | mobile project | no claim |
| Shared tasks, timetable, exams phone ↔ desktop | simulated | – | mobile project | "**not available yet**" |
| Notes, flashcards on the phone | – | – | separate decision | not planned here |
| Archived timetable silent on the phone | – | – | mobile project (entry condition) | not claimed |
| Account linking on the phone | simulated token | auth provider test setup | mobile project | not available |
| Pro bought on the phone, used on desktop | simulated receipt | StoreKit and Play sandbox | mobile project | see [ENTITLEMENTS.md](ENTITLEMENTS.md) |
| Import from CloudKit | invented records in the mobile record format | – | no data can exist yet, see 9.1 | not offered |
| Import from Google Drive files | invented files in the mobile format | – | same | not offered |

## 9. One-time imports from mobile

### 9.1 What exists today (CONFIRMED)

| Source | State |
|---|---|
| `.tabulabackup` | works in the apps; complete except attachment bytes, which are neither synced nor backed up |
| CloudKit | compiled only with a flag that needs the paid Apple account; never run on a device (`docs/RISKS.md`) |
| Google Drive | switched off, no OAuth client (`android/docs/GOOGLE_DRIVE_SETUP.md`) |

So the backup file is the **only** source with real data. CloudKit's private database and Drive's app folder belong to the mobile apps, and a desktop program cannot be expected to read them (ASSUMED). A future mobile version should therefore read its own cloud and hand over a file or push through the contract.

### 9.2 Pipeline (one for all sources)

| Step | Rule |
|---|---|
| 1 Read | a source adapter yields `{type, id, schemaVersion, payload}`. Backup: arrays by root key. CloudKit export: record type, name, `payload`. Drive: gzip JSON `format 1`, one file per device, up to 64 MB (CONFIRMED `android/logic/…/CloudSyncTransport.kt`) |
| 2 Validate | limits, checksum, mobile validation codes (DM §6). Error in one record: quarantine that record, list it. Newer `schemaVersion`: refuse the file |
| 3 Fold | several files or duplicate IDs merge with the normal rules, in any order, with the same result |
| 4 Repair | clocks more than 5 minutes in the future (SYNC_CONTRACT §4.3) |
| 5 Report | counts per type; new, changed, identical, deleted later here; **possible doubles**: same timetable name and school year with other IDs (iPhone and Android histories never shared IDs). Doubles are shown, never joined automatically |
| 6 Apply | safety backup, one transaction, row in `import_batches` with the file hash; sync paused |
| 7 Accept | student confirms; only then the data is pushed |

| Question | Answer |
|---|---|
| Field mapping | none for the 13 types: same names, same JSON ([../ASSESSMENT.md](../ASSESSMENT.md)). Exceptions: `syncEnabled` is ignored; device settings follow DATA_MODEL §7; SF Symbol names stay stored and are displayed through a mapping table; attachment records appear as "file is on the phone" |
| Same file twice | the merge changes nothing; the report says "already imported" (file hash) |
| Interrupted | before step 6 nothing is stored; in step 6 the transaction rolls back; after it the report waits at the next start |
| Reconciliation | counts and hashes per type, source against result; every difference has a reason (newer here, deleted, quarantined). An unexplained difference blocks step 7 |
| Rollback before accept | put back the safety backup, new device ID |
| Rollback after push | "Undo import": records created by the batch and not edited since are deleted; changed values return from the journal, which for imports keeps **all** replaced values until 90 days have passed |
| Phone keeps editing its old store | not merged continuously. A later file can be imported again and merges by clock. No dual sync |

### 9.3 Scope

| Desktop and backend, M3 | Future mobile project |
|---|---|
| Pipeline, backup adapter, adapters for the two record formats with invented fixtures, reports, rollback, simulated client, documentation | reading CloudKit and Drive on the phone, uploading attachment bytes, sign-in, cutover screen, switching off old sync, `archivedAt`, running it on real data |

Cutover outline for that project: update the app → final sync of the old cloud → backup file → sign in → Merge, Keep or Use cloud → compare counts → mark the old cloud "moved" → keep it untouched for 90 days as a way back.

## 10. Test list

| Test | Milestone |
|---|---|
| Kill during save at 200 random points; acknowledged data present | M0 |
| Damaged page, snapshot, operation, index: each row of section 4 | M0–M1 |
| Backup rotation over 200 simulated days, clock changes, full disk | M1 |
| Upgrade from every released version; failure injected at each step | every release from M1 |
| History restore, purge, recently deleted with subpages; local trash purge without an account, also with a wrong clock and without a backup (then nothing is purged) | M1 |
| Snapshot coverage after a change of server numbers: simulated (ADR-0001 T3), then against a real server (F10) | M0, M3 |
| Workspace and notebook round trip; hostile ZIP (paths, size, nesting) | M1–M2 |
| `.tabulabackup` golden files in and out, mutated copies refused | M2 |
| Deletion synced everywhere (7.3); new device ID after restore | M3 |
| Quizzes, attempts and mind maps through backup, export, restore | M2 |
| Fixtures `every-block`, F12 and F13 through backup, export, restore and "Add as a copy" | M1 |
| Recording waiting for its transcript: backup, export, restore. No sound in any of them, no ghost recording | M3 |
| AI artefacts through backup, export, restore; altered page refused | M3 |
| Import: twice, interrupted, doubles, rollback before and after push | M3 |

## 11. Dissent

1. Tombstone plus "newer clock" (D8) restores a **record**, not a cascade. Mobile does not mark which records were deleted together, so restoring a timetable needs the time-window preview, and cleared task links need a backup.
2. "CloudKit export" and "Google Drive import" are named in the brief, but no real data of either kind can exist yet. M3 should build the shared pipeline and test these two adapters with fixtures only.

## 12. Owner choices

| # | Choice | Recommended | Strongest alternative | If deferred | Decide by |
|---|---|---|---|---|---|
| RM-1 | Local backup retention | 7 daily, 4 weekly, 6 monthly, 2 GB, adjustable | 7 daily and 4 weekly (less disk, reach one month) | the default is built and can change later | M1 |
| RM-2 | Second backup folder | optional, off, offered once | leave it to manual export | a broken disk loses data of students without an account | M1 |
| RM-3 | Note history shown | 90 days, same as the server (SC-4) | unlimited on this computer | local operations are kept, nothing is lost | M1 |
| RM-4 | CloudKit and Drive adapters in M3 | fixtures only, not visible in the app | leave them out until the mobile project starts | the brief's importer item stays open | M3 start |
| RM-5 | Password-protected export | not in v1 | add for workspace exports | exports stay readable by anyone who has the file | before beta |
