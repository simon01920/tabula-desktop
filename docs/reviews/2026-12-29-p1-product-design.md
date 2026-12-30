# QA review: P1 package, product, design, parity and completeness

| | |
|---|---|
| Reviewed revision | staged tree `ea76ab7ce17c00d3561f28af296f19c784205bd5` (recomputed with `git write-tree` before the review: equal; no commit exists yet) |
| Reviewer | independent Opus 5.6 QA; wrote none of the package |
| Scope | product, design, parity, completeness, records, public-repo hygiene. Technical specifications are covered by a second reviewer; here they were checked only for presence and for contradictions with the documents in scope |
| **Verdict** | **REJECT** (5 blocking, 20 should-fix). The blocking items are document edits; none needs new research |

## Method

| Item | How |
|---|---|
| Read in full | build brief v4.2; owner summary, PLAN, ASSESSMENT, DESIGN_LANGUAGE, UX_PRINCIPLES, DESIGN_PROPOSAL, DESIGN_SYSTEM, DESIGN_RESEARCH_PLAN, EDITOR, FLASHCARDS, EDUCATION_PROPOSALS, SKILLS, PROJECT_STATE, DECISIONS, ROADMAP, KNOWN_ISSUES, TECHNICAL_DEBT, PROVENANCE, DEVELOPMENT, README, NOTICE, CLAUDE.md, agent files, ignore, hook and CI files; research notes 00, 02, 04, 06 |
| Read in large part | research note 03; RELEASE_TEST_MATRIX, PRIVACY, AI_AND_COSTS, DATA_MODEL §4–9 |
| Headings and searches only | ARCHITECTURE, SECURITY, ENTITLEMENTS, RECOVERY, SYNC_CONTRACT, TESTING, SECRETS_MAP, OWNER_GUIDES_OUTLINE, ADRs. Coverage marks for these mean "present", not "correct" |
| Not read | research notes 01, 05, 07, 08, 09 |
| Parity | script over all 183 rows (path exists, line range inside the file, status and milestone counts); 35 rows compared with the opened source (list below) |
| Images opened | two: the Today screen (light) and the Android timetable overview sheet |
| Contrast | recomputed from the hex values |
| Skills loaded | apple-design, accessibility, web-design-guidelines (rules fetched live), frontend-design, taste-skill (app-screen chapter, first part). From apple-design, the keyboard, menu-bar, sidebar, settings and dark-mode pages were searched, not read whole. `ui-ux-pro-max`, listed in the agent definition, was not loaded |
| Not possible | anything on a running app, a real keyboard layout or a screen reader: no code exists |

Commands and results: link check: no dead link; own anchor check: no dead anchor; `gitleaks` on the staged tree: no leaks; hook with gitleaks removed from PATH: exit 1.

## 1. Completeness against the brief

COVERED = present and usable. PARTIAL = present with a gap, see the finding.

### P0 list (brief §8)

| Item | Where | State |
|---|---|---|
| 1 Inputs and read-only boundaries | PROJECT_STATE, owner summary §1 | COVERED |
| 1 nicelydone, Pixlpin, Banani access with zero spend; gaps raised | DESIGN_RESEARCH_PLAN §1, PROJECT_STATE | COVERED |
| 1 Agent readiness (models, permissions, concurrency, context limits, delegation, MCP, usage reporting) | PROJECT_STATE "Agent readiness" | PARTIAL: context limit given only for the lead; named agents never invoked (stated honestly) |
| 2 Repository, ignore rules, scanning, agents, skills, references | repository root, SKILLS, PROVENANCE | PARTIAL: hook mode (S15) |
| 3 iOS assessment, screenshots, parity matrix | ASSESSMENT | PARTIAL (B3) |
| 4 Notion, references, web, growth.design | UX_PRINCIPLES, PROVENANCE, EDITOR | COVERED |
| 5 Continuity records and three living documents | `docs/` | PARTIAL: UX_PRINCIPLES contradicts settled scope (B1) |

### P1 package (brief §8)

