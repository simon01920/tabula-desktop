# QA review: one AI allowance, no counts per tool

Date: 2026-12-31. Reviewer: independent Opus QA; wrote none of the reviewed text. Documents only.

Reviewed, uncommitted, over `66e371d` (`git diff -- docs/specs`):

| File | Blob |
|---|---|
| `docs/specs/VOICE.md` | `dd4c5bc823de3f5b862c5242efc7bc8788dbe5a0` |
| `docs/specs/AI_AND_COSTS.md` ("COSTS") | `940619ee9e952dca69db3b5ff1d9065b7a07fc64` |
| `docs/specs/AI_STUDY_TOOLS.md` ("TOOLS") | `615b5f757a1735d842f1913ccb29e4b72057fdc7` |
| `docs/specs/ENTITLEMENTS.md` | `36fbd23ae6f91d6e2f5a893e51d01f963a4972a9` |

Yardstick: the last row of DECISIONS. It is not reopened; nothing below proposes a count per tool.

**Current verdict: PASS after re-review (section 5), with leftovers in five other files to replace.** First verdict below.

## First verdict: PASS WITH CONDITIONS

The owner's decision is carried through. No Ultra quota per tool is left in the four files, Free and Pro are unchanged, and there is one meter. Two gaps matter more now that the counts are gone (F1, F2); both are fixed by a sentence or two. The leftovers in section 3 belong to the same change.

## 1. Findings

| # | Rank | Where | Finding | Fix |
|---|---|---|---|---|
| **F1** | condition | TOOLS §3.2 and §6, "Speech reserves the requested minutes" | **The weight does not hold if the script is longer than the choice.** The student picks 5 or 10 minutes, then may edit the script freely. The reservation follows the picked minutes and "we absorb any excess". A script edited to 30 minutes of speech would be paid by us. The former 30 minutes a month also limited this; now nothing does. Azure bills per character, so a dense script costs more than its minute weight too | "Speech reserves the minutes worked out from the **approved script** (characters ÷ 900, rounded up), at most 10. A longer script is not sent: 'This script is about {n} minutes. Shorten it to 10.' Speech stops at the reserved minutes." With Azure, take the weight from characters: **91 units per character** ($15 per million) |
| **F2** | condition | TOOLS §3.4, COSTS §3 (podcast, infographic: two requests) | **A student can pay for a script and then lack the units to have it spoken.** Each step is reserved alone, so step 1 (about 0.16M) is charged although step 2 (0.83M or 1.66M) never fits. That is a half-made result, charged | In the preview of step 1 show both: "Script up to {a}, then speech about {b}. {y} left." If the rest will not cover step 2, say so **before** step 1; the student may still go on. Same for the infographic brief. Add to T32 |
| F3 | should fix | COSTS §4 "Free failures", §5 "at most $1.49 whatever they are spent on" | True for units that are **charged**. Uncharged work also costs us: up to 10 failures a day, whatever their price. Ten failed 10-minute recordings are about $2.70 a day; the same number of card sets is a few cents. This existed before, but the sentence now promises more than the rule gives | "9M **charged** units cost at most $1.49; refunds and failures come on top (above)." Measure free failures by cost instead of number, for example 1M units a day (about $0.17). It protects against abuse and is no quota: nothing is taken from the student |
| F4 | should fix | COSTS §3.2 row 17, COSTS §6, ENTITLEMENTS §1, TOOLS §10, VOICE §5 | The same case has different texts. VOICE names need, balance and renewal date; row 17 has no date; the COSTS §6 line exists only as a proposal in VOICE B.5 | Use VOICE's sentence everywhere: "This needs up to {x} units and you have {y}. Your allowance renews on {date}." Then the ways out that fit the tool. Apply the B.5 line to COSTS §6 now |
| F5 | note | TOOLS §9, "What 9M units buy" | The division is right, but a request is **reserved** higher than it is used, so the very last small item may not start: about 38 small pages instead of 39, 171 to 173 ten-question quizzes, 256 summaries. The five figures for the owner are not affected | Add "about" to the column title |

## 2. What was checked

