# Decisions

Source of truth for what is settled. Locked items come from the build brief v4.2 §2 and are not reopened. Delegated items were decided by Fable and are recorded as ADRs. Owner choices are listed in `P1_OWNER_SUMMARY.md` until answered, then moved here with a date.

## Locked by the owner (brief v4.2, received 2026-12-29)

| # | Decision |
|---|---|
| L1 | Stack: Tauri 2, Svelte 5, Tiptap/ProseMirror, Rust workspace, SQLite + FTS5. |
| L2 | Targets: macOS ARM64, Windows 11 x64, Windows 11 ARM64. No Intel macOS, no 32-bit. |
| L3 | Exactly one CRDT engine: Loro, or yrs if porting AppFlowy sync. The choice between those two is delegated; ADR-0001 recommends a third reading (yrs without porting AppFlowy sync), which is **outside this lock as written and needs a separate, explicit owner answer**. |
| L4 | Supabase is the backend. Mobile migration is a separate future project; iOS and Android source stay untouched. |
| L5 | Public GitHub repository from day one. Desktop app licensed AGPL-3.0. |
| L6 | `tabula-core` is original, iOS-compatible, MIT OR Apache-2.0. No borrowed AGPL code in core or any iOS-bound crate. |
| L7 | Original backend code may stay closed; the public/private boundary is defined before backend files enter the public tree. |
| L8 | Tabula name and logo are excluded from the code licence. `NOTICE` and `docs/PROVENANCE.md` are maintained; README credits every inspiration; About links the source. |
| L9 | Plans: Free (0 server generations), Pro (5 server generations a month, mobile IAP only), Ultra (monthly token-metered quota, Stripe on desktop or web only). On-device generation and local review are unlimited and free on every plan. |
| L10 | Themes: default light and dark on Free; Pro themes on Pro; all Pro plus Ultra-only themes on Ultra. System appearance by default, manual override on every plan. |
| L11 | Purchases verified on the server; the server is authoritative for entitlements, generation counts and token balances. |
| L12 | Stripe Checkout, Billing, Customer Portal and Stripe Tax; individual/sole-proprietor account. |
| L13 | Server AI model is switchable server-side; provider proposed at P1. |
| L14 | Secrets: `.env*`, `reference/`, `design-refs/` ignored before first commit; gitleaks in pre-commit and CI; service keys only in Edge Function secrets; `docs/SECRETS_MAP.md` kept current. |
| L15 | Structured rows sync by last-write-wins; notes sync as append-only CRDT operations merged on the client. No long-term dual sync with CloudKit. |
| L16 | Review sequence: implementer → independent Opus QA → Fable final QC → merge. |
| L17 | Budgets: Banani hard limit 12 credits; nicelydone first, Pixlpin's two free screens second; never buy credits or upgrades. |
| L18 | Quality targets: cold start < 2 s, idle RAM < 250 MB, keystroke-to-paint < 16 ms, 10,000-block document usable, search < 50 ms. |

## Delegated decisions (Fable) — ADR index

| ADR | Topic | Status |
|---|---|---|
| [0001](adr/0001-crdt-engine.md) | CRDT engine | **Accepted by the owner 2026-12-30: option 1 (Yjs format).** This replaces the wording of L3; validated by the M0 spike |
| [0002](adr/0002-sync-and-conflicts.md) | Sync and conflict rules | Accepted 2026-12-30 |
| [0003](adr/0003-editor-persistence-and-authority.md) | Editor persistence and data authority | Accepted 2026-12-30 |
| [0004](adr/0004-shared-core-licensing-boundary.md) | Shared-core licensing boundary | Accepted 2026-12-30 |
| [0005](adr/0005-spaced-repetition.md) | Spaced-repetition algorithm | Accepted 2026-12-30 |

All five ADRs were accepted by the owner on 2026-12-30; validation plans are inside each ADR.

## Approvals log

