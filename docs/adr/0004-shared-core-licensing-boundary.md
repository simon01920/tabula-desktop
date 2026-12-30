# ADR-0004: Shared-core licensing boundary

Status: accepted by the owner 2026-12-30 (P1 approval). **Engineering decision, not legal advice.** Related: [0002](0002-sync-and-conflicts.md), [../DECISIONS.md](../DECISIONS.md) (L5–L8), [../PROVENANCE.md](../PROVENANCE.md).

## Context

- Locked: desktop app AGPL-3.0; `tabula-core` original and MIT OR Apache-2.0; no AGPL code in core or any crate that iOS will use; original backend code may stay closed, with the boundary defined before backend files enter the public tree.
- The core will later be linked into the iOS app, which is distributed under store terms. One copied AGPL function would make that impossible to do cleanly.
- The rules of the core exist already: a Swift implementation and a Kotlin port in the owner's mobile project (CONFIRMED: `Packages/TimetableCore`, `android/core`).
- Reference projects under `reference/` include AGPL and commercially licensed code.

## Decision 1: crates

| Crate or folder | Licence | Contains | May depend on |
|---|---|---|---|
| `crates/tabula-core` | **MIT OR Apache-2.0** | records and codec, HLC, stamper, merge, clean-ups, resolver, reminder planner, study planner, spaced repetition, `.tabulabackup`, share codes, ICS, **sync wire types**, note-operation envelope (opaque bytes) | permissive crates only; **no workspace crate** |
| `crates/tabula-page` | **MIT OR Apache-2.0** | allow-list parser and rebuilder for AI-written pages; original work | permissive crates only; **no workspace crate** |
| `crates/tabula-notes` | AGPL-3.0 | CRDT use, snapshots, text extraction, Markdown | core |
| `crates/tabula-store` | AGPL-3.0 | SQLite, migrations, search, backups | core |
| `crates/tabula-sync` | AGPL-3.0 | HTTP client, queue, attachments | core, store |
| `crates/tabula-speech` | AGPL-3.0-only | read-aloud ([../specs/READ_ALOUD.md](../specs/READ_ALOUD.md)). Two engines: `libpiper` with eSpeak NG (GPL-3.0-or-later) and `sherpa-onnx` (Apache-2.0). The rules that turn numbers into words are original code in `tabula-core` | core |
| `apps/desktop` | AGPL-3.0 | Tauri shell, Svelte UI, editor | all |

Responsibilities in detail: [../ARCHITECTURE.md](../ARCHITECTURE.md). Dependencies point in one direction, towards the core. The core does no input or output and reads no clock, time zone, locale or random source; they are passed in. That matches the mobile core and keeps it usable on iOS.

**`tabula-page` follows every rule for `tabula-core` in this ADR** (originality, provenance, contributions, checks). It is permissive so that the very same check can be compiled into the closed server functions and into the AGPL app.

**`tabula-speech` is a one-way street.** Any GPL-licensed component of read-aloud may live **only** in `tabula-speech`; GPL-3.0 code is compatible with the AGPL app. Neither such a component, the speech runtime nor `tabula-speech` may ever become a dependency of `tabula-core`, `tabula-page` or any iOS-bound crate. Voice model files are data with their own licences, recorded per voice in `docs/PROVENANCE.md` when added. The use restrictions of the Supertonic model apply **only to that downloaded model**: they stand in a separate text shown with the voice pack, never in the terms of the program, because GPL-3.0 and AGPL-3.0 (section 10) forbid further restrictions on the code (READ_ALOUD §3.4, §8; for the professional review).

Each crate has its own `license` field and licence files. Every source file in `tabula-core` and `tabula-page` starts with `SPDX-License-Identifier: MIT OR Apache-2.0`.

## Decision 2: what "original" means

1. `tabula-core` is **written again in Rust** from the owner's specifications, fixtures and observed behaviour of the owner's own Swift core. The design belongs to the owner, so reading the Swift source to settle a question is allowed. Mechanical translation of files is avoided, and no mobile source text is committed here.
2. No code, tests, comments or data files from `reference/` or any other project, whatever their licence, are copied into the core. A permissive library is used as a **dependency**, never pasted.
3. Whoever writes core code does not have AGPL sources open for the same task. An algorithm learned from a reference project is written down as a specification first, and someone else implements it from that text.
4. Golden files are test data. Before one is committed: owner approval, confirmed synthetic, origin recorded.
5. `docs/PROVENANCE.md` has one entry per core module: specification used, fixtures used, author or agent, date, "no third-party code" confirmed by the reviewer.
6. Outside contributions to the core are accepted only under MIT OR Apache-2.0 with a Developer Certificate of Origin sign-off. AGPL contributions elsewhere in the repository can never be moved into the core without the author's consent.

