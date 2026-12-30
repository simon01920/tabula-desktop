# QA review: W4 extension (null and duplicate cases, derived IDs, day cycle, now/next)

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content). Follows [the first W4 review](2026-12-30-w4-fixtures.md).

## Verdict: REJECT (first round); PASS after the fixes, see section 6

**The data is correct; every fixture may stay as it is.** One blocking finding: the generator contains copied mobile source that is recorded as original (B1). The fix is short and must not change one output byte, so the re-check is: diff of `Schedule.swift` or `PROVENANCE.md`, plus one identical regeneration.

## 1. Reviewed content

Uncommitted working tree; delta against `0c9b50b`. SHA-256 over the list below (`<blob>  <path>`, LF):
`d12ca2aa001b7c4bc1f3107bfb9b1aba382bf7c35e92c0b6ce3cfdc00214490b`

```
c30e48843ca615ed7692dbb4892fec6b0cea9c25  tests/fixtures/README.md
3cfbbea48bd80b48873067b94542497a416f54dc  tests/fixtures/desktop/day-cycle.database.json
33a703deb7f28a918fec2b57d6ead75f680d77ea  tests/fixtures/desktop/day-cycle.keeps-breaks.results.json
e72d90bf5ac1d6f5745d6c5c9cc7faca64c07386  tests/fixtures/desktop/day-cycle.results.json
3f8eeb7f109286d380f371b12f0a2a0f379650be  tests/fixtures/desktop/now-next.json
208416d0b2ab244881ef87b9609a5d577f4c17bd  tests/fixtures/merge-vectors/README.md
a72f8e94672e756e3852d921c20a6f4b6b217814  tests/fixtures/merge-vectors/cleanup.json
c9c6d61f4de81cbc986c2741067c7ab6dc29bdee  tests/fixtures/merge-vectors/clock.json
c03219629533e9ab6a49a68b0de1859f1d28b2bb  tests/fixtures/merge-vectors/database-merge.json
6f2c4795d73ee84f4b35124176eddd65deffe380  tests/fixtures/merge-vectors/derived-ids.json
bf506a5f518bdb9cc3a41e254544f4e311d85627  tests/fixtures/merge-vectors/duplicates.json
d00727e79108ab5c64456e5fec765e038772f4a5  tests/fixtures/merge-vectors/record-merge-random.json
d8e99dcff323047472980f61942763c1abfc3967  tests/fixtures/merge-vectors/record-merge.json
7e0c9817e74db44c374cbe4e9bb245b16238852b  tests/fixtures/merge-vectors/secondary-merge.local.database.json
d624f9e56ccc9302c99be69e60fba8b3ab44069c  tests/fixtures/merge-vectors/secondary-merge.merged.database.json
fc645f6670996c04a3cfddf6ef4f74e26f630faa  tests/fixtures/merge-vectors/secondary-merge.remote.database.json
a60328ba92c733a75eb95f77b3f0ba85a860b51a  tests/fixtures/merge-vectors/stamper.json
59dbacdb30133763479419826123f17034a09a07  tests/fixtures/scenarios.json
5b21d6fd4240b94bbc625f816869b83025399c31  tools/merge-vectors/Package.swift
629492df1f2532d2ca4d1fb65de7a610bb8d8f56  tools/merge-vectors/Sources/MergeVectors/Clock.swift
4d4d9beaa4686048beca2f88a1d8735f847c2b41  tools/merge-vectors/Sources/MergeVectors/Database.swift
747ae9fa52d02aed8ca9f45758b39563bc7a3202  tools/merge-vectors/Sources/MergeVectors/Edge.swift
daedb365371a9f5196a86ed789eba437fa05f7dd  tools/merge-vectors/Sources/MergeVectors/MergeVectors.swift
1ace0dcce40d38a884b982c45c8e13d86e455815  tools/merge-vectors/Sources/MergeVectors/Random.swift
bb98aeba49cb25ba317cb1214f74ce86626c9ebc  tools/merge-vectors/Sources/MergeVectors/Records.swift
5890515b211bf30fe7db4bbf3619593b231495c7  tools/merge-vectors/Sources/MergeVectors/Schedule.swift
5465c8f4bc383d3d0963a815d678f1ec8b9d5888  tools/merge-vectors/Sources/MergeVectors/Stamper.swift
5c26b5ca52fe2c4073a84f7a640945c985e61e78  tools/merge-vectors/Sources/MergeVectors/Support.swift
dd54c53c706a62091fccdffb47a390f17ec07152  tools/merge-vectors/generate.sh
```

