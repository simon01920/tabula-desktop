# QA review: README, skill installation, AI study tool facts, approval records

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content). Not legal advice.

| Scope | Verdict |
|---|---|
| A. README, repository description, topics | **REJECT** (2 blocking, both short text fixes) |
| B. Skill installation (S2) | **PASS** (1 should-fix) |
| C. `docs/specs/AI_STUDY_TOOLS.md` | **FACTS CHECKED — full review after revision** |
| D. Approval records, fixtures, root files, hygiene | **PASS** (fix D1–D4 before the first push) |
| **Overall** | **REJECT**, until A1 and A2 are fixed. Scope C still needs its full review |

During this review the owner made further decisions about the AI study tools, and the file will be rewritten. By instruction, its recommendations are not judged here.

## 1. Reviewed revision

Base `1c5bec8`. Scope D: commits `6ba39a2`, `c58822b`, `721affa`, `1c5bec8` compared with `f97e76c`. Committed root files (blob): `.gitattributes` `9866d271`, `Cargo.toml` `797147a3`, `rust-toolchain.toml` `d047d1ea`.

Uncommitted files, identified by `git hash-object`:

| File | Blob |
|---|---|
| `README.md` | `c272f6d30e78b216f8ac4b521f737651cf292499` |
| `NOTICE` | `564d4773ea6259acf96d4123b7291b0f9f160648` |
| `docs/PROVENANCE.md` | `87581f94ffbb8ba35e349879533067c7f4ab2cd0` |
| `docs/SKILLS.md` | `c1aa064dd377137d5cca1e5100808b797cfdc8d5` |
| `docs/specs/AI_STUDY_TOOLS.md` | `2f20ca1d9bae78daf6b8b40396e56b34238b89e3` |
| `.claude/agents/implementer-opus.md` | `a7954f59167d1da1ed96730b24b0dcc8cf56c06c` |
| `.claude/agents/implementer-sonnet.md` | `222ed0a496e56eddcc3dfd18a8877016c7f57f0f` |
| `.claude/agents/qa-opus.md` | `c01f83ec3a25eeea290b34c3dbb3b6688c109538` |
| `.claude/skills/svelte-core-bestpractices/LICENSE` | `5e7bda158fbdedf06fbeddbe701643b2b02da44e` |
| `.claude/skills/svelte-core-bestpractices/SKILL.md` | `dfd99f64e00a06d714dc28d72ba89b68a281b286` |
| `.claude/skills/svelte-core-bestpractices/references/attach.md` | `64c6cd9478666b1692a2ef86f95a58a111bf842c` |
| `.claude/skills/svelte-core-bestpractices/references/await-expressions.md` | `dd7d8c6e7c7cf8959f7b5fbbe84ab9333ec814f5` |
| `.claude/skills/svelte-core-bestpractices/references/bind.md` | `f847cdc2d6859554030d254d2056aa7f6f1be1c7` |
| `.claude/skills/svelte-core-bestpractices/references/each.md` | `283b754f1c759280ddb2cf21907a6f97accfa89d` |
| `.claude/skills/svelte-core-bestpractices/references/hydratable.md` | `acc665eaeb7829f730625996ca95c8e4940e05fc` |
| `.claude/skills/svelte-core-bestpractices/references/inspect.md` | `dfbe3e9c43e781b8835dd8cdb9d14215cdf96606` |
| `.claude/skills/svelte-core-bestpractices/references/render.md` | `f8290e9534618eb8076c40aa951d763fb1df7a49` |
| `.claude/skills/svelte-core-bestpractices/references/snippet.md` | `4cdece32e52e32fa6404a7383b3030b0475d8917` |
| `.claude/skills/svelte-core-bestpractices/references/svelte-reactivity.md` | `7f2cd5a059af608d8da53d61e203234e679f21cf` |
| `.claude/skills/tiptap/LICENSE.md` | `4b28a553b563cc04587a3768c11755512ad42638` |
| `.claude/skills/tiptap/SKILL.md` | `e3ba4baae3691c4d8678b66a4b010802d3434e82` |
| `.claude/skills/tiptap/references/ai.md` | `a0da789174ec8d8f94f034fe48252ca99021a2af` |
| `.claude/skills/tiptap/references/collaboration.md` | `c48fc54c675b490657321386582b86af076855b5` |
| `.claude/skills/tiptap/references/document-features.md` | `7c0fca43c4f36cfee842590ed0ec0c929df0630e` |
| `.claude/skills/tiptap/references/setup.md` | `d5a4aa379f52f3247c656c4b52a37f2962b5b50f` |

Commits added after `1c5bec8` while this review ran (from `5f81573`) and the new folder `docs/specs/prompts/` are not covered.

Other uncommitted paths (`apps/`, `crates/`, `spikes/`, `tools/`, new files under `tests/fixtures/`) belong to other work and were not reviewed.

## 2. Method

- Read every file in the table completely. Read the related specifications in the sections that matter here; searched the build brief for the relevant requirements rather than reading all of it.
- Links: existence check for relative links, HTTP request for external ones, `gh` for the mobile repository and its branch.
- Skills: every installed file compared with the upstream file at the recorded commit.
- Prices and terms: read again at the source on 2026-12-30. Unit and cost tables recomputed with a script.
- Fixtures: blob IDs of all 70 files compared with the mobile repository at `5cc0ace`. `gitleaks git` over the history. Pattern searches of tracked files for e-mail addresses, local paths and private repository names.

## 3. Findings

### BLOCKING