| Date | What | By | Scope |
|---|---|---|---|
| 2026-12-29 | Scope of the planning brief v4.2 | Owner | Planning only (P0 + P1). Does not release the P1 stop or approve any mockup. |
| 2026-12-29 | Capture services (nicelydone, Pixlpin) | Owner | Web screens only (Notion web, Craft web). No mobile screens. Still nothing before P1 approval. |
| 2026-12-30 | P1 package | Owner | "Approve as recommended. Start setup and M0 with every recommended default, Yjs engine included." Covers every line of the checklist in P1_OWNER_SUMMARY §7 at its recommended default. Still open because they need the owner's input: the three design-service balances, the GitHub repository name (no push until named). Legal, tax and age defaults are planning assumptions until a professional confirms them. |
| 2026-12-30 | CRDT engine (ADR-0001) | Owner | Option 1: the Yjs format (Yjs in the editor, `yrs` in Rust), stated explicitly in the approval. The M0 spike and its stop rule still apply. |
| 2026-12-30 | Public remote | Owner | "the github repo name is tabula-desktop": `github.com/simon01920/tabula-desktop`, public, with a README and description for the page and links to the existing app repository. |
| 2026-12-30 | First publication | Owner | "Rewrite and push": the local history is rewritten once before the first push (the first seventeen commits combined into one; later commits unchanged in content), scanned, and pushed to the public repository; the first CI run follows. Old commit hashes cited in reviews are mapped in [reviews/README.md](reviews/README.md). |
| 2026-12-30 | Read-aloud voices after the listening test | Owner | Slovak `sk_SK-lili-medium` and Czech `cs_CZ-jirka-medium` accepted. Supertonic rejected for Slovak and Czech (numbers and years are read badly). English: every tested voice accepted. Still wanted: a Slovak male and a Czech female voice. |
| 2026-12-30 | Read-aloud: numbers written out | Owner | After hearing the written-out samples: Supertonic is accepted for Slovak and Czech when the app spells numbers out first; do this for every engine; Piper stays. Replaces the rejection in the row above. |
| 2026-12-30 | **Visual direction** | Owner | **Approved**: "Yes these screens are awesome! We can build that like that." The concept screens of 2026-12-30 (sign-in after Craft's card, Today, timetable, subject page, notes library, note with its menus, tasks; light and dark; translucent glass over a soft backdrop) are the look to build. More references are to be pulled to keep the remaining screens in the same style. |

## Owner decisions after P1 (scope and policy)

Recorded from the owner's messages in chat. Each one updates the specifications named in the last column; until those are revised and reviewed, this table wins.

| Date | Decision (owner's words, shortened) | Effect | Specifications to revise |
|---|---|---|---|
| 2026-12-30 | Add a **quiz created from the notes** to the server AI features. Consider other tools inspired by Google's NotebookLM: mind map, interactive website, summary; maybe audio; infographics. Leave out comics and video | Quiz is in scope (M3). The others are a proposal for the owner to choose from | new `specs/AI_STUDY_TOOLS.md`; then `specs/AI_AND_COSTS.md`, `specs/ENTITLEMENTS.md`, `PLAN.md` |
| 2026-12-30 | Text models: **"Normal" = Mistral Small 4 or Mistral Large 4, by task difficulty**. A toggle **"Smarter" = Sonnet or "GPT Sol"**, which takes more of the allowance, with a disclaimer | Replaces the P1 recommendation of one model. Allowance units must scale by model. Exact identity and price of "GPT Sol" to be verified | `specs/AI_AND_COSTS.md`, `specs/ENTITLEMENTS.md` |
| 2026-12-30 | **Do not exclude Google models because of the 18+ requirement.** Everyone registering is asked to mark that they are 18. Without it they can still create an account, but the Google AI features stay locked until they confirm they are 18 | Google speech and image models become candidates. Registration gains an age confirmation; Google-backed features carry a lock. | `specs/PRIVACY.md`, `specs/SECURITY.md` §9, `specs/AI_AND_COSTS.md` |
| 2026-12-30 | **Mind map, quiz and flashcards each have an on-device option and an AI option.** | On-device stays free and unlimited; the AI option follows the plan rules | `specs/AI_STUDY_TOOLS.md`, `specs/FLASHCARDS.md` |
| 2026-12-30 | **Interactive page = a real HTML/CSS website written by AI for the topic**, guided by one core prompt given to every generation so that the pages make the subject easier to learn. **Ultra only**, because of cost | Replaces the proposal's "ordinary block page". Needs a sandbox so that model-written pages can never reach the app, the disk or the network | `specs/AI_STUDY_TOOLS.md`, new `specs/prompts/INTERACTIVE_PAGE_PROMPT.md`, `specs/SECURITY.md`, `specs/ENTITLEMENTS.md` |
| 2026-12-30 | **Audio is AI only and Ultra only**: a podcast like NotebookLM's, or a spoken summary, not a retelling of the note. Separately, **basic read-aloud in the editor is a free basic feature**, using the natural voices of Windows | Needs a speech model (provider open). Read-aloud is planner/editor scope (M2). (Superseded by the later row "Read-aloud must use natural-sounding voices or not ship at all"; see `specs/READ_ALOUD.md`) | `specs/AI_STUDY_TOOLS.md`, `specs/EDITOR.md`, `PLAN.md` |
| 2026-12-30 | **Infographics are Ultra only and use AI image generation** | Replaces the proposal's locally drawn graphics. Needs an image model (provider open) | `specs/AI_STUDY_TOOLS.md`, `specs/AI_AND_COSTS.md`, `specs/ENTITLEMENTS.md` |
| 2026-12-30 | **AI-written pages open in the same kind of view as a note**: inside the normal page area of the workspace, not full screen and not a separate window | The page is shown where a note would be, with the same header and navigation, inside its locked frame | `specs/AI_STUDY_TOOLS.md`, `DESIGN_PROPOSAL.md` |
| 2026-12-30 | **Google models are in scope behind the 18+ confirmation.** Decided by the owner | The design keeps a server-side switch per provider and a non-Google fallback so that features survive a switch-off | `specs/AI_STUDY_TOOLS.md`, `specs/PRIVACY.md`, `specs/AI_AND_COSTS.md` |
| 2026-12-30 | **Ultra costs €7.99 a month or €60 a year. No lifetime purchase for Ultra** | Replaces the proposed €4.99. The monthly allowance and limits are re-proposed against these prices | `specs/AI_AND_COSTS.md`, `specs/ENTITLEMENTS.md` |
| 2026-12-30 | **Read-aloud must use natural-sounding voices or not ship at all**: the default system voice is not acceptable. Find another way (free read-aloud browser extensions manage it) | The plain system-voice fallback is dropped. Research how such tools get their voices and what an app may ship: local neural voices, platform voices, licences, languages | new `specs/READ_ALOUD.md`; then `specs/EDITOR.md`, `PLAN.md` |
| 2026-12-30 | **The "Smarter" option is for Ultra only.** Pro users cannot use it; Pro's five monthly generations always run on the Normal models | Removes the proposed rule that one Smarter generation counts as three of Pro's five. For Pro the toggle is shown as an Ultra feature | `specs/AI_STUDY_TOOLS.md`, `specs/AI_AND_COSTS.md`, `specs/ENTITLEMENTS.md`, `specs/FLASHCARDS.md` |
| 2026-12-30 | Read-aloud after the listening test: **Slovak `sk_SK-lili-medium` and Czech `cs_CZ-jirka-medium` pass**. The Supertonic voices **cannot read numbers and years well, so they are dropped for these two languages**. Find replacements so that **each language has at least one male and one female voice**. **For English all tested voices pass and all can be offered** | Slovak and Czech ship on Piper voices; a Slovak male and a Czech female voice are being searched for (commercial-use licence required); English offers the Piper and the Supertonic voices | `specs/READ_ALOUD.md` |
| 2026-12-30 | So that the app does not balloon, **voices are language packs the user downloads before first use, one per language they want**; the installer stays small | No voice is bundled in the installer. Each pack is downloaded once, verified, and then works offline | `specs/READ_ALOUD.md`, `specs/RELEASE_TEST_MATRIX.md` |
| 2026-12-30 | After a second listening test with numbers written out in words: **"when spelled out the Supertonic voices do it well", in places better than Piper, which "did not do ordinal numbers well". Spell numbers out in the background for every model; keep Piper because it is a good voice overall** | This replaces the rejection above. Slovak and Czech offer the accepted Piper voice **and** the Supertonic male and female voices, so each language has both. Before any engine speaks, the app expands numbers, years, dates, ordinals, times, decimals, percentages, units and ranges into words in the right grammatical form; the text on screen is not changed. The search for other Slovak male and Czech female voices stops | `specs/READ_ALOUD.md` (voices, the expansion rules and their tests), `PLAN.md` M2 |
| 2026-12-30 | The speech spike measured 2 to 3 seconds until the first sound on Windows ARM64 (about 1 second on x64): **"that's fine, people with ARM just need to live with that"**. Keep going with M2 | No extra work to shorten the first sound on ARM64. The start delay is stated in the read-aloud specification as accepted | `specs/READ_ALOUD.md` |
| 2026-12-30 | **The interface must follow the owner's references**: the owner's own dark Notion subject page, Craft's document library (cards and list), Craft's open document with its right panel, a calendar week view, and **Craft's sign-in card with SSO** as the exact model for sign-in. **"Inspire by the Craft glass morphism and translucent designs"**: translucent glass is the base look. The owner supplied the images and asked for more to be pulled through nicelydone and Pixlpin | The placeholder interface of M0 is to be replaced. Concept screens are drawn from these references and shown for approval before any interface is built. Reference images stay private in `design-refs/` | `DESIGN_PROPOSAL.md`, `DESIGN_LANGUAGE.md`, `UX_PRINCIPLES.md`, `DESIGN_SYSTEM.md` after the visual approval |
| 2026-12-30 | **"Look at the actual code of AppFlowy and AFFiNE; you are permitted even to reuse code or reference code according to the licences"** | Code of both projects may be reused or adapted where the licence of the exact path allows: AFFiNE's MIT client code anywhere in the app with its notice; AppFlowy's AGPL code only in AGPL parts of the app, never in `tabula-core`; each reuse recorded per file | `specs/REUSE_MAP.md` (new), `PROVENANCE.md`, `NOTICE`, README credits |
| 2026-12-30 | Owner's suggestion: **while a lesson is running, show how much time is left somewhere at the top or the bottom of the app, like a live activity** — small to medium, never in the way, not annoying, "just for the eyes" | A small lesson countdown is added to the shell, visible on every screen during a lesson; placement variants are drawn for the owner to pick | `DESIGN_PROPOSAL.md`, `DESIGN_SYSTEM.md` |
| 2026-12-30 | **Onboarding follows Craft's onboarding flow** (the second onboarding flow of Craft on refcat.app: landing, sign-in card, code entry, name, workspace ready). Further reference services were added by the owner (Refcat, SaaSFrame, FasterUI, Vantaui, UILand, an Awwwards server) with the instruction to pull as much as they give, rank them by quality, never limited to Craft and Notion | Tabula's first run and account set-up are designed after that flow; references are pulled into the private `design-refs/` folder until each service stops; nothing is bought | `DESIGN_PROPOSAL.md` (first run), `specs/DESIGN_RESEARCH_PLAN.md` |
| 2026-12-30 | **Banani stays unused**: "leave banani, keep going with the build, it looks already good". | The approved look came from the references and the concept screens; none of the 12 credits was spent and none will be. | DESIGN_RESEARCH_PLAN, PLAN |
| 2026-12-30 | **Lesson countdown: no hover card**, only the time of the lesson; the choice is between the top ("iPhone style") and the sidebar ("Notion style"). | Nothing opens on hover; the floating pill is dropped. Six variants were drawn; the lead set two aside as weak (a plain ring with minutes reads as a save status; minutes inside the Today row read as belonging to Today), which leaves four candidates (top island, top glass pill, sidebar row under New page, sidebar foot row). The owner has seen all six and has not chosen yet. | DESIGN_SYSTEM §8.20, DESIGN_PROPOSAL |
