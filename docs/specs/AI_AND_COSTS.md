# Server AI, storage and operating costs

Status: planning specification, revised 2026-12-30 for the owner decisions in [DECISIONS.md](../DECISIONS.md). Nothing implemented, no paid test run. Not legal, tax or financial advice. Related: [ENTITLEMENTS.md](ENTITLEMENTS.md), [PRIVACY.md](PRIVACY.md), [SECURITY.md](SECURITY.md).

**[AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) ("TOOLS" below) is the detailed source** for the features, model prices, unit weights, speech and image providers, and AI-written pages. This file holds the shared accounting, limits, disclosure and cost rules.

Labels: **VERIFIED** (page read 2026-12-29 or 2026-12-30, source in section 12), **SECONDARY** (search text or third party), **ESTIMATE**, **UNVERIFIED**, **PROPOSED** (not fixed by the owner). USD unless marked €. €1 = $1.0662 (ECB, 2026-12-29, VERIFIED).

## 1. Providers

### 1.1 Text model tiers (owner decision, 2026-12-30)

| Tier | Model | Used for | Chosen by |
|---|---|---|---|
| **Normal** (default) | Mistral Small 4, EU endpoint | flashcards, mind map, summary | server, from a fixed table by task |
| **Normal**, harder tasks | Mistral Large 4, EU endpoint | quiz, learning page, audio script, infographic brief | same |
| **Smarter** (toggle, off by default, **Ultra only**) | `claude-sonnet-5-6` or `gpt-6.2-sol`. PROPOSED first: Sonnet | any AI text task, on request of an Ultra user | student; the server picks which of the two |

Prices: TOOLS §3.1. Smarter uses more of the allowance and always shows its disclaimer before sending (section 6). If a Smarter model is unavailable, the app offers Normal; it never switches by itself. **Pro always runs on Normal** and sees the toggle marked "Ultra" (owner decision, 2026-12-30).

**Quality, Slovak and latency are not MEASURED for any of these models.** The evaluation in 1.4 decides which tasks Small may keep and which Smarter model comes first.

### 1.2 Data and age terms of the text providers (VERIFIED unless marked)

| | Mistral | Anthropic | OpenAI |
|---|---|---|---|
| Processing in the EU | EU regional endpoint, +10% | none first-party (US or global) | Europe project only for eligible organisations, +10% |
| Training on API data | opt-out control exists; must be checked in the console | not without permission | not unless opted in |
| Retention | logs 30 days (SECONDARY); zero retention on request, may be refused | deleted within 30 days; flagged content longer | abuse logs up to 30 days; zero retention needs approval |
| Users under 18 | only with legally adequate consent of a parent or guardian; no personal data of children under 13 or below the digital consent age | allowed with safeguards: age verification, moderation, monitoring, AI disclosure, public compliance statement | allowed with parent or guardian consent; no under-13 data without zero retention |

### 1.3 Speech, images, switches and the age condition

| Topic | Rule |
|---|---|
| Speech (audio) | PROPOSED: Google Gemini TTS if the test shows it is clearly better, otherwise Azure neural voices. TOOLS §6 |
| Images (infographics) | PROPOSED: decided by the image test. TOOLS §7 |
| Provider switch | one server-side on/off flag per provider, read on every request, so a provider can be switched off without an app update. Open jobs on it are released, not charged |
| Fallback | every Google-backed feature keeps a built and tested non-Google fallback. The preview names the provider in use |
| 18+ confirmation | asked at registration. Without it the account works, but **Google-backed features stay locked** until the user confirms (owner decision) |
| Other providers | the server enforces each provider's own condition. Whether users without the confirmation get a guardian-consent step or no server AI is **OPEN** (TOOLS choice 7) |

Speech and image providers' retention is UNVERIFIED and must be read before launch.

### 1.4 Paid evaluations (not run)

| Evaluation | Content | Cap | Status |
|---|---|---|---|
| **Text** | 60 synthetic school texts (12 languages × 5 subjects, half small, half large): cards on Small and quizzes on Large, 2 runs each; the same quizzes once on each Smarter model; learning pages from 10 note sets on Large, Sonnet and Sol. About $19 in tokens (ESTIMATE) | **$30** | $20 accepted with P1 for the narrower test; the increase is PROPOSED |
| **Speech and image** (two separate runs) | speech: Gemini against Azure, two voices, joined parts, Slovak. Images: TOOLS §7 | **$15 and $20** | PROPOSED |

Text pass line (PROPOSED): at least 98% valid structure, at most 2% wrong cards or questions, at least 80% kept by a Slovak-speaking reviewer, p95 under 30 s for a large card batch. Also measured: errors against the source, language and diacritics, duplicates, real token counts per provider, median time. No student data in any test.

## 2. Cost per generation

Assumptions (ESTIMATE): 2.5 tokens per word; 800 tokens of instructions; 120 output tokens per card; extra reasoning 500 (small) or 2,000 (large). No caching, batching or retries.

`cost = input × Pin/1,000,000 + output × Pout/1,000,000`

