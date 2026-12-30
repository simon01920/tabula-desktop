# Owner guides: outline

Status: outline, revised 2026-12-30 for the owner decisions in [DECISIONS.md](../DECISIONS.md). The full `docs/PAYMENTS_GUIDE.md` and `docs/AI_PROVIDER_GUIDE.md` are M3 deliverables. Related: [ENTITLEMENTS.md](ENTITLEMENTS.md), [AI_AND_COSTS.md](AI_AND_COSTS.md), [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md), [../SECRETS_MAP.md](../SECRETS_MAP.md).

Labels: **VERIFIED** (page read 2026-12-29), **ESTIMATE**, **UNVERIFIED**. Not legal or tax advice.

Writing rules for both guides: for a non-expert; one action per step; "you should now see…" after each step; date every screen description; name the secret, never show a value; mark each step **[Config]** (Claude or the owner can set it up), **[Owner]** (only the account holder) or **[Professional]** (accountant or lawyer).

## 1. PAYMENTS_GUIDE.md

| § | Section | Content | Who |
|---|---|---|---|
| 1 | What you are building | Ultra only, sold on desktop/web. Pro is sold only in the mobile app and is not part of this guide except § 14 | — |
| 2 | **Before you open an account** | questions in the box below; do not go live until answered | Professional |
| 3 | Open the Stripe account | individual / sole proprietor; expected: name, birth date, address, identity check, bank account (IBAN), product and website description, perhaps business and tax numbers. Exact Slovak fields UNVERIFIED: record them during onboarding. A minor needs an adult representative (VERIFIED) | Owner |
| 4 | Secure it | two-step login, recovery codes, restricted keys, who has access | Owner |
| 5 | Test mode first | separate sandbox, test cards, nothing real is charged; staging uses only test keys | Config |
| 6 | Product and prices | one product "Ultra" with **two prices: €7.99 a month and €60 a year**, both recurring, in EUR, VAT included; no one-time or lifetime price; copy both price IDs into the server settings; tax category for AI/software; new price instead of editing an old one | Config |
| 7 | Checkout | created by our server for a signed-in user; opens in the browser; the student picks monthly or yearly; one Ultra per account, whichever price; required texts and consent boxes | Config; texts Professional |
| 8 | Webhooks | one address per environment; needed events only; signing secret in Edge secrets; how to see and resend failed deliveries (automatic retries last up to 3 days in live mode, VERIFIED) | Config |
| 9 | Customer Portal | cancel at period end, change card, invoices; switching between monthly and yearly (proration by Stripe; yearly to monthly at the end of the paid year, PROPOSED; test this setting in the sandbox); no switching to Pro | Config |
| 10 | Failed payments | retries within 14 days, then cancel; customer emails | Config |
| 11 | Tax settings | see the split table below | mixed |
| 12 | Refunds and disputes | full refund ends Ultra, partial does not; refund and cancel are separate actions; what to do when a yearly customer asks for money back part-way (legal answer needed first); what to do with a dispute; how to handle a double charge | Owner |
| 13 | Payouts and records | bank account, schedule, fees, monthly export for the accountant | Owner |
| 14 | Mobile Pro, later | keys and notification addresses for Apple and Google; needs the mobile project | later |
| 15 | Verification run | test purchase at both prices, switch in both directions, monthly and yearly renewal, failure, cancel, refund, duplicate, wrong signature, account deletion; each with expected plan and message from the entitlement matrix | Config |
| 16 | Going live | checklist: professional answers in writing; legal texts published; live keys in production only; live product and prices; live webhook; portal; tax; **one real purchase and refund made by the owner**; alerts; way back (hide "Get Ultra", existing customers keep access) | Owner |
| 17 | Every month | failed payments, disputes, payout match, tax thresholds, webhook errors | Owner |
| 18 | When something goes wrong | paid but no Ultra; charged twice; webhook failing; key leaked; account under review | — |

### Open questions before going live (§ 2)

