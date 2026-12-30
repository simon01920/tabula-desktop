# Read aloud: research and design

Status: **proposal**, revised after the spec review and a first listening-test run (2026-12-30; nobody has listened yet). Web sources accessed **2026-12-30**; numbers in [brackets] point to the source list at the end.
Labels: **VERIFIED** = read in a primary or named source. **MEASURED** = test process on one PC, not the app. **ESTIMATE** = our judgement. **UNVERIFIED** = could not confirm.
Labels: **VERIFIED** = read in a primary or named source. **ESTIMATE** = our judgement. **UNVERIFIED** = could not confirm.

Owner decision: free, unlimited read-aloud of a note or selection on every plan, natural voices only, otherwise not at all.

## 1. Answer in short

- **Run a neural voice inside the app.** Free, unlimited, offline, text never leaves the device. Voices are downloaded once.
- **The engine depends on which voice the owner picks by ear.** Supertonic works with `sherpa-onnx` as is. Piper voices also need a text-to-sound step (phonemizer) that `sherpa-onnx` no longer contains (§5).
- **"Use the natural voices of Windows" cannot be done officially**: apps do not get them, and there are none for Slovak or Czech [3][4]. Read aloud uses local neural voices instead.
- **Slovak and Czech do have modern local voices**: Piper `lili` and `jirka` (63 MB each), and Supertonic 3 (both languages in one 145 MB model). **Nobody has listened yet.** The listening test (§7) decides.
- **Same design on Windows and macOS.**

## 2. How the "Read Aloud" extension really does it

MIT-licensed, version 2.25.0 [1][2]. It collects voices from many places; "free and unlimited" means either the browser vendor pays or your own computer does the work.

| Voice group | Where speech is made | Text goes to | Cost / key | Label |
|---|---|---|---|---|
| Browser voices (Web Speech API), offline ones | Your device | Nobody | Free | VERIFIED [2] |
| Edge's "Online (Natural)" voices (when run in Edge) | Microsoft cloud | Microsoft | Free to the user | VERIFIED they appear in Edge [3] |
| Chrome's "Google …" network voices | Google cloud | Google | Free to the user; we believe no Slovak or Czech | UNVERIFIED |
| "Google Translate" voices | Google | Google, through an undocumented web endpoint | Free, no key | VERIFIED [2] |
| "ReadAloud" premium voices | The author's service (`support.readaloud.app`) | That service | Sign-in and paid balance (a "generic" voice is free) | VERIFIED [2] |
| Google WaveNet, Amazon Polly, IBM, Azure, OpenAI | Those clouds | Those companies | User's own key (WaveNet also has a free list through a proxy, limits UNVERIFIED) | VERIFIED [2] |
| **Piper, Supertonic, Pocket TTS, NghiTTS** ("experimental") | Your device, in a web page from `*.ttstool.com` | Nobody for synthesis (ESTIMATE; the page itself and the models are downloaded) | Free | VERIFIED pages are embedded [2]; runtime (WebAssembly / ONNX Runtime Web) and model host UNVERIFIED |

Piper voice files are about 20–137 MB each [9]; upstream Piper voices come from Hugging Face. So yes, we can do what Read Aloud does with Piper and Supertonic, natively and faster than in a browser.

## 3. Options on each platform

### 3.1 The web view's own speech

| | Windows (WebView2) | macOS (WKWebView) |
|---|---|---|
| Natural voices | **No.** Microsoft removed Edge's online voices from WebView2 because of cost, with no plan to restore them (statement from Aug 2022; VERIFIED [3], current runtime not re-tested) | Downloaded Enhanced/Premium voices are reported missing from Safari's list (developer reports, UNVERIFIED officially [5]) |
| Offline | Only old system voices | Only basic built-in voices |
| Verdict | Unusable | Unusable |

### 3.2 Native system speech (from Rust)