| Item | Where | State |
|---|---|---|
| Architecture: boundaries, public/private, flows, storage, trust, recovery, risks | ARCHITECTURE §1–10 | COVERED (presence) |
| Plan: milestones, deliverables, acceptance criteria | PLAN §2–8 | PARTIAL: M4 has no workstreams (B4) |
| Plan: dependencies, parallel streams, file ownership, closing evidence per milestone | PLAN §4 for M0 only | **PARTIAL (B4)** |
| Plan: reviewer capacity, test coverage, matrix link | PLAN §9, §10, header | COVERED |
| Five ADRs with context, decision, consequences, validation | `adr/0001`–`0005` | COVERED (presence) |
| 8–12 education proposals and cut | EDUCATION_PROPOSALS | COVERED (12, all fields present) |
| Document formats | EDITOR §7 | COVERED |
| AI provider comparison, Ultra quota, SMTP | AI_AND_COSTS §1, §5, §10 | COVERED (presence) |
| Skills inventory, additions, assignments, gaps | SKILLS | PARTIAL: differs from the checklist (S12) |
| Cost estimates by milestone and tier | PLAN §12 | COVERED; one wrong sentence (S11) |
| Capture shot list, balances, spend, two Pixlpin slots | DESIGN_RESEARCH_PLAN §2 | PARTIAL: no cumulative cost (S9) |
| Banani plan and visual checkpoint | DESIGN_RESEARCH_PLAN §3–5 | PARTIAL: prompts do not answer their questions (S10) |
| Navigation and design proposal for the whole product | DESIGN_PROPOSAL | PARTIAL (B2, S1–S6) |
| Editor, tables, academic organisation, flashcards | EDITOR, DATA_MODEL §4–5, FLASHCARDS | COVERED |
| Mobile compatibility matrix | RECOVERY_AND_MIGRATION §8 | COVERED |
| M0 validation plan | ADR-0001 validation plan, EDITOR §5.4, §9, PLAN W8 | COVERED |
| Recovery and migration | RECOVERY_AND_MIGRATION | COVERED (presence) |
| Privacy, security | PRIVACY, SECURITY | COVERED (presence) |
| Entitlement transitions, AI accounting, operating costs, storage | ENTITLEMENTS §3, AI_AND_COSTS §3, §8, §9 | COVERED (presence); recurring cost absent from the owner summary (S13) |
| Release test matrix | RELEASE_TEST_MATRIX | PARTIAL: RTL and spellcheck missing |
| Owner summary, delegated and owner decisions separated | P1_OWNER_SUMMARY §3, §4 | COVERED |
| Approval checklist, each decision linked | P1_OWNER_SUMMARY §7 | **PARTIAL (B5)** |

### P1 requirements in other sections

| Brief | Requirement | Where | State |
|---|---|---|---|
| §3 | Roster: model, responsibility, tools, write scope, skills, handoff, escalation | `.claude/agents/` | COVERED (S16 for small gaps) |
| §3 | Budgets, warning points, uncertainty | PLAN §12 | COVERED |
| §3 | Records table | all ten files exist | COVERED |
| §4 | Principle: source, problem, flow, decision, evaluation | UX_PRINCIPLES 1–18 | COVERED |
| §4 | Navigation map; preferred layout and alternative | DESIGN_PROPOSAL §2, §3 | COVERED |
| §4 | Context panel compared with sidebar and page | DESIGN_PROPOSAL §3 A, B | COVERED |
| §4 | Today, timetable, subject, editor, homework, exams, absence recovery | DESIGN_PROPOSAL §4 | COVERED |
| §4 | Empty workspace, long subject list, archived years | DESIGN_PROPOSAL §4 | COVERED |
| §4 | **Busy week** | only "Busy day" for the Today list | PARTIAL (S4) |
| §4 | Sidebar grouping, favourites, breadcrumbs, history, tabs, windows, palette, search scopes, focus mode, menus, title bar | DESIGN_PROPOSAL §2, §4–7 | COVERED |
| §4 | Shortcuts | DESIGN_PROPOSAL §7 | PARTIAL (B2, S3) |
| §4 | Tray | DESIGN_PROPOSAL §7 | PARTIAL: three different definitions (S5) |
| §4 | Minimum size | DESIGN_PROPOSAL §3 | PARTIAL (S1) |
| §4 | Component states in both themes (proposals before approval) | DESIGN_LANGUAGE §8 | PARTIAL: loading, empty, error, offline missing (S6) |
| §4 | Shot-list columns | DESIGN_RESEARCH_PLAN §2 | PARTIAL (S9) |
| §5 | Matrix columns; milestone per flow | ASSESSMENT §4 | PARTIAL (B3) |
| §5 | School years, carry-over, archive, multiple timetables, change of school, attendance, cross-year search | DATA_MODEL §4 | COVERED |
| §5 | Rule and occurrence; demonstrations; what stays linked | DATA_MODEL §5 | COVERED |
| §5 | Twelve block families, toolbar, slash menu, tables | EDITOR §2, §3, §5 | COVERED |
| §5 | Writing, table and page-layout candidates with support, work, scope, limits, keyboard and undo test | EDITOR §4, §5.3, §6 | COVERED |
| §5 | Flashcards: extraction or generation, preview, duplicates, sources, files, scans, OCR, time zones, resume | FLASHCARDS §1–7 | COVERED |
| §6 | Registration, sign-in, verification, password recovery, account linking as separate flows; email templates | SECURITY §9 (callbacks); template work in PLAN B3 | **PARTIAL (S7)** |
| §7 | Reference hardware, versions, sample sizes, statistics | RELEASE_TEST_MATRIX §2, §3 | COVERED |
| §7 | Scaling, long labels, plurals, diacritics, screen readers, shortcut collisions | RELEASE_TEST_MATRIX §6 | COVERED |
| §7 | **RTL readiness** | no mention in any document (only bidirectional file names in SECURITY) | **MISSING (S8)** |
| §7 | **Spellcheck** | no mention in any document | **MISSING (S8)** |

