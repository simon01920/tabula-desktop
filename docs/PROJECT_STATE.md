# Project state (handoff)

Read this, `CLAUDE.md` and [DECISIONS.md](DECISIONS.md) at the start of every session, then reconcile with `git status` and branches before assigning any writer.

## Now

| Field | Value |
|---|---|
| Date | 2026-12-30 |
| Stage | **The planner interface is being built** on the branch `feature/shell`, in the approved look ([DESIGN_SYSTEM.md](DESIGN_SYSTEM.md)). M0 is built, reviewed and published but **not formally closed**: the editor spike has not run on macOS, and one real sleep and wake is untested ([reports/M0.md](reports/M0.md)). M1 notes are not started |
| Revision | see `git log -1`. Commits use a GitHub no-reply address so that no personal email enters a public history |
| Remote | `github.com/simon01920/tabula-desktop`, public, pushed 2026-12-30 after one rewrite of the local history (old hashes: [reviews/README.md](reviews/README.md)). Branches: `main`; `feature/shell`, ahead of it with the interface and the editing commands; `feature/edit-commands-2` and `feature/launch`, both started from it and in progress. Only the lead commits and pushes |
| Next safe action | Finish and review Timetable, Tasks and Subject; then Exams and Absences, as drawn; finish, review and merge the second batch of editing commands and the start-up work; then merge `feature/shell` into `main`. After that: notes (M1), or the two owed M0 checks when a Mac runner and the owner's PC are free. Every change: implementer → independent QA → lead → commit → push → CI |

## Approvals

| Item | State |
|---|---|
| P1 package, at every recommended default | **approved by the owner 2026-12-30** |
| CRDT engine | **Yjs format, approved explicitly 2026-12-30**; the M0 spike and its stop rule still apply |
| Design references and Banani | references pulled from every connected service to its free limit; **Banani unused** by the owner's decision, 2026-12-30 |
| Public remote name | `tabula-desktop`, 2026-12-30 |
| Owner decisions after P1 (quiz and AI study tools, model tiers, age confirmation for Google models, Ultra-only pages, audio and infographics) | recorded in [DECISIONS.md](DECISIONS.md); the specifications they change are being revised and reviewed |
| Visual direction | **approved by the owner 2026-12-30** from the concept screens; written down in [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) |
| Lesson countdown | **the sidebar foot row**, 2026-12-30 |
| Exams and Absences | **approved as drawn**, 2026-12-30 |
| Inter font | **bundled with the app**, 2026-12-30 |
| Logo and start-up | **the Tabula mark as icon everywhere, and the mobile launch animation at start**, 2026-12-30 |