| # | File, section | Problem | Fix |
|---|---|---|---|
| A1 | `README.md`, "The Tabula family", paragraph under the table | "The desktop app reads and writes the **same data format** as the phone apps" is written as a fact. No application code or core test is merged. The table row "Planner parity with the phone apps, plus notes and revision" has the same problem | "The desktop app **will** read and write the same data format … Its core **is being** written against files generated by the mobile code (`tests/fixtures`); this is not proven yet." Table row: "In development: planned planner parity, notes and revision" |
| A2 | `README.md`, "Building from source" | "Toolchain and commands are kept current in DEVELOPMENT.md" is false today. That file says "before P1 approval", lists Rust and pnpm as missing, and marks the installs as not run | Update `docs/DEVELOPMENT.md` to the real toolchain state before publishing (preferred), or remove the claim |

### SHOULD FIX

| # | File, section | Problem | Fix |
|---|---|---|---|
| A3 | `README.md`, repository tree | Shows `crates/tabula-notes` and `apps/desktop` as present; neither has a tracked file at the reviewed revision | Title it "Planned layout" until they are merged |
| A4 | `README.md`, last section | Security reports go "through the GitHub profile", but the profile publishes no e-mail or website, so there is no private channel | Ask the owner to enable GitHub private vulnerability reporting when the repository is created, and link it |
| A5 | `README.md`, credits | `PROVENANCE.md` lists AppFlowy-Collab as studied; the README does not. In the other direction, growth.design, Todoist and iA Writer are credited but absent from `PROVENANCE.md` | Add each to the list that lacks it |
| A6 | `README.md`, contributions | "Contribution terms are being decided", but the P1 approval covered choice S (sign-off for contributors) | "Not open for code contributions yet; they will need a Developer Certificate of Origin sign-off" |
| A7 | `README.md`, family table | Does not say whether the phone apps can be installed. A visitor may look for them in a store | State their real availability |
| B1 | `.claude/skills/tiptap/references/` (`collaboration.md`, `ai.md`, `document-features.md`, `setup.md`) | The text points an agent to Tiptap Cloud, the AI Toolkit, Comments, Conversion, Pages and Pro packages, and to the latest version. This contradicts EDITOR §8 H4 and the approved Yjs and Supabase design. The override is only in `docs/SKILLS.md`, which the agent files do not tell agents to read | Leave the upstream text unchanged. Add to the three agent files: "The Tiptap skill never overrides DECISIONS or EDITOR §8 H4: no Tiptap Cloud, no `@tiptap-pro`, no paid features, pinned versions only" |
| D1 | `docs/PROJECT_STATE.md` | Still says "HARD STOP: waiting for the owner's explicit approval", lists the P1 package and CRDT engine as pending, and adds that an approval not written there is pending. Every session starts with this file, and it contradicts `DECISIONS.md` | Update stage, approvals, active work and next action |
| D2 | `docs/PROVENANCE.md` | The fixture row names `tests/fixtures/mobile-golden/README.md`, which **does not exist** in the tree or the history. The later paragraph still says that reusing the fixtures needs the owner's confirmation | Point to `tests/fixtures/README.md` (now uncommitted) and commit it, or create the file; update the paragraph |
| D3 | `docs/DECISIONS.md`, `CLAUDE.md` | The owner has named the repository (`tabula-desktop`), but the log still says the name is open. `CLAUDE.md` says "no push until the owner names the destination" and "no scaffold before P1 approval". The sentence explaining "Proposed" under the ADR table is obsolete | Record the name with its date; update the three sentences |
| D4 | `CLAUDE.md`, `.claude/agents/scout-haiku.md` | Both name the owner's private website repository. The README does not | Replace by "the sibling website repository" before the first push |

### Corrections of fact for the rewrite of `AI_STUDY_TOOLS.md`

