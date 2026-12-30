# Data model

Status: P1 proposal, nothing implemented. Related: [SYNC_CONTRACT.md](SYNC_CONTRACT.md), [RECOVERY_AND_MIGRATION.md](RECOVERY_AND_MIGRATION.md), [../ASSESSMENT.md](../ASSESSMENT.md) (mobile entities), ADRs [0001](../adr/0001-crdt-engine.md) (CRDT engine), [0002](../adr/0002-sync-and-conflicts.md) (sync), [0003](../adr/0003-editor-persistence-and-authority.md) (editor persistence), [0005](../adr/0005-spaced-repetition.md) (spaced repetition).

**CONFIRMED** = read in the mobile repository; paths are relative to that repository. `Core/` = `Packages/TimetableCore/Sources/TimetableCore/`, `UI/` = `Packages/TimetableUI/Sources/TimetableUI/`, `DM` = `docs/specs/DOMAIN_MODEL.md`. **PROPOSED** = our design; everything not marked is PROPOSED. All examples are synthetic; short IDs such as `L-ALG` stand for UUIDs.

## 1. Rules inherited from mobile (CONFIRMED)

The desktop adopts these unchanged. The field tables of the 13 mobile record types are in [../ASSESSMENT.md](../ASSESSMENT.md) and are not repeated here.

| Rule | Where |
|---|---|
| Encoding: sorted keys, compact, nil omitted, instants = integer ms, `yyyy-MM-dd`, `HH:mm`, ISO weekday, **uppercase UUID**, unions as `{"kind":…}` | DM §1; `Core/Support/TabulaJSON.swift` |
| Every entity and child carries `meta {createdAt, updatedAt, isDeleted, fieldClocks}` with HLC strings | DM §2.2; `Core/Model/HLCTimestamp.swift` |
| Delete = tombstone; every reader skips tombstones | DM §2.1 |
| Unknown keys on root, entities and children survive decode, re-save and merge. Keys **inside** embedded value objects (`rotation`, a `Period`, `linkedLesson`…) do not | DM §7.3 |
| New optional top-level field, new root array, new value of an open vocabulary: no `schemaVersion` bump. New case of a closed union, rename, changed meaning: bump | DM §7 |
| Derived IDs = UUIDv8 from the first 16 bytes of SHA-256(name) | `Core/Model/TaskRepetition.swift` |
| Occurrence IDs are frozen: `lesson:<UUID>:<yyyy-MM-dd>` and `override:<UUID>` | DM §8 |
| All maps and arrays except `subtasks` and `attachments` merge as one value | `Core/Sync/SyncMerge.swift` |

## 2. New fields on mobile entities

All optional, all top-level, so mobile keeps them without understanding them. The names are **reserved**: the mobile project must not reuse them with another meaning.

| Entity | Field | Type | Meaning |
|---|---|---|---|
| `timetable` | `archivedAt` | instant | present = archived. Restoring from the archive removes it |
| `timetable` | `schoolYear` | LocalDateRange | for example `{"end":"2027-08-31","start":"2026-09-01"}`. Absent = show under the year the timetable was created, by the mobile 1 Sep–31 Aug rule (CONFIRMED `Core/Model/Absence.swift`) |
| `timetable` | `school` | string | free text, a grouping label only |
| `subject` | `continuesSubjectID` | subject ID | "this is the continuation of last year's subject". Set only by the student |
| `task` | `sourceNote` | `{pageID, blockID}` | where the task was written |

`sourceNote` is written as a whole and never extended with new inner keys, because mobile drops unknown keys inside value objects.

## 3. New record types

Same `id` + `meta` + merge rules as mobile entities. Root key = the array name used inside a `TabulaDatabase` document.

### 3.1 `page` (root key `pages`): metadata only, content is in the CRDT document