**Still needed from the owner:** the open choices of [DESIGN_PROPOSAL §11](DESIGN_PROPOSAL.md#11-open-choices-for-the-owner), of which 9 to 12 decide how much of Exams and Absences can work; one real sleep and wake of the PC with the app running (closes an M0 criterion); a professional's answer on the legal, tax and age questions before M3.

## Work in flight (update at every handoff)

| Workstream | Owner paths | State |
|---|---|---|
| Timetable, Tasks, Subject; undo and redo in the interface | `apps/desktop/src/lib/{views,ui}`, `src/routes` | in progress on `feature/shell` |
| Exams and Absences, as drawn | the same | next, after the row above |
| Second batch of editing commands | `apps/desktop/src-tauri/src/commands`, in its own worktree (`feature/edit-commands-2`) | in progress |
| Automatic updates (pulled forward from M4) | `docs/specs/UPDATES.md`; then `src-tauri/src/updater.rs`, `tools/update-server`, `src/lib/updates`, release workflows | **specified, reviewed (pass with conditions) and corrected; drawn, owner's approval pending; not built.** Order: UPDATES §10 |
| Logo and animated start-up | mark, icons and launch code, in its own worktree (`feature/launch`) | in progress |
| **Not started** | — | notes (M1); onboarding and sign-in; sync with the owner's Supabase project (the project exists; nothing is connected); flashcards (P6); import and export (P8) |

**Data the drawn Exams and Absences screens lack:** the full table is [DESIGN_SYSTEM §8.25](DESIGN_SYSTEM.md#825-what-data-the-exams-and-absences-screens-have). No data at all: excused or not, lessons held and so every percentage, a page per topic, a grade scale. Specified but not built: topic ticks, catch-up pages, linked pages, flashcards. Until then those parts are left out or disabled with a reason. The owner's choices are [DESIGN_PROPOSAL §11](DESIGN_PROPOSAL.md#11-open-choices-for-the-owner), 9 to 12.

Rule while several agents share the working tree: one writer per path, no workspace-wide formatting, nobody but the lead commits.

## Done

- P0 and P1: assessment, design documents, architecture, five ADRs, plan and specifications; two independent reviews (reject, fixes, pass).
- Track S1: Rust 1.101 with the Windows ARM64 target, pnpm 12.31; Swift 6.4 verified inside WSL; MSVC 2022 and WebView2 present.
- Mobile conformance fixtures copied in as test input, protected from line-ending conversion.
- M0 (2026-12-30): `tabula-core`, `tabula-store`, `tabula-notes` (no outside input yet), nine read-only commands, native tray, read-only screens in English and Slovak, the editor spike, comparison tools against the mobile Swift core, first performance figures. Sixteen review files in [reviews/](reviews/); eleven rejections, all resolved.
- Since M0, each reviewed: editing in the core and the store with undo; **30 editing commands** behind one guarded write path, merged into `feature/shell`; reminder delivery on Windows; the interface texts in thirteen languages; text expansion for read-aloud in Slovak, Czech and English; the speech spike, with its leak fix green on Windows x64, Windows ARM64 and macOS.
- Interface on `feature/shell`, reviewed: the shell (own title bar on Windows 11, sidebar, inspector, light, dark and solid), Today, the lesson countdown at the foot of the sidebar, zoom, and the bundled Inter font. Known limitation: resting on the maximise button does not open the snap menu.
- Lead decisions of M0: outside note edits go through a helper process with limits set by the operating system (ADR-0003, KI-23); a lesson link counts only on the due date (parity row P-037); note edits record what their writer had seen and use the device UUID.

## Last verified gates

| Gate | Result |
|---|---|
| Secret scan (`gitleaks`) on every commit | no leaks; the hook blocks a commit when the scanner is missing |
| Relative links in the documents | checked with a script at each review |
| Build, format, Clippy, lint, tests, licences | `bash scripts/gates.sh` on the whole repository: passed for M0 on 2026-12-30; test counts since then are in the reviews |
| CI | green on 2026-12-30 for the newest commit of `feature/shell` and of `main`: Rust on Windows x64, Windows ARM64 and macOS, and the interface with the licence check |
| Comparison with the mobile Swift core | `tools/core-compare`: 900 databases, 0 differences. It never runs automatically: run it before changing schedule, task or reminder logic |

## Blockers and gaps

| Item | Blocks | Needs |
|---|---|---|
| No Mac; Windows-on-ARM device unknown | hands-on verification of two of three targets | owner decision; CI runners cover builds and tests only |
| Legal and tax questions (seller identity, trade licence, VAT), and the open choice about non-Google AI for accounts without the 18+ confirmation | M3 texts and launch | professional advice; owner decision |
| Open issues in KNOWN_ISSUES (up to KI-33) | see deadlines; KI-24 and KI-27 before reminders reach students; KI-32 before sync writes records; KI-7 to KI-10 and KI-23 before the notes crate takes outside input; KI-22 before any export or sharing | [KNOWN_ISSUES.md](KNOWN_ISSUES.md) |
| M0 criteria 4 and 5 | the formal end of M0 | one real sleep and wake; a run of the editor spike's tests on a macOS runner |
| Updater keys (made by the owner), product name and app identifier, choices UP-1 to UP-7 | the first release; UP-4 and UP-7 the update interface | owner, [UPDATES §9](specs/UPDATES.md#9-for-the-owner) |
| Licence notices in the installed app | the first installer | [RELEASE_TEST_MATRIX §8](specs/RELEASE_TEST_MATRIX.md#8-distribution) |
| Long notes (decision D) | the M1 editor | the owner chooses between pages and a block limit; the 10,000-block typing target is missed |

## Agent readiness (tested)

| Role | Configured | Tested access | Notes |
|---|---|---|---|
| Fable (lead) | `claude-fable-5-2` | yes | context window set to 1M tokens by the owner |
| Haiku scout | `haiku` | yes, self-reported `claude-haiku-5-5` | |
| Sonnet implementer | `sonnet` | yes, self-reported `claude-sonnet-5-6` | |
| Opus implementer and QA | `opus` | yes, self-reported `claude-opus-5-6` | |

- Concurrency: 10 background subagents ran at once without failures.
- The project agent files in `.claude/agents/` are followed by general agents that are told to read them; they have not been invoked by name, because this session was started in the mobile repository. A session started in this repository can use them directly.
- Project skills are text files under `.claude/skills/`; agents read them as documents.

## Usage

P0 and P1 used about 6.3 M subagent tokens (Haiku 0.06, Sonnet 2.9, Opus implementer 2.2, Opus QA 1.1) plus the lead's context. Calibration used in [PLAN.md](PLAN.md) §12: roughly 2.5 M subagent tokens per weekly percentage point and about 29 M per 5-hour window. Paid extra usage is off. M0 actuals are reported in the M0 milestone report.

M0: the weekly plan limit stood at 22 % at the end of M0 (14 % at 01:20 UTC the same day); per-tier figures and their limits are in [reports/M0.md](reports/M0.md).

Design services: the free allowances of nicelydone (30 credits) and Pixlpin are used up; Banani 0 of 12, not to be used; nothing was bought. Supabase: the owner's project is on a Pro plan, free for three months; not connected yet.

## Records

`CLAUDE.md` constraints · [DECISIONS.md](DECISIONS.md) · [ROADMAP.md](ROADMAP.md) · [KNOWN_ISSUES.md](KNOWN_ISSUES.md) · [TECHNICAL_DEBT.md](TECHNICAL_DEBT.md) · [DEVELOPMENT.md](DEVELOPMENT.md) · [TESTING.md](TESTING.md) · [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) · reviews in [reviews/](reviews/) · private working notes in ignored `.work/research/`.
