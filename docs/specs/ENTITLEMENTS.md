# Entitlements

Status: planning specification, revised 2026-12-30 for the owner decisions in [DECISIONS.md](../DECISIONS.md). Nothing implemented. Not legal or tax advice. Related: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md), [AI_AND_COSTS.md](AI_AND_COSTS.md), [PRIVACY.md](PRIVACY.md), [SECURITY.md](SECURITY.md), [../SECRETS_MAP.md](../SECRETS_MAP.md), [../DECISIONS.md](../DECISIONS.md) (L9–L12 are locked and not reopened here).

Labels: **VERIFIED** (page read 2026-12-29 or 2026-12-30, source in section 12), **ESTIMATE**, **UNVERIFIED**, **PROPOSED** (needs approval). Prices in EUR unless stated.

## 1. Plans (locked)

| Code | Plan | Server AI per month | On-device tools and review | Themes | Sold where |
|---|---|---|---|---|---|
| **F** | Free | 0 | unlimited | default light and dark | not sold |
| **P** | Pro | 5 generations, **flashcard sets only**, on the Normal model (owner decision, 2026-12-31) | unlimited | default + Pro | mobile app only (App Store, Google Play) |
| **U** | Ultra | token allowance, **12,000,000 units** (owner decision, 2026-12-31). Flashcards, and **only on Ultra**: AI quiz, summary, mind map, learning page, audio, infographic, lesson notes, the Smarter option | unlimited | default + Pro + Ultra-only | desktop or web only (Stripe): **€7.99 a month or €60 a year, no lifetime purchase** |

Follow-system appearance and the light/dark override work on every plan. No plan gates planner features, notes, sync, exports or read-aloud on desktop. On-device flashcards, quiz, mind map and outline are free for everyone, with or without an account. Results already made (pages, audio and infographics too) stay usable offline on every plan, also after Ultra ends.

### Conditions for server AI

A plan alone is not enough. The server checks all of these **before** it reserves or sends anything:

| Condition | If not met |
|---|---|
| The plan includes the tool **and the mode** | Free and Pro see AI quiz, summary, mind map, page, audio, infographic, lesson notes and the Smarter toggle marked "Ultra" (section 7) |
| The provider's age condition. **Google-backed features need the user's 18+ confirmation** (owner decision). For the other providers the condition of each provider applies; how users without the confirmation are handled is **OPEN** ([AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) choice 7) | locked, row 48. The plan itself does not change |
| The provider is switched on, or its fallback is | "Unavailable right now. You weren't charged." |
| The allowance suffices; for podcast and infographic it must cover **both** steps before the first | refused before sending: "This needs up to {x} units and you have {y}. Your allowance renews on {date}." |

The confirmation is asked at registration and can be given later in Settings. The account, the plan and every on-device tool work without it. The server stores only "confirmed: yes" and the date. A mistaken confirmation can be taken back in Settings: the server deletes it and the features lock again at once (PROPOSED).

## 2. Model: contracts are not plans

Two layers. Mixing them is what causes wrong revocations.

| Layer | Holds | Rule |
|---|---|---|
| **Billing contract** (one row per purchase) | provider, provider reference, plan it grants, state, paid-through date, will-renew flag, owner account | Changed only by verified provider data. One contract never edits another |
| **Effective plan** (calculated, not stored as truth) | highest plan among contracts that grant access now | `Ultra if any Ultra contract grants, else Pro if any Pro contract grants, else Free` |

**Ultra takes precedence** because it includes every Pro theme. When Ultra ends, the same calculation returns Pro if a Pro contract still grants. No "restore Pro" step exists, so it cannot be forgotten.

**AI allowances stay with their contract.** With both active, Ultra's balance is used first. If it cannot cover a **flashcard** request, the app offers (never automatically) one of the five Pro generations, because the student is paying for both (PROPOSED, choice 5). Such a reserve generation runs on the Normal model only. For every other tool there is no such offer, because Pro generations make flashcard sets and nothing else.

### Contract types

| Contract | Provider reference (unique key) | Ends |
|---|---|---|
| Apple subscription | `originalTransactionId` + environment | expiry, refund, revoke |
| Google subscription | purchase token; follow `linkedPurchaseToken` to replace the older token | expiry, hold, revoke, void |
| Mobile lifetime (possible, not decided) | Apple `originalTransactionId` / Google purchase token | only refund, revoke or void |
| Stripe subscription, monthly or yearly | subscription ID (`sub_…`) | expiry, cancellation, full refund |

### Contract states

| State | Grants access? | Apple | Google | Stripe |
|---|---|---|---|---|
| `pending` | no | n/a | purchase pending | `incomplete` |
| `active` | yes | subscribed / renewed | purchased, renewed, recovered, restarted | `active`, (`trialing` only if trials are ever offered) |
| `ending` | yes, until paid-through | auto-renew off | canceled | `cancel_at_period_end` |
| `grace` | yes | `DID_FAIL_TO_RENEW` + `GRACE_PERIOD` | in grace period | `past_due`, for at most 14 days |
| `hold` | **no** | retrying after grace | on hold, paused | `unpaid`, or `past_due` after 14 days |
| `expired` | no | expired | expired | `canceled`, `incomplete_expired` |
| `revoked` | no, at once | refund, revoke | revoked, voided | full refund, lost dispute |

An unknown provider state keeps the last known state, raises an owner alert, and is re-checked. It never grants a new plan.

### Account association (independent of email)

| Provider | Binding | Set when |
|---|---|---|
| Apple | `appAccountToken`, a UUID returned inside the signed transaction (VERIFIED) | the mobile app starts the purchase |
| Google | obfuscated account ID on the purchase | same |
| Stripe | one Customer per user, created by our server before Checkout; the Customer ID is stored against the Supabase user ID | first "Get Ultra" click |

