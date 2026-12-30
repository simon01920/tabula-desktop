# Speech-engine spike: report (P10, step 1)

2026-12-30. Question: [READ_ALOUD §5.2](../../docs/specs/READ_ALOUD.md). How to run it: [README.md](README.md).
Every fact is marked **M** (measured on our PC), **H** (measured on a GitHub-hosted runner, one run of the workflow at commit `53d4582`), **R** (read today at the source given) or **A** (assumed). **Nobody listened to the sounds of this spike**: they were checked by machine for length, silence and clipping only.

## 1. Answer

| Target | Piper (`libpiper` 1.9.3) | Supertonic (`sherpa-onnx` 2.0.4) |
|---|---|---|
| Windows x64 | **builds; lili, jirka and cori speak** (M, H) | **builds; F1 and M1 speak Slovak, Czech, English** (M, H) |
| Windows ARM64 | **the same** (H) | **the same** (H) |
| macOS ARM64 | **the same** (H) | **the same** (H) |

- On every target both engines live in one process with **one** ONNX Runtime. **The fallback rule was not needed on any target.**
- All voices are faster than real time on every machine measured. cori has almost no margin on the ARM64 runner (§2.3).
- The sound symbols of `libpiper` are identical to those of `piper-tts` on all three targets (M, H).
- Four defects need work in `tabula-speech` or the specification (§5). One is a memory leak in eSpeak NG, found and fixed here (§2.4).

## 2. Measurements

### 2.1 Our PC, Windows 11 x64 (all M)

AMD Ryzen 7 3700X (8 cores, 16 threads). Two series: 12 sentences × 5 runs and × 3 runs, numbers written out. Supertonic: 2 threads, 8 steps. `libpiper` chooses its own number, 4 here. Each voice in a process of its own. Where the series differ, both ends are given. Other builds may have run on the PC at the same time.

"Work" = seconds of computing per second of speech; below 1 is faster than real time.

| Voice | Work: median | slowest sentence (its median) | worst single | Load | First sound: after loading | already loaded | Memory loaded | Peak of the process |
|---|---|---|---|---|---|---|---|---|
| `sk_SK-lili-medium` | 0.07 | 0.07 | 0.08 | 1.2 s | 1.5 s | 0.3 s | 110 MB | 195 MB |
| `cs_CZ-jirka-medium` | 0.06–0.07 | 0.07 | 0.07 | 1.2 s | 1.5 s | 0.4 s | 114 MB | 234 MB |
| `en_GB-cori-high` | 0.32–0.36 | 0.33–0.46 | 0.86 | 2.4 s | 3.4 s | 0.9–1.1 s | 169 MB | 257 MB |
| Supertonic F1, Slovak | 0.27–0.30 | 0.35 | 0.42 | 1.0 s | 2.5–2.8 s | 1.6–1.8 s | 369 MB | 339 MB |
| Supertonic M1, Slovak | 0.29–0.30 | 0.35 | 0.38 | 1.0 s | 2.6–2.9 s | 1.7 s | 369 MB | 339 MB |
| Supertonic F1, Czech | 0.28–0.32 | 0.36 | 0.41 | 0.9–1.2 s | 2.6–3.5 s | 1.6–1.8 s | 368 MB | 338 MB |
| Supertonic M1, Czech | 0.29 | 0.33 | 0.38 | 1.0 s | 2.6–2.7 s | 1.7 s | 369 MB | 338 MB |
| Supertonic F1, English | 0.32 | 0.35 | 0.39 | 1.0 s | 2.1–2.2 s | 1.1–1.2 s | 359 MB | 329 MB |
| Supertonic M1, English | 0.30 | 0.32 | 0.32 | 1.0 s | 2.1 s | 1.1 s | 359 MB | 327 MB |

"Memory loaded" is private memory, "peak" the largest working set; Windows counts them differently, so the first can be larger.

