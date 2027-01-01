# QA review: spell-check trial (M1, N11, first step)

Date: 2027-01-01. Reviewer: independent QA; wrote none of the reviewed code. Reviewed: the uncommitted `spikes/spell/` on `feature/spell`, on top of `c5528f3`, against [EDITOR.md](../specs/EDITOR.md) §2.2 and PLAN N11. The app was not started and nothing was downloaded, so `fetch.sh` was read, not run. I am not a native speaker of Slovak or Czech.

## Verdict: PASS WITH CONDITIONS

**The trial is a sound basis: build on `spellbook`, in a worker process.** I reran the key measurements and they hold. Every hostile input I made was contained. No finding speaks against the engine for Slovak, Czech or German.

**The Slovak "PASS" is narrower than it reads.** It holds for the author's list of 200 words. On my 111 further right words the repaired dictionary refuses 6, among them "našom", "našou" and "nášmu". By the letter of §2.2 ("a listed right word is refused") Slovak fails on my list, and C++ Hunspell would not help: the words are missing from the dictionary.

### Conditions

| # | Condition | Before |
|---|---|---|
| C1 | Slovak: no pack from v2.4.9 as published, and none that accepts "neskor", "budu", "podla" and "ludi" (F1, F2) | the Slovak pack ships |
| C2 | Worker: fix F3 and F4; take the test requests out (F5) | the worker enters the app |
| C3 | Packs carry the right licence texts and the real source (F6, F7); the owner has the licence questions of §4 looked at | any pack is published |
| C4 | A native speaker approves the Slovak and Czech lists (already in PLAN) | N11 is accepted |
| C5 | Every other language runs through the same trial (§5) | its pack ships |
| C6 | Correct the statements of `REPORT.md` listed in §6 | the merge |

## Findings

| # | Where | Finding | Fix |
|---|---|---|---|
| **F1** | Slovak pack; `REPORT.md` §3 | **Everyday Slovak words are marked wrong, also after the repair:** našom, našou, nášmu, dotyku/dotyky/dotykom, autobatérie, roznásobiť, nerovnica. The dictionary lists "našej" and "nášho" one by one and lacks the other forms; "dotyk" and "autobatéria" are accepted in the basic form only | Repairs upstream, or a small word list of our own in the pack, tested with a list of everyday forms (`SK_EVERYDAY` in `tests/review.rs`) |
| **F2** | `dictionaries/sk/sk_SK.dic:9725`, `51854`, `67328`, `86475` | **budu, ludi, neskor and podla are entries of their own.** Missing diacritics are the commonest Slovak mistake and these words are on every page, so the checker is silent exactly where a student needs it. Of 48 everyday words typed without diacritics 6 pass: these four, "hovori" (also looks like a fault) and "pat" (a real word). Czech: 3 of 45, all real words | Take the upstream removal (issue 80, not checked by me), or remove the entries when the pack is made. Put these words into the fixture as "must be marked" |
| **F3** | `src/driver.rs:124–129`, `reply` | **The new processor-time limit still kills healthy workers.** The length gets the patient limit, but the rest of the answer gets only what the clock has left: nothing, if the worker had to wait. In 600 requests where the worker stood still for 250 ms, 4 workers were killed after at most 60 ms of possible work (limit 200 ms); with the line repaired in a scratch copy, 0 of 600. Test: `review_a_worker_that_waited_is_not_killed` (prints) | One budget for the whole answer: remember start and processor time in `reply`, use them for both parts |
| **F4** | `src/driver.rs:240`, `258`, `293` | **A wrong word loses its mark if its suggestions are late.** `bad` is one set for checking and suggesting. A misspelt word that takes over 3 s is then shown as unmarked. Test: `review_late_suggestions_take_the_mark_off_a_wrong_word` | Two sets. A late suggestion means "No suggestions" and leaves the mark; it should not count towards the pause either |
| **F5** | `src/worker.rs:104–124` | The requests `P`, `H`, `O`, `M` and `X` skip the cap of 40 letters, hang, overflow, eat memory or panic. Right for a trial, wrong in an app | Leave them out of release builds |
| **F6** | `dictionaries/cs/SOURCE.md`, `REPORT.md` §6 | **The Czech licence text is not where they say.** `README_en.txt` has one sentence and no GPL text. The GPL version 2 is in `README_cs.txt`, lines 58 to 400. A pack with the English README alone would have no licence text | Ship `README_cs.txt` (or the GPL text beside it); correct both notes |
| **F7** | `fetch.sh:24–32`; `dictionaries/de`, `hu` | The German `.aff` says both GPL texts "should be … included with every distribution"; the Hungarian README points to `COPYING.MPL` and `COPYING.LGPL`. None of the four texts is fetched | Add them to the pack step |
| F8 | `src/driver.rs:112`, `PATIENCE` | A worker that **sleeps** uses no processor time, so only the outer bound stops it: 5 s for a word, 30 s for suggestions, 100 s for loading. Measured: 2.1 s at a limit of 200 ms. Harmless while nothing waits for it, but the specification says 10 s for a load | Write the outer bounds into §2.2 and choose them one by one |
| F9 | `src/driver.rs:158` | Outside Windows there is no processor time, no memory cap and no end together with the app. The code was never compiled there | Known to the author. macOS needs its own design before N11 is accepted there |
| F10 | `src/driver.rs:70`, `267` | The queue to the worker has no bound, and a request is not cut: over 48 MiB the worker leaves and an innocent word is put on the bad list | The app sends at most some thousand words at a time and never a word over 40 letters |