PROPOSED: the value given to Apple and Google is a random per-user `billing_ref` UUID that our server maps to the Supabase user ID, so stores never see the internal ID. **Emails are never compared**, neither to link nor to refuse.

Rules:
1. A contract belongs to **one** Tabula account at a time. First verified claim wins.
2. A claim whose embedded account reference names another live account is refused.
3. A purchase with no reference (bought before an account existed) can be claimed from the mobile app by a signed-in user who presents the store's signed transaction or purchase token. The server verifies it with the store before binding.
4. Moving a contract: the current owner unlinks it in account settings, or deletes the account. Otherwise support handles it. No self-service takeover, since a signed transaction can be copied. The month's Pro counter belongs to the contract and moves with it (section 5), so moving a purchase gives no new generations.
5. Ultra cannot be bought without being signed in. We do not use bare payment links. A payment that cannot be matched goes to an owner review queue and grants nothing.

### Ultra in Stripe

One product "Ultra" with **two prices**: €7.99 a month and €60 a year, VAT included. The server knows both price IDs and maps both to Ultra; an unknown price grants nothing and alerts the owner. One subscription per account, whichever price. The contract stores the billing period for display and renewal texts only: benefits, allowance and limits are identical. There is no one-time price and no lifetime product.

## 3. Entitlement matrix

`{date}` and `{time}` are shown in the user's locale and time zone. Texts are English masters; translate as whole sentences. "Source" is the contract that actually bills. Codes F/P/U as in section 1.

### 3.1 Buying, upgrading, overlapping

| # | Before → event → after | Benefits | Source | Effective | Next action | Visible message |
|---|---|---|---|---|---|---|
| 1 | F → Ultra paid, webhook verified → **U** | all themes, Ultra balance | Stripe | when the server confirms payment | none | Monthly: "Ultra is active. It renews every month, next on {date}. Manage it in Settings > Plan." Yearly: "Ultra is active. It renews every year, next on {date}. Manage it in Settings > Plan." |
| 2 | F → back from Checkout, webhook not here yet → **F** | F | Stripe (`pending`) | unchanged; app re-checks on focus and for 2 minutes | wait or "Check again" | "We're waiting for the payment to be confirmed. This usually takes a moment. You don't need to pay again." |
| 3 | F → Checkout cancelled or payment failed → **F** | F | none | unchanged | try again | "The purchase wasn't completed. Ultra is not active." |
| 4 | F → Pro bought in the mobile app, linked → **P** | Pro themes, 5 generations (flashcard sets) | Apple or Google | when the server verifies it | none | "Pro is active on this account. It's managed in {App Store / Google Play}." |
| 5 | P → user clicks "Get Ultra" → **P** | P | Apple/Google | before payment, always shown | continue or go back | "You already pay for Pro through {App Store / Google Play}. Ultra includes everything in Pro, but it does not stop your Pro payments. To avoid paying for both, turn off Pro renewal in {App Store / Google Play}." |
| 6 | P → Ultra paid → **U** (Pro + Ultra) | U, plus 5 Pro generations as a reserve (flashcard sets, Normal only) | Stripe **and** Apple/Google | at once; no credit moves between them | turn off Pro renewal | "Ultra is active. You're also still paying for Pro in {App Store / Google Play} (renews {date}). Open {store} to stop it. You keep Pro until {date}." |
| 7 | U → Pro bought on mobile → **U** (Pro + Ultra) | as row 6 | both | at once | stop one | "Pro is linked, but Ultra already includes its themes. You're paying for both. Pro is managed in {store}, Ultra in Settings > Plan." |
| 8 | P (subscription) → lifetime Pro bought → **P** | P, still 5 generations | lifetime + old subscription | at once | stop the subscription | "Your lifetime Pro is active. Your Pro subscription still renews on {date}. Turn it off in {store}." |
| 9 | P from Apple → Pro also bought on Google → **P** | P, **not** 10 generations | both | at once | stop one | "You have Pro from both the App Store and Google Play. They don't add up. Stop one of them to avoid paying twice." |
| 10 | U → second Ultra attempt, same or other billing period → **U** | U | Stripe | blocked before Checkout | open portal | "Ultra is already active on this account. You can manage it here." |
| 11 | U → second Ultra paid anyway (race) → **U** | U, one allowance | Stripe ×2 | server cancels the newer subscription and queues its refund for the owner | none | "You were charged for Ultra twice. We stopped the second subscription and will refund that payment. Ultra stays active." |
| 45 | U monthly → switched to yearly in the portal → **U** | U; same allowance, used units continue | same Stripe subscription | at once; the billing date moves to the day of the switch (VERIFIED). Credit for unused days is calculated by Stripe | none | "You now pay for Ultra yearly. It renews on {date}. Your allowance hasn't changed." |
| 46 | U yearly → switched to monthly in the portal → **U** | U; unchanged | same Stripe subscription | PROPOSED: at the end of the paid year, so no credit is needed | can undo until then | "Ultra changes to monthly payment on {date}. Until then your yearly plan continues." |
| 47 | U → payment for the switch fails → **U** (`grace`) | U | Stripe `past_due`: the switch itself still succeeds (VERIFIED) | as row 18 | update card | Row 18 text |

### 3.2 Ending, failing, refunding