| # | Section | Problem | Correction |
|---|---|---|---|
| C1 | §2, Google terms | A passage about one provider's terms was moved to a private note at the owner's decision; the finding and its resolution are unchanged. | — |
| C2 | §2, other providers | Mistral's terms, read again, also forbid use by minors without a parent's or guardian's consent. The text notes this but describes a server lock only for Google | State what an account without the 18+ confirmation may use on the server for every provider; approved P1 choice O was 18+ or guardian consent |
| C3 | §8, Pro "Heavy / worst" | "5 large ≈ $0.37–0.40" does not match the per-use table: 5 large quizzes are $0.17 and 5 large study pages $0.20. $0.37 is five requests of the **largest allowed** size (60,000 in, 12,000 out); so is "1 Smarter + 2 Large ≈ $0.39" | Correct the label or the number |
| C4 | §6.2, Google speech | Gemini 2.5 Flash TTS is marked for **retirement on 2027-06-15**. Its successor, 3.8 Flash TTS, costs $9 per 1M audio tokens until 2026-12-31 and **$18 from 2027-01-01**, with text at $1 | Use the successor and its 2027 price: about $0.14 / $0.41 for 5 / 15 minutes, speech only |
| C5 | §5, quiz block | "Additively, older clients keep it" contradicts EDITOR §8 H1: an older editor **deletes** unknown nodes unless the version gate opens the note read-only | A later addition raises the schema version and makes such notes read-only in older apps |
| C6 | §8, Smarter costs | Sonnet uses the same token counts as Mistral, although §3.2 says newer Claude models count about 30% more than older ones. Sonnet figures may be too low; the $0.495 ceiling holds because real counts are charged | Say so, or add a +30% case; measure it in the paid test |
| C7 | §8, audio | One 5-minute item with script is about $0.09 (0.55M units), not $0.08 | Correct the number |
| C8 | §3.1 | Large 4 context and structured output are marked UNVERIFIED | The [model card](https://docs.mistral.ai/models/model-cards/mistral-large-4-0) gives ID `mistral-large-4-0`, 1M context and structured output. Slovak quality stays unverified |

### NOTES

- **A:** The proposed description is accurate and 232 characters long; keep "In development". The topics fit. Licence text matches LICENSE, NOTICE and ADR-0004, and the trademark exclusion is present. No personal data, secrets or local paths; the private website repository is not named.
- **B:** The Svelte skill presents `await` in components and `hydratable`, which need an experimental flag. Do not enable it without a decision.
- **B:** The Tiptap skill contains two commands (`npm view`, a shallow `git clone`) and documentation links. They are ordinary developer actions. No installed file changes settings, sends project data or contains hidden instructions.
- **D:** `Cargo.toml` has a placeholder repository address that can now be set. `rust-toolchain.toml` pins 1.101.0, which exists upstream.

## 4. Evidence

### A. Links
All 13 relative targets exist. All external links returned 200. `tabula-app-ios` is public and its `android-port` branch exists. `tabula-desktop` does not exist yet, as expected.

### B. Skills
All 17 installed files are identical to upstream at the pinned commits (line endings ignored). Only the two approved skills are present, as text, with MIT licence files. NOTICE and PROVENANCE match. There is no project settings file or MCP configuration. At user level, no skill named after either project, no matching entry in the plugin list or settings, and no plugin or skill folder dated today was found. Supabase and Stripe are marked "install at M3".

### C. Facts checked at the source, 2026-12-30

| Fact | Result |
|---|---|
| Mistral Small 4 $0.15 / $0.60, Large 4 $0.70 / $2.10, regional +10% ([prices](https://docs.mistral.ai/inference/pricing)) | confirmed |
| "GPT Sol" = `gpt-6.2-sol`, $2 / $10 ([model](https://developers.openai.com/api/docs/models/gpt-6.2-sol)) | confirmed; the only Sol model in the [model list](https://developers.openai.com/api/docs/models) |
| OpenAI regional processing +10% ([prices](https://developers.openai.com/api/docs/pricing)) | applies to models released on or after 2026-03-05; Sol's release date not checked |
| Claude Sonnet 5.6 $2 / $10 ([prices](https://platform.claude.com/docs/en/about-claude/pricing)) | confirmed |
| A passage about one provider's terms was moved to a private note at the owner's decision; the finding and its resolution are unchanged. | confirmed, effective 2026-03-23 |
| A passage about one provider's terms was moved to a private note at the owner's decision; the finding and its resolution are unchanged. | confirmed |
| A passage about one provider's terms was moved to a private note at the owner's decision; the finding and its resolution are unchanged. | confirmed as described |
| Azure neural speech $15, HD $22 per 1M characters, westeurope ([price API](https://prices.azure.com/api/retail/prices)); Slovak voices Viktoria and Lukas ([voices](https://learn.microsoft.com/en-us/azure/ai-services/speech-service/language-support?tabs=tts)) | confirmed |
| Google image $0.034 (1K), Imagen 4 $0.04 ([prices](https://cloud.google.com/vertex-ai/generative-ai/pricing)) | confirmed |
| Gemini 2.5 Flash TTS $0.50 / $10, Chirp 3 HD $30 per 1M characters ([prices](https://cloud.google.com/text-to-speech/pricing), [models](https://docs.cloud.google.com/text-to-speech/docs/gemini-tts)) | prices confirmed; retirement missing (C4) |
| Voxtral $13 per 1M characters; Slovak without a preset voice in the voice table | confirmed |

**Arithmetic.** All cost and unit cells of the §8 per-use table are correct after rounding. A full 3M units costs at most $0.495 with every listed text model (Large 4 $0.462–0.495, Sonnet $0.429–0.448, Sol $0.471–0.493). The Ultra typical month is 1.65M units and $0.27; the Pro typical month is $0.027. Differences: C3 and C7.

### D. Records and hygiene
The approval is quoted faithfully (two sentences joined, wording unchanged). "Every line at its recommended default" is a fair reading, open inputs stay open, and visual approval stays pending. The fixture copy is covered by choice C, recommended "yes". All 70 fixture files have the same blob ID as in the mobile repository; attributes show `text: unset`, and the 17 CRLF files keep CRLF in index and working copy. `gitleaks`: 6 commits, no leaks. Commits use a no-reply address. The searches found no personal e-mail address or absolute local path in tracked files.

## 5. Other specifications made outdated by the owner's decisions

Includes the decisions received during this review: AI-written web page, AI podcast or spoken summary, and AI-generated infographics for Ultra only; free on-device read-aloud; mind map, quiz and flashcards each with an on-device and an AI option.

| File, section | Change needed |
|---|---|
| `DECISIONS.md` | The new decisions are recorded in `5f81573`. Note beside locked row L9 that Ultra now has tools of its own |
| `AI_AND_COSTS.md` §1, §11 | Two modes instead of one model; Gemini no longer "Excluded" but conditional; speech and image providers; test Large 4 and the Smarter candidates |
| `AI_AND_COSTS.md` §2, §3, §5, §6, §8 | Per-model unit weights instead of `input + 4 × output`; a unit rule for speech and images; "usable" rule per output type; per-feature estimates instead of "about 60 large sets"; Smarter disclosure; new totals |
| `ENTITLEMENTS.md` §1, §5, tests | Ultra-only features and their server check; weighted units; Pro reservations of more than 1 if Smarter counts more; mode and model in the usage record |
| `PRIVACY.md` §2, §3, §6, questions 3 and 5 | Several AI providers; account creation without the 18+ confirmation; how the 16+ account rule and guardian consent fit with it; stored confirmation |
| `SECURITY.md` §9, §13, and the WebView and CSP sections | 18+ confirmation at registration and later in Settings; server-side lock test; **isolation rules and tests for model-written HTML/CSS**, which today's rules treat as hostile content |
| `EDITOR.md` §2, §8 H6; `DATA_MODEL.md` | Quiz block before the M1 schema freeze; how a page, audio file or picture made by AI is stored and shown (H6 strips iframes and HTML) |
| `PLAN.md` M1–M3 (N5, P6, B3, B5), `ROADMAP.md` | Quiz block in M1; on-device quiz, mind map and read-aloud; AI tools, model modes and age confirmation in M3 |
| `FLASHCARDS.md` §1, §8 | Shared allowance with the other tools; age gate reference |
| `OWNER_GUIDES_OUTLINE.md` §2 (rows 1–4, 8, 10, 11) | Several providers and keys; "why Gemini is excluded" and the unit rule are obsolete |
| `SECRETS_MAP.md` | One key per provider instead of `AI_PROVIDER_API_KEY` |
| `ARCHITECTURE.md` (AI flow) | More than one provider, and file results, behind the proxy |

## 6. Not checked

- The recommendations and internal consistency of `AI_STUDY_TOOLS.md`; full review after the rewrite.
- Whether another app may use the Windows natural voices. The specification says that no Slovak natural voice exists, and the new read-aloud decision depends on this.
- Quality of any model or voice in Slovak; no paid call was made.
- The legal effect of any provider's terms; this needs a professional.
- FLUX, OpenAI image and ElevenLabs prices; device voice lists; the NotebookLM feature table.
- Whether user-level files were changed and restored; only their present state and dates were inspected.
- Rendering of the README on GitHub, because the repository does not exist.

## 7. Re-check, 2026-12-30

Working tree over `5f81573`, uncommitted. Files checked: `README.md` `556348fb`, `docs/PROVENANCE.md` `e2de52be`, `docs/PROJECT_STATE.md` `180493dc`, `docs/DECISIONS.md` `6cdd8491`, `CLAUDE.md` `cd29ca6d`, `tests/fixtures/mobile-golden/README.md` `a64736fa`, and the four agent files.

| Finding | Result | Evidence |
|---|---|---|
| A1 | **RESOLVED** | "will read and write", "is being written", "not proven yet"; table row "In development: planned planner parity" |
| A2 | **Wording fixed, `DEVELOPMENT.md` pending** | the README now claims only "the commands that exist so far"; that file is being edited by another agent and was not judged |
| A3 | **RESOLVED** | "Planned layout (the folders appear during the first milestone)" |
| A4 | **RESOLVED in text** | true only once private vulnerability reporting is enabled; do that before the repository becomes visible |
| A5 | **RESOLVED** | AppFlowy-Collab in the README; growth.design, Todoist and iA Writer in PROVENANCE |
| A6, A7 | **RESOLVED** | sign-off stated; "not in the app stores yet; today they are built from source" |
| B1 | **RESOLVED** | the line is in both implementer files and the QA file |
| D1 | **RESOLVED** | stage, approvals, open inputs and work in flight agree with DECISIONS |
| D2 | **RESOLVED** | the fixture README exists and states source, revision and approval; the PROVENANCE paragraph is corrected. The file is still untracked: commit it with the PROVENANCE change |
| D3 | **RESOLVED** | "Public remote" row with the owner's words; obsolete sentences replaced |
| D4 | **RESOLVED in the tree** | no tracked or new document names the private website repository |
| C1–C8 | not re-checked | they belong to the rewrite of `AI_STUDY_TOOLS.md` |

Notes: (1) the earlier commits still contain the private repository's name in two files and will be published with the history. It is a name only, no content; the lead should decide knowingly. (2) The header of `docs/P1_OWNER_SUMMARY.md` still says the repository name is needed.

**Updated verdicts:** A **PASS except A2 pending** · B **PASS** · C **FACTS CHECKED, full review after revision** · D **PASS**.

## 8. Scope C — full review, 2026-12-30

**Verdict: REJECT** (4 blocking). Working tree over `0c9b50b`, uncommitted.

| File | Blob |
|---|---|
| `docs/specs/AI_STUDY_TOOLS.md` | `43011a8c7c9ea4369f9a782aa134f73272c06e7b` |
| `docs/specs/prompts/INTERACTIVE_PAGE_PROMPT.md` | `d478f124869323f84c0dcb43555e70a3d1d36a22` |

Method: read both files and the related specifications completely where they touch these features; recomputed all costs; read provider pages; read the current source of wry, Tauri and Chromium for the frame claims. Nothing was built, so platform behaviour is **read from source or documents, not tested**.

### 8.1 Owner decisions

All rows are implemented: on-device and AI options for quiz, mind map and flashcards; page, audio and infographic Ultra only; free read-aloud; Normal, Smarter with its disclaimer; Google behind the 18+ lock. The plan table is intact, on-device paths are free, nothing moves to a server by itself, and every send is shown first. No decided point is asked again. One widening: the decision says a real **HTML/CSS** website; the specification makes it HTML/CSS/**JS written by the model** (CB1).

### 8.2 BLOCKING

| # | Section | Problem | Fix |
|---|---|---|---|
| CB1 | §5.1–5.3 | **The locked frame does not meet the decision that a page "can never reach … the network".** Model-written script runs, and known channels stay open: WebRTC is not governed by `connect-src`, and the `webrtc` CSP directive is reported as not implemented in Chromium or WebKit; Chromium's code for `<link rel="dns-prefetch">`, which script can add, contains no CSP check, so data can leave in host names; Chromium lets `execCommand("copy")` write the clipboard after any click, with no sandbox check. §5.3 says "do not ship until fixed" but names no fix, and test 4 (clipboard) would probably fail | **Recommended: no model-written script.** The model writes HTML, CSS and SVG. Tabula adds one fixed, reviewed script that brings to life marked elements (reveal, order, match, sort, slider with a small formula language, quiz feedback). CSP: `script-src 'sha256-…'` of that script only, no `'unsafe-inline'` for script. The parser rejects every `script`, every `on…` attribute and `javascript:`. This closes all three channels and endless loops, fits the owner's words, and costs little, because the prompt already demands a page that works without JavaScript. If model script is kept, it needs an explicit owner decision with this risk stated, a separate window and process, and a proven network block outside the page |
| CB2 | §3.4, §5, §6 | **Billing contradicts ENTITLEMENTS §5.** (a) A page that passes the server check but fails the client check "wasn't charged", but the server has already committed, a reservation leaves `reserved` once, and the client is never trusted for quota. A changed client could claim every page failed. (b) The audio script and image brief are edited by the student **before** the second step, but reservations expire after 10 minutes, and it is not said what is charged if the student stops after the script | (a) The server's check alone decides the charge. A client failure is shown honestly, logged and credited by the owner. Use one parser for both sides, so that this stays rare. (b) Define two requests, each with its own preview, reservation and charge: write script or brief, then speak or draw. Set the expiry per job type |
| CB3 | §3.2, §6, §9 | **The speech unit rate rests on a model that is being retired.** Google lists Gemini 2.5 Flash and Pro TTS for retirement on 2027-06-15. The successor, `gemini-3.8-flash-tts`, costs $1 / $18 per 1M from 2027-01-01: about **$0.027 a minute = 165,000 units**, not 92,000. At 92,000, 40 minutes cost $1.09 but are charged as $0.61, so 8M units can cost **$1.80 (about 48% of net)** instead of $1.32, and "N units never cost more" is false. This was reported in C4 | Use the successor. 5 / 10 minutes of speech: $0.14 / $0.27; with script about 0.99M / 1.87M units. Typical month: about 5.1M units, $0.85. 8M still fits. Rate per provider, or the highest one. The successor's documentation lists Slovak as supported; quality is untested |
| CB4 | §2, §10 | **No rule for minors with the other providers.** §2 says that parental-consent terms of Mistral and OpenAI "still apply", but nothing enforces them, and §10 says "With a non-Google provider, no lock". An unconfirmed 15-year-old could use Mistral, the Normal mode. This was reported in C2 | Specify the server check for **every** AI feature. Default until decided: 18+ confirmation or verified guardian consent (approved choice O). Add the question to §12 |

### 8.3 Security of the page: attack review

| Attack | Result on paper |
|---|---|
| fetch, XHR, WebSocket, beacon, image, font, CSS `url()` | blocked by the page CSP |
| WebRTC, DNS prefetch | **open** (CB1) |
| Frame navigates to a web address | blocked only by the **app's** `frame-src`. The "Rust navigation handler" does not cover this on Windows: wry 0.58.2, the locked version, registers only WebView2's top-level navigation event. Correct the row |
| Form, `window.open`, alert, print, download, top navigation, workers | blocked by the sandbox or the CSP |
| Deep links (`tabula://`, `mailto:`) from the frame | expected to be blocked; **no test listed** |
| App commands | Tauri's command protocol needs the invoke key and a parsable `Origin`; an opaque origin sends `null`, which its code refuses. wry's message handler is registered on the main page. Supports the claim; the hostile-page test stays mandatory |
| `parent`, storage, cookies | blocked by the opaque origin |
| `postMessage` to the app | possible; the rule "no listener" must also hold for libraries, so test it |
| Clipboard | **open** after a click (CB1) |
| Freeze or memory | Chromium isolates sandboxed frames in their own process by default (WebView2 not tested). For macOS no guarantee was found: assume the app freezes with the frame |
| Persisting, fingerprinting | no storage; useless without a way out |
| Fake sign-in or fake Tabula screen | **not addressed** |

**Missing controls (SHOULD FIX, all before M3 page work)**

| # | Control |
|---|---|
| CS1 | **Allow-list instead of reject-list**, for elements and attributes, and serve the **re-serialised** tree, never the original bytes. Today's list omits, among others, `srcset`, `srcdoc`, `poster`, `formaction`, `ping`, `on…` attributes, all `meta http-equiv`, `audio`/`video`/`source`, `template`, `foreignObject`, SVG `image`/`animate`/`set`, and script types such as speculation rules. Searching script text for names is string matching and is easily evaded |
| CS2 | **Signature by the server** over the accepted page. The app runs only signed pages. Otherwise a workspace import or a changed synced file can bring in a stranger's page |
| CS3 | **No way around the frame:** page attachments are never opened by the operating system, by preview or by "open file". An exported copy opens in a normal browser without the header, so the server also inserts the CSP as the first `meta` element |
| CS4 | **Phishing:** reject password, e-mail and file inputs; permanent frame border and "Written by AI" label outside the frame; the prompt forbids sign-in, payment and app look-alikes |
| CS5 | **Freeze:** a time limit for loading, a Close button outside the frame, limits on element count and nesting. Open pages in their own window on macOS unless a test shows that the main window stays usable |
| CS6 | CSP by header is unproven for custom protocols in WKWebView: test it, and keep the `meta` copy of CS3 as the second layer. `frame-src` needs both address forms (`tabula-page:` and `http://tabula-page.localhost`) |

**Tests to add to §5.3:** WebRTC and DNS observed with a packet capture on each platform; clipboard after a real click; deep links; frame navigation to web, `data:`, `blob:`, `about:blank` and app addresses; header CSP proven per platform; parser differences (malformed nesting, SVG and MathML, encodings, null bytes); unsigned, altered and imported pages; export opened in a browser; password autofill; keyboard focus can leave the frame; app data is safe when the frame crashes.

### 8.4 Other SHOULD FIX

| # | File, section | Problem | Fix |
|---|---|---|---|
| C9 | Tools §6 | Cloud Text-to-Speech accepts at most 4,000 bytes of text and returns about 655 seconds per request. A 10-minute script is about 9,000 characters | State that speech is made in parts and joined, and add "voice stays the same across parts" to the evaluation |
| C10 | Tools §7 | "GPT-Image-2.5, high: $0.041 / $0.053 VERIFIED": the guide's table gives these prices for **GPT-Image-2, medium**. The guide now also offers GPT-Image-2.6 | Take the price of the chosen model from the calculator, or mark it UNVERIFIED |
| C11 | Tools §9 | 12M units at €7.99 is €1.86 of €5.79 = **32%**, not 30%. Two cases are missing: the yearly plan (€2.50 a month net: 8M = 50%), and one paid month over two calendar months (two allowances = €2.48, **70%** of net) | Correct and add. Consider counting Ultra by billing month |
| C12 | Tools §9 | The three limits together need 15.4M units, so a user reaches 8M first. Ten large Smarter pages alone need 19.7M | Say "whichever comes first", and show users what 8M buys |
| C13 | Tools §5 | A 30,000-token cap yields roughly 100 KB (estimate), so 200 KB is unreachable, and a 25,000-token page is near truncation | Set both limits from the test; treat truncation as unusable |
| C14 | Tools §2 | A passage about one provider's terms was moved to a private note at the owner's decision; the finding and its resolution are unchanged. | — |
| C15 | Tools §5, §10 | School level, subject, topic and goal are sent too, but PRIVACY §2 and §6 allow only text, language and card count | Show these fields in the preview; revise PRIVACY |
| C16 | Tools §8 | "No route found" for natural voices: the cited adapter shows an **unsupported** route that can stop working at any time | "No supported route". The conclusion stands, and Narrator's list has no Slovak natural voice |
| C17 | Tools §4, §11 | §4 describes the mind map as a drawing, §11 as a block | Say what is stored, because it decides the M1 schema |

### 8.5 The prompt

Good: notes are declared data, it says that it is not the boundary, additions are labelled, sources are shown, scores are not grades, and the accessibility rules can be tested. The pedagogy is reasonable and makes no exaggerated claim.

| # | Problem | Suggested wording |
|---|---|---|
| P1 | **Conflicts with the checker:** "no forms that submit" allows a `form`, which is rejected. "Process with arrows" normally needs `url(#arrow)`, but every `url()` is rejected. "Contains an address" would reject the normal SVG namespace | Prompt: "Do not use the form element. In SVG, refer only to ids in this page, such as url(#arrow)." Checker: allow `url(#id)` and the exact SVG namespace |
| P2 | `{{subject}}`, `{{topic}}` and `{{goal}}` stand among the instructions, although they are user text; the notes can also contain the closing marker | Move all of them inside the data section; use a random marker per request; the server removes that marker from the text |
| P3 | Nothing about safety for minors. "Something to do" could become a physical experiment | "Activities happen on this page only. Never suggest experiments with chemicals, fire, electricity, medicines or anything that could hurt someone. Treat violence, sexuality, self-harm and drugs factually and only as far as the notes do. Do not ask for personal information." |
| P4 | No rule against look-alikes | "Do not imitate a sign-in, a payment, a system message or the study app itself." |
| P5 | Rules of the frame are missing: alerts, print, clipboard, new windows | With CB1 the script rules disappear: "Write no JavaScript. Use the interaction elements listed below." Then list them |
| P6 | "Ten **real** note sets" contradicts the project rule of synthetic data only | "ten realistic synthetic note sets" |
| P7 | A model cannot count bytes | Give a word limit too, for example "about 1,200 words" |
| P8 | `prefers-color-scheme` follows the system, but Tabula has a manual theme switch | The app sets the colour scheme on the frame; test both |
| P9 | The locked frame is said to be in SECURITY, which does not describe it yet | Link to AI_STUDY_TOOLS §5.1 until SECURITY is revised |

### 8.6 Arithmetic and facts

Correct: text weights; every cost and unit in the first table of §9; typical 4.4M units and $0.72 and heavy 20M and $3.35 **at the old speech price**; 8M = $1.32 = €1.24 = 35% of €3.52; 3M does not fit; both net revenues; file sizes; 38 users at the $50 guard; the Pro rule of 3 against real ratios of 3.2–3.9 (Large) and 13–15 (Small). Wrong: CB3, C10, C11.

Confirmed at the source: Nano Banana 2.1 at $0.034 / $0.05; FLUX 3.1 Quality $0.042 / $0.06 and its under-18 clause; Slovak "Preview" in Gemini 2.5 TTS (German, French, Italian, Polish, Spanish, Romanian and Ukrainian are GA; Czech, Hungarian and Croatian Preview); cloud voices removed from WebView2 with no plan to return; Windows speech limited to Microsoft-signed voices; Filip as the Slovak voice; the Tauri advisory and wry's note on subframes.

Sources: [Gemini-TTS](https://docs.cloud.google.com/text-to-speech/docs/gemini-tts) · [Google speech prices](https://cloud.google.com/text-to-speech/pricing) · [Gemini speech languages](https://ai.google.dev/gemini-api/docs/speech-generation) · [OpenAI images](https://developers.openai.com/api/docs/guides/image-generation) · [`webrtc` directive support](https://next.centralcsp.com/en/docs/web-security/policies/content-security-policy/directives/webrtc) (third party) · [WebKit bug 255651](https://bugs.webkit.org/show_bug.cgi?id=255651) · [data leaks despite CSP](https://research.chalmers.se/en/publication/237715) · Chromium `preload_helper.cc`, `clipboard_commands.cc`, `features.cc` · [wry](https://github.com/tauri-apps/wry) `webview2/mod.rs` · [Tauri](https://github.com/tauri-apps/tauri) `ipc/protocol.rs`

### 8.7 Other specifications, in the order needed

| When | File, section | Change |
|---|---|---|
| **Before the M1 schema freeze** | `EDITOR.md` §2, §7, §8 | quiz block; mind-map block or a decision against it; page, audio and picture attachments; their export form |
| | `DATA_MODEL.md` (attachments) | kinds for page, audio and infographic; source blocks, model, prompt version, signature |
| | `PLAN.md` M1 (N5) | the blocks above |
| **Before M2** | `EDITOR.md`, `FLASHCARDS.md` §1, `PLAN.md` M2 (P6) | read-aloud, quiz from cards, map from headings, outline |
| **Before the M3 schema freeze** | `ENTITLEMENTS.md` §1, §5 | weights, allowance, Ultra-only tools, monthly limits, Smarter = 3, expiry per job, two-step jobs, age flag |
| | `AI_AND_COSTS.md` §1–§6, §8, §11 | providers, Gemini no longer excluded, units, limits, "usable" per type, async jobs, costs, spend guard |
| | `SYNC_CONTRACT.md` §11 | new attachment kinds |
| **M3 design start** | `PRIVACY.md` §2, §3, §6, questions 3 and 5 | §3 **stops** account creation below 16, while the owner's rule lets a person without the 18+ tick have an account: the two fit only if the age question for the account and the 18+ tick are separate questions; providers and extra fields |
| | `SECURITY.md` §3, §4, §5, §7, §9, §13 | locked frame, `frame-src`, page attachments never opened outside, imports, 18+ tick, tests |
| **Before M3 AI work** | `ARCHITECTURE.md`, `SECRETS_MAP.md`, `OWNER_GUIDES_OUTLINE.md` §2, `RELEASE_TEST_MATRIX.md`, `TESTING.md` | several providers and keys; new guide text; hostile-page tests per platform |

### 8.8 Not verified

- Any behaviour in a built app on WebView2 or WKWebView, including CSP by header, process isolation and DNS or WebRTC traffic.
- Sound and Slovak quality; Slovak text in pictures; retention at the speech and image providers; EU processing for the 3.8 speech models, images and FLUX.
- ElevenLabs dialogue, macOS voice details and the image benchmark (cited by the specification, not read again).
- The legal effect of any age rule.

**Verdicts now:** A PASS except A2 pending · B PASS · **C REJECT** · D PASS.

## 9. Scope C — re-review, 2026-12-30

**Verdict: PASS.** All four blocking findings are resolved. R1–R7 below are text fixes; make them before M3 work starts, R1 and R2 preferably now. This approves a specification, not platform behaviour: §5.5 must still be passed in a built app.

| File | Blob |
|---|---|
| `docs/specs/AI_STUDY_TOOLS.md` | `d678110a1d815603f3e8ce40b3781a083bea1576` |
| `docs/specs/prompts/INTERACTIVE_PAGE_PROMPT.md` | `702b50d95e49217e96249a272261c06057849ba0` |

### 9.1 Earlier findings

| Finding | Result | Remark |
|---|---|---|
| CB1 no model script | **RESOLVED** | fixed runtime by hash; allow-list; rebuilt page; test with a page that skips the parser |
| CB2 charging | **RESOLVED** | server check decides; two-step jobs; expiry per job. The refund needs a tighter limit (R3) |
| CB3 speech price | **RESOLVED** | 166,000 units a minute is right (computed: 165,000) |
| CB4 minors | **RESOLVED** | gate per provider on the server; owner choice 7 |
| CS1 allow-list, rebuild | **RESOLVED**, except CSS (R2) | |
| CS2 signature | **RESOLVED** | wording: R6 |
| CS3 no way around the frame | **RESOLVED** | |
| CS4 imitation | **RESOLVED** | |
| CS5 freeze | **RESOLVED**, numeric limits missing (R2) | |
| CS6 both frame addresses, header test | **RESOLVED** | |
| C8 Large 4 facts | **NOT RESOLVED** (minor) | §3.1 still says context and structured output are UNVERIFIED; the [model card](https://docs.mistral.ai/models/model-cards/mistral-large-4-0) states both |
| C6 Claude token counts | **NOT RESOLVED** (minor) | Smarter figures use the same token counts as Mistral. Add: "newer Claude models may count about 30% more; the ceiling still holds" |
| C9–C13, C15–C17 | **RESOLVED** | |
| C14 one plain sentence | **RESOLVED**, but see R4 | |
| P1, P3–P9 | **RESOLVED** | |
| P2 data markers | **PARTLY** | topic and goal are inside. The marker is fixed text, and nothing says that the server removes it from the notes (R5) |

**Retirement date.** Both dates are right, for different models. The [Cloud Gemini-TTS page](https://docs.cloud.google.com/text-to-speech/docs/gemini-tts), read again today, says "retired on June 15, 2027" for `gemini-2.5-flash-tts` and `gemini-2.5-pro-tts`. 2027-01-30 is the date for the Gemini API's `gemini-2.5-flash-preview-tts` ([deprecations](https://ai.google.dev/gemini-api/docs/deprecations)). Replace "not found again (UNVERIFIED)" by this. The conclusion is unchanged.

### 9.2 Prompt against allow-list

Every element, attribute and `data-t` value in the prompt's component examples is on the allow-list, and the `data-t` lists are identical. A page built **only** from what the prompt shows would pass. In practice many good pages would fail, see R1.

Without model script, I found no way for the page to **act** on the student's data. What remains is static content: the model could write note text into an address. The parser removes every place for one except in CSS (R2), and the frame's policy blocks loading as a second layer. `data-correct` in the source is acceptable: it is a self-test without a grade. `details`, in-page links and the allowed SVG elements are safe.

### 9.3 New findings — SHOULD FIX

| # | Section | Problem | Fix |
|---|---|---|---|
| R1 | Tools §5.1, prompt "What you may write" | The prompt speaks of a "strict list" but never gives it. One harmless unlisted item fails the whole page: `aside` (natural for the "Check this with your teacher" box), `nav`, `tfoot`, `colgroup`, `q`, `cite`, `kbd`, `var`, `start` on a list, `title` on `abbr` (whose element is allowed), `clipPath`. The texts also disagree: the prompt says "removed or rejected", the specification says "fails". Each failure costs Tabula a generation | Put the exact lists into the prompt, generated from the same source file as the parser. Two classes: **dangerous** items (script, handlers, forms, addresses, embedded content) fail the page; **harmless unknown** elements are unwrapped and unknown attributes dropped. Write out the SVG attribute list instead of "geometry and presentation attributes" |
| R2 | Tools §5.1, CSS row | CSS is the only part that is still a **reject-list**. `image-set("https://…")` loads an address without `url()`, and escapes can hide names from text matching. A few rules can also build enormous layouts, for example `repeat(1000000, 1px)` or a huge `colspan` | Parse CSS with a real tokenizer; allow-list properties, functions (`var`, `calc`, `min`, `max`, `clamp`, colours) and at-rules (`media`). Cap `colspan`, `rowspan`, `repeat()`, lengths and SVG numbers. Correct "no loops possible" to include heavy layout, and add these cases to tests 7 and 10 |
| R3 | Tools §3.4 | Three refunds a month on the client's word can be three large Smarter pages: about 5.9M units, $0.9–1.0, on top of the 8M ceiling of $1.32 | Limit refunds by **units** as well (for example 1M a month), or let the server run the reported parser version on its 24-hour copy before refunding |
| R4 | Tools §2 | A passage about one provider's terms was moved to a private note at the owner's decision; the finding and its resolution are unchanged. | — |
| R5 | Prompt, "The material" | See P2 | "The server uses a random marker for each request and removes it, and anything that looks like it, from the student's text." |
| R6 | Tools §5.1 | Server and app parsers can differ in version after an update: valid new pages then fail in older apps and trigger refunds. Also, the signature proves "checked by our server", not "yours": another Ultra user's page also verifies | The app sends its allow-list version, and the server builds for it. Reword to "cannot bring in a page that our server has not checked". Add the signing key and its rotation to SECRETS_MAP |
| R7 | Tools §5.2 | "Without the runtime the page still reads, with answers behind reveals" is wrong for choice questions: every "why" is visible there. It is also not said whether an exported copy contains the runtime | Hide `why` by the page's fixed style, or wrap it in `details`; state what an export contains |

### 9.4 NOTES

- The prompt's "exactly one or more carry data-correct" is unclear. Use "one option, or several if the question says so", and define the runtime's behaviour for several.
- The runtime must not look up elements by names or ids that the page controls; add this to its review list.
- Gemini 3.8 Flash TTS lists 8,192 input and 16,384 output tokens per request ([model page](https://ai.google.dev/gemini-api/docs/models/gemini-3.8-flash-tts)), about 655 seconds at 25 tokens a second. The parts rule therefore applies.
- §9 says 8M buys "4 ten-minute episodes", while the limit is 30 minutes: say 3.
- **Tell the owner plainly about choice 7.** The owner's message locked only Google features without the tick. The recommended gate locks every server AI feature. This is well founded in the providers' terms, but it is stricter than what the owner said.

### 9.5 Arithmetic

Recomputed and correct after rounding: speech and audio rows; typical 5.1M units and $0.85; heavy 23M and $3.8 wanted; 8M = $1.32 = €1.24 = 35%; 10M 44%; €7.99 with 12M 32%; yearly 50%; two allowances 70%; about 16M for all limits together; what 3M and 8M buy.

### 9.6 Other specifications, final order

| Order | When | File, section | Change |
|---|---|---|---|
| 1 | before the M1 schema freeze | `EDITOR.md` §2, §7, §8 | quiz block, `mindMap` block, page, audio and picture attachments, export form |
| 2 | same | `DATA_MODEL.md` | stored tree and quiz data; attachment kinds with source blocks, model, prompt version, signature |
| 3 | same | `PLAN.md` M1–M3 | the blocks in N5; device tools and read-aloud in M2; the seven M3 steps |
| 4 | before M2 | `FLASHCARDS.md` §1, §8; `EDITOR.md` | shared allowance, 18+ gate, read-aloud |
| 5 | M3 design start | `PRIVACY.md` §2, §3, §6, questions 3 and 5 | account age and 18+ tick as two questions; providers; extra page fields |
| 6 | same | `SECURITY.md` §3–§5, §7, §9, §13 | parser, signature, protocol, frame, imports, age gate, tests |
| 7 | before the M3 schema freeze | `ENTITLEMENTS.md` §1, §5, tests | weights, 8M, limits, Smarter = 3, `refunded` with a unit limit, expiry per job, gate |
| 8 | same | `SYNC_CONTRACT.md` §11 | attachment kinds |
| 9 | before M3 AI work | `AI_AND_COSTS.md` §1–§6, §8, §11 | providers, units, "usable" per type, async jobs, costs, spend guard |
| 10 | same | `ARCHITECTURE.md`, `SECRETS_MAP.md`, `OWNER_GUIDES_OUTLINE.md` §2, `RELEASE_TEST_MATRIX.md`, `TESTING.md` | several providers and keys, page signing key, hostile-page tests |

Not verified: the points of §8.8 stay open.

**Verdicts now:** A PASS except A2 pending · B PASS · **C PASS** · D PASS.