## 1. Numbers, run again

Same Windows x64 PC, release build. The PC was busy with other work: **33 to 65 %** during Slovak and Czech, **83 to 100 %** during German and Hungarian. Slowest of 20, or the percentile named.

| Fallback number (§2.2) | Slovak repaired | Czech | German | Hungarian |
|---|---|---|---|---|
| load, at most 600 ms | 125 ms | 188 ms | **880 ms** (91 % busy; 177 ms of processor time) | 287 ms |
| 10,000 words, at most 500 ms | 178 ms | 190 ms | 98 ms | 314 ms |
| suggestions p95, at most 2 s | 238 ms | 417 ms | 555 ms | 258 ms |
| slowest suggestion | 1.1 s | 1.7 s | 1.3 s | 0.4 s |
| intended word in the first five, at least 90 % | 98.5 % | 95.0 % | not rerun | not rerun |
| right words refused, author's list | 0 of 200 | 0 of 200 | not rerun | not rerun |
| memory after loading | 17 MiB | 26 MiB | 28 MiB | not read |

- **Supported:** all verdicts of the report, by these numbers. The German load over 600 ms is the busy PC, not the engine; the report says so for a full PC. The specification should state the load limit in processor time, or "on a PC that is not busy".
- Czech gave 95.5 % in the report and 95.0 % here: the random order of the last suggestions, as the report explains. A fixed hasher is needed for steady tests.
- The same 29 (Slovak as published), 25 (repaired) and 5 (Czech) words of the notes are marked.
- **Not checked:** the statements about C++ Hunspell 1.7.4 and the upstream issues and pull request. They need the network. C++ Hunspell was not run by anyone, so "the fallback would mark the same words" is a reading, not a measurement.

### Is 1.4 % acceptable?

For a trial, yes. For students, not yet. It is about one false mark in 70 words, four on a page of 300. There are 24 different words; twenty of them:

| Kind | Words |
|---|---|
| Declension missing in the dictionary (7) | **našom, dotyku**, autobatériách, chloroplastov, Chloroplasty, organel, Organely |
| Word missing in the dictionary (8) | roznásobením, odštiepujú, predprítomný, eukaryotické, Eukaryotická, prokaryotické, Prokaryotická, Fenolftaleín |
| Names (5) | Sládkovič, Botto, Hurbanom, Hodžom, Hooke |

**None is the checker's fault.** Names and rare terms are normal for every spell-checker, and "Add to dictionary" answers them. The school terms deserve the small word list the report proposes. The everyday forms (F1) must be repaired, because a student who sees "našom" marked stops trusting the marks. ("organela" and "chloroplast" are accepted, their other forms are not.)

### The Slovak repair