| Route | Finding | Label |
|---|---|---|
| Windows WinRT / classic SAPI | Only installed, Microsoft-signed voices [6]. Slovak: one old voice (Filip). Czech: one (Jakub). No Ukrainian or Serbian listed [4] | VERIFIED |
| Windows 11 Narrator natural voices | No official third-party access found. Microsoft's list has no Slovak, Czech, Polish, Hungarian, Romanian, Ukrainian or Serbian [4] | VERIFIED list; "no API" is UNVERIFIED as an absence |
| Microsoft "embedded speech" (official on-device) | Application-only "limited access", Azure SDK, licence key [7] | VERIFIED |
| NaturalVoiceSAPIAdapter (**unofficial**) | MIT code; uses keys extracted from Windows system files; its author says it can stop working any time; admin install [8] | VERIFIED. **Do not ship** |
| macOS `AVSpeechSynthesizer` | Good Enhanced/Premium voices, user must download them in System Settings; Slovak (Laura) and Czech (Zuzana) exist, but whether natural tiers exist for them is UNVERIFIED | quality ESTIMATE |
| macOS voice licence | Apple limits System Voices to "personal, non-commercial" use and bars recording or publishing them [10] (wording from a search excerpt of the licence). Live reading in an app is probably fine (ESTIMATE); audio export would not be | UNVERIFIED |

### 3.3 Local neural speech

| Model | Code / model licence | Slovak / Czech | Other app languages | Size | Verdict |
|---|---|---|---|---|---|
| **Piper** [11][12] | Engine GPL-3.0; **each voice has its own licence** | Yes / Yes | see §3.4 | ~63 MB per voice | Needs a phonemizer (§5) |
| **Supertonic 3** [13][14][15] | Sample code MIT; model OpenRAIL-M (use restrictions) | Yes / Yes | en, pl, hu, ro, de, fr, uk, ja. **No** Serbian, Chinese | ~400 MB full, ~145 MB int8 (all 31 languages) | Works in the current engine. Code repo archived 2026-09-09, no more support |
| Kokoro-82M [16] | Apache-2.0 | **No / No** | en, ja, zh, fr | small | Not useful for us |
| Meta MMS [17] | **CC BY-NC 4.0** | Yes / Yes | many | n/a | **Excluded** (non-commercial) |
| XTTS (Coqui) | Non-commercial model licence, company closed | — | — | large | Excluded (UNVERIFIED today, from prior knowledge) |
| Matcha, MeloTTS, Pocket, Kitten [18] | mostly permissive | No known voice (UNVERIFIED) | mostly en/zh | — | Not useful |

Newer large models (Qwen3-TTS, VoxCPM2 and similar) were not checked in depth; we assume they are too heavy for a school laptop (ESTIMATE).

**Runtime**

Measurements: Node test process; Piper on `sherpa-onnx` 1.13.8 (sk/cs not faithful, see §7), Supertonic on 2.0.4.

| Item | Fact | Label |
|---|---|---|
| `sherpa-onnx` Rust crate | 2.0.4 (2026-12-09), Apache-2.0; runs Supertonic, Kokoro, Matcha and VITS models [18][19]. **Since 2.0.0 it no longer contains eSpeak NG or piper-phonemize**: the old data-folder option is ignored and the caller must supply phonemes or tokens (or a word list) [35] | VERIFIED |
| Platforms | Ready static libraries for Windows x64 **and ARM64**, macOS Apple silicon [20] | VERIFIED |
| Inside it | ONNX Runtime (MIT). **No GPL part** since 2.0.0 [35] | VERIFIED |
| Piper voices on 2.0.4 | All three test voices failed to speak | MEASURED |
| Added app size | About 20–40 MB | ESTIMATE |
| Streaming | Callback delivers audio chunks and progress, and can stop generation [22]. We use no word timestamps | VERIFIED callback |
| Speed (seconds of work per second of speech, 2 threads, Ryzen 7 3700X) | Piper: lili 0.09, jirka 0.10, **cori-high 0.76**. Supertonic int8: 0.40–0.58. A modest laptop will be slower; cori-high may not keep up (then test `en_GB-cori-medium`) | MEASURED; laptop ESTIMATE |
| Model load | lili 1.8 s, jirka 4.0 s, cori 5.0 s, Supertonic 1.8 s | MEASURED, single runs |
| Peak memory of the test process | lili 421 MB, jirka 509 MB, cori 405 MB, Supertonic 609 MB (3 languages). The app budget is 250 MB **idle**, so the engine loads only while reading and is released afterwards | MEASURED |
| Numbers, dates, abbreviations | Piper relies on eSpeak NG: expect mistakes with Slovak ordinals, dates, abbreviations. Supertonic claims to handle them without preprocessing [14] | ESTIMATE; test in §7 |
| Formulas, code | Neither reads them usefully. Skip them and say "formula" | ESTIMATE |
| Mixed language | One voice = one language. English words in a Slovak note will sound Slovak | ESTIMATE |

