# Tabula Desktop — further education features (proposals)

Status: **proposals only**. Nothing here is in scope until the owner approves it. Examples are synthetic.

All 12 are on-device and offline, with no server AI.

Effort is relative: **S** = one view or block on existing data; **M** = new flow plus new stored state; **L** = a new engine (none proposed). Any new stored field must be checked against the schema shared with mobile (additive only; older clients must not drop it).

## Ranked proposals

### 1. "Last time" recap card
**Problem:** A new lesson starts and the student cannot remember where the previous one ended.
**Interaction:** A new lesson page for, say, Tuesday Physics shows a collapsed card: "Last Physics lesson, Thu: *Momentum*". The student first types one line of what they remember (skippable), then expands to see that page's headings, callouts and homework.
**Impact: High.** Retrieval before re-reading, spaced at the timetable's natural interval (Roediger & Karpicke 2006; Cepeda et al. 2006).
**Effort: S.** Picking the right previous lesson across rotations and cancellations. Builds on lesson-bound pages and templates (M2).
**Risks:** Friction while class is starting; never block typing, and allow turning it off per subject.
**Priority: Include in v1.**

### 2. Exam topic retrieval check
**Problem:** "I've read it all" is mistaken for "I can recall it".
**Interaction:** On an exam, "Check myself" shows one topic at a time, such as *Photosynthesis*. The student writes or says what they know, opens the linked pages and cards, and marks **missed / partly / got it**. Missed topics go first in the next study session.
**Impact: High.** Free recall with feedback is among the best-supported techniques (Karpicke & Blunt 2011; Dunlosky et al. 2013).
**Effort: M.** Per-topic state (topics are plain strings today) and topic-to-page links; renaming a topic must keep its history. Builds on exam-topic checklists, revision planner, cards.
**Risks:** Self-marking can be generous. No scores or percentages that look like a predicted grade.
**Priority: Include in v1.**

