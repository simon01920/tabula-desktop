# Tabula Desktop — implementation plan (P1)

Status: **approved by the owner on 2026-12-30** at every recommended default ([DECISIONS.md](DECISIONS.md)). Progress is in [ROADMAP.md](ROADMAP.md) and [PROJECT_STATE.md](PROJECT_STATE.md); this file keeps the plan and notes where reality took another way.

Related: architecture [ARCHITECTURE.md](ARCHITECTURE.md) · decisions [DECISIONS.md](DECISIONS.md), [adr/](adr/) · mobile assessment and **the complete parity matrix** [ASSESSMENT.md](ASSESSMENT.md) §4 · progress [ROADMAP.md](ROADMAP.md) · handoff [PROJECT_STATE.md](PROJECT_STATE.md).

## 1. Supporting specifications

| Topic | Document |
|---|---|
| Entities, school years, lesson identity, authority table | [specs/DATA_MODEL.md](specs/DATA_MODEL.md) |
| Sync wire contract, first sign-in, conflicts | [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md), [adr/0002](adr/0002-sync-and-conflicts.md) |
| Backups, history, restore, migrations, mobile compatibility matrix, importers | [specs/RECOVERY_AND_MIGRATION.md](specs/RECOVERY_AND_MIGRATION.md) |
| CRDT engine and the M0 validation spike | [adr/0001](adr/0001-crdt-engine.md) |
| Editor persistence and authority | [adr/0003](adr/0003-editor-persistence-and-authority.md) |
| Licence boundary, public/private backend | [adr/0004](adr/0004-shared-core-licensing-boundary.md) |
| Spaced repetition | [adr/0005](adr/0005-spaced-repetition.md) |
| Editor, tables, page layout, document formats | [specs/EDITOR.md](specs/EDITOR.md) |
| Keyboard shortcuts (single table) | [specs/SHORTCUTS.md](specs/SHORTCUTS.md) |
| Flashcards and quiz | [specs/FLASHCARDS.md](specs/FLASHCARDS.md) |
| AI study tools (quiz, summary, mind map, AI-written pages, audio, infographics), model tiers, allowance | [specs/AI_STUDY_TOOLS.md](specs/AI_STUDY_TOOLS.md), [specs/prompts/INTERACTIVE_PAGE_PROMPT.md](specs/prompts/INTERACTIVE_PAGE_PROMPT.md) |
| Read-aloud with local natural voices, numbers spoken as words | [specs/READ_ALOUD.md](specs/READ_ALOUD.md) |
| Education proposals (12, ranked) | [specs/EDUCATION_PROPOSALS.md](specs/EDUCATION_PROPOSALS.md) |
| Entitlement transitions and quota rules | [specs/ENTITLEMENTS.md](specs/ENTITLEMENTS.md) |
| AI provider, billable generation, operating costs, storage, SMTP | [specs/AI_AND_COSTS.md](specs/AI_AND_COSTS.md) |
| Owner guide outlines (payments, AI provider) | [specs/OWNER_GUIDES_OUTLINE.md](specs/OWNER_GUIDES_OUTLINE.md) |
| Student privacy | [specs/PRIVACY.md](specs/PRIVACY.md) |
| Desktop security, account flows | [specs/SECURITY.md](specs/SECURITY.md) |
| Performance method, platform matrix, release readiness | [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md) |
| Look and components; navigation and screens | [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md); [DESIGN_PROPOSAL.md](DESIGN_PROPOSAL.md) |
| Design research: what was pulled (its capture and Banani plan is superseded, kept as a record) | [specs/DESIGN_RESEARCH_PLAN.md](specs/DESIGN_RESEARCH_PLAN.md) |
| Skills, agents | [SKILLS.md](SKILLS.md), `.claude/agents/` |
| Setup, tests, secrets | [DEVELOPMENT.md](DEVELOPMENT.md), [TESTING.md](TESTING.md), [SECRETS_MAP.md](SECRETS_MAP.md) |

## 2. Milestones at a glance

| Milestone | Outcome | Closes when |
|---|---|---|
| **S — Setup and design track** | Toolchain, approved skills, design references, concept screens, **visual approval (given 2026-12-30)** | Owner approves a visual direction; design documents refreshed |
| **M0** | Scaffold, Rust core, local storage, read-only planner parity, tray; editor + CRDT validation spike | Offline day view and next lesson run from fixtures; core passes the mobile conformance fixtures; spike report with every test's result; gates green |
| **M1** | Notes MVP in the approved shell: subject pages, block editing, Word-familiar formatting and tables, local persistence, recovery | Editor test plan passes; crash and rebuild tests pass; design system recorded |
| **M2** | School blocks, linked homework, flashcards and review, on-device quiz and mind map, read-aloud with natural voices, templates, daily notes, global hotkey, notifications; **all** planner editing flows | The acceptance walkthrough passes at 1024 × 640 by keyboard; every REQUIRED parity row up to M2 passes; the on-device study tools and read-aloud pass offline |
| **M3** | Accounts, sync, entitlements, AI proxy and the AI study tools, Stripe, mobile purchase verification, both owner guides, importers, simulated mobile contract tests, sign-in card | Two desktop installs converge through Supabase; contract and RLS suites pass; billing and quota suites pass in test mode; the AI tools and every locked-frame test pass on each platform that ships pages |
| **M4** | Release CI for three architectures, installers, updater (**pulled forward**, §8), signing placeholders, About and notices, final parity and performance evidence | Release checklist complete; every budget reported as met, missed or unmeasured |

Track S runs beside M0. **M1 UI work does not start before the visual approval.**

Paths named for M1–M4 are **provisional**: they follow the layout in [ARCHITECTURE.md](ARCHITECTURE.md) §2 and are fixed when the M0 scaffold exists. The rule that does not change: one writer per path.

## 3. Track S — setup and design (after approval)