| Same card-sized request on each model | Input | Output | Small 4 EU | Large 4 EU | Sonnet 5.6 | GPT-6.2 Sol EU |
|---|---|---|---|---|---|---|
| Small: 1,000 words, 10 cards | 3,300 | 1,700 | $0.0017 | $0.0065 | $0.0236 | $0.0260 |
| Large: 8,000 words, 40 cards | 20,800 | 6,800 | $0.0079 | $0.0317 | $0.1096 | $0.1206 |
| Largest allowed request | 60,000 | 12,000 | $0.0178 | $0.0739 | $0.2400 | $0.2640 |

Quiz, summary, mind map, page, audio and infographic: cost and units per item in TOOLS §9.

| Per user and month (ESTIMATE) | Contents | Cost |
|---|---|---|
| Pro typical | five flashcard sets on Small, three small and two large | about $0.02 |
| Pro worst case | five largest flashcard requests on Small | about $0.09 |
| Ultra typical | TOOLS §9, 5.1M units | about $0.85 |
| Ultra, whole allowance | all 12M units charged | $1.98 |
| Ultra, true ceiling | 12M plus the 2M units that page refunds can give back (section 5); failed requests come on top | **$2.31** |

## 3. What is a billable generation

**One generation = one confirmed request that delivers one usable result** (a card set, quiz, summary, mind map, page, script, recording, brief or image). Size does not matter for Pro. Ultra pays for the size.

- **Pro: flashcard sets only** (owner decision, 2026-12-31). Every request counts 1 of the five and runs on the Normal model.
- **Ultra**: counts units. Weights per model, per delivered minute of audio and per image are PROPOSED in TOOLS §3.2; for Small they are 1 per input token and 4 per output token. Tokens are the provider's reported usage (input includes our instructions, output includes reasoning). A published weight never gets worse within a month.
- **Ultra only**: AI quiz, summary, mind map, learning page, audio, infographic, lesson notes and the Smarter option. They draw units from the same allowance as every other tool; no tool has a monthly count of its own (owner decision, 2026-12-31).
- **Audio and infographics are two requests**: write the script or brief, then speak or draw it. Each has its own preview, reservation and charge; **the cost of both is shown before the first, which is refused if the allowance cannot cover both** (TOOLS §3.4).
- **Usable** cards and quizzes: valid items number at least half of those requested, and at least 3. If fewer pass, the student keeps them **free**. Rules for the other tools: TOOLS §3.4.
- Cards and questions that can be requested are limited by source length (1 per 40 words, PROPOSED), so short texts cannot be used to provoke free results.
- **A page that passed the server check but fails the app's check is our defect**: the app reports it and the server refunds it, automatically up to 2M units per account and month, above that after a check (ENTITLEMENTS, section 5).

### 3.1 Reservation

**A reservation is made only when the student presses Send or Generate.** Opening a preview or editing a script or brief holds nothing.

`reserve (Ultra) = 1.1 × counted input × input weight, rounded up + output limit × output weight`. Speech reserves the length of the **approved script**, at most 10 minutes (TOOLS §3.2), an image its price in units, rounded up. Input is counted with the chosen provider's tokenizer. For cards, `output limit = min(12,000, 1,000 + 250 × cards)`; every other tool has its own fixed cap. Pro reserves 1.

Cards on Small (weights 1 and 4):

| | Counted input | Output limit | Reserved | Actually used | Returned |
|---|---|---|---|---|---|
| Small, 10 cards | 3,300 | 3,500 | 17,630 | 10,100 | 7,530 |
| Large, 40 cards | 20,800 | 11,000 | 66,880 | 48,000 | 18,880 |

The provider call carries the output limit, so usage cannot pass the reservation because of output. If the input count was too low, **the user pays at most the reservation**; Tabula absorbs the rest and logs it.

### 3.2 Worked examples

Start of each row: Pro 5 of 5; Ultra 12,000,000 units (the allowance). Rows use cards on Small unless stated.