| Question of §5.2 | Result |
|---|---|
| Is the next sentence always ready? | Yes, in every run: the tightest moment left 1.0 s (cori), 3.6 s (lili), 5.4 s (jirka), 1.9 s or more (Supertonic) |
| Same sound symbols as `piper-tts`? | **Identical**, 36 of 36 sentences (`expected/`) |
| Both engines in one process? | Yes. Seven loads and releases in turn, one `onnxruntime.dll` |
| Memory after release | Returns to 26–48 MB (5 MB before the first load); no helper process needed (§2.4) |
| Machine check of the sound | plausible length, no silent file, no clipped sample, longest silence 1.6 s. jirka reaches a peak of 0.98: level the voices, do not amplify |
| Only 4 logical processors (2 cores) allowed | lili 0.08, cori 0.41, Supertonic 0.31 (single run). This is **not** a slow laptop: the cores stay fast |

**Against the Python figures** (`piper-tts` in WSL, `sherpa-onnx` in Node; 2 threads; other texts, so compare with care): lili 0.07 against 0.09–0.13, jirka 0.07 against 0.08–0.13, cori 0.32–0.36 against 0.53–0.62, Supertonic 0.27–0.32 against 0.34–0.71. The 1.28 of one Slovak sentence did **not** come back in 10 runs of the Slovak F1 text (worst 0.42), but that text has other sentences. Peak memory: Piper 195–257 MB against 466–553 MB, Supertonic about 340 MB against 609 MB.

### 2.2 Hosted runners (all H)

3 runs of the same 12 sentences, one voice per process. The log of this run does not name the processor models (the script prints them from now on). Virtual machines, so other work on the host can disturb.

| Runner | Image | Processors | Threads: Piper, Supertonic |
|---|---|---|---|
| `windows-2025` | Windows Server 2025, Visual Studio 2026, x64 | 4 logical | 2, 2 |
| `windows-11-arm` | Windows 11, Visual Studio 2026, ARM64 | 4 logical | 2, 2 |
| `macos-15` | macOS 15, Apple silicon, virtual | 3 logical | fast cores, not printed; 2 |

Each cell: Windows x64 / Windows ARM64 / macOS ARM64.

| Voice | Work: median | slowest sentence (its median) | worst single | First sound after loading, s | already loaded, s | Spare time before a gap, s |
|---|---|---|---|---|---|---|
| lili | 0.04 / 0.10 / 0.07 | 0.05 / 0.10 / 0.08 | 0.05 / 0.10 / 0.15 | 0.7 / 1.3 / 1.7 | 0.2 / 0.4 / 0.3 | 3.7 / 3.5 / 3.4 |
| jirka | 0.04 / 0.09 / 0.06 | 0.04 / 0.10 / 0.07 | 0.05 / 0.10 / 0.11 | 0.8 / 1.5 / 1.1 | 0.2 / 0.6 / 0.3 | 5.6 / 5.4 / 5.5 |
| cori | 0.23 / **0.73** / 0.47 | 0.24 / **0.73** / 0.53 | 0.31 / **0.79** / 0.56 | 1.7 / **3.9** / 2.4 | 0.7 / 2.2 / 1.4 | 1.9 / **−0.06** / 1.0 |
| Supertonic F1, Slovak | 0.13 / 0.42 / 0.44 | 0.17 / 0.48 / 0.47 | 0.19 / 0.51 / 0.56 | 1.3 / 3.6 / 2.9 | 0.8 / 2.6 / 2.7 | 5.5 / 3.9 / 3.9 |
| Supertonic M1, Slovak | 0.12 / 0.41 / 0.42 | 0.16 / 0.47 / 0.48 | 0.17 / 0.47 / 0.53 | 1.3 / 3.3 / 3.0 | 0.7 / 2.6 / 2.4 | 5.6 / 4.0 / 3.7 |
| Supertonic F1, Czech | 0.12 / 0.42 / 0.42 | 0.16 / 0.45 / 0.50 | 0.16 / 0.45 / 0.57 | 1.3 / 3.1 / 3.1 | 0.7 / 2.4 / 2.5 | 5.2 / 3.6 / 3.6 |
| Supertonic M1, Czech | 0.13 / 0.41 / 0.40 | 0.17 / 0.44 / 0.53 | 0.17 / 0.48 / 0.57 | 1.2 / 3.1 / 2.7 | 0.7 / 2.4 / 2.1 | 5.1 / 3.6 / 3.5 |
| Supertonic F1, English | 0.13 / 0.43 / 0.47 | 0.15 / 0.48 / 0.55 | 0.15 / 0.48 / 0.55 | 1.0 / 2.3 / 2.1 | 0.5 / 1.6 / 1.6 | 3.0 / 1.6 / 1.2 |
| Supertonic M1, English | 0.14 / 0.43 / 0.38 | 0.15 / 0.48 / 0.42 | 0.17 / 0.49 / 0.49 | 1.0 / 2.3 / 2.0 | 0.5 / 1.6 / 1.4 | 3.0 / 1.7 / 1.4 |