## 2. Approval checklist

| Required line | State |
|---|---|
| Implementation plan, education selection, skill installs, capture budget, Banani allowance | present and linked |
| Proposed scope | links to "§4 above", not to the supporting documents |
| Unresolved owner choices | "each linked table"; no link |
| Development spending | present and linked |
| Decision D (meaning of "virtualised rendering"), listed under "Must be answered to start M0" | **absent** |

Delegated and owner decisions are separated. ADRs are marked "Proposed", approvals "pending". Nothing found that starts work, spends or installs before approval.

## 3. Parity matrix

All 220 distinct mobile paths exist and every line range is inside its file. The totals in §4.14 are correct (157, 5, 3, 16, 2). No create, edit, complete, delete, settings or reminder flow sits in M0 or lacks a milestone, except photo import, which is marked as an owner decision.

Rows compared with source: P-001, 009, 021, **032**, 039, 040, 046, 050, 059, **061**, 064, 066, 067, 069, 074, 079, 084, 086, **087**, 091, 092, 093, 094, 098, 102, 104, 106, 110, 111, 112, **115**, 126, 128, 148, 152. Bold = wrong or incomplete; the others agree with the code. Date arithmetic in the tests (weekdays, ISO week 53, clock changes) is correct.

## BLOCKING

**B1. UX_PRINCIPLES contradicts settled requirements.**
- §15 "Whether Tabula Desktop has accounts at all is still undecided" and Open questions 1–2 ("Are there accounts and sync at all, and with which service?", "What is in the free tier?"). The brief and DECISIONS L4, L9, L10 settle all of this: optional accounts, Supabase, fixed plans.
- §7 "no permanent toolbar". The brief requires a visible formatting toolbar; EDITOR §3 and DESIGN_PROPOSAL §4 say always visible. DESIGN_PROPOSAL §11 question 3 reopens the same requirement.
- *Fix:* delete the §15 sentence and both questions; change §7 to "one quiet, always visible toolbar row; block handles on hover or focus; focus mode hides it"; narrow DESIGN_PROPOSAL §11 question 3 to the toolbar's look.