| # | Before → event → after | Benefits | Source | Effective | Next action | Visible message |
|---|---|---|---|---|---|---|
| 12 | U → cancelled in the portal → **U** until paid-through | U | Stripe (`ending`) | end of paid period | can resume | "Ultra is cancelled and stays active until {date}. You won't be charged again." |
| 13 | P → renewal turned off in store → **P** until paid-through | P | Apple/Google (`ending`) | end of paid period | can resume in store | "Pro is cancelled and stays active until {date}. You can turn it back on in {store}." |
| 14 | U only → paid period ends → **F** | F | none | paid-through time | subscribe again | "Ultra ended on {date}. Your notes, cards and files are unchanged, and everything you made stays yours. Tools on this computer are still free." |
| 15 | Pro + Ultra → Ultra ends → **P** | P; this month's unused Pro generations | Apple/Google | paid-through time | none | "Ultra ended on {date}. You still have Pro, managed in {store}: {n} of 5 AI flashcard sets left until {date}." |
| 16 | Pro + Ultra → Pro ends → **U** | U | Stripe | paid-through time | none | "Pro ended. Nothing changes, because Ultra includes it. You're now paying for Ultra only." |
| 17 | P only → paid period ends → **F** | F | none | paid-through time | renew in store | "Pro ended on {date}. Your notes, cards and files are unchanged, and everything you made stays yours. Tools on this computer are still free." |
| 18 | U → renewal fails → **U** (`grace`) | U | Stripe `past_due` | up to 14 days | update card | "We couldn't take the payment for Ultra. Update your card by {date} to keep it." |
| 19 | U → 14 days without payment → **P** if Pro grants, else **F** | P or F | Stripe ended | day 14; subscription cancelled | subscribe again | "Ultra ended because the payment didn't go through. Nothing was deleted." |
| 20 | P → store reports grace → **P** (`grace`) | P | Apple/Google | until the store's grace end | fix payment in store | "{Store} couldn't take the payment for Pro. Update your payment method in {store} by {date} to keep it." |
| 21 | P → store grace over → **F** (`hold`) or **U** if Ultra grants | F or U | store still retrying | when the store reports it | fix payment in store | "Pro is paused because {store} couldn't take the payment. It returns as soon as the payment works." |
| 22 | F (hold) → payment recovered → **P** or **U** | restored; same month's counter continues | the recovered contract | when verified | none | "Payment received. {Plan} is active again." |
| 23 | U → full refund → **P** or **F** | Ultra themes and balance end | Stripe (`revoked`) | at once; server also cancels the subscription, because a refund and a cancellation are separate actions | none | "Your Ultra payment was refunded, so Ultra has ended. Everything you already made stays yours." |
| 24 | U → partial refund → **U** | U | Stripe | no change | none | "We refunded part of your Ultra payment. Ultra stays active until {date}." |
| 25 | P → store refund → **U** or **F** | Pro ends | Apple/Google (`revoked`) | at once | none | "{Store} refunded Pro, so Pro has ended. Everything you already made stays yours." |
| 26 | F → Apple reverses the refund → **P** | restored | Apple | when verified | none | "Pro is active again." |
| 27 | P → revoked (Family Sharing removed, Google revoke) → **U** or **F** | Pro ends | Apple/Google | at once | buy own Pro | "This Pro purchase is no longer available to you. {Store} removed it from your account." |
| 28 | U → payment disputed with the bank → **U**, then **P** or **F** if lost | U while open; new server AI paused | Stripe | on dispute / on loss | contact support | "The payment for Ultra is being disputed. Server AI is paused until this is settled." |

### 3.3 Accounts, devices, connection

| # | Before → event → after | Benefits | Source | Effective | Next action | Visible message |
|---|---|---|---|---|---|---|
| 29 | F → Pro bought on mobile **without** a Tabula account → **F** on desktop | Pro only inside that mobile app | Apple/Google, unlinked | until claimed | sign in on mobile, then link | On mobile: "Pro works on this phone. Sign in to use it on your computer too." |
| 30 | F → signs in on mobile and links → **P** | P everywhere | Apple/Google | when verified | none | "Pro is now linked to your Tabula account and works on your other devices." |
| 31 | any → same account signs in on another computer → **same** | same plan and **same** counters | unchanged | first online check | none | "Signed in. Your plan: {plan}." |
| 32 | F → "Restore" on desktop, linked contract found → **P** or **U** | restored | existing contract | at once | none | "We found your {plan} plan. It's active on this computer." |
| 33 | F → "Restore" on desktop, nothing found → **F** | F | none | none | sign in with the other account, or link on mobile | "We found no plan on this account. If you bought Pro on your phone, open the Tabula mobile app, sign in to this same account and choose Link purchase. If you bought Ultra, sign in with the account you used." |
| 34 | F → claim of a purchase linked to another Tabula account → **F** | F | unchanged | refused | use or unlink the other account | "This purchase is already linked to a different Tabula account. Sign in to that account, or unlink it there first." Never reveal the other account's email |
| 35 | any → billing email differs from Tabula email → **no change** | same | unchanged | none | none | In Settings > Plan: "Receipts go to the email you gave when paying. It can be different from your Tabula email." |
| 36 | F → signed in to the wrong Tabula account → **F** | F | unchanged | none | switch account | Row 33 text |
| 37 | U → account deletion requested → **deleted** | none | Stripe cancelled by us | subscription cancelled first, then data deleted; if cancelling fails, deletion stops | confirm | "Deleting your account also cancels Ultra now. You lose the time left until {date}. It isn't refunded automatically." On a yearly plan this can be many months, so the date is shown in bold. (Refund duty: legal check, section 9) |
| 38 | P → account deletion requested → **deleted** | none here | Apple/Google **keeps billing** | link released on deletion | cancel in the store | "Deleting your account does not cancel Pro. {Store} will keep charging you until you cancel there." Buttons: Open {store} / Delete account / Keep account |
| 39 | deleted → new account, still-running Pro claimed → **P** | P; generations already used from this purchase this month stay used | Apple/Google | when verified | none | Row 30 text |
| 40 | P or U → offline → **same**, up to 30 days | themes stay; server AI needs a connection | unchanged | section 6 | connect sometime | On a server AI attempt: "You're offline. Tools on this computer still work." |
| 41 | P or U → offline over 30 days → **F themes** until checked | default theme; data untouched | unchanged | day 30 | connect | "We haven't been able to check your plan for 30 days, so the default theme is on. Connect to the internet to get your theme back." |
| 42 | offline → reconnects, plan unchanged → **same** | restored | unchanged | at once | none | No message; the chosen theme returns |
| 43 | offline → reconnects, plan ended meanwhile → **server's answer** | per plan | per contract | at once | per row 14–28 | The message of the row that happened, with its real date |
| 44 | any → signs out → **F** on this computer | F | unchanged | at once | none | "Signed out. Your plan is still active on your account." |
| 48 | any plan, 18+ not confirmed → opens a Google-backed feature → **same** | plan unchanged; that feature locked, nothing sent or reserved | unchanged | until confirmed | confirm in Settings | "This AI feature needs you to be 18 or older. Confirm in Settings. Features on this computer still work." |
| 49 | any → confirms 18+ in Settings → **same** | Google-backed features included in the plan unlock | unchanged | at once, on the server | none | "Thanks. This feature is available now." Only if the plan includes it |
| 50 | U → a provider is switched off → **U** | feature runs on its fallback, or is unavailable | unchanged | next request; open jobs released | none | With a fallback the preview names the new provider. Without one: "Unavailable right now. You weren't charged." |

