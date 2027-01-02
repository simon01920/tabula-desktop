# Architecture

Status: approved with the P1 package on 2026-12-30 and revised the same day for the later owner decisions ([DECISIONS](DECISIONS.md)). M0 is in progress; what exists is listed in [PROJECT_STATE](PROJECT_STATE.md). **Nothing here is measured** unless a line says MEASURED.

| Label | Meaning |
|---|---|
| MEASURED | we ran it for planning on 2026-12-29; headless or synthetic, never the real app |
| OBSERVED | read at a source (documentation, registry, issue, mobile code) |
| ASSUMED | judgement or not checked |
| PROPOSED | not fixed by the owner yet |

Untagged design statements are proposals. Details live in the linked documents; if they disagree with this page on fields or wire format, they win.

**The idea in five sentences.** One local program holds all school data in one SQLite file per profile. A Rust layer owns that file, the network and the keychain; the web interface only asks for things through a fixed list of commands. Notes are CRDT documents, everything else is ordinary rows that point to each other by id. Sync, AI and billing are optional additions that never block local work. Search indexes, previews and exports can always be thrown away and rebuilt.

## 1. System context

```mermaid
flowchart LR
  S([Student])
  subgraph PC["Computer (macOS ARM64, Windows 11 x64 / ARM64)"]
    UI["WebView<br/>Svelte 5 + Tiptap"]
    RS["Rust core and app shell"]
    DB[("SQLite + attachments<br/>one folder per profile")]
    OS["OS: keychain, notifications,<br/>tray, file dialogs"]
  end
  subgraph SB["Supabase (EU)"]
    API["Auth, Postgres + RLS,<br/>Storage, Realtime"]
    EF["Edge Functions<br/>(hold all secrets)"]
  end
  AI["AI providers<br/>text, speech, images"]
  VO["Voice files<br/>(release download)"]
  ST["Stripe"]
  MS["Apple / Google<br/>purchase APIs"]
  MOB["Tabula mobile<br/>(future client)"]
  S --> UI
  UI <-->|typed commands| RS
  RS <--> DB
  RS <--> OS
  RS <-->|HTTPS / WSS, optional| API
  RS -->|HTTPS, optional| EF
  EF --> API
  EF -->|one interface,<br/>a switch per provider| AI
  RS -.->|once per language| VO
  EF <--> ST
  EF <--> MS
  MOB -.->|same contract, separate project| API
```

The app also contacts the update host, the download host for read-aloud voices (once per language, when the student asks), holiday and share-code services (on request, mobile parity), and the system browser for sign-in and checkout. The mobile apps have no account or server today (OBSERVED), so real mobile sync is a future project; until then a simulated client exercises the contract.

## 2. Components

| Path | Responsibility | Must not | Licence |
|---|---|---|---|
| `crates/tabula-core` | model, canonical JSON, hybrid logical clock and field merge, schedule resolver, reminder planner, study planner, grades, absences, share codec, ICS, spaced repetition, text expansion for read-aloud (M2: numbers and abbreviations into words, with a map back to the note) | read the clock, files, network or locale by itself (all passed in); contain AGPL or borrowed code | **MIT OR Apache-2.0** |
| `crates/tabula-store` | SQLite (`rusqlite`, bundled, FTS5), migrations, backups, operation log, search queries | know about CRDT content or the network | AGPL-3.0 |
| `crates/tabula-notes` | CRDT engine `yrs` ([ADR-0001](adr/0001-crdt-engine.md)): apply, validate, snapshot, extract text and links | edit note content; write to the database | AGPL-3.0 |
| `crates/tabula-school` | what a school system delivers, in Tabula's terms, and how it is synced into the data; later the decoders ([SCHOOL_SYNC](specs/SCHOOL_SYNC.md)) | network, files, clock, credentials, interface | MIT OR Apache-2.0 |
| `crates/tabula-print` | the print dialog, and PDF without one, of the system's web view, and the filter of its right-click menu: the `unsafe` calls for them | know what is on the page; write files | AGPL-3.0 |
| `crates/tabula-sync` | Supabase client, push and pull, attachment transfer | decide merge rules (those are in core) | AGPL-3.0 |
| `crates/tabula-page` (M3) | AI-written pages: allow-list parser, rebuild, signature check, limits; the fixed page runtime and its hash | read files or the network; be loosened by a setting; contain AGPL or borrowed code; depend on a non-permissive crate | **MIT OR Apache-2.0**, original work |
| `crates/tabula-speech` (M2) | read-aloud: local neural voices from two engines, Piper (`libpiper`, GPL-3.0-or-later) and Supertonic (`sherpa-onnx`, Apache-2.0), behind one interface and each switchable per target; voice-file hash check, sentence by sentence audio ([READ_ALOUD](specs/READ_ALOUD.md)) | send text anywhere; load before first use; use a system voice; receive text that did not pass the core's expansion | AGPL-3.0-only. Any GPL-licensed part may live only here, so the core, `tabula-page` and any crate for iOS never depend on it |
| `apps/desktop/src-tauri` | commands, windows, tray, hotkey, notifications, keychain, updater, voice download, **page-frame protocol handler** (M3); wires the crates together | contain school rules | AGPL-3.0 |
| `apps/desktop/src` | Svelte UI, Tiptap editor, translations | touch SQLite, files or the network | AGPL-3.0 |
| `supabase/` | migrations, RLS policies, sync and account-deletion functions | contain secrets, billing or AI functions (private repository, §3) | AGPL-3.0, see §3 |
| `tests/fixtures` | synthetic and approved golden files | contain real student data | per file, in [PROVENANCE](PROVENANCE.md) |

