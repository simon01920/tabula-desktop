# QA review: the Piper leak fix and the longer leak test

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content). Published before this review.

Reviewed: commit `df3eb50`, `spikes/speech` (tree `b4a55a3e8c15fee0d70c589d9754221d68889c9f`) and `.github/workflows/speech-spike.yml` (blob `85942abbcee6b1e8d393639a2f1e118a971fca8c`). In the range `6c1c8e8..df3eb50` it is the only commit that touches them. Not legal advice.

## Verdict: PASS WITH CONDITIONS

- **The leak is real and the fix is right.** Before: exactly 1,344 bytes per sentence. After: 0.
- **The leak test is not good enough to guard it.** With the old, leaking library it says "no leak" in three of three runs. Condition for `tabula-speech`: S1.
- **Windows ARM64 and macOS are unconfirmed.** Their jobs were still running.

## 1. What I ran

| Check | Result |
|---|---|
| Phonemiser alone, no reload, 18,000 sentences, old library | +1,344.0 bytes per sentence in each of three blocks of 6,000 |
| The same, fixed library | **+0.0** in each block |
| 40 loads without a sentence | 68 (fixed) and 173 bytes (old) per load: no leak that matters |
| Sound symbols, fixed library, own run | identical, 36 of 36 |
| The patch script on copies of the source | see §2 |
| The leak test on the old library | see §3 |

All built programs were present before and after. None was altered.

## 2. The patch

**Diagnosis: confirmed in the source.** `DoVoiceChange` allocates a copy of the voice and puts it into the command queue. Only `wavegen.c` takes it out and frees it. `libpiper` sets the voice once per sentence and otherwise only asks for sound symbols, so nothing ever empties the queue.

| Question | Answer |
|---|---|
| Double free, use after free | no: the copy is neither made nor queued, so nobody can free or read it |
| Error paths | better than before: the "out of memory" path is gone, and all four callers ignore the result anyway |
| Threads | nothing new; one write to a global queue less. eSpeak stays global, one voice at a time |
| Side benefit | the queue also no longer fills and wraps without being read |
| Sound | unchanged: symbols come from the global voice, not from the copy |
| New restriction | `piper.dll` still exports eSpeak's own speech function (`espeak_Synth`). It would now have no voice. **Never call it** |

**If upstream changes:**

| Case | Result |
|---|---|
| run twice on the same source | applied once |
| the comment used as anchor is reworded | stops with an error |
| `libpiper` builds its patch script differently | `setup.sh` stops with an error |
| the body changes, the comment stays | applied; harmless, as the function returns first |

But the second case does not stop the whole job: S2.

## 3. The leak test

**What it measures is right:** live bytes from the heap on Windows and from `leaks` on macOS, not resident size. The bound for held memory is separate. Asking for growth in both halves is a sound idea against single buffers.

**Its sensitivity is not proven where it matters.** The control leaks 4 KB; the real leak is 1.3 KB. I ran the test with the **old library**:

| Run with the leaking library | Slope, limit 0.001 | It says |
|---|---|---|
| lili, 100 rounds | 0.00085 | **no leak** |
| jirka, 100 rounds | 0.00088 | **no leak** |
| six voices in turn, 204 rounds | 0.00099 | **no leak** |

Reasons: a buffer of about 35 KB that goes away during the run hides a third of the slope, and with voices in turn only half of the rounds use Piper. The author's 60 rounds did catch it (0.00135), because the buffer did not move in them. The same effect explains why the 2 KB control measured 1.53 KB. cori with 200 rounds was not tried with the old library; by the same arithmetic it would be a near miss either way.

**Can it fail without a leak?** Less likely: it needs growth in both halves above half the limit. The six Supertonic voices measured 0.0003 on the runner, a third of the limit, from single buffers.

## 4. The report

| Figure | Source | |
|---|---|---|
| 60 rounds: +0.10 MB before | rerun 14:39: 8.76 to 8.86 | right |
| +0.02 MB in one step after | rerun 14:33: 8.74 to 8.76, at round 18 | right |
| 4 KB control 4.01 KB; 2 KB control 1.53 KB | reruns 14:30 and 14:42 | right |
| symbols identical | rerun 14:31, and mine | right |
| first macOS run: slopes, lowest values, 28.5 MB against 398 MB, 5.6 against 8.2 MB | log of run 52731652043 | right |
| settings table: held, loaded, peak, work | same log | right |

**No figure rests on an interrupted run.** One log from the time of the deletions (13:49) does break off after the control; its value was measured again and is the same.

## 5. Run 52755144446