| Memory, MB | Windows x64: loaded, after release, peak | Windows ARM64: loaded, after release, peak | macOS: peak (resident size) |
|---|---|---|---|
| lili | 106, 27, 193 | 124, 59, 210 | 525 |
| jirka | 110, 29, 231 | 125, 47, 245 | 628 |
| cori | 165, 25, 253 | 158, 52, 251 | 526 |
| Supertonic, highest of the six | 367, 38, 339 | 383, 62, 347 | 421 |
| Both engines, 7 loads in turn | 369, 26–38, 340 | 384, 49–66, 356 | 748; resident size misleads, see §2.4 |

Machine check of all 48 sounds: plausible, no clipped sample, longest silence 1.5 s (H).

**The ARM64 job was slow, not stuck.** Its step "Speak and measure" took 12:17 minutes, macOS 10:51, Windows x64 4:02; the upload after it took seconds. The step consists almost only of computing speech, and the ARM64 and macOS runners need about three times as long as the x64 one for the same sentence (Supertonic 0.42 against 0.13).

### 2.3 What this means for a modest laptop

Nobody has measured one. The ARM64 runner is the slowest machine we have. **Suppose** a laptop needs twice its time (A):

| Voice | Work on such a laptop (A) | Result |
|---|---|---|
| lili, jirka | about 0.2 | fine |
| Supertonic | about 0.8–1.0 | just keeps up, or not; the first sound takes about 5 s |
| cori | about 1.5 | **cannot be used**: 10 s of speech need 15 s |

- **cori on ARM64, −0.06 s:** when a long sentence follows a short one, its sound was 0.06 s late at worst. That is an audible hitch at most.
- **Waiting for more sentences** cures this kind of gap, where the work is below 1. It cannot cure work above 1: the gap then grows with the length of the note. It also delays the first sound.
- **Supertonic as the English default** is right, and already specified: on ARM64 it needs 0.43 against 0.73. It is not enough for a slow machine.
- **A lighter English Piper voice is the real answer.** `en_GB-cori-medium` exists at the same pinned revision (63.2 MB, against 114.2): the same reader, Cori Samuel; recordings CC BY 4.0, so a credit is needed (R [11]). It has the size of lili and jirka, so about 0.1 on ARM64 is likely (A). **Not downloaded, not heard; the owner has to accept it by ear.** It also needs one more eSpeak file (`en-gb-x-rp`, R [11]).
- **Fewer steps for Supertonic:** 5 instead of 8 took the work from 0.41 to 0.26 and the first sound from 1.4 to 1.0 s; 4 threads instead of 2 gave little (0.36) (M, English F1, single runs). 5 is the engine's own default, but both listening tests used 8, so this too needs the owner's ear.

Rule for the player (proposal): measure the work while the first sentence is made. Below 0.6 start at once. From 0.6 to 0.9 start when two sentences are ready. Above 0.9 say that this voice is too slow for this computer and offer the lightest voice of the language.

### 2.4 Memory after release

First leak test: workflow run 52731652043, commit `fb348e2`; 30 rounds of load, speak one sentence, release (**H**). The run after the fix is **still to come**; the figures "after the fix" below are from our PC (M).

**Result: three different things were mixed up.**

| What | Finding | What we do |
|---|---|---|
| **A real leak, small, on every target** | eSpeak NG makes a copy of 1,344 bytes of the voice for its own sound generator every time a voice is set. Only that generator frees it; `libpiper` sets the voice for **every sentence** and never runs the generator. So each sentence read by Piper lost 1.3 KB: a note of 1,000 sentences, 1.3 MB | **Found and fixed**: `espeak-voice-copy.cmake`, one line in `DoVoiceChange`. On our PC 60 rounds grew by 0.10 MB before and by 0.02 MB, in one step, after. The sound symbols stay identical |
| **Memory kept by the allocator after a release** | Windows x64: 17–23 MB after the first release, up to 50–76 MB later (85 MB in the longer second run). ARM64: 42–69 MB. macOS: 11–24 MB | ask the allocator to give it back after each release ("pressure relief") |
| **The large macOS figures (up to 781 MB)** | not a leak and not memory in use: the **resident size** counts pages that are already freed | read the physical footprint instead |

