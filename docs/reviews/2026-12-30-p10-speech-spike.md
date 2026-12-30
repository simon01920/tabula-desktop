# QA review: speech-engine spike (P10, first step)

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content). The spike had been published before this review.

Reviewed as committed: `spikes/speech` (tree `53bd1be9613b7965591092d570e02412d02f4c1d`) and `.github/workflows/speech-spike.yml` (blob `cc2135937568403e814d962fa3b28f87bcf21339`), commits `53d4582` and `fb348e2`. The runner log belongs to `53d4582`. Not legal advice.

## Verdict: PASS on the conclusion, with conditions

**Both engines on all three targets, with one shared ONNX Runtime: confirmed.** The figures for the three runners are in the log, and I built and ran the Windows x64 part again.

**Nothing has to be removed from the public repository.** No model, library or recording is committed; I found no private path, name or secret in the files or their history.

**Before `crates/tabula-speech` is built:** S1 and S2. One statement in the report is wrong and the proposed fix does not cover the case.

## 1. What I ran

| Check | Result |
|---|---|
| Build from the committed files in a new folder | works, with CMake 3.22 through the documented detour. Result: eSpeak data identical, `piper.dll` not byte-identical (it holds build paths) |
| Sound symbols | identical for lili, jirka and cori |
| Speed, one run, busy PC | lili 0.10, jirka 0.10, cori 0.42. Above the report's 0.07, 0.07 and 0.32–0.36, in line with the load |
| Runner tables §2.2 | every value I compared with the log is right: work, first sound, spare time, stop, memory, sizes, symbols, 48 plausible sounds |
| Published hashes | the three engine packages and the ONNX Runtime package equal the digests GitHub lists; the tag of `libpiper` points to the pinned commit; 9 of 9 large model files equal the hashes their publishers list |

**The patch.** With CMake older than 3.26 the script lowers the required version and leaves out `libpiper`'s command-line tool. If the path contains a space, it writes the short folder name into two compiler options. No engine code is changed. Documented honestly; the runners needed neither.

## 2. The three defects

| | Reproduced | Judgement |
|---|---|---|
| 1. Folder names | yes, and **wider than stated**: without the manifest Piper also dies for a folder with only Slovak letters on a Slovak PC, not just for names "outside the code page". Supertonic works. With the manifest all cases work | the UTF-8 manifest is the right fix. Correct the wording |
| 2. Damaged files | yes, see the table | **fix not sufficient**, S1 |
| 3. No stop in mid-sentence | in the log: 0.1 to 3.3 s | cutting the sound at once is right |

| Damage | Piper | Supertonic |
|---|---|---|
| model cut, emptied or changed at the start | process ends | error returned |
| settings file broken or missing (`.onnx.json`, `tts.json`) | process ends | **process ends** |
| `voice.bin` cut | – | **process ends** |
| 4 kB changed inside the weights | no error, **the sound is invalid numbers** | not tried |
| `unicode_indexer.bin` cut | – | no error, wrong speech |
| eSpeak `phondata` cut | no error | – |

## 3. Supply chain

| Source | Pinned | Hash checked before use |
|---|---|---|
| `sherpa-onnx` packages, ONNX Runtime headers, `libpiper` source, all voice files | version or commit | **yes**, SHA-256, also for files already on the disk; HTTPS only, also after redirects |
| eSpeak NG, Open JTalk | full commit, fetched by `libpiper`'s own build | by git's commit identity only (S4) |
| Rust crates | `Cargo.lock` | yes |
| `sherpa-onnx-sys` build script | would download **without** a checksum; the script prevents it by setting the library folder | must stay so in the product |

The hashes prove that the files are the published ones, not what is in them. ONNX Runtime and `sherpa-onnx` are ready-made by one person's release automation, and so is the int8 conversion of Supertonic. Acceptable for a spike. For the product see S3.

## 4. Licences

"No conflict" is right for the program: AGPL-3.0 and GPL-3.0-or-later may be combined, and Apache-2.0, MIT and BSD parts fit. Selling the app is allowed. To ship with it:

- the texts of GPL-3.0, Apache-2.0, MIT, BSD, Unicode, and ONNX Runtime's third-party notices;
- the offer of the complete source of `piper` with the pinned eSpeak NG and Open JTalk and the changes that `libpiper`'s build makes to eSpeak NG;
- a credit for the base voice of lili and jirka: Hi-Fi TTS, reader Cori Samuel, CC BY 4.0. The model cards name this base but not its licence, so the cards alone are not enough;
- for Supertonic: the OpenRAIL-M text and its use restrictions as binding terms for the model. It allows commercial use and distribution. The conversion package carries an MIT text only; that does not replace the OpenRAIL-M terms of the weights. The app must follow the stricter one, as planned.

Open for the professional review: whether a trained voice inherits rights from its recordings (the Piper project takes no position), and shipping Microsoft's C++ files beside a GPL library.

## 5. Workflow

Good: started by hand only, `contents: read`, all actions pinned by commit, no secrets, credentials not kept, input passed as an environment variable and checked, time limit. Artifacts are sounds of synthetic sentences and build logs, kept 14 days.

## 6. Measurements

- "Work" is computing time divided by the length of the sound made, pauses inside the sentence included. That is the right figure for "does it keep up".
- "Spare time" assumes that playing starts with the first sentence and that no pause is added between sentences. Slightly pessimistic, which is the safe side.
- "Memory loaded" is read after all sentences were spoken, not after loading. Rename it.
- Windows figures are private memory. The macOS figures of this run are resident size and **cannot be compared** with them; the report says so.
- **macOS memory: open, correctly labelled.** The seven voices do not add up, so memory is reused; but the same voice stood at 405 MB first and 748 MB last. The second run must decide by "in use" memory.
- **cori on Windows ARM64: 0.71 to 0.73 is solid** (two series, worst single 0.79). It keeps up on that machine with a hitch of 0.06 s and leaves nothing for a slower one. Supertonic as the English default is the right consequence. The factor of two for a modest laptop is a guess, marked as one.

## 7. Findings

### BLOCKING

None for the spike.

### SHOULD FIX

| # | Where | Problem | Fix |
|---|---|---|---|
| S1 | REPORT §5, defect 2; READ_ALOUD §5.2 | "Supertonic returns an error for the same damage" holds for the `.onnx` file only. With a damaged `tts.json` or `voice.bin` `sherpa-onnx` ends the whole process. A C++ wrapper with `try`/`catch` around Piper does not help there, and whether one around Supertonic would is unproven. For an editor with unsaved text this is the wrong place to crash. | Correct the report. Check the hash of **every** file of a voice before loading, not only the model. Treat the engines as code that can end the process: decide on a **helper process on all targets**, not only as a memory remedy for macOS. |
| S2 | `tabula-speech` tests | A damaged model can give invalid numbers instead of an error. | Refuse sound with non-finite samples; test each file of a voice in damaged, empty and missing form, with accented folders. |
| S3 | §6, libraries | The product would rest on ready-made binaries of one author. | Build the libraries in our own pinned CI job where possible, or keep our own hashed copies and record who built them. |
| S4 | `setup.sh` | eSpeak NG and Open JTalk are fetched during the build. If a repository disappears, neither the build nor the source offer works. | Archive both at the pinned commit with a SHA-256 and build from the archives. |
| S5 | building locally | `piper.dll` built on a PC contains the builder's folder names (11 places). | Ship only libraries from CI; add a check for user paths. |

### NOTES

- N1. The macOS code after `53d4582` had not been compiled when it was committed; the report says so.
- N2. The CMake version of the runners is not pinned.
- N3. `cargo deny` with the root rules rejects `webpki-roots`, as reported; it belongs to a build script only.

## 8. Not checked

- How any voice sounds. macOS and ARM64 beyond the log. The second run with the leak test.
- Licences of the parts linked into `sherpa-onnx`, one by one.
- The ARM64 cross-build and the figures for 5 steps.