## 2. Method and evidence

### Generator

| Check | Result |
|---|---|
| Run in WSL into a temporary folder | exit 0; **15 of 15 JSON files byte-identical** to the working tree |
| Same run against a fresh clone of the mobile repository | exit 0, 15 files |
| Mobile repository | at `5cc0ace`; status including ignored files identical before and after. No build output in this tree |
| Stop on a modified tracked file (throwaway clone) | exit 1, names the file, writes nothing |
| Stop on an untracked file; on a folder that is not a repository | exit 1; exit 128. Nothing written |
| `TIMETABLE_CORE_PATH` set to a **modified** core while the mobile repository is clean | **exit 0, "5cc0ace (clean)"** (S1) |
| Earlier cases | all 42 old record cases still present with the same content |

### Vectors, checked with rules written again by QA in JavaScript after reading the Swift source

| File | Result |
|---|---|
| `derived-ids.json` | 32/32 recomputed from SHA-256 with version 8 and variant bits. All name strings have the frozen form of the mobile `DOMAIN_MODEL.md` and source (task, subtask, absence, study with and without attempt). My function also gives two check values printed in `DATA_MODEL.md` §3 |
| `record-merge.json` | 64/64 results equal, including all 20 accepted null cases and both new bool cases; the 65th is the rejected input (`null` title) |
| `duplicates.json` | 9/9. The README note is true: the source folds duplicate children only when two versions of the task are really merged. The core's own comment (rule 6) promises more than it does |

Examples followed by hand: `null` against absent on a tie gives `null` for an unknown key and nothing for `notes`; on a tie against a value, `null` in `notes` loses because it counts as absent; in an unknown key the canonical bytes decide, so `null` beats `5` and `"zzz"` but loses against `true`.

### Day cycle

- Mobile `validate()` reports **0 issues**. Decoding and encoding again gives the same bytes; sorted keys, uppercase IDs, no duplicate IDs, valid clocks, every reference resolves.
- Content is synthetic: subjects, teachers and rooms come from the approved `secondary` sample.
- QA computed the cycle day of all 42 dates for both timetables from the rule "the index belongs to the first counted day on or after the anchor": **84/84 dates equal**, lesson counts too.

| Date | Reasoning | File |
|---|---|---|
| Mon 2026-10-19, A | anchor Saturday 10-17 with index 1, so the first school day is day 1 | `c1` |
| Thu 2026-10-08, A | counting back from 10-19 skips the day off on 10-07: 10-16 is 6, 10-09 is 1, 10-08 is 6 | `c6` |
| Mon 2026-11-02 | Wed 10-28 is day 2 in A; the two holidays pause A, so 3. In B, Wed is 5 and the holidays count, so 2 | A `c3`, B `c2` |
| Sat 2026-10-24, A | `followDay` 1 on a weekend: lessons run, the natural key stays empty, Monday continues at 6 | `c1`, natural empty |

### `now-next.json`

- 46/46 local times convert to the stated instant in `Europe/Bratislava`. 34 results recomputed from the schedule lines; the other 12 lie outside the golden weeks and were checked against the lesson list by reasoning.
- The five scripted states are present and equal `scenarios.json`.
- Boundaries are half-open: 08:44:59.999 is in the lesson with 1 ms left, 08:45:00 is between lessons.
- Clock changes are real: 2026-10-25 and 2027-03-28 are the last Sundays of their months. Friday 18:00 to Monday 08:00 is 63 hours in October, Saturday 12:00 to Monday 08:00 is 43 hours in March. Both 02:30 instants of October are present, one hour apart.
- Week boundary: Tuesday period 7 is lesson `…29` on 10-13 (week B) and `…28` on 10-20 (week A), as the database says.

### Hygiene

No local paths or user names; `gitleaks` clean; JSON parses; `text: unset` on the new files; new files total about 130 KB.

## 3. Findings

### BLOCKING

| # | File | Problem | Fix |
|---|---|---|---|
| B1 | `tools/merge-vectors/Sources/MergeVectors/Schedule.swift`, `row`, `field`, `weekLines` (lines 6–49) | These are taken from the mobile repository's `android/tools/golden/Sources/Golden/main.swift`. After undoing three renames (`line`, `text`, `value`), **all 265 tokens of `row` and `field` are identical**, and 179 of 416 in `weekLines`. `TESTING.md` says "never copy mobile source code", ADR-0004 "no mobile source text is committed here", and `CLAUDE.md` forbids private mobile source text. `PROVENANCE.md` calls the tool "original glue code", which is no longer true. The code has the same owner and its source file is publicly readable, so this is not a leak or a licence problem. It is a broken rule and a false record in a public history. | Either **(a)** write these functions again from a written description of the line format (S2) and keep the golden-file check that already proves them, or **(b)** ask the owner to allow this one reuse and record it in `PROVENANCE.md` as adapted code (row in section 4). (a) needs no owner decision. |