**Resident size and physical footprint on macOS.** macOS leaves freed pages in place, marked as reusable, until something else needs them. The resident size counts them, the footprint (the "Memory" column of Activity Monitor) does not. `vmmap` shows it for lili after 10 rounds: the allocator's largest regions have 173, 87 and 73 MB resident but only 64, 160 and 0 KB of them hold data. The whole program had 28.5 MB footprint at 398 MB resident. About 170 MB more are system libraries that all programs share. Neither setting nor relief lowers the resident size (H); the system takes the pages when it needs them.

**The LEAKS lines of that run on macOS were noise of the measure, not the leak above.** The allocator's own statistic also counts freed blocks it keeps at hand. It jumped between fixed levels (5.5, 6.5, 7.7, 13.2, 15.8 MB) and came back to the lowest one, which a leak cannot do. When it said 8.2 MB, `leaks` counted 5.6 MB of live blocks. A slope through such values depends on where the last jump falls. `leaks` itself said "0 leaks" because eSpeak's list still pointed to the copies of 10 rounds.

| Line called LEAKS | Slope then | Lowest value, second / last ten rounds | Verdict |
|---|---|---|---|
| `en_GB-cori-high`, no arena, relief | 0.302 | 5.6 / 5.6 MB | noise |
| `cs_CZ-jirka-medium`, no arena, relief | 0.087 | 7.6 / 7.6 MB | noise |
| `sk_SK-lili-medium`, no arena, relief | 0.057 | 7.6 / 7.6 MB | noise |
| `supertonic-sk-F1`, no arena | 0.052 | 5.5 / 5.5 MB | noise |
| six voices in turn | 0.146 | 5.7 / 6.7 MB; with relief 5.7 / 5.7 | cannot tell from 30 rounds: the next run has 204 |
| `sk_SK-lili-medium`, 10 rounds for `vmmap` | 0.194 | too few rounds | cannot tell: the next run has 100 or more |

**The rule now** (`src/leak.rs`). Exact live bytes: the heap summary on Windows, the count of `leaks` on macOS, after one third, two thirds and all of the rounds.

1. **Leak:** more than **1 KB per round** over the last two thirds, and growth in both halves of them (a buffer made once grows in one half only); or more than **20 MB** allocated after a release.
2. **Kept:** more than **40 MB** held after any release.
3. **Control:** a mode that leaks 4 KB per round on purpose must be called LEAKS, otherwise the job fails. With 2 KB it was found too, but measured as 1.5 KB in 100 rounds (M), because single buffers of 20–30 KB come and go. It also caught a fault of the test itself: at first the compiler had removed the deliberate leak.

**Settings chosen**

| Setting | Effect (H, first run) | Cost | Choice |
|---|---|---|---|
| Pressure relief after each release | held afterwards: Windows x64 17–19 MB, ARM64 15–27 MB, macOS 9–11 MB | 1–1.5 ms, 4–11 ms, 2–4 ms per release; none while speaking | **on, everywhere** |
| Supertonic without the arena of ONNX Runtime | while loaded: Windows x64 188 instead of 276 MB, ARM64 209–216 instead of 257–292 MB; peak about 40 and 30 MB lower | Windows: no difference that stands out (0.25–0.28 against 0.22–0.27; ARM64 0.42–0.45 against 0.42–0.45) | **off on Windows** (`no-arena.txt`) |
| the same on macOS | peak 156–199 instead of 169–225 MB, nothing after release | about 15 % slower (0.37–0.47 against 0.30–0.38) | **leave the arena on** |
| Piper | `libpiper` already runs without arena and memory pattern | — | nothing to set |

A helper process is **not needed for memory**. Whether to have one as protection against a crash of an engine is a separate question (§5, defect 2).

