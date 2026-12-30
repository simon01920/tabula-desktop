# Skills inventory and proposals

Checked 2026-12-29. Project skills in `.claude/skills/` installed 2026-12-30 (owner approval).
Roles: **F** Fable (lead), **Sc** scout-haiku, **S** implementer-sonnet, **O** implementer-opus, **Q** qa-opus.

## 1. Installed (existing)

Rows have status **installed (existing)** unless stated otherwise. "Session plugin" means it is offered to the session but is not listed in `installed_plugins.json`; confirm that subagents can load it.

| Name | Source | Purpose | Agents |
|---|---|---|---|
| frontend-design | user skill; official plugin | Distinctive visual design | F, S, Q |
| frontend-ui-engineering | user skill | Accessible, production UI | S, O |
| taste-skill | user skill | Anti-generic art direction (aimed at web pages, less at app UI) | S, Q |
| web-design-guidelines | user skill | UI code review | Q |
| apple-design | user skill | HIG review, covers Tauri/macOS | Q, F |
| accessibility | user skill | Accessibility rules | S, Q |
| ui-ux-pro-max | plugin ui-ux-pro-max | UI/UX reference, incl. Svelte | S, Q |
| impeccable | session plugin | UI build and finish review | F, Q |
| emil (animation set) | session plugin | Motion, gestures, layout shift | S, Q |
| design (critique, a11y, UX copy) | synced plugin | Design review | F, Q |
| figma | figma plugin | Figma-to-code; only if Figma is used | S |
| spec-driven-development, planning-and-task-breakdown | user skills | Specs and task slicing | F |
| incremental-implementation | user skill | Thin slices | S, O |
| test-driven-development | user skill | Red-green-refactor | S, O |
| source-driven-development | user skill | Verify against official docs | S, O |
| api-and-interface-design | user skill | Module and API contracts | F, O |
| security-and-hardening | user skill | Auth, input, integrations | O, Q |
| debugging-and-error-recovery | user skill | Root-cause debugging | S, O |
| performance-optimization | user skill | Performance budgets | O, Q |
| code-review-and-quality, code-simplification | user skills | Review and simplification | Q, F |
| documentation-and-adrs | user skill | ADRs, docs | F, S, O |
| ci-cd-and-automation, git-workflow-and-versioning | user skills | CI, commits | F, S |
| observability-and-instrumentation, shipping-and-launch, deprecation-and-migration | user skills | Release and migrations (later milestones) | F, O |
| doubt-driven-development, constraint-driven-development, verification-loop | user skills | Adversarial check, quality bar, gates | F, Q |
| context-engineering | user skill | Context setup | F |
| playwright-cli | user skill | Browser automation | S, Q |
| browser-testing-with-devtools; chrome-devtools-mcp | user skill; session plugin | DOM, console, performance in browser | S, Q |
| ponytail | user skill and plugin | Smallest correct change | S, O |
| haiku-helper | user skill | Delegate mechanical work | F |
| claude-api | built-in | Claude API reference, if Claude is the AI provider | F, O |
| Context7 | MCP server | Current library docs | S, O |
| spaced-practice-scheduler, individual-spacing-algorithm-explainer | user skills | Spacing design input for ADR-0005 | F, O |
| retrieval-practice-generator, interleaving-unit-planner, study-strategy-selector | user skills | Flashcard and review features | F |
| cognitive-load-analyser, metacognitive-prompt-library | user skills | Onboarding load, study prompts | F |
| tiptap | https://github.com/ueberdosis/tiptap `.agents/skills/tiptap` (moved from `skills/tiptap`); MIT | Editor and extension APIs. **installed 2026-12-30, project scope, commit f988c605362293abf96961a290852a95de79ad61** | S, O, Q |
| svelte-core-bestpractices | https://github.com/sveltejs/ai-tools `tools/skills/svelte-core-bestpractices`; MIT | Modern Svelte 5 code. **installed 2026-12-30, project scope, commit 0b1b4fca5d3000b15ca0c05ae6528b419f3f108b** | S, O, Q |