```mermaid
flowchart TD
  UI["apps/desktop/src"] -->|IPC| T["src-tauri"]
  T --> SY["tabula-sync"]
  T --> N["tabula-notes"]
  T --> ST["tabula-store"]
  T --> C["tabula-core"]
  T --> PG["tabula-page"]
  T --> SP["tabula-speech"]
  SY --> ST
  SY --> C
  ST --> C
  SP --> C
```

- Arrows only point down. `tabula-core` depends on no other workspace crate; CI checks this and its licences.
- `tabula-notes` is a leaf: bytes in, bytes and text out. A bug there cannot reach stored notes, and the engine can be replaced behind it. `tabula-page` is a leaf too; `tabula-speech` uses only the core's type for expanded text.
- The core is a **third implementation** of the mobile rules (after Swift and Kotlin). It is written from the specifications and checked against the mobile golden files; no mobile source is copied.
- UI state is never the truth. After a change Rust sends "these ids changed"; the view asks again.

## 3. Public and private code

The exact boundary is decided in [ADR-0004](adr/0004-shared-core-licensing-boundary.md). The intent:

| Code | Where | Why |
|---|---|---|
| Desktop app, all crates | public, AGPL-3.0, except `tabula-core`, `tabula-school` and `tabula-page` (permissive) | locked |
| Database schema, RLS policies, sync contract, test fixtures | public | security must not depend on secrecy; others can check it |
| Edge Functions for billing, store verification, entitlements and AI, with provider adapters, routing and limits | **private repository**; the public one holds their request and response types and a fake for tests | ADR-0004, option accepted 2026-12-30 |
| Page parser, allow-list, runtime (`tabula-page`) | public, permissive; the signing key is an Edge Function secret | the lock must hold when everyone can read it. The permissive licence lets the same code compile into the app and into the closed server functions (ADR-0004) |
| Keys and secrets | Edge Function secrets only ([SECRETS_MAP](SECRETS_MAP.md)) | locked |
| Name and logo | excluded from the code licence | locked |

## 4. Data flows

**A. Key press → durable.** The editor paints first, then sends small batches of CRDT bytes. Rust commits them and acknowledges; only then does the UI show "Saved". Sequence, crash table and proof plan: [ADR-0003](adr/0003-editor-persistence-and-authority.md).

**B. Planner change → sync** (example: mark homework done)

1. UI sends `complete_task(id)`.
2. The core applies the rule (may create the next repetition with its fixed derived id) and stamps **only the changed fields** with the clock.
3. One transaction writes the rows, their search entries and the "to be sent" state. Commit, then the UI is told.
4. Reminders are re-planned after a short pause.
5. If signed in, sync pushes the rows later. Conflict rules: [ADR-0002](adr/0002-sync-and-conflicts.md).

**C. Pull → merge → derived**

