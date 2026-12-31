# Test strategy

Status: M0 scaffold. Only the commands listed under [Commands](#commands) work; the rest of this page is the plan. Related: [DEVELOPMENT.md](DEVELOPMENT.md), [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md), [specs/SECURITY.md](specs/SECURITY.md), [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md), [adr/0001-crdt-engine.md](adr/0001-crdt-engine.md).

## Layers

| Layer | What it proves | Tool (PROPOSED) | From |
|---|---|---|---|
| Unit (Rust core) | timetable rotation, current/next lesson, due dates, DST and midnight, database, migrations, backup/restore, reminder planner, validators | `cargo test` | M0 |
| Property tests (CRDT merge) | random concurrent edits, reordered and repeated delivery, offline replicas and replay from snapshot all converge to the same, schema-valid document; no lost blocks in table merge/split | `proptest` | M0 |
| Frontend unit | editor schema, commands, undo, paste sanitising, formatting and plurals | Vitest | M1 |
| Contract tests (sync) | a **simulated mobile client** and the desktop core exchange the published wire examples: conflicts, tombstones, clock skew, duplicates, older versions, purchase verification cases | test harness against local/staging Supabase | M3 |
| Row-level security | two users **and** an anonymous caller on every table, storage bucket, channel and function; allowed and forbidden cases | SQL or client tests against local Supabase | M3 |
| End-to-end, renderer | flows with mocked commands, accessibility scan, screenshots | Playwright (Chromium, WebKit), axe | M0 |
| End-to-end, real app | launch, create, restart, persist, search, built installer starts | WebdriverIO embedded driver (test builds only) | M0 |
| Performance | targets in the release matrix | benchmarks plus physical measurement | M0 (harness, first probes), M1, M4 |
| Manual | tray, menus, notifications, screen readers, scaling | checklist per milestone | M0 |

A simulated client, provider sandbox and live device are different levels of evidence; label which one was used. A simulated mobile client does not prove real mobile interoperability.

## Fixtures

- **Synthetic only.** One realistic school week (A/B rotation, a cancelled and a moved lesson, homework due next lesson, an exam, an absence, Slovak diacritics) plus seeded generators for large data. Invented people and schools. No real student or teacher data, ever.
- Fixed clock, time zone, locale and random seed; no test depends on "today" or the network.
- **Golden files:** the mobile repository has byte-equal export and backup fixtures (database JSON, `.tabulabackup`, share code, `.ics`, CSV, XLSX, reminder plans, fuzz corpora). Reuse them as **test input and expected output only**; **never copy mobile source code.** Before committing any to this public repository: the owner says yes, contents are confirmed synthetic, and origin is recorded in [PROVENANCE.md](PROVENANCE.md).
- The mobile golden files contain **no merge, clock or stamper vectors**. M0 adds a small generator, kept in this repository under `tools/`, that calls the owner's Swift core read-only to produce merge conformance vectors.
- Golden files change only on purpose, in their own reviewed commit with the reason.

## Commands

```sh
bash scripts/gates.sh            # everything below; stops at the first failure
bash scripts/gates.sh secrets    # gitleaks: history, unstaged, staged and untracked files
bash scripts/gates.sh frontend   # frozen install, ESLint, svelte-check, build
bash scripts/gates.sh rust       # cargo fmt --check, Clippy (-D warnings), cargo test
bash scripts/gates.sh licences   # scripts/check-deps.mjs, cargo-deny (deny.toml, deny-core.toml)
CARGO_SCOPE="-p tabula-desktop" bash scripts/gates.sh rust   # one crate while iterating
```

A missing tool fails the gate. `check-deps.mjs` rejects `@tiptap-pro/*`, anything from `reference/` and npm licences outside its list.

**PLANNED:** `pnpm test` (Vitest), `pnpm test:e2e` (Playwright), `pnpm test:smoke` (real-app WebDriver).

## CI gates

`.github/workflows/update-install.yml` (installed updates, started by hand, not a gate) has not run yet either. `.github/workflows/ci.yml` and `secrets.yml` have not run yet as of the M0 scaffold. Rows marked PLANNED have no job yet.

| Gate | Runners | Blocks merge |
|---|---|---|
| secret scan (`secrets.yml`) | Linux | yes |
| rustfmt, clippy, frontend lint and type check | Linux or Windows | yes |
| unit and property tests | Windows x64, `windows-11-arm`, macOS ARM64 | yes |
| release build and installer (PLANNED; CI compiles debug only) | all three targets | yes |
| renderer end-to-end (PLANNED) | Linux/Windows, macOS for WebKit | yes |
| real-app smoke and installer launch (PLANNED) | all three | before release |
| RLS and contract tests (PLANNED) | local Supabase | yes, from M3 |
| dependency audit (cargo-deny advisories, `pnpm audit` from moderate) and licence check | Linux | yes |

Hosted runners are free for public repositories. Pull-request jobs get no secrets. A skipped or flaky test is listed with its reason; it is not a pass.

**PLANNED** boundary checks of [ADR-0004](adr/0004-shared-core-licensing-boundary.md) decision 3. None exists yet; today only the licence check, the paid-package check and the `reference/` path check in manifests run.

| Check | Milestone |
|---|---|
| no source, build script or symlink points into `reference/` or `design-refs/` (nor `.work/` or a sibling repository) | M0 |
| `tabula-core` imports nothing from other workspace crates, git or outside paths (`cargo metadata`) | M0 |
| core package metadata (licence field and licence files) | M0 |
| `SPDX-License-Identifier` in every core source file | M0 |
| the core builds alone and for `aarch64-apple-ios` (macOS runner) | M0 |

## What counts as evidence

The exact command, the commit, the OS, and the real output (counts of passed, failed, skipped; or the failure text). For manual checks: who, device, OS build, steps, result. "Should work", a successful compile, or green CI for behaviour CI cannot see (tray, notifications, screen readers, macOS feel) is not evidence; record those as **not verified**.

## Review order

Implementer runs the checks → independent reviewer re-runs what matters and writes a report in `docs/reviews/` → final review and full gates → commit.