To confirm by the owner: nobody else holds rights in the Swift core. Its history shows several author names; whether they are all the owner was not checked.

## Decision 3: automatic checks (from the first scaffold)

| Check | Fails when |
|---|---|
| `cargo deny` on the manifests of `tabula-core` and `tabula-page`, each alone, with the same strict config, all targets and features | a licence is outside: MIT, Apache-2.0 (also WITH LLVM-exception), BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD, BSL-1.0, CC0-1.0, Unlicense, Unicode-3.0. MPL, LGPL, GPL, AGPL and unclear licences are not on the list; no exceptions for these two crates. `tabula-speech`, `sherpa-onnx`, `sherpa-onnx-sys`, `libpiper`, eSpeak NG and any wrapper crate for them are also banned **by name** (for the core in `deny-core.toml`, checked by `scripts/gates.sh`; a name list is never complete, so every new dependency of the core is also reviewed): a wrapper crate can declare a permissive licence and still link GPL code |
| `cargo deny` for the workspace | a licence is not compatible with AGPL-3.0 distribution, a source is not crates.io, or an advisory applies |
| `cargo metadata` check | `tabula-core` or `tabula-page` depends on a workspace member, a git source or a path outside its folder |
| Path rule | any manifest, import, build script or symlink points into `reference/`, `design-refs/`, `.work/` or a sibling repository; any of these folders is tracked by git |
| File headers | a file of the two permissive crates lacks the SPDX line |
| Build | core does not build alone (`-p tabula-core`) or for `aarch64-apple-ios` (compile check on the macOS runner) |
| Provenance | a pull request adds a core module without a `PROVENANCE.md` entry (reviewer checks the content) |

cargo-deny can check a single workspace member through its manifest path (CONFIRMED in its source, 2026-12-29). These checks find dependencies and paths, **not copied text**. That part rests on rules 2 and 3 and on review.

## Decision 4: public and private backend

| Part | Recommended: open contract | Alternative: closed backend |
|---|---|---|
| Sync tables, RLS and Storage policies, sync functions (SQL) | **public**, AGPL-3.0 | private; public repository has the contract and a small local stand-in |
| Wire types, examples, fixtures | public, MIT OR Apache-2.0 (in core) | same |
| Account deletion function | public | private |
| Entitlement, Stripe, store verification, AI proxy (Edge Functions) | **private repository**; the public one has request and response types and a fake for tests | private |
| Prompts, model choice, rate limits, abuse thresholds, project configuration | private | private |
| Secrets | nowhere; Edge Function secrets only | same |

**Recommendation: open contract.** RLS must be safe when everyone can read it; publishing it allows review, real contract tests in public CI and running one's own sync server. Only the parts where knowledge helps abuse or competition stay closed.
**Strongest alternative:** everything closed. Less to maintain in public and policy mistakes are less visible, but public CI tests a stand-in instead of the real policies, and the stand-in drifts.

Rules for both: the private code is original and separate, communicates only over the network and contains no AGPL code from others. An outside contribution to a public SQL file is under AGPL and must not be copied into the private part. The boundary is a repository boundary, not a folder with an ignore rule.

## Consequences

- iOS can use the core without licence questions about our own code.
- Some duplication: a helper needed on both sides lives in the core or exists twice.
- `tabula-notes` is AGPL, so mobile cannot use it as it is. The owner can relicense own code later, but not code contributed by others under AGPL (choice LC-2).
- Permissive code can be copied by anyone, including competitors. That is the price of reuse.

## Validation plan

M0: add a deliberately wrong dependency (AGPL crate, the speech runtime, git source, workspace crate, path into `reference/`) one at a time and show that CI fails for each. Build the core for iOS in CI. M3: scan the public tree for the private file names before the backend work is merged.

## Owner choices

| # | Choice | Recommended | Strongest alternative | If deferred | Decide by |
|---|---|---|---|---|---|
| LC-1 | Public or closed backend code | open contract, closed billing and AI | everything closed | no backend file may enter the public tree | before the first migration file (M3 start) |
| LC-2 | Licence of `tabula-notes` | AGPL-3.0; move to MIT OR Apache-2.0 when mobile notes are planned | permissive from day one, without borrowed code | after the first outside contribution a change needs that person's consent | before accepting outside contributions |
| LC-3 | Contributions | Developer Certificate of Origin, same licence as the file | contributor agreement that allows relicensing | contributions wait | before the repository invites contributions |
