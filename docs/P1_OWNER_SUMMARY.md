# P1 owner summary and approval request

Date: 2026-12-29. **Owner answer, 2026-12-30: approved as recommended** ("Start setup and M0 with every recommended default, Yjs engine included"), recorded in [DECISIONS.md](DECISIONS.md). Still needed from the owner: the three design-service balances and the GitHub repository name. The text below is kept as it was presented.

## 1. What was done

| Stage | Result | Where |
|---|---|---|
| Inputs checked | Mobile repo (iOS at the root, Android under `android/`), website repo and screenshots repo read; all three left untouched. The two owner reference images were **not found** on this machine, so the written descriptions in the brief were used | [PROJECT_STATE.md](PROJECT_STATE.md) |
| Repository prepared | Local git repository (no remote, nothing pushed), ignore rules, `.env.example`, secret-scan hook and CI job, AGPL licence, NOTICE, README, provenance record, four agent definitions | repository root, `.claude/agents/` |
| Mobile assessed | Screens, flows, settings, 12 languages, 13 record types, rules and edge cases, with file-and-line evidence; **189-row parity matrix** | [ASSESSMENT.md](ASSESSMENT.md) |
| Screenshots | 1,578 image files located (many are duplicates, website captures or test photos, not app screens); about 50 app screens viewed (4 at full size by the lead, the rest as contact sheets) | [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md) |
| References studied | AppFlowy and AFFiNE (your two archives, unpacked into the ignored `reference/`), ONLYOFFICE (three repositories), LibreOffice Writer, Notion's public block reference and Help Center, Craft's public pages, growth.design; five more editors licence-checked | [PROVENANCE.md](PROVENANCE.md), [UX_PRINCIPLES.md](UX_PRINCIPLES.md) |
| Measured | Loro and Yjs editor bindings compared head to head in headless tests; search and document-size trials | [adr/0001](adr/0001-crdt-engine.md) |
| Plan | Architecture, five decision records, plan with milestones, and 14 supporting specifications | [PLAN.md](PLAN.md) §1 |
| Reviewed | Two independent Opus reviews; both first rejected the package (11 blocking findings), the fixes were re-reviewed | [reviews/](reviews/) |

## 2. What we learned that changes the picture

1. **Mobile has no account, no purchases and no working sync.** Everyone is Pro today; iCloud and Google Drive sync are switched off and have never run on a device. So "Pro bought on the phone" cannot work until the mobile apps gain billing; the desktop will say so honestly.
2. **Mobile already merges per field**, with its own clocks. The desktop adopts the same rule, so a deadline edit on one device and a completion on another both survive.
3. **School years, archiving, absence catch-up and per-topic exam checklists do not exist on mobile.** They are new desktop designs, added in a way the phone apps ignore safely.
4. **The Loro editor binding failed tests** (it wiped a note and synced the wipe). The recommendation is the Yjs format, which steps outside the brief's wording. This needs your decision.
5. **On either engine, some concurrent offline edits lose text** (moving a block, joining paragraphs, merging table cells). The plan adds a "recovered text" safety net.
6. **Reminders cannot be scheduled by Tauri on desktop.** Delivery while the app is fully quit needs a native spike in M2 and may stay limited.
7. **Two legal questions are flagged, not decided:** whether an individual in Slovakia may sell Ultra without a trade licence, and who may use server AI under 18. Both need professional advice.
8. **No Mac and (as far as we know) no Windows-on-ARM device.** Those platforms can be built and tested in CI but not verified by hand.

## 3. Decisions already made by Fable (delegated)