**Windows x64: success.** Control found (4.01 KB per round). lili and jirka stand at 8.746 MB after 33, 66 and 100 rounds; with the old library they would have grown by about 0.09 MB. **So the figures confirm the fix there, not the verdict lines.** cori +0.01 MB and voices in turn −0.01 MB over the last 134 and 138 rounds. Held after a release: at most 20 MB with the chosen settings.

**Still unconfirmed:** the same on Windows ARM64 and macOS, that the macOS code reads `leaks` correctly on the runner, and the report's explanation of the macOS noise for voices in turn.

## 6. Findings

### BLOCKING

None for the spike.

### SHOULD FIX

| # | Where | Problem | Fix |
|---|---|---|---|
| S1 | `src/leak.rs`, `scripts/leak.sh` | The test misses the very leak it was written for (§3). "The real crate must run this test in CI" would give false safety. | Add a test of its own for the phonemiser: load once, then a few thousand sentences through `piper_synthesize_start` only. It takes seconds, and 1.3 KB per sentence becomes megabytes against noise of 35 KB. Set the limit at about 100 bytes per sentence and the control at 1 KB. Keep the present test for loading and releasing. |
| S2 | `setup.sh`, `run.sh` | If the patch no longer fits, the build of `libpiper` fails and the script goes on with Supertonic only. With `test` = `speed` the job then ends green, "every voice of this build spoke (Piper: no)". Read in the scripts, not run. | Treat a failed patch as an error, not as the fallback; or let the job fail when Piper is missing on a target where it has been proven. |
| S3 | `espeak-voice-copy.cmake`, `docs/PROVENANCE.md` | The change to GPL code is described well in the report and the file, but the file has no licence line, the provenance table has no entry, and the changed source carries no date. GPL-3.0 §5a asks for a notice with a date. | Add `SPDX-License-Identifier: GPL-3.0-or-later`, an entry in the table, and the date in the inserted comment. |
| S4 | REPORT §5, detail 2 | Still says that Supertonic returns an error for a damaged file. It ends the process for `tts.json` and `voice.bin` (review of the spike, S1). "A helper process is not needed" is right for memory only. | Correct both sentences. |

### NOTES

- N1. "Up to 50–76 MB later" for Windows x64 without relief: the longer run reached 85 MB.
- N2. The first test values in `src/leak.rs` ("measured with the fix") are not those of the rerun; the conclusion is the same.
- N3. `setup.sh` keeps `target/pb`. An old build folder may not apply a changed patch again. Not tried; delete the folder after changing the patch.
- N4. Report the leak to eSpeak NG, as the report plans.

## 7. Not checked

ARM64 and macOS; a rebuild from nothing with the patch on this PC (the runner did one); how the voices sound.

## 8. Re-review (2026-12-30)

### Verdict: PASS

The condition is met. Reviewed uncommitted; `spikes/speech` files by `git hash-object` (list in path order), SHA-256: `aef3253cd4f58460bb142bece762e901af7be6f3275bd93e504845ada2cf72ff`.

| # | Status | Evidence |
|---|---|---|
| S1 | **RESOLVED** | The new test calls `piper_synthesize_start`, which sets the voice and turns the text into symbols: exactly the leaking path. Own runs, 18,000 sentences: fixed library 0.0 bytes per sentence for lili, jirka and cori; old library **1,344.0, LEAKS**, for lili and jirka; control 1,000.0, LEAKS. The limit of 100 is far from both sides: the values did not move by a byte between blocks. It runs first in `memory` mode, a missed control or a leak fails the job, and REPORT §2.4 says honestly what each test cannot see |
| S2 | **RESOLVED** | A patch that does not fit stops `setup.sh`, also with the override. Missing Piper fails `setup.sh` and `run.sh` unless `SPEECH_WITHOUT_PIPER=1`, and `leak.sh` always. The variable appears nowhere in the workflow and is no input, so CI cannot turn green without Piper by accident. After building, the script also checks that the source really holds the fix. A changed patch now clears the old build folder (N3) |
| S3 | **RESOLVED** | Licence line, dated notice of change in the patch and in the changed eSpeak source. The provenance row is accurate, its seven columns are right, the commit is the pinned one, and it holds nothing private |
| S4 | **RESOLVED** | Defect 2 and its detail now name `tts.json`, `voice.bin` and `unicode_indexer.bin`; the helper process is "not needed for memory" and open as protection against crashes |

**Method:** S2 was judged from the scripts and the author's logs of the failing cases; I ran only `leak.sh` without Piper myself (fails, with and without the override). The old library with cori was not repeated.

**Still open, as before:** Windows ARM64 and macOS. The new symbol test has not run on any runner yet; on macOS it depends on `leaks`, which counts in steps of 1 KB: enough for this limit.