1. Fetch rows and note operations after the stored cursor. A cursor is valid only within one server `epoch`; after a change everything is fetched again. Realtime is only a hint to pull sooner; missing it loses nothing.
2. Validate everything as untrusted input. Bad items go to quarantine.
3. In one transaction: merge rows field by field, append note operations, move the cursor.
4. Only after everything available has been received, run the same clean-ups as mobile (for example grades of a deleted subject). **Notes are never part of a planner cascade**: deleting a timetable or subject leaves its pages.
5. Refresh derived data; pass note operations to the open editor; re-plan reminders.

**D. `/homework` → task and note together**

```mermaid
sequenceDiagram
  participant E as Editor
  participant R as Rust
  participant D as SQLite
  E->>R: flush earlier batches
  E->>E: insert block {blockId, taskId}, keep its CRDT bytes
  E->>R: create_linked_task(draft, op_id, seen, bytes)
  R->>R: core validates, stamps, resolves "next lesson"
  R->>D: one transaction: task row + note operation
  R-->>E: ack; block shows the live row
  Note over E,R: refused: editor undoes this one step;<br/>its bytes and the undo are still saved (ADR-0003)
```

"Due next lesson" is turned into a fixed date when saved, as on mobile (OBSERVED). On another device the row and the note may arrive at different times; the block shows "Waiting for sync" until both are there.

**E. Server generation** (only after the student presses the button)

Features: flashcards (Pro and Ultra); quiz, summary, mind map, page, audio, infographic, lesson notes, and the **Smarter** option (Ultra only). What each does: [AI_STUDY_TOOLS](specs/AI_STUDY_TOOLS.md).

1. The UI shows the exact text, script or brief that will leave, the provider, its region and the cost. Rust sends it with the user's token and an idempotency key.
2. The Edge Function checks token, plan (including Smarter and the other Ultra-only parts), limits, **the provider's switch and its age gate**. A refusal happens here: nothing is reserved and nothing goes to a provider.
3. It **reserves** quota, calls the provider, validates the answer, then settles or releases the reservation. Pages, audio and images take longer than one request may wait, so they run as jobs the app asks about.
4. The result comes back as a preview. Nothing is stored in the notes until accepted. An accepted mind map becomes the content of a `mindMapBlock` block and is edited and merged like the rest of the note; no second copy is kept.
5. Failure or no quota: a message, and the on-device option remains where there is one. Never an automatic switch from local to server.

**The function is a proxy with several providers behind one interface.** The app names a task and a mode, never a model.

| Kind | Provider | If switched off |
|---|---|---|
| Text, Normal | Mistral Small 4 or Large 4, picked by the server from a fixed table per task | "Unavailable right now", nothing charged |
| Text, Smarter (Ultra only) | Sonnet or `gpt-6.2-sol`; the first one is an open owner choice | Normal stays available |
| Speech (audio) | PROPOSED: Google-backed if the test shows it is clearly better | Azure neural voices, built and tested |
| Images (infographic) | decided by an evaluation (PROPOSED) | the best non-Google model of that evaluation |

- **Switch:** the server reads an on/off flag per provider on every request, so a provider can be turned off without an app update. The preview names the provider really used.
- **Age gate:** Google-backed features need the 18+ confirmation. For the other providers the server enforces each provider's own condition; what users without the confirmation may use there is **open** (owner choice 7 in AI_STUDY_TOOLS).
- Audio and infographics are two requests, text first, then speech or image. Each has its own preview and charge.

Rules and accounting: [ENTITLEMENTS](specs/ENTITLEMENTS.md), [AI_AND_COSTS](specs/AI_AND_COSTS.md).

**F. Purchase verification**

| | Ultra | Pro |
|---|---|---|
| Bought in | browser, Stripe Checkout | mobile app only |
| Proof | signed Stripe webhook | StoreKit 2 signature or Google Play token, checked by an Edge Function |
| Result | entitlement row written by the server | same |
| Desktop | re-reads on start, focus and return from checkout | same; cannot sell Pro |

The return link from checkout grants nothing. The local copy of an entitlement only unlocks cached benefits for a grace period; AI and quota are always decided by the server.

**G. AI-written page** (Ultra, M3)