### 3. Study sessions that open with material
**Problem:** A session saying "Study Biology, 45 min" leaves the student to decide what to do, so they reread or postpone.
**Interaction:** **Start** on a planned session opens focus mode with the assigned topic, its pages and the due cards for that subject. The first step is recall, then review. **Done** completes the existing study task.
**Impact: High.** Turns a calendar entry into a concrete action and makes retrieval the default (Dunlosky et al. 2013).
**Effort: S** (assumes #2). Builds on revision planner, focus mode, SRS.
**Risks:** Scope creep into a timer and time-tracking product; neither is proposed.
**Priority: Include in v1.**

### 4. Cue column and hide-to-recall
**Problem:** Rereading notes feels productive and teaches little.
**Interaction:** A Cornell-style template adds cue questions beside the notes. **Self-test** blurs the notes and leaves the cues; the student answers, then reveals row by row.
**Impact: High.** Retrieval practice and self-generated questions (Dunlosky et al. 2013). The benefit comes from the hiding, not the layout.
**Effort: S–M.** A two-column block that survives Markdown export and narrow windows. Builds on block editor, templates (M1).
**Risks:** Blur must also hide text from screen readers until revealed, with a keyboard reveal.
**Priority: Include in v1.**

### 5. Confidence before reveal
**Problem:** Students stop studying cards they only think they know.
**Interaction:** An optional **sure / unsure / no idea** choice before revealing an answer. The session end lists "Sure, but wrong" cards to look at again.
**Impact: Medium–High.** Targets metacognitive calibration; confidently held errors tend to be corrected well once shown (Butterfield & Metcalfe 2001).
**Effort: S.** One control and one field in the review log. Builds on flashcards and SRS; also usable in #2.
**Risks:** Extra click per card, so off by default for quick reviews. Keep it out of the scheduling algorithm at first.
**Priority: Include if cheap.**

### 6. "What do I need?" grade goal
**Problem:** Students cannot tell what a coming test means for their average.
**Interaction:** On a subject's grades, the student enters a target average and the next item's weight. Tabula shows the needed value, or says one item cannot reach it.
**Impact: Medium.** Helps realistic goal setting and prioritising; no direct learning-science claim.
**Effort: S.** Catch: grades have **no "best" direction or scale** today, and in Slovakia 1 is best while percentages run upwards. It needs a per-subject scale setting. Builds on weighted averages.
**Risks:** Grade anxiety. Open only on request, neutral wording, and label it arithmetic, not a school's rounding rule.
**Priority: Include if cheap.**

### 7. After-the-test note
**Problem:** A returned test is filed away and the same gaps reappear.
**Interaction:** When a grade is linked to an exam, Tabula offers: tick the topics that went wrong and write one line on why. Ticked topics appear on the subject page and are preselected for the next exam on that subject.
**Impact: Medium.** Error review with self-explanation (Chi et al. 1994); useful only if the student revisits it.
**Effort: S** (assumes #2). Builds on grades linked to exams, #2.
**Risks:** Feels like dwelling on failure; always skippable.
**Priority: Include if cheap.**

### 8. "When will you do it?" homework plan
**Problem:** Homework is recorded and then left until the night before.
**Interaction:** After `/homework` or quick-add, chips offer real gaps: "Wed free period 3" or "today 17:00". Picking one sets a reminder reading "When free period 3 starts, do Math p. 42".
**Impact: Medium.** Implementation intentions improve follow-through (Gollwitzer & Sheeran 2006).
**Effort: S.** Reuses the planner's slot finder and reminders. Builds on tasks, planner, quiet hours.
**Risks:** Notification fatigue. No streaks and no nagging after a miss.
**Priority: Include if cheap.**

### 9. Mixed review in a free period
**Problem:** Subjects are revised in single blocks, just before each exam.
**Interaction:** The planner offers a 25-minute "Mixed review" in a free slot, with due cards and missed topics shuffled across two or three subjects. The student accepts, moves or dismisses it.
**Impact: Medium.** Interleaving has good evidence for telling similar problem types apart (Rohrer & Taylor 2007); the evidence for mixing unrelated school subjects is much weaker. Spacing still helps.
**Effort: M.** A second kind of session in the planner, shared with mobile. Builds on revision planner, SRS.
**Risks:** Feels harder than blocked study; too many suggestions crowd the day.
**Priority: Defer.** SRS already spaces reviews.

### 10. Weekly review page
**Problem:** Overdue tasks, missed lessons and near exams are spread over several screens.
**Interaction:** On request, a page lists done and overdue tasks, absences without catch-up, and exams in the next 14 days. The student answers "What matters most next week?"
**Impact: Medium.** Supports planning and self-monitoring; effect depends on regular use.
**Effort: S–M.** A generated page from existing queries. Builds on daily notes, tasks, absences, exams.
**Risks:** Becomes a guilt list; show three priorities before any backlog.
**Priority: Defer.**

### 11. Subject glossary from marked blocks
**Problem:** Definitions and formulas are buried across many pages.
**Interaction:** Blocks marked **definition** or **formula** appear in one list per subject, each linking to its source. One click makes cards.
**Impact: Medium.** Lower search load; the learning gain comes from the cards, not the list.
**Effort: S–M.** A block attribute and an index. Builds on editor, `/flashcards`.
**Risks:** Overlaps flashcard extraction; drifts towards a general database.
**Priority: Defer.**

### 12. One-page exam sheet
**Problem:** Students copy everything instead of choosing what matters.
**Interaction:** From an exam, the student sends blocks to a sheet with a hard one-page meter, rewrites to fit, and prints.
**Impact: Low–Medium.** Selecting and condensing helps only when done in the student's own words; summarising rates low without training (Dunlosky et al. 2013).
**Effort: M.** Reliable page-fit and print layout across platforms. Builds on editor, printing or export.
**Risks:** Used as a cheat sheet in the exam; layout work outweighs the benefit.
**Priority: Reject for now.**

**Also dropped:** reading-time estimate (little learning value) and a subject time-logging timer (effort spent measuring, not studying).

## Shared risks
Many users are minors. Confidence marks, topic marks and grade goals are sensitive study data: keep them local by default, include them in export and delete, exclude them from share links and server AI, and decide on sync explicitly. Every prompt is skippable.

## Summary

| Rank | Feature | Impact | Effort | Priority |
|---|---|---|---|---|
| 1 | "Last time" recap card | High | S | Include in v1 |
| 2 | Exam topic retrieval check | High | M | Include in v1 |
| 3 | Sessions that open with material | High | S | Include in v1 |
| 4 | Cue column and hide-to-recall | High | S–M | Include in v1 |
| 5 | Confidence before reveal | Medium–High | S | Include if cheap |
| 6 | Grade goal | Medium | S | Include if cheap |
| 7 | After-the-test note | Medium | S | Include if cheap |
| 8 | Homework "when" plan | Medium | S | Include if cheap |
| 9 | Mixed review in free periods | Medium | M | Defer |
| 10 | Weekly review page | Medium | S–M | Defer |
| 11 | Subject glossary | Medium | S–M | Defer |
| 12 | One-page exam sheet | Low–Medium | M | Reject for now |

## Recommended cut: five features

| Milestone | Features | Effort |
|---|---|---|
| M1 (notes MVP) | #4 cue column and hide-to-recall | 1 S–M |
| M2 (school blocks, cards, SRS) | #1 recap, #2 topic check, #3 session launcher, #5 confidence | 1 M, 3 S |
| M3 (accounts, sync) | No new features; only the sync decision for the new state | — |

Total: **1 M, 1 S–M, 3 S**, most of it in M2. If M2 is tight, drop #5 first. If there is room, add #8.

**The owner approves the final selection.**