| Field | Type | Notes |
|---|---|---|
| `title` | string | the only copy of the title; not in the CRDT document |
| `kind` | open: `note`, `daily`, `template` | |
| `icon` | string opt | emoji |
| `subjectID` | subject ID opt | home of the page. Absent = independent note |
| `parentPageID` | page ID opt | subpage |
| `sortKey` | string | fractional index; ties by `id`. Moving one page writes one row (mobile's integer order rewrites many rows and can revive deleted subjects, CONFIRMED `docs/RISKS.md`) |
| `dailyDate` | LocalDate opt | `daily` only |
| `isFavourite` | bool opt | |
| `lastEditedAt` | instant | written with the first content edit of a session, then at most every 10 minutes and on close. It is the page's liveness signal, see 3.9 |
| `deletedWith` | page ID opt | set on subpages deleted together with a parent, so Restore can bring back the group |

ID: random UUIDv4, except daily notes: `tabula.page.daily.v1|<yyyy-MM-dd>` (+ `|<attempt>` if that ID was purged). Two offline devices that both open "today" therefore get **one** page, and their texts merge. Creating a daily note writes the page row and its lesson links (metadata) but **no note content** until the student types.

A page has no archive field: when its subject's timetable is archived, it is listed under "Earlier years" but **stays editable**. It has no synced `min_reader_schema` field either: the gate is derived as the highest `block_schema` among the page's operations and snapshots, computed in Rust before the editor mounts, and may only be cached locally (ADR-0003).

### 3.2 `pageLink` (root key `pageLinks`): page ↔ lesson occurrence or exam, many-to-many

| Field | Type | Notes |
|---|---|---|
| `pageID` | page ID | |
| `target` | open union | `lesson{lessonID,date}` · `addedLesson{overrideID}` · `exam{examID}` |
| `role` | open: `notes`, `catchUp` | |
| `catchUpState` | open, opt: `notStarted`, `inProgress`, `done` | `catchUp` only. **Not attendance**: the `absence` record is never read from or written by this field |
| `subjectID`, `timetableID` | snapshot, opt | as in `absence` |
| `subjectName`, `start`, `end`, `lessonType` | snapshot, opt | what the lesson was called and when it took place |

ID, so that the same link made on two devices is one record:

| Target | Name string |
|---|---|
| lesson | `tabula.pageLink.v1\|<PAGE>\|lesson\|<LESSON>\|<yyyy-MM-dd>` |
| added lesson | `tabula.pageLink.v1\|<PAGE>\|override\|<OVERRIDE>` |
| exam | `tabula.pageLink.v1\|<PAGE>\|exam\|<EXAM>` |

UUIDs in names are uppercase. Check values (generated for this spec):

| Name | UUIDv8 |
|---|---|
| `tabula.pageLink.v1\|55555555-5555-4555-8555-555555555555\|lesson\|44444444-4444-4444-8444-444444444444\|2027-01-14` | `C6DA6754-DBB1-8067-9A58-6CF4F09CBEBA` |
| `tabula.page.daily.v1\|2027-01-14` | `B5E88B72-9894-8C18-8F03-653FB716E7F8` |
| `tabula.examTopic.v1\|66666666-6666-4666-8666-666666666666\|Quadratic equations` | `EEDF0F4D-1617-81B2-960E-2109690AC12F` |

**Snapshot rule.** Written when the link is created. After any schedule change (local or merged) the desktop refreshes the snapshot of links dated **today or later**; links in the past are never refreshed. The past therefore keeps what was true then, although mobile edits lessons in place.

### 3.3 `examTopicCheck` (root key `examTopicChecks`)

`examID` · `topic` (exact string from `exam.topics`) · `doneAt` instant opt. ID `tabula.examTopic.v1|<EXAM>|<topic>`, topic bytes used as stored.
Mobile topics are plain strings (CONFIRMED `Core/Model/Exam.swift`), so the text is the only key. Renaming a topic on the desktop moves the check in the same command; renaming it on mobile leaves it unchecked. A check with no matching topic is hidden, not deleted.

### 3.4 `deck` (`decks`), `card` (`cards`)

| Entity | Fields |
|---|---|
| `deck` | `title` · `subjectID` opt · `examID` opt · `sortKey` |
| `card` | `deckID` · `kind` open (`basic`, `reverse`, `cloze`) · `front` · `back` · `contentHash` · `source` opt · `suspendedAt` opt |

`source` = `{pageID, blockID, rule, part}` or `{attachmentID, page}`. Behaviour: [FLASHCARDS.md](FLASHCARDS.md). Deleting a deck tombstones its cards; review entries stay.

### 3.5 `quiz` (`quizzes`), `quizQuestion` (`quizQuestions`), mind map

Behaviour, plans and models: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §4, [FLASHCARDS.md](FLASHCARDS.md) §9. On-device versions M2, AI versions M3; the stored form is the same.

| Entity | Fields |
|---|---|
| `quiz` | `title` · `subjectID` opt · `examID` opt · `sourcePageID` opt · `generated` opt (3.7; absent = made on the device or by hand) |
| `quizQuestion` | `quizID` · `kind` open (`choice`, `recall`) · `prompt` · `options` `[{id, text, correct}]` opt (one merge field) · `answer` opt · `explanation` opt · `source` opt (as in `card`) · `cardID` opt · `sortKey` |

- The `quizBlock` in a note holds only the quiz ID. A card's text is copied when the quiz is made; `cardID` only leads back to it.
- An AI question always has `source`; one that names no existing block is dropped before it is stored.
- Answers are the `quizAttempt` log (3.6). A quiz inside an AI-written page is part of that page: its score is in memory only and never stored.

**Mind map and summary: no record.** Their content is block content of the note, so it syncs, merges and has history with the note. The mind map tree is the nested list inside the `mindMapBlock` block. AI-made blocks carry the attributes `aiMade` and `sourceBlockIds` ([EDITOR.md](EDITOR.md) §2). These node types and attributes must be in the block schema before the M1 freeze.

### 3.6 Append-only records (not LWW entities)

| Record | Fields | Why not an entity |
|---|---|---|
| `review` | `id`, `cardID`, `kind` (`review`/`undo`/`reset`), `rating`, `reviewedAt` ms, `timeZone`, `durationMs`, `algorithm`, `undoes` opt, `confidence` opt (`sure`/`unsure`/`noIdea`; **only if education proposal #5 is approved**) | never edited. Merged by union on `id`; replay order (`reviewedAt`, `id`). A full `meta` would multiply the size of the largest table |
| `quizAttempt` | `id`, `runID` (one pass through a quiz), `quizID`, `questionID`, `questionHash`, `chosen` option ID opt, `result` (`right`/`notYet`/`knew`), `answeredAt` ms, `timeZone` | one row per answered question; same rules as `review` and syncs like it. `questionHash` marks answers given before the question was edited. Scores are computed from it. Never sent to an AI provider; never changes a card's schedule |
| `attachment` | `id`, `kind` open (`file`, `aiPage`, `aiAudio`, `aiInfographic`; absent = `file`), `sha256`, `byteCount`, `mimeType`, `fileName`, `owner{type,id}`, `generated` opt (3.7) | immutable description of a file. For task attachments `id` = mobile `AttachmentRef.id`, which already names the stored file (CONFIRMED `Core/Model/TaskItem.swift`). Mobile stores Apple UTIs in `contentType`; we store MIME here and leave the mobile field alone |
| note operation, note snapshot | below; wire form: [SYNC_CONTRACT.md](SYNC_CONTRACT.md) §6 | CRDT content |

**Note operation.** `opID`, `pageID`, `device`, `deviceSeq` (1, 2, 3 … per page and device), **`seen`**, `engine`, `engineFormat`, `blockSchema`, `bytes`, `sha256`.

| `seen` | Rule |
|---|---|
| Form | map device ID (UUID, as in `device`; not the clock node) → highest `deviceSeq` of this page, every lower number included. Canonical JSON; `{}` if nothing new was taken in |
| Meaning | what the writer's live document has **taken in from other devices since the writer's own previous operation** on this page (form confirmed by [review](../reviews/2026-12-30-spec-after-spike.md): 107,121 generated operations, 0 errors). The first operation of a device lists everything the document contained. The writer does not list itself: `deviceSeq` implies its previous operation |
| **What counts as news** | everything the live document contains from other devices, minus everything listed by this device's **stored** operations on this page. A batch that was refused or never acknowledged does not count: its entries, and its bytes, go into the next batch. After a restart Rust computes the same difference from its stored operations and the coverage it loads into the editor. If it cannot (rows missing, damaged or in doubt), the next operation lists the whole coverage. **Listing too much from the document is harmless; leaving something out is not:** other devices would then apply an operation too early |
| Full set | `seen` of the operation + the full set of its own predecessor + the full sets of everything listed. Since a document only ever contains ready operations, this is exactly what it contained; lost-text recovery works from it |
| Who sets it | the editor. Rust checks that it does not exceed what it handed to the editor; while the note is open it must not derive it from the log, because a stored operation may not have reached the editor yet |
| Size | at most 64 entries (as in `tabula-notes`) and 4 KB (PROPOSED). The limit counts **news between two operations of one device**, not every device the note ever had |
| At the limit | the writer spreads the entries over several operations: first one or more **empty** ones that carry 64 entries each, then the edit with the rest. So **a note never refuses an edit** because of its number of devices |
| **Ready** | an operation is ready when its own predecessor and everything in its `seen` is ready or covered by the loaded snapshot. Only ready operations reach the editor, search, export, history and snapshots. Derived, never synced |
| Complete | a note is complete when no stored operation waits. An operation nobody here has heard of cannot be noticed |

The bytes alone cannot replace `seen`: Yjs does not record what a deletion depends on, and `yrs` integrates past a gap without reporting it. In the M0 spike 7 of 12 notes ended wrong without holding back and none with it ([review](../reviews/2026-12-30-w8-spike.md)). After a change of device ID, the first renumbered operation lists the **old** ID with its last valid number (SYNC_CONTRACT §6.1).

**Note snapshot.** `coverage` = map device ID → highest `deviceSeq`, at most 1,024 devices (PROPOSED); rules in SYNC_CONTRACT §6.2. An operation and a snapshot have at most 8 MiB (8,388,608 bytes) each.

**Why news only, and not "since a named snapshot".** The other form examined was: an operation names the snapshot it builds on, and devices covered there drop out. It can be made to work, but every operation then depends on one snapshot: that snapshot's coverage map would have to be kept and synced for as long as any operation names it (the server keeps only two snapshots), sent before the operation instead of after it, and rewritten when a device ID changes. News since the own previous operation needs none of that. The rule for "ready" stays as it is, because an operation already waits for its predecessor.

**A restore always makes a new device ID** (and clock node). Continuing the old stream after "proving" the highest number is not safe: the proof needs the server, which a student without an account does not have; the server itself may have been restored to an older state; and operations never sent may live on in an export or in a second copy of the folder that is still running. Two different operations under one number lose text; a new ID costs one entry in one `seen`.

### 3.7 Generated artefacts

An AI-written page, AI audio and an AI infographic (Ultra, M3) are attachments with their own `kind`. The note's block holds only the attachment ID; `owner` is that note. `generated` is written once and never changed:

| Part | Fields |
|---|---|
| All three | `title`, `provider`, `model`, `promptVersion`, `language`, `createdAt`, `requestID` (for "Report a mistake"), `sourcePageID`, `sourceBlockIds` |
| `aiPage` | `allowListVersion`, `signature`, `keyID`, `recheckOf` opt. File: the **rebuilt** HTML, never the model's bytes |
| `aiAudio` | `format` (`podcast`/`summary`), `durationMs`, `transcript`, `speechProvider`, `speechModel`. File: MP3 |
| `aiInfographic` | `brief` (also the alt text), `imageProvider`, `imageModel`, `width`, `height`. File: PNG |

- In a `quiz`, `generated` has only `provider`, `model`, `promptVersion`, `language`, `createdAt` and `requestID`.
- The page signature covers the file bytes and `allowListVersion` together, not the account, so it stays valid after a restore. The app checks it before **every** display ([SYNC_CONTRACT.md](SYNC_CONTRACT.md) §11.1).
- When the server checks a page again for another allow-list version (only if its present signature is valid, SYNC_CONTRACT §11.1), the result is a **new** attachment row with `recheckOf` = the first row's ID. The note keeps pointing to the first; the app shows the row with the highest version it supports. All rows of one page are released together.

### 3.8 Relationships

```mermaid
erDiagram
  timetable ||--o{ subject : has
  timetable ||--o{ lesson : has
  subject ||--o{ lesson : taught_in
  subject o|--o| subject : continuesSubjectID
  subject o|--o{ page : home
  page o|--o{ page : parentPageID
  page ||--o{ pageLink : has
  pageLink }o--|| lesson_occurrence : "lessonID + date"
  pageLink }o--|| exam : examID
  page ||--o{ note_op : content
  task }o--o| page : sourceNote
  exam ||--o{ examTopicCheck : topic
  deck ||--o{ card : has
  card ||--o{ review : log
  page o|--o{ quiz : sourcePageID
  quiz ||--o{ quizQuestion : has
  quizQuestion ||--o{ quizAttempt : log
  page ||--o{ attachment : owner
```

### 3.9 Delete and restore of the new types

| Action | Tombstoned | Stays |
|---|---|---|
| Delete page | the page and its live subpages (`deletedWith`) | links, note content incl. its mind maps, tasks made from it; cards and quizzes, still usable ("source removed"). Its files and AI artefacts are kept while it is in the trash and come back with it |
| Delete lesson, exam, subject or timetable | what mobile tombstones (see ASSESSMENT) | **all pages and page links**; cards, quizzes, artefacts |
| Delete exam | its open study sessions (mobile rule) | pages, links with snapshot, topic checks |
| Delete block containing a task | nothing | the task; `sourceNote` leads to the page |
| Delete task | the task | the block shows "deleted" with Restore |
| Delete quiz | the quiz and its questions | attempts; the block shows "deleted" with Restore |
| Delete the block of a quiz, mind map or artefact | nothing | the quiz stays under its subject. A mind map or artefact returns by undo or note history; the artefact's file is released later (SYNC_CONTRACT §11) |

- **Edit against delete.** Content edits do not touch page metadata, so the ordinary rule could not see them. `lastEditedAt` closes the gap: typing after an unseen delete revives the page by the normal "later write wins" rule. Typing before it stays deleted, but the text is merged into the page in Recently deleted, marked "has text added on another device".
- **A page is never hidden by its parent.** A live page whose parent is deleted, purged or missing appears at the top level of its subject.
- **Cycles.** Two offline moves can make A the parent of B and B of A. Readers then show the page with the smallest `id` in the cycle at the top level and write nothing.
- **Creating a derived ID that already exists as a tombstone** stamps against the tombstone (a restore), never as a new entity. **Exception: the next occurrence of a repeated task.** If its ID exists, live or tombstoned, nothing is created (CONFIRMED `Core/Model/TaskRepetition.swift`).
- **Purge** (end of the trash period) is terminal for that page ID: [SYNC_CONTRACT.md](SYNC_CONTRACT.md) §5. It also releases the page's artefacts. Quizzes and cards made from the page survive it.
- **An artefact or mind map copied into another page is independent** (artefact: own attachment row, same file). If the source page is deleted or purged, the copy stays and works; its source markers say "source removed".

### 3.10 Clean-ups after a merge

The three mobile clean-ups run unchanged: absences of deleted timetables, grades of deleted timetables or subjects, open study sessions of deleted or finished exams (CONFIRMED `UI/State/DatabaseMutation.swift`). None may ever touch `page`, `pageLink`, `deck`, `card`, `review`, `quiz`, `quizQuestion`, `quizAttempt` or an attachment. They run **only after a pull has reached the head**, never on a half-received state.

## 4. School years and lifecycle

| Topic | Model |
|---|---|
| School year | a property of a timetable (`schoolYear`), not an entity. Mobile has none (CONFIRMED by search), and a separate entity would add a reference mobile could not maintain |
| Semester | existing `term` inside a timetable; lessons limited by `validity.terms` |
| Exam period | existing `calendarBreak` of kind `examPeriod` |
| Several timetables | existing; ordered by `sortIndex`. Active one: device-local override (section 7) |
| Archive | `archivedAt`. The timetable, its lessons and its planner data (tasks, exams, absences, grades) are read-only until it is restored. **Its pages stay editable**: a student may tidy old notes. The archive is out of Today, reminders, quiet windows, study planner and the switcher; in "Earlier years" and in search |
| New school year | wizard: duplicate or start empty, new IDs for everything, set `schoolYear`, then **offer** a link per subject ("Mathematics continues Mathematics 2025/26?"). Names only pre-fill the offer |
| Subject carry-over | `continuesSubjectID`. The chain is shown as "Earlier years" on the subject page. Several new subjects may continue one old subject (a split); one new subject cannot continue two (v1 limit). Readers stop at a repeated ID |
| Same name, no link | two courses. Never joined, not in search grouping either |
| Change of school | archive, create a timetable with another `school`. Notes stay with the old subjects |
| Historical attendance | absences live as long as their timetable, so archiving keeps them; archived counts use the timetable's `schoolYear` as the period |
| Delete timetable | archive is the default button, delete the second. On delete the pages stay under "Removed timetables", named from the tombstone's retained payload |
| Replace timetable (import) | old subjects are tombstoned with new IDs beside them. The desktop offers "Move notes to the new subjects", one choice per subject |
| Cross-year search | one index over all years; results carry year and subject, current year first, filter by year, school, subject chain |

**Archiving and the mobile app.** Mobile plans reminders and quiet windows from every live timetable (CONFIRMED `UI/Reminders/ReminderInputBuilder.swift`) and does not know `archivedAt`. No mobile client uses the Supabase contract today, so honouring `archivedAt` is an **entry condition** for the future mobile client (SYNC_CONTRACT §9). A `.tabulabackup` moved to today's mobile app shows archived timetables as normal ones; the export dialog says so.

## 5. Rule, occurrence, link

- **Rule** = a `lesson` row ("Physics, Monday period 1, week A"). It has no date.
- **Occurrence** = `lessonID` + calendar date, computed by the resolver, never stored. It is a wall-clock date, so time zones and daylight saving cannot change its identity.
- **Link** = `pageLink`. It never points to a bare rule.

### 5.1 Demonstrations

Timetable `T-26`, weekday lessons, two-week cycle. `L-ALG` Algebra Thu period 3. `L-PHY` Physics Mon period 1, week A. Exam `E-MID`.

| Case | Records |
|---|---|
| One lesson, several pages | `P-1` "Quadratics" and `P-2` "Worked examples", each with a link to `lesson{L-ALG, 2027-01-14}` |
| One page, several lessons | `P-3` "Vectors" with links to `{L-PHY, 2026-12-14}`, `{L-PHY, 2027-01-18}` |
| Advance preparation | on 10 Jan create `P-4` and link `{L-ALG, 2027-01-21}`. Shown as "for Thu 21 Jan"; no extra state, the date is simply later than the creation |
| Independent note | `P-5` with no `subjectID` and no links |
| Pages ↔ exams | `P-1` and `P-3` both link `exam{E-MID}`; `P-1` also links `exam{E-FIN}` |
| Daily note | `page` with `dailyDate` 2027-01-14; on creation (row and links, no content) one link per non-cancelled lesson of that day, in all non-archived timetables |
| Missed lesson | `absence(L-ALG, 2027-01-14)` = attendance. `P-6` with a `catchUp` link = progress. Marking the catch-up done leaves the absence count unchanged; removing the absence leaves the page |

### 5.2 What stays linked

| Change | Occurrence | Page link | Task `due` + `linkedLesson` |
|---|---|---|---|
| Moved to another time, same day (`modifyLesson` with a slot) | same `lessonID` + date | kept, new time shown | kept |
| Moved to another day | mobile has no linked move: cancel + add (CONFIRMED ASSESSMENT) | stays on the cancelled occurrence, marked "cancelled". If the move is made on the desktop, that command offers to add a link to the new lesson; after a move made elsewhere the student links by hand | date kept; desktop **offers** to move it |
| Cancelled, day cancelled, holiday added | still addressable | kept, marked "did not take place" | kept; offer as above |
| Substituted for one day (`patch.subjectID`) | same | kept; page stays under its own subject | kept |
| Rule's subject changed for good | same IDs | past: snapshot (old subject). Future: refreshed | kept |
| Rule re-timed to another weekday, or A/B anchor changed | old dates no longer resolve | past links show the snapshot and "no longer in the schedule"; future links are listed for re-linking | kept; reminders fall back to 08:00 as on mobile |
| Lesson, subject or timetable deleted | gone | kept, shown from the snapshot | mobile clears `linkedLesson`; `due` unchanged |

**Next lesson against fixed deadline.** "Due next lesson" is resolved once to a date plus `linkedLesson` (CONFIRMED `UI/Tasks/NextLessonResolver.swift`), so the stored task is a fixed deadline. The "Next lesson" card on Today is computed live and stored nowhere. Because `due` and `linkedLesson` are two merge fields, a merge can combine dates from two edits; readers ignore `linkedLesson` when its date differs from `due`, and also when the task has no due date (the mobile editor clears the link together with the date, so this too arises only from a merge). Such a task is shown by its due date, or in the group without a date.

### 5.3 Required tests

Zone Europe/Bratislava unless stated. ISO weeks computed for this spec: 2026-12-21 = W52, 2026-12-28 = **W53**, 2027-01-04 = W01, 2027-01-11 = W02.

| # | Test | Expected |
|---|---|---|
| O1 | `strict` parity over W52, W53, W01, W02 | B, A, **A**, B: week A repeats. Link `{L-PHY, 2027-01-04}` resolves |
| O2 | same with `continuous` | strict alternation; the set of valid Mondays differs, links outside it show "no longer in the schedule" and keep the snapshot |
| O3 | change the policy after pages exist | no link record is written for past dates |
| O4 | add a vacation 2026-12-23…2027-01-07 over existing links | links kept, marked; "due next lesson" set on 2026-12-22 gives the first lesson after it |
| O5 | the vacation is added **after** the homework was set | `due` unchanged; the offer appears once |
| O6 | day cycle with `skipsBreaks`; insert a break | occurrences shift by rule; past links use the snapshot |
| O7 | spring change, Sunday 2027-03-28 | lesson at 08:00 on Fri 26 and Mon 29 March keeps wall-clock time; occurrence IDs equal; elapsed time between them is one hour shorter |
| O8 | autumn change, 2026-10-25, revision session 02:30 | earlier instant used; one occurrence, not two |
| O9 | device moves to America/New_York with an "automatic" time zone | same occurrence IDs and links; "today" follows the device date |
| O10 | midnight rollover with the app open; wake from sleep two days later | daily note, Today and Next recompute; no second daily note |
| O11 | display week start set to Sunday | A/B weeks unchanged (`rotationWeekStart` decides) |
| O12 | two devices offline create the daily note and the same link | one page, one link, both texts present |
| O13 | delete the timetable on a simulated mobile client while the desktop writes notes offline | pages and links live, grouped under "Removed timetables" |

Mobile golden files `android/golden/*.results.json` already pin week, block and now/next results (CONFIRMED directory listing and top-level keys) and serve as input for the resolver.

## 6. One authoritative representation per entity

| Data | Truth | Derived from it (never written independently) |
|---|---|---|
| Structured entity, incl. page metadata | canonical JSON in `entities.payload` | in-memory model, indexes, list views, server copy |
| Note content | CRDT document = newest valid snapshot + later operations that are **ready** (§3.6) | editor state, plain text, previews, backlinks, FTS5, Markdown |
| Task inside a note | the `task` entity. The block holds only its ID | what the block shows |
| Review history | `reviews` rows | `card_state` (due date, stability) |
| Quiz | `quiz` and `quizQuestion` entities; results in `quiz_attempts` | what the quiz block shows, scores |
| Mind map | the outline in the note content | the drawing (SVG) |
| Attachment, incl. AI artefacts | the file named by its SHA-256 + `attachments` row | thumbnails, extracted text |
| Search, backlinks, counters | nothing: always rebuildable | – |
| Export, backup | a dated copy, never read back except by an explicit import or restore | – |
| Server rows | a replica for exchange; the device copy stays usable without it. Exception: entitlements, quota, purge and the 18+ confirmation are decided by the server | – |

**Durable save.** Structured edit: one Rust command → one SQLite transaction (`WAL`, `synchronous=FULL`) → acknowledgement → UI shows saved. Note edit: the editor hands an operation batch to Rust, same transaction rule, "Saved" only after the acknowledgement. `/homework` writes the task and the note operation in **one** transaction. Editor side, batching and retry: [ADR-0003](../adr/0003-editor-persistence-and-authority.md).

**Undo.** In notes the CRDT undo manager in the editor, local edits only (ADR-0003). For planner actions the store keeps a local journal of the last edits (the inverse mutations): at most 50 edits, 30 days or 8 MB, never synced, not part of backups, emptied by an import or a restore; undo is a **new** mutation with a new clock, so it merges like any other edit. The planner journal survives a restart; the editor's undo does not. Deleted text can stay in the journal until it expires or the student clears it. Beyond that use note history, Recently deleted and backups.

**Rebuild proof.** Drop all derived tables, rebuild, compare: SHA-256 over `entities`, `note_ops` and `note_snapshots` must be identical before and after, and a fixed query set must return the same results.

### 6.1 Local SQLite schema (one file per account profile)

**Built** = a table of version 1 in `crates/tabula-store` ([README](../../crates/tabula-store/README.md)). The note tables and the server columns exist, but no code uses them yet. **Planned** = not built.

| Table | Key and main columns | Status |
|---|---|---|
| | **Built** | |
| `entities` | (`type`, `id`); `payload` TEXT canonical, `is_deleted`, `row_version`, `base_meta`, `acked_sha256` | **authoritative**; the last three are sync state. Unsent = hash of `payload` differs from `acked_sha256`; there is no separate flag that an answer could clear too early |
| `root_values` | `key`; `value` | **authoritative**: root keys of a document from a newer version |
| `note_ops` | `arrival` (order on this device); `op_id` unique; `page_id`, `device_id`, `device_seq`, `engine`, `engine_format`, `block_schema`, `bytes` (NULL only when void), `sha256` of the original bytes, `stored_at_ms` (groups history), `void` with `voided_at_ms`, `quarantine_reason` with `quarantined_at_ms` (NULL = fine), `server_seq` NULL = not sent; UNIQUE (`page_id`,`device_id`,`device_seq`). A **pulled** operation that breaks this rule is the signal for a copied data folder, not an error (SYNC_CONTRACT §6.1) | **authoritative** |
| `note_snapshots` | `snapshot_id`; `page_id`, `coverage` (map `device_id` → highest `device_seq`), `covers_seq` (hint), `engine`, `engine_format`, `block_schema`, `bytes`, `sha256`, `created_at_ms`; newest two per page kept | **authoritative** with the operations |
| `sync_state` | one row: `device_id` (the identity, used in note operations), `hlc_node` (tie-breaker in planner clocks only), `hlc_last`, `writes` (batches stored, compared with the lock file to notice an old copy of the database), `clock_offset_ms`, `account_id`, `epoch`, `record_cursor`, `content_cursor` | device ID, clock and `writes` are kept; the rest comes from the server |
| `search_docs`, `search_fts` (FTS5) | original and folded text; today subjects, tasks and exams | derived |
| `search_pending`, `search_state` | records not yet indexed, written together with the record; version of the indexing rules | derived |
| | **Planned** | |
| `note_ops.seen` | **M1, not yet built.** TEXT NOT NULL, canonical JSON (§3.6). `void` rows of both kinds keep it. The migration needs a default (`{}`). It is content that backups must compare, but the store compares only columns present in every version, so that list needs a rule for added columns | **authoritative** |
| `note_ops.checked_at_ms` | **M1, not yet built.** Own operations get the time of storing. NULL = came from outside and is not checked yet: **never shown**, and checked at the next start at the latest. An import or restore stores NULL (ADR-0003) | device-local |
| `reviews`, `quiz_attempts`, `attachments` | `id`; `server_seq`; attachments also `kind`, `generated` | **authoritative** |
| `deferred_records` | rows from a newer app version, stored raw | kept until understood |
| `overwritten_values` | losing values of real conflicts | device-local journal |
| `local_settings` | device overrides (section 7), window state, UI memory, rejected card candidates | device-local |
| `card_state`, `block_index` (`page_id`, `block_id`, `kind`, `text`), `page_refs` (from, to, block) | – | derived |
| search over more | page text, cards, quiz questions, transcripts, briefs, and the year, added to the search tables above | derived |
| `import_batches` | – | history. Applied migrations are counted in `user_version`; there is no log table |

`base_meta` is the entity's `meta` as last acknowledged by the server; with it a merge can tell a real conflict from an ordinary newer value. All server numbers (`row_version`, `server_seq`, `covers_seq`, cursors) are valid for one account and one `epoch` only and are cleared together (SYNC_CONTRACT §8). Structured entities are loaded into memory at start, as on mobile; SQL indexes on JSON are added only when a measurement asks for them.

### 6.2 Independent version numbers

| Version | Changes when | Reader older than data |
|---|---|---|
| `schemaVersion` (domain, = 1, shared with mobile) | DM §7 rules | that record is deferred, not dropped |
| `block_schema` (editor nodes, marks **and attributes**) | any addition | page opens read-only; checked **before** the editor is created |
| `engine` / `engine_format` | CRDT engine or encoding change | page read-only |
| SQLite `user_version` | table layout | app refuses to write, see RECOVERY |
| sync `protocol` | wire format | sync pauses, local work continues |

## 7. Settings: synced value and device layer

`activeTimetableID`, `appearance`, `hourCycle`, `timeZoneMode`, `alarmPolicy` resolve as **device value if set, else synced value**. The desktop changes only the device layer; the synced value stays as mobile wrote it.
One exception: deleting or archiving the timetable that the **synced** `activeTimetableID` names must also move the synced value to the next live, non-archived timetable. Mobile does this on delete (CONFIRMED `UI/Editors/TimetableManagement.swift`); without it the phone would keep pointing at a removed schedule.

**The 18+ confirmation is not a setting.** It is a server-side fact about the account ("confirmed: yes" and the date), kept with the entitlement data ([ENTITLEMENTS.md](ENTITLEMENTS.md)), never in `AppSettings`, `entities` or a sync stream. The app caches it together with the entitlement record, only to draw the lock; the server checks its own copy on every AI request.

## 8. Dissent and additions to the lead's decisions

1. **D4, review log.** Proposed as a record type; specified here as its own append-only table. As an entity it would carry about 170 bytes of clocks per answer and would be loaded into mobile's single in-memory document.
2. **D7, exception** for the synced active timetable, as above.
3. **D4, `archivedAt` is not neutral on mobile**: data survives, behaviour does not (reminders keep firing). Solved by an entry condition, not by the field.
4. **D3, page metadata alone does not protect late edits against a delete**; `lastEditedAt` is therefore part of the merge semantics, not decoration.

## 9. Owner choices

| # | Choice | Recommended | Strongest alternative | If deferred | Decide by |
|---|---|---|---|---|---|
| DM-1 | Default action when removing a timetable | Archive | ask every time with equal buttons | delete stays the only path, notes land in "Removed timetables" | M2 design |
| DM-2 | Daily notes: one per day, or one per day and timetable | one per day | per timetable, for students of two schools | the derived ID is frozen by the first release and a change needs a migration | before M1 schema freeze |
| DM-3 | Offer to move homework when its lesson is cancelled or moved | offer once, never automatic | no offer (exactly mobile) | behaves like mobile | M2 |
| DM-4 | Subject that continues **two** old subjects | not in v1 | list field `continuesSubjectIDs` | changing a single field to a list later leaves two fields to read | before M1 schema freeze |
