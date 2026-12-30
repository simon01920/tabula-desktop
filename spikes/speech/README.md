# Speech-engine spike (P10, milestone M2)

Disposable. Answers [READ_ALOUD §5.2](../../docs/specs/READ_ALOUD.md): can both engines be built from Rust and speak every accepted voice on each target? Results: [REPORT.md](REPORT.md). Own Cargo workspace; the root workspace, its lock file and the gates do not see it.

## Run

Needs Rust, a C++ compiler (Windows: Visual Studio 2022 "Desktop development with C++"), CMake 3.26 or newer, git, curl; Git Bash on Windows.

```sh
bash scripts/setup.sh   # fetch, check hashes, build, collect target/stage
bash scripts/run.sh     # speak and measure; WAVs in target/wav
bash scripts/leak.sh    # load, speak, release 100 to 200 times; and 18,000 sentences to sound symbols
```

| Variable | Meaning |
|---|---|
| `SPEECH_MODELS` | folder that already holds the voices; nothing is downloaded, the hashes are still checked |
| `SPEECH_RUNS` | how often each text is spoken (default 5) |
| `SPEECH_THREADS` | threads for Supertonic (default 2). `libpiper` 1.9.3 has no such setting: it takes half the logical processors, at most 4 |
| `SPEECH_STEPS` | computing steps of Supertonic (default 8, as in the listening tests) |
| `SPEECH_ROUNDS`, `SPEECH_LONG` | rounds of the leak test (default 100; long tests 200) |
| `SPEECH_LEAK` | set: leaks 4 KB per round on purpose; the test must find it |
| `SPEECH_NO_ARENA` | settings file for ONNX Runtime under Supertonic (`no-arena.txt`): no memory arena, no memory pattern |
| `SPEECH_RELIEF` | set: ask the allocator to give back freed pages after each release |
| `SPEECH_WITHOUT_PIPER` | 1: go on with Supertonic only if `libpiper` does not build. Otherwise that is an error, and a leak fix that no longer applies always is |
| `CMAKE` | the CMake to use. With one older than 3.26 the script lowers the minimum in the fetched copy |

On the three runners: Actions → `speech-spike` → Run workflow (`.github/workflows/speech-spike.yml`, by hand only).

## What is inside

| File | Content |
|---|---|
| `src/main.rs` | the interface (load, speak one sentence as PCM, stop, release) and the measurements |
| `src/piper.rs` | `libpiper`, C API |
| `src/supertonic.rs` | the official `sherpa-onnx` crate, feature `shared` |
| `espeak-voice-copy.cmake` | the fix for the memory leak of eSpeak NG inside `libpiper`; a change of GPL code, GPL-3.0-or-later |
| `src/memory.rs`, `src/leak.rs` | memory of the process; the leak test |
| `src/wav.rs` | WAV file and the checks a machine can make |
| `texts/` | the sentences of listening round 2 with the numbers written out; the English ones are written for this spike |
| `expected/` | sound symbols of `piper-tts` 1.9.3 (Python) for the same texts, made with `scripts/expected_ids.py` |

## Pinned downloads

The scripts compare the SHA-256 of every file before use. The voices are in [models.txt](models.txt): address with the publisher's revision, size, SHA-256 (386.0 MB together).

| What | Address | Revision, SHA-256 |
|---|---|---|
| `libpiper` 1.9.3 source | `https://github.com/OHF-Voice/piper1-gpl/archive/1b1c60ceee4f1c861f1159aaae03d05050c2999c.tar.gz` | tag `v1.9.3`; `b682a42cfe39648c572d0d0d2532e2f969b1aff508f2919734b4f2f7880d130c` |
| `sherpa-onnx` 2.0.4 + ONNX Runtime 1.28.2, Windows x64 | `https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.4/sherpa-onnx-v2.0.4-win-x64-shared-MT-Release-lib.tar.bz2` | `895a0160132486804490370626028fc97eac9c2fa3fcf6284b838ebbe4d15050` |
| the same, Windows ARM64 | `…/v2.0.4/sherpa-onnx-v2.0.4-win-arm64-shared-MT-Release-lib.tar.bz2` | `e8da283ed187faa322fe2037822e1cb91f37a78d83e31adb1d1961b8ab52a528` |
| the same, macOS ARM64 | `…/v2.0.4/sherpa-onnx-v2.0.4-osx-arm64-shared-lib.tar.bz2` | `9a4eed2cc5315d1de1edd5bba8c826605f1c2e319410c50c900f1b5df172751c` |
| ONNX Runtime 1.28.2 headers and licence texts (the Linux package is the smallest; its library is not used) | `https://github.com/microsoft/onnxruntime/releases/download/v1.28.2/onnxruntime-linux-x64-1.28.2.tgz` | `d7209b8751b27b862b0c76332c2e20e203396edb5dab700ecf4bb485cf147415` |

Fetched with git by the build of `libpiper`, pinned by full commit (git checks the content against it; no SHA-256):

| What | Commit |
|---|---|
| `https://github.com/espeak-ng/espeak-ng.git` | `212928b394a96e8fd2096616bfd54e17845c48f6` |
| `https://github.com/tsukumijima/open_jtalk.git` | `4a1ef70897689d2ee6b8f9be35454a3a4b15b289` |

Rust crates: `Cargo.lock`. Nothing fetched is committed; `target/` is ignored.