Upgrade and downgrade between plans: Pro → Ultra is rows 5–6. Ultra → Pro is "cancel Ultra (12), keep or buy Pro on mobile". There is no proration between Stripe and the stores. Between monthly and yearly Ultra (rows 45–46), Stripe alone calculates proration; Tabula never computes amounts.

### Where each subscription is managed (always visible in Settings > Plan)

| Contract | Text | Button |
|---|---|---|
| Stripe | "Ultra, paid monthly, renews {date}." or "Ultra, paid yearly, renews {date}." | Manage Ultra → Customer Portal in the browser: switch between monthly and yearly, cancel, change card |
| Apple | "Pro, renews {date}. Billed by Apple." | Open App Store subscriptions |
| Google | "Pro, renews {date}. Billed by Google." | Open Google Play subscriptions |
| Overlap | "You're paying for two plans." stays visible while both renew | both buttons |

## 4. Store events and webhooks

| Step | Rule |
|---|---|
| 1. Authenticate | Stripe: signature over the **raw** body, 5-minute tolerance. Apple: verify the signed payload and certificate chain, bundle ID and environment. Google: verify the push token's signature, audience and service account. Failure: reject, store nothing except a counter |
| 2. Record | Insert into `provider_event` with a unique key: Stripe event ID, Apple `notificationUUID`, Google `messageId`. On conflict, look at the existing row: if `processed` is set, answer 2xx and stop; if not, answer 2xx and process it again |
| 3. Answer | 2xx only after the record is saved, then process asynchronously. A **retry worker** runs every minute over rows without `processed`, takes each with a 5-minute lease, waits longer after each failure, never gives up, and alerts the owner after 1 hour (PROPOSED values) |
| 4. Re-read | Note the contract row's `version`, then fetch the current object from the provider with **no database transaction open**. The event is a hint, **not** the truth |
| 5. Apply | One short transaction: write the new state only if `version` is unchanged, raise `version`, recalculate the effective plan, append to an audit log, set `processed`. If `version` changed, write nothing and repeat step 4; after 5 conflicts leave the row to the retry worker |

### Ordering

| Provider | Rule |
|---|---|
| Stripe | Order is not guaranteed, and Stripe says **not** to use `created` for order or duplicates (VERIFIED). So a provider timestamp is not used here: steps 4 and 5 store what the subscription says now, and the version check stops a slow, older answer from overwriting a newer one |
| Apple | Keep the snapshot with the latest `signedDate`; Apple documents this rule (VERIFIED). Ignore older ones. The date stays the same across retries |
| Google | The notification only says something changed. Query `subscriptionsv2.get`, the documented source of truth (VERIFIED) |
| All | An older event may never overwrite a newer verified state. Refund and revoke are confirmed with the provider before access ends and again before it returns |

Two different Stripe events can describe the same change, so applying a state twice must have no extra effect. Emails and messages are keyed to the state change, not the event.

### When events are late or lost

| Provider | Provider retries (VERIFIED) | Our backstop (PROPOSED) |
|---|---|---|
| Stripe | up to 3 days in live mode; sandbox 3 times over a few hours | daily re-check of every contract whose paid-through date is within 2 days or past, and of all `grace` and `pending` contracts |
| Apple | 1, 12, 24, 48, 72 hours | same, through the App Store Server API |
| Google | not stated here (UNVERIFIED) | same, plus the voided purchases list; acknowledge within 3 days or Google refunds automatically |
| All | — | full re-check of every live contract weekly; check on sign-in, on "Restore" and after returning from Checkout |

If a paid-through date passes and the provider cannot be reached, keep access for 24 hours, retry hourly, then end it and alert the owner. If the server was wrong, the next check restores the plan with no loss.

Google purchase tokens stop working 60 days after expiry (VERIFIED), so re-verification of long-expired contracts is not attempted.

### Records kept (outline, not a schema)

| Record | Key fields |
|---|---|
| `billing_contract` | id, user ID (nullable when unlinked), provider, provider reference (unique per environment), plan, billing period, state, paid-through, will-renew, `version`, last snapshot time, last verified. After account deletion the row stays without a user ID until the store contract ends and its last usage month is over |
| `provider_event` | provider + event ID (unique), type, received, `processed` (empty until applied), attempts, lease until, outcome. No card data or email |
| `usage_period` | Pro: **contract ID** + month (unique). Ultra: user + month (unique). Both: bucket (`pro_count` / `ultra_units`), limit, used, reserved. No counter per tool |
| `usage_reservation` | user + request ID (unique), content fingerprint, bucket, **contract ID charged** (Pro), month, tool, model, amount, state (`reserved`, `committed`, `released`, `refunded`), reason, expiry, actual usage |
| `age_confirmation` | user (unique), confirmed yes, date. Written by the server only; the row is deleted when the user takes the confirmation back |