| # | Work | Who | Needs |
|---|---|---|---|
| S1 | Install Rust (rustup, targets `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`), pnpm; verify `tauri` prerequisites; verify the Swift toolchain that the mobile project already uses inside WSL (needed by the fixture generator in M0 W4) | Sonnet | approval of toolchain installs |
| S2 | Install the approved skills; wire them into `.claude/agents/`; update SKILLS.md | Sonnet | approved skill list |
| S3 | Design references: **done 2026-12-30.** Pulled from every connected service up to its free limit, nothing bought; logged privately, results in [specs/DESIGN_RESEARCH_PLAN.md](specs/DESIGN_RESEARCH_PLAN.md) §0 | Fable + agents | — |
| S4 | Concept screens: **done 2026-12-30.** Drawn by hand as our own HTML and CSS. **Banani is not used**, by the owner's decision; none of its 12 credits was spent | Opus | S3 |
| S5 | Visual checkpoint: **passed 2026-12-30.** Approved: the concept screens, then the lesson countdown (sidebar foot row), then Exams and Absences as drawn. The interface is built on the branch `feature/shell` | Owner | S3, S4 |
| S7 | Read-aloud listening test: **done 2026-12-30**, two rounds; Piper and Supertonic voices accepted for Slovak, Czech and English, with numbers written out as words | Sonnet | — |
| S6 | DESIGN_SYSTEM written from the approved direction, the other design documents brought in line: **done and reviewed 2026-12-30** | Opus, QA | S5 |

**Evidence that closes Track S:** the private capture log and the unspent Banani ledger; the owner's visual decisions recorded in DECISIONS; DESIGN_SYSTEM written and reviewed ([review](reviews/2026-12-30-design-system.md)).

## 4. M0 — foundation and validation

**Contract first:** W1 fixes the entity types and the Tauri command surface; everything else depends on it.