**1. Quotas.** Gone from COSTS §3, §4, §5, §8.4, §11, TOOLS §6, §7, §9 to §12, ENTITLEMENTS §1, row 45, §4, §5, §7, T31, and VOICE. ENTITLEMENTS keeps no counter per tool and T31 now tests that none refuses. **Free (0) and Pro (5 a month, Normal only, four tools) are untouched.** What remains is rightly not a quota: size of one request, two at once, 10 an hour and 30 a day, the refund cap (against abuse), the total spend guard.

**2. One meter.** Weights are defined once, in TOOLS §3.2; COSTS and ENTITLEMENTS point to it, and VOICE repeats only the two Large weights, correctly. Reserve, commit, release and refund read the same in all of them. VOICE adds no second meter.

**3. Estimate and refusal.** The whole request is reserved before it starts, so one request can never run out in the middle, and a cut-off or unusable answer is released. This holds in all four files. Exceptions: F2 (two-step tools) and the wording in F4.

**4. Bounds of one request.** 60,000 input and 12,000 output tokens are described as safety bounds in COSTS §4 and VOICE §5; learning pages have their own output cap. VOICE's "about 155 minutes" is right (I get 156).

**5. Arithmetic.** One unit = $0.000000165.

| Claim | Recomputed | Status |
|---|---|---|
| Lesson of 45 minutes, about 207,000 | 19,000 × 5 + 8,000 × 14 = 207,000 | correct; speaking speed and answer length are **estimates** |
| "At most 298,000 for up to 60 minutes" | 26,000 × 5 + 12,000 × 14 = 298,000 | **do not quote it any more.** It came from the withdrawn 26,000-token rule and is no longer in VOICE. Now: 60 minutes usually 253,000, preview "up to 302,750", more for a fast speaker |
| 43 lesson notes of 45 minutes | 9M ÷ 207k = 43.5 | correct |
| 19 large pages | ÷ 0.46M = 19.6 | correct |
| 4 ten-minute podcasts | ÷ 1.86M = 4.8 | correct |
| 21 infographics | ÷ 0.42M = 21.4 | correct, at a $0.05 picture; the model is not chosen |
| 41 quizzes of 30 questions | ÷ 216k = 41.7 | correct |
| 9M cost at most $1.49 | 9M × $0.000000165 = $1.485 | correct for charged units (F3) |
| Typical use 5.1M | 1.4 + 0.9 + 2.0 + 0.8 = 5.1M, $0.84 | adds up; the usage pattern is an **estimate** |

Prices are verified in the documents; token counts, minutes per script and usage are estimates. I did not open the speech and image price pages again.

**6. Does any item cost us more than its units?**

| Item | Price in units | Weight | Result |
|---|---|---|---|
| Small | 1 / 4 | 1 / 4 | exact |
| Large | 4.67 / 14 | 5 / 14 | covered |
| Sonnet | 12.1 / 60.6 | 14 / 67 | covered |
| GPT Sol | 13.3 / 66.7 | 14 / 67 | covered |
| Gemini speech, a minute | 163,636 | 166,000 | covered for the sound; the margin of 2,364 units ($0.0004) must also carry the script's input tokens. State that price when the model is chosen |
| Azure speech, a minute | 81,818 at 900 characters | 82,000 | **no margin**: every script above about 902 characters a minute costs more than it is charged. See F1 |
| Picture | price ÷ unit | same | covered by definition; round up, and include any charge for the brief's text |

So no item breaks the allowance as long as F1 is fixed. **The weights carry the cost; no count is needed.**

## 3. Leftovers: exact replacements

**`docs/PLAN.md` line 257:**

> | Size of the one Ultra allowance (9M units proposed; no counts per tool, decided 2026-12-31); speech and image providers; whether under-18s may use the non-Google AI features | Proposed / open | Owner | before M3 B10 |