### 3.4 Piper voice per language (licence matters)

Piper's own commercial-use list [12] only includes voices whose whole training chain allows it. **Many voices were retrained in late 2026; older files with the same name do not qualify.** Always take the current file and ship its `MODEL_CARD`.

| Language | Voice | Data licence | Size | Ship? |
|---|---|---|---|---|
| Slovak | `sk_SK-lili-medium` | CC0 (base voice CC BY 4.0) [24] | 63 MB | Yes |
| Czech | `cs_CZ-jirka-medium` | CC0 (same base) [25] | 63 MB | Yes |
| Czech (second) | `cs_CZ-kasandra-medium` | CC BY 4.0, base undocumented | 64 MB | No until clarified |
| English | `en_GB-cori-high` | Public domain [26] | 114 MB | Yes |
| Polish | `pl_PL-gosia-medium` | CC0 | 63 MB | Yes |
| Hungarian | `hu_HU-anna-medium` | CC0 | 63 MB | Yes |
| Romanian | `ro_RO-mihai-medium` | CC0 | 63 MB | Yes |
| German | `de_DE-thorsten-medium` | CC0 | 63 MB | Yes (not `-high`) |
| French | `fr_FR-siwis-medium` | CC BY 4.0 | 63 MB | Yes, credit |
| Ukrainian | `uk_UA-ukrainian_tts-medium` | CC0 | 77 MB | Yes |
| Japanese | `ja_JP-kokoro-medium` | Public domain | 63 MB | Only after a test (official Piper library + OpenJTalk dictionary [37]; UNVERIFIED) |
| Chinese | `zh_CN-chaowen-medium` | CC0 | 63 MB | Only after a test (official Piper library [37]; UNVERIFIED) |
| Serbian (both scripts) | only `serbski_institut` | **CC BY-NC-SA**, and the data looks like Lower Sorbian, not Serbian [27] | — | **No. Hide the feature** |

The base-voice credit (Hi-Fi TTS, CC BY 4.0) is required for most of these [12]. Put all credits on the "Licences" screen.

**How voice licences fit AGPL-3.0:** voices are data we offer next to the app, not part of its source. CC0 / public domain: no conditions. CC BY: show credit. Apache-2.0: keep the notice. OpenRAIL-M (Supertonic): we must pass on its use restrictions (no harmful use; machine-made content must be disclosed when published), include the licence, and put that in our terms [15]. That is an extra restriction on the model, not on our code. The licence also asks for reasonable efforts to use the latest model version (awkward with a pinned file) and for modified files to be marked; the converted int8 package carries only an MIT file, so we must add the original OpenRAIL-M text [15] (ESTIMATE, not legal advice; ask a professional).

### 3.5 Cloud routes (comparison only)