- **Technically sound, a little too generous.** All eight superlatives of my list that failed as published pass with it. It also lets "najhlavne" and "najneviac" through, which the published file refuses. That is the smaller harm.
- **Legal, on my reading.** MPL-2.0 allows changed files if they stay under the MPL, their source is available and the notices stay. If the older text (`doc/Copyright`: GPL-2.0, LGPL-2.1 or MPL-1.1) should be the one that holds, changes must also be **marked**. So mark them in any case.
- **Maintainable only as a small patch.** Keep the change as a script with a check that the expected lines are there (the spike has that, `src/bench.rs:58–60`), never as a hand-edited copy.
- **What the pack must say:** in the source archive the untouched upstream files with their commit, the changed `.aff` and the script; in NOTICE and Settings "based on hunspell-sk v2.4.9, commit `ee4ffc3`, changed by Tabula on (date): two rules for naj- added", the licence, and both addresses. Give it a version of its own.
- **Recommendation:** wait for upstream as long as the rest of N11 is being built, since upstream also removes the words of F2. If there is no usable release then, ship the patched file **with F2 removed too**.

## 2. Word lists and texts

**The notes are good:** connected school prose on biology, history, physics and mathematics with diacritics, cases and the vocative. **The right-word lists are too easy.** Almost all 400 are common textbook words, none of the Slovak ones fails even in the published dictionary, and they have hardly any pronouns. At the rate of the note one would expect about three failures in 200. The typo lists lack the words of F2, as the report admits.

My own words (`tests/review.rs`): 50 harder school words per language (for example "odmocňovanie", "kosoštvorca", "štúrovcov"; "obrozenců", "dvouděložné", "podřadicí"), and everyday pronouns, numerals and superlatives.

| | Slovak repaired | Slovak as published | Czech |
|---|---|---|---|
| 50 harder words refused | 3: nerovnicami, priraďovacím, dvojklíčnolistové | not run | **0** |
| everyday forms refused | 3 of 61: našom, našou, nášmu | 11 of 61: these and eight with naj- | **0 of 57** |

Czech is ready on this evidence. Twelve inflected German compounds ("Hausaufgabenheftes", "Geschwindigkeitsbegrenzungen") were all accepted, but 60 right words and 40 typos are too few to call German finished.

## 3. The worker

All nine tests of the author pass again. My own are in `tests/review.rs`: six run always, three need the dictionaries.

| Input | Result |
|---|---|
| a word of 1 MiB | skipped, 4 ms, no fault |
| 100,000 words in one request, a third of them invalid UTF-8 | 0.4 s, every word with the right state |
| a request that announces 32 MiB and sends 7 bytes | the worker waits, and goes when its input closes; the driver's bound: F8 |
| a request of 11 million empty words | 238 MiB at most, under the cap of 300 |
| `COMPOUNDRULE A*A*A*A*A*A*A*B` | stopped, back in 53 ms, the next word is checked |
| 20,000 suffix rules that can follow each other | check fine; suggestions stopped, back in 0.3 s |
| `BREAK`, `REP` and `MAP` made to multiply | answered in under 0.2 s |
| one capital letter, suggestions | sk, cs, de: none of 39 fails. **Hungarian: all 39 end the worker.** It is back in about 0.15 s and checks on |

- **The crash is contained, and it is a fault of `spellbook`:** `aff.rs:1246` expects a letter at a place where the text has ended; by reading, an empty suggestion that `suggester.rs:276` wants to begin with a capital. Report it and offer the small repair (skip empty suggestions). Until then ask for no suggestions for single letters, and catch the panic in the worker. That saves the restart, but is no replacement for the process: an overflow of the stack cannot be caught.
- **Framing:** lengths are checked before use, damaged frames end the worker, and the driver bounds the answer. One answer byte per word names the guilty word exactly. Good.
- **Network and disk:** by reading, the worker opens no file and no connection, and neither does `spellbook`. Its error output goes nowhere, so the panic text is lost too. After all these crashes Windows had no error event and no crash dump of the program. This rests on the code, not on a barrier: the worker has the user's full rights. Words do pass through the app's memory and the pipe only.
- The worker starts before its job object is set, but does nothing until its first request. Right.

## 4. Licences

These are readings, not legal advice. Every hash in `SOURCE.md` and `fetch.sh` agrees with the files on disk.