**`docs/PLAN.md` line 163 (not in the author's list):** replace "monthly limits hold under parallel requests" with:

> the one allowance is never exceeded under parallel requests, and no request is refused because of a count per tool

**`docs/specs/OWNER_GUIDES_OUTLINE.md` line 82:** replace "plus the monthly limits (10 pages, 30 minutes, 15 images, PROPOSED)" with:

> all drawn from one monthly allowance (9M units, PROPOSED) with no count per tool

**`docs/specs/SYNC_CONTRACT.md` line 452:** replace the first sentence with:

> There is no monthly count per tool. A whole allowance of 9M units spent only on infographics, the largest artefacts per unit, makes about 21 pictures or at most about 84 MB a month (ESTIMATE), so the proposed 500 MB lasts almost six such months without other files.

The second sentence stays ("With a full allowance a new artefact …"), but there "allowance" means **storage**: write "With full storage". Line 449: drop "; 30 minutes would be 14.4 MB".

**`docs/specs/VOICE.md` Appendix B.4, third point:**

> - **§5, rows "Ultra" and "Ultra, per tool":** no change; lesson notes are already named there.

**Research report on voice:** the correction at its top is clear. The body still shows "15 lessons a month" (summary point 5, P3, §4.3) and "a monthly counter for lessons" (§6.5). Acceptable as history; a "withdrawn" mark at P3 would help.

## 4. Other checks

`bash .work/linkcheck.sh`: clean. No private paths or names. Nothing was built or run.

## 5. Re-review

Same day, same reviewer. Two owner decisions came in between: **12,000,000 units a month**, and **Pro's five generations make flashcard sets only**. Reviewed, uncommitted, over `25efa97`: VOICE `158baedc`, COSTS `85c55119`, TOOLS `354d3b9b`, ENTITLEMENTS `fc6c52a1`, and the changed lines of PLAN, OWNER_GUIDES_OUTLINE and SYNC_CONTRACT.

### Final verdict: PASS

The four specifications are right and agree with each other. Replace the sentences in 5.3 in the same change; they still promise Pro more than the owner decided.

### 5.1 Conditions of the first round

| Item | Result |
|---|---|
| F1 speech | **Fixed.** Reserved from the approved script, at most 10 minutes (9,000 characters); longer is not sent. Azure 91 units per character ($15 per million = 90.9). An overrun up to 10% is ours and bounded. T32 tests 9,000, 9,001 and 27,000 characters |
| F2 two steps | **Fixed.** Both costs before step 1; step 1 refused if both do not fit; the case where another request uses the units in between is covered |
| F3 ceilings | **Fixed.** "Charged units"; refunds and failures come on top. Free failures now also stop at 2M units a day (about $0.33) |
| F4 one text | **Fixed.** Same sentence with the renewal date in COSTS §3.2 and §6, TOOLS §10, ENTITLEMENTS §1, VOICE §5 |
| F5, 60 minutes | **Fixed.** "About how many"; preview "up to 302,750"; 298,000 is gone |
| Leftovers | PLAN 163 and 257, OWNER_GUIDES 82, SYNC_CONTRACT 452 and VOICE B.4 **fixed** (28 pictures, 112 MB: right). SYNC_CONTRACT line 449 still says "30 minutes would be 14.4 MB": drop it |

**12M:** no 9M or 11M left in the specifications. Only the voice research body keeps 9M, as history with a "withdrawn" mark. The table of what 12M buys is right (57, 26 / 52, 6 / 12, 28, 55 / 230, 342), except one line: a **large Smarter page** really uses about 2.05M and reserves about 2.4M, so the sixth would not start. Write **5**, not 6.

### 5.2 Pro: flashcard sets only

Consistent in ENTITLEMENTS (§1, rows 4, 6, 15, §4, §5, §7, §8, T8c, T28, choice 5), COSTS (§2, §3, row 19, §6, §8.1), TOOLS (§1, §3.3, §9, §10) and VOICE (§6). The on-device tools stay free everywhere. Pro cost rechecked: 3 × $0.0017 + 2 × $0.0079 = $0.02; 5 × $0.0178 = $0.09. The totals of COSTS §8.3 follow.

One gap: the Ultra column of the plans page (ENTITLEMENTS §7) says "Includes Smarter, learning pages, audio and infographics." It should now also name what Pro no longer has: **"Includes AI quizzes, summaries, mind maps, learning pages, audio, infographics and Smarter."**

### 5.3 Exact replacements elsewhere

The author named three places. I found **two more** (ARCHITECTURE, RELEASE_TEST_MATRIX).

**`docs/specs/PRIVACY.md` line 66:**

> | Flashcards (Pro, Ultra); quiz, summary, mind map (Ultra) | selected text or extracted file text, block numbers, language | text model |

**`docs/specs/OWNER_GUIDES_OUTLINE.md` line 72:**

> | 1 | What server AI does | flashcards (Pro: five sets a month; Ultra); quiz, summary, mind map, learning page, audio, infographic, lesson notes and the Smarter option (Ultra only). On-device tools are separate, free and always work | — |

**`docs/DESIGN_PROPOSAL.md` lines 228 to 230:**

> | Quiz | yes | Ultra | a quiz block in the note | `page/{id}/quiz/…` in the page area |
> | Mind map | yes | Ultra | a mind map block: an outline in the note, editable | the drawing in the page area, read-only |
> | Summary | outline | Ultra | ordinary blocks in the note, marked as made by AI | in the note |

Line 227 (Flashcards: Pro, Ultra) stays.

**`docs/ARCHITECTURE.md` line 140, first sentence:**

> Features: flashcards (Pro and Ultra); quiz, summary, mind map, page, audio, infographic, lesson notes, and the **Smarter** option (Ultra only).

**`docs/specs/RELEASE_TEST_MATRIX.md` line 116, first half:**

> Free and Pro see AI quiz, summary, mind map, page, audio, infographic, lesson notes and the Smarter toggle marked "Ultra", nothing is sent, and a direct server call for any of them is refused; Pro can make a flashcard set, and it counts 1 of 5;

The rest of the row stays, with "limits reached refused with reset date" changed to "a request the allowance cannot cover is refused with the renewal date".

### 5.4 "What Ultra costs to run and what is left" (COSTS §5.1)

**Every figure recomputed; all agree to the cent.**

| Input | Checked at the source, 2026-12-31 |
|---|---|
| €1 = $1.0662 | ECB, 2026-12-29; 1.0597 on 2026-12-30: **correct** |
| Stripe 1.5% + €0.25, subscriptions 0.7%, tax 0.5%, Managed Payments 3.5% on top, premium cards 2.8% | Slovak price pages: **correct** |
| VAT 23% | Act 222/2004 § 27, version of 2027-01-01: **correct** |
| Supabase from $25 | **correct**. €23.45: five typical customers with VAT, four without |
| Apple 15%; Google 10% + 5% in Europe | **correct**; which Google rate applies depends on programme and region |

| AI cost | €7.99, no VAT / VAT | Markup | €60, no VAT / VAT | Markup |
|---|---|---|---|---|
| 5.1M, €0.79 | 6.77 / 5.24 (85% / 66%) | 10.1 | 4.08 / 3.12 (82% / 62%) | 6.3 |
| 12M, €1.86 | 5.71 / 4.17 (71% / 52%) | 4.3 | 3.01 / 2.05 (60% / 41%) | 2.7 |
| 14M, €2.17 | 5.40 / 3.86 (68% / 48%) | 3.7 | 2.70 / 1.74 (54% / 35%) | 2.3 |

Pro at €1.99: 1.99 ÷ 1.23 × 0.85 − 0.02 = **€1.36**, 68%.

**Definitions** are stated and used the same way throughout. Nothing is counted twice: failures are left out here and appear only in §8; the refund units are only in the ceiling row.

**Should add, one line each:**

1. **"Markup" here is price ÷ AI cost**, with VAT still in the price and no other cost counted. In business the word usually means profit ÷ cost. For the owner say "**the price is about 10 times the AI cost**". The share of the price left also counts VAT as price; measured on income without VAT, typical use leaves 81% (monthly) and 77% (yearly).
2. **Missing: VAT on what we buy.** Services from abroad (AI provider, Supabase) can carry Slovak VAT that the buyer must pay itself (VAT Act § 69(2) and (3), § 7a). A business registered as a VAT payer can normally deduct it. One that is **not** cannot, so in the "no VAT" columns the AI cost could be up to 23% higher: €0.18 less at typical use, €0.43 at 12M, €0.50 at the ceiling. No case turns negative. This is my reading; it is the same question for the accountant.

**What is not included is clear:** back-end plan and usage, storage, failed requests, refunds, dearer cards, taxes, the owner's time. The stores' share is inside the Pro figure.

### 5.5 Other checks

`bash .work/linkcheck.sh`: clean. No private paths or names. Speech and image prices were not opened again.