| Route | How / limits | Slovak | Risks |
|---|---|---|---|
| `edge-tts` style (**unofficial**, calls Edge's service) | Free, no key; fake Edge client | Yes | Broke in Oct 2026 when Microsoft changed a required token; fixes followed [28]. Microsoft's terms forbid circumventing access restrictions [29]. Text goes to Microsoft; needs internet; can vanish any day. Account age: age of majority or parent's consent [29] |
| Azure Speech (official) | Free tier 0.5 M characters/month **per resource, shared by all our users** [30]; then about $15 per 1 M (third-party figure [31]) | Viktoria, Lukas [32] | Key must stay on our server; cost grows with use; EU region and age terms not checked |
| Google Cloud TTS | Free 1 M (Chirp 3 HD) / 4 M (WaveNet) per month per project; then $30 / $4 per 1 M; billing required [33] | not confirmed | Same |

One 10,000-character note per student means the Azure free tier covers 50 readings a month for everyone together. Cloud is not "free and unlimited".

## 4. Quality evidence

| Listen (browser, no install) | Note |
|---|---|
| Slovak Piper: <https://huggingface.co/rhasspy/piper-voices/resolve/main/sk/sk_SK/lili/medium/samples/speaker_0.mp3> | file exists (VERIFIED) |
| Czech Piper: <https://huggingface.co/rhasspy/piper-voices/resolve/main/cs/cs_CZ/jirka/medium/samples/speaker_0.mp3> | same layout assumed |
| All Piper voices: <https://rhasspy.github.io/piper-samples/> | may predate the retraining |
| Supertonic 3 demo: <https://huggingface.co/spaces/Supertone/supertonic-3> | page exists; Slovak/Czech choice UNVERIFIED |

**We found no listening test or naturalness score for any Slovak or Czech local voice.** Supertonic publishes only a Czech character error rate (3.02; intelligibility, not naturalness), nothing for Slovak (UNVERIFIED [34]). Our guess (ESTIMATE): Supertonic sounds more natural; Piper `medium` is clearly better than the old Windows voice but recognisably synthetic. Edge-quality speech should not be promised.

## 5. Recommended design

### Windows (x64, ARM64) and macOS (Apple silicon): one design

| Part | Choice |
|---|---|
| Crate | `tabula-speech` (AGPL-3.0; the only place a GPL part may live, never `tabula-core`) |
| Engine | Decided by the voice choice, below |
| Voice | One per language, chosen by ear |
| Flow | Split note into sentences (`Intl.Segmenter`) → synthesise one ahead in Rust → play in the interface (Web Audio), loudness evened out |
| Highlight | Current **sentence** |
| Controls | Read note / selection, pause, stop, previous/next sentence, speed 0.75–1.5×; keyboard shortcuts |
| Text prep | Skip code; replace formulas and links with a short spoken word; abbreviation list only if the test shows the need |
| Language | From the note's language setting, else the interface language; user can change it |
| Memory | Load on first "Read aloud", release when reading stops or ends. If memory does not come back, run the engine in a helper process |
| Privacy | Note text never leaves the device. Only the voice download uses the network |

### Engine, case (a): Supertonic chosen

`sherpa-onnx` 2.x as it is. No phonemizer, no GPL part, one 145 MB download for 10 of our 12 languages (not Serbian, not Chinese). Effort **M**.

### Engine, case (b): Piper chosen

A text-to-sound step is required.

| Option | Licence | Effort | Assessment |
|---|---|---|---|
| **Official Piper library `libpiper`** (C API, inside `tabula-speech`) [36][37][38] | GPL-3.0-or-later (with eSpeak NG); combining with AGPL-3.0 is allowed (ESTIMATE) | M | **Recommended.** Made for these voices: handles the merged vowel pairs (fixed in 1.9.0), loads the original voice files, streams. Its build downloads ONNX Runtime for Windows x64 only; ARM64 needs our own `ONNXRUNTIME_DIR` (UNVERIFIED that it builds). Target PCs need the Visual C++ runtime |
| eSpeak NG as a separate library [21], our own phoneme mapping and model run | GPL-3.0-or-later | M, plus upkeep | We would copy what `libpiper` already does; pronunciation may drift. Feeding `sherpa-onnx` instead failed: it rejects the voices' two-letter symbols (MEASURED on the token file) |
| Stay on `sherpa-onnx` 1.13.8 | Apache-2.0 + GPL data | S | **No.** Splits the merged vowel pairs of lili and jirka (MEASURED) and is a dead line |
| Pre-made phonemes or word lists | — | L | **No.** Notes are free text; no ready Slovak or Czech list was found |
| Pure-Rust eSpeak port (`espeak-ng` crate) [39] | GPL-3.0-or-later | M | No: same licence, third-party, pronunciation parity unproven |
| Official Python package `piper-tts` inside the app [40] | GPL-3.0-or-later | L | No: ships a Python runtime; no Windows ARM64 package. Fine for the listening test |

Mixed result (Supertonic for Slovak/Czech, Piper for Chinese or others) means two engines with two copies of ONNX Runtime: avoid unless the test forces it.

**The spike must prove:** (1) the chosen engine builds and speaks on Windows x64, **ARM64** and macOS; (2) case (b): same phoneme IDs as `piper-tts` for the Slovak, Czech and English test sentences; (3) speed on a modest laptop; (4) memory returns after release; (5) the build uses pinned, hashed libraries (`sherpa-onnx` downloads its own without a checksum we could find; fetch once and build from a local folder) and the C runtime setting links cleanly on Windows; (6) 10-minute check that WebView2 still lacks natural voices.

### Voice files and manifest

The app carries one manifest; each entry: voice id, language, every file with size and SHA-256, licence, source address and revision, conversion script (if converted), minimum engine version. Nothing loads unless all hashes match.

| Case | Files hosted | Fallback host |
|---|---|---|
| (a) | The converted Supertonic set (§7 row 4) plus the OpenRAIL-M text | The pinned revision of the same conversion |
| (b) `libpiper` | The original `.onnx`, `.onnx.json`, `MODEL_CARD`; no conversion | Hugging Face, pinned revision (same hashes) |

eSpeak NG data (about 18 MB unpacked, MEASURED) ships with the app in case (b); Japanese or Chinese dictionaries are downloaded with that voice. Hashes of the test files are in `.work/listening-test/RESULTS.md`; re-check them when the manifest is made.

### Behaviour

- **First run:** "Read aloud" → "Download the voice (size, once)? Works offline afterwards." Progress, cancel, resume, hash check, then reading.
- **Hosting:** our own GitHub Release assets, each with its licence. **Storage:** app local data, `voices/<id>/`; not synced or backed up. Settings lists voices with size and **Remove**; uninstall removes them.
- **Updates:** only with an app update (new manifest entry); the old version is deleted after the new one verifies.
- **Commands and events:** `voices`, `download`, `cancel`, `remove`, `speak(sentences)`, `stop`; events for progress, audio per sentence, end, error. A new `speak` or `stop` cancels the running one.
- **Interruptions:** note edited → finish the sentence, continue from the updated text or stop if the passage is gone; note closed → stop; audio device lost or computer sleeps → pause.
- **Errors, in plain words:** no connection; disk full; file damaged (delete, download again); voice could not start (the note is unaffected).
- **No good voice:** the app holds a list of languages with an accepted voice; others show no button (Serbian; Japanese and Chinese until tested). Never a system voice.
- **Accessibility:** a convenience, **not** a screen reader. Labelled, keyboard-usable controls, never starts by itself, Esc stops, reduced motion respected, does not talk over an active screen reader by default.
- **Acceptance** (link into RELEASE_TEST_MATRIX §6.1): per shipped language, one verified download, then offline reading with sentence marking; wrong hash refused; no button without a voice; no note text on the network; memory reported while reading and after release.

**Effort: M**, plus S per extra language. **Milestone: M2.** **Dependencies:** (a) `sherpa-onnx` (Apache-2.0), ONNX Runtime (MIT); (b) `libpiper` and eSpeak NG (GPL-3.0-or-later), ONNX Runtime. A GPL part would block a Mac App Store release (ESTIMATE); direct download is fine.

## 6. Strongest alternative, and when to switch

| Alternative | Switch if |
|---|---|
| **Supertonic 3 int8** (one 145 MB model; no Serbian or Chinese) | Owner clearly prefers it for Slovak or Czech, or finds it as good: it needs no phonemizer and no GPL part. Accept OpenRAIL-M and an unsupported project |
| macOS system Enhanced voices | Local voices fail on Mac and a natural Slovak/Czech system voice is confirmed |
| Paid cloud voice (Azure) | **All** local voices fail the test. Then it is not free/unlimited: owner must decide on a cap, or drop the feature |

## 7. Listening test for the owner

Round 0 (5 minutes): the browser links in §4. If something already sounds unacceptable, note it.

Round 1 (done, unheard): the files below were downloaded and 51 WAV files made (`.work/listening-test/out/index.html`). Supertonic ran on 2.0.4. Piper ran on 1.13.8, which **does not render lili and jirka as trained**; faithful samples from the official `piper-tts` 1.9.3 are being re-rendered. **Judge Piper only on those.** Loudness is not yet evened out, which can bias the comparison.

| # | File (plus its `.onnx.json`) | Source | Size | Licence |
|---|---|---|---|---|
| 1 | `sk_SK-lili-medium.onnx` | <https://huggingface.co/rhasspy/piper-voices/resolve/main/sk/sk_SK/lili/medium/sk_SK-lili-medium.onnx> | 63.2 MB | CC0 + base credit |
| 2 | `cs_CZ-jirka-medium.onnx` | <https://huggingface.co/rhasspy/piper-voices/resolve/main/cs/cs_CZ/jirka/medium/cs_CZ-jirka-medium.onnx> | 63.2 MB | CC0 + base credit |
| 3 | `en_GB-cori-high.onnx` | <https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_GB/cori/high/en_GB-cori-high.onnx> | 114.2 MB | Public domain |
| 4 | Supertonic 3 int8 (all files) | <https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11> (conversion by the sherpa-onnx maintainer's account) | 145.3 MB | OpenRAIL-M |

Total about 386 MB. Each language: Piper vs Supertonic (female and male preset).

| Test | Slovak | Czech | English |
|---|---|---|---|
| Plain | Fotosyntéza je dej, pri ktorom rastliny premieňajú svetlo na energiu. | Fotosyntéza je děj, při kterém rostliny přeměňují světlo na energii. | Photosynthesis is how plants turn light into energy. |
| Numbers, date | Písomka bude 15. 3. 2027 o 8:45 v učebni č. 214. | Písemka bude 15. 3. 2027 v 8:45 v učebně č. 214. | The test is on 15 March 2027 at 8:45 in room 214. |
| Abbreviations | Napr. v 19. storočí, t. j. pred cca 150 rokmi. | Např. v 19. století, tj. před cca 150 lety. | E.g. in the 19th century, approx. 150 years ago. |
| Mixed language | Na anglickom sme preberali present perfect a slovo "through". | Na angličtině jsme brali present perfect a slovo "through". | The Slovak word "čučoriedka" means blueberry. |
| Formula | Platí a² + b² = c², kde c je prepona. | Platí a² + b² = c², kde c je přepona. | We know that a² + b² = c². |
| Long | A 150-word made-up history paragraph per language | same | same |

Score 1–5: natural, correct pronunciation, would I listen to a whole page. **Pass = at least 4, 4 and "yes".** Ideally ask one or two students too.

## 8. Choices left for the owner

| Choice | Recommended | Alternative | If deferred | Decide by |
|---|---|---|---|---|
| Voice family (this also picks the engine) | Decide by ear (§7); if equal, Supertonic (simpler, no GPL) if its terms are acceptable | Piper with `libpiper` | Spike cannot finish | Before the M2 speech spike |
| Accept OpenRAIL-M terms (only if Supertonic wins) | Yes, with a terms paragraph | Stay with Piper | Nothing until the test | Right after the test |
| Ship if Slovak or Czech fails | Ship other languages, hide that one | Hold the whole feature | Launch plan unclear | After the test |
| Unofficial Microsoft routes | **No** | Accept breakage and terms risk | None | Now |
| Voice hosting | Own GitHub Release assets | Download from Hugging Face directly | Versions may change under us | Before first release |

Follow-ups, not done here: `ADR-0004` and `PLAN.md` wording once the engine is chosen.

## Sources (all accessed 2026-12-30)

1. <https://github.com/ken107/read-aloud> (and `manifest.json` on `master`, version 2.25.0)
2. Same repository: `js/tts-engines.js`, `js/defaults.js`, `js/player.js`, `js/google-translate.js`
3. <https://github.com/MicrosoftEdge/WebView2Feedback/issues/2660> (Aug 2022, closed)
4. <https://support.microsoft.com/en-us/windows/appendix-a-supported-languages-and-voices-4486e345-7730-53da-fcfe-55cc64300f01>
5. <https://github.com/mbenfowler/bird-alert/issues/150> (Oct 2026)
6. <https://learn.microsoft.com/en-us/uwp/api/windows.media.speechsynthesis.speechsynthesizer.allvoices> (2025-11-21)
7. <https://learn.microsoft.com/en-us/azure/ai-services/speech-service/embedded-speech> (2026-12-16)
8. <https://github.com/gexgd0419/NaturalVoiceSAPIAdapter>
9. <https://huggingface.co/rhasspy/piper-voices/raw/main/voices.json>
10. <https://www.apple.com/legal/sla/docs/macOSTahoe.pdf>
11. <https://github.com/OHF-Voice/piper1-gpl/releases> (1.9.3, 28 December)
12. <https://github.com/OHF-Voice/piper1-gpl/blob/main/docs/COMMERCIAL_USE.md>
13. <https://huggingface.co/Supertone/supertonic-3> (modified 2026-05-18)
14. <https://github.com/supertone-oss-archive/supertonic> (archived 2026-09-09)
15. <https://huggingface.co/Supertone/supertonic-3/blob/main/LICENSE>
16. <https://huggingface.co/hexgrad/Kokoro-82M/raw/main/VOICES.md>
17. <https://github.com/facebookresearch/fairseq/blob/main/examples/mms/README.md>
18. <https://k2-fsa.github.io/sherpa/onnx/tts/index.html>
19. <https://crates.io/crates/sherpa-onnx>
20. <https://docs.rs/crate/sherpa-onnx-sys/latest/source/build.rs>
21. <https://github.com/espeak-ng/espeak-ng>
22. <https://docs.rs/sherpa-onnx/latest/sherpa_onnx/struct.OfflineTts.html>
23. No longer used (speed figures replaced by our measurements)
24. <https://huggingface.co/rhasspy/piper-voices/raw/main/sk/sk_SK/lili/medium/MODEL_CARD>
25. <https://huggingface.co/rhasspy/piper-voices/raw/main/cs/cs_CZ/jirka/medium/MODEL_CARD>
26. <https://huggingface.co/rhasspy/piper-voices/raw/main/en/en_GB/cori/high/MODEL_CARD>
27. <https://huggingface.co/rhasspy/piper-voices/raw/main/sr/sr_RS/serbski_institut/medium/MODEL_CARD>
28. <https://github.com/rany2/edge-tts/pull/492> and related issues (Oct 2026)
29. <https://www.microsoft.com/en-us/servicesagreement>
30. <https://azure.microsoft.com/en-us/pricing/details/speech/>
31. <https://texttolab.com/blog/azure-text-to-speech-pricing>
32. <https://learn.microsoft.com/en-us/azure/ai-services/speech-service/language-support?tabs=tts>
33. <https://cloud.google.com/text-to-speech/pricing>
34. Vendor benchmark as reported by web search (Minimax-MLS-test); not checked at source
35. <https://github.com/k2-fsa/sherpa-onnx/pull/4055> (in 2.0.0, October 2026)
36. <https://github.com/OHF-Voice/piper1-gpl/blob/main/libpiper/README.md>
37. <https://github.com/OHF-Voice/piper1-gpl/blob/main/CHANGELOG.md>
38. <https://github.com/OHF-Voice/piper1-gpl/blob/main/libpiper/CMakeLists.txt> and `libpiper/src/piper.cpp`
39. <https://crates.io/crates/espeak-ng>
40. <https://pypi.org/project/piper-tts/> (1.9.3, 2026-12-28)
