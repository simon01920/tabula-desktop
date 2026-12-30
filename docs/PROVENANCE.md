# Provenance

Rule: every file that is copied or adapted from another project is listed here **before** it is committed, with its source, exact version, licence and what was changed. "Inspiration" means ideas only: no code, text, assets or pixel-for-pixel layout were taken.

## Borrowed or adapted files

| File in this repo | Source project and path | Version / commit | Licence | Kind (adapted / direct reuse) | Changes | Notice added to |
|---|---|---|---|---|---|---|
| `crates/tabula-core/**` | original Rust code written for this repository; it re-implements behaviour specified by the owner's mobile core (specification, Swift behaviour and generated fixtures); no Swift or Kotlin source copied; per-module notes in the crate README | mobile revision `5cc0ace` as reference | MIT OR Apache-2.0 | original | — | `crates/tabula-core/README.md` |
| test-only dependency `jiff` with its bundled time-zone data (used by `crates/tabula-core` tests so that results do not depend on the computer's zone files) | crates.io | as pinned in `Cargo.lock` | Unlicense OR MIT | dependency, not copied | — | — |
| `crates/tabula-core/src/spoken/**`, `tests/fixtures/spoken/**` | original Rust code, word lists and test lines written for this repository from [specs/READ_ALOUD.md](specs/READ_ALOUD.md); no dictionary, word list or code was copied; the Slovak and Czech forms marked † await a native speaker | — | MIT OR Apache-2.0 (code and lists) | original | — | — |
| `crates/tabula-notes/**` | original Rust code written for this repository on top of the dependency `yrs` (MIT); the test fixtures `*.yjs` and `editor-schema.*` are produced by this repository's own spike editor | — | AGPL-3.0 (repository) | original | — | — |
| `spikes/editor-crdt/**` | original, disposable test code written for this repository; it uses Tiptap, Yjs and `@tiptap/y-tiptap` (all MIT) as dependencies; result files are its own output | — | AGPL-3.0 (repository) | original | — | — |
| `spikes/reminders/**` | original, disposable test code written for this repository; it calls the notification interfaces of Windows through the `windows` crate (MIT OR Apache-2.0) and, in an untested probe, of macOS | — | AGPL-3.0 (repository) | original | — | — |
| `spikes/speech/**` | original, disposable test code written for this repository. Its build fetches, by pinned revision and checked hash, `libpiper` (GPL-3.0-or-later), `sherpa-onnx` (Apache-2.0) and ONNX Runtime (MIT); none of their code is stored here. Voice models are fetched from their publishers and not stored here; sources and licences are listed in `spikes/speech/README.md` and `REPORT.md` | — | AGPL-3.0 (repository) | original | — | — |
| `spikes/speech/espeak-voice-copy.cmake` | original patch script; at build time it changes `DoVoiceChange` in eSpeak NG's `src/libespeak-ng/synthesize.c` (https://github.com/espeak-ng/espeak-ng) and quotes one comment line of it | eSpeak NG commit `212928b394a96e8fd2096616bfd54e17845c48f6` | GPL-3.0-or-later | modification of GPL code, applied at build time; the patched library stays inside the speech spike | changed 2026-12-30: the voice copy is no longer made, which removes a leak of about 1.3 KB per sentence | in the file |
| `tests/fixtures/merge-vectors/*.json` | output of `tools/merge-vectors`, which calls the public API of the mobile core (same owner); base data from `mobile-golden/secondary.database.json` | mobile revision `5cc0ace`, generated 2026-12-30 | owner's own work, published here under this repository's terms; used as test input by the dual-licensed core | generated test data | none | `tests/fixtures/merge-vectors/README.md` |
| `apps/desktop/src/lib/i18n/mobile.json` | interface texts in thirteen languages (en, sk, cs, de, fr, hu, ja, pl, ro, sr, sr-Latn, uk, zh-Hans) copied unchanged from the string catalogue of the Tabula mobile app (same owner; reuse approved by the owner) | mobile repository, `Resources/Localizable.xcstrings` | owner's own work, published here under AGPL-3.0 | copied (texts only) | commit `5cc0ace` | — |
| `apps/desktop/src-tauri/src/reminders/texts.json` | reminder texts copied unchanged from the string catalogue of the Tabula mobile app (same owner; reuse approved by the owner) | mobile repository, `Resources/Localizable.xcstrings` | owner's own work, published here under AGPL-3.0 | copied (texts only) | commit `5cc0ace` | — |
| `tools/core-compare/**` | original glue code that generates random school data and compares the Rust core with the mobile core (same owner), called read-only | — | AGPL-3.0 (repository) | original | — | — |
| `tools/merge-vectors/**` | original glue code; includes the public-domain SplitMix64 generator algorithm | — | AGPL-3.0 (repository) | original | — | — |
| `tests/fixtures/desktop/*` | databases written for this repository in the mobile data format (synthetic school content), and results generated from them by `tools/merge-vectors` calling the mobile core | mobile revision `5cc0ace`, generated 2026-12-30 | owner's own work, published under this repository's terms | original data plus generated test data | none | `tests/fixtures/README.md` |
| `tests/fixtures/mobile-golden/*` (all files, including the `ics/` folder) | Tabula mobile repository (same owner), `android/golden/` | revision `5cc0ace`, copied 2026-12-30 | owner's own work; published here under this repository's terms with the owner's approval | direct reuse, as test input only | none | `tests/fixtures/mobile-golden/README.md` |
| `apps/desktop/src/lib/shell/ResizeHandle.svelte` | AFFiNE, `packages/frontend/component/src/components/resize-panel/resize-panel.tsx` | 0.27.5, commit `216fe12f27018d6eb1b35776bf8a5cb0d03cadb6` | MIT; changes also MPL-2.0 | adapted | React to Svelte 5; pointer capture; separator role and arrow keys; double-click for the default width | file header, `NOTICE` |
| `apps/desktop/src/lib/ui/icons.ts` | Lucide, https://lucide.dev, SVG files of `lucide-static`: `panel-left`, `panel-right`, `chevron-left`, `chevron-right`, `chevron-down`, `search`, `square-pen`, `sun`, `table`, `list-checks`, `graduation-cap`, `user-x`, `files`, `settings-2`, `trash-2`, `clock`, `map-pin`, `user`, `repeat`, `x`, `bell`, `plus`, `minus`, `star`, `file`, `check`, `info`, `clipboard-list`, `ellipsis` | 1.57.0, copied 2026-12-30 | ISC; the icons derived from Feather MIT | direct reuse of the drawings | wrapper removed, renamed by role; `cup`, `maximise`, `restore`, `change` and `warning` in the same file are original | file header, `NOTICE` |
| `.claude/skills/tiptap/*` | https://github.com/ueberdosis/tiptap, `.agents/skills/tiptap` and `LICENSE.md` | commit `f988c605362293abf96961a290852a95de79ad61`, copied 2026-12-30 | MIT | direct reuse of instruction text | none | `NOTICE` |
| `.claude/skills/svelte-core-bestpractices/*` | https://github.com/sveltejs/ai-tools, `tools/skills/svelte-core-bestpractices` and `LICENSE` | commit `0b1b4fca5d3000b15ca0c05ae6528b419f3f108b`, copied 2026-12-30 | MIT | direct reuse of instruction text | none | `NOTICE` |

## Studied references (inspiration only)

| Project | Version read | Licence as verified | Where it was read | Used for |
|---|---|---|---|---|
| AppFlowy | 0.11.4 archive | AGPL-3.0 | local, git-ignored `reference/` | Block model and slash-menu ideas. Never to be copied into `tabula-core` |
| AppFlowy-Collab | repository, 2026-12-29 | AGPL-3.0 | GitHub | Understanding its sync layout; porting rejected (ADR-0001) |
| AFFiNE / BlockSuite | 0.27.5 archive | Mixed: MIT for most client code; a separate enterprise licence for `packages/backend` and `packages/common/native`; MPL-2.0 for the BlockSuite docs. The owner decided on 2026-12-30 that code of AFFiNE and AppFlowy may be reused or adapted where the licence of the exact path allows it ([DECISIONS.md](DECISIONS.md)); each reuse follows [specs/REUSE_MAP.md](specs/REUSE_MAP.md), gets its own row here with the path, revision and licence, and carries its notice. `packages/backend` and `packages/common/native` are never used | local, git-ignored `reference/` | Storage layout and table model ideas |
| ONLYOFFICE DesktopEditors, sdkjs, web-apps | GitHub, 2026-12-29 | AGPL-3.0 with Section 7 additional terms | GitHub | Toolbar grouping and table behaviour ideas |
| LibreOffice core (Writer) | GitHub and help pages, 2026-12-29 | MPL-2.0 | GitHub, help.libreoffice.org | Styles, page layout, print and PDF boundaries |
| Notion | public block reference and Help Center, 2026-12-29 | proprietary | developers.notion.com, notion.com/help | Visible behaviour only. Not reverse engineered |
| Craft | public pages, 2026-12-29 | proprietary | craft.do | Visual reference only |
| Milkdown, Etherpad, HedgeDoc, BlockNote, Lexical | registries, 2026-12-29 | MIT / Apache-2.0 / AGPL-3.0 / MPL-2.0 (some packages GPL-3.0) / MIT | registries, GitHub | Licence triage |
| growth.design case studies | published articles, 2026-12-29 | published content, not software | growth.design | Onboarding, first-use and habit principles (ideas only) |
| Todoist, iA Writer | public documentation, 2026-12-29 | proprietary | their public help pages | Quick-add date recognition and focus-mode ideas (ideas only) |

## The mobile apps (same owner)

`tabula-core` re-implements, in Rust, behaviour specified by the owner's own Tabula mobile apps (data model, merge rules, schedule resolver, reminder planner). It is written from the specifications and checked against fixture files generated by the mobile code. No Swift or Kotlin source is copied. The owner approved reusing the mobile fixture files and the existing translations on 2026-12-30; each reuse is recorded in the table above.

## Design material

Proprietary screenshots and captures are kept only in the git-ignored `design-refs/` folder and are never published. Fonts and icons proposed for the app (Inter, Open Runde, JetBrains Mono under OFL 1.1; Lucide under ISC) will be recorded here with their versions when added.
