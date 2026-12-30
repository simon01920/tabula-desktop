# Read aloud: research and design

Status: **specification after the owner's two listening tests** (2026-12-30, [DECISIONS](../DECISIONS.md)). Nothing is implemented. Web sources accessed **2026-12-30**; numbers in [brackets] point to the source list at the end.
Labels: **VERIFIED** = read in a primary or named source. **MEASURED** = test process on one PC, not the app. **ESTIMATE** = our judgement. **UNVERIFIED** = could not confirm. **PROPOSED** = our recommendation, not yet fixed by the owner.

Owner decisions: free, unlimited read-aloud of a note or selection on every plan; natural voices only, otherwise not at all; both engines stay; numbers are written out in words before **any** voice speaks; voices are language packs downloaded before first use.

## 1. Answer in short

- **Neural voices run inside the app.** Free, unlimited, offline after one download. The text never leaves the computer.
- **Slovak, Czech and English ship in M2**, each with a male and a female voice (§3.4). Two engines: Piper (`libpiper`) and Supertonic (`sherpa-onnx`).
- **Before a voice speaks, the app writes numbers, dates, units and abbreviations as words** (§9). The note itself is never changed. This is what made the Supertonic voices acceptable for Slovak and Czech, and it helps Piper with ordinal numbers.
- **One language pack per language**, 208.5 MB (Slovak, Czech) or 259.5 MB (English) for the first one, much less for the next, because the Supertonic model is shared (§5.3). The installer holds no voice.
- **The expansion follows rules and will sometimes choose a wrong ending.** §9.6 lists what M2 ships and what it does not.
- **Same design on Windows and macOS.** Windows ARM64 for `libpiper` is unverified; there is a fallback (§5.2).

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

§3.1, §3.2 and §3.5 are the research record: why these routes were not taken.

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

### 3.3 Local neural speech: the two engines

| | Piper | Supertonic 3 (int8) |
|---|---|---|
| Runs on | `libpiper` 1.9.x, C API [36][37][38] | `sherpa-onnx` Rust crate 2.0.4 [18][19] |
| Engine licence | **GPL-3.0-or-later** (with eSpeak NG inside) | Apache-2.0; ONNX Runtime MIT; no GPL part since 2.0.0 [35] |
| Text to sounds | eSpeak NG [21] inside `libpiper` | inside the model |
| Model | one file per voice [11] | one 145.3 MB set for 31 languages, with several voices in it [13] |
| Project state | maintained (1.9.3, December 2026) [11] | sample repository archived 2026-09-09, no more support [14] |
| Windows x64 | **not yet built by us**; its build supports it (VERIFIED [38]) | MEASURED, works |
| Windows ARM64 | **UNVERIFIED**. The build downloads the x64 ONNX Runtime only; we must pass our own through `ONNXRUNTIME_DIR` [38] | ready static library exists (VERIFIED [20]); not run |
| macOS ARM64 | UNVERIFIED | ready static library exists (VERIFIED [20]); not run |

**Why not one runtime for both.** `sherpa-onnx` 2.x no longer contains the step that turns text into sounds, so Piper voices do not speak on it [35] (MEASURED: all three test voices failed). The old 1.13.8 line splits the merged vowels of lili and jirka (MEASURED) and is a dead end.

**Measurements** (2 threads, Ryzen 7 3700X, single runs). "Work" = seconds of computing per second of speech; below 1 keeps up.

| Voice | Work | Load | Peak memory of the test process | Measured on |
|---|---|---|---|---|
| lili | 0.09–0.13 | 1.4 s | 466 MB | `piper-tts` 1.9.3, WSL |
| jirka | 0.08–0.13 | 1.3 s | 553 MB | `piper-tts` 1.9.3, WSL |
| cori-high | 0.53–0.62 | 2.1 s | 534 MB | `piper-tts` 1.9.3, WSL |
| Supertonic F1, M1 | single sentences **0.34–0.71, one at 1.28**; long passage 0.40–0.58 | 1.8 s | 609 MB (one process, three languages, both voices) | `sherpa-onnx` 2.0.4, Windows |

The app works sentence by sentence, so the single-sentence figures count. The 1.28 (slower than real time) was one Slovak sentence with the female voice; the male voice needed 0.51 for it. It may have been a disturbance: every figure is a single run and must be repeated. The two engines were measured on different systems, so compare with care. A modest laptop is slower (ESTIMATE): **Supertonic and cori-high may not keep up there**; lili and jirka have a wide margin. The app budget is 250 MB **idle**, so an engine is loaded only while reading.

### 3.4 Voices

**The line-up.** Every voice below was heard and accepted by the owner on 2026-12-30.

| Language | Voice | Engine | Gender | Size | Sample rate | Data licence (Piper) or model licence (Supertonic) | Role |
|---|---|---|---|---|---|---|---|
| Slovak | `sk_SK-lili-medium` | Piper | female | 63.2 MB | 22.05 kHz | data CC0 [24], base voice CC BY 4.0 | **Default (PROPOSED)** |
| Slovak | Supertonic F1 | Supertonic | female | shared 145.3 MB | 44.1 kHz | OpenRAIL-M [15] | choice |
| Slovak | Supertonic M1 | Supertonic | **male** | same files | 44.1 kHz | OpenRAIL-M | choice |
| Czech | `cs_CZ-jirka-medium` | Piper | male | 63.2 MB | 22.05 kHz | data CC0 [25], base voice CC BY 4.0 | **Default (PROPOSED)** |
| Czech | Supertonic F1 | Supertonic | **female** | shared 145.3 MB | 44.1 kHz | OpenRAIL-M | choice |
| Czech | Supertonic M1 | Supertonic | male | same files | 44.1 kHz | OpenRAIL-M | choice |
| English | `en_GB-cori-high` | Piper | female | 114.2 MB | 22.05 kHz | public domain [26] | choice |
| English | Supertonic F1 | Supertonic | female | shared 145.3 MB | 44.1 kHz | OpenRAIL-M | **Default (PROPOSED)** |
| English | Supertonic M1 | Supertonic | male | same files | 44.1 kHz | OpenRAIL-M | choice |

**Why these defaults.** Slovak and Czech: the Piper voice needs only a fraction of the computing (0.08–0.13 against 0.34–0.71), uses less memory, and was accepted without conditions. English: Supertonic F1 and cori-high needed about the same computing in our runs, and Supertonic stays the same on a target without Piper. The interface shows friendly names ("Lili", "Female 2"), not file names. Only the presets F1 and M1 were heard; the model's other voices are not offered.

**Licences and what we must do** (not legal advice; a professional should confirm before launch):

| Part | Condition | What we do |
|---|---|---|
| `libpiper`, eSpeak NG (GPL-3.0-or-later) | the combined program must be offered with source; may be sold. Combining with AGPL-3.0 is expressly allowed (VERIFIED: section 13 of both licences) | keep it in `tabula-speech` only; public source; licence texts in "Licences". It would block a Mac App Store release (ESTIMATE); direct download is fine |
| Piper voices, all | **Piper's project states that it grants no licence of its own over the voice models** and leaves the status of a trained model open [12]. What we know is the licence of the recordings | state the data licence, never "model licence"; put this question to the professional |
| lili, jirka | data CC0; the base voice needs a credit (Hi-Fi TTS, CC BY 4.0) [12] | credit on the "Licences" screen, `MODEL_CARD` in the pack |
| cori | public domain | `MODEL_CARD` in the pack |
| Supertonic model (OpenRAIL-M; **licence text read**; its model card does not describe the training data or the people behind the voices) | commercial use is granted. We must: give every recipient the licence; mark modified files as changed; **put its use restrictions into an agreement that binds our users**; make reasonable efforts to use the latest version. The licensor reserves the right to restrict use that breaks the licence | original licence text in the pack (the converted package carries only an MIT file); a note that the int8 files are a conversion; separate **voice model terms** (§8) shown with the pack and accepted before the first download |
| …its use restrictions | among others: nothing unlawful; no harm to minors; no harassment; no impersonation; no medical advice; published machine-made content must be labelled as such | read-aloud only plays sound and has no export, which keeps us far from most of them (ESTIMATE). The voice menu says "computer voices" |

**The model's restrictions must never touch the program.** GPL-3.0 and AGPL-3.0 (section 10) forbid further restrictions on the rights they give, and `libpiper` and eSpeak NG belong to other people, so the owner cannot waive that. So the restrictions apply **only to the downloaded Supertonic model**, stand in a **separate text** shown with the voice pack, and say that they do not limit using, changing or passing on the program. They are not part of the app's terms. Who declines gets the pack without the Supertonic files (Piper voices only). With this separation the model is data offered next to the app (ESTIMATE; **for the professional review**).

**Other app languages are not in M2.** A language gets a button only when it has (1) a voice accepted by ear, (2) expansion rules, and (3) a fixture list checked by a native speaker. Until then it has no button. Candidates from the research, all unheard:

| Language | Piper voice | Data licence | Note |
|---|---|---|---|
| Polish, Hungarian, Romanian | `pl_PL-gosia-medium`, `hu_HU-anna-medium`, `ro_RO-mihai-medium` | CC0 | Supertonic also covers them |
| German | `de_DE-thorsten-medium` (not `-high`) | CC0 | also Supertonic |
| French | `fr_FR-siwis-medium` | CC BY 4.0 | also Supertonic |
| Ukrainian | `uk_UA-ukrainian_tts-medium` | CC0 | also Supertonic |
| Japanese | `ja_JP-kokoro-medium` | public domain | also Supertonic; needs a dictionary [37] |
| Chinese | `zh_CN-chaowen-medium` | CC0 | not in Supertonic |
| Serbian | none: `serbski_institut` is CC BY-NC-SA and looks like Lower Sorbian [27] | — | **stays hidden** |

Piper voices were retrained in late 2026; older files with the same name do not qualify for commercial use [12]. Always take the pinned file with its `MODEL_CARD`.

### 3.5 Cloud routes (comparison only)