Both are copied text with the upstream licence beside them; no updates happen by themselves. The Tiptap skill's Tiptap Cloud advice does not override `docs/DECISIONS.md`. If it asks for a source clone, use a path under git-ignored `.work/`, not `.reference/`.

The education skills are teaching aids, not algorithm specifications.

Agent definitions include the `Skill` tool for implementers and QA, and the Context7 documentation tools for implementers (not for QA or the scout). Verify that both actually load in a subagent before relying on them.

## 2. Proposed additions

Status per row. Scope: **project** (not user), pinned to a version or commit.

| Name | Source URL | Publisher / licence | Permissions | Purpose | Agents | Status |
|---|---|---|---|---|---|---|
| Svelte plugin (MCP, skills, sub-agents) | https://github.com/sveltejs/ai-tools ; https://svelte.dev/docs/ai/plugin | Svelte team / MIT | Network to the remote MCP server if used; code snippets may be sent for analysis. Plugin self-updates | Correct Svelte 5 code and autofix | S, O, Q | not installed (only the best-practices skill text, see §1) |
| Supabase skills (`supabase`, `postgres-best-practices`) | https://github.com/supabase/agent-skills | Supabase / MIT | Skill text only | RLS, Auth, Edge Functions, Postgres | O, Q | approved, install at M3 |
| Supabase MCP (optional, M3 only) | https://github.com/supabase/mcp | Supabase / Apache-2.0 | OAuth to the Supabase account. Require `project_ref` and `read_only=true`; development project only, never production | Inspect schema and logs | O | approved (optional), install at M3 |
| Stripe plugin (skills, MCP) | https://github.com/stripe/ai | Stripe / MIT | OAuth to `mcp.stripe.com` or a restricted key; sandbox only, never a live key | Checkout, webhooks, billing (M3) | O, Q | approved, install at M3 |

**Approved, install at M3:** Supabase skills, Stripe plugin, optional Supabase MCP.

**Svelte: not installed from `sveltejs/ai-tools`:** the plugin and MCP server; `svelte-code-writer` (runs unpinned `npx @sveltejs/mcp`, including an autofixer that takes source code); `svelte-mcp-feedback`; the `svelte-file-editor` agent and `AGENTS.md` instructions (both depend on the MCP server). For Svelte 5 documentation use the Context7 tools (implementers have them).

**Supabase MCP condition:** M3 only, scoped to the development project (`project_ref`) with `read_only=true`, never production.

**Not recommended**
- Tauri MCP server and bridge (https://github.com/hypothesi/mcp-server-tauri, MIT): community-maintained, and binds to all interfaces (`0.0.0.0`) by default.
- Third-party Tauri text skills: publisher, licence and quality UNVERIFIED.
- `leonardomso/rust-skills` (MIT verified): individual publisher and content not reviewed. Reconsider only if Rust review proves weak.
- Other Rust skill packs: licence UNVERIFIED.
- Additional UI-taste skills: existing coverage is sufficient.

## 3. Coverage gaps

- **Rust:** no trusted skill. Use `cargo clippy`, tests, Context7 and Opus review.
- **Tauri 2:** no official skill or MCP server found. Use official docs and Context7.
- **CRDT (Loro/yrs), SQLite FTS5, sync conflicts:** no skill; rely on ADRs, docs and property tests.
- **StoreKit 2 / Google Play server verification:** no suitable skill; official docs.
- **Windows 11 desktop conventions:** design skills lean to web and Apple; no Fluent reviewer.
- **Native desktop E2E and screen-reader testing:** browser tools do not cover the packaged app.

## 4. Install rule

No skill, plugin or MCP server is installed without the owner's explicit approval (P1 stop; partial approval covers only what was named). Before each install: confirm the source and publisher, read the licence, read the skill text, hooks and scripts, list required permissions and network access, choose the narrowest scope, pin the version, and record it here. Re-check on update. Never give an MCP server production or live credentials.