**B2. The homework step of the acceptance walkthrough does not work as written.** DESIGN_PROPOSAL §4 "Homework from a sentence", §7, §9.
- §9: "Select the sentence → `/homework`". Typing `/` on a selection replaces the sentence. EDITOR §2.1 also opens the menu only at line start or after a space.
- `Ctrl/Cmd+Shift+H` is the default highlight shortcut of the Tiptap highlight extension, which EDITOR §4 includes.
- `Ctrl/Cmd+.` is given to the inspector (DESIGN_PROPOSAL §7) and to superscript (EDITOR §4). On macOS, Cmd+Period is also the system "Cancel an operation".
- `Ctrl/Cmd+\` is given to the sidebar and to Clear formatting. EDITOR flags it, DESIGN_PROPOSAL assigns it anyway.
- *Fix:* define two paths. (a) Caret in a line: `/homework` takes the line's text as the title. (b) Selection: a "Make homework" command on a free shortcut, in the context menu and in the toolbar. Say what stays in the note. Publish **one** shortcut table for shell and editor, and have EDITOR, DESIGN_LANGUAGE §8.2 and DESIGN_PROPOSAL §7 link to it.

**B3. The parity matrix, presented as complete, has wrong and missing rows.** ASSESSMENT §4.
- **P-032** lists the badges as cancelled, exam, tasks, change. The code is cancelled > **absent** > exam > tasks > change (`Packages/TimetableUI/Sources/TimetableUI/Components/TimetableCellPresentation.swift`); the Android sheet shows the absent mark on Week blocks. DESIGN_LANGUAGE §7 repeats the error. *Fix both; test: a missed lesson with an exam shows the absent mark.*
- **P-115** promises three actions for every notification. In code, tasks and exams have three, "pack bag" only "in 1 hour", lessons none (`Packages/TimetableCore/Sources/TimetableCore/Reminders/ReminderPlan.swift`, `ReminderCategory`). *Fix: list the actions per kind.*
- **P-087** omits two rules in `ExamListModel.swift`: a derived exam period for university students with two or more upcoming exams and no stored period, and grouping by week outside periods. *Add both to behaviour and test.*
- **P-061** does not name the strict or continuous week policy and the offset, both editable on mobile (`App/Sources/Editors/TimetableEditor.swift`). *Name them.*
- **No row** for: revision sessions as a task kind (time range instead of "due", reminder "at its start, or none", kind not offered in the picker; `docs/specs/STUDENT_TOOLS.md` §3); empty states (no timetable, no lessons yet, no tasks, all done, no exams, no grades). *Add rows with the next free numbers, M0 for display and M2 for editing, and update §4.14 and the "183" in the owner summary.*

**B4. PLAN lacks required fields for M1 to M4.** The brief asks, for each milestone, what can run concurrently, what must finish first and which evidence closes it, plus file ownership.
- M1: no owned paths, no closing evidence. M2: no owned paths, no concurrency column, no closing evidence. M3: no dependencies, concurrency or paths. M4: one paragraph, no workstreams.
- *Fix:* give M1–M3 the M0 table columns, give M4 a short table (CI matrix, installers, updater, signing, About and notices, evidence run), and add an "Evidence that closes M*n*" line to each. State that later paths are provisional if they are.

**B5. The approval checklist omits a decision the summary says is needed to start M0.** P1_OWNER_SUMMARY §4 D, §7.
- D has no line in §7, so an owner who answers every line still leaves M0 without an answer.
- "Proposed scope", "Unresolved owner choices" and "Public remote" do not link to supporting documents, which the brief requires for each decision.
- *Fix:* add a D line linked to ARCHITECTURE §9; link F, G, H, I, J and K–U directly in the checklist; link TESTING for the fixtures.

## SHOULD FIX

**S1. Window sizes conflict, and the minimum is too large for scaled laptops.** DESIGN_PROPOSAL §3; DESIGN_LANGUAGE §5, §9; ASSESSMENT P-002.
Breakpoints are 1180/860/720 in one document and 1100/700 in the other; sidebar 248 or 240; text column 720 or 672; P-002 tests 600 px although the minimum window is 720. A 1366 × 768 laptop at 150 % offers about 911 × 512 CSS px, less than the 520 minimum height; at 200 % about 683 × 384. App zoom of 200 % at 1024 wide leaves 512 CSS px, for which DESIGN_PROPOSAL defines no layout. *Fix:* one breakpoint table in DESIGN_PROPOSAL, linked elsewhere; a lower minimum; a single-column layout below 700 for zoom and scaling (WCAG 1.4.10).

**S2. "Open notes" does not resume.** DESIGN_PROPOSAL §4 Today, §9. The brief says the student "resumes the subject's notes". The hero opens the page of this occurrence or creates a new one; for a lesson without a page the student gets a new page, not yesterday's. It also creates it from a template, while EDITOR §2.1 says templates are "never applied automatically" and hazard H2 forbids writing content on open. *Fix:* no page for this lesson → offer "Continue *last page*" and "New page"; align the template rule in both documents.

**S3. Shortcuts that conflict with the system, layouts or assistive technology.** DESIGN_PROPOSAL §7, DESIGN_LANGUAGE §7, §8.2.
- `Ctrl+Alt+H` system-wide: Ctrl+Alt equals AltGr on Windows. On macOS, Control+Option is the VoiceOver modifier and VO-H opens its help menu.
- `Ctrl+Cmd+F` for focus mode is the macOS full-screen shortcut; `F11` is full screen in most Windows applications.
- `Ctrl+\`, `Cmd+[`, `Cmd+]` need AltGr or Option on Slovak, Czech and German layouts. Tiptap's default `Ctrl+Alt+1–3` for headings has the AltGr problem too.
- `Ctrl+1…5` ends in Review in one document and Subjects in the other.
- Single letters (`N`, `H`, `T`) "outside text fields" do not satisfy WCAG 2.1.4 unless they work only on the focused component or can be switched off. SC 2.1.4 is missing from UX_PRINCIPLES §18.
- *Fix:* choose letter-based combinations, check them on the Slovak layout, record them in the single table of B2.

**S4. Busy week not designed.** DESIGN_PROPOSAL §4 Timetable. *Fix:* describe a week with overlaps, a sixth day, 10 or more periods, double lessons, several badges and a changed day, at 1024 × 640: what is dropped first, minimum cell size, when the list fallback starts.

**S5. The tray has three definitions.** UX_PRINCIPLES §17: off by default. PLAN W7 and DESIGN_PROPOSAL §7: a popover, in M0 and always present. ARCHITECTURE §5: native menu and tooltip in M0. P-174 and P-175 test all five Today states in the tray at M0. Apple's guidance is a menu rather than a popover, shown by the user's choice. *Fix:* M0 native menu and tooltip; M2 popover if still wanted; state the default once; adjust W7, P-175 and P-176.

**S6. State coverage is incomplete.** DESIGN_LANGUAGE §8 covers hover, focus, pressed, selected, disabled, done, cancelled and past. Loading, empty, error and offline have no visual proposal in either theme. The 0.4 opacity for cancelled cells gives about 1.6:1 to 2.5:1 on Classic fills (0.6: 2.3:1 to 4.8:1); the text only says to "verify". *Fix:* add four rows with light and dark treatment; drop opacity for cancelled and use the 50 % past-fill mix with full-contrast text, strikethrough and symbol.

**S7. Account flows are not separated.** PLAN B3 and SECURITY §9 include password reset; UX_PRINCIPLES §15 says "no password"; the sign-in card shows neither. Registration, linking a second provider to an account, and the list of email templates are not specified. *Fix:* one short table in SECURITY or SYNC_CONTRACT: flow, entry, email sent, result, failure. State whether passwords exist; if not, tell the owner that password reset then has no function and ask.

**S8. RTL readiness and spellcheck are missing** from the whole package although the brief lists both for verification. *Fix:* RELEASE_TEST_MATRIX §6: logical CSS properties, a mirrored pseudo-locale, mixed-direction text in notes; EDITOR: which spellchecker is used per WebView, how the language is chosen, what happens for Slovak, and off in code and formulas.

**S9. Capture plan cost tracking.** DESIGN_RESEARCH_PLAN §2. The running balance reads "unknown" ten times. *Fix:* add cumulative estimated calls (2, 4 … 20). Craft sign-in is a named must-have but ranks fourth: say that items 1–4 get one search each before any gets a second. For Pixlpin state which call consumes a free screen or that it is unknown, since a search precedes each screen.

**S10. Banani prompts do not fit their questions.** DESIGN_RESEARCH_PLAN §3–4.
- G1 should decide "inspector docked or on demand" and "sidebar under the title bar", but the prompt fixes one state and does not mention a title bar.
- No prompt asks for a narrow window, which the checkpoint must show.
- G3 and DESIGN_PROPOSAL show Lecture / Seminar / Lab chips for a secondary-school subject. Mobile shows lesson type only for university. *Show chips only when the subject has two or more types; use a university subject in G3.*
- Card radius 16 px in the preamble, 12 px in DESIGN_LANGUAGE §9.
- G4 asks for two frames in two themes under a cap of 1 credit, although a generation may cost several. *Mark it "only if the price probe allows".*
- "Gymnázium – 2.B" is the sample timetable name in the mobile source. It is synthetic, but the plan says no private source is used. *Use a new name.*

**S11. PLAN §12 arithmetic.** "No milestone fits in a single 5-hour window" is wrong by its own calibration (17 points for 4.9 M, so about 29 M per window): Track S (3 M) and M4 (17 M) fit. PROJECT_STATE says 25 M. *Correct the sentence and use one figure.*

**S12. Skills differ between documents.** SKILLS §2 proposes the Supabase MCP server and, conditionally, the Tauri bridge. The checklist names neither the first nor its condition and says the second is not recommended. *Move the bridge to "Not recommended"; name or drop the Supabase MCP server in the checklist.*

**S13. Recurring cost is not in the owner summary.** AI_AND_COSTS §8 expects $25 a month from the first real user, no backups on the free plan, and Ultra income below cost at 1,000 users. PLAN §11 says only "Supabase free tier first". *Add one row to summary §4 or §6 with the monthly figure, the range by user count and the spend guard.*

**S14. Education feature #4 has no home.** The recommended cut puts it in M1. PLAN lists education only as P9 in M2, and §13 sets the decision "before M2". It also adds a two-column block, which affects the editor schema. *Add an M1 workstream and set the decision to "before the M1 schema freeze".*

**S15. The pre-commit hook does not run everywhere.** `.githooks/pre-commit` is staged with mode 100644. Git on macOS and Linux ignores a non-executable hook and lets the commit through. On Windows it fails closed (tested). *Run `git update-index --chmod=+x .githooks/pre-commit`.*

**S16. Records.**
- PROJECT_STATE "Last verified gates": "see the commit note below"; there is none. *Write the result.*
- PROJECT_STATE "Revision: see `git log -1`": no commit exists. *Record the tree id until then.*
- PROJECT_STATE lists the independent review as done before a verdict existed. *Set it from the actual reports.*
- `scout-haiku` may be given mechanical edits but has no Edit or Write tool. *Add Edit, or remove that duty.*

**S17. Claim about screenshots.** Owner summary §1: "1,578 app images located". The inventory behind it counts image files, including website captures, test photos, device frames, icons and duplicate folders. *Say "1,578 image files, many of them duplicates or not app screens".*

**S18. Attachment limits contradict.** P-084 sets "one local limit per file"; the brief and AI_AND_COSTS §9.1 limit local files only by disk space. *Change P-084 to cloud limits only.*

**S19. M0 tests that need later work.** P-035 needs the lesson editor (M2). P-081 needs an imported backup (M2). *Test P-035 on cells and detail in M0 and move the editor half to P-049; use a fixture for P-081.*

**S20. The sidebar is not yet simpler than the references.** DESIGN_PROPOSAL §2. Switcher, search, six planner lines, five Notes lines and three footer lines are 16 fixed rows. At 28–32 px they take about 450–510 px of a 640 px window, which leaves room for four to six subjects, the group the brief puts first. *Fix:* move Templates and Recently deleted into All pages, merge Archive into the switcher that already opens it, keep the account in Settings.

## NOTES

| # | Where | Note |
|---|---|---|
| N1 | Owner summary §4 | Rows A, D, L, N, Q use terms a non-expert cannot weigh ("Yjs + `yrs`", "3M token units", "TEM"). Add one plain sentence each: what it changes for the owner, the alternative, what happens if it waits. The brief asks for default, alternative and deferral; the summary gives mostly the default |
| N2 | Owner summary §1 | "14 supporting specifications": `docs/specs/` holds 13. "41 screens, 22 settings": the public ASSESSMENT groups screens into 8 areas and lists 19 settings rows, so the figures cannot be checked there |
| N3 | PLAN §1 | "Education proposals (10–12, ranked)": there are 12 |
| N4 | UX_PRINCIPLES §2, §3 | "Tue 14 Oct" and "Thu 16 Oct" are not 2026 dates; every other document uses Tue 13 and Thu 15 October |
| N5 | UX_PRINCIPLES §4, DESIGN_PROPOSAL | "Deleting the block asks nothing and keeps the task" agrees with EDITOR §2; say it in the proposal too, with the toast text |
| N6 | DESIGN_PROPOSAL §4 Archived years | Notes "remain editable"; DATA_MODEL §3.1 and §4 call pages archived with their timetable and the archive "read-only by default". State which wins for pages |
| N7 | DESIGN_LANGUAGE §9 | Table border is 1.37:1 (light) and 1.68:1 (dark). Acceptable as decoration; make the border of the active or selected cell at least 3:1 |
| N8 | DESIGN_LANGUAGE §2.1 | `changed` on the page colour is 4.23:1 in light; the "card surfaces only" rule must reach the token table in §9 |
| N9 | DESIGN_LANGUAGE §11, DESIGN_PROPOSAL §2 | Settings is a window in one and a route in the other. On macOS a settings window under the app menu (Cmd+,) is expected |
| N10 | macOS convention | Apple advises against an app-specific appearance switch. The manual override is a locked owner decision; no change |
| N11 | EDITOR §10, PLAN §13 | DOCX decision "before M1 planning" or "before M2": pick one |
| N12 | P-066, P-148 | P-066: day-level changes also stay after a reset. P-148: mobile keeps the newest five copies per kind and lets the user share them |
| N13 | README credits | growth.design, Todoist, iA Writer and Lexical informed the documents and are not credited; the brief asks for every inspiration |
| N14 | DESIGN_LANGUAGE §4.1 | One source path contains the owner's package namespace. Shorten it to the file name. No other personal data, secret or absolute path was found in the tree |
| N15 | `.gitignore` | `.env` and `.env.*` are covered; names such as `production.env` are not. Add `*.env` |
| N16 | `.github/workflows/secrets.yml` | Actions are pinned by tag; pin by commit when the remote exists |
| N17 | Private website text | No run of 11 or more identical words shared with the private website repository; three trivial overlaps with the mobile documents |
| N18 | Education #5 | The confidence mark needs a field in the review log; add it to DATA_MODEL if approved |

**Design judgement.** The identity holds: values match the mobile token file and palettes, computed contrasts are right, estimates are labelled, and the NOW marker stays the single signature element. Font and icon choices have a stated reason. School workflows are central; databases, chat, covers, tabs and galleries are left out with reasons. The weak points are the sidebar length (S20), the keyboard set (B2, S3) and small or scaled windows (S1).

**Capture and Banani safety.** Web screens only; the four must-have states are present; estimates and unknown balances are labelled; allocations add up to 12; nothing runs before approval.

**Education proposals.** Twelve, each with problem, interaction, impact, effort, dependencies and priority. None repeats a required feature; #2 and #11 build on required ones and say so.

**DECISIONS.** L1–L18 match the brief. L3 keeps the brief's CRDT wording and the deviation is shown as an owner decision.

## Re-review

Send the new tree id with a list of the B and S items addressed. B1, B2, B3 and B5 can be checked by reading; B4 needs the new tables.

---

# Re-review of tree `63e6ada026dc750262d98196b0fba5071b7b4f7f`

`git write-tree` returned this id before the re-review. The first verdict above stays as history.

**VERDICT: PASS.** All five blocking findings are resolved. Two new should-fix findings (S21, S22) and one leftover of S10 are small text edits; fix them before the first commit if possible, at the latest before M1.

**Method.** Read the diff between the two trees for every document in this review's scope, plus the changed parts of ARCHITECTURE, DATA_MODEL, PRIVACY, AI_AND_COSTS, SECURITY and RELEASE_TEST_MATRIX; other changed technical files were not re-read here. SHORTCUTS read in full. Parity script run on all 189 rows; corrected and new rows compared with the opened source, except P-188 (path check only). Searched all documents for key assignments. Skills from the first review were applied again, not reloaded.

| Check | Result |
|---|---|
| Parity script | 189 rows, 226 distinct paths, none missing, no line range outside its file; totals in §4.14 correct (163, 5, 3, 16, 2; 66 in M0, 102 in M2) |
| Links and anchors | no dead link, no dead anchor |
| Hygiene | gitleaks: no leaks; no personal name, address or absolute path, including both review files; `production.env` ignored; hook mode 100755 |
| Contrast claim for cancelled cells | recomputed over 48 colours: minimum 6.15:1 light, 4.58:1 dark. Agrees with the text within rounding |

## Findings of the first review

| Finding | State | Evidence |
|---|---|---|
| B1 | RESOLVED | UX_PRINCIPLES §7, §13, §15 and open questions; DESIGN_PROPOSAL §11 question 3 |
| B2 | RESOLVED | two paths in DESIGN_PROPOSAL §4 and EDITOR §2; one table; the walkthrough shortcut no longer collides. Remaining key problems are S21 |
| B3 | RESOLVED | P-032, 061, 066, 087, 115 match the source; P-184–189 cover revision sessions and empty states |
| B4 | RESOLVED | PLAN §3–8: order, provisional paths, concurrency and closing evidence for every milestone; M4 has R1–R6 |
| B5 | RESOLVED | owner summary §7: A and D have lines; every decision links to its document |
| S1 | RESOLVED | one size table, linked elsewhere. New detail in S22 |
| S2 | RESOLVED | "Open notes" resumes and never creates; EDITOR and DATA_MODEL agree |
| S3 | PARTLY | rules and WCAG 2.1.4 added; the table breaks some of its own rules (S21) |
| S4 | RESOLVED | "Busy week" with sizes and drop order |
| S5 | RESOLVED | one tray definition, same in all documents |
| S6 | RESOLVED | DESIGN_LANGUAGE §8 and §8.2 |
| S7 | RESOLVED | SECURITY §9 flow table with templates; password optional |
| S8 | RESOLVED | RELEASE_TEST_MATRIX §6, EDITOR §2.2; unknowns labelled |
| S9 | RESOLVED | cumulative calls; one search each for items 1–4; Pixlpin unknown stated |
| S10 | PARTLY | prompts fixed, but the G1 prompt still asks for "footer Archive and Settings", which the new sidebar no longer has. *Change to "footer Settings"* |
| S11–S19 | RESOLVED | PLAN §12, §13, N10; SKILLS §2; owner summary §1, §6; hook mode; PROJECT_STATE; scout-haiku; P-035, P-081, P-084 |
| S20 | RESOLVED | ten fixed rows |
| N1–N9, N11–N16, N18 | RESOLVED | N10 and N17 needed no change |

Correction to N12: it was incomplete. Mobile also keeps any copy younger than 30 days (`BackupFolder.minimumAge` in `Packages/TimetableUI/Sources/TimetableUI/State/BackupSupport.swift`). P-148 is right.

## New findings (should fix)

**S21. SHORTCUTS breaks its own rules in a few rows.**

| Row | Problem | Fix |
|---|---|---|
| Heading 3 on macOS, Cmd+Shift+3 | system screenshot shortcut (rule 4); the app will not receive it. Cmd+Shift+4 and 5 are also taken, so the family cannot grow | on macOS use Option+Cmd+1, 2, 3 and 0 (rule 2 forbids only Control+Option) |
| Paragraph on Windows, Ctrl+Shift+0 | Windows can reserve Ctrl+Shift+digit, Ctrl+Shift+0 in particular, for switching input languages when several are installed, which is common for Slovak users. §5 warns only about Alt+Shift | choose another key for Paragraph; add Ctrl+Shift to the §5 warning |
| Zoom in, Ctrl+= | on a German layout `=` is Shift+0, so Ctrl+= is the same physical press as Ctrl+Shift+0, Paragraph (rule 9) | also accept Ctrl with the `+` key and the number pad; moving Paragraph removes the clash |
| Shift+F10 | means context menu (§2), block menu (§4) and table menu (EDITOR §3) with the caret in one place (rule 9) | one menu that contains the block and table commands |
| Block menu and context menu on macOS | "Control+click" is not a keyboard path, and the system shortcut is not named. Moving a block has no confirmed keyboard path there (WCAG 2.1.1, 2.5.7) | assign an explicit key, or name the palette commands "Move block up" and "Move block down" |
| Global quick add, Ctrl/Cmd+Shift+Space | takes Word's non-breaking space and a common password-manager key while Tabula runs | acceptable because it is configurable and opt-in; say "off until enabled" in the row, as SECURITY does |
| Missing rows | flashcard preview keys `A`, `E`, `R` are assigned only in FLASHCARDS §3; Enter on a free cell (P-048), print and saving a form have no row | add them |

The first two rows rest on documented system behaviour, not on a test here; the M1 layout check stays necessary.

**S22. The list fallback of the timetable has two rules, and scrolling has two.**
- DESIGN_PROPOSAL §3 and P-024: list below 600 px, "at 600 px the list is not used". DESIGN_PROPOSAL "Busy week": also "at 200 % zoom, or when the student prefers it". A 1366 px window at 200 % is 683 px wide, so the rules give different results.
- DESIGN_PROPOSAL §3 says no sideways scrolling "in those cases" and names 683 px, but the row for 600–859 lets periods scroll sideways. DESIGN_LANGUAGE §7 still says "no horizontal scroll while the grid layout is used".
- *Fix:* one rule: list below 600 px **or** when fewer than a stated number of period columns fit (mobile uses three) **or** by choice. State that the grid is a data table, which WCAG 1.4.10 exempts from reflow, and correct P-024 and DESIGN_LANGUAGE §7.

## New notes

| # | Where | Note |
|---|---|---|
| N19 | DESIGN_LANGUAGE §7 and DESIGN_PROPOSAL §4 | double-click on a lesson is "edit" in one and "open notes" in the other (missed in the first review). Keep "open notes" |
| N20 | UX_PRINCIPLES §7, DESIGN_PROPOSAL §4, EDITOR §2.1 | focus mode "hides the toolbar" or "fades" it; EDITOR says "one key" although it is now a combination |
| N21 | UX_PRINCIPLES §3 | `/homework worksheet 3 …`: say how the slash menu behaves when text follows the command |
| N22 | SHORTCUTS §4 | Clear formatting is described as Word's "Normal". Word's command also resets the paragraph style; EDITOR says ours never changes the block type |
| N23 | P-126, PLAN R4 | About is M2 in the matrix and M4 in the plan. Say "basic page M2, build commit and full notices M4" |
| N24 | EDITOR §2.2, RELEASE_TEST_MATRIX §6 | Slovak spellcheck test is M0 in one and M1 in the other |
| N25 | UX_PRINCIPLES §16 | "after the first star; The sidebar": punctuation |

## Completeness, updated

| Item | Before | Now |
|---|---|---|
| RTL readiness, spellcheck | MISSING | COVERED |
| P0: hook, parity assessment, continuity records | PARTIAL | COVERED |
| Agent readiness | PARTIAL | PARTIAL: context limits still given for the lead only, no effect on the owner's decisions |
| Plan fields per milestone, M4 | PARTIAL | COVERED |
| Skills, capture plan, release matrix, approval checklist | PARTIAL | COVERED |
| Banani plan | PARTIAL | COVERED, one stale phrase (S10) |
| Navigation and design proposal, busy week, tray, component states | PARTIAL | COVERED |
| Minimum size | PARTIAL | COVERED, rule to align (S22) |
| Shortcuts | PARTIAL | PARTIAL (S21) |
| Account flows | PARTIAL | COVERED |

Nothing in the package starts work, spends or installs before approval. The CRDT engine is now marked as needing its own answer.

---

# Final check of tree `a36308feafb31ddae4a5ec723b481fcfa9644317`

Scope: only the difference from tree `63e6ada…` in `docs/`, without the review files. `git write-tree` returned the id. No dead link, no dead anchor; the parity matrix still has 189 rows with valid paths. The sync items KI-1 to KI-5 were read for clarity only; their substance belongs to the technical reviewer.

**VERDICT: PASS** for this batch. Nothing blocking. Three one-line leftovers are listed below.

| Item | State | Evidence |
|---|---|---|
| S21 | RESOLVED | Every row of the S21 table is fixed. No two commands share a key in the same context, and no row breaks rules 1–10. The Ctrl+Shift risk on Windows is stated and has a fallback (rule 10). Real keyboards remain untested (KI-6, M1) |
| S22 | NOT FULLY RESOLVED | One rule in DESIGN_PROPOSAL §3 and §4, DESIGN_LANGUAGE §7 and P-024. UX_PRINCIPLES §18 still says "Zoom to 200 % with reflow (grid falls back to a list)" (F1) |
| S10 | RESOLVED | G1 prompt: "footer Settings" |
| N19 | RESOLVED | double-click or Enter opens the notes in both documents |
| N20 | RESOLVED | the toolbar fades and stays reachable, in all three documents |
| N21 | RESOLVED | text after `/homework` is the title |
| N22 | RESOLVED | "Normal text" and "Clear formatting" are separate commands; EDITOR agrees |
| N23 | RESOLVED | P-126 and PLAN R4: basic page M2, complete in M4 |
| N24 | RESOLVED | M1 in EDITOR, RELEASE_TEST_MATRIX and KNOWN_ISSUES |
| N25 | RESOLVED | punctuation |

## Leftovers (notes, one line each)

| # | Where | Problem | Fix |
|---|---|---|---|
| F1 | UX_PRINCIPLES §18 | old zoom rule for the grid | "(the grid follows the one rule in DESIGN_PROPOSAL §3)" |
| F2 | DESIGN_PROPOSAL §3, "Why the minimum is this low" | "reflows into one column in those cases" includes 911 px and 683 px, but one column starts below 600 | "reflows without sideways scrolling, into one column below 600" |
| F3 | DESIGN_PROPOSAL §4 Timetable | the student may choose the list "in the view switch", but the views named there are Grid, Week, Day and Tiles | add List to that line |

These do not need another review round.