```mermaid
sequenceDiagram
  participant U as App interface
  participant R as Rust
  participant F as AI function
  participant K as tabula-page (in the function)
  participant L as Locked frame
  U->>U: choose blocks, preview everything that is sent
  U->>R: Send
  R->>F: job: text, allow-list version, request id
  F->>F: gates, reserve, model writes HTML and CSS
  F->>K: raw page
  K->>K: parse against allow-list, rebuild, sign
  K-->>F: signed page, or refused
  F->>F: charge, or release if refused
  F-->>R: signed page
  R->>R: verify signature, parse again
  U->>R: Accept: attachment row + note operation, one transaction
  Note over R: syncs like any attachment
  U->>L: open page by id
  L->>R: page protocol request
  R->>R: verify and check again
  R-->>L: page + fixed runtime + own security policy
```

1. The model writes HTML, CSS and inline SVG, **never script**. Its raw bytes are never stored or shown; only the page rebuilt from the parsed tree is.
2. The same parser and versioned allow-list run on the server and in the app: one Rust crate, compiled into the app and, as WebAssembly, into the closed AI function. Whether it runs inside Edge Functions is **UNVERIFIED**; check at the start of the M3 page work.
3. The page opens in the normal page area, like a note, with the app's own header around it. The frame is sandboxed, has its own origin and is served by its own protocol (`tabula-page:`), not from the app's address and not through `asset:`.
4. The protocol answers only for signed, checked pages by id. It adds the runtime and a policy that allows only that script and no network.
5. A page that fails in the app is not shown, is reported, and the server refunds it. A page from an unknown allow-list version asks for an update or a new server check instead.
6. The signature covers the page and the allow-list version and names its key, so keys can be rotated and withdrawn ([SECRETS_MAP](SECRETS_MAP.md)). The server verifies the old signature before it re-checks a page for another version.
7. An exported page carries its policy with it. The app never hands a stored page to the operating system to open.
8. Border, label and controls sit in the app, outside the frame. Pages have no input fields, size and nesting limits, and a load timeout.

Exact lists, headers and tests: [AI_STUDY_TOOLS §5](specs/AI_STUDY_TOOLS.md).

**H. Read-aloud** (free on every plan, M2)

1. First use in a language: the app shows the size, downloads the language pack, checks every file against a SHA-256 pinned in the app and stores it in the local `voices` folder. The installer contains the engines, no voice.
2. The core splits the text into sentences and writes numbers, dates, units and abbreviations as words, with a map back to the original characters; Rust makes the audio one sentence ahead; the interface plays it and marks the original sentence. The note is not changed.
3. Note text never leaves the computer. A language without a good voice has no read-aloud button; there is no system-voice fallback.

## 5. Processes, windows and IPC

| Window | Life | Notes |
|---|---|---|
| `main` | created at start; hidden on close if background reminders are on, otherwise the app quits | planner, notes, settings, sign-in |
| `note-*` (M2) | opened on request | one live editor per note: opening it again focuses its window |
| `quick-add` (M2) | created on the hotkey, destroyed after use | creates tasks |
| tray popover (M2, optional) | created on click, destroyed on close | "Now and Next" |

**Tray.** M0: a native menu (next lesson, Open Tabula, Quit) and a tooltip; no extra window. The icon is on by default, with a switch in Settings.

Every open window adds web-renderer memory (ASSUMED; size measured in M0). That is why helper windows are not kept alive. If creating them feels slow, one warm window is the trade-off to measure.

**Processes:** one Rust process (single instance; a second start hands over its link and exits) plus the WebView's own processes.

**Threads in Rust:** one writer connection to SQLite, a few readers, one index worker, one sync task, and one speech worker while reading aloud. The UI thread never waits for disk or network.

**IPC rules**