### SHOULD FIX

| # | File, line | Problem | Fix |
|---|---|---|---|
| S1 | `tools/merge-vectors/generate.sh:10, 16-22` | The clean check looks at `TABULA_MOBILE_REPO`, but the compiled core comes from `TIMETABLE_CORE_PATH`. With both set differently, the README would name a revision that was not used. | Remove the second variable as an input: always export `$MOBILE/Packages/TimetableCore`. |
| S2 | `tests/fixtures/README.md:42` | "The line format of the mobile `*.results.json`" is described nowhere in this repository. A Rust author would have to read the mobile tool. | Add a table: tag, field order, meaning (`D`, `L`, `K`, `M`, `W`, `Q`, `N`, `S`), and the value rules: empty for missing, `0`/`1`, `;` in lists, ms for instants, durations × 10⁹, `w1`…`w7`, `c1`…. Needed before W2. |
| S3 | `tests/fixtures/README.md:43` | For the "1 ms before" cases `local` is cut to whole seconds while `epochMillis` ends in 999. A test that starts from `local` fails. | State that `epochMillis` is the input and `local` is for reading only. |
| S4 | `docs/PROVENANCE.md` | No row for `tests/fixtures/desktop/`. | Add the row from section 4 before the commit. |

### NOTES

- N1. No results file, old or new, contains a conflict (`K`), warning (`W`) or template-conflict (`Q`) line, so these outputs of the resolver have no conformance data. Also absent: breaks of a single timetable, competing overrides on one date, and a `followDay` of the wrong kind. Add a small case set before W2 is reviewed.
- N2. `merge-vectors/README.md` says identical records are returned unchanged. With an explicit `null` in a known field the result still loses that key (case "identical records with an explicit null: notes"). Add "after decoding".
- N3. `git status` in the script may refresh the index file inside the read-only mobile repository. Use `git --no-optional-locks status`.
- N4. The script updates the revision only in `merge-vectors/README.md`. After a change of revision, `PROVENANCE.md` needs a manual edit. The usage comment in `generate.sh` does not mention `desktop/`.
- N5. `derived-ids.json` covers the mobile schemes only. Desktop schemes (daily page, page link, exam topic) have check values in `DATA_MODEL.md` §3; W1 should test those too.
- N6. The rule for duplicate children differs between the core's comment and its behaviour. The Rust core must follow the behaviour shown in the vectors. The owner may want to know about it for the mobile project.

Findings S3 to S6 of the first review are **answered**: duplicates, nulls, the renamed bool case, the revision check (gap in S1) and day-cycle data.

## 4. Records for `docs/PROVENANCE.md`

| File | Source | Version | Licence | Kind | Changes | Notice |
|---|---|---|---|---|---|---|
| `tests/fixtures/desktop/*.json` | output of `tools/merge-vectors`, which calls the public API of the mobile core (same owner); base data (subjects, bell schedules, settings) from `mobile-golden/secondary.database.json` | mobile revision `5cc0ace`, generated 2026-12-30 | owner's own work, published here under this repository's terms; used as test input by the dual-licensed core | generated test data | none | `tests/fixtures/README.md` |
| only with option (b): `tools/merge-vectors/Sources/MergeVectors/Schedule.swift`, `row`, `field`, `weekLines` | mobile repository (same owner), `android/tools/golden/Sources/Golden/main.swift` | `5cc0ace` | owner's own work, with the owner's approval and its date | adapted | renamed, restructured | this file |

## 5. Not checked

- macOS, and a build of the committed generator from an empty cache. The core itself was compiled from scratch for the validator run.
- The no-argument run that rewrites the README revision was read, not executed, because it writes into the tree.
- The Rust consumer.

## 6. Re-review (2026-12-30)

**VERDICT: PASS.** No blocking finding. The files can be committed.

Content: the list of section 1 plus the two warning files, 31 files; SHA-256 over `<blob>  <path>` (LF, sorted by path): `f2669fc294e305420c434231fc9201103be2762540fb27c4c594cee72cf62366`. Changed or new since the first round:

```
2f951efb1c5df81a62a9b3f26fd194b28778e34c  tests/fixtures/README.md
597662fbca38a38ff79f4141476d986ebc173d07  tests/fixtures/desktop/warnings.database.json
fb8b66a146d05b622147a08c6bc8e426f5b16965  tests/fixtures/desktop/warnings.results.json
cd59da5ce6f6c7cc5be8eb5efe9a80b375681787  tools/merge-vectors/Sources/MergeVectors/Schedule.swift
b8b29177a9c88117cde28fc50279ac2c8b4d4f8e  tools/merge-vectors/generate.sh
```

Every other file has the blob reviewed before.

| Finding | State | Evidence |
|---|---|---|
| B1 copied source | **RESOLVED** | The value formatting is now a typed `Column` protocol with one extension per type; the old untyped `switch` with `Mirror` is gone. Tokens in shared runs of 25 with the mobile tool: formatting 0 of 330 (before: all 265 after undoing renames), line functions 35 of 401. What is still alike is the list of columns in their order, which the documented format dictates. It reads as original work, so "original" in `PROVENANCE.md` is right again |
| S1 core path | **RESOLVED** | With `TIMETABLE_CORE_PATH` pointing to a core that cannot compile, the run still succeeds with all 17 files, so the variable is ignored. A dirty clone through `TABULA_MOBILE_REPO` stops with exit 1, names the file and writes nothing |
| S2 line format | **RESOLVED** | Tags, column order and value rules are in `tests/fixtures/README.md`. The column counts of all lines in the new results agree with it |
| S3 `epochMillis` | **RESOLVED** | stated in the README |
| S4 provenance | **RESOLVED** | row present. Optional: say that subjects and bell schedules come from the `secondary` sample |
| N1 gap for W2 | **RESOLVED** | new warnings fixture, below |
| N2 wording | open, optional | `merge-vectors/README.md`: "returned unchanged" should say "after decoding" |
| N3, N4 | **RESOLVED** | status without index refresh (the mobile index file kept its time stamp); usage comment mentions `desktop/`. The revision in `PROVENANCE.md` stays manual |

**Regeneration:** 17 of 17 JSON files byte-identical; all six golden format checks pass; mobile repository unchanged at `5cc0ace`.

**`warnings.database.json`:** canonical bytes, sorted IDs, valid clocks, uppercase UUIDs, synthetic content. Two references are deliberately dangling (`…0999` and the other timetable `…0002`).

All 10 warning kinds and all 5 conflict kinds of the mobile enums occur, plus one template conflict. Reasons checked against `ScheduleResolver`, `SlotPlacement` and `ConflictDetector`:

| Kind | Case | Why it is right |
|---|---|---|
| `supersededOverride` | 10-08 | `followDay` …3001 wins by its later clock although its ID is smaller; bell override …3004 wins an equal clock by the larger ID |
| `periodMappedByOrdinal` | 10-06, lesson …201 | its period is not in Tuesday's schedule, but is the first lesson period of the default schedule, so it lands in the first period. Information only, no conflict |
| `periodNotInSchedule` | 10-06, lesson …202 | the eighth period has no counterpart in a schedule of five |
| `missingBellSchedule` | 10-07 and 10-09 | Wednesday's schedule does not exist, so its lesson cannot be placed; on 10-09 the override names a missing schedule and the normal one is used |
| `spanExceedsSchedule` | 10-05, lesson …104 | span 3 from the last period is cut to 1 |
| `missingSubject` | 10-09, lesson …501 | the substitute is missing: the lesson stays with its own subject and status `scheduled`; the added lesson …3015 is left out |
| `followDayKindMismatch` | 10-12 | a cycle day in a timetable without rotation: day key `c1`, no lessons |
| `overrideTargetNotScheduled` | 10-09 | the cancelled lesson belongs to Monday |
| `invalidTimeRange` | 10-05 and 10-09 | end before start; end equal to start |
| `overlap` | 10-05 | 08:00–08:45, 08:30–09:00 and 08:50–09:10 form one group of three, although the first and third do not touch |

On the cancelled day 10-19 the warnings stay and the conflicts disappear, as the rules say. The day off of the other timetable (10-15) has no effect; the own one (10-13) does.

**Hygiene:** no local paths or user names, `gitleaks` clean, `text: unset` on the new files, no build output.

**Notes:** say in the README that `warnings.database.json` is invalid on purpose, so nobody uses it as a valid import sample. Still without data: two overrides on the same lesson, and terms and validity ranges in template conflicts; W2 should test these itself.

**Not checked:** macOS, a generator build from an empty cache, the no-argument run (it writes into the tree), and mobile `validate()` on the warnings database.
