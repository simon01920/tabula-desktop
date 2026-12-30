# QA review: specification revision after the owner decisions of 2026-12-30

Date: 2026-12-30. Reviewer: independent Opus QA; wrote none of the reviewed text. Not legal advice.

**Current verdict: PASS after re-review (section 13).** First verdict: **REJECT** — 4 blocking findings, all fixable in the documents. The owner decisions are implemented faithfully; the problems are one wrong engine fact, two contradictions about stored data, and milestones that can close without the new work.

The decision "Smarter is for Ultra only" arrived during the review. The old wording is **not** counted as a failure; section 5 lists every place to change.

## 1. Reviewed content

Working tree; the review began over `999d048`. Blob IDs (`git hash-object`), one per line as `<blob>  <path>`, sorted by path:

```text
6d459b6f22ec8fa3b8dca4fed20b43e1e9e3d2fa  .env.example
ff042e2764a9403ce841335ff6d8c4919e252927  docs/ARCHITECTURE.md
ed43af8ecc714a8c2ebd1ed074384dfef9e519be  docs/DECISIONS.md
321f3ef050d4ed08a4f642aae7f9e44061751319  docs/DEVELOPMENT.md
39b8a338f9882dd7aeda0aa2a6e115f37a9283ec  docs/PLAN.md
200f0daa280477d2206d0bec2d0fe38bbc9f6733  docs/ROADMAP.md
01bc625155e6a3589224bdd0010898262850083b  docs/SECRETS_MAP.md
3b8a6ae204fe24ee122028a56d06d45caf693a59  docs/TESTING.md
588a86a86b2ac5a0338117b20dcfab8d3331b450  docs/adr/0004-shared-core-licensing-boundary.md
ff17414cdd377cf846d81b676658dc048a96c1da  docs/specs/AI_AND_COSTS.md
326e52d213e93b22cacb7add723ff43ce9093e11  docs/specs/AI_STUDY_TOOLS.md
36b4a32cfc09526ecbdc4b958c16c5f12a2bc39c  docs/specs/DATA_MODEL.md
94e74e8420575d3300e3691e6e58d45f5cbcbc6d  docs/specs/EDITOR.md
76cb8efaa2fcaf58cf09f7150123f32e2b27acbb  docs/specs/ENTITLEMENTS.md
46c06fe3016c0304c67aa2d3643d0e1ae0d6f4c7  docs/specs/FLASHCARDS.md
1cbda7d3199e305dd7b304e5c30f8f3f7ff36a79  docs/specs/OWNER_GUIDES_OUTLINE.md
6bfce2ae181d4343f640184f96d2073acc7f086a  docs/specs/PRIVACY.md
3c394b19587baca45116c7b0a8a92f0c89a18164  docs/specs/READ_ALOUD.md
4f5b682d6260056ea3e45fabf6ea7165d0ffd775  docs/specs/RECOVERY_AND_MIGRATION.md
2ba972d85a408a2a8e0a055398251cc7fe3d5191  docs/specs/RELEASE_TEST_MATRIX.md
49fd0ae308b02900c255003a86bcc31569d1a49b  docs/specs/SECURITY.md
34fa57d9c6094624b1a3772a30a0dbf85d8214f1  docs/specs/SHORTCUTS.md
5710acf9d9769fd024034e69e7dc7f8a8c8670e9  docs/specs/SYNC_CONTRACT.md
70cf1e60d42adcc2890a9197fa13bca2d3d5e2ea  docs/specs/prompts/INTERACTIVE_PAGE_PROMPT.md
```

SHA-256 over these lines (LF, final newline): `31aaf560a63f5714355b81bceabbb9c80863cef8014df6a38b22510e0d96a793`

`docs/TESTING.md` and `docs/DEVELOPMENT.md` also changed, but describe the scaffold work and were only skimmed. The overview documents of the repository were searched for leftovers.

## 2. Method

- Read completely: the decisions, AI_STUDY_TOOLS, the page prompt, READ_ALOUD, AI_AND_COSTS, ENTITLEMENTS, PRIVACY, SECURITY, PLAN, SHORTCUTS. Read the full change set of the other files.
- Recomputed prices, net revenue, allowance shares and the lifetime figure with a script.
- READ_ALOUD: read model cards, licences, file lists, crate source, release notes and issues at the source. No audio was judged.
- Checked links with the project script. Nothing was built.

## 3. Findings

### BLOCKING