| Route | How / limits | Slovak | Risks |
|---|---|---|---|
| `edge-tts` style (**unofficial**, calls Edge's service) | Free, no key; fake Edge client | Yes | Broke in Oct 2026 when Microsoft changed a required token; fixes followed [28]. Microsoft's terms forbid circumventing access restrictions [29]. Text goes to Microsoft; needs internet; can vanish any day. Account age: age of majority or parent's consent [29] |
| Azure Speech (official) | Free tier 0.5 M characters/month **per resource, shared by all our users** [30]; then about $15 per 1 M (third-party figure [31]) | Viktoria, Lukas [32] | Key must stay on our server; cost grows with use; EU region and age terms not checked |
| Google Cloud TTS | Free 1 M (Chirp 3 HD) / 4 M (WaveNet) per month per project; then $30 / $4 per 1 M; billing required [33] | not confirmed | Same |

One 10,000-character note per student means the Azure free tier covers 50 readings a month for everyone together. Cloud is not "free and unlimited".

## 4. Quality evidence

The owner's ears decided (§7). We found no published naturalness score for any Slovak or Czech local voice; Supertonic publishes only an error rate for Czech, not checked at its source [34]. One owner listening on one computer is the evidence we have: ask one or two students before release. Edge-quality speech should not be promised.

## 5. Design

### 5.1 One design for Windows (x64, ARM64) and macOS (Apple silicon)

```
block text ──> tabula-core::spoken ──> sentences in words + map ──> tabula-speech ──> sound
 (interface)    (pure rules, §9)                                    (Piper or Supertonic)
     ^                                        │
     └────── mark the current sentence <──────┘  (map: spoken text → original characters)
```

| Part | Choice |
|---|---|
| Text rules | `crates/tabula-core/src/spoken` (permissive, no input or output) |
| Sound | `crates/tabula-speech` (AGPL-3.0; the **only** place for a GPL part) |
| Flow | the interface sends the text of the blocks; the core splits it into sentences and expands them; Rust makes the sound one sentence ahead; the interface plays it (Web Audio), loudness evened out per voice |
| Sentence splitting | in the core, **not** `Intl.Segmenter`: whether the full stop in "3. kapitola" ends a sentence is the same decision as whether "3." is an ordinal. Two places would disagree |
| Marking | current **sentence** |
| Controls | read note or selection, pause, stop, previous/next sentence, speed 0.75–1.5×, voice, language; keyboard shortcuts |
| Memory | one engine and one voice loaded at a time; loaded at the first "Read aloud", released 2 minutes after reading stops (PROPOSED). If memory does not come back, run the engine in a helper process |
| Privacy | only the pack download uses the network |

### 5.2 Two engines: cost, isolation, fallback

| Cost | Size or effect |
|---|---|
| Native libraries for Supertonic | 23.7 MB unpacked on Windows x64 (`onnxruntime.dll` 17.8 MB, `sherpa-onnx-c-api.dll` 5.9 MB; MEASURED on the test package) |
| `libpiper` with eSpeak NG | not measured; a few MB of code (ESTIMATE). eSpeak data for Slovak, Czech and English is under 1 MB in the test set (MEASURED file sizes; which files `libpiper` needs is UNVERIFIED) |
| ONNX Runtime | wanted once. If the engines need different versions there are two copies, about 18 MB more, and the two must not be confused when loaded (UNVERIFIED, spike) |
| Upkeep | two builds on three targets, two sets of updates, two voice formats |

**Isolation.** Inside `tabula-speech` both engines sit behind one small interface: load a voice, make the sound of one sentence, stop (`sherpa-onnx` can stop in mid-sentence [22]), release. Each engine is a build switch (`piper`, `supertonic`). The rest of the app never sees which one is used. `sherpa-onnx`, `libpiper`, any wrapper for them and `tabula-speech` itself are banned by name from `tabula-core` and `tabula-page` ([ADR-0004](../adr/0004-shared-core-licensing-boundary.md)). The names for `tabula-core` are in `deny-core.toml` and are checked by `scripts/gates.sh` (`check licenses bans`). A list of names is never complete: the real protection is that the core has a single dependency and every new one is reviewed. P10 adds the check that the core depends on no workspace crate, before an engine is added.

**Fallback rule.** If an engine cannot be built, or fails its test, on a target, **that target is built without it and offers the other engine's voices**. Its packs then leave out the files of the missing engine, and the default moves to a voice that exists.

| Missing on a target | What stays | Consequence |
|---|---|---|
| Piper (the real risk: Windows ARM64) | Supertonic F1 and M1 in all three languages | still male and female everywhere; one 145.3 MB download for all languages; slower computing |
| Supertonic | lili, jirka, cori | Slovak without a male, Czech and English without the other gender: **breaks the owner's rule, so ask the owner first** |

**The spike must prove:** (1) both engines build and speak on Windows x64, **ARM64** and macOS, or the fallback applies; (2) `libpiper` gives the same sound symbols as `piper-tts` for the test sentences; (3) both can live in one process, with one ONNX Runtime if possible; (4) speed on a modest laptop, repeated runs, sentence by sentence: time to the first sound, and whether the next sentence is always ready in time; (5) memory returns after release; (6) the build uses pinned, hashed libraries from a local folder (`sherpa-onnx` downloads its own without a checksum we could find) and links cleanly with the Visual C++ runtime.

### 5.3 Language packs

**One pack per language, with all voices of that language from both engines.** One pack per voice would make the first download smaller, but the student would face nine entries, and the two Supertonic voices of all languages are the same files anyway. "Slovak voices" is one understandable choice.

Behind the scenes a pack is a list of **components**; a component already on the disk is not downloaded again.

| Component | Size |
|---|---|
| Supertonic 3 int8 (shared by all languages): `duration_predictor`, `text_encoder`, `vector_estimator`, `vocoder` (`.int8.onnx`), `tts.json`, `unicode_indexer.bin`, `voice.bin`, the OpenRAIL-M text and the MIT file of the conversion | 145.3 MB |
| `sk_SK-lili-medium` (`.onnx`, `.onnx.json`, `MODEL_CARD`) | 63.2 MB |
| `cs_CZ-jirka-medium` (same three files) | 63.2 MB |
| `en_GB-cori-high` (same three files) | 114.2 MB |

| Pack | As the first pack | When another pack is installed |
|---|---|---|
| Slovak | 208.5 MB | 63.2 MB |
| Czech | 208.5 MB | 63.2 MB |
| English | 259.5 MB | 114.2 MB |
| All three | 386.0 MB | — |

The component of the default voice comes first, and a voice can be used as soon as its own files are verified. So the first Slovak sentence needs 63.2 MB, not 208.5 MB.

**What the installer contains (PROPOSED): the code of both engines and the small eSpeak data; no voice.**

| | Engines in the installer (recommended) | Engines downloaded with the first pack |
|---|---|---|
| Installer | roughly 10–25 MB larger (ESTIMATE, compressed) | stays minimal |
| First use | only the pack | pack plus engine |
| Safety | program code is signed with the app and replaced only by the signed updater | native code arrives by a second route: own signing, macOS notarisation and virus-scanner trouble |

**Rules**

| Topic | Rule |
|---|---|
| Hosting (PROPOSED) | our own GitHub Release assets, free, in a release of their own (`voices-1`); fallback: Hugging Face at a pinned revision with the same bytes. No new paid service. GitHub allows files under 2 GiB, with no limit on total size or bandwidth (VERIFIED in the review [46]) |
| Manifest | compiled into the app: per component the files, sizes, SHA-256, addresses, licence, version, minimum engine. The app itself is signed, so the manifest needs no signature of its own. Test-file hashes: `.work/listening-test/RESULTS.md` (local); check again when the manifest is made |
| Before the download | "Slovak voices: 208.5 MB, once. Works offline afterwards." The size shown is what is **really** still missing. The voice model terms are shown here. Nothing starts without the button |
| Download | progress, cancel, continues where it stopped (also after a restart of the app); if the server cannot continue, the file starts again. Free disk space is checked first |
| Transport | HTTPS only, also after a redirect |
| Size cap | the download stops, and the file is deleted, as soon as one byte more arrives than the manifest states. Whatever the manifest says, the program refuses more than 200 MB per file and 400 MB per pack (PROPOSED) |
| Plain files only | a pack is a list of single files. **No archive is ever unpacked.** Local names come from the manifest, never from the server |
| Check | written to a temporary name, SHA-256 compared over the whole file (also after a resumed download), then renamed. The hash is compared **again each time a voice is loaded**. Nothing is loaded before its hash matches; a wrong file is deleted |
| Storage | app local data, `voices/<component>/<version>/`, one folder for all profiles; not synced, not in backups |
| Removal | Settings → Read aloud lists packs with their size and **Remove**. A shared component goes when no installed pack needs it. Uninstalling the app removes all packs |
| Update | only through a new manifest in an app update. The app says that a new version exists and its size; the old one keeps working if the new engine still accepts it, and is deleted after the new one verifies |
| Offline, pack present | everything works |
| Offline, pack missing | the button opens the pack card: "You need the internet once to download the voices." |
| Download fails | plain words and "Try again": no connection; disk full; file damaged. Finished components stay. Reading with an already installed voice is not affected |
| Privacy | the host sees the IP address and which files were asked for. **Text never leaves the computer** |

### 5.4 Behaviour

| Topic | Rule |
|---|---|
| Commands and events | `voices`, `packs`, `download`, `cancel`, `remove`, `speak(blocks, language, voice, start)`, `stop`; events for progress, sound with block id and source range per sentence, end, error. A new `speak` or `stop` cancels the running one |
| Marking | the event carries the **block's id** and the character range of the sentence **in the original text** of that block, taken from the map (§9.2). A sentence never crosses a block. "Dvetisíc štyri" is spoken; "2004" stays on screen inside the marked sentence |
| Pause and resume | pausing stops the sound at once and keeps the place. Resuming continues there; if the engine was released or the text of the sentence changed, it starts at the beginning of the sentence |
| Speed | passed to the engine; applies from the next sentence. The spoken words do not depend on the speed |
| Previous, next | by sentence as the core split them |
| Note edited while reading | finish the sentence, expand the changed block again, continue from the updated text, or stop if the passage is gone |
| Interruptions | note closed: stop. Sound device lost or computer sleeps: pause |
| Formula (KaTeX), inline or block | spoken as "vzorec" (Slovak, Czech) or "formula" (§9.5) |
| Code block | skipped without a word, as in [EDITOR §2.3](EDITOR.md) |
| Inline code | read as ordinary text; leaving it out would tear a hole in the sentence |
| Link | a link with words is read as its words; a bare web or e-mail address is spoken as "odkaz" / "odkaz" / "link" |
| Image, file, quiz, school and AI blocks | skipped without a word |
| Emoji and signs without a rule | skipped |
| Voice could not start | "The voice could not start. Your note is unaffected." |
| Accessibility | a convenience, **not** a screen reader. Labelled, keyboard-usable, never starts by itself, Esc stops, reduced motion respected, does not talk over an active screen reader by default |

**The hard rule: an engine never receives a digit.** `tabula-speech` accepts only the core's own type for spoken text, and only the expansion can create it. Its last step replaces every remaining number character (0–9, ², ₂, ½, ①…) by the name of the digit, or drops it if it has none. This holds for both engines and all languages.

**Acceptance:** §11.

**Dependencies:** `sherpa-onnx` (Apache-2.0), ONNX Runtime (MIT), `libpiper` and eSpeak NG (GPL-3.0-or-later). The expansion adds none.

## 6. Routes not taken, and when to look again

| Route | Why not | Look again if |
|---|---|---|
| Piper only | no Slovak male or Czech female voice with clear terms | — |
| Supertonic only | the owner keeps Piper; it is also much faster | `libpiper` fails on **every** target |
| Another Slovak male or Czech female voice | **the search has stopped** (owner). Found: *Regulus* `sk_a`, Slovak male, CC BY-SA 4.0, needs a third runtime and may be too slow [41]; *Kasandra*, Czech female, Piper, unclear rights (CC BY 4.0 on the card, a non-commercial tag at the author's own page) [42]; *Adel*, paid, may not be passed on [43] | a student test rejects the Supertonic voices |
| Training our own Piper voice | days of work per voice, little free data (1–2 hours), result uncertain | as above |
| Meta MMS, XTTS-v2, F5-TTS | non-commercial licences [17][44] | the licence changes |
| Kokoro-82M | no Slovak or Czech [16] | — |
| Large new speech models | not checked in depth; assumed too heavy for a school laptop (ESTIMATE) | — |
| `piper-tts` (Python) inside the app | ships a Python runtime; no Windows ARM64 package [40] | — |
| eSpeak NG with our own model code; the `espeak-ng` crate [39] | copies what `libpiper` does; pronunciation may drift | `libpiper` is abandoned |
| Ready-made number libraries | `num2words` (LGPL) has only Slovak cardinals [45]; the Regulus rules are CC BY-SA. Neither may enter the permissive core. **Whoever writes the expansion does not have them open** ([ADR-0004](../adr/0004-shared-core-licensing-boundary.md)) | — |
| System voices, unofficial Microsoft routes, paid cloud voices | §3.1, §3.2, §3.5 | all local voices fail; then the owner decides again |

## 7. Listening tests (done, 2026-12-30)

| Round | What was heard | Owner's result |
|---|---|---|
| 1 | 5 sentences and one long passage per language: Piper (official `piper-tts` 1.9.3), Supertonic F1 and M1 (`sherpa-onnx` 2.0.4), all at the same loudness | lili and jirka pass. All English voices pass. Supertonic fails for Slovak and Czech: numbers and years are read badly |
| 2 | 12 Slovak and 12 Czech sentences: Piper with digits; Supertonic with digits and **with the numbers written out** | written out, Supertonic is accepted, in places better than Piper, which does not read ordinals well. Write numbers out for every engine; keep Piper |

Not covered: Piper with written-out numbers in round 2 (expected to be fine, to be confirmed with the first build), a modest laptop, students' ears, English numbers in both forms. Files, hashes and settings: `.work/listening-test/RESULTS.md` (local, not published).

A new language, voice or engine version repeats round 1 with the fixture sentences of that language. **Pass** = natural at least 4 of 5, pronunciation at least 4 of 5, and "I would listen to a whole page".

## 8. Choices left for the owner

| # | Choice | Recommended | Alternative | If deferred | Decide by |
|---|---|---|---|---|---|
| 1 | Default voice per language | Slovak Lili, Czech Jirka, English Supertonic female | Supertonic everywhere: one sound for all languages, but several times more computing | the recommendation is used | before M2 P10 ends |
| 2 | Hosting of the packs | own GitHub Release, Hugging Face as fallback | Hugging Face only: less work, but files are outside our control | no download can be built | before M2 P10 |
| 3 | Who checks the **Slovak** fixture list | you, about 130 short lines | another native speaker | the forms stay marked "not checked" and Slovak read-aloud does not ship | before M2 P11 ends |
| 4 | Who checks the **Czech** list | a native Czech speaker you know, ideally a teacher or student | you, with the doubtful lines looked up in the public language guide of the Czech Language Institute | Czech read-aloud does not ship | before M2 P11 ends |
| 5 | Decimals: "tri celé štrnásť stotín" or the shorter "tri celé štrnásť" | the long, formal form (heard in round 2) | the short form | long form | with choice 3 |
| 6 | Voice model terms for Supertonic (its licence must bind the users of the model; obligations below) | yes: a **separate short text for the downloaded model only**, accepted before that download, **not in the app's terms** and without any limit on the program (§3.4); **for the professional review** | without it the Supertonic voices cannot be shipped | — | before the first public build with voices |
| 7 | Engines in the installer | yes, roughly 10–25 MB | download with the first pack | the recommendation is used | before M2 P10 |
| 8 | Slovak ratio `v pomere 3:2`: which sounds natural? | "tri k dvom" | "tri ku dvom" (in the rules today) | the form in the rules | with choice 3 |
| 9 | Time range on its own, `8:00–8:45` | "od ôsmej do ôsmej štyridsaťpäť"; Czech "od osmi do osmi čtyřicet pět" | "osem hodín až osem štyridsaťpäť"; Czech "osm hodin až osm čtyřicet pět" (in the rules today; stiff, but it fits any sentence) | the form in the rules | with choices 3 and 4 |

**Obligations behind choice 6** (VERIFIED: read in the licence text of the model, OpenRAIL-M [15]; how to word them is **for the professional review**):

| Clause | We must |
|---|---|
| 4a | include the use restrictions (Attachment A) as an **enforceable provision** in the agreement that governs use of the model (our separate voice model terms), and tell recipients that the model is subject to them |
| 4b | give every recipient a copy of the licence |
| 4c | mark modified files with a prominent notice that they were changed |
| 4d | keep the copyright, patent, trademark and attribution notices |
| 5 | use the model only lawfully and within the restrictions, and **require all our users to comply** with them |
| 7 | make reasonable efforts to use the latest version. The licensor reserves the right to restrict use that breaks the licence. *Who and when (PROPOSED):* whoever prepares a release looks at the model page as part of the release check, at least once a quarter, and notes the result. The sample repository is archived, so a new version is unlikely |

Attachment A forbids, in short: breaking the law; exploiting or harming minors; false information meant to harm; personal data used to harm someone; publishing machine-made content without saying so; defaming or harassing; impersonating people without consent; automated decisions that harm someone's legal rights; discrimination, by behaviour or by protected characteristics; exploiting vulnerable groups; medical advice; use for justice, law enforcement, immigration or asylum. The voice model terms must carry the original wording, not this summary, and must state: "These terms cover only the downloaded Supertonic voice model. They do not limit your rights to use, change or share the Tabula program."

## 9. The text expansion layer

### 9.1 What it is and where it lives

A pure function in the core: **text in a language → sentences to speak, plus a map back to the original characters**. No files, clock, network or device language; the language is passed in. Same input, same output.

| Question | Answer |
|---|---|
| Place | module `spoken` in `crates/tabula-core` (MIT OR Apache-2.0) |
| Why there | it is pure text logic, needs no engine, and the mobile apps could use it. `tabula-speech` may contain GPL parts and could not be shared |
| What that requires | original code from this specification, no copied rules or word lists, permissive dependencies only (none planned), a `PROVENANCE` entry, the iOS compile check ([ADR-0004](../adr/0004-shared-core-licensing-boundary.md)) |
| Mobile reuse | the mobile apps are Swift and Kotlin and cannot call Rust today. They would need a binding, or their own version tested with the same fixture files. Not part of M2 |
| Which engines | all, always |

### 9.2 Input, output and the map

**Input:** the text of one block and the language. The interface puts the placeholder character U+FFFC where a formula sits. Bold, colour and links are only formatting and do not appear.

**Output:** a list of sentences. Each sentence is a list of **segments**, and each segment pairs a piece of the original with a piece of spoken text:

| Original | Spoken |
|---|---|
| `Projekt odovzdajte do ` | unchanged |
| `15. 3. 2025` | pätnásteho marca dvetisíc dvadsaťpäť |
| `.` | unchanged |

Rules for the map:

1. The original pieces, joined, give the input exactly: no gap, no overlap, same order.
2. The spoken pieces, joined, give exactly what the engine receives.
3. One segment covers everything that was decided together (the whole date, not three numbers).
4. A skipped piece has an empty spoken side; it is still in the map.
5. A sentence's place on screen is the range of its segments. Marking a single word later needs no new format.
6. The space between two sentences belongs to the first one, as a segment of its own; it is not marked on screen.
7. If a full stop belongs to a date, ordinal, time or abbreviation **and** ends the sentence, the segment covers it once and its spoken side ends with a full stop, so that the engine makes its pause: `15. 3.` → "pätnásteho marca."
8. The core counts in UTF-8 bytes. The command layer converts to the editor's positions (UTF-16); tested with "č", "€", "²" and an emoji.

A spoken text at the start of a sentence gets a capital letter, as in "Tretia kapitola".

### 9.3 Which language

1. The language chosen in the reading bar for this reading; else
2. the language last chosen for this note, remembered on this computer (not synced, so the data model does not change); else
3. the language of the interface.

**One language per reading, not per paragraph (M2).** Short paragraphs in Slovak and Czech cannot be told apart reliably by simple rules, and a wrong guess reads a whole paragraph badly. For an English paragraph in a Slovak note: select it, choose English, read the selection. Single foreign words are read with the sounds of the chosen language.

### 9.4 How a form is chosen

The writer has already put the noun into the right form ("5 kníh", "s 3 kamarátmi"). The rules only have to make the **number** agree with it. They look at three things, in this order:

| Step | Look at | Example |
|---|---|---|
| 1 | **a word list** of common school and measure nouns with their forms (about 250 nouns per language, PROPOSED, written by us). It gives gender and case. Up to two adjectives may stand before the noun | `2 veľké knihy` → feminine → "dve" |
| 2 | **the ending** of the next word | `svetová` → feminine nominative; `kamarátmi` → instrumental |
| 3 | **the preposition** directly before the number | `do 5 dní` → genitive |

If they disagree or say nothing, the **fallback** of the class applies (§9.5).

**Forms that M2 writes**

| | Slovak | Czech |
|---|---|---|
| 1 | jeden, jedna, jedno; all cases | jeden, jedna, jedno; all cases |
| 2 | dva, dve, dvaja; dvoch, dvom, dvoma | dva, dvě; dvou, dvěma |
| 3, 4 | tri, traja; troch, trom, troma · štyri, štyria; štyroch, štyrom, štyrmi | tři; tří, třem, třech, třemi · čtyři; čtyř, čtyřem, čtyřech, čtyřmi |
| 5–20 and full tens | päť; piatich, piatim, piatimi | pět; pěti |
| 21–99 | not declined: "s dvadsaťpäť žiakmi" | both parts: "s dvaceti pěti žáky"; numbers ending in 1 stay "dvacet jedna" |
| 100 and more | not declined | not declined |
| Ordinals 1.–100. | all genders and cases, singular; plural only for decades | same |
| Ordinals above 100. | read as cardinals | same |

**Spelling with spaces** (how the engines heard it in the test). Slovak: spaces after millions, after "tisíc" and after hundreds; the count of thousands is joined to "tisíc" ("dvestopäťdesiattisíc", "sto dvadsaťpäť"). Czech: all parts separate ("dvě stě padesát tisíc"). Normal Slovak spelling would join more; nobody sees this text.

### 9.5 Rules per class

Every example below is also a fixture (§10); it shows the phrase inside a sentence, so without the capital letter of a sentence start. Forms not heard in round 2 are **not yet checked by a native speaker**. **Every example marked † was added or corrected after the review and still awaits the native-speaker check** like the others.

**Which class wins.** The text is read from left to right. At each place:

1. Every class whose **conditions** are met proposes a match. The conditions below decide most cases.
2. **The longest match wins.** Number and unit, range and unit, fraction and unit are each **one** match ("5–10 kg").
3. If two are equally long, the table decides.

| Collision | Winner | Why, and the condition |
|---|---|---|
| date – digit string: `01.09.2025`, `05. 03.` | **date** | a leading zero is normal in dates. Digit by digit needs a leading zero **and** at least 3 digits without a full stop inside ("007"), or one of its other signs |
| cardinal or unit – digit string: `0 °C`, `0 %` | **unit, cardinal** | a lone 0 is a number |
| ratio – time: `mierka 1:50 000`, `v pomere 1:10` | **ratio** | a ratio word in **any case** ("mierka", "v mierke", "v pomere") up to three words before the number says what it is; a colon followed by a number with a thousands group is **always** a ratio. Otherwise two-digit minutes mean a time |
| time – score: `3:2`, `10:12` | `3:2` **score**, `10:12` **time** | a time needs two-digit minutes. Without a preposition both sound the same |
| time – decimal or section number: `o 8.45`, `kapitola 8.45` | after a time preposition or before "h", "hod." **time**; otherwise **section number** | the full stop alone does not show a time |
| range – unit: `5–10 kg`, `15–20 °C` | **range with unit**, one match | the unit belongs to both numbers |
| fraction – unit: `1/2 kg`, `60 km/h` | **fraction with unit**; "km/h" is one unit | longest match |
| section number – date: `kapitolu 3.2.`, `obr. 3.2.` | **section number** | after a structure word in any case, or its abbreviation (kapitola, cvičenie, úloha, bod, časť, verzia, obrázok, tabuľka, strana, §; kap., cv., obr., tab., č., s., str.; Czech equivalents) nothing is a date |
| school class – ordinal, sentence end: `3.A`, `v 3. A`, `II.B` | **school class** | number 1–13 or Roman I–XIII, full stop, **one** capital letter A–H, not followed by a letter. A full stop after the letter ends the sentence. With a space before the letter, or with a **Roman** number and a full stop after the letter, a preposition or a word for class or pupils must stand before it; otherwise the letters are a word or initials (`V.A. Novák`) |
| ordinal – sentence end: `Vyšlo mi 3. A potom` | **sentence end** | no preposition or class word before it, so "A" is the word "and" |
| initial – Roman numeral: `Jana D. a Peter V.` | **initial** | a Roman numeral after a name counts only for the listed rulers |
| Roman numeral – letters: `CD`, `MIX` | **letters** | no ordinal noun, ruler or structure word beside it |
| ordinal – decimal: `3. kapitola`, `3,2` | no real collision | the full stop makes the ordinal, the comma the decimal |
| year – cardinal: `1989`, `1989 korún` | before a unit, currency or listed noun **cardinal**; otherwise **year** | see the class |
| thousands – two numbers: `12 500`, `kapitola 5 200 strán` | **thousands** | they look the same; **known limit** |
| thousands – phone: `602 123 456` | after "tel." and similar **digit string**; otherwise **thousands** | known limit |
| range – minus – score: `12–18`, `x = 10–3`, `x = 3–5`, `3–2` | a maths sign **on either side** makes it a **minus**; otherwise rising is a **range**, falling a **score** | in a formula a dash is never a range |
| minus – code: `x-3 = 5`, `2x-3 = 7`, `x²-4 = 0`, `x−3`; `A-12` | with a maths sign (= + × · ÷ < > ≤ ≥ ≈ ± √) in the same formula, behind a power, or written with the real minus sign `−`: **minus**. Otherwise **code** | the formula reaches as far as numbers, single letters, units, signs and brackets go. A falling pair with `−` (`10−3`) is a minus, not a score. **Known limit:** `x-3` alone, with a keyboard hyphen, is read as a code |
| division – ratio, score, time: `12 : 4 = 3`, `12 : 4`; `3:2`, `10:12` | a colon between two operands is **division** with a maths sign in the same formula, or with a space on both sides. Otherwise the rows for ratio, score and time | it stays a **ratio** after a ratio word or before a thousands group without a maths sign, a **score** near a word such as "zápas", "vyhrali", "skóre" or in a chain (`3 : 2 : 1`), a **time** when a time preposition or minutes and hours stand with it (`8:45 + 15 min`) |
| full hour – duration: `o 14 hod.`, `pred 18 h`; `do 2 h`, `po 2 h` | after "o" (Czech "v", "ve") a bare number with "h" or "hod." is a **time**. After "do", "od", "po", "pred" / "před" a number from **13 to 24** is a **time** ("pred osemnástou"); below 13 and above 24 it is a **cardinal with "hodina"** in the case of the preposition ("do dvoch hodín") | the cardinal is right for a duration and still understood for a time of day. With minutes it is always a time (`do 14:30`, `do 14.30 h`), and then also the bare hour in `od 8 do 14:30` and `od 8 do 14 h`. **Known limit:** `do 24 h` or `po 15 h` meant as a duration is read as a time. English has no such form |
| range below zero: `-5 - 3 °C`, `-10 - -5 °C` | **range** when the second number is larger, counted with the signs | the sign of a number is not an operator. With a maths sign (`-5 - 3 = -8`) a **minus** |
| score – range, minus, division: `Vyhrali sme 3 - 2`, `Kanada - USA 4 : 2` | **score** for two whole numbers below 100 with nothing counted behind them, after a sports word up to three words before ("vyhrali", "prehrali", "skóre", "zápas", "stav", "won", "lost" …) or directly after two capitalised names with a dash between them | a maths sign in the expression wins. **Known limits:** one name, names without a dash or in small letters, other verbs: range, minus or division; two names before a range (`Jana - Eva 2 - 5`): score |
| code – range: `Tel. 0905 - 123 456`, `č. 0905 - 123 456`; `č. 214 - 218` | **digit by digit**, never a range, after "tel.", "PSČ", "IBAN" and the like, and after a leading zero before a group of 3 or more digits. After "č." / "No." with a leading zero or with 3 groups or more | **known limit:** two groups after "č." without a leading zero are two numbers, a range. An IBAN is known by its form: two letters, two digits, groups of four |
| times – unknown x: `2 x 3`, `10 x 15 cm`; `2x + 3` | the letter x between two numbers, with a space on both sides or on none, is **times** and counts as a maths sign; otherwise the letter |  `2 × 3` is always times |
| how often – unknown x: `2x denne`, `2x + 1 = 5` | `x` or `×` behind a whole number, also with a space (`2 x denne`), and before a word: **how often**; otherwise the letter | `2x` before a sign, a single letter or the end stays algebra |
| minus – dash: `-5 °C`, `x = -3` | **minus** | the sign stands directly before the number, with a space, a bracket, an operator or the start before it |
| hyphen – range – date: `2025-03-15` | **date** | year, month, day in this form; longest match |
| hyphen in a word or code – minus: `A-12`, `5-krát`, `slovensko-český` | **word or code** | a letter stands directly on one side: the hyphen is silent, never a minus |
| percent – adjective: `25%`, `10% roztok` | without a space **and** before a listed noun (roztok, kyselina, zľava …) **adjective**; otherwise **percent** | that is what the missing space means in Slovak and Czech |

**Hyphen, dash and minus.** Students type the keyboard hyphen, so `-`, `–` and `−` are treated **alike**, except where the table says otherwise:

| Where it stands | Reading |
|---|---|
| directly before a number, with a space, a bracket, an operator or the start before it | minus: "mínus" / "minus" |
| between two numbers without spaces | range, score or minus, by the row "range – minus – score" above. `strany 12-18` is a range like `12–18` |
| between two numbers with spaces on both sides | with the second number larger, a **range** (`1939 - 1945`, `12 - 15 rokov`, `s. 45 - 52`). A **minus** for `-` and `−` when the second number is not larger (`10 - 3`), when an equals sign or another operator stands in the expression (`3 - 5 = -2`), or in a chain (`10 - 3 - 5`); `–` follows the range row. **Known limit:** a calculation without an equals sign, `3 - 5`, is read as a range |
| between two dates, with or without spaces | "až" / "až" / "to" |
| in `2025-03-15` | part of the date |
| three or more groups of digits that are not a date (`0900-000-000`) | digit string; each hyphen is a short pause |
| a letter directly on one side (`A-12`, `5-krát`, `slovensko-český`) | in a formula a minus, see the row "minus – code"; otherwise silent; between two words without digits the text stays as written |
| anywhere else (a dash between words, a list mark) | as written; it carries no number |

**When does the full stop also end the sentence?** For a date, time, school class, Roman numeral or section number: when the block ends or the next word is capitalised. For an ordinal: the table under "Ordinals". For an abbreviation: only those that can end a sentence.

**Fixtures for the collisions** (all †)

| Slovak | Czech |
|---|---|
| `01.09.2025` → prvého septembra dvetisíc dvadsaťpäť | `01.09.2025` → prvního září dva tisíce dvacet pět |
| `05. 03.` → piateho marca | `05. 03.` → pátého března |
| `0 °C` → nula stupňov Celzia | `0 °C` → nula stupňů Celsia |
| `0 %` → nula percent | `0 %` → nula procent |
| `mierka 1:50 000` → mierka jedna ku päťdesiattisíc | `měřítko 1:50 000` → měřítko jedna ku padesáti tisícům |
| `v pomere 1:10` → v pomere jedna ku desiatim | `v poměru 1:10` → v poměru jedna ku deseti |
| `5–10 kg` → päť až desať kilogramov | `5–10 kg` → pět až deset kilogramů |
| `15–20 °C` → pätnásť až dvadsať stupňov Celzia | `15–20 °C` → patnáct až dvacet stupňů Celsia |
| `1/2 kg` → pol kilogramu | `1/2 kg` → půl kilogramu |
| `3.A` → tretia á | `3.A` → třetí á |
| `v 3. A` → v tretej á | `ve 3. A` → ve třetí á |
| `II.B` → druhá bé | `II.B` → druhá bé |
| `Vyšlo mi 3. A potom 5.` → Vyšlo mi tri. A potom päť. | `Vyšlo mi 3. A potom 5.` → Vyšlo mi tři. A potom pět. |
| `Pozri kapitolu 3.2.` → Pozri kapitolu tri bodka dva. | `Viz kapitolu 3.2.` → Viz kapitolu tři tečka dva. |
| `obr. 3.2.` → obrázok tri bodka dva. | `obr. 3.2.` → obrázek tři tečka dva. |
| `Odovzdajte do 15. 3. Potom napíšte.` → Odovzdajte do pätnásteho marca. Potom napíšte. (two sentences) | `Odevzdejte do 15. 3. Potom napište.` → Odevzdejte do patnáctého března. Potom napište. (two sentences) |
| `Jana D. a Peter V.` → unchanged, one sentence | `Jana D. a Petr V.` → unchanged, one sentence |
| `x = 10–3` → iks rovná sa desať mínus tri | `x = 10–3` → iks rovná se deset minus tři |
| `x = 3–5` → iks rovná sa tri mínus päť | `x = 3–5` → iks rovná se tři minus pět |
| `10% roztok` → desaťpercentný roztok | `10% roztok` → desetiprocentní roztok |
| `Chodím do 3.A.` → Chodím do tretej á. | `Chodím do 3.A.` → Chodím do třetí á. |
| `Chodím do 3.A. Potom idem domov.` → Chodím do tretej á. Potom idem domov. (two sentences) | `Chodím do 3.A. Pak jdu domů.` → Chodím do třetí á. Pak jdu domů. (two sentences) |
| `Chodím do II.B.` → Chodím do druhej bé. | `Chodím do II.B.` → Chodím do druhé bé. |
| `Do 3.A, ale nie do 3.B.` → Do tretej á, ale nie do tretej bé. | `Do 3.A, ale ne do 3.B.` → Do třetí á, ale ne do třetí bé. |
| `Naša trieda (3.A) vyhrala.` → Naša trieda (tretia á) vyhrala. | `Naše třída (3.A) vyhrála.` → Naše třída (třetí á) vyhrála. |
| `V.A. Novák` → unchanged, one sentence | `V.A. Novák` → unchanged, one sentence |
| `-5 °C` → mínus päť stupňov Celzia | `-5 °C` → minus pět stupňů Celsia |
| `x = -3` → iks rovná sa mínus tri | `x = -3` → iks rovná se minus tři |
| `strany 12-18` → strany dvanásť až osemnásť | `strany 12-18` → strany dvanáct až osmnáct |
| `5-10 kg` → päť až desať kilogramov | `5-10 kg` → pět až deset kilogramů |
| `10 - 3` → desať mínus tri | `10 - 3` → deset minus tři |
| `5 - 3 = 2` → päť mínus tri rovná sa dva † | `5 - 3 = 2` → pět minus tři rovná se dva † |
| `A-12` → á dvanásť | `A-12` → á dvanáct |
| `5-krát` → päťkrát | `5-krát` → pětkrát |
| `slovensko-český` → unchanged | `česko-slovenský` → unchanged |
| `2025-03-15` → pätnásteho marca dvetisíc dvadsaťpäť | `2025-03-15` → patnáctého března dva tisíce dvacet pět |
| `0900-000-000` → nula deväť nula nula, nula nula nula, nula nula nula | `600-000-000` → šest nula nula, nula nula nula, nula nula nula |
| `1. 9. 2025 – 30. 6. 2026` → prvého septembra dvetisíc dvadsaťpäť až tridsiateho júna dvetisíc dvadsaťšesť | `1. 9. 2025 – 30. 6. 2026` → prvního září dva tisíce dvacet pět až třicátého června dva tisíce dvacet šest |
| `v mierke 1:50 000` → v mierke jedna ku päťdesiattisíc | `v měřítku 1:50 000` → v měřítku jedna ku padesáti tisícům |
| `Mierka mapy je 1:50 000.` → Mierka mapy je jedna ku päťdesiattisíc. | `Měřítko mapy je 1:50 000.` → Měřítko mapy je jedna ku padesáti tisícům. |
| `10:12` → desať dvanásť | `10:12` → deset dvanáct |
| `kapitola 8.45` → kapitola osem bodka štyridsaťpäť | `kapitola 8.45` → kapitola osm tečka čtyřicet pět |
| `3–2` → tri dva | `3–2` → tři dva |
| `CD` → unchanged | `CD` → unchanged |
| `MIX` → unchanged | `MIX` → unchanged |
| `1989 korún` → tisíc deväťsto osemdesiatdeväť korún | `1989 korun` → tisíc devět set osmdesát devět korun |
| `kapitola 5 200 strán` → kapitola päťtisíc dvesto strán | `kapitola 5 200 stran` → kapitola pět tisíc dvě stě stran |
| `x−3` → iks mínus tri | `x−3` → iks minus tři |
| `2x-3 = 7` → dva iks mínus tri rovná sa sedem | `2x-3 = 7` → dva iks minus tři rovná se sedm |
| `(x-3)(x+3)` → (iks mínus tri)(iks plus tri) | `(x-3)(x+3)` → (iks minus tři)(iks plus tři) |
| `x²-4 = 0` → iks na druhú mínus štyri rovná sa nula | `x²-4 = 0` → iks na druhou minus čtyři rovná se nula |
| `12 : 4 = 3` → dvanásť delené štyri rovná sa tri | `12 : 4 = 3` → dvanáct děleno čtyři rovná se tři |
| `12:4 = 3` → dvanásť delené štyri rovná sa tri | `12:4 = 3` → dvanáct děleno čtyři rovná se tři |
| `(12 : 3) + 4` → (dvanásť delené tri) plus štyri | `(12 : 3) + 4` → (dvanáct děleno tři) plus čtyři |
| `12 : 4` → dvanásť delené štyri | `12 : 4` → dvanáct děleno čtyři |
| `Vyhrali sme 3 : 2.` → Vyhrali sme tri dva. | `Vyhráli jsme 3 : 2.` → Vyhráli jsme tři dva. |
| `mierka 1 : 50 000` → mierka jedna ku päťdesiattisíc | `měřítko 1 : 50 000` → měřítko jedna ku padesáti tisícům |
| `s. 45 - 52` → strany štyridsaťpäť až päťdesiatdva | `s. 45 - 52` → strany čtyřicet pět až padesát dva |
| `o 14 hod.` → o štrnástej | `v 14 hod.` → v čtrnáct hodin |
| `od 8 do 14 h` → od ôsmej do štrnástej | `od 8 do 14 h` → od osmi do čtrnácti |
| `od 8 do 12 h` → od ôsmich do dvanástich hodín | `od 8 do 12 h` → od osmi do dvanácti hodin |
| `príď pred 18 h` → príď pred osemnástou | `přijď před 18 h` → přijď před osmnáctou |
| `do 20 h` → do dvadsiatej | `do 20 h` → do dvaceti |
| `po 15 hod.` → po pätnástej | `po 15 hod.` → po patnácté |
| `-5 - 3 °C` → mínus päť až tri stupne Celzia | `-5 - 3 °C` → minus pět až tři stupně Celsia |
| `-10 - -5 °C` → mínus desať až mínus päť stupňov Celzia | `-10 - -5 °C` → minus deset až minus pět stupňů Celsia |
| `-5 - 3 = -8` → mínus päť mínus tri rovná sa mínus osem | `-5 - 3 = -8` → minus pět minus tři rovná se minus osm |
| `Vyhrali sme 3 - 2.` → Vyhrali sme tri dva. | `Vyhráli jsme 3 - 2.` → Vyhráli jsme tři dva. |
| `Prehrali sme 2 - 5.` → Prehrali sme dva päť. | `Prohráli jsme 2 - 5.` → Prohráli jsme dva pět. |
| `Kanada - USA 4 : 2` → Kanada - USA štyri dva | `Kanada - USA 4 : 2` → Kanada - USA čtyři dva |
| `Tel. 0905 - 123 456` → Tel. nula deväť nula päť, jeden dva tri, štyri päť šesť | `Tel. 605 - 123 456` → Tel. šest nula pět, jedna dva tři, čtyři pět šest |
| `č. 0905 - 123 456` → číslo nula deväť nula päť, jeden dva tri, štyri päť šesť | `č. 0905 - 123 456` → číslo nula devět nula pět, jedna dva tři, čtyři pět šest |
| `PSČ 811 01 - 821 09` → PSČ osem jeden jeden, nula jeden, osem dva jeden, nula deväť | `PSČ 110 00 - 120 00` → PSČ jedna jedna nula, nula nula, jedna dva nula, nula nula |
| `IBAN SK31 1200 0000 1987 4263 7541` → IBAN es ká tri jeden, jeden dva nula nula, nula nula nula nula, jeden deväť osem sedem, štyri dva šesť tri, sedem päť štyri jeden | `IBAN CZ65 0800 0000 1920 0014 5399` → IBAN cé zet šest pět, nula osm nula nula, nula nula nula nula, jedna devět dva nula, nula nula jedna čtyři, pět tři devět devět |
| `2 x 3 = 6` → dva krát tri rovná sa šesť | `2 x 3 = 6` → dva krát tři rovná se šest |
| `2 × 3` → dva krát tri | `2 × 3` → dva krát tři |
| `2 x denne` → dvakrát denne | `2 x denně` → dvakrát denně |
| `do 2 h` → do dvoch hodín | `do 2 h` → do dvou hodin |
| `od 2 h` → od dvoch hodín | `od 2 h` → od dvou hodin |
| `po 2 h` → po dvoch hodinách | `po 2 h` → po dvou hodinách |
| `do 14.30 h` → do štrnástej tridsať | `do 14.30 h` → do čtrnácti třicet |
| `od 8 do 14:30` → od ôsmej do štrnástej tridsať | `od 8 do 14:30` → od osmi do čtrnácti třicet |
| `12 - 15 rokov` → dvanásť až pätnásť rokov | `12 - 15 let` → dvanáct až patnáct let |
| `5 - 8 °C` → päť až osem stupňov Celzia | `5 - 8 °C` → pět až osm stupňů Celsia |
| `1939 - 1945` → tisíc deväťsto tridsaťdeväť až tisíc deväťsto štyridsaťpäť | `1939 - 1945` → devatenáct set třicet devět až devatenáct set čtyřicet pět |
| `(1939 - 1945)` → (tisíc deväťsto tridsaťdeväť až tisíc deväťsto štyridsaťpäť) | `(1939 - 1945)` → (devatenáct set třicet devět až devatenáct set čtyřicet pět) |
| `3 - 5` → tri až päť | `3 - 5` → tři až pět |
| `5 - 3` → päť mínus tri | `5 - 3` → pět minus tři |
| `3 - 5 = -2` → tri mínus päť rovná sa mínus dva | `3 - 5 = -2` → tři minus pět rovná se minus dva |
| `12 - 15 = -3` → dvanásť mínus pätnásť rovná sa mínus tri | `12 - 15 = -3` → dvanáct minus patnáct rovná se minus tři |
| `2x denne` → dvakrát denne | `2x denně` → dvakrát denně |
| `1000 kg/m³` → tisíc kilogramov na kubický meter | `1000 kg/m³` → tisíc kilogramů na metr krychlový |
| `300 000 km/s` → tristotisíc kilometrov za sekundu | `300 000 km/s` → tři sta tisíc kilometrů za sekundu |
| `3 mld. €` → tri miliardy eur | `3 mld. Kč` → tři miliardy korun |
| `2 autá` → dve autá | `2 auta` → dvě auta |
| `602 123 456` → šesťsto dva miliónov stodvadsaťtritisíc štyristo päťdesiatšesť | `602 123 456` → šest set dva milionů sto dvacet tři tisíc čtyři sta padesát šest |

English: `x−3` → x minus three; `2x-3 = 7` → two x minus three equals seven; `12 : 4 = 3` → twelve divided by four equals three; `1000 kg/m³` → one thousand kilograms per cubic metre; `2x a day` → two times a day; `pp. 45 - 52` → pages forty-five to fifty-two; `12 - 15 pupils` → twelve to fifteen pupils; `12 - 15 = -3` → twelve minus fifteen equals minus three; `1939 - 1945` → nineteen thirty-nine to nineteen forty-five; `(1939 - 1945)` → (nineteen thirty-nine to nineteen forty-five); `3 - 5` → three to five; `5 - 3` → five minus three; `3 - 5 = -2` → three minus five equals minus two; `-5 - 3 °C` → minus five to three degrees Celsius; `-10 - -5 °C` → minus ten to minus five degrees Celsius; `We won 3 - 2.` → We won three two.; `Canada - USA 4 : 2` → Canada - USA four two; `Tel. 0905 - 123 456` → Tel. zero nine zero five, one two three, four five six; `2 x 3 = 6` → two times three equals six; `2 × 3` → two times three (all †).

**Counted things**

| Slovak | Czech | English |
|---|---|---|
| `2 knihy` → dve knihy | `2 knihy` → dvě knihy | `2 books` → two books |
| `5 kníh` → päť kníh | `5 knih` → pět knih | `125 pages` → one hundred and twenty-five pages |
| `s 3 kamarátmi` → s troma kamarátmi | `se 3 kamarády` → se třemi kamarády | `with 3 friends` → with three friends |
| `2 žiaci` → dvaja žiaci | `2 žáci` → dva žáci | `21 pupils` → twenty-one pupils |
| `do 5 dní` → do piatich dní | `do 5 dnů` → do pěti dnů | |
| `21 žiakov` → dvadsaťjeden žiakov | `21 žáků` → dvacet jedna žáků | |

*Fallback:* the counting form ("dva", "tri"; for 1 "jeden" in Slovak, "jedna" in Czech). After 2 to 4 a noun in -á (Slovak), or in -a without a preposition (not Slovak -ia), is a neuter plural: "dve autá", "dvě auta". An unknown feminine noun then sounds wrong: "dva" instead of "dve". A number **after** its noun ("strana 2", "kapitola 5") always takes the counting form.

**Years, decades, centuries**

| Slovak | Czech | English |
|---|---|---|
| `v roku 1989` → v roku tisíc deväťsto osemdesiatdeväť | `v roce 1989` → v roce devatenáct set osmdesát devět | `in 1989` → in nineteen eighty-nine |
| `v roku 2004` → v roku dvetisíc štyri | `v roce 1066` → v roce tisíc šedesát šest | `in 1905` → in nineteen oh five; `in 2004` → in two thousand and four |
| `v 90. rokoch 20. storočia` → v deväťdesiatych rokoch dvadsiateho storočia | `v 90. letech 20. století` → v devadesátých letech dvacátého století | `the 1990s` → the nineteen nineties |
| `XIX. storočie` → devätnáste storočie | `v XIX. století` → v devatenáctém století | `the 21st century` → the twenty-first century |

*Rule:* a year is a 4-digit number from 1000 to 2100 without a space inside that follows a word for year, a month or a bracket, stands in a range of two such numbers, or is **not** followed by a unit, currency or listed noun. In Slovak the choice makes no difference to the words; in Czech and English it does. *Fallback:* read as a year. *Limit:* Czech "století" looks the same in most cases; without a preposition or a word such as "konec", "začátek", "polovina", "letech" before it, the nominative is used.

**Dates**

| Slovak | Czech | English |
|---|---|---|
| `15. 3. 2025` → pätnásteho marca dvetisíc dvadsaťpäť | `15. 3. 2025` → patnáctého března dva tisíce dvacet pět | `15 March 2025` → the fifteenth of March twenty twenty-five |
| `15.3.` → pätnásteho marca | `15.3.` → patnáctého března | `March 15` → March the fifteenth |
| `15. marca` → pätnásteho marca | `1. května` → prvního května | `15/03/2025` → the fifteenth of March twenty twenty-five |
| `1. máj` → prvý máj | `1. květen` → první květen | |
| `15.–20. 3.` → pätnásteho až dvadsiateho marca | `15.–20. 3.` → patnáctého až dvacátého března | |

*Rule:* day 1–31, month 1–12, both with a full stop, with or without spaces, year optional; also `2025-03-15`. A leading zero is allowed ("01.09."). Not after a structure word (table above). *Fallback:* genitive, which is right after "do", "od", "dňa" and on its own. *Limits:* after "pred", "k", "po" the written month word is respected, but a month written as a number stays in the genitive; `04/05/2025` in English is read day first.

**Ordinals, and the full stop problem**

| Slovak | Czech | English |
|---|---|---|
| `3. kapitola` → tretia kapitola | `3. kapitola` → třetí kapitola | `3rd chapter` → third chapter |
| `2. svetová vojna` → druhá svetová vojna | `2. světová válka` → druhá světová válka | `the 2nd lesson` → the second lesson |
| `v 3. kapitole` → v tretej kapitole | `ve 3. kapitole` → ve třetí kapitole | |
| `1., 2. a 3. ročník` → prvý, druhý a tretí ročník | `do 4. třídy` → do čtvrté třídy | |
| `Vyšlo mi 3. Potom` → Vyšlo mi tri. Potom | `Vyšlo mi 3. Pak` → Vyšlo mi tři. Pak | |

*Is "3." an ordinal or the end of a sentence?* The first matching line decides:

| # | What stands around "3." | Reading |
|---|---|---|
| 1 | it is part of a date, a time, a school class, a section number or an abbreviation | that class; the rule above says whether the sentence ends |
| 2 | next comes a **lower-case** word | ordinal; the sentence goes on |
| 3 | next comes `,` `)` `–` or "a", "až", "alebo"/"nebo" and then another ordinal | ordinal; the form comes from the noun at the end of the list |
| 4 | next comes a capitalised word from the ordinal list (Máj, November, Svetová, Ročník …) and the number does not start the block | ordinal |
| 5 | the number **starts the block** and a capitalised word follows ("3. Bunka") | a heading number: "Tri." and a pause |
| 6 | next comes any other capitalised word, or the block ends | cardinal, end of the sentence |

*Fallback for the form:* the ending of the noun decides the gender (-a feminine; -o, -e, -ie neuter; otherwise masculine) in the nominative. *Limits:* "Skončil na 3." at the end is read "na tri", although "third" may be meant; "3. Peter" (third is Peter) is read as a heading number.

**Times**

| Slovak | Czech | English |
|---|---|---|
| `o 8:45` → o ôsmej štyridsaťpäť | `v 8:45` → v osm čtyřicet pět | `at 8:45` → at eight forty-five |
| `o 8.45` → o ôsmej štyridsaťpäť | `v 8.45` → v osm čtyřicet pět | `at 8:00` → at eight o'clock |
| `od 8:00 do 8:45` → od ôsmej do ôsmej štyridsaťpäť | `od 8:00 do 8:45` → od osmi do osmi čtyřicet pět | `at 14:05` → at fourteen oh five |
| `8:45` → osem štyridsaťpäť | `8:45` → osm čtyřicet pět | `8:45` → eight forty-five |
| `8:00–8:45` → osem hodín až osem štyridsaťpäť (*or, more natural:* od ôsmej do ôsmej štyridsaťpäť †; §8, choice 9) | `8:00–8:45` → osm hodin až osm čtyřicet pět (*or:* od osmi do osmi čtyřicet pět †) | `8:00–8:45` → eight o'clock to eight forty-five |
| `o 8:05` → o ôsmej nula päť † | `v 8:05` → v osm nula pět † | `at 8:05` → at eight oh five |
| `o 1:00` → o jednej † | `v 1:00` → v jednu hodinu † | `at 1:00` → at one o'clock |
| `pred 8:00` → pred ôsmou † | `před 8:00` → před osmou † | |
| `po 8:00` → po ôsmej † | `po 8:00` → po osmé † | |

*Rule:* hour 0–24, minutes always two digits. With a full stop (8.45) only after a time preposition or before "h", "hod.". Minutes 01–09 are read with "nula" ("oh" in English); full hours leave the minutes out. **Slovak:** the hour is a feminine ordinal, "ôsmej" after "o", "od", "do", "po", "okolo", "ôsmou" after "pred"; **one o'clock is the cardinal**, "jednej", "jednou". **Czech:** cardinal in the accusative after "v"/"ve" (full hours add "hodinu, hodiny, hodin"); genitive after "od", "do" ("osmi", "jedné"); feminine ordinal after "po", "kolem" ("osmé") and "před" ("osmou"), again with "jedné", "jednou" for one. *Fallback:* the plain numbers.

**Decimals and large numbers**

| Slovak | Czech | English |
|---|---|---|
| `3,14` → tri celé štrnásť stotín | `3,14` → tři celé čtrnáct setin | `3.14` → three point one four |
| `1,5 hodiny` → jedna celá päť desatín hodiny | `1,5 hodiny` → jedna celá pět desetin hodiny | `1.5 hours` → one point five hours |
| `1 250 000` → jeden milión dvestopäťdesiattisíc | `1 250 000` → jeden milion dvě stě padesát tisíc | `1,250,000` → one million two hundred and fifty thousand |
| `3,2` → tri celé dve desatiny † | `3,2` → tři celé dvě desetiny † | `3.2` → three point two |
| `0,1` → nula celých jedna desatina † | `0,1` → nula celá jedna desetina † | `0.1` → zero point one |
| `5,5` → päť celých päť desatín † | `5,5` → pět celých pět desetin † | `5.5` → five point five |
| `12 500` → dvanásťtisíc päťsto | `12 500` → dvanáct tisíc pět set | `12,500` → twelve thousand five hundred |

*Rule:* decimals up to three places use tenths, hundredths, thousandths; longer ones are read digit by digit after "celé"/"celých". The whole part agrees with "celá": 1 "jedna celá", 2–4 "dve celé"/"dvě celé", 5 and more "päť celých"/"pět celých"; after zero "nula celých" in Slovak and "nula celá" in Czech (for the native speakers). The decimal part agrees with its last number: 1 "jedna desatina"/"jedna desetina", 2–4 "dve desatiny"/"dvě desetiny", 5 and more "päť desatín"/"pět desetin"; hundredths and thousandths likewise. Thousands: one to three digits, then groups of exactly three, separated by a normal or non-breaking space. **The decimal form is marked unsure**: speakers often drop "stotín"/"setin" (§8, choice 5). *Fallback:* `3.2` in Slovak or Czech is a section number: "tri bodka dva" / "tři tečka dva". Above 999 999 999 999: digit by digit.

**Percent, units, currency**

| Slovak | Czech | English |
|---|---|---|
| `25 %` → dvadsaťpäť percent | `25 %` → dvacet pět procent | `25%` → twenty-five per cent |
| `3 %` → tri percentá | `3 %` → tři procenta | `3%` → three per cent |
| `5 kg` → päť kilogramov | `5 kg` → pět kilogramů | `5 kg` → five kilograms |
| `20 °C` → dvadsať stupňov Celzia | `20 °C` → dvacet stupňů Celsia | `20 °C` → twenty degrees Celsius |
| `−5 °C` → mínus päť stupňov Celzia | `−5 °C` → minus pět stupňů Celsia | `−5 °C` → minus five degrees Celsius |
| `60 km/h` → šesťdesiat kilometrov za hodinu | `60 km/h` → šedesát kilometrů za hodinu | `60 km/h` → sixty kilometres per hour |
| `4 m²` → štyri štvorcové metre | `4 m²` → čtyři metry čtvereční | `4 m²` → four square metres |
| `25 m²` → dvadsaťpäť štvorcových metrov | `25 m²` → dvacet pět metrů čtverečních | `1 kg` → one kilogram |
| `1 €` → jedno euro † | `1 €` → jedno euro † | `€1` → one euro |
| `1 %` → jedno percento † | `1 %` → jedno procento † | `1%` → one per cent |
| `2 hodiny` → dve hodiny † | `2 hodiny` → dvě hodiny † | `2 hours` → two hours |
| `2 €` → dve eurá | `100 Kč` → sto korun | `£5` → five pounds |
| `4,50 €` → štyri eurá päťdesiat centov | `2 Kč` → dvě koruny | `£4.50` → four pounds fifty |

*Rule:* the unit is written out in the form its number needs, and 1 and 2 take the gender of the unit (jedno euro, dve eurá, jedna tona, dva metre): 1 singular; 2–4 nominative plural; 0 and 5 or more genitive plural; after a decimal genitive singular ("percenta", "kilogramu"). M2 units: mm, cm, dm, m, km and their squares and cubes; g, dkg, kg, t; ml, dl, l; s, min, h; °, °C; km/h, m/s; N, J, kJ, W, kW, V, A, Hz, Pa, kPa, mol; €, Kč, $, £; **any of these over any other** ("kg/m³": "na kubický meter", "na metr krychlový", "per cubic metre"; before a time and after a currency "za"); and *tis., mil., mld.* also with a currency behind them. A unit counts only directly after a number. `s` is seconds only before punctuation, a sign or the end, otherwise it is the preposition ("úloha 5 s riešením"). *Fallback:* an unknown unit stays as written. *Limits:* after a preposition the unit keeps this form ("s 5 kg" → "s päť kilogramov"). "10% roztok": an adjective that agrees with its noun like an ordinal; Slovak joins the number (jedno-, dvoj-, troj-, štvor-, päť-percentný), Czech uses its genitive (jedno-, dvou-, tří-, čtyř-, pětiprocentní).

**Ranges, fractions, scores, ratios**

| Slovak | Czech | English |
|---|---|---|
| `strany 12–18` → strany dvanásť až osemnásť | `strany 12–18` → strany dvanáct až osmnáct | `pages 12–18` → pages twelve to eighteen |
| `s. 12–18` → strany dvanásť až osemnásť | `s. 12–18` → strany dvanáct až osmnáct | `pp. 12–18` → pages twelve to eighteen |
| `1939–1945` → tisíc deväťsto tridsaťdeväť až tisíc deväťsto štyridsaťpäť | `1939–1945` → devatenáct set třicet devět až devatenáct set čtyřicet pět | `1939–1945` → nineteen thirty-nine to nineteen forty-five |
| `1/2` → jedna polovica | `1/2` → jedna polovina | `1/2` → one half |
| `3/4` → tri štvrtiny | `3/4` → tři čtvrtiny | `3/4` → three quarters |
| `3:2` → tri dva | `3:2` → tři dva | `3:2` → three two |
| `v pomere 3:2` → v pomere tri ku dvom (*or, perhaps more natural:* tri k dvom †; §8, choice 8) | `v poměru 3:2` → v poměru tři ku dvěma | `a ratio of 3:2` → a ratio of three to two |

*Rule:* a hyphen or dash without spaces, or a long dash with spaces, between two numbers of the same kind with the second one larger is a range. If the second is smaller it is a score. A maths sign on either side makes it a minus in both cases. All other uses: the table "Hyphen, dash and minus" above. Fractions with 2 to 10 or 100 below the line get their name; others, and school years ("2026/2027"), are read with "lomeno" / "lomeno" / "over" ("slash" for years). "1/2" before a unit is "pol" / "půl" / "half a". A ratio starts with "jedna" for 1; the second number stands in the dative (1–20 and full tens in Slovak, up to 99 and full thousands in Czech). It needs a word such as "pomer", "mierka", "poměr", "měřítko", "ratio", "scale" in any case up to three words before it, or a thousands group after the colon. *Fallback:* the two numbers one after the other.

**Digit by digit**

| Slovak | Czech | English |
|---|---|---|
| `+421 900 000 000` → plus štyri dva jeden, deväť nula nula, nula nula nula, nula nula nula | `+420 600 000 000` → plus čtyři dva nula, šest nula nula, nula nula nula, nula nula nula | `07700 900123` → zero seven seven zero zero, nine zero zero one two three |
| `PSČ 811 01` → PSČ osem jeden jeden, nula jeden | `PSČ 110 00` → PSČ jedna jedna nula, nula nula | `room 007` → room zero zero seven |

*Rule:* a number that starts with 0, has at least 3 digits and is not a date, decimal or time; or starts with + and has at least 7 digits, has groups that are not thousands, follows "tel.", "PSČ", "IČO", "kód" or similar, or has 7 or more digits without spaces and does not end in 000. A comma marks a short pause between groups. *Limit:* a Czech phone number `602 123 456` without "tel." looks exactly like a number in the millions and is read as one.

**Roman numerals**

| Slovak | Czech | English |
|---|---|---|
| `Karol IV.` → Karol Štvrtý | `Karel IV.` → Karel Čtvrtý | `Henry VIII` → Henry the Eighth |
| `za Karola IV.` → za Karola Štvrtého † | `za Karla IV.` → za Karla Čtvrtého † | |
| `II. svetová vojna` → druhá svetová vojna | `Ludvík XIV.` → Ludvík Čtrnáctý | `World War II` → World War Two |

*Rule:* capitals that form a valid Roman number **and** have a full stop before a listed noun or after the name of a **listed ruler** in any case (Karol, Ľudovít, Ferdinand, Jozef …; Karel, Ludvík …), or follow a word such as "kapitola", "časť", "díl", "chapter", "part". *Fallback:* the letters stay as written ("CD", "MIX", the English "I"). The form follows the case of the name in the list. *Limit:* after a name that is not listed the letters stay as written, because "Peter V." is more often a pupil than a king.

**Abbreviations**

| Slovak | Czech | English |
|---|---|---|
| `napr. v škole` → napríklad v škole | `např. ve škole` → například ve škole | `e.g. at school` → for example at school |
| `atď.` → a tak ďalej | `atd.` → a tak dále | `etc.` → et cetera |
| `t. j.` → to jest | `tj.` → to jest | `i.e.` → that is |
| `tzv. priemyselná revolúcia` → takzvaná priemyselná revolúcia | `tzv. průmyslová revoluce` → takzvaná průmyslová revoluce | `approx.` → approximately |
| `učebňa č. 214` → učebňa číslo dvesto štrnásť | `učebna č. 214` → učebna číslo dvě stě čtrnáct | `No. 5` → number five |

M2 list, about 30 per language: the ones above and *cca, resp., a pod./apod., a i./aj., str., s., kap., obr., tab., ods., §, tis., mil., hod., min., pr. n. l./př. n. l., n. l., st./stol., sv., p., prof., tzn., mj., popř.*; English *Mr, Mrs, Dr, vs., p., pp., ch., fig., BC, AD*. "č." and "s." count only before a number. "tzv." copies the ending of the next adjective; *fallback* "takzvaný". An abbreviation that can end a sentence ("atď.", "a pod.") ends it when a capital letter follows; "napr.", "č.", "prof." never do. A single capital letter with a full stop ("R.U.R.", "J. Novák") never ends a sentence. Words made of capitals ("DNA", "EÚ") go to the engine unchanged.

**Signs, formulas and chemistry in running text**

| Slovak | Czech | English |
|---|---|---|
| `a² + b² = c²` → á na druhú plus bé na druhú rovná sa cé na druhú | `a² + b² = c²` → á na druhou plus bé na druhou rovná se cé na druhou | `a² + b² = c²` → a squared plus b squared equals c squared |
| `v = s / t` → vé rovná sa es lomeno té | `2 × 3 = 6` → dva krát tři rovná se šest | `v = s / t` → v equals s over t |
| `3 < 5` → tri je menšie ako päť | `3 < 5` → tři je menší než pět | `3 < 5` → three is less than five |
| `H₂O` → há dva ó | `H₂O` → há dva ó | `H₂O` → H two O |
| `CO₂` → cé ó dva | `CO₂` → cé ó dva | `CO₂` → C O two |

*Rule:* + − = × · ÷ / < > ≤ ≥ ≈ ± √ ² ³ are read only next to a number or a single letter; elsewhere they are silent. Single letters next to a sign get their letter names, otherwise "v" and "s" would sound like prepositions. A token of letters and digits is read letter by letter with numbers, which covers simple chemical formulas and codes ("A4" → "á štyri"). Digits may be written small or normal ("H2O"). *Fallback:* the sign is skipped. A piece in which nothing is spoken (a lone emoji) belongs to the sentence beside it; a block in which nothing is spoken gives no sentence. *Limits:* brackets, charges and formulas without a digit ("NaCl") are not treated specially.

**Maths blocks and code blocks.** A KaTeX formula is spoken as one word: "vzorec" / "vzorec" / "formula". Its source (`\frac{a}{b}`) read aloud is noise, and reading mathematics correctly is a project of its own in each language. One word tells the listener to look at the screen, and the sentence around it stays whole. Code blocks are skipped in silence: they stand between sentences and are not made for listening.

### 9.6 What M2 ships and what it does not

Rules alone cannot decline a language fully: that needs an analysis of the whole sentence. M2 ships a stated, tested subset.

| Shipped and tested | Left out, with what happens instead |
|---|---|
| every class of §9.5 in Slovak, Czech and English | other languages: no read-aloud |
| gender and case for nouns in the word list, or with a clear ending or preposition | other nouns: counting form or nominative; the wrong ending may be heard |
| masculine personal "dvaja, traja, štyria" for listed nouns and the endings -ovia, -telia | other persons: "dva", "tri" |
| minus and division in formulas (rows "minus – code" and "division") | `x-3` alone with a keyboard hyphen: a code. `od V.A. Nováka`: initials behind a preposition are read as a school class |
| ranges typed with a hyphen between spaces (`1939 - 1945`) | `3 - 5` meant as a calculation, without an equals sign: a range |
| scores after a sports word or two names with a dash; codes after "tel.", "PSČ", "IBAN" | other scores: range, minus or division; `č. 214 - 218`: a range |
| hours from 13 to 24 after "pred", "po", "do", "od" as times | `do 24 h` as a duration: read as a time |
| dates in the genitive or with a written month | numeric dates in other cases: genitive |
| cardinals up to 999 999 999 999, ordinals to 100. | above: digit by digit; ordinals: cardinal |
| "5-krát" → "päťkrát" / "pětkrát" | "3-izbový", "15-ročný", "90-te": number and word side by side ("tri izbový") |
| — | changing words around the number: "v 3" stays "v tri", not "vo"/"ve" |
| — | reading formulas from maths blocks; two languages in one sentence; names and foreign words |

**The rule for doubt:** use the form that sounds least wrong, keep every word, never stay silent about a number. A wrong ending is a small fault; a missing number is a serious one.

**Growing it:** a wrong form reported by a user becomes a fixture first, then a word-list entry or a rule.

### 9.7 Speed (PROPOSED)

| Measure | Budget on the reference PC |
|---|---|
| One block of 2,000 characters | under 5 ms (p95) |
| Before the first sound | the current block only; the rest of the note is expanded while reading |
| Word lists and rules in the program | under 500 KB for three languages |

## 10. Tests

### 10.1 Fixture format

One file per language: `tests/fixtures/spoken/{sk,cs,en}.json`. The map is written as pieces, so a person can read it, and the input and the expected text both follow from it.

```json
{
  "id": "sk-r2-03",
  "class": "date",
  "language": "sk",
  "input": "Projekt odovzdajte do 15. 3. 2025.",
  "spoken": "Projekt odovzdajte do pätnásteho marca dvetisíc dvadsaťpäť.",
  "map": [["Projekt odovzdajte do ", null], ["15. 3. 2025", "pätnásteho marca dvetisíc dvadsaťpäť"], [".", null]],
  "sentences": 1,
  "review": "heard"
}
```

`null` = spoken as written; `""` = skipped. The test first checks that the pieces add up to `input` and `spoken`.

| `review` | Meaning |
|---|---|
| `heard` | in round 2 the owner heard the written-out sentence and accepted the voices on this basis. **The wording itself was not checked form by form** |
| `unsure` | heard, but the author of the test doubted the form |
| `unchecked` | written for this specification, nobody has checked it |
| `native` | a native speaker has approved the wording |

**Rule for shipping:** a language ships only when every fixture is `native`. Slovak is reviewed by the owner; who reviews Czech is open (§8, choice 4). English forms are common ones; a fluent reader is enough (PROPOSED).

### 10.2 First list: the sentences of listening round 2

**Slovak**

| # | Input | Expected spoken text | Review |
|---|---|---|---|
| 1 | Nežná revolúcia sa začala v roku 1989. | Nežná revolúcia sa začala v roku tisíc deväťsto osemdesiatdeväť. | heard |
| 2 | Slovensko vstúpilo do Európskej únie v roku 2004. | Slovensko vstúpilo do Európskej únie v roku dvetisíc štyri. | heard |
| 3 | Projekt odovzdajte do 15. 3. 2025. | Projekt odovzdajte do pätnásteho marca dvetisíc dvadsaťpäť. | heard |
| 4 | 3. kapitola je o bunke. | Tretia kapitola je o bunke. | heard |
| 5 | 2. svetová vojna sa skončila v roku 1945. | Druhá svetová vojna sa skončila v roku tisíc deväťsto štyridsaťpäť. | heard |
| 6 | Skúška sa začína o 8:45. | Skúška sa začína o ôsmej štyridsaťpäť. | heard |
| 7 | Číslo pí je približne 3,14. | Číslo pí je približne tri celé štrnásť stotín. | **unsure** |
| 8 | Z testu potrebujete aspoň 25 % bodov. | Z testu potrebujete aspoň dvadsaťpäť percent bodov. | heard |
| 9 | Krajina má 1 250 000 obyvateľov. | Krajina má jeden milión dvestopäťdesiattisíc obyvateľov. | heard |
| 10 | Závažie má 5 kg a voda má teplotu 20 °C. | Závažie má päť kilogramov a voda má teplotu dvadsať stupňov Celzia. | heard |
| 11 | Na domácu úlohu prečítajte strany 12–18. | Na domácu úlohu prečítajte strany dvanásť až osemnásť. | heard |
| 12 | Učiteľka nám vysvetlila, ako funguje ľudské srdce. | unchanged | heard |

**Czech**

| # | Input | Expected spoken text | Review |
|---|---|---|---|
| 1 | Sametová revoluce začala v roce 1989. | Sametová revoluce začala v roce devatenáct set osmdesát devět. | heard |
| 2 | Česko vstoupilo do Evropské unie v roce 2004. | Česko vstoupilo do Evropské unie v roce dva tisíce čtyři. | heard |
| 3 | Projekt odevzdejte do 15. 3. 2025. | Projekt odevzdejte do patnáctého března dva tisíce dvacet pět. | heard |
| 4 | 3. kapitola je o buňce. | Třetí kapitola je o buňce. | heard |
| 5 | 2. světová válka skončila v roce 1945. | Druhá světová válka skončila v roce devatenáct set čtyřicet pět. | heard |
| 6 | Zkouška začíná v 8:45. | Zkouška začíná v osm čtyřicet pět. | heard |
| 7 | Číslo pí je přibližně 3,14. | Číslo pí je přibližně tři celé čtrnáct setin. | **unsure** |
| 8 | K testu potřebujete alespoň 25 % bodů. | K testu potřebujete alespoň dvacet pět procent bodů. | heard |
| 9 | Země má 1 250 000 obyvatel. | Země má jeden milion dvě stě padesát tisíc obyvatel. | heard |
| 10 | Závaží má 5 kg a voda má teplotu 20 °C. | Závaží má pět kilogramů a voda má teplotu dvacet stupňů Celsia. | heard |
| 11 | Za domácí úkol si přečtěte strany 12–18. | Za domácí úkol si přečtěte strany dvanáct až osmnáct. | heard |
| 12 | Paní učitelka nám vysvětlila, jak funguje lidské srdce. | unchanged | heard |

**Also in the first list, all `unchecked`:** every example of §9.5, the collision table included (for the two lines with an alternative, the form in the rules until the owner chooses); and the sentences of round 1 that contain numbers:

| Input | Expected spoken text |
|---|---|
| Domáca úloha z matematiky: vyriešte príklady 3 až 7 na strane 42 do štvrtka 15. októbra. | Domáca úloha z matematiky: vyriešte príklady tri až sedem na strane štyridsaťdva do štvrtka pätnásteho októbra. |
| Rýchlosť vypočítame ako dráhu delenú časom, teda v = s / t; pri dráhe 120 km a čase 1,5 hodiny je to 80 km/h. | Rýchlosť vypočítame ako dráhu delenú časom, teda vé rovná sa es lomeno té; pri dráhe sto dvadsať kilometrov a čase jedna celá päť desatín hodiny je to osemdesiat kilometrov za hodinu. |
| Domácí úkol z matematiky: vyřešte příklady 3 až 7 na straně 42 do čtvrtka 15. října. | Domácí úkol z matematiky: vyřešte příklady tři až sedm na straně čtyřicet dva do čtvrtka patnáctého října. |
| Karel Čapek napsal v roce 1920 drama R.U.R., ve kterém poprvé zaznělo slovo robot. | Karel Čapek napsal v roce devatenáct set dvacet drama R.U.R., ve kterém poprvé zaznělo slovo robot. |
| Maths homework: solve exercises 3 to 7 on page 42 by Thursday, 15 October. | Maths homework: solve exercises three to seven on page forty-two by Thursday, the fifteenth of October. |
| Speed is distance divided by time; for 120 km in 1.5 hours that is 80 km/h. | Speed is distance divided by time; for one hundred and twenty kilometres in one point five hours that is eighty kilometres per hour. |

### 10.3 Property tests (generated text, every language)

| Property | Meaning |
|---|---|
| Full cover | the original pieces of the map joined equal the input, for any text at all, also broken or mixed text |
| No lost word | every word outside a changed segment is spoken unchanged and in order; a segment that contains a letter or digit never becomes empty, except the listed skips (§5.4) |
| No number left | the spoken text contains no character that Unicode counts as a number |
| Unchanged | text without numbers, signs and listed abbreviations comes back exactly as it was |
| Stable | expanding the spoken text again changes nothing |
| Never fails | no input causes a crash or an endless loop; very long digit strings included |

**With the engines:** a test double records what `tabula-speech` receives; the fixture note with all classes is read through both engines' paths and no number character arrives. By ear: the round 2 sentences once per voice and engine version.

## 11. What changes in the plan

| Item | Change |
|---|---|
| Workstream | **P11** (new): expansion layer, Opus, `crates/tabula-core/src/spoken`, `tests/fixtures/spoken`. **P10**: two engines, language packs, playback; needs the P11 interface first |
| Acceptance | (1) every fixture passes and is `native` for each shipped language; (2) the note with all number forms is read by every voice and no digit reaches an engine; (3) each pack downloads, continues after an interruption, verifies, works offline, and is removed without breaking another pack; (4) a wrong hash and a file larger than stated are refused; (5) the marked sentence is right in a note full of expansions; (6) no button without a language that meets §3.4; (7) no note text on the network; (8) memory reported while reading and after release; (9) the fallback of §5.2 applied and named for any target without an engine |
| Effort (ESTIMATE) | in the plan's units: M2 from about 56 to about **64 M** tokens: +3 Sonnet, +3 Opus implementer, +2 Opus QA. Most of it is the expansion; the rest is the second engine and the packs |

**Still to do elsewhere:** `PROVENANCE` entries for the module, engines and voices when they are added.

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
23. No longer used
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
41. <https://huggingface.co/mmmhusto/Regulus/raw/main/README.md>
42. <https://huggingface.co/rhasspy/piper-voices/raw/main/cs/cs_CZ/kasandra/medium/MODEL_CARD> and <https://huggingface.co/api/models/ondrazarici/kasandra?blobs=true>
43. <https://github.com/ondrazarici/Adel-female-hlas-pro-piper>
44. <https://huggingface.co/coqui/XTTS-v2/raw/main/LICENSE.txt> and <https://huggingface.co/SWivid/F5-TTS/raw/main/README.md>
45. <https://raw.githubusercontent.com/savoirfairelinux/num2words/master/num2words/lang_SK.py>
46. <https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases>
