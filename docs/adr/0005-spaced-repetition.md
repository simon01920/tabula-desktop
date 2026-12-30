# ADR-0005: Spaced repetition

Status: **Accepted** by the owner 2026-12-30 (P1 approval). Written 2026-12-29. Nothing is implemented or measured.
Related: [ARCHITECTURE](../ARCHITECTURE.md), [ADR-0002](0002-sync-and-conflicts.md), [DATA_MODEL](../specs/DATA_MODEL.md). Labels: **OBSERVED** = read at a source; **ASSUMED** = judgement or unchecked.

## Context

The brief asks for FSRS or SM-2, with local review free on every plan and working offline. Review happens on several devices, so progress must merge without losing reviews. Most users are pupils who study for a date, not lifelong learners.

| | SM-2 | FSRS-7 |
|---|---|---|
| Idea | fixed rule: 1 day, 6 days, then multiply by an ease factor | model of forgetting: pick the interval at which predicted recall falls to a target, e.g. 90 % |
| State per card | repetitions, ease, interval | stability, difficulty |
| Parameters | fixed | 34; usable defaults |
| Predicts the chance of recall | no | yes |
| Our code | about 50 lines, no dependency | the `fsrs` crate |

**Evidence (OBSERVED).** In the [open benchmark](https://github.com/open-spaced-repetition/srs-benchmark) over Anki users' reviews, FSRS-7 has a log loss of 0.340 when trained per user and 0.362 with default parameters (lower is better). So the defaults keep most of the benefit.

**Limits of that evidence.** We found no randomised trial with learners. The data comes from Anki users, probably mostly adults (ASSUMED). It is unproven for pupils cramming for a test. **Do not print "x % fewer reviews" in marketing.**

## Decision

1. **FSRS-7** through the [`fsrs`](https://docs.rs/fsrs/7.0.0/fsrs/) Rust crate, exact version pinned (7.0.0 today), inside `tabula-core`. Licence BSD-3-Clause: permissive, needs its notice in `NOTICE`. Its normal dependencies contain no machine-learning framework (OBSERVED).
2. **Default parameters, desired retention 0.90.** No parameter training in v1.
3. **The review log is the truth.** Append-only; card state is derived from it.
4. **No random "fuzz" on intervals** in v1, so the same log always gives the same schedule.
5. Local review never needs an account, a plan or a network. No code path in review may call the server.

**Alternative: SM-2.** Choose it if the crate fails to build or misbehaves on any target, or on iOS later. The log stores ratings, not algorithm state, so switching means replaying the log with another function; no review is lost.

**Rejected:** `ts-fsrs` in the WebView (logic would leave the shared core); `rs-fsrs` (last release 2024).

## Data rules

Exact fields: [DATA_MODEL](../specs/DATA_MODEL.md).

| Data | Status | Sync |
|---|---|---|
| Card: front, back, kind, source note and block, suspended | authoritative row | last write wins per field |
| Review: card, UTC time in ms, time zone, rating 1–4, duration, algorithm and version. Undo and reset are entries of their own kind | authoritative, **never edited or deleted by review actions** | union by id: the same review arriving twice counts once |
| Card state: stability, difficulty, due time, counts | **derived**, rebuildable | never synced |
| Parameters | built into the app in v1 (defaults), so nothing is stored. If training is added later, a parameter set becomes an ordinary synced row | – |

- **Replay order:** `(reviewed_at, id)`. Two devices that reviewed the same card offline both keep their reviews. The state becomes what it would be if both had happened in time order.
- **Wrong clock in the future:** an entry dated 2035 would sort last in every replay, and a later "Start over" would have no effect. So the 5-minute guard of [SYNC_CONTRACT §4.3](../specs/SYNC_CONTRACT.md) also applies to `reviewed_at`, for reviews, undos and resets, **before the first acknowledgement**. Repair: shift the unacknowledged entries by the measured clock error, none later than server time, order strictly kept (at least 1 ms apart), then rebuild the card state. Acknowledged entries never change. Without an account there is no server time; the repair happens at the first sync.
- **Never** sync stability or due dates as last-write-wins: one device's reviews would erase the other's.
- **Undo** appends a review entry that points to the undone one. Replay skips both.
- **Deleting a card** hides it and keeps its log, so restore brings progress back. Account erasure removes everything.
- **Source edited, regenerated or deleted:** the card and its history stay. A changed source offers an update of the text; accepting it keeps the history. "Start over" appends a reset entry; replay begins after it and nothing is deleted. Card creation, duplicates and review screens: [FLASHCARDS](../specs/FLASHCARDS.md).

## Time rules

| Question | Rule |
|---|---|
| How much time passed? | Real elapsed time between UTC instants, as fractional days (the crate has `next_states_with_elapsed_days`, OBSERVED). Time zones and DST do not matter. Negative values from a wrong clock become 0. |
| When does a study day start? | 04:00 local time, configurable. Studying at 00:30 still belongs to the evening before. |
| Is a card due today? | Yes, if `due_at` is before the next study-day start in the device's **current** time zone. |
| Next interval | *Again*: the card returns later in the same session. Other ratings: whole days, at least 1. |
| Daily limits | Count log entries since the last study-day start. Travel can make one day short or long; accepted. |
| DST | If 04:00 does not exist, use the next valid time; if it occurs twice, use the first. Same rule as the reminder planner. |

**Long first intervals.** The crate's documentation example gives a new card 4.8 days for *Good* and **53.9 days for *Easy***. A pupil with an exam in three weeks would not see that card again before it. Two parts:
- v1: a maximum interval setting, proposed default 180 days.
- If a card's source is linked to an upcoming exam, cap the due date to at least one review before the exam. This is **PROPOSED** and needs its own test. The cap changes only when the card is shown, never the stored log.

## Consequences

**Good:** offline, free and mergeable; the algorithm can change later; the mobile apps can reuse the crate.

**Bad:**
- One more dependency chain (`ndarray`, `rayon`, `wide`, …) in `tabula-core`. Building it for iOS is unproven.
- Floating-point results may differ in the last digits between processors (ASSUMED), so two devices can rarely disagree by a day at a rounding edge. Accepted, because state is not synced and the log is identical.
- Upgrading the crate can move due dates. Treat it like a migration: golden test, release note, recalculated state.
- Training parameters needs hundreds of reviews per user (ASSUMED). Deferred.

## Validation plan (M2, none run yet)

| Test | Pass |
|---|---|
| Golden: fixed review sequences against the crate's published example and stored outputs | equal within a fixed tolerance on all three targets |
| Property: shuffled, duplicated logs from 2–3 devices | same derived state as in-order delivery |
| Drop and rebuild card state | identical; log bytes unchanged |
| Undo, undo after sync, undo of a missing review | card state as if the review never happened; no crash |
| Time: DST both ways, zone change in mid-session, midnight, 03:59 and 04:00, wrong clock | rules above hold; no negative or absurd interval |
| Clock ten years ahead: review, "Start over", then first sync | entries repaired before acknowledgement, order kept, reset effective, same schedule on both devices |
| Interrupted session: kill the app after each rating | every acknowledged rating kept; the session resumes offline |
| Network blocked, no account, Free plan | full review works; zero network calls |
| Cost: 3,000 cards with 100,000 reviews, full rebuild | time reported; proposed under 1 s, off the UI thread |
| Build for x64, ARM64 and macOS; compile check for an iOS target | builds, or the iOS gap is reported |

Decision owner: lead. Reopen if a build target fails, or if beta feedback shows review load or exam timing is wrong for pupils.