| # | File, section | Problem | Fix |
|---|---|---|---|
| B1 | `READ_ALOUD.md` §1, §3.3, §5; repeated in `ADR-0004` (crate table and "one-way street"), `ARCHITECTURE.md` §2 | **The recommended engine version cannot speak the recommended voices.** The text says `sherpa-onnx` 2.0.4 contains eSpeak NG and runs Piper. Since 2.0.0 (October 2026) eSpeak NG and piper-phonemize are **removed**; the project calls itself GPL-free, and the old data-folder option is ignored ([change 4055](https://github.com/k2-fsa/sherpa-onnx/pull/4055)). Piper now needs phonemes made outside the engine, or a word list. Ready word lists were found only for English, Chinese and Vietnamese. In the project's own listening-test run the English Piper voice stopped with "phoneme_codepoints is empty, no lexicon, and no frontend available"; the Slovak and Czech ones stopped earlier, at the token file | Correct the facts and choose: (a) Piper plus a separate phonemizer in `tabula-speech` (eSpeak NG or a port of it; still GPL, so the boundary stays), with its version, data size, platforms and licence checked; (b) Supertonic, which needs no phonemizer and then **no GPL part at all**; (c) pin the last 1.x engine, with the maintenance risk stated. Then repeat the listening test for Piper. Reword ADR-0004 and ARCHITECTURE: the GPL part is the phonemizer, not the engine |
| B2 | `FLASHCARDS.md` §9, "Attempt" | "Scores stay on the device" contradicts `AI_STUDY_TOOLS` §4, `DATA_MODEL` §3.6, `SYNC_CONTRACT` §2, §3 and `RECOVERY`: quiz attempts sync. For a student this is a false privacy statement. `PRIVACY` §2 does not mention quizzes or attempts at all | "Attempts sync like the review log when signed in; they are never sent to an AI provider." Add quizzes and attempts to the "Flashcards and review history" row of PRIVACY |
| B3 | `AI_STUDY_TOOLS.md` §4, §11; `PLAN.md` N5; against `EDITOR.md` §2 and `DATA_MODEL.md` §3.5 | **The mind map has two stored forms.** TOOLS: a `mindMap` block holding a JSON tree, read-only, insertable as a list. EDITOR and DATA_MODEL: `mindMapBlock`, whose content **is** a nested list, edited as an outline. PLAN also names `quiz` instead of `quizBlock`. This decides the M1 schema, which cannot be changed cheaply later | Keep the EDITOR form (it merges and has history). TOOLS: "the AI returns a JSON tree; Tabula stores it as the nested list inside `mindMapBlock`". Use `quizBlock`, `mindMapBlock`, `aiPageBlock`, `audioBlock`, and `image` with an AI attachment, in PLAN and TOOLS |
| B4 | `PLAN.md` §2, §6, §7, §10 | The workstreams P10, B10, B11 and B12 were added, but **acceptance, evidence and "Closes when" of M1, M2 and M3 are unchanged**. Both milestones could close without a quiz, read-aloud, one AI page or one frame test | Add the text of section 9 |

### SHOULD FIX

| # | File, section | Problem | Fix |
|---|---|---|---|
| S1 | `AI_STUDY_TOOLS.md` §5.1 | **Read strictly, the allow-list rejects every good page.** An unlisted attribute fails the page, but `meta` is allowed for the viewport while `name` and `content` are not listed. The SVG row lacks `id`, `class`, `role` and `aria-…`, although arrows need `id` and the prompt demands an accessible drawing | Add `charset`, `name`, `content` (meta only). State that the global attributes also apply to SVG elements. Consider `dx`, `dy`, `font-family` |
| S2 | same, and prompt "What you may write" | The remaining part of R1: the prompt lists the elements but not the attributes, CSS functions, at-rules or layout limits, and one harmless unknown item (`tfoot`, `colgroup`, `title`) still fails the whole page at our cost | Generate the prompt's list from the parser's file. Unwrap harmless elements, drop harmless attributes; fail only on dangerous items |
| S3 | `DATA_MODEL.md` §3.7, `SYNC_CONTRACT.md` §11.1, `AI_STUDY_TOOLS.md` §5.1 | **New gap: the free re-check can be used to get foreign pages signed.** The app sends a stored page and receives a new signature; nothing says that the server first verifies the old one | The server re-checks only a page with a valid signature by a key that is not withdrawn; rate limit; same size limits; SECURITY names it; add a test |
| S4 | `SECURITY.md` §4 | The app policy has no `media-src`, so `default-src 'self'` blocks AI audio served through `asset:` | Add `media-src 'self' asset: http://asset.localhost`; test in the built app |
| S5 | `SECURITY.md` §4.1, §12 | `SYNC_CONTRACT` §11.1 refers to SECURITY for key handling and rotation; SECURITY says only where the key lives. Several other controls are missing in one of the documents (section 7) | One row each: rotation (ship the new public key first, keep the old for stored pages), withdrawal after a leak, re-check |
| S6 | `ENTITLEMENTS.md` §5, `AI_STUDY_TOOLS.md` §3.4, §9, `AI_AND_COSTS.md` §5 | "Worst AI cost" ignores refunds. With 2M refundable units the real ceiling is 11M: **$1.82, 29% / 45%** of net. Also, a page at the 30,000-token cap with Smarter costs 2.3–2.9M units, above the refund limit, while the message says "refunded" | State the second ceiling. Say "you get your units back after we have checked it" above the limit, or raise the limit to one page of maximum size |
| S7 | `ENTITLEMENTS.md` §6 | DATA_MODEL and SYNC_CONTRACT §12.3 say that the app caches the 18+ confirmation with the entitlement record; the field list there omits it | Add "18+ confirmed (display only)". Say how a mistaken confirmation is taken back |
| S8 | `PLAN.md` §11, §7 introduction | The row "AI provider account … evaluation capped at US$20" contradicts the row above it and the proposed caps of $30, $15 and $20; "about US$20 each" is inexact | Merge the rows; use the three caps, marked PROPOSED |
| S9 | `PLAN.md` B3, B5, B8–B12, P6, P10 | See section 9: ownership, dependencies and missing paths | as listed |
| S10 | `PLAN.md` header, §13; `EDITOR.md` header and §1; `KNOWN_ISSUES.md` KI-1 to KI-3 | Old state: "awaiting owner approval", ADR-0001 "pending owner decision", and three issues that this revision of SYNC_CONTRACT addresses | Update; mark KI-1 to KI-3 as addressed in the specification, tests pending |
| S11 | `DESIGN_PROPOSAL.md` | DECISIONS and TOOLS §11 ask for it to be revised (AI page in the page area); it says nothing about AI pages, quiz, read-aloud or locked states | Add a short section before the visual checkpoint |
| S12 | `READ_ALOUD.md` header, §8, "Follow-ups" | "Nothing downloaded or run" and "replace the wording in the decision log: now" are outdated | Update; add the crate name `tabula-speech` and the results of the listening test |
| S13 | `PRIVACY.md` §2, `SECURITY.md` §3 | Voice downloads name only the fallback host in PRIVACY; the first host is GitHub | Name both |

### NOTES

- The prompt still says "exactly one or more carry data-correct". Use "one option, or several if the question says so".
- The prompt tells the model to use `prefers-color-scheme`; the frame follows the app's manual switch. State which one wins and test both.
- Prompt: the server takes the page language from the account settings. A German-language note of a Slovak student then becomes a Slovak page; let the preview offer the choice.
- `SHORTCUTS.md` is the only place that assigns a key combination to read-aloud. The other documents name only Esc. Ctrl+Shift+U belongs to the group to test first (Ctrl+Shift switches the keyboard language on some computers).
- Yearly Ultra: a year that starts mid-month touches 13 calendar months. At 9M that is up to **40%** of the yearly net, not 37%.
- `P1_OWNER_SUMMARY.md` rows K, L and O are historical. One line "replaced by the decisions of 2026-12-30" would prevent confusion.
- Of the earlier review: R2, R5, R6, R7, C6, C8 resolved. R1 partly (S1, S2). R3 answered with a limit, larger than suggested (S6). R4 is superseded by the owner. P2 resolved in substance: the server removes both markers.

## 4. Faithfulness to the owner's decisions

| Decision | Result |
|---|---|
| Quiz in scope | yes, everywhere |
| Normal and Smarter, disclaimer, higher use | yes; the newest rule (Ultra only) is section 5 |
| Google models behind the 18+ confirmation, switch, fallback, no outside precondition | yes in all specifications; two overview documents still say otherwise (section 8) |
| Quiz, mind map, flashcards: on device and AI | yes |
| AI page: HTML and CSS, one core prompt, Ultra, shown like a note | yes |
| Audio and infographics: AI only, Ultra only | yes |
| Read-aloud free, natural voices only | yes; no system-voice fallback remains |
| €7.99 / €60, no lifetime Ultra | yes |
| Locked plan table; free on-device tools; nothing moves to a server by itself | intact |
| Open question (users without the confirmation, other providers) | presented as open in every document that covers it |

**Leftovers of the old state: 6.** `PROJECT_STATE.md`:63 (outside confirmation, contradicts the owner), `PLAN.md`:206 with :135 (one AI provider account, US$20), `PLAN.md`:257 (age gate as an undecided matter), `READ_ALOUD.md`:192 (wording about Windows voices), `AI_AND_COSTS.md`:118 ("Report bad cards"; elsewhere "Report a mistake"), `P1_OWNER_SUMMARY.md`:72–73 (one model, €4.99, 3M units; historical). Mentions of €4.99 and 3M in DECISIONS and TOOLS §9 explain the change and may stay.

Consistent everywhere: prices, 9M units, 10 / 30 / 15 limits, unit weights, reservation only on Send, expiry times, model names, crate licences, `data-t` values, element list, secret names in SECRETS_MAP, `.env.example` and OWNER_GUIDES. Milestones agree between the specifications, ROADMAP and the workstream tables. PLAN does not mention the on-device outline summary (M2).

## 5. Required changes for "Smarter is Ultra only"

| File:line | Now | Change to |
|---|---|---|
| `AI_STUDY_TOOLS.md`:14–16 (table), 68 | disclaimer "3 of your 5 generations (Pro)" | only the Ultra text. For Pro: toggle visible, marked "Ultra", nothing sent |
| `AI_STUDY_TOOLS.md`:86 | "with Smarter = 3" | "Pro always runs on Normal; every request counts 1" |
| `AI_STUDY_TOOLS.md`:304 | Pro worst "about $0.40 (five largest Large requests)" | **$0.37** (wrong before, too) |
| `AI_STUDY_TOOLS.md`:308–313 (§10), 323, 334 | no locked state for Smarter; "Smarter = 3 for Pro" | add Smarter to the "Free, Pro" row and the Ultra-only gates; drop the rule |
| `AI_AND_COSTS.md`:17 | "any AI text task, on request" | "… for Ultra" |
| `AI_AND_COSTS.md`:71 | one Smarter (counts 3) + two Large, $0.41 | five largest on Large, **$0.37** |
| `AI_AND_COSTS.md`:79 | "a Smarter request counts 3" | remove |
| `AI_AND_COSTS.md`:91 | "Pro reserves 1, or 3 for Smarter" | "Pro reserves 1" |
| `AI_AND_COSTS.md`:125, 126 | row 18, Pro column 2; row 19, Pro has 2 left | row 18: Pro n/a. Row 19: "Pro asks for Smarter: refused before sending, nothing reserved" |
| `AI_AND_COSTS.md`:199 | Pro disclaimer | remove |
| `AI_AND_COSTS.md`:238 | Pro heavy $0.41 | $0.37 |
| `AI_AND_COSTS.md`:264–273, 279, 280 | AI and totals of the mix and heavy rows | AI: mix 4.2 / 42.1 / 210.5; heavy 10.7 / 106.7 / 533.7. Totals: mix $29 / $98 / $453; heavy $52 / $343 / $1,644. Mix in euros: €28 / €92 / €425. The conclusion does not change |
| `ENTITLEMENTS.md`:12 | "a Smarter one counts as 3" | "5 generations, Normal models" |
| `ENTITLEMENTS.md`:13, 21–26 | Smarter not named as Ultra-only | add it to the Ultra row and as a server condition |
| `ENTITLEMENTS.md`:41, row 6 | Pro generations as a reserve for Ultra | add: a reserve generation runs on Normal only |
| `ENTITLEMENTS.md`:219 | "Smarter = 3 …" | remove |
| `ENTITLEMENTS.md`:302, 303 | plans page texts | name Smarter as an Ultra feature |
| `ENTITLEMENTS.md`:343, 344, 346 | $0.41, €4.61 a year, 3.7 years, "and the Smarter option" | **$0.37, €4.16 a year, about 4.2 years**; drop the reference |
| `ENTITLEMENTS.md`:381 (T8c), 402 (T28) | Pro counts 3 | T8c: five Normal requests in parallel, never above 5. T28: Free or Pro asking for Smarter, also with a changed app: refused, nothing reserved |
| `FLASHCARDS.md`:40, 177 | Normal or Smarter for everyone | "Smarter: Ultra only" |
| `PRIVACY.md`:56, 60 | Smarter for Pro and Ultra | "only for Ultra, with the toggle" |
| `OWNER_GUIDES_OUTLINE.md`:73, 82 | "Smarter counts 3" | remove; name it Ultra only |
| `ARCHITECTURE.md`:152 | Smarter without a plan | "(Ultra)"; add it to the refusals in step 2 of the AI flow |
| `PLAN.md`:147 (B10) | tiers without a plan | "Smarter gated to Ultra on the server" |
| `RELEASE_TEST_MATRIX.md`, §6.1 "Ultra-only" | page, audio, infographic | add the Smarter toggle |
| `DECISIONS.md`:58 | earlier row | add "(see the later row: Ultra only)" |

`ROADMAP.md`:13 and `SECRETS_MAP.md`:29–30 stay correct.

## 6. Arithmetic

Basis: the formula of AI_AND_COSTS §5, €1 = $1.0662, one unit = $0.000000165. Fees and exchange rate were taken from the specification, not read again.

| Statement | Recomputed | Result |
|---|---|---|
| Net €5.79 monthly; €3.76 a month on the yearly plan (Managed Payments); €6.03 / €3.91 (Stripe Tax) | 5.790; 3.759; 6.030 / 3.909 | right |
| 9M units = $1.49 = €1.39 | 1.485 / 1.393 | right |
| 24% and 37% | 24.1% and 37.0% | right, for one allowance a month and without refunds (S6) |
| 8M: 21% / 33%; 12M: 32% / 49% | 21.4 / 32.9; 32.1 / 49.4 | right |
| Two allowances in one paid month: €2.79, 48% | 2.786, 48.1% | right |
| Lifetime Pro: about 3.7 years at $0.41 | 3.7 | right under the old rule; **now 4.2 years** at $0.37 |
| Pro worst case in TOOLS §9: "$0.40, five largest Large" | $0.37 | **wrong** |
| Typical 5.1M / $0.85; 33 heavy or 58 typical users at $50; §8.3 table; Managed Payments differences | same | right |
| Storage: about 75 MB a month at all limits | 75.4 | right |

## 7. Security of AI-written pages

The three documents describe the same design. No contradiction was found. Missing in one of them:

| Control | AI_STUDY_TOOLS §5 | SECURITY | ARCHITECTURE |
|---|---|---|---|
| HTML and CSS only; fixed hashed runtime | yes | yes | yes |
| Versioned list, rebuild on server and in app | yes | yes | yes |
| Signature over page and list version | yes | yes | yes, version not named |
| Key ID, rotation, withdrawal | **missing** | **missing** (only in SECRETS_MAP and SYNC_CONTRACT) | **missing** |
| Re-check for another version | yes | **missing** | yes |
| Verification of the old signature before a re-check | **missing** | **missing** | **missing** |
| Own protocol, own policy, no commands, `frame-src` | yes | yes | yes |
| Messages from the frame ignored | yes | **missing** | yes |
| Export carries the policy; never opened by the system | yes | yes | **missing** |
| Freeze limits, load timeout, platform without pages if tests fail | yes | **missing** | partly |
| Border and label outside the frame, no inputs | yes | **missing** | label only |
| Check order at every display, imports included | partly | yes | yes |
| Tests in M3 | yes | yes, all but the list of limits | yes (risk 6) |

One line in SECURITY §4.1 per missing row is enough; TOOLS stays the detailed source. Still unverified, and correctly marked so: behaviour in WKWebView, header policy on a custom protocol, and running the parser inside the closed function.

## 8. Privacy, minors and public wording

The flow (optional 18+ box at registration, later in Settings, server stores "confirmed: yes" and the date, server checks each request) is the same in PRIVACY, SECURITY §9, ENTITLEMENTS and DATA_MODEL, apart from S7. The table of what leaves the device per feature agrees with TOOLS §3.4, §5–§7. PRIVACY draws no legal conclusion.

**Passages that analyse the terms or ask for an outside confirmation** (file and line only):

| File:line | Kind |
|---|---|
| `docs/PROJECT_STATE.md`:63 | outside confirmation before launch; replace by the rule |
| `docs/PROJECT_STATE.md`:26 | general "age questions"; limit it to the account and guardian questions |
| `docs/PLAN.md`:257 | provider age terms as an open risk; name the gate and the open choice 7 |
| `docs/DECISIONS.md`:59, 62, 65 | side remarks beyond rule, switch and fallback |
| `docs/specs/AI_STUDY_TOOLS.md`:32 (second sentence), 36 | reword to the rule only |
| `docs/specs/READ_ALOUD.md`:111 (last cell) | drop the reference |
| `docs/reviews/2026-12-30-batch-readme-skills-ai-tools.md` | six passages moved in this round |

`OWNER_GUIDES_OUTLINE.md`:75, `P1_OWNER_SUMMARY.md`:26, 76, 98 and `PLAN.md`:150 speak about age or law in general and may stay. No other review contains such a passage.

## 9. PLAN

P10, B10, B11 and B12 have tier, dependency and paths. Token estimates were raised for M2 and M3. Missing:

| Row | Add |
|---|---|
| P6 | outline summary; quiz storage and attempt log (`crates/tabula-store`); editor paths `blocks/{quiz,mindmap}` |
| P10 | the spike of READ_ALOUD §5 as first step, with a phonemizer decision (B1); download and playback commands in `src-tauri`; an entry in PROVENANCE per voice |
| B3 | the 18+ box and the later confirmation. Today B9 (screens) and B10 (gate) both claim parts |
| B10, B12 | both write to the paths of B5; say that B5, B10 and B12 run one after the other. B11 also needs the function path for parser and signature |
| B11 | first step: parser as WebAssembly inside the function, and the frame on a real Mac |
| B12 | the non-Google fallback for both features and a switch-off test |
| B8 | must wait for B10 and B12, since the guides describe several providers and the evaluations |
| Track S | the listening test as its own small row; it decides P10 |

**Add to M1 acceptance:** "A fixture with every block of EDITOR §2, including quiz, mind map, AI page, audio and AI image, saves and reopens unchanged; a build with an older schema opens it read-only and writes nothing."

**Add to M2 acceptance:** "With the network disabled: a quiz is made from four cards, answered, and its attempts survive a restart; a mind map is made from a note's headings and edited as an outline; an outline summary is inserted. For each shipped language, after one verified download, a note is read aloud offline; the current sentence is marked; no text leaves the computer; a wrong hash is refused; a language without an accepted voice shows no button. Memory while reading and after release is reported."
**M2 evidence:** "listening-test result per language with the owner's decision; network capture during reading; hash-failure log; engine build for all three targets."

**Add to M3 acceptance:** "Each AI tool delivers a usable result in staging with the exact text shown first; charges match the unit rules; Free and Pro are refused on the server for Smarter, page, audio and infographic; a Google-backed request without the 18+ confirmation is refused on the server; switching off each provider activates the named fallback or a clear message, with nothing charged; monthly limits hold under parallel requests; a page refund happens at most once. All tests of AI_STUDY_TOOLS §5.5 pass in the built app on each platform that ships pages; a platform with an open or unrun test ships without them."
**M3 evidence:** "hostile-page test log with packet capture per platform; results of the text, speech and image evaluations with the owner's choices; switch-off log; server refusals for plan and age; quota log including refunds."
**"Closes when" (§2):** M2 adds on-device quiz, mind map and read-aloud; M3 adds the AI tools and the frame tests. **§10:** add rows for the page parser and frame, speech, and AI provider adapters.

## 10. READ_ALOUD in detail

| Claim | Checked at the source |
|---|---|
| Extension: MIT, 2.25.0; browser voices, Google Translate host, premium service, local Piper, Supertonic, Pocket and NghiTTS from `*.ttstool.com` | **right** (version, engines and the four addresses in the source) |
| Edge online voices removed from WebView2 for cost, no plan to return | **right** (statement by Microsoft staff, August 2022) |
| WKWebView omits downloaded better voices | supported by a WebKit report and a developer forum; "UNVERIFIED" is honest |
| No Slovak, Czech, Polish, Hungarian, Romanian, Ukrainian or Serbian natural Narrator voice; old voices Filip and Jakub | **right** |
| `sk_SK-lili-medium`, `cs_CZ-jirka-medium`: CC0, base CC BY 4.0, 63.2 MB | **right**; both on Piper's commercial-use list. The base credit is required |
| `en_GB-cori-high`: public domain, 114.2 MB | **right** |
| Other voices of §3.4, sizes, Serbian excluded | **right**; Polish, Hungarian, Romanian, German, French, Ukrainian and Chinese are on the list |
| Supertonic 3: OpenRAIL-M, 145.3 MB, 31 languages with Slovak and Czech; code archived 2026-09-09 | **right** |
| `sherpa-onnx` 2.0.4, Apache-2.0, static libraries for Windows x64, ARM64 and macOS ARM64 | **right** |
| It contains eSpeak NG (GPL) | **wrong since 2.0.0** (B1) |
| MMS non-commercial; the unofficial Windows adapter can stop working | **right** |

**Redistribution beside an AGPL app.** The CC0, public-domain and CC BY voices allow it with the credit. OpenRAIL-M (section 4) also allows it, if its use rules are an enforceable part of our terms and the licence text goes with the file. READ_ALOUD says this, but omits three points: the licence asks for reasonable efforts to use the **latest** version (paragraph 7), which sits badly with a pinned file; modified files must be marked; and the converted package named for download carries only an MIT licence file, so the original OpenRAIL-M text must be added by us. Whether these terms fit is a question for a professional.

**Design.** Local synthesis, download on request, a pinned hash, own hosting, sentence highlight and "hide the language" are sound. Note text stays on the device in all documents. The listening plan is concrete (files, sentences, scale, pass mark). It needs a blind order for the owner, more than one listener where possible, and a Piper route that works.

**Missing for an implementer:**

1. **Files per voice.** The engine cannot use the original Piper file: metadata must be written into it and a token file created. So the app hosts **converted** files; the Hugging Face original has another hash and cannot be the fallback. Define a manifest: every file, size, hash, licence, source revision, conversion script.
2. Phonemizer and its data (about 18 MB unpacked in the test set): shipped or downloaded, per language or whole.
3. Build: the engine crate downloads ready libraries during the build, and no checksum was found in its script. Fetch them once, pin the hash, and build from a local folder. The Windows static libraries use the static C runtime, while Rust uses the dynamic one by default; settle this in the spike.
4. Commands and events between interface and Rust, cancel rules, behaviour when the note changes, the audio device disappears or the computer sleeps.
5. Error texts: no connection, full disk, wrong hash, engine failure.
6. Update and removal of a voice; what happens to an old version.
7. A list of languages with an accepted voice, and acceptance tests linked to RELEASE_TEST_MATRIX §6.1.

## 11. Links

`linkcheck.sh`: no dead relative links. It does not cover `docs/specs/prompts/`; the links there were checked separately and resolve. Section anchors were not checked.

## 12. Not checked

- Sound quality; no recording was listened to. The Slovak and Czech Piper failures may have a further cause in the test script's token file.
- Behaviour in a built app, the static-runtime question, and whether the engine's ready packages hold the retrained voices.
- Prices of AI, speech and image providers and Stripe fees (read in the previous review).
- READ_ALOUD claims about Apple's voice licence, Azure and Google speech prices, speed and memory.
- The legal effect of any licence or age rule.

Sources (read 2026-12-30): [Piper commercial use](https://github.com/OHF-Voice/piper1-gpl/blob/main/docs/COMMERCIAL_USE.md) · [voice list](https://huggingface.co/rhasspy/piper-voices/raw/main/voices.json) · [Supertonic 3 licence](https://huggingface.co/Supertone/supertonic-3/blob/main/LICENSE) · [converted Supertonic files](https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11) · [engine change log](https://github.com/k2-fsa/sherpa-onnx/blob/v2.0.4/CHANGELOG.md) · [engine build script](https://docs.rs/crate/sherpa-onnx-sys/latest/source/build.rs) · [Piper in the engine](https://k2-fsa.github.io/sherpa/onnx/tts/piper.html) · [Read Aloud source](https://github.com/ken107/read-aloud) · [WebView2 issue 2660](https://github.com/MicrosoftEdge/WebView2Feedback/issues/2660) · [Windows voices](https://support.microsoft.com/en-us/windows/appendix-a-supported-languages-and-voices-4486e345-7730-53da-fcfe-55cc64300f01) · [WebKit report 290497](https://bugs.webkit.org/show_bug.cgi?id=290497)

## 13. Re-review, 2026-12-30

**Verdict: PASS.** All four blocking findings are resolved. T1–T6 below are text fixes; T1 and T2 should be made before this batch is committed. This approves specifications, not platform behaviour, sound quality or legal effect.

Same scope and method, plus `docs/PROJECT_STATE.md`, `docs/PROVENANCE.md` and `docs/DECISIONS.md`. Blob IDs, same format as section 1:

```text
6d459b6f22ec8fa3b8dca4fed20b43e1e9e3d2fa  .env.example
5f036c5730cc172b69d16c2dae643340c62f9d32  docs/ARCHITECTURE.md
ed43af8ecc714a8c2ebd1ed074384dfef9e519be  docs/DECISIONS.md
bad943e265388c79a238bfce0ab1e3ff1961da91  docs/PLAN.md
04f97bc8077b06f8593cabb208ed0a7f3a796fd3  docs/PROJECT_STATE.md
3fd6b58e2cc8b15f6db5fd2c871f4d8ae40f558f  docs/PROVENANCE.md
200f0daa280477d2206d0bec2d0fe38bbc9f6733  docs/ROADMAP.md
b8242a001874a4caad68b639b10cab543abcb062  docs/SECRETS_MAP.md
69f638cb35dc20fcf9a2cd379d763dbf470ba4fc  docs/adr/0004-shared-core-licensing-boundary.md
65a92f3991c15548135c64301a472f9eb793cab6  docs/specs/AI_AND_COSTS.md
038d48717ee1eaffbd7cb70d84bf4e2f7415a281  docs/specs/AI_STUDY_TOOLS.md
d7fe050fb6d536611dbec39c631757c937a26cd6  docs/specs/DATA_MODEL.md
0c3bce5226c96f68e6d1031627b221c8584699f6  docs/specs/EDITOR.md
1f218d23247ddf432484db3a254acf36f99ca6af  docs/specs/ENTITLEMENTS.md
ce50c723002013153e11df4514300394cbf9fc11  docs/specs/FLASHCARDS.md
1b9a90fb0783285576d5847dd6f9563dada31644  docs/specs/OWNER_GUIDES_OUTLINE.md
041a9b5a09eb514e1a056b274a470531f5dcbf3d  docs/specs/PRIVACY.md
941168e5648b33ca67b5c22a6f31710041e98930  docs/specs/READ_ALOUD.md
4f5b682d6260056ea3e45fabf6ea7165d0ffd775  docs/specs/RECOVERY_AND_MIGRATION.md
d8d6468e66b3a1e9466b898f4de34efaebe47455  docs/specs/RELEASE_TEST_MATRIX.md
4b52d5e5aa0692ba6ea9f549480367a2f7d28210  docs/specs/SECURITY.md
34fa57d9c6094624b1a3772a30a0dbf85d8214f1  docs/specs/SHORTCUTS.md
89cf48a1a6c5a96b57ec44bc230c859255b78668  docs/specs/SYNC_CONTRACT.md
70cf1e60d42adcc2890a9197fa13bca2d3d5e2ea  docs/specs/prompts/INTERACTIVE_PAGE_PROMPT.md
```

SHA-256 over these lines: `eaa720cfabab9de3be7d1bde6fc9f626ba466aaca819932d3d66c6867a275fba`

### 13.1 Earlier findings

| Finding | Result | Remark |
|---|---|---|
| B1 speech engine | **RESOLVED** | Facts corrected and confirmed at the source and in the test log. Two clear cases: Supertonic with the current runtime, or Piper with `libpiper` (GPL, only in `tabula-speech`). ADR-0004, ARCHITECTURE and SECURITY leave the choice to the spike |
| B2 quiz attempts | **RESOLVED** | sync in FLASHCARDS, TOOLS, DATA_MODEL, SYNC_CONTRACT and PRIVACY; two-device test added |
| B3 mind map, block names | **RESOLVED** | nested list inside `mindMapBlock` everywhere; `quizBlock`, `aiPageBlock`, `audioBlock`, `image`; no old block name is left. `quiz` remains only as the name of the data record, which is right |
| B4 PLAN acceptance | **RESOLVED** | acceptance and evidence for M1, M2, M3. The short "Closes when" cells and the test map are still old (T3) |
| S1 attribute list | **RESOLVED** | |
| S2 prompt against parser | **PARTLY** | the parser is now tolerant, the prompt file still says the opposite (T1) |
| S3 re-check signs only verified pages | **RESOLVED** | in all four documents, with tests |
| S4 `media-src` | **RESOLVED** | |
| S5, section 7 controls | **RESOLVED** | rotation, leaked key, re-check, messages, look-alikes, freeze limits |
| S6 refund ceiling | **RESOLVED** | same figure in AI_AND_COSTS, TOOLS and ENTITLEMENTS; honest text above the limit |
| S7 cached confirmation | **RESOLVED** | taking it back is in ENTITLEMENTS, missing in PRIVACY and SECURITY (T2) |
| S8 PLAN provider rows | **PARTLY** | T3 |
| S9 PLAN workstreams | **PARTLY** | T3 |
| S10 old status lines | **NOT RESOLVED** | T4 |
| S11 DESIGN_PROPOSAL | **NOT RESOLVED** | needed before the visual checkpoint, not for this commit |
| S12, S13 | **RESOLVED** | |
| Section 5, Smarter Ultra only | **RESOLVED** | every listed place in the specifications changed, tests T8c and T28 included. `DECISIONS.md`:58 has no pointer to the later row. No "counts as 3" is left |
| Section 10, missing items | **RESOLVED** | manifest, commands, interruptions, errors, updates, language list, acceptance |

### 13.2 The authors' open notes

| Question | Judgement |
|---|---|
| Second download host | **Consistent.** The original Piper files are now used unconverted, and the converted Supertonic set falls back to the pinned revision of the same conversion. Both hosts therefore serve identical files, and a wrong hash is refused. READ_ALOUD, PRIVACY and SECURITY agree |
| `libpiper` on Windows ARM64 | The fact is right: its build script fetches only the x64 runtime for Windows. It is marked UNVERIFIED and is the first spike proof, and ARCHITECTURE risk 12 names ARM64. **The consequence is not stated** (T5) |
| Taking back the 18+ confirmation | add it to PRIVACY and SECURITY (T2) |
| Ceiling figure in TOOLS §9 | present and equal |

### 13.3 Remaining and new findings — SHOULD FIX

| # | File, section | Problem | Fix |
|---|---|---|---|
| T1 | `prompts/INTERACTIVE_PAGE_PROMPT.md`:136, 196, 17, 153, 175 | Line 196 ("anything not on the list fails the check") contradicts TOOLS §5.1, where harmless items are unwrapped or dropped. Line 17 fixes the language from the account, while TOOLS lets the student change it. The notes on `data-correct` and on the colour scheme are unchanged | 196: "Dangerous items fail the check; harmless unlisted ones are removed." 17: "preset from the account, changeable in the preview". 153: "one option, or several if the question says so". 175: the app sets light or dark. Line 136 may stay as a strict instruction to the model, or say "removed or rejected" |
| T2 | `PRIVACY.md` §3, `SECURITY.md` §9 | The PROPOSED right to take the confirmation back exists only in ENTITLEMENTS | One row each: "Take back: Settings; the server deletes the confirmation and date; Google-backed features lock at once; results already made stay" |
| T3 | `PLAN.md` | §2 "Closes when" and outcomes of M2 and M3, and §10, do not mention the new work. "AI provider account" (§7 introduction, §11) duplicates the row for several providers, and "about US$20 each" differs from $30, $15 and $20. Owned paths are still missing: editor blocks and store for P6, `src-tauri` for P10, the function path for B11. B9 still claims the age gate that B3 and B10 now own | as in section 9 |
| T4 | `PLAN.md`:3, 241; `EDITOR.md`:3 and §1; `KNOWN_ISSUES.md` KI-1 to KI-3 | approval and CRDT choice still "pending"; issues addressed in SYNC_CONTRACT still open without remark | update |
| T5 | `READ_ALOUD.md` §5, §8 | No statement of what happens if the Piper route fails on Windows ARM64, a locked target | "If `libpiper` cannot be built for ARM64: use Supertonic there, or ship without read-aloud on ARM64; owner decides before the voice choice is final." Tell the owner before they choose by ear |
| T6 | `READ_ALOUD.md`:4–5; `RELEASE_TEST_MATRIX.md`:51 | the label line appears twice; the matrix still estimates 100–500 MB, although about 400–610 MB was measured | delete the second line; use the measured figure |

**Notes.** READ_ALOUD points to files under `.work/`, which readers of the public repository do not have; move the hashes into the manifest when it is made. In EDITOR and DATA_MODEL, say that `sourceBlockIds` sits on **each list item** of a mind map, because TOOLS promises a source per node.

### 13.4 Leftovers and public wording

Old state: "AI provider account" in `PLAN.md` §7 and §11; `P1_OWNER_SUMMARY.md`:72–73 (historical). No €4.99, 3M or system-voice rule is left as a current statement.

Public wording: `PROJECT_STATE.md`:63, `PLAN.md` §14, `AI_STUDY_TOOLS.md` §2 and `READ_ALOUD.md` are neutral now. Remaining side remarks, file and line only: `docs/DECISIONS.md`:59, 62, 65. General, may stay: `docs/PROJECT_STATE.md`:26. The six passages of the earlier review are still replaced.

### 13.5 Arithmetic

Recomputed and right: Pro worst month $0.37 (five × $0.0739); €4.16 a year; 4.2 years for lifetime Pro; 9M = $1.49 = €1.39 = 24% / 37%; 11M = $1.82 = €1.70 = 29% / 45%; two allowances €2.79, 48%, with maximum refunds €3.40, 59%; 13 calendar months 40%, with refunds 49%; the changed rows of the operating-cost table, including €28 / €92 / €425 for the mix.

### 13.6 Checks

`linkcheck.sh`: no dead links; the links of the prompt file resolve. Not checked: sound, any build, `libpiper` on any platform, the measured speed and memory (read from the test record, not repeated).