Clients can read their own summary and write none of these. Test and live environments are separate; a sandbox purchase never grants a live plan.

## 5. Quota rules

What counts as one generation is defined with examples in [AI_AND_COSTS.md](AI_AND_COSTS.md), section 3.

| Topic | Rule |
|---|---|
| Pro | 5 generations per month (locked). **Flashcard sets only** (owner decision, 2026-12-31). Every request counts 1 and runs on the Normal model; a request for any other AI tool is refused before it is reserved |
| Ultra | monthly allowance, **12,000,000 units** (owner decision, 2026-12-31), the same for monthly and yearly billing. Weights per model, audio minute and image: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §3.2 |
| Ultra, per tool | **no monthly counts** (owner decision, 2026-12-31). Pages, audio, images, quizzes, summaries, mind maps and lesson notes all draw units from the one allowance at their weight. Bounds for a single request and the hourly and daily rate limits (against abuse and provider rate limits) are in AI_AND_COSTS §4 and are not a quota |
| Reset | PROPOSED: 1st of each calendar month, 00:00 **UTC**, both plans. The app shows it in local time ("1 February, 01:00" in Bratislava) |
| Why not the billing date | A calendar month works the same for monthly, yearly and lifetime purchases, and renewing or resubscribing does not start a second allowance in the same month |
| Who the counter belongs to | **Pro: the purchase contract.** Unlinking a purchase and claiming it from another account continues the same count. Ultra: the user, because an Ultra contract cannot be moved |
| Several Pro purchases on one account | still 5 in total: `used + reserved` is added up over every Pro contract linked to the account, ended ones included, and the generation is charged to one active contract that has room |
| Known effect | A one-month Ultra subscription can span two calendar months and so two allowances. AI cost then up to €3.71 against €5.79 net at €7.99, 64%; with maximum page refunds €4.33, 75%; failed requests come on top (ESTIMATE; AI_AND_COSTS, section 5). Counting Ultra by billing month, also inside a yearly plan, would avoid it (choice 2) |
| Switching monthly ↔ yearly | the month's counters continue; no second allowance |
| First month | full allowance, not reduced |
| Resubscribing in the same month | the month's counter continues; say so before Checkout: "You've used this month's allowance. A new one starts on {date}." |
| Rollover | none. Unused amounts expire at reset |
| Device clocks | ignored. Server time decides |
| Clients | show the server's numbers with "as of {time}" when offline; never calculate a balance |

### Reserve → commit → release

A reservation is made **only when the student presses Send or Generate**; an open preview or a script being edited holds nothing. Audio and infographics are two separate requests, each with its own reservation.

Reserve, commit, release, expire and refund are each **one short transaction**. The provider call runs between them with no transaction open.

| Step | What happens |
|---|---|
| **Reserve** | Check the plan, age condition, provider switch, the bounds of one request and the rate limits. Insert the reservation under the unique key `user + request ID`. Increase `reserved` only if `used + reserved + amount ≤ limit`. For Pro, first lock the counters of all linked Pro contracts in a fixed order, then check both the total and the charged contract. If no row changes, refuse |
| **Run** | Provider call with a hard output limit, so a job cannot cost the user more than was reserved |
| **Commit** | If the reservation is still `reserved`: `reserved − amount`, `used + actual`, state `committed`. Actual is never above the reservation; we absorb any excess. For speech the excess is bounded: the reservation comes from the approved script, and the job stops 10% past it (AI_STUDY_TOOLS §3.2) |
| **Release** | If still `reserved`: `reserved − amount`, state `released`. Nothing used |
| **Expire** | A sweeper releases reservations past their expiry (PROPOSED: text 10 minutes, image 15, page and audio 30). If the result arrives later, the user gets it free |
| **Refund** | Only `committed` → `refunded`, once: `used − actual`. Triggered only by the app's report that a delivered page failed its check, for that reservation; the client never sends an amount. PROPOSED cap on **automatic** refunds, against abuse of the report: 2M units per account and month, so the true monthly ceiling is 14M units ($2.31), not 12M; failed requests, which are not charged, come on top. A page that would pass the cap (one Smarter page of maximum size can use 2.3–2.9M) is refunded after the owner's check. Text within the cap: "Tabula couldn't show this page. It has been reported and refunded." Above it: "Tabula couldn't show this page. It has been reported. You get your units back after we have checked it." |

A reservation moves out of `reserved` exactly once, so it cannot be both charged and released. `refunded` is final.

| Case | Outcome |
|---|---|
| Two devices spend the last generation together | one reserve succeeds; the other sees "No AI flashcard sets left this month" and the on-device option |
| Page not shown because app and server use different rule versions | re-check for the app's version, free; not a failure and no refund |
| Same request sent twice (retry, double click) | same request ID returns the same job and result, one charge |
| Same request ID after its reservation was **released** | returns the final status `released` with the reason (failed, cancelled, expired), "nothing was used", and any late or partial cards, free. It never starts a new job or a new charge. "Try again" creates a **new** request ID |
| Same request ID after the 24-hour result copy is gone | returns the final status without cards; no new job, no new charge |
| Same request ID with different content | refused as an error |
| Provider or our server fails | released |
| Plan ends while a job runs | the job finishes and is charged to the plan that reserved it |
| Request at 23:59 UTC on the last day | belongs to the month in which it was **reserved** |
| Limit lowered mid-month | applies from the next month; never below what is already reserved |

