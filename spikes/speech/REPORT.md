# Speech-engine spike: report (P10, step 1)

2026-12-30. Question: [READ_ALOUD §5.2](../../docs/specs/READ_ALOUD.md). How to run it: [README.md](README.md).
Every fact is marked **M** (measured here), **R** (read today at the source given) or **A** (assumed). **Nobody listened to the sounds of this spike**: they were checked by machine for length, silence and clipping only.

## 1. Answer

| Target | Piper (`libpiper` 1.9.3) | Supertonic (`sherpa-onnx` 2.0.4) |
|---|---|---|
| Windows x64 | **builds; lili, jirka and cori speak** (M) | **builds; F1 and M1 speak Slovak, Czech, English** (M) |
| Windows ARM64 | **compiles and links** as an ARM64 library, cross-built on the x64 PC (M). **Not run yet**: workflow | the test program links against the ready ARM64 library (M). **Not run yet**: workflow |
| macOS ARM64 | upstream builds and tests it on `macos-26` in its own CI (R [1]). **Not built by us yet**: workflow | ready library exists (M: opened). **Not run yet**: workflow |

- On Windows x64 both engines live in one process with **one** ONNX Runtime, faster than real time, offline.
- **The fallback rule is not needed so far.** The main unknown, `libpiper` on Windows ARM64, is reduced to "does it run". Were it to fail there, that target offers Supertonic only: still a male and a female voice in each language. The scripts then go on without Piper by themselves and say so in the log.
- Two changes to the plan are needed: a program manifest for user names with accents (§5.1) and a guard against C++ exceptions of `libpiper` (§5.2).

## 2. Measurements, Windows 11 x64 (all M)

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
| Memory after release | Returns to 26–48 MB (5 MB before the first load); no growth over the seven rounds that would call for a helper process |
| Machine check of the sound | plausible length, no silent file, no clipped sample, longest silence 1.6 s. jirka reaches a peak of 0.98: level the voices, do not amplify |
| Only 4 logical processors (2 cores) allowed | lili 0.08, cori 0.41, Supertonic 0.31 (single run). This is **not** a slow laptop: the cores stay fast |

**Against the Python figures** (`piper-tts` in WSL, `sherpa-onnx` in Node; 2 threads; other texts, so compare with care): lili 0.07 against 0.09–0.13, jirka 0.07 against 0.08–0.13, cori 0.32–0.36 against 0.53–0.62, Supertonic 0.27–0.32 against 0.34–0.71. The 1.28 of one Slovak sentence did **not** come back in 10 runs of the Slovak F1 text (worst 0.42), but that text has other sentences. Peak memory: Piper 195–257 MB against 466–553 MB, Supertonic about 340 MB against 609 MB.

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

- **Installer: about 7 MB more on Windows x64**, below the 10–25 MB of the specification (M for the archive; A that the installer compresses about as well).
- Windows ARM64: 17.64 + 5.85 + 1.98 MB for the same libraries (M), so the same (A for the compressed size). macOS: 28.78 + 6.99 MB without `libpiper` (M); the workflow measures the rest.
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

## 5. What the engines need at run time, and traps

1. **Names with accents (M).** `libpiper` reads paths in the Windows code page of the process. With a voice in a folder `Žiačka Ľ 学` the program **ended at once**. With `activeCodePage` = UTF-8 in the program's manifest (`utf8.manifest`) it works. Voices live under the user's folder, so for Slovak and Czech users this is a must. Supertonic works either way. The manifest changes the code page of the whole app; Tauri accepts an own manifest (A).
2. **`libpiper` throws C++ exceptions through its C interface (M).** A damaged model file ends the whole program (`Rust cannot catch foreign exceptions, aborting`); Supertonic returns an error for the same damage. Checking the hash before loading (already in the specification) prevents the known case; a small C++ wrapper with `try`/`catch` around the calls closes it.
3. **Neither engine stops in mid-sentence.** The specification says `sherpa-onnx` can. In 2.0.4 the Supertonic part asks only between text pieces of up to 300 characters (R [8]); measured, a stop during the longest sentence returned after 1.3–2.0 s (Supertonic), 1.2–1.5 s (cori), 0.2–0.4 s (lili, jirka). The player must cut the sound at once and let the engine finish in the background. For the same reason the first sound comes only when the first sentence is complete.
4. `libpiper` can return a sentence in pieces if the voice is split into two files [9]. That would cut cori's first sound, but means changed voice files. Not tried.
5. **One Piper voice at a time**: eSpeak NG is global, releasing one voice shuts it down for all (R [10]). The design loads one voice at a time anyway.
6. `libpiper` has no setting for the number of threads (R [10]).
7. Supertonic is not repeatable by default: its random seed is new for each call (R [8]). A fixed `seed` in the extra options makes tests stable.
8. `piper.dll` needs `MSVCP140.dll`, which a clean Windows may lack; the other two libraries need nothing beyond Windows (M).
9. Offline: none of the four Windows program files imports a network library directly (M). Not checked: loading one later, and a network capture.
10. The folder of the program is searched before `System32`, so our `onnxruntime.dll` should win (A) over the different copy that Windows carries there (M: present on this PC). Check it in the installed app.

**Build traps.** `libpiper` passes include folders to eSpeak NG without quotes, so its build **fails in a folder with a space** (M); `setup.sh` works around it. It asks for CMake 3.26. A cross-build for ARM64 stops where the new ARM64 `espeak-ng` has to run to make the data; with the x64 program in its place it goes through and the data is identical (M).

## 6. Recommendation for `crates/tabula-speech`

| Topic | Recommendation |
|---|---|
| Engines | Both, on all three targets, if the workflow confirms ARM64 and macOS. No new dependency in the core |
| Build switches | `piper`, `supertonic`, both on by default; a target without Piper is built with `supertonic` alone |
| GPL part | `libpiper` as a separate library file, loaded only by `tabula-speech`; the C++ wrapper lives there too. `tabula-core` and `tabula-page` stay banned from all of it |
| Linking | Shared libraries, one ONNX Runtime 1.28.2 for both. The static `sherpa-onnx` package would bring a second ONNX Runtime and the other C++ runtime (A) |
| Libraries | Build `piper` once per target in a hand-started CI job, publish the three libraries as pinned, hashed files, and let `build.rs` only check and link them. Then a normal build needs no CMake. Set `SHERPA_ONNX_LIB_DIR`, otherwise the crate downloads without a checksum |
| Interface | as in `src/main.rs`: load, speak one sentence, stop, release |
| Installer | three libraries, 0.9 MB eSpeak data, licence texts, `msvcp140.dll` beside the program on Windows; on macOS the libraries must be signed with the app |
| Packs | as specified; no change of sizes |
| Voice change | reload the voice (1–2.4 s here); show "preparing" |

Defaults of the specification hold: Lili and Jirka start fastest and use least memory. For English both choices compute about the same; cori uses half the memory, Supertonic starts sooner.

## 7. Open

| Item | How it closes |
|---|---|
| Windows ARM64 and macOS: run, speed, memory | start the workflow `speech-spike` |
| A modest laptop | nobody has measured one; the 2-core run above is no substitute |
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