**What each test can and cannot see** (M). The first version of this report trusted the whole-engine test alone. The review ran it with the unpatched library, and it said "no leak" three times out of three (0.85–0.99 KB per round).

| Test | Sees | Does not see |
|---|---|---|
| **Sound symbols only** (section 0 of `leak.sh`): load once, 6,000 sentences to warm up, 12,000 measured; limit **100 bytes per sentence**; control 1,000 bytes | leaks per sentence on the way from text to sound symbols in Piper | leaks while making sound, while loading, and anything in Supertonic |
| **Whole engine** (sections 1 to 4): load, speak one sentence, release; limit 1 KB per round; control 4 KB | leaks from about **4 KB per round** for certain | smaller ones: buffers of 20–35 KB come and go and hide them. 2 KB was caught, 1.3 KB was caught in 60 rounds and missed in 100 and 204 |

The limit of the whole-engine test stays: single buffers alone reach 0.3 KB per round, and the old leak showed as little as 0.85 KB, so a lower limit would leave no safe distance to either side.

| Sound symbols only, our PC | lili | jirka | cori |
|---|---|---|---|
| without the fix | **1,344.0** bytes per sentence, LEAKS | **1,344.0**, LEAKS | **1,344.0**, LEAKS |
| with the fix | **0.0**, no leak | **0.0**, no leak | **0.0**, no leak |

The control was measured as 1,000.0 bytes. Each run takes about 10 seconds.

**The real crate must run both tests in CI**, each with its control, at least before each update of an engine. A clean result still allows a leak of up to about 4 KB per load or per sentence of sound.

## 3. Sizes

| Windows x64 (M) | Unpacked | Compressed (xz) |
|---|---|---|
| `onnxruntime.dll` 1.28.2, shared by both engines | 17.80 MB | |
| `sherpa-onnx-c-api.dll` | 5.86 MB | |
| `piper.dll` with eSpeak NG and Open JTalk inside | 1.99 MB | |
| eSpeak NG data for three languages (10 files; all languages: 18.5 MB) | 0.93 MB | |
| **Both engines** | **26.6 MB** | **6.8 MB** |
| of this only Piper needs | 2.9 MB | 0.8 MB |
| Visual C++ files `msvcp140`, `vcruntime140`, `vcruntime140_1`, if we put them beside the program | 0.73 MB | not measured |

| Runners (H), bytes | Windows x64 | Windows ARM64 | macOS ARM64 |
|---|---|---|---|
| ONNX Runtime | 17,799,168 | 17,635,328 | 28,775,120 |
| `sherpa-onnx-c-api` | 5,864,960 | 5,853,184 | 6,990,576 |
| `piper` | 2,010,112 | 2,027,520 | 2,330,416 |
| eSpeak NG data | 930,316 | 930,316 | 930,304 |
| **Together** | **26.6 MB** | **26.4 MB** | **39.0 MB** |
| **Together, compressed (xz)** | **6.8 MB** | **6.0 MB** | **7.0 MB** |
| only Piper, compressed | 0.79 MB | 0.75 MB | 0.83 MB |

- **Installer: 6–7 MB more on every target**, below the 10–25 MB of the specification (A that the installer compresses about as well).
- **Packs as in the specification** (M, sums of `models.txt`): Supertonic 145.3 MB, lili 63.2, jirka 63.2, cori 114.2. First pack **208.5 MB** (Slovak, Czech) or **259.5 MB** (English), all three 386.0 MB.

## 4. Licences of everything that would ship

Source of each row: the licence file of the pinned revision unless stated (R).