Remaining = `limit − used − reserved`. The app shows running jobs separately: "2 left, 1 in progress".

## 6. Offline grace for themes

**PROPOSED: 30 days from the last successful plan check.** A leaked theme costs nothing, while a student without internet over a holiday should not be punished.

| Topic | Rule |
|---|---|
| Cached record | user ID, effective plan, theme level, contract summary for display, 18+ confirmed (**display only**), issued-at, valid-until (issued-at + 30 days), key ID, signature |
| Signing | server signs with an asymmetric key; the app holds only the public key. Proposed extra secret: `ENTITLEMENT_SIGNING_KEY` (listed in [SECRETS_MAP.md](../SECRETS_MAP.md)) |
| Refresh | at start, on reconnect, after a purchase, and at most once every 24 hours while running |
| Online answer | always replaces the cache, also when it is a lower plan |
| Yearly Ultra | the same 30 days since the last check, not the paid-through date. A yearly customer offline for longer gets the theme back at the next check (row 41) |
| Bad signature, other user, expired | treated as Free; no error dialog |
| Clock moved back | if the clock is earlier than issued-at by more than 24 hours, ask for a connection. No further anti-tamper work: the app is open source and themes are not worth it |
| What the cache can never do | authorise server AI or replace the 18+ confirmation. Both are always checked on the server |
| What never needs the cache | opening pages, audio and infographics already made |
| Sign-out or account removal | record deleted |
| Always available | default light and dark, follow-system and the manual override, also with no account, no cache and no network |

### Downgrade while a paid theme is active

1. Never change colours while the student is typing. Switch at the next app start, or when they press "Switch now".
2. Switch to the default theme in the same light/dark mode. Follow-system settings stay.
3. Show once: "Your {theme} theme is part of {plan}, which has ended. The default theme is on now."
4. Remember the chosen theme. If the plan returns, it comes back without setup.
5. Subject colours and page content are user data and never change. Exports made earlier are untouched.
6. If the paid theme is on another device, that device switches after its own next check.

## 7. What the desktop release must say before mobile billing exists

**Fact:** Pro cannot be bought anywhere today. The mobile apps have no Tabula account, no StoreKit or Play Billing code, and currently give everyone all features. The mobile paywall waits for a paid Apple developer account. Nobody can have a real Pro purchase to restore.

| Place | Exact text |
|---|---|
| Plans page, Pro column | "Not available yet. Pro will be sold only in the Tabula mobile app, and it can't be bought there today. We'll say so here when that changes." No price, date, waiting list or disabled "Buy" button |
| Plans page, Ultra column | "€7.99 a month or €60 a year. Renews until you cancel." (amounts read from Stripe, never hard-coded), the monthly allowance with examples of what it buys (AI_STUDY_TOOLS §9), "Includes AI quizzes, summaries, mind maps, learning pages, audio, infographics and Smarter.", "Paid by card in your browser". No lifetime offer |
| Plans page, Free column | "Everything for planning, notes and review, with unlimited flashcards, quizzes and mind maps made on this computer." |
| AI flashcards on Free | "AI flashcards need Ultra. Pro will also include five sets a month when it's available. The version made on this computer is free and unlimited." |
| AI quiz, summary, mind map on Free **and Pro** | marked "Ultra": "The AI version is part of Ultra. The version made on this computer is free and unlimited." Nothing is sent |
| Learning page, audio, infographic **and the Smarter toggle** on Free and Pro | visible, marked "Ultra", one sentence on what it makes or does, and "Ultra is bought on desktop or web." Nothing is sent |
| Restore | "Restore checks your Tabula account for a plan. Pro purchases don't exist yet, so only Ultra can be restored today." |
| "The mobile app gives me everything" | Help text: "Tabula on your phone currently has no paid plan. That isn't a Pro purchase, so it doesn't unlock Pro here." |
| Pro theme preview | Badge "Pro, not available yet". Ultra users can use it |
| Release notes | "Pro verification was tested only with simulated purchases." Change only when store sandbox or live evidence exists |

Consequence for the owner: until mobile billing ships, **Ultra is the only way to get server AI**, and Pro income is zero.

### Dependencies on the future mobile project

| # | Mobile must | Until then |
|---|---|---|
| 1 | get a paid Apple developer account and a Play Console account; create products | no Pro |
| 2 | add Tabula sign-in (optional) | no shared benefits |
| 3 | pass `appAccountToken` / obfuscated account ID at purchase | purchases cannot be tied to a user |
| 4 | add "Link purchase", unlink, and restore | rows 29, 30, 34 are simulated only |
| 5 | send signed transactions and purchase tokens to our server. The mobile spec currently says "no server receipt validation" and must change | no verification |
| 6 | register server notification endpoints and turn on store grace periods. PROPOSED: Apple 16 days (options 3, 16, 28, VERIFIED); Google 14 days | rows 20–21 unproven |
| 7 | keep working for people who bought Pro without an account | purchase is device/store only |
| 8 | show extra timetables made on desktop to free users, never hide or delete them. Mobile's Free plan allows 1 timetable, desktop has no limit | sync could appear to lose data |
| 9 | **App Review risk.** Apple 3.1.3(b): an app may unlock things bought elsewhere if they are also available as in-app purchases (VERIFIED). Ultra is locked to desktop/web, so honouring Ultra inside the iOS app may be refused. Also, outside the US the iOS app may not point to other ways of paying without an entitlement (3.1.1). Google Play restricts steering too (VERIFIED) | not a desktop blocker. Settle with Apple's current rules before the mobile project promises Ultra benefits on iPhone |

## 8. Mismatch with mobile's own Pro list, and lifetime

