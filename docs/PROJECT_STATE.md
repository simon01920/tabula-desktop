# Project state (handoff)

Read this, `CLAUDE.md` and [DECISIONS.md](DECISIONS.md) at the start of every session, then reconcile with `git status` and branches before assigning any writer.

## Now

| Field | Value |
|---|---|
| Date | 2026-12-30 |
| Stage | **M0 in progress** (foundation), with Track S (setup and design) beside it |
| Revision | see `git log -1`. Commits use a GitHub no-reply address so that no personal email enters a public history |
| Remote | `github.com/simon01920/tabula-desktop`, public (named by the owner 2026-12-30). Check `git remote -v` to see whether it has been created and pushed yet |
| Next safe action | Continue the M0 workstreams of [PLAN.md](PLAN.md) §4 in dependency order; every change goes implementer → independent QA → lead → commit |

## Approvals

| Item | State |
|---|---|
| P1 package, at every recommended default | **approved by the owner 2026-12-30** |
| CRDT engine | **Yjs format, approved explicitly 2026-12-30**; the M0 spike and its stop rule still apply |
| Capture services limited to web screens (Notion web, Craft web) | owner instruction, 2026-12-29 |
| Public remote name | `tabula-desktop`, 2026-12-30 |
| Owner decisions after P1 (quiz and AI study tools, model tiers, age confirmation for Google models, Ultra-only pages, audio and infographics) | recorded in [DECISIONS.md](DECISIONS.md); the specifications they change are being revised and reviewed |
| Visual direction | **pending** (after captures and Banani concepts). No production shell and no M1 interface work before it |

**Still needed from the owner:** the balances of nicelydone, Pixlpin and Banani (captures cannot start without them); running the Banani prompts; a professional's answer on the legal, tax and age questions before M3.

## Work in flight (update at every handoff)

| Workstream | Owner paths | State |
|---|---|---|
| W0 scaffold, app skeleton, CI | root manifests, `apps/desktop`, `scripts/`, `.github/` | in progress |
| W1 core: model, canonical JSON, clocks, merge, backup | `crates/tabula-core` | in progress |
| W4 fixtures and merge vectors | `tests/fixtures`, `tools/merge-vectors` | delivered, awaiting review |
| W8 editor and CRDT validation spike | `spikes/editor-crdt`, `crates/tabula-notes` | in progress |
| S2 skill installs (Tiptap, Svelte best practices) | `.claude/skills` | reviewed: pass |
| AI study tools proposal | `docs/specs/AI_STUDY_TOOLS.md`, `docs/specs/prompts/` | being revised to the owner's decisions |
| Not started | W2 schedule and reminders core, W3 store, W5–W7 commands, read-only interface, tray, W9 performance | wait for W1 and W0 |

Rule while several agents share the working tree: one writer per path, no workspace-wide formatting, nobody but the lead commits.

## Done

- P0 and P1: assessment, design documents, architecture, five ADRs, plan and specifications; two independent reviews (reject, fixes, pass).
- Track S1: Rust 1.101 with the Windows ARM64 target, pnpm 12.31; Swift 6.4 verified inside WSL; MSVC 2022 and WebView2 present.
- Mobile conformance fixtures copied in as test input, protected from line-ending conversion.

## Last verified gates

| Gate | Result |
|---|---|
| Secret scan (`gitleaks`) on every commit | no leaks; the hook blocks a commit when the scanner is missing |
| Relative links in the documents | checked with a script at each review |
| Build, format, Clippy, lint, tests | arrive with W0 (`scripts/gates.sh`); results are recorded in the M0 report |

## Blockers and gaps

| Item | Blocks | Needs |
|---|---|---|
| Design-service balances unknown | captures, then Banani, then the visual checkpoint | numbers from the owner |
| Banani integration is read-only | concept generation | owner runs the prompts |
| No Mac; Windows-on-ARM device unknown | hands-on verification of two of three targets | owner decision; CI runners after the first push |
| Legal and tax questions (seller identity, trade licence, VAT), and the open choice about non-Google AI for accounts without the 18+ confirmation | M3 texts and launch | professional advice; owner decision |
| Open specification issues KI-1 to KI-6 | see deadlines | [KNOWN_ISSUES.md](KNOWN_ISSUES.md) |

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

Design credits: nicelydone 0, Pixlpin 0, Banani 0 of 12. External services: none.

## Records

`CLAUDE.md` constraints · [DECISIONS.md](DECISIONS.md) · [ROADMAP.md](ROADMAP.md) · [KNOWN_ISSUES.md](KNOWN_ISSUES.md) · [TECHNICAL_DEBT.md](TECHNICAL_DEBT.md) · [DEVELOPMENT.md](DEVELOPMENT.md) · [TESTING.md](TESTING.md) · [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) · reviews in [reviews/](reviews/) · private working notes in ignored `.work/research/`.