| Decision | Record |
|---|---|
| Structured data merges per field with the mobile clocks; the server stores and never merges | [adr/0002](adr/0002-sync-and-conflicts.md) |
| The CRDT document is the note; search, links and exports are rebuildable; "Saved" only after the database confirms | [adr/0003](adr/0003-editor-persistence-and-authority.md) |
| Only `tabula-core` is MIT OR Apache-2.0; licence check in CI; no reference code in the tree | [adr/0004](adr/0004-shared-core-licensing-boundary.md) |
| Spaced repetition: FSRS with default parameters and an append-only review log | [adr/0005](adr/0005-spaced-repetition.md) |
| Layout: sidebar, page and a collapsible inspector that replaces every mobile sheet; no tabs in v1 | [DESIGN_PROPOSAL.md](DESIGN_PROPOSAL.md) |
| Everyday editing is continuous; page setup and pagination happen at print or PDF time | [specs/EDITOR.md](specs/EDITOR.md) |
| Networking and sign-in run in Rust; the interface never talks to the network directly | [ARCHITECTURE.md](ARCHITECTURE.md) |
| One shortcut table that avoids keys Slovak, Czech and German keyboards cannot reach | [specs/SHORTCUTS.md](specs/SHORTCUTS.md) |

The CRDT engine is **not** in this list: it needs your own answer (decision A).

## 4. Decisions that need you

Each row gives the recommendation, the alternative, and what happens if you wait.

**Must be answered to start M0**

| # | Decision | Recommended | Alternative | If it waits |
|---|---|---|---|---|
| A | **Which merge engine the notes use.** It fixes the format every note is stored in, so it is hard to change later | The Yjs format: the one the editor's own makers maintain. It is outside the brief's wording, which allowed it only when porting AppFlowy's sync | Loro, as the brief names it, with our own repaired copy of its editor connector (roughly 3–6 extra weeks, a guess) | The scaffold and planner can start; the editor test and all of M1 wait. [adr/0001](adr/0001-crdt-engine.md) |
| B | GitHub repository name for the public remote | you name it | keep it local for now | nothing is pushed |
| C | Copy the mobile test files and existing translations into this public repository as test input and texts | yes (they are your own work, already in your public mobile repository) | no: write new fixtures and translate again | "behaves like mobile" is harder to prove. [TESTING.md](TESTING.md) |
| D | **How very long notes stay fast.** The brief says "virtualised rendering". We propose letting the browser engine skip off-screen blocks, which is far less code | accept, and measure in M0. One public report says this technique did not help; if our numbers agree, the fallback is splitting long notes into pages or a block limit | build a custom virtual list (much more work and risk for selection, search and printing) | the 10,000-block target stays unmeasured. [ARCHITECTURE.md](ARCHITECTURE.md) §9 |

**Scope**

| # | Decision | Recommended | Alternative | If it waits | Detail |
|---|---|---|---|---|---|
| E | Education features | five: cue column with hide-to-recall (M1); "last time" recap, exam-topic retrieval check, study sessions that open with their material, confidence before reveal (M2) | your own selection from the 12 | feature 4 must be chosen before the M1 note format is frozen | [specs/EDUCATION_PROPOSALS.md](specs/EDUCATION_PROPOSALS.md) |
| F | Document formats | Markdown (required), PDF export in v1, DOCX later, no OCR in v1 | DOCX export in v1 | only Markdown is committed | [specs/EDITOR.md](specs/EDITOR.md) §7, [specs/FLASHCARDS.md](specs/FLASHCARDS.md) §8 |
| G | Editor extras (fonts, colours, spacing, cell shading, page breaks and others) | the defaults in the table | include more | the defaults ship | [specs/EDITOR.md](specs/EDITOR.md) §10 |
| H | Photo timetable import on desktop | not in v1; calendar, share-code and backup import are in | add text recognition after an accuracy trial | students import another way | [ASSESSMENT.md](ASSESSMENT.md) rows P-160, P-161 |
| I | Planner features on desktop | all free on every plan (only themes and server AI differ), as the brief's plan table says | also limit timetables and exports, as the older mobile proposal did | plans page stays vague | [specs/ENTITLEMENTS.md](specs/ENTITLEMENTS.md) §11, row P-171 |
| J | Data-model defaults (archive as the default removal, one daily note per day, offer to move homework when a lesson is cancelled) | as recommended | per the table | defaults are built | [specs/DATA_MODEL.md](specs/DATA_MODEL.md) §9 |