| # | Situation | Pro after | Ultra after | Rule |
|---|---|---|---|---|
| 1 | Small batch, 10 cards delivered | 4 | 11,989,900 | charged 10,100 |
| 2 | Large batch, 40 cards delivered | 4 | 11,952,000 | charged 48,000 |
| 3 | Large batch, then "Generate again" on the same text | 3 | 11,904,000 | regeneration is a new request, shown before it starts |
| 4 | Edit, reject or delete cards afterwards | 4 | as row 1 | no cost and no refund |
| 5 | Cancel in the preview | 5 | 12,000,000 | nothing was sent |
| 6 | Cancel after sending, before the provider call starts | 5 | 12,000,000 | released |
| 7 | Cancel after the provider call starts | 4 | actual usage | text already sent and paid for. The job finishes and the result waits up to 24 h. Button text: "Stop waiting. Your result will still arrive and count." |
| 8 | Partial: 25 of 40 cards valid | 4 | actual usage, e.g. 11,959,200 (20,800 + 4 × 5,000) | at least half: counted |
| 9 | Partial: 12 of 40 valid | 5 | 12,000,000 | under half: the 12 cards are free |
| 10 | Unusable: broken structure, wrong language, refusal, 0 cards | 5 | 12,000,000 | one automatic repair attempt at our cost, then released |
| 11 | Cards are valid but the student dislikes them | 4 | charged | not refunded automatically; "Report a mistake" goes to quality review. The owner can add a manual credit |
| 12 | Provider down, timeout, our crash | 5 | 12,000,000 | released at once, or when the reservation expires (3.3) |
| 13 | Result arrives after row 12 released it | 5 | 12,000,000 | delivered free |
| 14 | Network drops, app retries with the **same** request ID | 4 | charged once | returns the same job and result |
| 15 | Two devices press Generate at the same time (different IDs), both succeed | 3 | two charges | both are real requests |
| 16 | Same, but Pro has 1 left | 0, second refused | n/a | atomic reservation |
| 17 | Ultra has 40,000 left, large batch wanted | n/a | 40,000 | refused before sending: "This needs up to 66,880 units and you have 40,000. Your allowance renews on 1 February." Ways out shown with it: less text, fewer cards, or cards made on this computer |
| 18 | Small batch with **Smarter** (Sonnet, weights 14 and 67) | n/a | 11,839,900 | charged 160,100 |
| 19 | Pro asks for **Smarter** or for any AI tool except flashcards, for example with a changed app | 5 | n/a | refused before sending, nothing reserved |
| 20 | Audio: script written, then the student stops | n/a | about 11.84M | only the script (about 0.16M) is charged; the text is kept |
| 21 | Audio: 5 minutes, script and speech | n/a | about 11.0M | about 0.99M in two charges |
| 22 | Page passes the server check, the app cannot show it | n/a | 12,000,000 | charged, then refunded once |
| 23 | Provider switched off while a job is open | 5 | 12,000,000 | released |

Running balance with overlap (Ultra, 100,000 units left): job A reserves 66,880, so 33,120 is available. Job B (small) reserves 17,630, so 15,490 is available. A commits 48,000: available 34,370. B fails and releases: available **52,000** = 100,000 − 48,000. Correct in any finishing order.

### 3.3 Reconciliation

| Check | When | Action |
|---|---|---|
| `reserved` equals the sum of open reservations; `used` equals the sum of committed ones | hourly | correct from the reservation records, log, alert the owner if a difference was found |
| Expired open reservation. PROPOSED expiry: text 10 minutes, image 15, page and audio 30 | every minute | release |
| Our summed tokens against the provider's usage report | daily | alert above 2% difference; **never bill the user later** |
| Crash after the provider answered, before commit | at sweep | saved result: commit and deliver; no saved result: release |

Idempotency: the app creates a random request ID **before** sending and saves it with the draft. The server keeps the ID, content fingerprint and outcome with the usage record, and the result for 24 hours. Same ID and content: same result. Same ID, other content: error. Same ID after a release: status `released`, any free cards, no new job and no charge; "Try again" uses a new ID (ENTITLEMENTS, section 5). Generated results, audio and images included, are deleted from the server when the app confirms receipt, or after 24 hours. *This 24-hour result copy is listed in [PRIVACY.md](PRIVACY.md); the source text itself is not stored.*

## 4. Limits (all PROPOSED)

| Limit | Value | Reason |
|---|---|---|
| Text per request | 60,000 input tokens in total, about 24,000 words | keeps a 12,000-token answer under $0.08 on Normal and $0.27 on Smarter |
| Files a student may select as source | 5 files, 20 MB each, 50 pages in total | matches "selected material", not a whole notebook |
| What is sent from a file | only the **text extracted on the device**. The file itself is never sent to server AI | less data leaves, predictable cost |
| Photos and scans | not usable for server AI in v1 | image token cost and quality UNVERIFIED; large privacy effect |
| Cards or questions per request | 5 to 40, default 20, at most 1 per 40 words | |
| Output | 12,000 tokens hard limit; learning pages have their own cap, starting guess 30,000 (TOOLS §5) | |
| **Monthly use, Ultra** | **the one allowance in units (section 5), nothing else**: no count per tool | owner decision, 2026-12-31: students spend their allowance as they like. All other rows here are safety bounds for a single request, or protect against abuse and provider rate limits; none is a quota |
| Audio length | at most 10 minutes per episode, worked out from the approved script (9,000 characters); a longer script is not sent | speech is the dearest item; a script edited longer must not be spoken at our cost |
| Running at once | Pro 1, Ultra 2 | |
| Rate | 10 per hour, 30 per day per user | |
| Free failures | after 10 uncharged results in a day, **or uncharged work worth 2M units (about $0.33)**, whichever comes first, server AI pauses for that user until 00:00 UTC | stops loops and probing, also with dear items. An abuse rule, not a quota: nothing is taken from the allowance |
| Total spend guard | alert at 50% and 80%, stop at 100% of a daily budget; start at **$5 a day** and **$50 a month** summed over all providers, plus a cap in each provider's console | an error cannot create a large bill. $50 is reached by about 25 users who spend all 12M units (21 at the true ceiling), or 58 typical ones: **raise it as Ultra grows**. When hit: "AI features are paused for now. Tools on this computer still work." Nobody is charged |
| Wait time | 120 s, then failure. Pages and audio run as background jobs within their expiry time instead | Edge Functions answer within 150 s and run up to 400 s on the paid plan (VERIFIED) |
| Reset | 1st of the month, 00:00 UTC | see ENTITLEMENTS, section 5 |
| Rollover | none | |

