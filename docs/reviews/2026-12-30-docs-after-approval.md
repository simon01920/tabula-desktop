# Review: older documents brought in line with the approvals

Date: 2026-12-30. Reviewer: independent QA; wrote none of the text. Scope: the uncommitted changes to `README.md`, `CLAUDE.md` and `docs/` on `feature/shell`, on top of `3ad6680`. Read-only; nothing was built and the application's files were not judged.

**VERDICT: REJECT, for three small text errors (B1 to B3).** The rest is accurate: progress, branches, reviews and approvals match the repository, and Exams and Absences are measured correctly from the concept.

## 1. Blocking

**B1. `CLAUDE.md` now contradicts itself (lines 8 to 10).** The edit replaced the heading `## Approval stops (hard)` and the P1 line, and left the old checkpoint line standing. The file says that the visual checkpoint is passed and, one line below, "no production shell or M1 UI before the owner approves a design direction". The approval stops now sit under "Start of every session". Every agent reads this file first. Fix: put the heading back; delete line 10.

**B2. DESIGN_SYSTEM §8.24 says that topic ticks exist; they do not.** The last table states "the ready tick and its date exist on the desktop (`examTopicCheck`)". It exists only in the data model specification. No crate and no command has it: an exam holds its topics as plain texts. So "3 of 5 topics ready", the segments, "Next to revise", "Revised on Sunday" and the tick itself have no data today, and they are most of the Exams page. Fix: say "specified, not built", and add it to the matching paragraph of PROJECT_STATE.

**B3. The list of missing data is not complete.** It is the list that tells an implementer what not to fake. Also missing:

| Drawn | Today |
|---|---|
| "4 of 12 lessons missed", percent | the app counts missed lessons only; the number of lessons held is computed nowhere |
| Catch-up pages, their steps and states, "what was covered" | belong to notes (M1), not started; the catch-up state is only specified |
| Linked page on the next-exam card | notes, not started |
| Flashcards on the exam page, with **Review** | not started |
| One row per subject | the app counts per subject **and lesson type**; a subject with lectures and labs gives two rows, each with its own limit |

One state is missing too: the mobile apps can also count **overall**, one total for the whole year instead of a limit per subject. That is the default for elementary and secondary schools, and parity row P-097 requires it. §8.24 describes only limits per subject: specify the overall case (P).

Without a held count the row's second line has no replacement text for a subject without a limit either.

## 2. Should be fixed in the same change

- **S1. A changed text is marked as drawn.** §8.24 gives "3 more before the limit" the mark V. All drawings, and the concept's source, say "3 more **allowed**". The new words are better, since the text must not claim what a school allows, and DESIGN_PROPOSAL already used them. But the owner approved "as drawn": mark it P with that reason, and name it to the owner as a deliberate change.
- **S2. DESIGN_SYSTEM §12.2 is out of date.** It says the shortcut table lacks four keys. SHORTCUTS now has all four as proposed. Remove the section, or say so, and the references to it in §8.
- **S3. The logo and start-up decision has not arrived.** DECISIONS names DESIGN_SYSTEM, PERFORMANCE and PROVENANCE as affected; none mentions it. PROJECT_STATE lists neither the decision nor its branch `feature/launch` among the work in flight.
- **S4. SHORTCUTS says "the views" are built.** Ctrl/Cmd+1 to 4 are; 5 (Review) is not. Ctrl/Cmd+K and N lead to a placeholder page.

## 3. Notes

- N1. With a limit as a number, "At the limit" and "Next one goes over" are the same state. Say which words are used.
- N2. KI-30 says "green on macOS and Windows ARM64" and links a review that calls both unconfirmed. The claim is right: the speech workflow passed on all three for `2a1df34`. Name that run beside the review.
- N3. PROVENANCE (not in this change) still says that Inter and Lucide "will be recorded here when added"; both are recorded.

## 4. What was checked