| | Read in the folder | "Redistribution with source" | A pack must carry |
|---|---|---|---|
| sk | MPL-2.0 text in `LICENSE`; `Copyright` names other licences | right under each of them | `LICENSE`, `Copyright`, the note of changes, the source address |
| cs | "GNU/GPL" in both READMEs, GPL version 2 in the Czech one | right | `README_cs.txt`, the source |
| de | GPL version 2 or 3 in the `.aff` and both READMEs (one adds "OASIS 0.1") | right | **both GPL texts**, READMEs, a dated note that the files were converted to UTF-8, the source |
| hu | MPL-2.0 or LGPL-3.0 or later in the README; the `.aff` head says "GPL/LGPL/MPL" | right | the text of the licence we choose, README, note of the conversion, the source |

**Certain:** the packs are data, read at run time and replaceable; no dictionary is compiled in; `spellbook` (MPL-2.0) is allowed in `deny.toml` and not in `deny-core.toml`, so it cannot enter the MIT/Apache crates. The GPL allows a work to lie beside others on one medium ("mere aggregation"). German offers version 3, which fits an AGPL-3.0 app even on a stricter reading.

**For the owner's attention:**

1. That a downloaded pack is a separate work is the usual reading, not a settled one. One professional look at it covers all languages.
2. **Czech:** section 9 of the attached GPL says that without a version number the recipient "may choose any version ever published". This supports version 3 well. The doubt left: some could say that attaching version 2 names a version. The letter to the author is still worth sending; **nobody has been asked yet**, although N11 puts that into this step.
3. **What "source" means for German and Hungarian:** both files are generated from larger word lists (igerman98; magyarispell). The GPL means the form in which one would change the work. The source archive should hold that upstream source, too, not only the `.aff` and `.dic`.
4. The two Slovak licence files disagree; the project should be asked.

**`spellbook`:** MPL-2.0; version 0.4.2 of June 2026; 7,500 lines; made by the authors of the Helix editor. It calls itself alpha and has known open faults. Pin it, and be ready to carry a patch. The MPL then requires the patched files to be published, which a public repository does.

## 5. What the real feature must do differently

1. F3 to F5 and F8 to F10.
2. Restart in the background; nothing in the editor waits (the spike reloads inside the request).
3. Put starting, limits, framing, deadline and ending into one module that KI-23 can use. I agree with the report's split: the lower half is shared; a failed note operation must be refused and needs a fresh process and its own cap.
4. Suggestions in two steps, for sk and cs a small loss of hits for a third of the time at p95.
5. NFC, abbreviations with their full stop ("atd.", "např.", "resp."), no suggestions for single letters, a fixed hasher.
6. Hash each pack at loading and measure the load again, with a cold disk.
7. Keep the lists as permanent fixtures, with the words of F1 and F2.

**Hungarian:** holding it back is right. Besides the crash, the refused compounds are everyday words. Repair the engine upstream, or try C++ Hunspell or the system's checker for this language.

**The other languages** (en, fr, pl, ro, sr, sr-Latn; uk if its licence allows): yes, each needs its own run. Hungarian shows why: a dictionary can load, pass its list and still fail. The harness exists, so a run is short; the lists are the work. Japanese and Chinese have no dictionary (decision S1).

## 6. Leaks, script, corrections

- **Nothing leaks.** The only change in the worktree is `spikes/spell/`, a workspace of its own; the root excludes `spikes`; no other manifest, lock file or source names `spellbook` or the worker. The dictionaries are ignored by git, `SOURCE.md` is not.
- **`fetch.sh`** fetches the four pinned dictionaries only (16 files with their licence notes), by commit, over HTTPS, without following redirects, at most 20 MB each, and deletes a file with a wrong hash. The pack downloader must write to a temporary name first, which this script does not.
- `REPORT.md`, to correct: the place of the Czech GPL text (F6); "PASS" for Slovak should say "on this list" and name F1; "counting processor time killed none" needs F3; §8 should say that nobody was written to, although N11 asks for it.

## Not done

An idle PC, macOS, ARM64, C++ Hunspell, a cold disk, antivirus programs, the upstream issues (network), `fetch.sh` itself, the German and Hungarian quality lists. Added: `spikes/spell/tests/review.rs`. Nothing else was changed.