| Piece | In | Licence |
|---|---|---|
| `libpiper` 1.9.3 | `piper.dll` | GPL-3.0-or-later (project statement [2], text [3]) |
| eSpeak NG `212928b`, program part **and data**, with `ucd-tools` | `piper.dll`, `espeak-ng-data` | GPL-3.0-or-later; `getopt` part BSD-2-Clause; Unicode data under the Unicode licence [4] |
| Open JTalk with MeCab `4a1ef70` (Japanese only, but always built in) | `piper.dll` | BSD-3-Clause style, two notices [5] |
| nlohmann/json, uni-algo (copied into `libpiper`) | `piper.dll` | MIT; public domain or MIT |
| `sherpa-onnx` 2.0.4, library and crates | `sherpa-onnx-c-api` | Apache-2.0 [6] |
| Linked into it: kaldifst, kaldi-decoder, kaldi-native-fbank, kaldi-native-io, kaldi-hmm-gmm, OpenFst, simple-sentencepiece | same | Apache-2.0 |
| Linked into it: KISS FFT; hclust-cpp; utf8proc; nlohmann/json | same | BSD-3-Clause; BSD-2-Clause style; MIT and Unicode; MIT |
| ONNX Runtime 1.28.2, built by the `sherpa-onnx` author, not by Microsoft | `onnxruntime` | MIT, with `ThirdPartyNotices.txt` [7] |
| Rust crates in the program: `serde`, `serde_json`, `serde_core`, `itoa`, `memchr`, `zmij` | program | on the project's allowed list (M: `cargo deny`) |
| Visual C++ runtime (or linked in) | Windows | Microsoft redistributable terms (A, not read) |
| lili, jirka | pack | recordings CC0; base voice Hi-Fi TTS CC BY 4.0, credit needed. The Piper project grants no licence for a trained model [2] |
| cori | pack | recordings public domain, trained from scratch (`MODEL_CARD`); same remark |
| Supertonic 3 int8 | pack | OpenRAIL-M with use restrictions; the converted package carries only an MIT text |

**No conflict found between the program parts** (not legal advice): GPL-3.0-or-later may be combined with AGPL-3.0, the rest is permissive. What needs care:

1. The restrictions of the Supertonic model stay with the downloaded model, never in the terms of the program (specification §3.4).
2. Offering `piper.dll` means offering its complete source: `libpiper`, eSpeak NG and Open JTalk at the pinned commits plus our build script. Keep these archives beside each release instead of trusting three foreign repositories.
3. `cargo deny` with the root rules rejects one crate: `webpki-roots` (CDLA-Permissive-2.0). It belongs to the downloader inside the build script of `sherpa-onnx-sys` and does not ship. The root `deny.toml` needs an exception for this crate, or we bind the C interface ourselves (about 100 lines; removes most of the 150 build crates). Advisories, bans and sources pass (M).

## 5. Run time: four defects, needs, traps

### Defects

| # | Defect | Fix in `tabula-speech` or the app | Must the specification change? |
|---|---|---|---|
| 1 | **Folder names outside the Windows code page end the program** (Piper) | program manifest with `activeCodePage` = UTF-8; proven here and on both Windows runners (M, H). Keep the folder test | **Yes**, §5.1 or §5.2: the app needs this manifest; §5.3: voices must load from a user folder with accents |
| 2 | **A damaged voice file can end the program**: with Piper a cut model or a broken settings file, with Supertonic a cut `tts.json` or `voice.bin` (M) | check the SHA-256 of every file before every load; for Piper also a small C++ wrapper with `try`/`catch`. A helper process would cover the rest: to be decided | The hash check is there (§5.3). **Add** the wrapper to §5.2, with a test that a damaged file gives "The voice could not start" |
| 3 | **Neither engine stops in mid-sentence** (M, H, R) | the player cuts the sound at once; the engine finishes its sentence in the background and the result is thrown away; a new `speak` waits for that | **Yes**, §5.2 says that `sherpa-onnx` can. §5.4: a new reading may start late, by up to 3 s here |
| 4 | **Every sentence read by Piper leaks 1.3 KB** (eSpeak NG inside `libpiper`) (M) | the one-line patch `espeak-voice-copy.cmake`; relief after each release; the leak test in CI | **Add** to §5.1: voice released means memory given back, with the bounds of §2.4 |

The numbers 1 to 3 below give the details of the first three; the fourth is in §2.4.

### Details and needs

