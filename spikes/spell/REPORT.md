# Spell-check trial: report

2027-01-01, Windows 11 x64, AMD Ryzen 7 3700X (8 cores, 16 logical processors), release build, `spellbook` 0.4.2. No Mac, no ARM64 computer. **The computer was never idle:** other work kept its processors 55 to 95 % busy during the measurements in §2, so times by the clock are on the slow side. The processor time of the worker is given beside them. All texts and word lists were written for this trial; no native speaker has checked them. Raw output: `results/`.

## 1. Verdict

**Build on `spellbook`, in the worker process.** Slovak v2.4.9 must not ship as published; the faults are in the dictionary, not in the engine, and a small repair file cures the ones we know (§3). Hungarian is held back. This report was corrected after the [review](../../docs/reviews/2027-01-01-spell-trial.md).

**Time limits must be counted as processor time of the worker.** By the clock, a German load took 880 ms in the review while the computer was 91 % busy, over the 600 ms of §2.2, with 177 ms of work. The table therefore gives the work, and the clock beside it.

| Number of EDITOR §2.2 | Slovak as published | Slovak repaired | Czech | German | Hungarian |
|---|---|---|---|---|---|
| no listed right word refused | **FAIL** | PASS on our 200, 123 and the review's 111; those words shaped the repair (§3) | PASS, 200 and the review's 107 | PASS, 60 | 60 of 60, but **FAIL in the note**: 4 inflected compounds (§4) |
| intended word in the first five, at least 90 % | PASS, 97.0 % | PASS, 98.5 % | PASS, 95.5 % (95.0 in the review) | PASS, 97.5 % | PASS, 97.4 % |
| load, at most 600 ms: work (slowest by the clock, here / review) | not measured apart | PASS, 110 ms (206 / 125) | PASS, 200 ms (315 / 188) | PASS, 192 ms (291 / **880**) | PASS, 99 ms (340 / 287) |
| 10,000 words, at most 500 ms: work (slowest by the clock, here / review) | not measured apart | PASS, 152 ms (237 / 178) | PASS, 176 ms (254 / 190) | PASS, 80 ms (161 / 98) | PASS, 130 ms (207 / 314) |
| suggestions p95, at most 2 s: work (by the clock, here / review) | not measured apart | PASS, 239 ms (267 / 238) | PASS, 366 ms (414 / 417) | PASS, 356 ms (477 / 555) | PASS, 141 ms (145 / 258) |
| no ordinary word hits a limit, counted as work | PASS | PASS | PASS | PASS | **FAIL**: a single capital letter ends the worker (§4) |
| **Overall** | **FAIL** | **PASS on these lists** | **PASS** | **PASS**, on few words | **FAIL, held back** |

For the specification: "load at most 600 ms, 10,000 words at most 500 ms, suggestions at most 2 s at the 95th percentile, **each as processor time of the worker on the reference computer**", and for the limits that kill: 500 ms a word, 3 s a suggestion, 10 s a load, all as processor time, each with an outer bound by the clock (here ten times as long, so that a worker that sleeps is ended too; to be chosen one by one).

On a computer that is busy to 100 % Slovak loaded in 0.7 s by the clock (slowest 1.7 s) and Czech in 0.7 s (2.9 s). The editor never waits for the worker, so marks only come later.

**Every other language needs its own trial** (en, fr, pl, ro, sr, sr-Latn; uk once its licence is confirmed) before its pack ships. Hungarian shows why: it loads, passes its list and still fails.

## 2. Measurements

Method: the driver starts the worker, sends the dictionary and the words through the pipe and waits. "With the pipe" is what the app would see. Percentiles are over different words, each once.

