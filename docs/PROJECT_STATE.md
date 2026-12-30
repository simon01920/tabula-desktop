# Project state (handoff)

Read this, `CLAUDE.md` and [DECISIONS.md](DECISIONS.md) at the start of every session, then reconcile with `git status` and branches before assigning any writer.

## Now

| Field | Value |
|---|---|
| Date | 2026-12-30 |
| Stage | **M0 built, reviewed and published; M2 back-end work started on the owner's instruction (2026-12-30).** M0 report: [reports/M0.md](reports/M0.md). M1 (notes) is not started. Interface work of M1 and M2 waits for the visual approval |
| Revision | see `git log -1`. Commits use a GitHub no-reply address so that no personal email enters a public history |
| Remote | `github.com/simon01920/tabula-desktop`, public, pushed 2026-12-30 after one rewrite of the local history (old hashes: [reviews/README.md](reviews/README.md)). Only the lead commits and pushes |
| Next safe action | Finish and review the running M2 workstreams (P11 text expansion, P10 speech-engine spike, P4 reminder delivery spike), then the planner editing logic in the core (P1, P2), flashcard logic (P6) and local import and export (P8). No interface work before the visual approval. Every change: implementer → independent QA → lead → commit → push → CI |

## Approvals

| Item | State |
|---|---|
| P1 package, at every recommended default | **approved by the owner 2026-12-30** |
| CRDT engine | **Yjs format, approved explicitly 2026-12-30**; the M0 spike and its stop rule still apply |
| Capture services limited to web screens (Notion web, Craft web) | owner instruction, 2026-12-29 |
| Public remote name | `tabula-desktop`, 2026-12-30 |
| Owner decisions after P1 (quiz and AI study tools, model tiers, age confirmation for Google models, Ultra-only pages, audio and infographics) | recorded in [DECISIONS.md](DECISIONS.md); the specifications they change are being revised and reviewed |
| Visual direction | **approved by the owner 2026-12-30** from the concept screens; written down in [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md). The production interface is built on the branch `feature/shell`. Open: the lesson countdown placement, and the Exams and Absences screens drawn after the approval |

**Still needed from the owner:** the balances of nicelydone, Pixlpin and Banani (captures cannot start without them); running the Banani prompts; a professional's answer on the legal, tax and age questions before M3.

## Work in flight (update at every handoff)

| Workstream | Owner paths | State |
|---|---|---|
| P11 text expansion for read-aloud | `crates/tabula-core/src/spoken`, `tests/fixtures/spoken` | in progress |
| P10 speech-engine spike on three targets | `spikes/speech`, `.github/workflows/speech-spike.yml` | in progress |
| P4 reminder delivery spike | `spikes/reminders` | done and reviewed ([reviews/2026-12-30-p4-reminder-spike.md](reviews/2026-12-30-p4-reminder-spike.md)); the manual tests of its report §8 need the owner at the PC; macOS untested |
| P1 and P2 planner editing logic | `crates/tabula-core/src/mutations`, `tools/core-compare` | in progress |
| Next | P1 and P2 planner editing logic (`crates/tabula-core/src/mutations`), P6 flashcard logic, P8 import and export | wait for P11 to leave the core crate |

Rule while several agents share the working tree: one writer per path, no workspace-wide formatting, nobody but the lead commits.

## Done

- P0 and P1: assessment, design documents, architecture, five ADRs, plan and specifications; two independent reviews (reject, fixes, pass).
- Track S1: Rust 1.101 with the Windows ARM64 target, pnpm 12.31; Swift 6.4 verified inside WSL; MSVC 2022 and WebView2 present.
- Mobile conformance fixtures copied in as test input, protected from line-ending conversion.
- M0 (2026-12-30): `tabula-core`, `tabula-store`, `tabula-notes` (no outside input yet), nine read-only commands, native tray, read-only screens in English and Slovak, the editor spike, comparison tools against the mobile Swift core, first performance figures. Sixteen review files in [reviews/](reviews/); eleven rejections, all resolved.
- Lead decisions of M0: outside note edits go through a helper process with limits set by the operating system (ADR-0003, KI-23); a lesson link counts only on the due date (parity row P-037); note edits record what their writer had seen and use the device UUID.

## Last verified gates

| Gate | Result |
|---|---|
| Secret scan (`gitleaks`) on every commit | no leaks; the hook blocks a commit when the scanner is missing |
| Relative links in the documents | checked with a script at each review |
| Build, format, Clippy, lint, tests, licences | `bash scripts/gates.sh` on the whole repository: passed 2026-12-30 (core 146 tests, store 49, notes 28, app 17, interface 8). CI has never run: no remote yet |
| Comparison with the mobile Swift core | `tools/core-compare`: 900 databases, 0 differences. It never runs automatically: run it before changing schedule, task or reminder logic |

## Blockers and gaps

| Item | Blocks | Needs |
|---|---|---|
| Design references | pulled from every connected service until its free limit; Banani unused by the owner's decision | nothing |
| No Mac; Windows-on-ARM device unknown | hands-on verification of two of three targets | owner decision; CI runners after the first push |
| Legal and tax questions (seller identity, trade licence, VAT), and the open choice about non-Google AI for accounts without the 18+ confirmation | M3 texts and launch | professional advice; owner decision |
| Open issues KI-1 to KI-23 | see deadlines; KI-7 to KI-10 and KI-23 before the notes crate takes outside input; KI-22 before any export or sharing | [KNOWN_ISSUES.md](KNOWN_ISSUES.md) |
| CI on macOS | M0 criteria 5 and 6 | CI is green on Linux, Windows x64 and Windows ARM64. On macOS the store's tests failed intermittently (35 of 200 runs, a lock reported in use); fixed and reviewed ([reviews/2026-12-30-store-lock-macos.md](reviews/2026-12-30-store-lock-macos.md)); proof: 200 runs of the store tests on macOS after the fix, 0 failures. The editor spike's tests have not run on macOS yet |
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

Design credits: nicelydone 0, Pixlpin 0, Banani 0 of 12. External services: none.

## Records

`CLAUDE.md` constraints · [DECISIONS.md](DECISIONS.md) · [ROADMAP.md](ROADMAP.md) · [KNOWN_ISSUES.md](KNOWN_ISSUES.md) · [TECHNICAL_DEBT.md](TECHNICAL_DEBT.md) · [DEVELOPMENT.md](DEVELOPMENT.md) · [TESTING.md](TESTING.md) · [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) · reviews in [reviews/](reviews/) · private working notes in ignored `.work/research/`.