1. **Names with accents (M).** `libpiper` reads paths in the Windows code page of the process. With a voice in a folder `Žiačka Ľ 学` the program **ended at once**. With `activeCodePage` = UTF-8 in the program's manifest (`utf8.manifest`) it works. Voices live under the user's folder, so for Slovak and Czech users this is a must. Supertonic works either way. The manifest changes the code page of the whole app; Tauri accepts an own manifest (A).
2. **`libpiper` throws C++ exceptions through its C interface (M).** A damaged model file ends the whole program (`Rust cannot catch foreign exceptions, aborting`); **Supertonic is not safe either** (M): it returns an error for a missing file and for a cut `.onnx` file, but a cut `tts.json` or `voice.bin` **ends the whole program**, inside `sherpa-onnx`, and a cut `unicode_indexer.bin` gives no error at all: it speaks from a damaged table. So the hash of **every** file must be checked immediately before each load. A C++ wrapper with `try`/`catch` closes the exceptions of Piper; whether one would help with `sherpa-onnx` is not tried, because it may end the program itself. Only a helper process protects the unsaved note against every such case.
3. **Neither engine stops in mid-sentence.** The specification says `sherpa-onnx` can. In 2.0.4 the Supertonic part asks only between text pieces of up to 300 characters (R [8]); a stop during the longest sentence returned after 1.3–2.0 s (Supertonic), 1.2–1.5 s (cori), 0.2–0.4 s (lili, jirka) on our PC (M), and after up to 3.3, 3.0 and 0.6 s on the runners (H). The player must cut the sound at once and let the engine finish in the background. For the same reason the first sound comes only when the first sentence is complete.
4. `libpiper` can return a sentence in pieces if the voice is split into two files [9]. That would cut cori's first sound, but means changed voice files. Not tried.
5. **One Piper voice at a time**: eSpeak NG is global, releasing one voice shuts it down for all (R [10]). The design loads one voice at a time anyway.
6. `libpiper` has no setting for the number of threads (R [10]).
7. Supertonic is not repeatable by default: its random seed is new for each call (R [8]). A fixed `seed` in the extra options makes tests stable.
8. What each file needs. **Windows:** `piper.dll` needs `onnxruntime.dll` and `MSVCP140`, `VCRUNTIME140`, `VCRUNTIME140_1`, which a clean Windows may lack; `sherpa-onnx-c-api.dll` needs `onnxruntime.dll`; `onnxruntime.dll` needs nothing beyond Windows (M: x64 files of our build, ARM64 files of the two ready libraries; the list for the ARM64 `piper.dll` comes with the next run). **macOS:** the libraries need each other through `@rpath`, otherwise only parts of the system: `libc++`, `libSystem`, `libobjc`, `libiconv`, CoreML, Foundation, CoreFoundation (H).
9. Offline: none of the four Windows program files imports a network library directly (M). Not checked: loading one later, and a network capture.
10. The folder of the program is searched before `System32`, so our `onnxruntime.dll` should win (A) over the different copy that Windows carries there (M: present on this PC). Check it in the installed app.

**The leak fix is part of the build.** `espeak-voice-copy.cmake` changes GPL code: it carries the licence, the date and a notice of the change, and the changed eSpeak source gets the same notice. If it no longer fits, or if `libpiper` does not build at all, `setup.sh` stops with an error. Only `SPEECH_WITHOUT_PIPER=1` goes on without Piper; `leak.sh` always fails then. With the fix, eSpeak's own speech function (`espeak_Synth`, still exported by the library) must never be called.

**Build traps.** `libpiper` passes include folders to eSpeak NG without quotes, so its build **fails in a folder with a space** (M); `setup.sh` works around it. On the runners it built without any change, with CMake 4.5 (H). It asks for CMake 3.26. A cross-build for ARM64 stops where the new ARM64 `espeak-ng` has to run to make the data; with the x64 program in its place it goes through and the data is identical (M).

## 6. Recommendation for `crates/tabula-speech`