Mobile's planned Pro has 11 items: unlimited timetables, large widgets, Lock Screen widgets, Live Activity, Watch app, loud alarms, AI import, exports, theme packs, extra attachment capacity, statistics. Desktop gates only server AI and themes. Planned mobile prices: €1.99/month, €11.99/year, €24.99 lifetime (mobile project spec; not live, UNVERIFIED in store price lists).

| Option | What the customer sees | Effect |
|---|---|---|
| **A. One Pro, listed per device (recommended)** | "On your phone: … On your computer: Pro themes and 5 AI flashcard sets a month." Exports and timetables stay free on desktop | no work lost; needs a clear comparison page; some items are free on one device and paid on the other |
| B. Align mobile to the desktop table | Pro = AI + themes everywhere | simplest promise; Pro on mobile becomes much thinner, mobile spec and pricing must be redone |
| C. Gate the same 11 items on desktop | same list everywhere | **conflicts with the locked desktop plan**; not proposed |

Open inside A: does **Ultra** unlock mobile's Pro features? Recommended promise: yes, "Ultra includes Pro", but only after dependency 9 is settled. "AI import" on mobile must not silently use the 5 server generations; decide in the mobile project. "Extra attachment capacity" on mobile must be described as space on the phone, not cloud space, because cloud space is the same for everyone (AI_AND_COSTS, section 9).