| | Slovak (repaired) | Czech | German | Hungarian |
|---|---|---|---|---|
| Load: process start, files, pipe, engine; median / slowest, ms | 169 / 206 | 260 / 315 | 205 / 291 | 178 / 340 |
| Load, processor time, ms | 110 | 200 | 192 | 99 |
| Memory after loading: resident / highest, MiB | 17 / 17 | 26 / 26 | 28 / 28 | 19 / 20 |
| The whole note, median, ms (words) | 29 (1,770) | 35 (1,731) | 2.5 (307) | 3.8 (296) |
| Words per second (10,000 words of the note) | 62,600 | 53,900 | 91,000 | 77,200 |
| 10,000 words, median / slowest, ms | 157 / 237 | 183 / 254 | 109 / 161 | 125 / 207 |
| One right word, engine, p50 / p95 / p99, µs | 10 / 36 / 66 | 16 / 53 / 115 | 3 / 23 / 85 | 2 / 41 / 221 |
| One wrong word, engine, p50 / p95 / p99, µs | 24 / 58 / 92 | 29 / 112 / 218 | 17 / 117 / 493 | 37 / 103 / 138 |
| One word there and back, p50 / p95 / p99, ms | 0.09 / 0.18 / 0.28 | 0.12 / 0.67 / 2.6 | 0.06 / 0.14 / 0.21 | 0.06 / 0.16 / 0.27 |
| Suggestions, p50 / p95 / p99 / worst, ms | 129 / 267 / 497 / 1,444 | 209 / 414 / 728 / 1,545 | 154 / 477 / 737 / 868 | 96 / 145 / 180 / 222 |
| the same, processor time, ms | 122 / 239 / 492 / 1,280 | 191 / 366 / 641 / 1,351 | 146 / 356 / 572 / 822 | 93 / 141 / 165 / 218 |
| Suggestions asked for | 449 | 435 | 197 | 201 |
| without the search by likeness, processor time, p50 / p95, ms | 30 / 95 | 37 / 147 | 17 / 113 | 6 / 15 |

- A worker without a dictionary takes 4.5 MiB. Two dictionaries stay under the 50 MiB of the specification.
- Sending one answer byte per word, at once, costs little and tells the driver exactly which word hung.
- The files were already in the system's cache. Hashing the files at each load is **not** in the load time.

## 3. Correctness: Slovak and Czech

| | Slovak as published | Slovak repaired | Czech |
|---|---|---|---|
| Right words refused, our list | 0 of 200 | **0 of 200** | 0 of 200 |
| Right words refused, the review's lists | 11 of 61 everyday forms (the 50 harder words not run) | **0 of 111** (6 before the repair was extended) | 0 of 107 |
| Right words refused, a third list written before the repair was tried on it | 11 of 123 | 3 of 123 at first (javu, javy, davu), then repaired: 0 | – |
| Intended words of the typo list refused | najlepší, najvyšší | none | nashledanou (our list; "na shledanou" is accepted) |
| The note: words marked, all of them right | 29 of 1,770 | **9 of 1,770** (0.5 %), all names; 25 before the school words | 5 of 1,731 (0.3 %) |
| Words without diacritics that pass, the review's 48 | not run | **1**: "pat", a real word (6 before) | 3 of 45, all real words |
| Typos not noticed | 0 of 200 | 0 of 200 | 1 of 200: "zrychleni", also a real form |
| Intended word first / in the first three / in the first five | 89.5 / 96.5 / 97.0 % | 91.0 / 98.0 / 98.5 % | 80.9 / 94.0 / 95.5 % |

**Read the zeros with care.** The repair was written with these lists and this note in view, so they no longer measure it. The one honest figure for unseen words is the third list: 3 of 123 refused. A new text will bring new words.

Still marked in the note: Sládkovič, Botto, Hurbanom, Hodžom, Newtonove, Pytagorova, Poloniny, Frankami, Hooke. Czech: temnostní, Hooke, and atd, např, resp, which the dictionary knows only with their full stop.

**The causes in the Slovak dictionary** (each change, with its reason and the upstream report: [repair/sk/README.md](../../tools/dictionaries/repair/sk/README.md)):

