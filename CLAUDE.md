# CLAUDE.md — Tabula Desktop

Local-first desktop school planner + block note editor, sibling of the Tabula mobile apps. Source brief: `Tabula-Desktop-Build-Brief-v4.2.md` in the repository root (local only, git-ignored; authoritative: if a doc disagrees with it, the brief wins).

## Start of every session
Read this file, `docs/PROJECT_STATE.md`, `docs/DECISIONS.md`. Reconcile with `git status`/branches before assigning writers. Pending approvals stay pending until the owner says yes in chat.

## Approval stops (hard)
- **P1 package** — approved by the owner on 2026-12-30 (see `docs/DECISIONS.md`). References were pulled from every connected service to its free limit; Banani stays unused by the owner's decision.
- **Visual checkpoint** — passed: the owner approved the design direction on 2026-12-30. The interface follows `docs/DESIGN_SYSTEM.md` and the approved concept; every interface review judges fidelity side by side. Screens not yet drawn or approved (see DESIGN_SYSTEM §12 and DESIGN_PROPOSAL §11) still go to the owner before they are built.
- Interrupt immediately for money, legal questions, credentials, irreversible actions. Never buy credits or upgrades.

## Locked (do not reopen) — full list in `docs/DECISIONS.md`
Tauri 2 · Svelte 5 · Tiptap/ProseMirror · Rust workspace · SQLite + FTS5 · one CRDT engine (ADR-0001) · Supabase · macOS ARM64, Windows 11 x64 + ARM64 only · AGPL-3.0 app, `tabula-core` original and MIT OR Apache-2.0 (no AGPL code in it, ever) · Free / Pro (mobile IAP only, 5 server generations a month) / Ultra (Stripe, desktop or web only, token-metered) · server is authoritative for entitlements and quota.

## Boundaries
- Read-only: the sibling mobile repository `../school_timetable`, its screenshots checkout, the sibling website repository, and `reference/`.
- Never commit: `.env*` (except `.env.example`), `reference/`, `design-refs/`, `.work/`, third-party captures, personal student data, private mobile/web source text, credentials. Secrets live only in Supabase Edge Function secrets (`docs/SECRETS_MAP.md`).
- Public remote: `github.com/simon01920/tabula-desktop` (named by the owner 2026-12-30). Push only reviewed commits; inspect staged content and ignore rules before every push.
- Use synthetic school data in every example, test, prompt and screenshot.

## How work flows
Implementer → independent `qa-opus` review (report in `docs/reviews/`) → Fable final QC and full gates → small conventional commit. One writer per file. Agents: `.claude/agents/`. Skills: `docs/SKILLS.md`.

## Commands
Toolchain, setup and the commands that exist so far: `docs/DEVELOPMENT.md`. All gates in one run: `bash scripts/gates.sh` (from M0). Secret scan: `gitleaks git --staged` (pre-commit hook in `.githooks/`, CI in `.github/workflows/secrets.yml`).

## Map
Plan `docs/PLAN.md` · architecture `docs/ARCHITECTURE.md` · ADRs `docs/adr/` · assessment/parity `docs/ASSESSMENT.md` · design `docs/DESIGN_LANGUAGE.md`, `docs/UX_PRINCIPLES.md`, `docs/DESIGN_PROPOSAL.md`, `docs/DESIGN_SYSTEM.md` · specs `docs/specs/` · owner summary `docs/P1_OWNER_SUMMARY.md`.