Other abuse controls: verified email, server-side plan check, no quota from client data, source text treated as data rather than instructions, output accepted only in the fixed shape of the tool, learning pages only through the allow-list parser (TOOLS §5), no free-form chat, no request bodies in logs.

## 5. Ultra price and allowance

**Price (owner decision, 2026-12-30): €7.99 a month or €60 a year. No lifetime Ultra. Allowance (owner decision, 2026-12-31): 12,000,000 units a month**, for both prices.

`net(P) = P/1.23 − (0.015 P + 0.25) − 0.007 P − T`, where T is 0.005 P (Stripe Tax) or 0.035 P (Managed Payments). It uses 23% Slovak VAT, a standard EEA card and Billing fees (rates VERIFIED). Whether VAT applies at all is a question for an accountant.

`AI cost of charged units = units × $0.165 / 1,000,000` at most, because every weight is derived from price (TOOLS §3.2). **Refunds and failed requests come on top.**

| Plan | Net per month, Stripe Tax / Managed | 12M charged units, €1.86, as a share of the lower net |
|---|---|---|
| €7.99 a month | €6.03 / €5.79 | **32%** |
| €60 a year | €3.91 / €3.76 | **49%** |

**True monthly ceiling:** a refunded page has already cost us money, and automatic refunds can return up to 2M units a month. So one user can cause at most **14M units: $2.31, €2.17, 37% / 58%** of the lower net, plus failed requests, which are not charged. For those section 8 adds 20%, and the daily limit on free failures and the spend guard bound them.

Both billing periods get the **same monthly allowance**; a yearly plan does not get 12 months at once. Typical use (ESTIMATE) is 5.1M units, €0.79. Income tax, contributions and accounting are **not** in these figures.

A single paid month that spans two calendar months can use two allowances: €3.71, 64% of €5.79; with maximum refunds in both months €4.33, 75%. A year that starts mid-month touches 13 calendar months: 54% of the yearly net instead of 49% (62% with maximum refunds). Counting by billing month would avoid both (ENTITLEMENTS choice 2).

Show users the exact unit balance, with examples of what 12M buys (TOOLS §9), marked as approximations. There is no count per tool (owner decision, 2026-12-31), and none is needed for the cost: 12M **charged** units cost at most $1.98 whatever they are spent on; refunds and failures come on top (above).

### 5.1 What Ultra costs to run and what is left

Per user and month, in euros. One unit costs at most $0.000000165 (TOOLS §3.2). Dollars are divided by **1.0662** (ECB, 2026-12-29, the rate of this document; on 2026-12-30 it was 1.0597 [a], which makes the AI cost 0.6% higher).

**1. AI cost**

| Use | Units | Sum | Cost |
|---|---|---|---|
| Typical (ESTIMATE) | 5.1M | 5.1 × $0.165 = $0.84 ÷ 1.0662 | **€0.79** |
| Whole allowance | 12M | 12 × $0.165 = $1.98 ÷ 1.0662 | **€1.86** |
| True ceiling, with the most refunds | 14M | 14 × $0.165 = $2.31 ÷ 1.0662 | **€2.17** |

**2. Payment fees** (Stripe's public Slovak price list [b]): cards of the European Economic Area 1.5% + €0.25, subscriptions 0.7%; where tax must be calculated, 0.5% more. The fixed €0.25 is paid once per payment, so once a year on the yearly price.

**3. VAT: two cases.** Whether VAT must be charged is a question for the accountant. With VAT, it is inside the price at the Slovak standard rate of **23%** [c]: price − price ÷ 1.23. For information: under the EU's one-stop-shop rules, customers in other EU countries are charged their own country's rate, with an exception for small sellers below €10,000 a year [d].

| Per month | €7.99 a month, no VAT | €7.99 a month, VAT inside | €60 a year, no VAT | €60 a year, VAT inside |
|---|---|---|---|---|
| Price | 7.99 | 7.99 | 60 ÷ 12 = 5.00 | 5.00 |
| − VAT | 0 | 1.49 | 0 | 0.93 |
| − fees, percentage part | 2.2% = 0.18 | 2.7% = 0.22 | 2.2% = 0.11 | 2.7% = 0.13 |
| − fees, fixed part | 0.25 | 0.25 | 0.25 ÷ 12 = 0.02 | 0.02 |
| **= before AI** | **7.56** | **6.03** | **4.87** | **3.91** |

**4. What is left** (after AI; margin = share of the price; markup = price ÷ AI cost)

| Use | €7.99, no VAT | €7.99, VAT inside | Markup | €60 a year, no VAT | €60 a year, VAT inside | Markup |
|---|---|---|---|---|---|---|
| Typical | **€6.77**, 85% | **€5.24**, 66% | 10.1× | **€4.08**, 82% | **€3.12**, 62% | 6.3× |
| Whole allowance | **€5.71**, 71% | **€4.17**, 52% | 4.3× | **€3.01**, 60% | **€2.05**, 41% | 2.7× |
| True ceiling | **€5.40**, 68% | **€3.86**, 48% | 3.7× | **€2.70**, 54% | **€1.74**, 35% | 2.3× |

Calculated without rounding in between, so the last digit can differ by one cent. If Stripe also acted as the seller and handled the VAT (Managed Payments, 3.5% [b] instead of the 0.5%), €0.24 a month less would be left on the monthly price and €0.15 on the yearly one.

**"Markup" here means the price divided by the AI cost**, nothing else: for typical use on the monthly plan the price is about ten times the AI cost.

**Without VAT registration, VAT charged on services bought from abroad could raise the AI cost by up to 23%**: in the "no VAT" columns €0.18 less at typical use, €0.43 at the whole allowance, €0.50 at the ceiling. No case turns negative. This too is a question for the accountant.

**In plain words:** no Ultra user makes a loss on AI alone, not even at the ceiling. The weakest case is a yearly customer who uses everything, with VAT: €1.74 a month.

**Not in these figures**

- the back-end: Supabase's paid plan from $25 a month for the whole app [e], plus usage (section 8). The owner has a three-month free trial of that plan (owner's information). One paid plan needs about five typical monthly Ultra customers with VAT, or four without;
- storage and transfer of synced files (section 9), for paying and for free users;
- hosting of the voice, dictionary and speech-recognition packs (planned on free GitHub releases);
- code signing and developer programmes, for example Apple's yearly fee ([PLAN.md](../PLAN.md));
- failed AI requests that are not charged (section 8 adds 20%), refunds of the price and chargebacks;
- dearer cards: premium cards from the EEA cost 2.8% instead of 1.5% [b];
- income tax, contributions, accounting, and the owner's time.