**Lifetime Pro carries 5 generations a month without an end date.** (Mobile Pro only. The owner's "no lifetime" decision is about Ultra and does not settle this question.)

| Item | Value |
|---|---|
| Net from €24.99, after 23% VAT and an assumed 15% store fee | about €17.27 (ESTIMATE; the 15% rate and eligibility are UNVERIFIED) |
| AI cost, typical use (five card sets on Small, three small and two large) | about $0.02/month, €0.24 a year (ESTIMATE) |
| AI cost, most expensive possible use every month (five card requests of maximum size on Small) | about $0.09/month, €1.00 a year (ESTIMATE) |
| Time until AI cost alone consumes the net price | about 17 years at maximum use; about 73 years at typical use |

Both costs are small, because Pro makes only flashcards and those run on Small. The main risk is the open-ended promise: model prices, storage, support and backend running costs continue with no income.

| Option | Trade-off |
|---|---|
| **A. Keep lifetime for mobile features and Pro themes; server generations included "while the service is offered", stated before purchase (recommended, wording needs a consumer-law check)** | honest and cheap; needs careful text |
| B. Lifetime without server generations | cleanest cost; but "Pro" then means two things and the locked "Pro = 5" needs an owner exception |
| C. No lifetime product | simplest; loses an option already planned for mobile |

Apple Family Sharing: PROPOSED off for Pro. Otherwise one purchase can give several people 5 generations each, and it brings the revoke case (row 27).

## 9. Flagged for a professional (no conclusion drawn)

- EU 14-day withdrawal right for digital services, consent wording at purchase, and refunds after partial use, above all for the yearly price.
- Whether time left must be refunded when a user deletes the account (row 37).
- Contracts and payments by minors; who may buy (PRIVACY question 6).
- How long billing records must be kept after account deletion.

## 10. Tests

All use synthetic users. "Simulated" evidence must not be reported as store evidence.

| # | Test | Expected |
|---|---|---|
| T1 | Same Stripe, Apple and Google event delivered 5 times, also in parallel | one state change, one message |
| T1a | Crash after the event is recorded and answered, before it is applied; then a provider retry, or none | the event is applied by the retry or the worker, once |
| T1b | Two events for one contract, the older provider answer arriving last | version conflict, re-fetch, newest state stored; no transaction open during the fetch |
| T2 | Same purchase claimed twice by one user | one contract |
| T3 | Second Ultra Checkout, including two tabs at once | blocked, or row 11 |
| T4 | Expired purchase sent as new | no access |
| T5 | Full and partial refund, reversed refund | rows 23–26 |
| T6 | Revoked and voided purchases | access ends at once; Ultra unaffected |
| T7 | Claim with another user's account reference; claim of an already linked purchase | refused, no email leaked |
| T8 | Purchase before linking, then link | rows 29–30 |
| T8a | Use 5 Pro generations, unlink, claim from another account; also delete the account and claim again | 0 left until the next month |
| T8b | Two Pro purchases on one account, 20 parallel requests | 5 in total |
| T8c | Pro: six flashcard requests in parallel with 5 left | five run, one refused; never above 5 |
| T9 | Different billing email | no effect anywhere |
| T10 | Invalid Stripe signature, changed body, old timestamp, wrong endpoint secret | rejected, nothing written |
| T11 | Apple payload with wrong certificate chain, bundle ID or environment; Google push with wrong audience | rejected |
| T12 | Replay of an old valid event after a newer state | ignored or re-read; state unchanged |
| T13 | "Deleted" before "created"; renewal after expiry; random orderings of each scenario | same final state as in-order |
| T14 | All webhooks dropped | periodic check reaches the right state |
| T15 | Pro + Ultra, each ending first | rows 15 and 16 |
| T16 | Failed payment, grace, recovery, no recovery | rows 18–22 |
| T17 | Account deletion with Stripe (including a failed cancel) and with store Pro | rows 37–38; no deletion while the Stripe cancel fails |
| T18 | 20 parallel requests with 1 generation left; Ultra balance enough for one | exactly one runs; `used + reserved` never above the limit |
| T19 | Retry with same ID during a job, after commit, after release and after 24 hours; crash between provider answer and commit | one charge or a free result, never two charges |
| T20 | Reset boundary, leap year, daylight-saving change, user in another time zone | month decided in UTC |
| T21 | Offline 29 and 31 days; clock back; edited, expired or other user's cache | section 6 |
| T22 | Paid theme active at downgrade while typing | no change until restart or click |
| T23 | Client writes to entitlement or usage tables; user A reads user B | denied |
| T24 | Sandbox purchase against production | refused |
| T25 | Texts of section 7 in all 12 languages | present, no "Buy Pro" on desktop, no lifetime Ultra |
| T26 | Monthly → yearly, yearly → monthly, undo, failed payment, switch twice in a month; second Checkout with the other price; unknown price ID | rows 45–47 and 10; one allowance; unknown price grants nothing |
| T27 | Google-backed request without the 18+ confirmation, after it was taken back, and with a changed client or cache | refused on the server, nothing reserved or sent |
| T28 | Free or Pro asks for AI quiz, summary, mind map, page, audio, infographic, lesson notes or Smarter, also with a changed app; any of these paid by a Pro reserve generation; Pro asks for a flashcard set | the flashcard set runs and counts 1; everything else is refused on the server, nothing reserved |
| T29 | Page refund reported twice, in parallel, for another user's or a released reservation, above the cap | at most one refund; others refused or sent to review, with the matching text |
| T30 | Provider switched off with jobs open; fallback on and off | released; row 50 |
| T31 | Parallel page, audio, image and quiz requests with units for only some of them; 20 images in one month with enough units | `used + reserved` never above the one allowance; released work gives its units back; no request is refused because of a count per tool |
| T32 | Script written, then abandoned; preview left open; balance covers the script but not the speech; balance used up by another request between the steps; script edited to 9,000, 9,001 and 27,000 characters | only a written script is charged; nothing stays reserved; step 1 is refused when both steps do not fit; the speech step is refused and the script kept; a script above 9,000 characters is not sent |

## 11. Owner choices

| # | Choice | Recommended default | Strongest alternative | If deferred | Latest useful decision |
|---|---|---|---|---|---|
| 1 | Offline theme grace | 30 days since last check | 14 days | cache format can be built, texts cannot be final | before M3 entitlement work |
| 2 | Reset boundary | calendar month, UTC, no rollover | billing month for Ultra (avoids two allowances in one paid month, worth up to €1.86 more, €2.17 with maximum refunds; more edge cases) | quota tables blocked | before M3 schema freeze |
| 3 | Ultra failed-payment grace | 14 days, then cancel (matches Stripe's default of up to 8 retries in 2 weeks, VERIFIED) | 7 days | Stripe settings and rows 18–19 open | before Stripe test-mode setup |
| 4 | Pro meaning across devices | option A, listed per device | option B, thinner mobile Pro | plans page stays vague; no desktop blocker while Pro is unsold | before mobile creates store products |
| 5 | Pro generations while Ultra is active | kept as an opt-in reserve, for flashcard sets only | hidden while Ultra is active (simpler, but pays for nothing) | row 6 and 15 texts open | before M3 AI work |
| 6 | Lifetime Pro | keep, generations "while the service is offered" | no lifetime product | none now; hard to change after the first sale | before mobile store products exist |
| 7 | Does Ultra unlock mobile Pro features? | intend yes, promise nothing until Apple's rule is checked | no, Ultra covers desktop + shared themes/AI only | do not advertise it | start of the mobile project |
| 8 | Show Pro before it can be bought | show with the honest text | hide Pro until available | plans page blocked | before M3 plans page |
| 9 | Family Sharing for Pro | off | on, one shared allowance per purchase | none now | before mobile store products exist |
| 10 | Apple / Google grace length | 16 / 14 days | 3 / 7 days | store defaults apply | mobile project |
| 11 | Yearly → monthly Ultra | at the end of the paid year | at once, Stripe credits the rest | portal setting open | before Stripe test-mode setup |
| 12 | Page refund cap | 2M units per account and month (true ceiling 14M units, plus uncharged failures) | no automatic refund, owner credits by hand | refund step cannot be built | before M3 page work |

## 12. Sources (read 2026-12-29 and 2026-12-30)

[Stripe webhooks: order, duplicates, retries, tolerance](https://docs.stripe.com/webhooks) · [Stripe subscription states](https://docs.stripe.com/billing/subscriptions/overview) · [Smart Retries](https://docs.stripe.com/billing/revenue-recovery/smart-retries) · [cancelling](https://docs.stripe.com/billing/subscriptions/cancel) · [changing the price or billing period](https://docs.stripe.com/billing/subscriptions/change-price) · [portal settings: plan switching, downgrades at period end](https://docs.stripe.com/customer-management/configure-portal) · [one subscription per customer](https://docs.stripe.com/payments/checkout/limit-subscriptions) (matches by Customer or email, so our own server check is the real guard) · [Apple notification types](https://developer.apple.com/documentation/appstoreservernotifications/notificationtype), [signedDate](https://developer.apple.com/documentation/appstoreservernotifications/signeddate), [notificationUUID](https://developer.apple.com/documentation/appstoreservernotifications/notificationuuid), [appAccountToken](https://developer.apple.com/documentation/appstoreservernotifications/appaccounttoken) (via Context7) · [Apple grace period](https://developer.apple.com/help/app-store-connect/manage-subscriptions/enable-billing-grace-period-for-auto-renewable-subscriptions) · [App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/) · [Google subscription lifecycle](https://developer.android.com/google/play/billing/lifecycle/subscriptions) · [Google notifications](https://developer.android.com/google/play/billing/rtdn-reference) · [Google verification](https://developer.android.com/google/play/billing/security) · [Google Play payments policy](https://support.google.com/googleplay/android-developer/answer/9858738)

UNVERIFIED: that the portal's "downgrade at period end" setting covers yearly → monthly of the same product (test in the sandbox); App Store Server API key and endpoint details; Google service-account grant steps; Google push retry schedule; store fee rates; mobile price points in the stores.