| Check | Result |
|---|---|
| Branches, merges, "30 editing commands" | right: the first batch is merged in `3ad6680`; the second has its own branch |
| CI green for the newest commits of `main` and `feature/shell` | right (`2a1df34`, `3ad6680`): Windows x64, Windows ARM64, macOS, interface |
| M0 not closed: criteria 4 and 5 | matches the M0 report, with criterion 6 met since by CI |
| Shell, Today, countdown, Inter, editing commands "reviewed" | each has a review that ends in PASS or in findings resolved |
| Owner's approvals | nothing goes beyond the quotes in DECISIONS, except S1 |
| Consistency of README, PLAN, ROADMAP, PROJECT_STATE | no contradiction found, apart from B2 and S3 |
| REUSE_MAP against PROVENANCE, NOTICE and the file header | agree: one adapted AFFiNE file, the Lucide drawings, nothing from AppFlowy |
| New shortcuts | no clash found; the marks "built", "in progress" and "proposed" are right except S4 |
| §8.23 and §8.24 against the concept | nine screenshots and the style source: sizes, colours, texts, order and both widths agree, except S1 |
| §10 exception | worded as one exception, no precedent: right |
| RELEASE_TEST_MATRIX §8 | right; follows N3 of the font review |
| Quoted links in the editing review | resolve; only the link targets changed |
| Link check | no dead relative link |
| Public safety | no private path or name, no description of third-party artwork in the changed text |

**Not checked:** the nine other screenshots, contrast values again, and the texts of these screens in other languages.

## 5. Reviewed content

`git hash-object`: CLAUDE `be40f645`, README `98dc9983`, ASSESSMENT `ae38bb18`, PLAN `107e2488`, PROJECT_STATE `d4271ec1`, ROADMAP `409922fe`, KNOWN_ISSUES `dc9d4c42`, DECISIONS `4a4cb43a`, DESIGN_SYSTEM `7655e927`, DESIGN_PROPOSAL `36333945`, REUSE_MAP `e74ae7e1`, SHORTCUTS `0d773673`, RELEASE_TEST_MATRIX `0a85d05e`, edit-commands review `23e99bbe`.

## 6. Re-review (same day)

**FINAL VERDICT: PASS.** B1 to B3 are fixed. Two rows of the new table need a small correction (R1, R2); they do not block.

| # | Status | Evidence |
|---|---|---|
| B1 | **RESOLVED** | the heading "Approval stops (hard)" is back, the stale line is gone |
| B2 | **RESOLVED** | §8.23 and §8.24 say at the start that they describe the look, not the data. Topic ticks are "Specified only" |
| B3 | **RESOLVED** | §8.25 rates every part I had named. §8.24 now describes the limit as a number, rows per lesson type, and overall counting. The last agrees with the mobile code: total first, no limit per row |
| S1 | **RESOLVED** | "3 more allowed" is the drawn text again; the other wording is choice 9 for the owner |
| S2 | **RESOLVED** | §12.2 is current; nothing refers to missing keys any more |
| S3 | **RESOLVED** | the decision and both branches are in PROJECT_STATE; the start-up is in DESIGN_SYSTEM and PERFORMANCE. PROVENANCE gets its row when the files arrive |
| S4 | **RESOLVED** | Ctrl/Cmd+5, the palette and new page are marked as not built |
| N1 to N3 | **RESOLVED** | "At the limit" is chosen for limits as a number; KI-30 names the workflow run; PROVENANCE is current |

**The table §8.25.** I compared more than twenty rows with the core, the commands, the bindings and DATA_MODEL, among them lessons held, catch-up and linked pages, flashcards, limits per type, overall counting, the grade of a past exam, the term switch, weights, topics, the period number and the missed lessons by day. The rows naming batch 2 agree with the code in its worktree. All are right, except:

- **R1. "Revision this week" is rated too low.** The task list already gives revision sessions: kind, subject, start and due time. This block is **Ready** as far as sessions exist. What is not delivered is the plan of one exam, because a task view does not name its exam, and making a plan.
- **R2. "Set reminder" in the exam's inspector is missing.** The core stores an exam's own reminder; no merged command changes it: "Not delivered".

**DESIGN_PROPOSAL §11, rows 9 to 12:** honest open choices. Each says what is missing today, and none is presented as decided.

**KI-30:** true to the leak review, and right to say that the runs on macOS and Windows ARM64 came after it.

**Links:** no dead relative link. **Not checked:** the code of batch 2 itself, which is unfinished; `feature/launch`.

Reviewed content: CLAUDE, DESIGN_SYSTEM, DESIGN_PROPOSAL, PROJECT_STATE, KNOWN_ISSUES, PROVENANCE, PERFORMANCE, SHORTCUTS, by `git hash-object`:

`a03607a0 5da83bcc 6ea94a1c 065a2a60 69ab645c 7b5078bb 6dd3f642 379a4bf8`