| Topic | Recommendation |
|---|---|
| Engines | **Both, on all three targets.** The fallback stays in the design but is used nowhere. No new dependency in the core |
| Build switches | `piper`, `supertonic`, both on by default; `supertonic` alone was built and run on Windows x64 (M) |
| GPL part | `libpiper` as a separate library file, loaded only by `tabula-speech`; the C++ wrapper lives there too. `tabula-core` and `tabula-page` stay banned from all of it |
| Linking | Shared libraries, one ONNX Runtime 1.28.2 for both. The static `sherpa-onnx` package would bring a second ONNX Runtime and the other C++ runtime (A) |
| Libraries | Build `piper` once per target in a hand-started CI job, publish the three libraries as pinned, hashed files, and let `build.rs` only check and link them. Then a normal build needs no CMake. Set `SHERPA_ONNX_LIB_DIR`, otherwise the crate downloads without a checksum |
| Interface | as in `src/main.rs`: load, speak one sentence, stop, release. "Stop" means "make no further sentence" |
| Speed | the player rule of §2.3; ask the owner to hear `en_GB-cori-medium` and Supertonic with 5 steps |
| Memory | one voice at a time, reused, released after two minutes; pressure relief after each release; arena off for Supertonic on Windows only; no helper process (§2.4) |
| Safety | UTF-8 manifest, C++ wrapper, hash before each load (§5) |
| Installer | three libraries, 0.9 MB eSpeak data, licence texts, `msvcp140.dll` beside the program on Windows; on macOS the libraries must be signed with the app |
| Packs | as specified; no change of sizes |
| Voice change | reload the voice (1–2.4 s here); show "preparing" |

Defaults of the specification hold: Lili and Jirka start fastest and use least memory. For English, Supertonic stays the default: about the same work as cori on our PC, clearly less on ARM64.

## 7. Open

| Item | How it closes |
|---|---|
| The leak fix on the runners, above all macOS | run `speech-spike` with `test` = `memory` once more (§2.4) |
| The leak in eSpeak NG | report it to the project; until then our patch is a change of GPL code: keep it in the published source and mark it |
| **A modest laptop** | the largest risk left. Nobody has measured one; run the spike on a real one before the English voices are fixed |
| English on slow computers | the owner hears `en_GB-cori-medium` and 5 steps |
| Hosted runners are virtual machines, one run each | repeat before a speed promise |
| How the new build sounds | the owner's ears, above all Piper with written-out numbers |
| Sound symbols | compared for 36 sentences without digits, not for whole notes |
| ONNX Runtime and `sherpa-onnx` are ready-made files from one author's release page | accept with pinned hashes (these match the digests GitHub lists), or build them ourselves |
| Updates | `libpiper` changes often (four 1.9 releases in its change log); each update repeats `expected/` and the listening test |
| Wording for GPL source offer, model terms | professional review |

**Tools on the PC used:** no CMake on the search path. The CMake 3.22 that belongs to the Android SDK was already there and was used with a lowered minimum in the fetched copy. A proper setup is CMake 3.26 or newer (Visual Studio Installer → "C++ CMake tools for Windows", or `winget install Kitware.CMake`); nothing was installed.

## Sources (accessed 2026-12-30)

1. <https://github.com/OHF-Voice/piper1-gpl/blob/v1.9.3/.github/workflows/build-libpiper.yml> (we read the file, not a result)
2. <https://github.com/OHF-Voice/piper1-gpl/blob/v1.9.3/docs/LICENSING.md>
3. <https://github.com/OHF-Voice/piper1-gpl/blob/v1.9.3/COPYING>
4. <https://github.com/espeak-ng/espeak-ng/tree/212928b394a96e8fd2096616bfd54e17845c48f6> (`README.md`, `COPYING*`)
5. <https://github.com/tsukumijima/open_jtalk/tree/4a1ef70897689d2ee6b8f9be35454a3a4b15b289/src> (`COPYING`, `mecab/COPYING`)
6. <https://github.com/k2-fsa/sherpa-onnx/blob/v2.0.4/LICENSE>; list of linked parts: `cmake/` and `CMakeLists.txt` of the same tag. Licences of the linked parts read on their default branches, OpenFst at its tag
7. <https://github.com/microsoft/onnxruntime/tree/v1.28.2>; build used by `sherpa-onnx`: `cmake/onnxruntime-win-x64.cmake` (<https://github.com/csukuangfj/onnxruntime-libs>)
8. <https://github.com/k2-fsa/sherpa-onnx/blob/v2.0.4/sherpa-onnx/csrc/offline-tts-supertonic-impl.cc>
9. <https://github.com/OHF-Voice/piper1-gpl/blob/v1.9.3/docs/STREAMING.md>
10. <https://github.com/OHF-Voice/piper1-gpl/blob/v1.9.3/libpiper/src/piper.cpp>
11. <https://huggingface.co/rhasspy/piper-voices/blob/b35e8d70c72a6e090b48d2886a80bce91d8a9593/en/en_GB/cori/medium/MODEL_CARD>