| Question | What we know | Who answers |
|---|---|---|
| **Is a Slovak trade licence (živnosť) needed, or a company?** | **Flagged, not decided.** [Act 455/1991 § 2](https://static.slov-lex.sk/pdf/SK/ZZ/1991/455/ZZ_1991_455_20260817.pdf) describes independent, repeated activity for profit in one's own name. Whether this project falls under it, and whether App Store and Google Play income does, is not decided here. No live sales before there is an answer | accountant or trade office |
| VAT status, including registration because of services from foreign companies (Stripe, Apple, AI provider) | not decided | accountant |
| EU sales: do the under-€10,000 a year rules apply, or OSS registration? | threshold exists ([European Commission](https://vat-one-stop-shop.ec.europa.eu/one-stop-shop_en), VERIFIED); effect on this seller not decided | accountant |
| Income tax, health and social contributions | not decided | accountant |
| 14-day withdrawal, cancel button, seller identity, terms | not decided | lawyer |
| May minors buy? | default proposal: adult buyers only (PRIVACY question 6) | lawyer + owner |
| Does an individual account pass Stripe's review for this product? | Slovakia is supported (VERIFIED); individual onboarding result unknown | Stripe, by applying |

### Tax: what software can and cannot do (§ 11)

| Configuration | Owner or professional |
|---|---|
| tax category, VAT-inclusive prices, adding registrations you already have, threshold alerts, reports, tax ID collection | deciding which registrations you need, registering, OSS returns, bookkeeping, checking invoices |

Stripe Tax calculates; it does not register you or file your EU OSS return ([Stripe](https://docs.stripe.com/tax/supported-countries/european-union), VERIFIED).

### Alternative to explain: Stripe Managed Payments

| | Stripe Tax (locked plan) | Managed Payments |
|---|---|---|
| Seller toward the customer | you | Stripe/Link: "Sold through Link" (VERIFIED) |
| EU VAT returns for these sales | yours | handled by Stripe in 80+ countries (VERIFIED) |
| Cost on €7.99 a month | €0.04 | €0.28, about €0.24 more (ESTIMATE from published rates) |
| Cost on €60 a year | €0.30 | €2.10, about €1.80 more (ESTIMATE from published rates) |
| Access | normal account | eligibility review; Slovakia and AI/software categories listed (VERIFIED). Individual accounts: not stated |
| Control | your refunds and emails | Stripe may refund within 60 days, and without your approval if you do not answer in 48 hours (VERIFIED) |
| Customer Portal | yes | can still be offered (VERIFIED) |
| Data deletion | your process | a customer's request to Stripe also cancels the subscription and deletes Stripe records (VERIFIED); our webhook handling must accept that |
| Trade licence question | open | **still open** |

The locked decision names Stripe Tax, so switching needs an explicit owner change. Ask the accountant with both options in hand.

## 2. AI_PROVIDER_GUIDE.md

| § | Section | Content | Who |
|---|---|---|---|
| 1 | What server AI does | flashcards (Pro: five sets a month; Ultra); quiz, summary, mind map, learning page, audio, infographic, lesson notes and the Smarter option (Ultra only). On-device tools are separate, free and always work | — |
| 2 | The providers in one table | who does what: Mistral (Normal), Anthropic or OpenAI (Smarter, Ultra only), speech (Google or Azure), images (Google or other); price, region, age condition, retention, date of the figures | — |
| 3 | Choices and test results | Normal is decided: Mistral Small 4 and Large 4. First Smarter model, speech and image provider: results of the text evaluation and of the **two further paid evaluations, speech ($15 cap) and images ($20 cap)**; how to run them, how to judge Slovak, what counts as a pass. All caps need approval first | Owner |
| 4 | **Before you open an account** | for each provider: its age condition and how the app enforces it (18+ confirmation for Google-backed features; the others are an open owner choice), data agreement, training setting, retention request | Owner + Professional |
| 5 | Create the accounts | one per provider in use, in this order: Mistral, the first Smarter provider, then speech and image after their tests, **including the non-Google fallback**; business details, two-step login, separate staging and production projects | Owner |
| 6 | Billing and limits | payment method, prepaid or invoice, **a monthly limit in every console**; on our server one guard over all providers ($5 a day, $50 a month to start, PROPOSED), alerts, and when to raise it (about 33 Ultra users who spend everything reach $50) | Owner |
| 7 | Data settings | per provider: training off, EU endpoint where offered, retention request; save dated proof | Owner |
| 8 | Key setup | one key **per provider and environment**, stored in Edge secrets under the names in SECRETS_MAP, never in the app, chat or repository; rotation and leak steps from SECRETS_MAP | Owner |
| 9 | Connection check | one built-in test per provider with synthetic material (text, one short sentence of speech, one image): expected result, tokens, cost, time; then a wrong-key test that must fail safely | Config |
| 10 | Switching models and **switching a provider off** | each provider has an on/off switch on the server: how to use it, what students see, which fallback takes over, how to check it, how to switch back; practise once in staging. Changing a model: change one server setting; run the test set first; staging, then production; compare quality, cost and time; how to go back. Users keep their balance and unit rule. A new **provider** also changes the disclosure text, privacy notice and agreement | Config; provider change is Owner |
| 11 | How quota works | Pro 5 flashcard sets a month, Normal model only; Ultra units with a weight per model, audio minute and image, all drawn from one monthly allowance (12M units) with no count per tool; reserve only on Generate, charge, return, page refund (automatic up to 2M units a month, above that the owner checks); reset on the 1st at 00:00 UTC; no rollover; examples from AI_AND_COSTS § 3 | — |
| 12 | What it costs | table for 1,000 / 10,000 / 50,000 users; what a typical and a heavy Ultra user cost; how to read **each** provider bill against our usage report | — |
| 13 | Monthly check | spend per provider, failure rate, "Report a mistake" entries, page refunds, price or model retirement notices | Owner |
| 14 | Troubleshooting | table below | — |

| Symptom | First check |
|---|---|
| All requests of one kind fail | which provider serves it, its switch, provider status, key valid, credit left, spend guard reached |
| "Too many requests" | our per-user limit or the provider's account limit? |
| Slow or timing out | request size, provider status, model change |
| "Needs 18 or older" although the user is an adult | confirmation missing in their Settings; support never sets it for them |
| A learning page was refused or refunded | the reported check, model and prompt version |
| Wrong language or broken results | model version, recent switch, one test text |
| User says a generation was lost | look up the request ID: charged, returned or still running |
| Bill higher than our report | daily comparison, repair attempts, a second environment using the key |
| Model being retired | § 10, start at least 30 days before (PROPOSED) |

## 3. Owner choices

| # | Choice | Recommended default | Strongest alternative | If deferred | Latest useful decision |
|---|---|---|---|---|---|
| 1 | Book an accountant for the § 2 questions | now, before any Stripe onboarding | after test mode works | development continues in test mode; **no live sales, also none on mobile** | before Stripe live onboarding |
| 2 | Stripe Tax or Managed Payments | keep Stripe Tax (locked) until the accountant has compared both | Managed Payments, about €0.24 more per €7.99 sale and €1.80 per €60 sale, no OSS work for covered sales | same Checkout base; tax setup and terms stay open | before live prices and terms |
| 3 | Speech and image evaluations | approve $15 and $20 | leave audio and infographics for later | those two features cannot be built | before M3 audio and infographic work |
| 4 | Who holds provider and Stripe logins | owner only, recovery codes offline | a second trusted person | single point of failure | before live keys |
| 5 | Language of the guides | English, with a Slovak version of the "before you start" and "going live" parts | English only | none | during M3 |

UNVERIFIED in this outline: Slovak onboarding fields; Stripe acceptance of an individual account for Managed Payments; standard dispute and currency-conversion fees; every legal and tax point above.