**Money, accounts and law (needed before M3; several need a professional)**

| # | Decision | Recommended | Alternative | If it waits | Detail |
|---|---|---|---|---|---|
| K | Which company's AI makes the server flashcards, and a paid quality test in Slovak | Mistral Small 4 on its EU servers; test capped at US$20 | Claude Haiku 5.5 | the proxy can be built, but not launched | [specs/AI_AND_COSTS.md](specs/AI_AND_COSTS.md) §11 |
| L | **Ultra price and monthly allowance.** "3M units" is enough for roughly 60 large or 300 small generations a month; typical use is expected to be about a tenth of that (estimates) | €4.99 a month, 3M units, reset on the 1st, no carry-over | €7.99 a month, 6M units | no Stripe product can be created | same |
| M | Cloud space | 500 MB per signed-in user, 50 MB per file | 1 GB per user | file sync cannot open | same, [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §15 |
| N | **Which service sends sign-in emails** | Scaleway (French, EU servers, cheapest) | Amazon SES in Frankfurt | only test addresses can sign in | [specs/AI_AND_COSTS.md](specs/AI_AND_COSTS.md) §10 |
| O | Who may hold an account, use server AI, and buy Ultra (ages, consent) | 16+ for accounts; server AI 18+ or with guardian consent; adults buy | per-country ages with guardian consent | sign-up and AI cannot launch | [specs/PRIVACY.md](specs/PRIVACY.md) open questions |
| P | Seller identity, trade licence, VAT, Stripe Tax or managed payments | ask an accountant before any Stripe setup | — | Ultra cannot be sold | [specs/OWNER_GUIDES_OUTLINE.md](specs/OWNER_GUIDES_OUTLINE.md) |
| Q | **What "Pro" and a one-time lifetime purchase mean across devices.** A lifetime Pro would carry five server generations a month for as long as the service runs | list benefits per device; lifetime "while the service is offered" | no lifetime product | hard to change after the first sale | [specs/ENTITLEMENTS.md](specs/ENTITLEMENTS.md) §11 |
| R | Retention and recovery defaults (30-day trash, 90-day note history, backups, 30-day theme grace), and what other devices do after account deletion (sign out and ask: keep a local copy or remove) | as proposed | per the tables | defaults are built | [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §15, [specs/RECOVERY_AND_MIGRATION.md](specs/RECOVERY_AND_MIGRATION.md) §12 |
| S | Backend openness and contributions | open sync contract, closed billing and AI code; sign-off for contributors | everything closed | no backend file may enter the public tree | [adr/0004](adr/0004-shared-core-licensing-boundary.md) |

**Hardware and release**

| # | Decision | Recommended | Alternative | If it waits | Detail |
|---|---|---|---|---|---|
| T | How macOS and Windows-on-ARM get verified | a used Apple-silicon Mac; an ARM tester | ship those builds labelled unverified | two of three platforms stay CI-only | [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md) |
| U | Signing purchases (Apple program US$99 a year; Windows certificate) | before public beta | unsigned preview for testers | no trustworthy installers | same |

## 5. Blocked or unknown

| Item | Effect on the plan | Evidence still needed |
|---|---|---|
| Balances of nicelydone, Pixlpin and Banani | captures and concepts cannot be costed | the numbers from your account pages |
| Banani can only read a selected design through its integration | you run the prompts in Banani yourself | — |
| Rust toolchain not installed | nothing could be built; all Rust statements come from documentation | install after approval |
| Real WebView, macOS and ARM behaviour | performance and editor claims are unmeasured | M0 spike and measurements |
| Spellcheck for Slovak in the Windows and macOS web views | may be limited to one language | check on a real build in M1 |
| Legal and tax conclusions | sign-up, AI and billing texts cannot be final | professional advice |

## 6. Spend so far and proposed budgets

| Budget | Used | Proposed |
|---|---|---|
| Capture credits (nicelydone, Pixlpin) | 0 | free allowances only; at most 20 nicelydone calls; Pixlpin's 2 free screens; **web screens only** |
| Banani | 0 of 12 | G1 workspace and editor 4, G2 Today and timetable 3, G3 subject page 2, G4 sign-in 1, refinement 2 |
| Development usage | P0 + P1 actuals in [PROJECT_STATE.md](PROJECT_STATE.md) | estimates per milestone and tier in [PLAN.md](PLAN.md) §12; inside your Claude subscription, no paid overage possible |
| External services before M3 | 0 | none, except the optional US$20 AI test |
| **Running cost once people use accounts** (estimate) | — | about **US$25 a month from the first real user** (the free Supabase plan has no backups); about US$26–44 at 1,000 registered users and US$47–260 at 10,000, depending on how many files they store. Ultra income covers this from about 10,000 registered users, not at 1,000. A spend guard is proposed ([specs/AI_AND_COSTS.md](specs/AI_AND_COSTS.md) §8) |

## 7. Approval checklist

Reply with yes, no or a change for each line. Silence is not approval.

- [ ] **Implementation plan** (milestones, order, review rules) — [PLAN.md](PLAN.md)
- [ ] **A. Merge engine for notes**: Yjs format (recommended) or Loro — [adr/0001](adr/0001-crdt-engine.md)
- [ ] **D. Long notes**: browser-level skipping of off-screen blocks, measured in M0, with page splitting as fallback — [ARCHITECTURE.md](ARCHITECTURE.md) §9
- [ ] **E. Education features**: the five recommended, or your own selection — [specs/EDUCATION_PROPOSALS.md](specs/EDUCATION_PROPOSALS.md)
- [ ] **Proposed scope**:
  - F formats — [specs/EDITOR.md](specs/EDITOR.md) §7
  - G editor extras — [specs/EDITOR.md](specs/EDITOR.md) §10
  - H photo import out of v1 — [ASSESSMENT.md](ASSESSMENT.md) §4
  - I planner free on every plan — [specs/ENTITLEMENTS.md](specs/ENTITLEMENTS.md) §11
  - J data-model defaults — [specs/DATA_MODEL.md](specs/DATA_MODEL.md) §9
- [ ] **Unresolved owner choices** (answer now, or by the "decide by" point in each table):
  - K, L, M, N — [specs/AI_AND_COSTS.md](specs/AI_AND_COSTS.md) §11
  - O — [specs/PRIVACY.md](specs/PRIVACY.md)
  - P — [specs/OWNER_GUIDES_OUTLINE.md](specs/OWNER_GUIDES_OUTLINE.md)
  - Q — [specs/ENTITLEMENTS.md](specs/ENTITLEMENTS.md) §11
  - R — [specs/SYNC_CONTRACT.md](specs/SYNC_CONTRACT.md) §15 and [specs/RECOVERY_AND_MIGRATION.md](specs/RECOVERY_AND_MIGRATION.md) §12
  - S — [adr/0004](adr/0004-shared-core-licensing-boundary.md)
  - T, U — [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md)
- [ ] **Skill installs** from their official sources: Svelte, Supabase agent skills, Stripe (for M3), Tiptap. Optional: the Supabase server tool, M3 only, read-only. The community Tauri bridge is **not** recommended — [SKILLS.md](SKILLS.md)
- [ ] **Development spending**: toolchain installs (Rust, pnpm) and the usage estimates — [PLAN.md](PLAN.md) §12, [DEVELOPMENT.md](DEVELOPMENT.md)
- [ ] **Capture budget** and shot list, web screens only — [specs/DESIGN_RESEARCH_PLAN.md](specs/DESIGN_RESEARCH_PLAN.md) §2
- [ ] **Banani allowance** (12 credits, separate) and who runs the prompts — [specs/DESIGN_RESEARCH_PLAN.md](specs/DESIGN_RESEARCH_PLAN.md) §3
- [ ] **B, C. Public remote**: the GitHub repository name, and yes or no to copying mobile test files and translations into it — [TESTING.md](TESTING.md), [PROVENANCE.md](PROVENANCE.md)