- **najlepší, najviac.** The rule for "naj-" carries the `CIRCUMFIX` mark, which demands an ending with the same mark, and "lepší" has no ending. `spellbook` applies that strictly. By its source and tracker C++ Hunspell does so since 1.7.4 ([issue 1060](https://github.com/hunspell/hunspell/issues/1060)), so the fallback should mark the same words; nobody has run it.
- **našom, našou, nášmu.** The possessive pronouns have no pattern; their forms are listed one by one and these three were forgotten.
- **dotyku, klobúkom, javy.** The pattern for such nouns has no condition that fits them. The project counts 106 such nouns; seven of them, and dav and jav, are repaired here.
- **neskor, budu, podla, ludi** are entries of their own (`sk_SK.dic` lines 67328, 9725, 86475, 51854). The pack takes out these and 39 more that the project lists in [issue 80](https://github.com/sk-spell/hunspell-sk/issues/80).
- **hovori, hovorime, hovorite** came from a rule that is right for "opatriť" and wrong for "hovoriť". New finding; not known upstream as far as the titles of its issues show.

**Suggestions.** Missing diacritics, the commonest Slovak and Czech mistake, are the strongest case: the right word is in the first three for every such typo (Slovak repaired 69, Czech 62). Weakest are Czech i/y mistakes (55 % in first place; "víška" gives výška only in tenth place) and colloquial forms ("bysme" never gives "bychom"). Another 246 Slovak and 236 Czech typos made by swapping two letters had the right word in the first five in 100 % and 99.6 %.

## 4. What `spellbook` cannot do

| Gap | Matters for Slovak and Czech? |
|---|---|
| In a compound, the last part may carry only one ending (`check_word_in_compound`); Hunspell's source also tries two. Refused: átlagsebességet, honalapítónak, igekötők, százalékszámításnál, although their basic forms pass | no, neither dictionary uses compounding. **Hungarian: yes**, such words are common |
| Suggestions for one capital letter panic with the Hungarian dictionary (39 of 39 letters); the same cause as case 4 of [issue 22](https://github.com/helix-editor/spellbook/issues/22) | no crash in sk, cs, de. Catching the panic in the worker would save the reload |
| A running check cannot be stopped; stack overflow and exponential time are possible (issue 22; a repair is offered in pull request 23, not merged) | answered by the worker process |
| Phonetic suggestions (`PHONE`), suggestions that keep a full stop | no: none of the four files uses `PHONE`; the app must send abbreviations with their full stop |
| Only UTF-8 files | German (ISO 8859-1) and Hungarian (UTF-8 text with single-byte flags in the same lines) are converted when the pack is made; the code is in `src/bench.rs` |
| The same answer each time: the last suggestions, found by likeness, change between runs because the engine hashes at random | harmless, but it makes tests unsteady. A fixed hasher can be passed in |

C++ Hunspell was not run. Statements about it come from its source and trackers.

**Cause of the Hungarian crash.** The dictionary has the rule `IGNORE ()]` and the entries "(", ")" and "]". The engine deletes ignored letters, so these entries become the **empty word**, which then counts as right. For "X" one suggestion is "the word without its one letter": empty, and now "right". Beginning it with a capital letter panics (`src/aff.rs`, `upper_char_at`). With the three entries taken out, none of ten letters tried crashes. So our pack could avoid it; the refused compounds remain, and **Hungarian stays held back**.

Smallest cases, kept as tests (`tests/spellbook_faults.rs`; they fail on the day the engine is repaired). Text for the tracker, **not filed**:

> **Empty stem from `IGNORE` makes `suggest` panic for any one-letter uppercase word (affects the published Hungarian dictionary)**
>
> Version 0.4.2. This may explain case 4 of #22.
>
> ```rust
> let dict = spellbook::Dictionary::new("IGNORE (\n", "1\n(\n").unwrap();
> let mut out = Vec::new();
> dict.suggest("x", &mut out); // contains an empty suggestion
> dict.suggest("X", &mut out); // panics: "a char at the given index" (upper_char_at)
> ```
>
> An entry made only of ignored characters is stored as the empty stem, so the empty string checks as correct. `extra_char_suggest` then offers it for a one-letter word. LibreOffice's `hu_HU` 1.9 has `IGNORE ()]` and the entries `(`, `)` and `]`, so every single uppercase letter we tried (39) panics. Skipping empty stems while parsing, or empty candidates in `add_suggestion_if_correct`, should be enough.

> **Compounds whose last part has two suffixes are refused (Hungarian)**
>
> ```rust
> let aff = "COMPOUNDFLAG C\nSFX A Y 1\nSFX A 0 er/BC .\nSFX B Y 1\nSFX B 0 s/C .\n";
> let dict = spellbook::Dictionary::new(aff, "2\nhand/C\nwork/AC\n").unwrap();
> assert!(dict.check("handworker"));
> assert!(dict.check("workers"));
> assert!(dict.check("handworkers")); // fails
> ```
>
> `check_word_in_compound` strips one suffix only. Hunspell's `affix_check` also tries two-level suffixes for the last part (read in its source, not run). With `hu_HU` this refuses everyday words such as "átlagsebességet" and "honalapítónak", while "átlagsebesség" and "honalapító" pass.

## 5. The worker and its limits

Same program started with `--spell-worker`, branching off first in `main`. Requests and answers carry their length in front. The dictionary goes through the pipe, so the worker opens no file. On Windows a job object caps its memory at 300 MiB, ends it with the driver, forbids child processes and keeps crash dialogs away. Writing has its own thread, because a hung worker stops reading and a full pipe would block the app.

Ten tests pass (`tests/worker.rs`, no download needed), and the review's (`tests/review.rs`): hang, panic, stack overflow, memory cap, full pipe, closed input, damaged dictionaries, a word that explodes, the pause after three restarts. After every one of them each word still gets an answer.

| Hostile input | Result |
|---|---|
| 10,000 letters, invalid UTF-8, control characters, empty word | skipped, never reaches the engine |
| 40 repeated letters, emoji, combining marks, dashes, dots, bidirectional marks | answered; slowest check 100 ms |
| 80,000 words of 40 letters made of real stems | slowest check 141 ms (216 ms in an earlier run), none over the limit |
| Suggestions for such 40-letter words | many pass 3 s (Slovak 11 of 40, Czech 19, Hungarian 1, German 0): killed, "No suggestions", checking again after 0.1 to 0.3 s |
| The 98-letter Hungarian word without the cap of 40 letters | 4 s for one check: **the cap is needed** |
| A 40 MiB word list | stopped by the memory cap after 1.4 to 4.3 s, shown as damaged |
| Changed rules: absurd counts, half a file, one-letter compounds, a rule that makes dashes | refused, or loaded and then killed on single words; never hung |
| 120 copies with two random damages each | 72 refused; 33 of the other 48 broke the worker on some word and it came back |

**Three changes to the specification's limits, from observation:**

1. **Count the worker's processor time, not the clock.** By the clock, two healthy workers were killed after 536 and 546 ms for ordinary Czech words, with 24 runs at once. The first version of the new limit still had a fault, found by the review: the second part of an answer got only what the clock had left, which killed 4 of 600. Now one budget covers the whole answer (`Budget` in `src/driver.rs`): **0 of 600 killed**, alone and beside 20 other runs at 100 % load, although each worker stood still for 500 ms at a limit of 400 ms (`review_a_worker_that_waited_is_not_killed`). With a limit of 200 ms, three were killed in four such loaded runs of 600. For two the log shows 203 and 188 ms of real work, so they were at the limit; the first was killed before the log showed the work. Processor time itself grows on a full computer: leave room.
2. **Late suggestions never change a mark.** The list of words that broke checking is separate from the list of words without suggestions, and failed suggestions do not count towards the pause, which would take the marks off every word (`suggestions_that_fail_change_no_mark`).
3. **Restart in the background.** The driver here waits for the reload inside the request. The app must not.

The test requests of the worker (hang, overflow, memory, panic, timing) must not be in the app's release build.

**One mechanism for KI-23?** Yes for the lower half: starting the same program with an argument, limits set before the first request, framing, deadline, kill, end with the app, stop before an update. Put that into one module. Not for the upper half: a word that fails is merely left unmarked and the worker lives on, while an outside note operation that fails must be **refused**, needs its own memory cap, and should run in a fresh process. On macOS there is no job object, and neither the memory cap nor the code outside Windows has been tried.

## 6. Dictionaries and licences

Fetched by `fetch.sh` from the sources the specification names; all were there and unchanged. The files are not committed: each folder holds a `SOURCE.md` with hashes. These are readings, not legal advice.

| | Version | Licence | May a pack be passed on? |
|---|---|---|---|
| sk | [hunspell-sk](https://github.com/sk-spell/hunspell-sk) v2.4.9, `ee4ffc3` | MPL-2.0 (`LICENSE`) | yes, with the source; changed files stay under the MPL and are published |
| cs | LibreOffice `cs_CZ`, `b3a1c0b`, 2021-07-28 | "GNU/GPL", no version named; the text of version 2 is in `README_cs.txt`, lines 58 to 400, not in `README_en.txt` | yes under the GPL, with the source; the version is the open question |
| de | LibreOffice `de` (frami), `31bc2a1`, 2024-12-09 | GPL-2.0 or GPL-3.0 | yes, with the source; the UTF-8 copy is a change and stays under the GPL |
| hu | LibreOffice `hu_HU` 1.9, `74b6ae2` | MPL-2.0 or LGPL-3.0 or later | yes, with the source; the converted copy is a change |

Licence files fetched later, from the same pinned sources: German `COPYING_GPLv2`, `COPYING_GPLv3`, `COPYING_OASIS.txt`, Slovak `AUTHORS`. **The Hungarian licence texts are not in the pinned source**; for the MPL-2.0 the same text lies in `dictionaries/sk/LICENSE`. What each pack must carry stands in its `SOURCE.md`. The German and Hungarian files are generated from larger word lists (igerman98, magyarispell); the review advises to host those sources too.

Nobody was written to, although N11 puts the two confirmations into this step. To be asked:

- **Czech, Miroslav Pošta** (author of the 2021 revision, www.translatoblog.cz):
  1. "Your Czech spelling dictionary in LibreOffice says 'GNU/GPL' and attaches the text of version 2. Which versions do you allow: version 2 only, version 2 or any later one, or version 3?"
  2. "We want to offer the unchanged `.aff` and `.dic` as a separate download for our AGPL-3.0 app, which also has paid tiers, with your README, the licence text and an archive of the source files beside it. Is that all right with you, and is the LibreOffice folder the complete source?"
  3. "Do you know of earlier contributors who would have to agree?" (The README says that some are unknown.)

  The older source on GitHub, `ispell_czech`, is marked GPL-3.0, which supports our reading but does not settle it.
- **Ukrainian, the maintainers of `brown-uk/dict_uk`:** "Are the built Hunspell files free of the non-commercial term of the word data, under MPL-1.1 alone, also in an app with paid tiers?" The README puts the data under CC BY-NC-SA 4.0 and says that derived projects under `distr/` have other licences; the one for Hunspell says MPL-1.1. Nothing was downloaded; no pack until they answer in writing.
- **Slovak, the hunspell-sk project** (new): `LICENSE` says MPL-2.0, but `doc/Copyright` still says GPL-2.0, LGPL-2.1 or MPL-1.1. Ask which one holds and to correct the old file.

Crates of the spike: `spellbook` (MPL-2.0, weak copyleft, already allowed for the app), `hashbrown`, `windows-sys`, `windows-link` (MIT or Apache-2.0), `foldhash` (Zlib).

## 7. Recommendation and next steps

Build on `spellbook`. Falling back to C++ Hunspell would not help Slovak, adds a C++ build on three targets, and would still need the worker process. For Hungarian, hold the pack back until the engine accepts compounds with two endings (the report is in §4) or test C++ Hunspell or the system's checker for that one language.

1. **Slovak pack:** take a newer upstream version once it has the repairs, and run the lists again: issue 66 reports words that got lost after v2.4.9. If there is none in time, ship v2.4.9 with `tools/dictionaries/repair/sk/repair.txt`, a version of its own and the note of changes.
2. **Suggestions in two steps:** first without the search by likeness (95th percentile 95 and 147 ms instead of 239 and 366 ms of processor time, 1 to 1.5 points fewer hits in Slovak and Czech), then the full search only if nothing was found.
3. **Limits** as in §5; catch panics in the worker; a fixed hasher.
4. **Words:** normalise to NFC (a decomposed "š" is marked wrong); try a word with its full stop before marking it; no suggestions for single letters.
5. **Names** are now the only wrong marks in the Slovak note. "Add to dictionary" answers them; a list of authors and scientists would be an owner's choice.
6. **Native speakers** approve the Slovak and Czech lists and the Slovak repair.
7. **Each other language** gets its own trial.

## 8. Not measured

An idle computer; macOS and ARM64; C++ Hunspell on the same lists; the hash check and a cold disk at loading; the worker inside the real app, its effect on typing, and antivirus programs; the other languages; German and Hungarian with more than 60 right words and 40 typos.

## 9. Run it again

From `spikes/spell`: `bash fetch.sh`, `cargo test --release`, `cargo build --release`, then `target/release/spell-spike pack`, and `quality`, `speed`, `search`, `steady` or `refused` (words on standard input) with a language (`sk`, `sk-repaired`, `cs`, `de`, `hu`), or `hostile`. The results of §2, and of §3 for Czech, were taken with limits by the clock, before the change of §5; §2 for Slovak with the first two repair rules only.