- Typed commands only, listed per window. No SQL, no paths, no general "fetch" command.
- The page frame gets **no** commands, and the app ignores messages from it.
- Types are generated from Rust for TypeScript, so both sides fail at build time if they differ.
- Note bytes and speech audio travel as raw binary, not JSON ([Tauri supports this](https://v2.tauri.app/develop/calling-rust/), OBSERVED).
- Lists are paged. Errors carry a code and safe text, never note content.
- Content written to a note goes through an editor (ADR-0003). Quick-add therefore creates **tasks only** in v1. A later "add a line to a note" must be passed to a window that runs the editor code.

**Reminders.** The planner in the core decides what fires when, using the mobile rules. Delivery differs:

| Situation | Behaviour |
|---|---|
| App running or in the tray | delivered |
| App fully quit | only if the OS holds the schedule: Windows scheduled toasts, macOS calendar triggers. The Tauri notification plugin **ignores schedules on desktop** (OBSERVED), so this needs small native code. Delivery after quitting is documented, **not tested by us** |
| PC off or asleep | not guaranteed. Windows drops a toast more than 5 minutes late if the PC was off (OBSERVED). A "missed" list appears at next start |
| Change made on another device while the app is quit | unknown here until the app runs |

Plan: schedule a rolling window of the next reminders with the OS (the mobile budget of 60 is the safe start) and refresh it on launch, edit, sync, wake and time-zone change. An M2 spike proves or disproves delivery on each OS; until then the UI promises nothing about a closed app. If the spike fails: tray process plus optional autostart, stated plainly.

## 6. Storage

Per profile (one per account, plus "local, no account"): one database, one attachments folder, one backups folder, in local app data.

| Truth | Where | Rebuildable? |
|---|---|---|
| Notes | operation log + snapshots in SQLite | **no** (snapshots yes, while the log is complete) |
| Planner rows, page metadata, cards, review log | SQLite rows with a clock per field | **no** |
| Attachment bytes | files named by their SHA-256; row holds id, hash, size and original name | **no**; from the cloud if uploaded |
| AI-written pages, audio, images | attachments with their source blocks; pages also carry the server signature | **no**: a new generation is a new charge |
| Read-aloud voices | one shared app folder, not synced, not in backups | yes, download again |
| Search index, links, previews, card schedule | SQLite derived tables | yes |
| Sync cursors, "to be sent" state | SQLite, this device only | yes, by comparing with the server |
| Tokens | OS keychain | sign in again |
| Entitlements, quota | server; local copy is a cache | yes |
| Window layout, planned reminders | this device only | yes |

- Fields and schema: [DATA_MODEL](specs/DATA_MODEL.md).
- Ids are uppercase UUID strings, the mobile convention, including the fixed derived ids. Not UUIDv7.
- **One database file** is what makes "task row + note operation" a single transaction.
- Settings: WAL, `synchronous=FULL`, foreign keys on, one writer; on macOS also `fullfsync`.
- SQLite must be 3.51.3 or newer because of a WAL corruption bug (OBSERVED, secondary source); `rusqlite` bundles its own copy, so the version is ours to pin.
- No encryption at rest in v1; reasons and options: [SECURITY §10](specs/SECURITY.md#10-encryption-at-rest).

## 7. Trust boundaries

Same model as [SECURITY](specs/SECURITY.md), which holds the detailed rules.

| Boundary | Trust | Consequence |
|---|---|---|
| WebView → Rust | WebView is **not trusted**: a hostile note might run script | narrow commands per window; Rust validates every argument |
| Files, paste, links, share codes, deep links → Rust | not trusted | limits and validation before storing |
| Supabase → Rust | authenticated, content still not trusted: another device may be old, faulty or compromised | same validation as an import |
| Rust → Supabase | the **client** is not trusted | RLS and server functions decide ownership, plan and quota |
| Edge Functions → AI, Stripe, stores | only functions hold credentials | verify signatures; process each event once; provider output is untrusted |
| **Model-written content** → server and app | not trusted: a note can contain text that steers the model | text results are a fixed JSON shape that Tabula draws; pages pass two independent controls, the parser with rebuild (server and app) and the locked frame, each meant to stop a hostile page alone; signature against altered files; label "Written by AI" outside the frame |
| Voice files → speech engine | not trusted until the pinned hash matches | mismatch: delete and offer the download again |
| Other programs of the same OS user | out of scope | said openly |

**Decision SECURITY leaves to this page: all networking and authentication run in Rust.** `supabase-js` is not used.

- Tokens never enter the WebView, so injected script cannot read the session.
- The content security policy can drop the Supabase addresses and allow only the app itself. Frames may show the page protocol and, for embeds in notes, `https:` websites ([SECURITY §4.2](specs/SECURITY.md#42-embedded-websites)).
- Sync continues while the window is hidden.
- Cost: we write a small client for the Auth, database, Storage and Realtime endpoints ourselves. We know of no official Rust SDK (ASSUMED). Start without Realtime: polling plus "sync now" is enough to be correct.

## 8. Offline rules and recovery

1. Every local feature works with no account and no network, from the first start.
2. A network call never blocks a local save or the start of the app.
3. A paid or network operation never replaces a local one silently.
4. "Saved" (on this computer) and "Synced" are two separate indicators.

| Works offline | Needs a connection |
|---|---|
| timetable, tasks, exams, absences, grades, reminders | sign-in, sync, attachment transfer |
| notes, tables, search, history | **every server AI feature**: AI cards, quiz, summary, mind map, page, audio, infographic |
| on-device cards, quiz, mind map, outline; review | downloading a read-aloud voice, once per language |
| read-aloud, after its voice is downloaded | re-checking a page for another app version |
| AI results already saved on this computer | buying or managing a plan; refreshing entitlements after the grace period |
| import and export of files, backups | share-code lookup, holiday lookup, calendar link import, updates |

**Failure recovery** (full rules: [RECOVERY_AND_MIGRATION](specs/RECOVERY_AND_MIGRATION.md))

| Failure | Recovery |
|---|---|
| Crash while typing | reopen; at most the last unacknowledged batch is missing |
| Damaged snapshot | older snapshot, then full replay |
| Damaged index | drop and rebuild |
| Damaged database | stop writing, keep the file, restore the newest verified backup, then sync what is newer |
| Restored backup | gets a new device id, or it would reuse operation numbers |
| Failed migration | restore the backup taken before it |
| Newer data, older app | read-only; per note for the block schema, whole database for the storage schema |
| Bad item from sync | quarantine, visible, retried after an update; the rest continues |
| Text lost in a merge | "Recovered text" on the note (unproven method, M0 prototype) |
| Deletion already synced everywhere | restore from Recently deleted, or from a backup as a new edit |
| AI provider down or switched off | fallback if the feature has one, named in the preview; otherwise a message and no charge |
| AI page fails its check | not shown; server check: not charged; app check: reported and refunded |
| Voice file damaged | delete, download again |
| Disk full | "Not saved" shown, text kept in memory, copy or export offered |

## 9. Performance design

Targets are locked; how they are measured is defined in the [release matrix](specs/RELEASE_TEST_MATRIX.md). Typing was measured in the M0 spike on the development PC (145 Hz display), which is not the low-end reference machine; the other targets are unmeasured in the app. macOS numbers from CI will be trends only.

| Target | What should make it possible | What is unproven | Outlook |
|---|---|---|---|
| Cold start < 2 s | open the database and draw Today from a few queries; load editor, KaTeX and settings later; no network at start; migrations and integrity checks not on the normal path | WebView start-up time on a slow PC | plausible |
| Idle RAM < 250 MB incl. WebView | one window at rest; helper windows destroyed; documents unloaded when closed; long lists rendered in part; speech engine and page frame exist only while used | the WebView's own base cost. WebView2 runs several processes (OBSERVED); an empty shell may use much of the budget | **at risk on Windows** |
| Key press to paint < 16 ms | storage, index and word count run after painting; few custom node views; no full-document work per key | 10,000 words with 10 tables: p95 **6.4 ms** in a paragraph, 5.3 ms in a table (MEASURED at 145 Hz). **Not shown at 60 Hz:** waiting for the next frame alone can take 16.7 ms; the work per key is 3 to 4 ms | met on this display for normal notes, open at 60 Hz, **missed at 10,000 blocks** |
| 10,000-block note usable | formulas render when visible; opening took under 0.5 s and pasting 500 blocks about 1 s (MEASURED) | typing p95 **48 to 89 ms** against 16 ms. Letting the browser skip off-screen blocks did not help (below) | **typing target missed**; owner decision below |
| Search < 50 ms | FTS5, one entry per block, prefix index; ranking capped for very common words | common words: about **135 ms** ranked on 100,000 synthetic rows, 0.6–10 ms for rarer ones (MEASURED, Python, warm cache). The cap is unmeasured | rare words plausible, **common words at risk without the cap** |

**Speech memory.** The listening-test process peaked at about 400–610 MB while speaking (MEASURED 2026-12-30, outside the app; to be measured again in the app). That is more than the whole idle budget, so the engine loads only while reading and is released afterwards (PROPOSED: after 2 minutes without reading). The M2 spike measures both the peak and whether the memory really returns. The idle target counts the app before reading and after release; the figure while reading is reported separately.

**Search detail.** FTS5 with `remove_diacritics 2` finds "stastie" in "šťastie"; ł, ß, ø and đ need our own folding column (MEASURED). Minimum two characters. If a word matches too many blocks, rank only a limited set, newest first, and say so.

**Long notes: what the spike measured.** Key press to paint, p95 in ms at start / middle / end of the note, one run per setting on the development PC; read them as rough sizes ([report](../spikes/editor-crdt/REPORT.md)).

| Blocks | Plain | With browser-level skipping (`content-visibility: auto`) | Scroll frame p95, plain / with |
|---|---|---|---|
| 1,000 | 10.7 / 12.0 / 9.2 | 6.1 / 9.7 / 5.9 | 7.1 / 7.2 |
| 3,000 | 17.9 / 14.5 / 19.5 | 17.5 / 19.2 / 24.2 | 7.2 / 27.8 |
| 10,000 | **48.0 / 89.3 / 67.1** | 44.4 / 53.9 / 53.9 | 13.9 / **83.4** |

The brief asks for "virtualised rendering". We had assumed that letting the browser skip off-screen blocks would do. It does not reach the target and makes scrolling much worse, so it is dropped. True virtualisation means maintaining a fork of the editor's view layer and breaks native find and drag selection (OBSERVED in an existing fork).

**Owner decision D is therefore open again: long notes.** The owner accepted the browser method provided the measurements pass; they did not. The two fallbacks named then:

| | A. Split a very long note into pages | B. A limit on blocks per note, with a warning before it |
|---|---|---|
| What happens | at a chosen length Tabula offers to divide the note at a heading into linked pages | near the limit a message appears; at the limit new blocks go into a new page |
| What the student notices | one long text becomes several pages: find in page, undo and history work per page; reading across the parts needs a click; links to moved blocks must lead to the new page | nothing in ordinary notes; in a very long one a warning, then a stop. A large paste or import is divided or refused with a reason |
| Two devices offline | both may split the same note, or one types in a part the other moves; needs its own merge tests | together they can pass the limit. Such a note must still open and stay editable, only slower |
| Cost to build (ESTIMATE) | medium to large: split command, moving blocks between documents, link redirects, export as one text, tests | small: a counter, two messages, handling of paste and import |
| Against the locked target | a single 10,000-block note is not offered | the same |

Both need a number. The measurements suggest somewhere between 1,000 blocks (within the target on this PC) and 3,000 (at the edge); a 60 Hz and a low-end run should come first. 

**Also considered.** *Collapsed sections* (the older plan's other fallback): only open sections would be drawn. Not measured; since skipping off-screen blocks did not bring typing to the target, it would need its own probe before it could be offered. Find, selection and printing across closed sections would need extra work. *Doing nothing:* long notes stay allowed and are slower to type in. Separately, other devices can only check a note up to 256 MiB of memory ([ADR-0003](adr/0003-editor-persistence-and-authority.md)); 20,000 paragraphs peaked at 152 MiB (MEASURED in review), so typing speed becomes a problem long before that limit.

**Both fallbacks give up the locked 10,000-block target for a single note; that is the owner's decision D, and it stays open.**

### M0 probes

| # | Probe | Reports | If it misses |
|---|---|---|---|
| P1 | seeded notes of 1,000, 3,000 and 10,000 blocks: 200 keys at start, middle, end | p50, p95, worst per key; trace | **run, missed at 10,000**: table above. **Owner decides**, the target is not quietly changed |
| P2 | same notes: open, scroll, select all, paste 500 blocks, undo | times; frames over 50 ms | opening, scrolling and pasting run (above); the rest open |
| P3 | memory of the whole process tree, 60 s after start: empty shell, Today, one note, extra window | MB per part | if the empty shell alone is near 250 MB, tell the owner at once |
| P4 | search on 100,000 and 500,000 blocks while autosave writes: rare, common, 2-letter, accented, no hit | p95 in the database and to paint | lower the ranking cap; order by date |
| P5 | cold start to usable Today | median, worst | move work after first paint |
| P6 | save acknowledgement time with full sync, SSD and slow drive | p50, p95 | run on this SSD: 4.0 and 8.7 ms. Slow drive open; if it misses: longer batches, never weaker durability without the owner |

Typing latency on a normal note is T15 in [ADR-0001](adr/0001-crdt-engine.md).

## 10. Integration risks, ranked

| # | Risk | Mitigation | Retired by |
|---|---|---|---|
| 1 | **Yjs and yrs disagree, or yrs crashes**. The M0 spike is in progress | conformance test in CI, `skip_gc`, scratch document, stored bytes never depend on yrs; ladder and stop rule in ADR-0001 | M0 (T10–T12) |
| 2 | **Merges lose text** in moves, joins and table merges (MEASURED on both engines) | lost-text recovery, history from the full log | prototype M0; built in M1 by the note-storage workstream (Opus), accepted by T6 and T7; two real installations M3 |
| 3 | **Large notes and memory miss the targets** | probes before the editor is built; page limit as fallback | early answer M0; proof on reference hardware M1 and M4 |
| 4 | **macOS and Windows ARM64 behaviour unknown**: no devices | CI smoke tests; owner obtains or borrows hardware, or named testers | M1 for the first macOS check, M4 for release |
| 5 | **Reminders with the app closed** may not fire | OS scheduling spike; tray fallback; honest text | M2 |
| 6 | **The locked frame behaves differently in real builds.** Isolation of the app bridge and the policy sent by our own protocol are unverified on macOS; on Windows the rule for frames sharing the app's origin must be tested | hostile page that skips the parser, run in the built app on every platform; parser and frame independent; a platform that fails gets no pages | M3; the macOS part needs a real Mac |
| 7 | An older app opens a newer note and **deletes blocks** (MEASURED on both engines) | gate before the editor mounts, also for live updates | M0 (T13), M3 across versions |
| 8 | The Rust core differs from the mobile rules | golden files from mobile, property tests | read-only M0, edits M2 |
| 9 | Own Supabase client in Rust: token refresh, Realtime, uploads | small scope, polling first, contract tests | M3 |
| 10 | `prosemirror-tables` bugs with merged cells | every command × undo × reload test; disable what fails | M0 basics, M1 |
| 11 | **Read-aloud says numbers in a wrong form.** The Slovak, Czech and English voices were accepted by the owner; the rules that turn numbers into words cannot decline every word correctly | stated subset, safe fallback forms, fixtures approved by native speakers ([READ_ALOUD §9](specs/READ_ALOUD.md)); other languages stay hidden | M2 |
| 12 | Two speech engines are native code inside the app: ARM64 (unverified for `libpiper`) and macOS builds, memory, crashes | spike before building; a target without one engine offers the other's voices; saved work survives a crash; a separate helper process if it proves unstable | M2 |
| 13 | Several AI providers: different limits, errors, prices and age conditions; one may disappear | one interface, contract tests per adapter, switches, tested fallbacks | M3 |
| 14 | Built app behaves differently from development mode (content policy, deep links) | smoke tests run the built app | M0, then every milestone |
| 15 | A dependency the design rests on slows down (the CRDT binding, single-maintainer packages) | pinned versions, small surface, quarterly check | watched, never fully retired |

## 11. Decisions index

| ADR | Decision | Status |
|---|---|---|
| [0001](adr/0001-crdt-engine.md) | CRDT engine: Yjs format, `yrs` in Rust, no AppFlowy port | Accepted by the owner 2026-12-30; the M0 spike and its stop rule still apply |
| [0002](adr/0002-sync-and-conflicts.md) | Sync and conflict rules | Accepted 2026-12-30 |
| [0003](adr/0003-editor-persistence-and-authority.md) | The CRDT document is the note; Rust never edits content | Accepted 2026-12-30 |
| [0004](adr/0004-shared-core-licensing-boundary.md) | Licence boundary and closed backend parts | Accepted 2026-12-30 |
| [0005](adr/0005-spaced-repetition.md) | FSRS with a mergeable review log | Accepted 2026-12-30 |

Decided on this page: networking and authentication in Rust (§7); one database file per profile (§6); one live editor per note and short-lived helper windows (§5); quick-add creates tasks only in v1 (§5); one permissive parser crate, `tabula-page`, compiled into both server and app (§3, §4G); speech in its own AGPL crate, loaded only on use (§2, §9).

For the owner: nothing new here. Open choices on providers, allowance and users without the 18+ confirmation are in [AI_STUDY_TOOLS §12](specs/AI_STUDY_TOOLS.md); voices in [READ_ALOUD §8](specs/READ_ALOUD.md).

Locked decisions: [DECISIONS](DECISIONS.md). Milestones: [PLAN](PLAN.md).