| # | Workstream | Tier | Must finish first | Owned paths | Can run alongside |
|---|---|---|---|---|---|
| W0 | Workspace scaffold, lockfiles, CI (build, rustfmt, Clippy, frontend lint, tests, gitleaks, licence check, ban on paid Tiptap packages) | Sonnet | S1 | root manifests, `.github/`, `apps/desktop` skeleton | — (first) |
| W1 | `tabula-core`: model, canonical JSON, IDs, clocks, merge; conformance tests | Opus | W0 | `crates/tabula-core/src/{model,json,sync}` | W4, W8 |
| W2 | `tabula-core`: rotation, date resolution, now/next, task grouping, exam countdown, grades, absences, **reminder planner** (pure logic only; delivery is M2) | Opus | W1 types | `crates/tabula-core/src/{schedule,tasks,exams,reminders}` | W3, W8 |
| W3 | `tabula-store`: SQLite schema, migrations, integrity check, backup, FTS5 with diacritic folding | Opus (schema), Sonnet (backup) | W1 types | `crates/tabula-store` | W2, W8 |
| W4 | Fixtures: three synthetic school weeks (elementary, secondary, university); mobile fixture intake (needs the owner's yes); a small generator that calls the mobile Swift core read-only to produce the merge and clock vectors the mobile fixtures lack | Sonnet + Haiku | W0 | `tests/fixtures`, `tools/merge-vectors` | W1 |
| W5 | Tauri commands (read-only), typed bindings, window permissions and content-security baseline with their tests | Sonnet | W1–W3 | `apps/desktop/src-tauri/src/commands`, `capabilities/` | W6 |
| W6 | Disposable read-only UI: Today (five states), Timetable (grid both orientations, week, day, tiles), Tasks, Exams, Grades, Absences, empty states; text framework with plural rules, using the mobile string catalogue for existing texts (provenance recorded) | 2 × Sonnet | W5 contract (mocked first) | `apps/desktop/src/routes/*` (one writer per route), `src/i18n` | W7 |
| W7 | Tray: native menu and tooltip with the next lesson | Sonnet | W5 | `apps/desktop/src-tauri/src/tray.rs` | W6 |
| W8 | **Editor validation spike** (Tiptap + the chosen CRDT; tests T1–T16 of ADR-0001); first version of the notes crate | Opus | W0, owner's CRDT decision | `spikes/editor-crdt` (disposable), `crates/tabula-notes` | W1–W7 |
| W9 | Performance harness and first measurements | Sonnet | W3, W6, W8 | `tools/perf` | — |

M0 UI is disposable on purpose: the production shell waits for the visual approval.

**Acceptance (measurable):**
1. With the network disabled, the app opens the secondary-school fixture and shows the correct Today state and next lesson for five scripted clock times (before school, in lesson, break, after school, holiday).
2. `tabula-core` reproduces the mobile results on the conformance fixtures: databases, merges, schedule results and reminder plans equal the fixture outputs; zero mismatches.
3. Every timetable view renders the fixture week, including a rotation week, a cancelled lesson, a changed lesson, a missed lesson and a two-period lesson.
4. Tray tooltip names the next lesson and updates at a lesson boundary and after sleep/wake.
5. Spike report lists T1–T16 with pass, fail or not run, on Windows in the real WebView and on a macOS CI runner; the stop rule of ADR-0001 is applied; binding or storage failures are resolved before M1.
6. Gates green: build, `cargo fmt --check`, Clippy without warnings, frontend lint, tests; secret scan and licence check pass.
7. First numbers, each labelled measured or unmeasured: cold start, idle memory, FTS5 search on a stated corpus, and typing latency and scrolling in notes of 1,000, 3,000 and 10,000 blocks (the probes of [ARCHITECTURE.md](ARCHITECTURE.md) §9).

**Evidence that closes M0:** CI run links, the conformance test output, the spike report, the performance sheet, QA reviews in `docs/reviews/`.

## 5. M1 — notes MVP

Precondition: visual approval (S5) and DESIGN_SYSTEM (S6), both met 2026-12-30; spike resolved. **Order changed:** the shell and the planner views (N1 to N3) are built first, with editing (P1, P2) where the commands exist; of the notes work, N4 (note storage) is built and reviewed; N5 (editor core) is built and reviewed with conditions open, on its own branch, not yet on the real storage; the rest of N6 to N10 is not built.

| # | Workstream | Tier | Must finish first | Owned paths (provisional) | Can run alongside |
|---|---|---|---|---|---|
| N1 | Design-system components (tokens, buttons, lists, inspector, dialogs, toasts, empty, loading, error and offline states), light and dark | Sonnet | S6 | `apps/desktop/src/lib/ui` | N4 |
| N2 | Production shell: sidebar, routes, history, breadcrumb, command palette, restore-last-place, shortcut registry built from the single table | Sonnet | N1 | `apps/desktop/src/lib/shell`, `src/routes/+layout` | N4, N5 |
| N3 | Port the M0 planner views into the shell (still read-only) | Sonnet | N1, N2 | `apps/desktop/src/routes/{today,timetable,tasks,exams}` | N5 |
| N4 | **Built and reviewed 2026-12-31** ([review](reviews/2026-12-31-notes-store.md)). Note storage: operation log, snapshots, version gate, quarantine with its read-only view, **lost-text recovery**, history, recently deleted, automatic backups | Opus | M0 W3, W8 | `crates/tabula-notes`, `crates/tabula-store/src/notes` | N1, N2 |
| N5 | Editor core: block families (the schema is exactly [EDITOR_SCHEMA](specs/EDITOR_SCHEMA.md): **every** block, attribute and mark there is in the first build, also those whose features come later, among them the cue, quiz, mind map, AI, recording, document and handwriting blocks; the `every-block` fixture), toolbar, slash menu, Markdown shortcuts, drag handles, math, code, callouts, toggles, images/files, paste sanitisation with its tests | Sonnet (Opus for selection and undo) | N4 contract | `apps/desktop/src/lib/editor` | N2, N3 |
| N6 | Tables: selection, merge/split, resize, insert/delete, header rows, contextual tools | Opus | N5 | `apps/desktop/src/lib/editor/table` | N7 |
| N7 | Pages under subjects, subpages, backlinks and page links (open points: KI-57), search index and palette search | Sonnet | N4 | `apps/desktop/src/routes/{subject,page,search}`, `crates/tabula-store/src/search` | N6 |
| N8 | Markdown import/export; focus mode; PDF export **only if approved** | Sonnet | N5 | `apps/desktop/src/lib/formats` | N6, N7 |
| N9 | Accessibility and keyboard pass (shortcut checks of SHORTCUTS §5); 10,000-block and keystroke measurements | Sonnet + QA | N5, N6 | `tools/perf`, test files only | — |
| N10 | Education feature 4 (cue column with hide-to-recall), approved with the P1 package (2026-12-30): its blocks `cueBlock`, `cuePrompt`, `cueNotes` are in the schema; this item builds the two-column view, hide and reveal | Sonnet | N5 | `apps/desktop/src/lib/editor/blocks/cue` | N6 |
| N11 | **Spell-check** ([EDITOR §2.2](specs/EDITOR.md#22-spellcheck-and-text-direction); owner, 2026-12-30: in the supported languages, dictionaries as packs). First step, a spike in the worker process: `spellbook` with the current Slovak, Czech, Hungarian and German dictionaries against the fallback numbers of §2.2, and the Czech and Ukrainian confirmations asked for (**done 2027-01-01**, except that nobody has been asked; Hungarian held back). **Part 1, the Rust side, is built; part 2, the interface, is not.** Then: the worker with its limits and restart, the pack downloader (M1, before read-aloud needs it) with manifest, hosting and licence gate, decorations, the suggestions menu, language per note, personal dictionary, off switch | **Opus** (spike, worker, limits, downloader), Sonnet (menu, settings) | N4 (two page fields and the dictionary-word record, before the schema freeze), N5; owner's answers S1, S3, S4 | `apps/desktop/src/lib/editor/spell`, `apps/desktop/src-tauri/src/{spell,packs}/`, `crates/tabula-helper`, `tools/dictionaries` | N6, N7 |
| N12 | **Attachment storage.** Table `attachments` with all columns of DATA_MODEL §3.6 (`pixel_width` and `pixel_height` among them, read when a picture or video is added) and its migration; files by SHA-256; copying in from a dialog and in pieces from the page; the copy records of DATA_MODEL §3.7c; release and clean-up; hash list in backups; the `tabula-file:` protocol; opening with working copies and the ask-list ([SECURITY](specs/SECURITY.md) §4, §5) | Opus | N4; N5 on the real storage | `crates/tabula-store/src/attachments`, `apps/desktop/src-tauri/src/files` | N6, N7 |
| N13 | **Pictures and files in the page** ([EDITOR §2.5](specs/EDITOR.md#25-pictures-and-files-in-the-page)): drop, paste, pick, resize (pictures and videos), alt text, caption, file card, sound and video player, placeholders | Sonnet | N12; the look of these blocks (DESIGN_SYSTEM §8.26) | `apps/desktop/src/lib/editor/blocks/files` | N6, N7, N14 |
| N14 | **Websites and online videos** ([EDITOR §2.4](specs/EDITOR.md#24-websites-and-online-videos-embedblock)). (a) `embedBlock`, `caption` of `image` and `width` of `fileAttachment` in the Tiptap schema and the fixture **with the first commit of N5's schema**; the Rust rows (list, search text, recovery: EDITOR_SCHEMA §6) in the same commit as the documents. Until (c) the block is shown as its card, without any request. (b) `embed_check`, the policy change, navigation and new-window handlers, the hostile test site. (c) The menu after pasting, frame, card, height, focus rules, the setting | (a), (b) Opus; (c) Sonnet | (a) nothing, it is part of N5; (b) N5 on the real storage; (c) (b) and the look | `apps/desktop/src-tauri/src/embed.rs`, `apps/desktop/src/lib/editor/blocks/embed` | N12, N13 |

**N4, still open:** no restore of notes before the checking helper (KI-23, KI-41); lost-text recovery is not called before sync; no daily notes or page links.

**N13, built and reviewed 2027-01-01** ([review](reviews/2027-01-01-media.md)). Open: a video still changes its size once when its metadata arrives (no stored dimensions; EDITOR §2.5 allows one move; measured 68, 360, 480 px high on insertion); a record that cannot be read says "Waiting for sync"; read-only notes show no pictures (before sync); real dialogs, a real drag, opening in another program, a USB stick, macOS and a screen reader are untried.

**N12, built and reviewed 2027-01-01** ([review](reviews/2027-01-01-attachments.md)). Open: KI-43 before a restore screen; KI-44; the monthly hash check (RECOVERY §4); and, with N13 in the built app, real dialogs, opening and playback, a USB stick, and macOS with the first Mac.

**Spell-check acceptance (N11):** on each platform every shipped language (10; 11 once Ukrainian is confirmed) marks the wrong words of its fixture, marks none of the listed right words and has the intended word among the first five suggestions for at least 90 % of the typos; Slovak and Czech fixtures are approved by a native speaker; **a hostile word (the 96-letter Hungarian one among them) never blocks typing or closes the app**, and a killed or crashed worker comes back; the menu opens at once and suggestions stop at their time limit; a note with two languages accepts both; words in a script neither language uses are not marked; a new note takes the app language and a change survives a restart; ja, zh-Hans and uk show "not available"; nothing is marked in code, formulas or addresses; "Add to dictionary" survives a restart and can be undone in Settings; off removes every mark; marking adds no operation and no undo step; at 1,000, 3,000 and 10,000 **blocks**, checking adds at most 1 ms to keystroke-to-paint at p95 and only visible and changed blocks are checked; each pack downloads by one click, resumes, verifies, then works offline, is removed, and a wrong hash or oversized file is refused; a capture shows no request except a started download; menu and "next misspelling" work by keyboard; every pack carries its licence and source address, the installer holds no dictionary and `tabula-core` has no new dependency. **Tests:** fixtures per language in Rust; worker limit and crash tests; downloader tests against a local server; decoration tests (edits, remote edits, undo, excluded nodes); the manual rows of [RELEASE_TEST_MATRIX §6.2](specs/RELEASE_TEST_MATRIX.md#62-spellcheck).

**Acceptance of N12 to N14:**

| Step | Done when |
|---|---|
| N12 | a file of each way in is stored once per hash and opens again after a restart; killing the process 200 times while copying leaves no row without its file and no block without its row; a 2 GB file goes through without being held in memory; the three-generation example of DATA_MODEL §3.7c gives its IDs, and the file survives the purge of the first two pages; a backup from before still opens; two profiles never see each other's files; every type of SECURITY §5.1 asks once and no other does; `tabula-file:` refuses HTML, AI pages, unknown IDs and another account's IDs |
| N13 | the rows "Pictures and files", "Sound and video files" and "Attachment availability" of EDITOR §9, in the built app |
| N14 | (a) `the_list_is_the_specification`, the comparison of all three and `every-block` pass; a note is found by title, address and caption; a swallowed embed is offered back. (b) and (c): the row "Embeds" of EDITOR §9 and the row "Embedded website" of SECURITY §13 in the built app; a capture shows no request before the student's choice and none afterwards but the frame's own; a real YouTube and Vimeo video play on Windows. On macOS YouTube may refuse, because it demands a referring address that an app page there probably does not send ([YouTube](https://developers.google.com/youtube/terms/required-minimum-functionality)): then YouTube is shown as a card on macOS and this is recorded as a known issue |

**Acceptance:** the test plan in [specs/EDITOR.md](specs/EDITOR.md) passes (tables with undo, reload and merged headers; cross-block selection; clipboard; IME; keyboard-only editing); killing the process at random points loses no acknowledged edit; dropping and rebuilding the search index leaves note bytes unchanged; an older schema opening a newer note shows a read-only view and writes nothing; the concurrent table and block-move cases (T6, T7) lose no text without offering it back as "Recovered text"; keystroke-to-paint and the 10,000-block document are measured and reported against the budgets; design QA passes in both themes at 1024 × 640 and in the single-column layout below 600.

**Also required for M1 (schema for later features):** a fixture with every block of EDITOR §2, including quiz, mind map, AI page, audio and AI image, saves and reopens unchanged; a build with an older schema opens it read-only and writes nothing.

**Evidence that closes M1:** editor test run output, the fault-injection log, the index-rebuild byte comparison, the performance sheet, the spell-check spike figures and fixture results, the shortcut check sheet, design QA review with screenshots of the working UI against DESIGN_SYSTEM.

## 6. M2 — school workflows and full planner editing

| # | Workstream | Tier | Must finish first | Owned paths (provisional) | Can run alongside |
|---|---|---|---|---|---|
| P1 | Planner editing: timetable, subjects, lessons, day changes, bell schedules, terms and holidays, timetables manager (incl. archive) | 2 × Sonnet | M1 shell | `apps/desktop/src/lib/editors/timetable`, `crates/tabula-core/src/mutations/timetable` | P2, P3, P6 |
| P2 | Tasks and exams editing, subtasks, repeats, grades, revision planner, absences settings and marking | Sonnet | M1 shell | `apps/desktop/src/lib/editors/{tasks,exams}`, `crates/tabula-core/src/mutations/{tasks,exams}` | P1, P3, P6 |
| P3 | Settings parity, appearance override, palette packs, the remaining languages (12) | Sonnet | N1 | `apps/desktop/src/routes/settings`, `src/i18n` | P1, P2 |
| P4 | Reminders: desktop delivery, quiet hours, quiet during lessons; **spike on delivery with the app closed** | Opus (delivery spike), Sonnet (UI) | M0 W2 | `apps/desktop/src-tauri/src/reminders` | P1–P3 |
| P5 | Lesson links, daily notes, lesson templates, homework creation (task row and note block in one transaction, both-way links), `/exam`, exam-topic checklists, absence catch-up pages | Opus (transactional parts), Sonnet | M1 editor, P2 | `apps/desktop/src/lib/editor/blocks/school`, `crates/tabula-store/src/links` | P6, P7 |
| P6 | Flashcards: extraction rules, preview, review with FSRS, file text extraction; on-device quiz from existing cards (quiz storage and attempt log in the store); on-device mind map from a note's headings and lists; outline summary | Sonnet (Opus review of scheduler glue) | M1 editor | `apps/desktop/src/routes/review`, `crates/tabula-core/src/srs` | P1–P5 |
| P7 | Global quick-add hotkey and window (tasks only); note in a second window; tray "Add homework…" | Sonnet | N2 | `apps/desktop/src-tauri/src/{hotkey,windows}.rs` | P5, P6 |
| P8 | Local import and export: phone backup file, calendar file or link, share code, link or QR image; workspace export and restore; validation of untrusted imports with its tests; the overwritten-values journal used by merge imports | Sonnet (Opus for restore and merge) | P1, P2 | `crates/tabula-store/src/{import,export}`, `apps/desktop/src/routes/import` | P6, P7 |
| P9 | Approved education features (other than 4) | Sonnet | owner's selection; P5, P6 | per feature | P7, P8 |
| P10 | Read-aloud with local natural voices, two engines (Piper through `libpiper`, Supertonic through `sherpa-onnx`). First step: the spike of READ_ALOUD §5.2 on all three targets, with its fallback rule. Before an engine is added: the gate also checks that the core depends on no workspace crate (the ban on engine crates by name is already active). Then: speech crate, language packs (size shown, resumable, verified by hash, removable), playback commands, a PROVENANCE entry per engine and voice, marking of the current sentence, loads only while reading; hidden for a language that is not ready | Opus (spike), Sonnet (rest; Opus review of the native runtimes) | P11 interface; owner's choice of pack hosting; M1 editor | `crates/tabula-speech`, `apps/desktop/src/lib/readaloud` | P1–P9, P11 |
| P11 | Text expansion for read-aloud (READ_ALOUD §9, §10): numbers, dates, units, abbreviations and signs into words in Slovak, Czech and English, sentence splitting, the map back to the note's characters, fixtures and property tests. Pure logic, original code | Opus | the interface (types) first; native-speaker review of the fixtures before it closes | `crates/tabula-core/src/spoken`, `tests/fixtures/spoken` | P1–P10 |

**P8:** restoring notes from a backup depends on the checking helper (KI-23).

**School connections** (owner, 2027-01-02; [SCHOOL_SYNC](specs/SCHOOL_SYNC.md)). They run beside the other items; the calendar file and link of P8 are steps 2 and 6 here. Opus for logic, storage and sign-in, Sonnet for screens; every screen is drawn for the owner first.

| # | Step | Must finish first | Owned paths |
|---|---|---|---|
| SC1 | **Built 2027-01-02.** Golden files; credits in the model, the subject form and the grades; the types of a school's answer | – | `crates/tabula-school`, `crates/tabula-core/src/credits.rs`, `tests/fixtures/school` |
| SC2 | **Built 2027-01-02**, the screen awaits the owner. Calendar file with exams picked in the preview. Open: "Replace" a timetable, as on the phones | SC1 | `crates/tabula-core/src/{ics,text_fold.rs,mutations/import.rs}`, `apps/desktop/src-tauri/src/{commands,state}/calendar.rs`, `apps/desktop/src/lib/views/CalendarDialog.svelte` |
| SC3 | **Built 2027-01-02**, called by nothing yet. Base of syncing: matching, planner, apply, delete, connect again | SC1 | `crates/tabula-school/src/{matching,planner,sync}.rs`, `crates/tabula-store` (save without an undo step), `apps/desktop/src-tauri/src/state/school.rs` |
| SC4 | Requests, credential store, connection file, refresh, sign-in window; its security table first | – | `apps/desktop/src-tauri/src/{school,secrets}` |
| SC5 | MAIS with sign-in (Beta) | SC3, SC4 | `crates/tabula-school/src/mais` |
| SC6 | Calendar link that refreshes | SC2, SC3, SC4 | `crates/tabula-school/src/calendar` |
| SC7 | MAIS, public timetable | SC5 | `crates/tabula-school/src/mais` |
| SC8 | EduPage without sign-in | SC3, SC4 | `crates/tabula-school/src/edupage` |
| SC9 | EduPage with sign-in (Beta) | SC8 | the same |
| SC10 | AiS2 and UIS (Beta) | SC5 | `crates/tabula-school/src/ais` |
| SC11 | Finding one's university, privacy texts, help, accessibility | SC5 to SC10 | interface, `docs/specs/PRIVACY.md` |

**Acceptance:** the acceptance walkthrough of the brief passes by keyboard at 1024 × 640 with the synthetic secondary week (steps in [DESIGN_PROPOSAL.md](DESIGN_PROPOSAL.md) §9); one task shows in Tasks, under its subject and on the lesson, with no duplicate after edit, completion, undo and deletion on either side; every parity row marked REQUIRED for M0–M2 passes its acceptance test; reminder tests pass for sleep/wake, date and week change, overlapping reminders, quiet-hour boundaries, denied permission and shortcut conflicts; restore on a clean installation brings back notes, attachments, links, archived years, tasks and review data; malformed backup, calendar and share inputs are rejected without a crash.

**Also required for M2 (on-device study tools and read-aloud):** with the network disabled, a quiz is made from four cards, answered, and its attempts survive a restart; a mind map is made from a note's headings and edited as an outline; an outline summary is inserted. Read-aloud ships in Slovak, Czech and English, each with a male and a female voice: every expansion fixture passes and is approved by a native speaker (English: a fluent reader); a note with all listed number forms is read by every voice and no digit reaches an engine; each language pack downloads, continues after an interruption, verifies, then works offline, and is removed without breaking another; the current sentence is marked correctly; no text leaves the computer; a wrong hash or an oversized file is refused; a language that is not ready shows no button; a target without one engine offers the other engine's voices and the gap is named. Memory while reading and after release is reported.

**Evidence that closes M2:** the fixture run and the signed-off fixture lists per language; the log of text received by the engines; a network capture during reading; the interrupted-download and hash-failure logs; both speech engines built for all three targets, or the fallback recorded; a recording and the E2E run of the walkthrough, the parity matrix with a result per row, the reminder test log including the closed-app spike result, the clean-install restore log, QA reviews.

## 7. M3 — accounts, sync, billing, AI

Needs from the owner before start: Supabase projects (staging, production), Stripe account, AI provider account, SMTP sender domain, Google OAuth client, Apple developer account (Sign in with Apple). See §11.

| # | Workstream | Tier | Must finish first | Owned paths (provisional) | Can run alongside |
|---|---|---|---|---|---|
| B1 | Supabase schema, RLS, private storage policies with the allowance check; RLS tests with two users and anonymous access | Opus | owner's backend-openness choice (ADR-0004) | `supabase/migrations`, `supabase/tests` | B3 |
| B2 | Sync engine: push/pull for entities, note operations and snapshots, attachments, first sign-in choices, account switch, sign-out, deletion, epoch change | Opus | B1, B3 | `crates/tabula-sync` | B4 |
| B3 | Auth: one sign-in card (email code and link, optional password, Google, Apple), the 18+ confirmation at registration and the later "confirm 18+" action (the screens; the server-side gate is B10), browser callback for a running and a closed app, password reset, account linking, email templates | Sonnet (Opus for callback and token storage) | Supabase project | `apps/desktop/src/routes/account`, `src-tauri/src/auth` | B1 |
| B4 | Entitlements: Stripe Checkout, Billing webhooks, Customer Portal, Stripe Tax; App Store and Google Play verification; entitlement cache with offline grace | Opus | B1 | private backend repository or `supabase/functions/billing` (per ADR-0004), `apps/desktop/src/routes/plans` | B2 |
| B5 | AI proxy: validation, quota reserve/commit/release, metering, key rotation, server-side model switch; disclosure UI | Opus (server), Sonnet (UI) | B4 | private backend repository or `supabase/functions/ai`, `apps/desktop/src/lib/ai` | B6 |
| B6 | Simulated mobile client, fixtures and repeatable contract checks; publish SYNC_CONTRACT and ENTITLEMENTS | Opus + Sonnet | B1, B4 | `tests/contract`, `tools/mobile-sim` | B5, B7 |
| B7 | Importers on the desktop/backend side; MOBILE_MIGRATION.md | Sonnet (Opus review) | B2 | `crates/tabula-sync/src/import`, `docs/MOBILE_MIGRATION.md` | B5, B8 |
| B8 | PAYMENTS_GUIDE.md and AI_PROVIDER_GUIDE.md for a non-expert owner | Sonnet | B4, B5, B10, B12 | `docs/PAYMENTS_GUIDE.md`, `docs/AI_PROVIDER_GUIDE.md` | B6, B7 |
| B10 | AI study tools on the server: Normal and Smarter text tiers with per-model unit weights and the disclaimer, quiz, summary and mind map; per-provider switches and fallbacks; the 18+ confirmation gate | Opus (server), Sonnet (UI) | B5 | private backend repository or `supabase/functions/ai`, `apps/desktop/src/lib/ai` | B6–B9 |
| B11 | AI-written learning pages (Ultra). First step: prove the page checker runs inside the server function and the locked frame holds on a real Mac. Then: the permissively licensed page checker used by server and app, server signature, the locked frame with its own protocol and policy inside the normal page area, the fixed page runtime, and every frame test of AI_STUDY_TOOLS §5 | Opus | B10 | `crates/tabula-page`, `apps/desktop/src-tauri/src/pageframe`, `apps/desktop/src/lib/pageruntime` | B12 |
| B12 | AI audio (podcast or spoken summary) and AI infographics (Ultra): speech and image providers, the non-Google fallback for both with a switch-off test, limits, storage as attachments, labels. B5, B10 and B12 write to the same server paths and run one after the other | Sonnet (Opus review) | B10; owner's provider choices after the paid evaluations | private backend repository or `supabase/functions/ai`, `apps/desktop/src/lib/ai` | B11 |
| B9 | Privacy and support: age gate and consent screens (texts pending professional advice), privacy notice placement, "Download my account data", redacted diagnostic export and support report with a log-redaction test | Sonnet (Opus review) | B3 | `apps/desktop/src/routes/{privacy,support}`, `crates/tabula-store/src/diagnostics` | B5–B8 |

**Acceptance:** two independent desktop installs converge after concurrent offline edits, with reordered and repeated deliveries and an interrupted transfer; the worked example (deadline edit on one device, completion on the other) keeps both changes; a deletion synced everywhere can be restored; first sign-in never uploads local data without asking; a server restore (epoch change) loses no operation; no cross-user read or write succeeds, and a direct storage upload cannot exceed the allowance beyond a stated temporary limit that the clean-up job removes; duplicate, expired, refunded, revoked and account-mismatched purchases behave as the entitlement matrix says; webhook replay and a crash between receipt and processing change nothing; quota never goes negative and never double-charges under concurrent and retried requests; local generation still works offline and out of quota. Evidence is labelled simulated, provider sandbox or live device; only verified flows are claimed.

**Also required for M3 (AI study tools):** each AI tool delivers a usable result in staging with the exact text shown first; charges match the unit rules; Free and Pro are refused on the server for every AI tool of Ultra (Pro may only make flashcard sets); a Google-backed request without the 18+ confirmation is refused on the server; switching off each provider activates the named fallback or a clear message, with nothing charged; the one allowance is never exceeded under parallel requests, and no request is refused because of a count per tool; a page refund happens at most once. All tests of AI_STUDY_TOOLS §5.5 pass in the built app on each platform that ships pages; a platform with an open or unrun test ships without them.

**Evidence that closes M3:** the hostile-page test log with a packet capture per platform; results of the text, speech and image evaluations with the owner's choices; the switch-off log; server refusals for plan and age; the quota log including refunds; the two-install convergence log, RLS and storage test output, contract-suite output with the simulated mobile client, Stripe test-mode and store-sandbox logs, the quota concurrency test output, both owner guides reviewed by the owner.

## 8. M4 — release

**R1 and R3 are pulled forward** (owner, 2026-12-30) and start now, beside M1 and M2, in the order of [specs/UPDATES.md](specs/UPDATES.md) §10. They no longer wait for M3. **No installer is given to anyone** before the licence notices are in the bundle, the owner has confirmed product name and app identifier, and he has made the updater keys. The full matrix, installers on real devices and final evidence stay in M4.

| # | Workstream | Tier | Must finish first | Owned paths (provisional) | Can run alongside |
|---|---|---|---|---|---|
| R1 | Release pipeline: macOS ARM64, Windows x64, Windows ARM64; pinned actions; signing in a separate approved job; beta, promotion, stages, withdrawal (UPDATES §7) | Sonnet, reviewed by Opus | R3 step 1; the owner's keys for the first real run | `.github/workflows/{release,promote}.yml` | R3, R4, M1, M2 |
| R2 | Installers and first-launch checks per platform | Sonnet | R1 | `apps/desktop/src-tauri/tauri.conf.json`, `installer/` | R3, R4 |
| R3 | Updater (UPDATES §3–§6, §8): check, download, verification, installation on restart, on quit, from the tray and at the next start, recovery before the web view, local test server with throw-away keys; tests 1–17. **First:** the types and transitions of UPDATES §5.6 with a fake status, for R3a | Opus | nothing for the logic; `feature/shell` merged for quit and restart | `apps/desktop/src-tauri/src/updater.rs`, `tools/update-server` | M1, M2, R1 |
| R3a | Interface of the updates: sidebar foot line, Settings and About states, texts in 13 languages (UPDATES §6) | Sonnet | the types of R3; the owner's approval of the drawings (UP-7) and of automatic installation (UP-4) | `apps/desktop/src/lib/updates` | R3 |
| R4 | About window completed with the source link and the commit of the build, full licence notices, NOTICE and PROVENANCE completeness (a basic About page already ships in M2 with Settings, P3) | Sonnet | — | `apps/desktop/src/routes/about`, `NOTICE`, `docs/PROVENANCE.md` | R1–R3 |
| R5 | Signing and notarisation: placeholders, or real credentials if the owner has bought them | Sonnet | owner's signing decision | CI secrets, `docs/SECRETS_MAP.md` | R2 |
| R6 | Final evidence run: full parity matrix, performance on the reference hardware, accessibility, scaling, languages, screen readers | Fable + QA | R1–R5 | `docs/reviews/`, `docs/release/` | — |

**Acceptance:** every row of [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md) has a result or a stated verification gap; an invalid update is rejected and an interrupted one leaves data intact; the About window links the exact source of the build; each performance budget is reported as met, missed or unmeasured, with the hardware named.

**Evidence that closes M4:** release CI links for three architectures, the updater test log, the filled release matrix, the final performance sheet, the list of remaining production credentials. Missing hardware is reported as a gap, not as a pass.

## 9. Working rules

- **One writer per file.** Root manifests, lockfiles, migrations and generated bindings belong to the workstream named in the task brief; anyone else asks Fable.
- **Branches:** one feature branch or worktree per workstream; small conventional commits; merge only after QA pass and Fable's gates.
- **Review capacity:** one independent Opus reviewer. At most **four** changes may wait for review; when the queue is longer, Fable stops starting new implementer tasks. Mechanical and documentation diffs are reviewed in batches; critical changes (auth, billing, permissions, CRDT, migrations, sync) need failure tests and integration evidence.
- **Agents in parallel:** up to 10; typical M0–M2 mix is 1 Opus implementer, 1 Opus QA, 3–5 Sonnet, Haiku for searches.
- **Evidence:** a command and its output. A UI is never "done" because it compiles.
- **Security tests** in [specs/SECURITY.md](specs/SECURITY.md) belong to the workstream that builds the feature (named above: W5, N5, P8, B1, B3) and are checked by QA.
- **Nested paths:** N6, N10, N13 and N14 own folders inside the N5 editor path. N5 finishes first; each task brief names the split so that one writer per path holds.
- **Reference code:** implementers get distilled specifications, not the reference repositories.

## 10. Test coverage map

| Layer | What | From |
|---|---|---|
| Core unit and conformance | Model, merge, resolver, reminder planner against mobile fixtures and generated merge vectors | M0 |
| Property tests | CRDT merge convergence; merge of structured entities (order independence) | M0 spike, M1 |
| Store | Migrations, interrupted saves, integrity, backup and restore | M0, M1, M2 |
| Editor | Tables, selection, clipboard, IME, undo, long documents, lost-text recovery | M1 |
| E2E critical flows | Acceptance walkthrough; first run; import; review session | M2 |
| Contract | Sync wire fixtures; simulated mobile client; RLS and storage | M3 |
| Billing and quota | Webhook idempotency and crash retry, purchase edge cases, concurrent quota | M3 |
| Release | Install, update, tray, menus, sleep/wake, scaling, screen readers, layouts | M4 |

## 11. What the owner must provide, and when

| Item | Needed by | Cost (see sources in the linked specs) |
|---|---|---|
| Decision on the CRDT engine (ADR-0001) | before M0 W8 | — |
| GitHub repository name for the public remote | before the first push | free |
| Yes or no to copying the mobile test fixtures and string catalogue into this public repository | before M0 W4 and W6 | — |
| A Mac, or acceptance of CI-only macOS evidence; a Windows-on-ARM device or the same acceptance | M0 (spike), M4 | hardware, or a stated gap |
| Read-aloud: pack hosting, review of the Slovak fixture list, a native reviewer for the Czech list ([READ_ALOUD](specs/READ_ALOUD.md) §8) | hosting before M2 P10; reviews before P11 closes | free |
| Accounts with the AI providers in scope (Mistral, Anthropic, OpenAI, Google, and the chosen speech and image providers); the paid evaluations (about US$20 each, proposed) | M3 | evaluations as approved |
| Supabase projects, AI provider account, SMTP domain, Google OAuth client | M3 | about US$25 a month for Supabase from the first real user (the free plan has no backups); the paid evaluations as approved |
| Stripe account (the trade-licence and VAT questions need an accountant) | M3 | no fixed fee |
| Apple Developer Program (Sign in with Apple, notarisation; also needed for mobile purchases) | M3 for Apple sign-in, M4 for notarisation | US$99 a year |
| Windows code-signing certificate | before a public beta | decided after the first unsigned test release: free through SignPath if it accepts the project (open points in UPDATES §4.3), otherwise up to about US$300 a year |
| Updater keys (main, manifest and spare), made by the owner; confirmation of product name and app identifier; the choices of [UPDATES](specs/UPDATES.md) §9 | before the first installer | free, about 20 minutes |

## 12. Development usage: estimates and budgets

Units are subagent tokens in millions (M). **These are estimates with about ±50 % uncertainty**; exact costs are not available in advance. Usage is covered by the owner's Claude Max subscription; paid extra usage is switched off, so reaching a limit pauses work and never creates a charge. Actuals for P0 and P1 are in [PROJECT_STATE.md](PROJECT_STATE.md) and are the calibration for this table.

| Milestone | Haiku | Sonnet | Opus implementer | Opus QA | Fable | Total |
|---|---|---|---|---|---|---|
| Track S | 0.2 | 1.5 | — | 0.5 | 1 | ~3 |
| M0 | 0.5 | 12 | 10 | 6 | 3 | ~32 |
| M1 | 0.5 | 20 | 12 | 9 | 4 | ~46 |
| M2 | 0.5 | 32 | 14 | 13 | 4 | ~64 |
| M3 | 0.5 | 19 | 26 | 13 | 5 | ~64 |
| M4 | 0.3 | 8 | 3 | 4 | 2 | ~17 |

Calibration from P0 and P1, before the review round: about 4.9 M subagent tokens moved the weekly subscription meter by 2 points and the 5-hour meter by 17 points. That is roughly 29 M tokens per 5-hour window and 2.5 M per weekly point. So Track S and M4 each fit in one window; M0 to M3 need two each and are paced across windows; M0 is on the order of 13 weekly points.

Proposed budget rule: each milestone may use its estimate plus 30 %. **Warning at 70 % of a milestone's estimate with less than half of its acceptance criteria met**: Fable reports and re-plans before continuing. Actuals against estimates are reported after every milestone. Design credits (nicelydone, Pixlpin, Banani) and external services are separate budgets and are never bought or upgraded without asking.

## 13. Scope status

| Item | Status | Decision owner | Latest useful decision |
|---|---|---|---|
| Planner parity (matrix) | Required | — | — |
| Editor baseline, school blocks, flashcards, sync, billing, AI proxy | Required | — | — |
| CRDT engine | Proposed (steps outside the brief's wording) | Owner | before M0 W8 |
| Education features | Proposed, ranked | Owner | feature 4 before the M1 schema freeze; the rest before M2 |
| Editor candidates marked "owner selects" | Proposed | Owner | before M1 N5 |
| PDF export | Proposed for v1 | Owner | before M1 N8 |
| DOCX import/export | Proposed later | Owner | before M2 |
| OCR, photo timetable import on desktop | Awaiting evidence | Owner | before M2 P8 |
| Tabs, card gallery | Deferred | Fable | after M1 |
| AI study tools: quiz, summary, mind map (on-device and AI); AI-written pages, AI audio and AI infographics for Ultra | Required (owner decisions of 2026-12-30) | — | — |
| Read-aloud with natural voices | Required for Slovak, Czech and English (voices accepted 2026-12-30); other languages stay hidden until they have an accepted voice and checked expansion rules | Owner: reviewers and hosting | before M2 P10 |
| Speech and image providers (the Ultra allowance is decided: 12M units, no counts per tool, 2026-12-31); whether under-18s may use the non-Google AI features | Proposed / open | Owner | before M3 B10 |
| BYOK | Not approved; documented only | Owner | any time |
| Mobile-side export, live migration, mobile cutover | Out of scope (future mobile project) | — | — |

## 14. Top risks

| Risk | Effect | Mitigation | Retired at |
|---|---|---|---|
| CRDT binding loses text on concurrent moves, joins, cell merges | Silent content loss | Lost-text recovery (N4), version gate, spike with stop rule | M0, M1 |
| 10,000-block typing under 16 ms is unproven | Missed budget | Measure in M0; fall back to splitting pages or a block cap | M0 |
| Reminders with the app fully quit | Parity gap on desktop | Native scheduling spike; honest UI copy | M2 |
| No Mac and no ARM device | Unverified platforms | CI runners; stated gaps; owner hardware decision | M0, M4 |
| Mobile has no account or billing code | "Pro" cannot be bought anywhere yet | Simulated mobile client; honest messages; Pro stays mobile-only | M3 |
| Selling as an individual in Slovakia | Ultra cannot be sold | Accountant confirmation; managed-payments alternative | before M3 |
| Whether accounts without the 18+ confirmation may use the non-Google AI features | Decides whether a guardian-consent step is built | Owner decision (open) | before M3 B10 |
| AI-written pages shown inside the app | A flaw in the locked frame could expose notes | HTML and CSS only, allow-list parser with rebuild, signature, locked frame; every frame test on real builds, macOS included | M3 |
| Read-aloud says a number in a wrong grammatical form | Sounds careless, above all in Slovak and Czech | Stated subset, safe fallback forms, fixtures approved by native speakers | M2 |
| `libpiper` does not build on Windows ARM64 | Lili, Jirka and Cori missing there | Fallback: that target offers the Supertonic voices only | M2 |
| Review queue grows | Slow merges | Queue limit of four | ongoing |