**Pro, the same sum:** at the planned mobile price of €1.99 a month (UNVERIFIED, not on sale; ENTITLEMENTS §8), with VAT inside and a 15% store commission (Apple's small-business rate [f]; Google in Europe 10% + 5% for its billing [g]), 1.99 ÷ 1.23 × 0.85 = €1.38 is left before AI and about **€1.36** after typical AI use (€0.02), 68% of the price.

Read 2026-12-31: [a] [ECB rates](https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml) · [b] [Stripe prices, Slovakia](https://stripe.com/en-sk/pricing), [Billing](https://stripe.com/en-sk/billing/pricing) · [c] [VAT Act 222/2004, § 27](https://static.slov-lex.sk/static/SK/ZZ/2004/222/20270101.html) · [d] [One Stop Shop](https://europa.eu/youreurope/business/taxation/vat/one-stop-shop/index_en.htm), [cross-border VAT](https://europa.eu/youreurope/business/taxation/vat/cross-border-vat/index_en.htm) · [e] [Supabase](https://supabase.com/pricing) · [f] [Apple](https://developer.apple.com/app-store/small-business-program/) · [g] [Google Play](https://support.google.com/googleplay/android-developer/answer/112622)

## 6. Disclosure before sending

Shown every time, before anything leaves the device. The preview itself cannot be switched off.

| Element | Text or content |
|---|---|
| Title | one whole sentence per tool, for example "Send this text to make a quiz?" |
| Material | the exact text, page by page, with checkboxes; for a selected file: its extracted text, headed by file name and pages for orientation, and "The file itself isn't sent, only this text." For a learning page also school level, subject, topic and goal. For audio and infographics the second step shows the exact script or brief |
| Destination | "It goes to Tabula's server and then to {provider}, processed in {region}." The second step of audio and infographics names its own provider |
| Kept | "{Provider} may keep it for up to {n} days to prevent misuse. It isn't used to train their models." Show only what the signed terms and settings support |
| Warning | "Don't include private information about you or other people." |
| Not sent | "Your name, email, timetable, grades, absences and other notes are not sent." |
| Cost | Pro (flashcards): "Uses 1 of your 5 AI flashcard sets. {n} left." Ultra: "Uses up to {x} units, usually less. {y} left." Podcast and infographic: the cost of both steps, before the first (TOOLS §3.4) |
| **Not enough units** (one text for every tool) | "This needs up to {x} units and you have {y}. Your allowance renews on {date}." Send is off, nothing is sent or charged. Below it the ways out that fit the tool, for example less text, Normal instead of Smarter, or the version made on this computer |
| Smarter disclaimer | Ultra only: "Smarter uses a stronger model. It takes up to {x} units, about {n} times Normal.", then provider, region and "It can still make mistakes." Full text: TOOLS §3.1 |
| Buttons | "Send" / "Make it on this computer" (only where an on-device option exists) / "Cancel", equal weight |

Our server also uses the login token, plan and language to handle the request; the provider gets instructions, language, requested size, the text and, for a page, the fields shown above, not the user's identity. Results are marked as AI-made and "Check this before you learn from it."

**On-device tools** (flashcard extraction, quiz from cards, mind map from headings, outline, review) never open this dialog and send nothing. They stay available on every plan, offline, at zero balance and when the provider fails. The app may **offer** the other route; it never switches by itself in either direction.

## 7. Bring your own key (BYOK): NOT in scope

Document only. No interface, setting or code without separate owner approval.

| Topic | Notes |
|---|---|
| Route A: app → provider directly | key stays on the device; Tabula never sees text or key. Needs provider origins in the security policy and an adapter per provider. The only route worth considering |
| Route B: through Tabula's server | server handles a user's secret key: more risk, no benefit. Not advised |
| Provider permission | UNVERIFIED for this flow. Mistral's terms forbid transferring API keys to third parties and giving third parties access without approval (VERIFIED), which also speaks against route B. Get written confirmation per provider |
| Minors | provider accounts usually have their own age terms (UNVERIFIED); would probably need to be adults-only |
| Privacy | the student becomes the provider's direct customer; Tabula's agreement and retention terms do not apply. Must be said plainly |
| Cost | the student pays the provider; Tabula cannot cap it |
| Quota | does not use or add to Pro or Ultra. Whether Free users may use it is a plan question for the owner |
| Storage | OS keychain only, never synced, logged, exported or in backups; delete button |

## 8. Operating costs

Separate from development spend. Excludes: tools used to build the app, domain, store developer accounts, code signing, accounting, taxes, payment fees (already inside "net").

### 8.1 Assumptions (all ESTIMATE)

| Item | Typical | Heavy | 90/10 mix |
|---|---|---|---|
| Active users (MAU) | 30% of registered | same | same |
| Paying | 4% of MAU Pro, 1% of MAU Ultra | same | same |
| Database per registered user: rows, note operations, snapshots, ×1.5 for indexes | 3 MB | 30 MB | 5.7 MB |
| Files per registered user | 50 MB | 500 MB (allowance full) | 95 MB |
| Egress per MAU: database + 20% of files | 13 MB | 130 MB | 24.7 MB |
| Realtime messages per MAU | 200 | 2,000 | 380 |
| Edge calls per MAU | 100 | 1,000 | 190 |
| Peak connections | 10% of MAU | same | same |
| Emails: 2 per MAU (heavy 4) + 10% of registered | | | |
| AI per payer | Pro $0.02, Ultra $0.85 | Pro $0.09, Ultra $1.98 (all of 12M) | weighted |
| AI failures, repairs and page refunds | +20% | +20% | +20% |

Sizes are guesses until M1 produces real notes. Compute size is not load-tested.

### 8.2 Formula (prices VERIFIED, supabase.com/pricing)

```
infrastructure = 25 + (compute − 10)
  + 0.125  × max(0, databaseGB − 8)
  + 0.0213 × max(0, filesGB − 100)
  + 0.09   × max(0, egressGB − 250)
  + 2.50   × max(0, messages − 5M) / 1M
  + 10     × ceil(max(0, connections − 500) / 1000)
  + 2      × max(0, edge calls − 2M) / 1M
AI    = 1.2 × (Pro users × Pro cost + Ultra users × Ultra cost)
email = max(0, emails − 300) / 1000 × €0.25        (Scaleway, SECONDARY)
```

1 GB = 1000 MB. Compute per month: Micro $10, Small $15, Medium $60, Large about $110 (Large UNVERIFIED). MAU cost is $0 up to 100,000.

### 8.3 Result, USD per month (ESTIMATE)

| Registered | Active | Pro / Ultra | Scenario | DB / files / egress GB | Infrastructure | AI | Email | **Total** |
|---|---|---|---|---|---|---|---|---|
| 1,000 | 300 | 12 / 3 | typical | 3 / 50 / 4 | 25 | 3.3 | 0.1 | **$28** |
| | | | mix | 6 / 95 / 7 | 25 | 3.9 | 0.1 | **$29** |
| | | | heavy | 30 / 500 / 39 | 41 | 8.4 | 0.3 | **$50** |
| 10,000 | 3,000 | 120 / 30 | typical | 30 / 500 / 39 | 41 | 33.5 | 1.8 | **$76** |
| | | | mix | 57 / 950 / 74 | 54 | 38.6 | 1.8 | **$94** |
| | | | heavy | 300 / 5,000 / 390 | 233 | 84.2 | 3.4 | **$321** |
| 50,000 | 15,000 | 600 / 150 | typical | 150 / 2,500 / 195 | 154 | 167 | 9.3 | **$331** |
| | | | mix | 285 / 4,750 / 371 | 233 | 193 | 9.3 | **$435** |
| | | | heavy | 1,500 / 25,000 / 1,950 | 1,093 | 421 | 17.3 | **$1,532** |

Ultra income per month after VAT and fees (Managed Payments figures, before income tax), all on the monthly / all on the yearly price: 3 users €17 / €11, 30 users €174 / €113, 150 users €868 / €564. The mix scenario costs €27, €89 and €408. **So Ultra covers it at 10,000 registered users on either price, but not at 1,000**, if 1% of active users pay. Read-aloud adds no server cost (READ_ALOUD). Pro income is zero until mobile billing exists; while Pro cannot be bought, its AI cost is zero too.

### 8.4 Drivers and free limits

| Rank | Driver | Control |
|---|---|---|
| 1 | Files: $530 of $1,532 in the largest heavy case | allowance, per-file limit, clean-up |
| 2 | AI: $421 there, and **the largest item in the typical case** ($167 of $331) | units, spend guard, provider switches |
| 3 | Database growth from note history: $187 | snapshots and trimming of old operations |
| 4 | Egress $153, compute $100 | download files on demand; measure |

| Supabase Free limit (VERIFIED) | Reached at (typical) |
|---|---|
| Files 1 GB | **20 users** |
| Database 500 MB | about 165 users |
| Egress 5 GB | about 385 active users |
| Users 50,000 | not the limit |
| Backups | none at all; project pauses after 1 week idle |

So the free plan is for development only. **Start the paid plan ($25) before the first real user.** On it, included files run out at about 2,000 registered users and database at about 2,700. Overage needs the spend cap turned off: a deliberate owner decision with alerts first.

| Part | Note |
|---|---|
| Backups | daily, 7 days, included. **Uploaded files are not in database backups** (VERIFIED). Point-in-time recovery adds $100 a month; not proposed at launch |
| Auth | included; Google and Apple sign-in add no Supabase charge in this model |
| Staging | a second free project works if it is used at least weekly; a second paid project adds compute |

**Cannot be priced yet:** real note and history size; compute under real sync load; image or scan input; real speech and image use; support time; accountant; code-signing certificates; cost of a guardian-consent process; Scaleway's current price (page refused access); Supabase price changes; dispute fees in the EU.

## 9. Storage proposals

### 9.1 Allowance and limits (PROPOSED)

| Item | Recommended | Alternative |
|---|---|---|
| Cloud files per account | **500 MB for every signed-in user, any plan** | 1 GB for everyone |
| Cost of a full allowance | $0.0107 per user and month | $0.0213 |
| Per file | **50 MB** | 25 MB |
| Notes, planner data, cards | do not count and are never blocked by a full allowance | — |
| AI pages, audio, infographics | count as page attachments when synced (audio about 2.4–4.8 MB, image 1–4 MB, ESTIMATE) | — |
| Local files | limited only by disk space | — |

Plan-based space is **not** proposed because it would change the locked plan benefits. 500 MB holds about 160 photos of 3 MB (ESTIMATE). Set the bucket limit to 50 MB (Supabase allows much more on the paid plan, VERIFIED).

### 9.2 Behaviour

**Rule: the file on the student's computer is never deleted, moved or changed because a cloud step failed.** Every status is visible on the file itself and in Settings > Storage.

| Case | Behaviour | Message |
|---|---|---|
| Large PDF over 50 MB | kept and opened locally, not uploaded | "This file is over 50 MB, so it stays on this computer only." Actions: Show file / Remove from page |
| Large photo over 5 MB | on import offer a smaller copy, ticked by default, longest side 2,560 px; the file the student picked is not touched. Location data stays in the photo, in the smaller copy and in the cloud too; only a copy sent to AI loses it (lead, 2026-12-31; AI_STUDY_TOOLS §10) | "Make this photo smaller? {a} MB → about {b} MB" |
| Offline | added and opened locally; upload waits | "Waiting for internet" |
| File from another device | downloaded when opened; "Keep on this computer" per subject | "Available online. Download {size}" |
| Same file added twice | one stored copy per account, found by content hash (SHA-256). **Never compared across accounts**, which would reveal who owns a file | none |
| Interrupted transfer | resumable upload in 6 MB parts, for files over 6 MB; upload link lasts 24 h, then restarts (VERIFIED). Hash checked before the file counts as synced; downloads go to a temporary file first | "Upload paused at {n}%. It continues by itself." |
| Missing file (server or disk) | search this computer, then other devices when they next connect | "This file is missing. It may still be on {device}. Open Tabula there to send it again." Actions: Try again / Choose the file / Remove from page |
| Damaged file | keep it, fetch a good copy beside it | "This copy is damaged. We're getting a new one." |
| Low disk space | stop downloads below 1 GB free; note text keeps priority; offer to remove local copies that are **confirmed** in the cloud | "This computer is almost full. New files won't download until there's space." |
| Allowance full | uploads pause, downloads and everything else work | "Your cloud space is full (500 MB). New files stay on this computer. Free up space or keep them here." Actions: Show largest files / Keep here |
| Two devices fill the last space | the server reserves space on the `pending` attachment row; the second device's row gets none and waits | as above |
| Upload straight to storage, past the app | refused by the **storage policy itself**: an insert needs a `pending` attachment row of that user which names this file's hash and holds reserved space. Real size is compared before the file becomes `ready`; files without a row are swept. Rules: [SYNC_CONTRACT.md](SYNC_CONTRACT.md) §2.1 and §11 | none |
| Allowance lowered later | nothing deleted; only new uploads pause | "You're over your cloud space. Your files are safe." |

### 9.3 Retention and clean-up

| Data | Rule (PROPOSED) |
|---|---|
| Deleted page or file | in "Recently deleted" for 30 days, then released; counts toward the allowance until then, with "Empty now" |
| Unreferenced server file | when it is released and when it is deleted is defined only in [SYNC_CONTRACT.md](SYNC_CONTRACT.md) §11 |
| Unfinished upload | removed after 24 h |
| Local unreferenced file | listed in Settings > Storage; removed only on request |
| Inactive or deleted account | as in PRIVACY, section 8 |
| Files lost on the server | cannot be restored from database backups. Devices that hold a copy upload it again; the student's own workspace export is the other route |

## 10. Email delivery

Supabase's built-in email sends 2 messages an hour to team addresses only, so an own provider is required before beta (VERIFIED). With one, the default is 30 an hour: raise it.

| | Recommended: Scaleway TEM | Strongest alternative: Amazon SES, Frankfurt |
|---|---|---|
| Price | €0.25 per 1,000 after 300 free a month (SECONDARY; page returned "forbidden" twice) | $0.10 per 1,000 (VERIFIED) |
| 7,000 / 35,000 emails a month | about €1.70 / €8.70 | about $0.70 / $3.50 |
| Company and data | French, EU | US company, EU region |
| Setup | sender domain records, SMTP login | AWS account, sandbox exit up to about 96 h |
| Risk | newer, less track record (ESTIMATE); default cap 10,000 a month, can be raised (SECONDARY) | more setup, bounce handling |

Before launch: confirm Scaleway's price in its console, then test login codes to Gmail, Outlook and Slovak providers. If codes land in spam or take over a minute, use SES. Resend is the easiest to set up but stores data in the US (VERIFIED).

## 11. Owner choices

| # | Choice | Recommended default | Strongest alternative | If deferred | Latest useful decision |
|---|---|---|---|---|---|
| 1 | First Smarter model, speech and image providers | Sonnet; speech and image decided by the tests (TOOLS choices 1, 2, 6). Normal is decided: Mistral | GPT-6.2 Sol; Azure speech | those parts cannot be built | before M3 AI work |
| 2 | Paid evaluations | text $30, speech $15, images $20 | text only, $20 as accepted | quality and Slovak unknown; audio and infographics wait | before M3 AI work |
| 3 | Users without the 18+ confirmation and non-Google server AI | **open, no recommendation** (TOOLS choice 7) | (a) 18+ unlocks all server AI, or (b) guardian consent | they get no server AI, since no consent step exists | before M3 AI work |
| 4 | Size of the one Ultra allowance | **DECIDED by the owner, 2026-12-31: 12M units a month**, no counts per tool | — | — | done |
| 5 | Limits in section 4 | as proposed | lower: 30,000 tokens, 20 cards | reservation rules not final | before M3 AI work |
| 6 | Spend guard | $5 a day, $50 a month over all providers, raised with Ultra sales | $2 / $20 | do not put a live key in place | before the first live key |
| 7 | "Usable" rule and cancel rule | half of requested, min. 3; cancel after start counts | cancel always free (simpler promise, can be abused) | dialog texts open | before M3 AI work |
| 8 | Photos and scans to the server | not in v1 | allow up to 10 images after measuring | none; text works | after the evaluation |
| 9 | Cloud space and file size | 500 MB each user, 50 MB a file | 1 GB | sync of files blocked, notes unaffected | before M3 storage work |
| 10 | Email provider | Scaleway TEM | Amazon SES Frankfurt | only team addresses can log in | before M3 sign-in tests |
| 11 | BYOK | no | route A, adults only | none | not needed for v1 |
| 12 | Supabase paid plan and spend cap | paid plan before first real user, cap on at first | cap off with alerts from the start | with the cap on, service may stop at a limit | before beta |

## 12. Sources (read 2026-12-29 and 2026-12-30)

Model, speech and image prices: TOOLS §13.

[Mistral prices](https://docs.mistral.ai/inference/pricing) · [Mistral Small 4](https://docs.mistral.ai/models/model-cards/mistral-small-4-0-26-03) · [Mistral terms](https://legal.mistral.ai/terms/commercial-terms-of-service) · [Mistral data controls](https://docs.mistral.ai/admin/monitor-comply/privacy-data-controls) · [Claude prices](https://platform.claude.com/docs/en/about-claude/pricing) · [Claude data residency](https://platform.claude.com/docs/en/manage-claude/data-residency) · [Anthropic guidance for minors](https://support.claude.com/en/articles/9307344-responsible-use-of-anthropic-s-models-guidelines-for-organizations-serving-minors) · [OpenAI services agreement](https://openai.com/policies/services-agreement/) · [Supabase prices](https://supabase.com/pricing) · [Edge limits](https://supabase.com/docs/guides/functions/limits) · [file limits](https://supabase.com/docs/guides/storage/uploads/file-limits) · [resumable uploads](https://supabase.com/docs/guides/storage/uploads/resumable-uploads) · [backups](https://supabase.com/docs/guides/platform/backups) · [auth email](https://supabase.com/docs/guides/auth/auth-smtp) · [Stripe prices, Slovakia](https://stripe.com/en-sk/pricing) · [Billing](https://stripe.com/en-sk/billing/pricing) · [Tax](https://stripe.com/en-sk/tax/pricing) · [Managed Payments fee](https://support.stripe.com/questions/managed-payments-pricing) · [EU VAT rates](https://europa.eu/youreurope/business/taxation/vat/vat-rules-rates/index_en.htm) · [Amazon SES](https://aws.amazon.com/ses/pricing/) · [Resend regions](https://resend.com/docs/dashboard/domains/regions) · [ECB rates](https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml)
