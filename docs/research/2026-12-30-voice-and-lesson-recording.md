# Voice: dictating notes and recording a lesson

Status: research only, corrected after the [independent review](../reviews/2026-12-30-voice-research.md) of 2026-12-30. Nothing implemented, no model run or downloaded, no paid test. **Not legal advice**: section 5 describes texts we read; a lawyer must confirm every conclusion drawn from them. Related: [AI_AND_COSTS](../specs/AI_AND_COSTS.md), [AI_STUDY_TOOLS](../specs/AI_STUDY_TOOLS.md) ("TOOLS"), [PRIVACY](../specs/PRIVACY.md), [READ_ALOUD](../specs/READ_ALOUD.md), [DATA_MODEL](../specs/DATA_MODEL.md), [SYNC_CONTRACT](../specs/SYNC_CONTRACT.md), [EDITOR](../specs/EDITOR.md).

Labels: **VERIFIED** (page, file or law text read on 2026-12-30; number in brackets = source list at the end), **SECONDARY** (a search summary or a third party's statement), **ESTIMATE** (our arithmetic or judgement), **UNVERIFIED**, **PROPOSED** (design). US$ unless marked €; €1 = $1.0662 as in AI_AND_COSTS. "WER" is word error rate: wrong, missing and added words per 100 spoken words; lower is better.

## Owner's decision, 2026-12-30

**This decision replaces the recommendations below; the legal parts of this report are now background information, not a gate.** The owner decided ([DECISIONS](../DECISIONS.md), last two rows): **dictation has no restrictions**, so no time cap, no forced stop, no extra gate or warning ("No restrictions will be given for dictation just to protect someone privacy … Everything can be misused but that is up to the user not the tool"). **Lesson recording is built, for Ultra only.** Before the first use the student accepts a short text, translated into all 13 languages: they have the approval of everyone recorded for the lesson and its content, and Tabula is a tool whose authors and contributors are not responsible for misuse. The sound is not kept after the transcript is done. The transcript stays viewable and goes to the AI, which writes the summary and the school notes from a core prompt. Replaced by this: the dictation limits of 3.4, ways A, B and C, decisions L1 to L8, the 7-day storage of sound, the safeguards of 5.8, the gates in section 9 and every monthly number of lessons. **Correction of 2026-12-31: there is no limit per feature.** Lesson notes draw from the student's one AI allowance, and the student sees the cost and what is left before each note. The sums in 4.3 remain only as information for sizing the allowance: on the Normal model a 45-minute lesson usually uses about **207,000 units**, a 60-minute one about 253,000, a 90-minute one about 346,000, of the 12,000,000 the owner decided on 2026-12-31 (ESTIMATE). For 60 minutes the preview says "up to 302,750". **What is built is specified in [VOICE](../specs/VOICE.md).** The findings on engines, quality, sizes and costs still hold.

## For the owner

**Safe to build now**

- **Dictating your own voice**, free, on the computer, in Slovak and Czech. It needs built-in limits, because a student could also point it at the teacher (3.4). We can make that awkward and visible. We cannot prevent it.
- A listening test with adults who agreed to be recorded. Nobody has measured our exact model file, and nobody has published results from a real classroom.
- Two reserved names in the note format, before the notes milestone freezes it (7.2).

**Must wait for a lawyer**

- Recording a lesson, its transcript, and AI notes made from it. Slovak law generally asks for permission to record a person. We found no court ruling and no official statement about lessons.
- Before dictation goes public, ask the same lawyer one short question about it (question 2 in 5.9).

**The central tension.** Tabula is made for school students, and most of them are under 18. The simplest rule, "adults only", shuts out most of the people the feature is meant for, and it does not make recording lawful by itself: the permission of the people recorded is a separate question. Opening it to younger students needs more legal work, and part of the answer does not depend on us: the AI provider's contract, the teacher, the classmates, the school.

| Way | Who gets it | What it costs | What you gain or lose |
|---|---|---|---|
| **A. Not at all** | nobody; dictation stays | nothing more | no legal risk from recording; Ultra loses a strong feature |
| **B. Adults only** | university students and a few in the final school year. The "I am 18" tick is only their word, and classmates may still be minors | lawyer's fee (get a quote; UNVERIFIED), an impact assessment, building it (roughly the work of read-aloud, ESTIMATE), about **$0.50 per student and month** at 15 lessons | smallest version that can be tested for real; **most school students are left out**, and Ultra must not be advertised to them with it |
| **C. Younger students too, with consent steps**, only if the lawyer approves | in principle everyone of secondary-school age | everything in B, plus a parental-consent flow with proof and withdrawal, support by hand, more legal work per country, and possibly another AI provider or none | reaches the real audience; most work, highest risk; may turn out not to be allowed |

**Recommendation:** build dictation now, ask the lawyer once with the full list, and decide between A, B and C with the answers. If you want to reach school students early, ask first about a fourth, smaller form of C: **recording and transcript on the computer only, with nothing sent to any server and no AI** (5.5).

## 1. Answer in short

1. **One engine for both features: `sherpa-onnx`**, already planned for read-aloud, with the **Parakeet Ultra** model (25 European languages). It runs on the student's computer, without a cloud. **Download about 672 MB** as plain files; the 488 MB often quoted is a packed archive, which our rules do not allow the app to unpack.
2. **Quality:** the maker, Moondream, reports 7.0 wrong words per 100 in Slovak and 10.0 in Czech. Those are **the maker's figures for the full model on a graphics card, with read sentences**. **The quality of the compressed file we would ship is unmeasured**, and so is any classroom.
3. **The sound never needs to leave the computer.** Only the transcript text goes to the AI that writes the notes, after the student has seen it.
4. **Cost:** about **3 cents per 45-minute lesson**, estimated (structuring only). With cloud transcription about 23 cents.
5. **Limit for Ultra:** **15 lessons a month** (a lesson over 60 minutes counts as two). By our estimate that fits beside typical use of the other tools; if every answer were as long as allowed, it would go over by about 5% (4.3).
6. **Mistral's cloud transcription should not be used today.** All its current models for Slovak and Czech are public previews; its terms allow training on data sent to previews, whatever setting is chosen. The model that writes the notes, Mistral Large 4, is a finished one (VERIFIED [61]), so this problem does not touch it.
7. **The legal question is the real gate for recording.** Dictating one's **own** voice raises far fewer questions, but not none: dictation can be misused to transcribe a teacher.

## 2. Decisions for the owner

### 2.1 Legal decisions (first, separate)

| # | Decision | Recommendation | Alternative | If you do not decide |
|---|---|---|---|---|
| L1 | **Does a lawyer for data protection, personality rights and copyright (Slovak and Czech) answer 5.9 before lesson recording ships?** | **Yes. Do not ship recording without it.** Building and testing with consenting adults can start | Ship with safeguards only and accept the risk | Dictation continues, lesson recording stays switched off |
| L2 | **Who may use lesson recording?** Ways A, B, C above | B first, C if the lawyer finds a workable way. **Know what B means: most school students cannot use it.** It also answers the open choice 7 of TOOLS for this one feature (no confirmation, no AI notes) | A; or on-device-only for everyone (5.5) | A |
| L3 | **Is permission a real step or only a hint?** | A real step before each recording: "The teacher allowed it" and "Everyone who can be heard was asked, and nobody objected". Provisional: the lawyer may say that every person must actively agree. It never replaces the school's rules | A reminder without confirmation | Real step |
| L4 | **May lesson sound ever go to a cloud model?** | **No**, not in the first release | Later, only with a finished model, no training, zero retention, EU processing, a signed agreement and a finished impact assessment | No |
| L5 | **Is the sound synced to Tabula's cloud?** | **No.** This narrows your wish that "everything … syncs": transcript and notes sync, the sound stays on the computer that recorded it | Opt-in sync of sound | Not synced |
| L6 | **What happens to the sound after transcription?** | Deleted **7 days** after the student has accepted the transcript, with "Delete now" and "Keep" | Delete at once (nothing can be checked), or keep until deleted | 7 days |
| L7 | **In which countries?** | Slovakia and Czechia after the lawyer's answer; others only after a check each. **Germany stays off**: recording itself can be a crime there | Everywhere at once | Slovakia and Czechia only |
| L8 | **Dictation: accept the limits of 3.4?** | Yes: 3 minutes per press, visible sign, nothing in the background, no sound kept | No time limit: more comfortable, but then it is a free lesson transcriber without any safeguard | The limits apply |

### 2.2 Product decisions

| # | Decision | Recommendation | Alternative |
|---|---|---|---|
| P1 | Dictation: which plan? | **Free on every plan**, no monthly cap, each session short (L8) | — |
| P2 | Lesson recording and the on-device transcript: which plan? | Your decision names the whole feature as Ultra. **Keep that until the lawyer has answered.** Later consider recording + transcript free and only the AI notes Ultra: it costs us nothing per lesson. But a free version spreads recording to many more, younger users | All of it Ultra for good |
| P3 | Ultra limit (**withdrawn, 2026-12-31**: one allowance, no count) | **15 lessons a month; up to 60 minutes counts one, 61–90 minutes counts two; inside the 9M units** | 13 lessons: fits beside typical use even if every answer has the maximum length (4.3) |
| P4 | "Smarter" for lesson notes? | **No in the first release.** It is processed in the US or worldwide, so classmates' words would leave the EU (4.4) | Allow it with a clear warning, after the lawyer has looked at transfers |
| P5 | One speech model or two? | One (Parakeet Ultra) for dictation and lessons | A second, true live model; much worse in Slovak and Czech (3.2) |
| P6 | Languages without a Parakeet model (Serbian, Japanese, Simplified Chinese) | Say "not available in this language yet"; look at Whisper later | Whisper as a second engine now |
| P7 | Mark who is speaking (teacher or student)? | Not in the first release | Include it, with the privacy questions of 3.5 |

## 3. Speech to text on the device

### 3.1 The engines

| Engine or model | Slovak and Czech | Size | Live or after | Punctuation | Licence: code / model | Verdict |
|---|---|---|---|---|---|---|
| **Parakeet Ultra** on `sherpa-onnx` | both | **671.7 MB** as plain files [62] | after; "simulated live" possible [4] | yes [1] | Apache-2.0 [7] / CC BY 4.0 [2] | **recommended** |
| Parakeet v3 (the original by NVIDIA) | both | about 672 MB as plain files [62] | same | yes [1] | same / CC BY 4.0 [1] | fallback |
| Parakeet Redux (small) | both | about 235 MB as plain files in the smallest form [62] | same | yes | same / CC BY 4.0 [3] | "small pack" candidate; weaker in noise |
| Nemotron 3.5 ASR streaming | both, "broad coverage" group | 475.3 MB as an archive [5]; plain files larger, UNVERIFIED | **true live** | yes [6] | same / OpenMDW 1.1, commercial use stated [6] | too many errors in Slovak and Czech |
| Whisper on `whisper.cpp` | both | 190 MB (small, compressed) to 574 MB (large-v3-turbo, compressed) [9] | after; the live example re-reads the sound every half second [8] | yes (UNVERIFIED for Slovak) | MIT [8] / MIT or Apache-2.0 on the model cards [9] | second choice; needed only for languages Parakeet lacks |
| Whisper large-v3-turbo tuned on the Slovak parliament | Slovak only | 3,236 MB as published [10]; must be converted | after | UNVERIFIED | MIT [10] | **the challenger for Slovak**, see 3.2 |
| `faster-whisper` | as Whisper | as Whisper | after | as Whisper | Needs Python [11] | does not fit a Rust app |
| Canary 1B v2 | both (Czech 7.86 on FLEURS) | about 1B parameters | after | yes | CC BY 4.0 [12] | good quality; no 1B v2 package found in the `sherpa-onnx` list [5] |
| Moonshine (streaming medium) | no, English only on the card read [9] | — | live | — | MIT | no |
| Cohere Transcribe 2.0 | no: 14 languages, neither among them [13] | — | after | — | Apache-2.0 | no |
| Vosk | **no Slovak**; one small Czech model with 21.29 WER [14] | 44 MB | live | UNVERIFIED | — / MIT (Czech model) | no |

All VERIFIED unless marked. `sherpa-onnx` publishes ready libraries for Windows ARM64, macOS ARM64 and others in the 2.0.x series [5], and its Rust crate 2.0.4 is Apache-2.0 [7], the same version READ_ALOUD uses.

**Languages of the app (13):** Parakeet covers English, Slovak, Czech, German, French, Hungarian, Polish, Romanian and Ukrainian. It does **not** list Serbian (both scripts), Japanese or Chinese [1].

### 3.2 Quality in Slovak and Czech

WER on **FLEURS**, a public set of read sentences. **The Parakeet rows are the makers' own figures for the full models on a graphics card. Our compressed file is unmeasured.** Rows from different sources use different text clean-up, so differences of one or two points mean nothing.

| Model | Slovak | Czech | Source |
|---|---|---|---|
| Parakeet Ultra, **full model, maker's figures** | 7.03 | 9.97 | [2] |
| Parakeet Ultra, **compressed file we would ship** | **not measured** | **not measured** | — |
| Parakeet Redux, maker's figures | 7.26 | 10.25 | [3] |
| Parakeet v3, measured by the authors of Ultra | 9.46 | 10.85 | [2] |
| Parakeet v3, NVIDIA's own card | 8.82 | 11.01 | [1] |
| Nemotron streaming, live, slowest to fastest setting | 21.28–25.08 | 20.41–24.18 | [6] |
| Whisper small | 33.3 | 37.6 | [15] |
| Whisper medium | 17.3 | 21.3 | [15] |
| Whisper large-v2 | 11.7 | 13.3 | [15] |
| Whisper large-v3-turbo tuned for Slovak | 6.4 (10.7 before tuning) | — | [10] |

What to keep in mind:

- **Reading aloud is the easy case.** The same Slovak Whisper scores 6.4 on FLEURS but **13.2** on Common Voice, and the untuned model 31.7 (VERIFIED [10]). A teacher who walks around, uses technical terms and is interrupted is harder still.
- **Noise.** For Parakeet v3, added noise raises the average error from 6.3 (clean) to 7.1 (10 dB), 8.2 (5 dB) and 11.7 (0 dB, noise as loud as speech) (VERIFIED [1]). Ultra improves this; the small Redux is worse than the original in noise: 9.04 against 6.72 (VERIFIED [3]).
- **No published measurement of Slovak or Czech lessons with a laptop microphone was found.** ESTIMATE: 15–30 wrong words per 100 at a desk near the front, worse at the back. This is a guess that only a test can replace.
- **Compression costs something.** The 7.0 and 10.0 come from Moondream, which trained the model further from NVIDIA's v3, with its own software on a graphics card (VERIFIED [2]). The file for `sherpa-onnx` is a compressed conversion by a third party. A hint of the loss: on English test sentences the same maker measures the original v3 at 1.52 and its compressed form in `sherpa-onnx` at 1.97 (VERIFIED [3]). For Slovak and Czech nobody has published it.

**What this means for Tabula.** If the listening test confirms the direction, the transcript will be good enough to search and to make notes from, not good enough to quote. The screen must never present it as word-for-word truth. Names, numbers, formulas and foreign terms are where errors hurt most.

### 3.3 Speed, memory, battery

| Fact | Status |
|---|---|
| Parakeet v3, compressed, 2 threads: a 334-second file took 9.4 s, about 36 times faster than real time; processor not named | VERIFIED [4] |
| MacBook Air M2, processor only: 28 times faster than real time on `sherpa-onnx` | VERIFIED [3] |
| A desktop processor from 2014 (i7-4790): about 17 times faster | SECONDARY (search summary of a community project) |
| Whisper small on a fast desktop processor (i7-12700K): 1 GB of memory with `whisper.cpp` | VERIFIED [11] |
| NVIDIA asks for at least 2 GB of memory for the original Parakeet model | VERIFIED [1] |

**A 45-minute lesson therefore needs roughly 2 to 5 minutes of computing** on a normal laptop (ESTIMATE; 45 ÷ 28 = 1.6 minutes, 45 ÷ 17 = 2.6, plus a margin for slow or hot machines). Memory for the compressed model: about 1 GB (ESTIMATE). Battery drain is UNVERIFIED for every engine.

**Design (PROPOSED):** during the lesson only record, which costs almost nothing. Transcribe afterwards, in pieces, with pause and resume, and wait for mains power if the battery is low. The model's own limit does not matter, because a voice detector (Silero, 0.6 MB [5]) cuts the recording into short pieces at pauses.

### 3.4 Dictation: the student's own voice

True live models are too weak in Slovak and Czech (3.2). `sherpa-onnx` shows another way: a voice detector plus the strong model that re-reads the current sentence as it grows (VERIFIED as an example, [4]). Text appears about a second behind the voice and settles at each pause (ESTIMATE).

**The honest problem.** Dictation turns speech near the microphone into text. It cannot tell whose speech. If it were unlimited and quiet, a student could start it, let the teacher talk, and have a lesson transcript without permission step, age gate or deletion rule: every safeguard of 5.8 would be bypassed. Whether live transcription that keeps no sound is a "sound recording" in the sense of the Slovak Civil Code is itself open (question 2 in 5.9).

**What makes it "my own voice" in practice (PROPOSED, all part of the first release)**

| Limit | Rule |
|---|---|
| Deliberate start | a button or shortcut for each session. Holding the key is possible, never required, so students who cannot hold a key are not shut out |
| **Short sessions** | **at most 3 minutes**, then it stops and needs a new press. A soft sign appears 15 s before. Ends after 10 s of silence |
| Visible | a coloured microphone sign with running time in the window, larger than the cursor, plus a sound at start and end. It cannot be switched off |
| Never in the background | stops when the window loses focus or is minimised, and when the screen locks. No start from the tray, no schedule |
| No sound kept | sound is only in memory, never on disk, never sent. There is no playback and no "transcribe a file" function |
| Notice at first use | "Dictation is for your own voice. To record other people, you need their permission." Repeated when a session reaches the 3-minute end several times in a row |
| Kept apart | no lesson link, no speakers, no time marks and no AI notes from "a dictation". Selected note text can still be used with the ordinary AI tools |

**What cannot be prevented.** A determined student can press the button again every 3 minutes. The app cannot recognise the teacher, and it should not: telling voices apart by person would mean storing voice profiles, which is worse. Windows' own voice typing and many phone apps do the same without limits, and Tabula is open source, so a changed copy can remove ours. The limits make lesson transcription unattractive and visible, and they show that the feature is not offered for it. They are not a guarantee, and we must not claim one.

| Topic | PROPOSED behaviour |
|---|---|
| Live text | grey, as a layer over the page; it enters the note only when the sentence is final, as **one undo step per sentence**. Unfinished text is never saved or synced |
| Punctuation, capitals | from the model. Spoken commands: only "new line" and "new paragraph", off by default |
| Correction | uncertain words get a dotted underline if the engine gives usable confidence (UNVERIFIED for this model); the student types over them |
| Subject words | a list from the subject's notes could steer the recognition; support for this model is UNVERIFIED |
| Price | free, no account, no age question, no network after the model download |

Numbers and formulas: dictating "x squared" stays words in the first release.

### 3.5 Who is speaking (teacher or students)

`sherpa-onnx` includes speaker separation: a 7.0 MB segmentation model plus a voice-comparison model of 28–40 MB (VERIFIED [16]; the segmentation model is MIT, the 3D-Speaker project Apache-2.0). It yields "speaker 1, speaker 2", not names. Quality in a classroom is UNVERIFIED, and distant students will often be missed.

It also raises the privacy level. The European data-protection board says voice data is inherently biometric personal data, and that processing it **to identify a person uniquely** falls under the strict rules for special categories (VERIFIED [30]). Separating anonymous speakers inside one file is less than that, but where the line runs is a question for the lawyer. **Never** store voice profiles, never recognise a teacher across lessons. Leave this out of the first release.

### 3.6 The systems' own speech recognition

| Route | Findings | Use it? |
|---|---|---|
| Windows voice typing (Win+H) | lists Slovak and Czech; "powered by Azure Speech services", so the sound goes to Microsoft (VERIFIED [17]) | It works in any text field anyway. We do not offer it, because it is not on the device |
| Windows speech API (WinRT) | free dictation is done by a remote web service and needs "Online speech recognition" switched on; tuned for short phrases (VERIFIED [18]) | no |
| Windows AI speech recognition (new, on the device) | experimental, not for production, needs an MSIX package (VERIFIED [19]); languages UNVERIFIED | look again later |
| Apple dictation | Slovak and Czech are dictation languages, but **not** in the on-device list, on iOS and macOS alike (VERIFIED [20][21]) | no: sound would go to Apple |
| Apple `SFSpeechRecognizer` | network-based by default, plan for one minute of sound, daily limits, heavy on the battery (VERIFIED [22]) | no |
| Apple `DictationTranscriber` (new) | does not support languages that need the network (VERIFIED [23]); so probably no Slovak or Czech, UNVERIFIED on a device | no |
| Browser `SpeechRecognition` | Edge's on-device version is in preview builds only, with six languages, neither Slovak nor Czech (VERIFIED [24]). Whether it exists in WebView2 or WKWebView, and where it sends sound, is UNVERIFIED | **no; keep it unused** |

**What this means for Tabula.** No system route gives private Slovak and Czech recognition. Our own model is the only honest way to say "nothing leaves your computer". It is also an advantage: Goodnotes' on-device transcription does **not** include Slovak or Czech, only its cloud version does (VERIFIED [25]).

### 3.7 The speech pack

As in READ_ALOUD §5.3: plain files, fixed sizes and hashes in the manifest, from our own release, no archive unpacked in the app. **So the sizes that count are those of the plain files.**

| Pack | Plain files = our download | As a packed archive | Licence | Where it is today (listed, not downloaded) |
|---|---|---|---|---|
| **Parakeet Ultra**, compressed (int8) | **671.7 MB**: encoder 653.3, decoder 11.8, joiner 6.4, word lists 0.2 (VERIFIED [62]) | 487.8 MB [5] | CC BY 4.0: name NVIDIA and Moondream, link the licence, state changes | `huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-ultra-int8` |
| Parakeet v3, compressed (int8) | about 672 MB (same three files) (VERIFIED [62]) | 488.1 MB [5] | CC BY 4.0 | `huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8` |
| Parakeet Redux, smallest | about 235 MB (VERIFIED [62]) | 178.4 MB [5] | CC BY 4.0 | `huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-redux-int2` |
| Silero voice detector | 0.6 MB [5] | — | MIT (VERIFIED [63]) | release folder `asr-models` of `sherpa-onnx`, file `silero_vad.onnx` |

One pack serves all covered languages. READ_ALOUD caps a file at 200 MB and a pack at 400 MB: **one 653 MB file needs an exception**, or must be split into parts that the app joins and then checks as a whole. The download card must say "about 670 MB". The converted files were made by a third party and published on 2026-12-25 and 2026-12-26 [5]: pin the exact hashes and test before trusting them.

## 4. Speech to text in the cloud (comparison)

### 4.1 Mistral

| Fact | Status |
|---|---|
| Voxtral Mini Transcribe $0.0035 a minute, Voxtral Small Transcribe $0.004, live version $0.008; EU processing +10% for supported models | VERIFIED [26] |
| Both file models list Slovak and Czech among 54 languages, with speaker separation; files up to 2 GB; times per segment only, not per word | VERIFIED [27][28] |
| Error rates for Slovak or Czech | not published; UNVERIFIED |
| Versions 3.0 and 3.1 are both **"Public Preview"**; version 2 is deprecated since 2026-10-31 | VERIFIED [28][29] |
| The only finished one, Voxtral Small 25.07, was announced for eight main languages without Slovak or Czech and for up to 30 minutes of sound | VERIFIED [31] |
| **Terms (effective 2026-09-25): data sent to preview models may be used for training; opt-outs and zero retention do not apply to them; they are for testing** | VERIFIED [32] |
| **Terms: a customer may not include personal information of children under 13 "or the applicable age of digital consent"** (16 in Slovakia, 15 in Czechia), nor let minors use the products without parental consent | VERIFIED [32] |
| Zero retention covers transcription, but must be approved and excludes preview models | VERIFIED [33] |
| Whether the EU endpoint serves these models | UNVERIFIED; Mistral says to check the list per region [34] |

**What this means for Tabula.** Two separate blocks. First, today no Mistral transcription model for Slovak and Czech should be used for real people's voices (our judgement: the terms allow use, but also training on it). Second, even a finished model may not receive the voices of classmates below the age of digital consent, and the app cannot know who speaks. The second rule also covers the **transcript** we send for structuring if it contains such children's data. That is one reason for the age question in 5.5, and why 6.2 removes names before sending. An age gate for the user does not solve it: classmates can be younger.

### 4.2 Other providers (prices only; terms, Slovak quality and EU processing not checked)

| Provider | Per hour | 45 minutes |
|---|---|---|
| Soniox, file | about $0.10 | $0.08 |
| Azure batch, West Europe | $0.18 | $0.14 |
| ElevenLabs Scribe v3 | $0.20 | $0.15 |
| Voxtral Mini / Small, EU | $0.23 / $0.26 | $0.17 / $0.20 |
| Azure fast transcription | $0.36 (promotion $0.10) | $0.27 |
| Google Cloud, standard, first tier | $0.96 | $0.72 |

Prices VERIFIED [35]. None is needed, because the device does the work for free.

### 4.3 Cost per lesson and the monthly limit

ESTIMATE; rules from AI_AND_COSTS §2 (2.5 tokens a word, 800 tokens of instructions, 2,000 of reasoning) and TOOLS §3 (Large 4 in the EU: $0.77 / $2.31 per million, weights 5 / 14).

| Step | 45 minutes | 60 minutes | 90 minutes |
|---|---|---|---|
| Words at 130 a minute | 5,850 | 7,800 | 11,700 |
| Words as tokens (× 2.5) | 14,625 | 19,500 | 29,250 |
| Times and segment numbers | 2,000 | 2,667 | 4,000 |
| Instructions 800 + subject context 1,500 | 2,300 | 2,300 | 2,300 |
| **Input, rounded** | **19,000** | **24,500** | **35,600** |
| Output with reasoning (limit 12,000) | 8,000 | 9,300 | 12,000 |
| **Units:** input × 5 + output × 14 | 95,000 + 112,000 = **207,000** | 122,500 + 130,200 = **253,000** | 178,000 + 168,000 = **346,000** |
| **Cost** | $0.0146 + $0.0185 = **$0.033** | $0.0189 + $0.0215 = **$0.040** | $0.0274 + $0.0277 = **$0.055** |
| Voxtral Small in the EU, if ever used ($0.0044 a minute) | $0.198 = 1,200,000 units | $0.264 = 1,600,000 | $0.396 = 2,400,000 |
| Total with cloud transcription | **$0.231**, 1.41M units | $0.304, 1.85M | $0.451, 2.75M |

**What fits into the 9,000,000 units?** Typical Ultra use of the other tools is 5,100,000 (TOOLS §9), so **3,900,000 are left for lessons**.

| Lessons a month | Units for lessons | With typical use | Fits? |
|---|---|---|---|
| 20 × 45 min (earlier proposal) | 20 × 207,000 = 4,140,000 | 9,240,000 | **no** |
| 20 × 90 min (earlier proposal) | 20 × 346,000 = 6,920,000 | 12,020,000 | **no** |
| 18 × 45 min | 3,726,000 | 8,826,000 | just |
| **15 × 45 min** | **3,105,000** | **8,205,000** | **yes** |
| 15 × 60 min, **estimated maximum** (9,300 output tokens each) | 15 × 253,000 = 3,795,000 | 8,895,000 | yes |
| 15 × 60 min, **every answer at the 12,000-token cap** | 15 × (122,500 + 168,000) = 4,357,500 | **9,457,500** | **no, over by 457,500 (5%)** |
| 13 × 60 min, every answer at the cap | 13 × 290,500 = 3,776,500 | 8,876,500 | yes |
| 7 × 90 min (counting two each) | 2,422,000 | 7,522,000 | yes |

**Limit to set (PROPOSED): 15 lessons a month. Up to 60 minutes counts one, 61 to 90 minutes counts two, longer is not accepted.** The estimated maximum, 15 lessons of 60 minutes, comes to about 8.9M with typical use. That is an estimate, not a guarantee: with every answer at the output cap the sum is **9.46M, above the allowance**. We accept this, because long answers every time are unlikely and nobody is charged more: the balance simply ends earlier, and the app says so before sending. A limit that always fits would be 13. The 15 do not fit beside **heavy** use, which reaches 9M by itself: the common balance and the preview before sending decide then, as with every other tool.

| Share of our income | 15 × 45 min, $0.50 = €0.47 | 15 × 60 min, $0.61 = €0.57 |
|---|---|---|
| Monthly plan, lower net €5.79 | 8% | 10% |
| Yearly plan, lower net €3.76 | 12% | 15% |

This is not extra money on top of the known ceiling, because lessons use the same 9M units. A student with 25 or more lessons a week cannot record everything; that is intended, also for privacy. If cloud transcription ever came, three lessons with it would use about 4.2M units, more than the 3.9M left.

The output cap means a 90-minute lecture gets relatively shorter notes. Two requests would cost more but may be better; test it.

### 4.4 "Smarter" would send transcripts out of the EU

The Smarter tier runs on Claude Sonnet, processed in the US or worldwide, or on GPT, with EU processing only if our account qualifies (TOOLS §3.1). A lesson transcript holds the words of a teacher and of classmates who never dealt with us. **PROPOSED: no Smarter for lesson notes in the first release**; the switch is shown disabled with "Lesson notes are made in the EU only", and the server refuses it. The same must hold if a student selects the transcript as source for another tool.

For the record, it would cost about 1.04M units ($0.15) for 45 minutes, counting 30% more tokens, so only three would fit beside typical use.

## 5. Law and privacy of recording a lesson

**Not legal advice.** Laws are given in our own words from the texts read on 2026-12-30: Slovak law on slov-lex, Czech law in the official collection e-Sbírka, EU law on EUR-Lex.

### 5.1 The five points the owner must know

1. **Slovakia: the text asks for permission.** Sound recordings of a person, or of their expressions of a personal nature, may be made *or used* only with that person's permission. Exceptions: official purposes under a law; science, art and news, used appropriately and not against the person's legitimate interests. Study notes are not on the list (Civil Code §§ 11–13, VERIFIED [36]). The person can demand that it stops, removal, satisfaction, and in serious cases money. **How this applies to lessons is unsettled; no ruling was found.**
2. **It can become a crime.** Slovak Criminal Code § 377 needs three things together: unauthorised recording of words not spoken in public; giving the recording to a third party **or using it in another way**; and serious harm to someone's rights. The basic form carries up to two years, aggravated forms three and five (VERIFIED [37]). **In Germany recording alone is enough** if the words were not public: up to three years or a fine, and the attempt is punishable (§ 201, VERIFIED [38]).
3. **The GDPR and Tabula.** Purely personal or household activity is outside the GDPR (Art. 2(2)(c)). Recital 18 adds that the regulation does apply to "controllers or processors which provide the means" for such processing (VERIFIED [39]). **That does not catch everyone who writes software:** first one must be a controller or a processor. If everything stays on the student's computer, we probably are neither. **If transcripts are stored on or pass through our server, we very likely have GDPR duties**, as controller or as processor; which one is for the lawyer.
4. **The AI provider's contract is stricter than the law.** Mistral forbids personal information of children below the age of digital consent, and its transcription models are previews (4.1).
5. **School rules come first in practice.** In Slovak primary schools and the first four years of eight-year grammar schools, pupils may not use a phone "or similar personal electronic communication device" in class; from year four on, only for learning purposes the law describes or when the subject's teacher allows it. Devices owned or managed by the school are exempt (School Act § 151a, VERIFIED [40]). Other secondary schools may set rules in their school order. Whether a private laptop counts is open.

### 5.2 Slovakia in detail

| Topic | Finding |
|---|---|
| Does § 12 cover a lesson? | **Unsettled. No court decision and no official statement about lessons was found.** The wording points to permission. It covers recordings about a person **or** about their personal expressions, so even if a teacher's explanation were no "personal expression", the first half could still apply |
| The opposite view | One personal blog from 2016, whose author calls it a subjective view, thinks recording for study is no violation [42]. It is not a legal source. It leans on Constitutional Court ruling II. ÚS 44/00, which according to an article concerned municipal police officers doing official work **in public** [41]. **We could not reach the ruling's text: UNVERIFIED.** A lesson is not a public place, and classmates are not officials |
| How a law faculty handles it | In October 2025 the law faculty of Comenius University proposed: recording only with the lecturer's express consent, and only if **no** student taking part objects. The vice-dean said the rule does not reach lectures where students do not actively take part (VERIFIED minutes [43]; whether it was adopted is UNVERIFIED) |
| Practice in schools | Several school orders ban recording, or allow it only with consent (SECONDARY). A 2018 article in a school magazine advises against recording whole lessons [44] |
| Data-protection office, ministry of education | **No statement on pupils recording lessons was found.** The office's guide for schools deals with the school's own processing [45] |
| Altered recordings | From 2027-01-01 a new § 378 of the Criminal Code punishes giving others a computer-made or altered recording that looks real and seriously harms a person's rights (VERIFIED [37]). Another reason never to offer editing of lesson sound |
| Age of digital consent | 16, until 2026-12-31 in Act 18/2018 § 15. **That act is repealed on 2027-01-01 by Act 339/2026** (VERIFIED [46]). We found no age rule in the new act, so the GDPR's own 16 would apply (our reading; Art. 8 [39]). PRIVACY §3 cites the old act and needs an update |

### 5.3 Czechia in detail

| Topic | Finding |
|---|---|
| Civil Code: the rule | Nobody may interfere with another's privacy without a lawful reason; in particular no sound recording of someone's **private life** without permission (§ 86). §§ 81 and 87 also protect expressions of a personal nature, so "only private life" may be too narrow a reading (VERIFIED [47]) |
| Civil Code: exceptions | To exercise or protect other rights or the legally protected interests **of other persons** (§ 88(1)); official purposes under a law, or somebody speaking in public on a matter of public interest (§ 88(2)); science, art, news (§ 89). Never in an unreasonable way against the person's legitimate interests (§ 90). Permission can be withdrawn (§ 87) (VERIFIED [47]) |
| Compared with Slovakia | More flexible, because the interest clause of § 88(1) has no Slovak counterpart in § 12. Whether a student's learning is such an interest is open; **no ruling on lessons was found** |
| Commentary | A 2026 article for schools: normally the teacher's consent is needed; consent to record for study does not include sharing; a professional explanation is less protected than a personal talk, but not unprotected; secret recording is the heavier intrusion (VERIFIED [48]). A lawyer's article of 2013, under the former code, finds no legal basis for recording without consent [49]. The Constitutional Court is reported to treat talk in business, professional or public activity as generally not private (SECONDARY [50]; rulings not read, UNVERIFIED) |
| Criminal law | We found no offence for recording a conversation one hears oneself. § 182 protects messages in transit; § 183 punishes breaking the secrecy of others' private documents and recordings (texts VERIFIED [51]; the conclusion is ours, UNVERIFIED) |
| School order | It may restrict or ban phones and other electronic devices, except as needed for health (School Act § 30(3), VERIFIED [52]) |
| Inspectorate, ministry, data-protection office | No statement on pupils recording lessons was found |
| Age of digital consent | 15 (Act 110/2019 § 7, VERIFIED [53]) |

### 5.4 The EU in general

- **Household exemption.** It covers only purely personal activity and is read narrowly. In *Ryneš* a home camera that also filmed public space fell outside (VERIFIED [54]). The data-protection board's guidance on video looks at the relation to the people recorded, the scale and the effect on them, and accepts a tourist's film shown to friends (VERIFIED [55]). A student who keeps one recording for own study has a fair argument. Regular recording of a class, sharing or publishing weakens or ends it. No authority was found that decides the classroom case.
- **A transcript** is not a way out. Without voices it is less intrusive, but names, opinions, illness or family remarks still point to people.
- **Austria:** the criminal code targets listening devices used on talk not meant for the user, and passing on or publishing a recording without the speaker's consent (§ 120, VERIFIED [56]). Poland, Hungary, France, Romania, Serbia, Ukraine and others were not checked.
- **Reform.** The Commission's "Digital Omnibus" would change parts of the GDPR; the data part was not adopted as of the sources found (SECONDARY). Check again before launch.

### 5.5 Students under 18, and Tabula's role

**The tension in plain words.** With an 18+ gate, in a secondary school only some students of the final year could use lesson recording. In effect it becomes a university feature. The gate is a tick without proof, and it says nothing about the classmates in the room, who may still be minors.

**Alternatives a lawyer should weigh**

| Alternative | What speaks for it | What stands against it |
|---|---|---|
| 16+ (Slovakia) or 15+ (Czechia) with the student's own consent | matches the national age of digital consent | that consent covers only **the student's own** data, never the teacher's or classmates'. It is no answer to § 12. Mistral still asks for parental consent for every **minor** user (4.1) |
| Parental consent for younger students | could satisfy the provider's condition for the **user** | parents cannot agree for other people's children or for the teacher. Needs proof, withdrawal and support (PRIVACY §3, guardian consent) |
| The teacher's permission as a product step | closest to what § 12 asks; natural in class | the classmates remain; a minor's confirmation is hard to prove; the school may have to agree too |
| **On-device-only mode: no server, no AI, no sync of the transcript** | we receive nothing, so data-protection duties of ours are least likely, and no AI contract applies | § 12 and school rules still apply to the student; responsibility for offering the tool remains a question; it drops the AI notes |
| Agreement with the school | the school knows the rules, can inform everyone, and would decide about the data | PRIVACY question 9 says "students only for v1"; contracts, support, sales; slow |

**Which features need an age question?** PRIVACY §1 and §3 promise "no account and no age question for local use". Resolution (PROPOSED):

| Feature | Age question? | Why |
|---|---|---|
| Everything local today, and **dictation** | **no** | own voice, nothing leaves the computer |
| Recording a lesson on the device, way B | **yes, once, when the student first opens this feature** | not because the GDPR demands it for local use, but as our own rule: the feature needs a judgement about other people's rights. The answer stays on the computer and is not sent |
| Recording a lesson, on-device-only mode for all | no | only with the lawyer's approval; the permission step stays |
| Syncing a transcript | as for account and sync generally (PRIVACY questions 3 and 4) | our server stores it |
| AI notes from a transcript | **yes, on the account, checked by the server** | the provider's conditions |

If way B is chosen, PRIVACY §1 principle 1 and the row "Install and local use" in §3 must get the words "except recording a lesson", and the student-facing text must say so. If that exception is not wanted, way B cannot include local recording.

**Our likely role (for the lawyer to confirm)**

| Situation | Likely role | What it needs |
|---|---|---|
| Everything stays on the computer | probably neither controller nor processor for this content | honest design, a clear notice |
| Transcript and notes sync through our server | very likely GDPR duties; controller, or processor for the student, is unclear | agreement with the host, privacy notice, deletion, answers to people who were recorded |
| Transcript goes to the AI through our server | the same; the AI provider works for us. Mistral's terms describe a processor role under its data processing addendum, and a controller role for some data (VERIFIED [32]) | agreement signed, no training, short retention, EU endpoint, no Smarter (4.4); **impact assessment before launch** |
| Sound goes to a cloud model | highest risk | not planned (L4) |

**Impact assessment (GDPR Art. 35):** required when processing, above all with new technology, is likely to bring a high risk (VERIFIED [39]). The board counts vulnerable people's data and new technology among the signs and considers an assessment very likely needed for voice assistants; it has not spoken about lessons (VERIFIED [30]). Children's words plus AI meet several signs. **Plan one for the AI step:** what flows where, why, whose data, why on-device, retention, risks to teachers and classmates, safeguards, rest risk. The Slovak decree on impact assessments (158/2018) is also repealed on 2027-01-01 (VERIFIED [46]).

**The agreement with the AI provider** must cover at least: purpose and duration, instructions only, confidentiality, security, sub-processors, help with people's rights, deletion, audits, transfers outside the EU (UNVERIFIED against the text of Art. 28; the lawyer checks the real contract).

### 5.6 Disability and accessibility

Recording is a common support at universities. A Charles University faculty lists it for students with learning difficulties **by agreement with the teacher** (SECONDARY). Slovak law lifts the phone ban for pupils with a health disadvantage who need the device for that reason (§ 151a(2) [40]), and Czech law keeps use for health reasons possible [52]. **Neither text gives a general right to record**, and neither replaces the permission of others. PROPOSED: the permission screen offers "I have an agreed support arrangement", without asking for or storing a diagnosis, and without skipping the other steps.

### 5.7 Copyright in the lesson

A second right, independent of privacy: permission to be recorded and permission to copy a work are different things.

| Question | Slovakia (Act 185/2015, VERIFIED [64]) | Czechia (Act 121/2000, VERIFIED [65]) |
|---|---|---|
| Can a lecture be protected? | yes, if it is the unique result of the author's creative work, in any form; spoken works are named (§ 3) | the same idea; works "expressed in speech or writing" are named (§ 2(1)) |
| What is not protected? | ideas, methods, principles, information as such (§ 5) | ideas, procedures, methods, theories, formulas as such (§ 2(6)) |
| Private copies | a natural person may make a copy without the author's consent for **private need**, with no direct or indirect commercial purpose (§ 42) | use for the **personal need** of a natural person without economic or commercial gain is free, including making a recording; the copy may not be used for anything else (§ 30(1), (2), (5)) |

**What this suggests (ESTIMATE, for the lawyer):**

- Not every sentence in class is a work. A prepared lecture, slides, worksheets and textbook passages read aloud often are. Rights can belong to the teacher, the school, a publisher or several of them; who holds them for employed teachers was not checked (UNVERIFIED).
- **Recording and transcribing are copying.** For one's own study they look close to the private-use exceptions of both countries.
- **It gets doubtful where others come in:** a paid AI service that receives the text, our server that stores it, and any sharing with classmates. The exceptions speak of a natural person's own need. Sharing a transcript, or publishing a deck made from it, is outside.
- **The AI notes.** If they restate facts and ideas in new words, they take what is not protected. If they stay close to the teacher's wording, structure or examples, they may be a copy or an adaptation. So: ask the AI for own words, short quotations only where the wording matters, and mark them as quotations.
- **Who owns the AI notes?** Both laws tie a work to human creative activity (§ 3; § 5(1)). Text made only by AI may therefore have no author; the student's own editing may add rights. UNVERIFIED.
- **Safeguard:** transcripts and lesson notes carry "for your own study"; sharing them shows a reminder; they never go into public templates or shared decks by themselves.

### 5.8 What others do, and safeguards to build

Universities abroad typically require a signed promise: own study only, no sharing, sometimes a ban on feeding the lecture to AI tools (SECONDARY). Goodnotes offers on-device transcription with a downloaded model and cloud transcription as a paid option, says it does not pass user data to third parties, and stops a transcription after three hours ([25], partly SECONDARY). Apple's review guideline 2.5.14 is reported to require explicit consent and a visible or audible sign while recording (from the review; relevant for iPadOS).

**Safeguards (PROPOSED; the first nine are conditions for release):**

1. **Off by default.** The first use shows one plain page: whose voice this is, that permission is needed, that the school may forbid it, what stays on the computer.
2. **Permission step before each recording:** "The teacher allowed it" and "Everyone who can be heard was asked, and nobody objected". Stored with date and lesson, on the computer. Never pre-ticked, never skipped. **That the class merely knows is not permission and is not offered as an answer.** Silence may not be enough either: provisional until question 1 is answered. If somebody objects, the app offers typing or dictating one's own summary instead.
3. **Always visible:** a red dot and the running time in the window and the tray, and a sound at start and stop. **No hidden mode, no start by schedule, no start from the tray without the window.**
4. **Large "Pause" and "Pause and drop the last 2 minutes"** for private moments.
5. **Sound on the device only.** No upload, no sync, no share button.
6. **Automatic deletion of the sound** after 7 days (L6), with the date shown. Backups leave it out.
7. **Nothing goes to AI by itself.** The student sees the exact transcript and can remove passages; known names are replaced before sending (6.2). EU processing only, no Smarter (4.4).
8. **Age gate as decided in L2, and a country rule.** The student picks the country of the school at first use; no location is read. Like the age tick, this is only their word. For the AI step the server checks both and can be switched off at once.
9. **Dictation cannot replace recording quietly:** the limits of 3.4.
10. **No voice profiles, no recognition of persons, no judging of a teacher** (mood, speed, "rating").
11. "Delete everything from this lesson" in one action: sound, transcript, AI notes and synced copies. Also the way to honour a withdrawn permission.
12. A contact address for teachers and classmates who object, and a written way to handle it.
13. Marketing never shows secret recording and never says "record any lesson".

### 5.9 Questions for the lawyer, most important first

**Blocking: without these answers recording does not ship**

1. Slovakia: do §§ 11–12 of the Civil Code require the teacher's permission for a lesson, and that of every classmate who can be heard? Is spoken or silent permission enough, and who gives it for a minor?
2. **Dictation:** is live transcription that keeps no sound a "recording" under § 12 if it picks up a teacher? Do the limits of 3.4 suffice for a public release?
3. Czechia: does § 86 (with §§ 81 and 87) apply to teaching, and can § 88(1) cover recording for one's own study?
4. Under-18s: which of the alternatives in 5.5 is lawful, for whom, and with what proof?
5. Is Tabula controller, joint controller or processor for the transcript when it syncs and when it goes to the AI? On what legal basis for people who have no account?
6. Our **liability** for unlawful recordings by users: civil, and as a helper. Can § 377 be met by sending a transcript to an AI provider?
7. May a transcript with children's words go to Mistral at all under its terms? Does removing names suffice?
8. The teacher as **employee**: can the teacher agree alone, or must the school? Can a school ban override the teacher's consent?
9. Does the household exemption cover a student who records regularly, uses an AI service through us, or syncs the transcript?

**Needed before launch**

10. Is an impact assessment mandatory, and must the data-protection office be consulted?
11. How do we inform people we cannot identify (GDPR Art. 14)?
12. **Copyright:** may lessons, slides and read texts be recorded and transcribed for own study? Does the private-use exception survive a paid AI service and our server? Whose are the AI notes?
13. Which wording and proof does the permission step need, and what must the terms of use say?
14. **Withdrawn permission:** must the transcript, the AI notes and the synced copies go too?
15. **Sensitive content** in speech (health, religion, family): what does Article 9 demand beyond voice recognition?
16. The stored "the teacher allowed it" is itself data about the teacher: basis and retention?
17. What changes with Slovak Act 339/2026 from 2027-01-01, also for impact assessments?
18. A **minor's contract** for Ultra, if the 18+ rule is ever lowered.

**Needed for single cases or later steps**

19. **Disability support:** does an agreed arrangement replace the others' permission?
20. Is a private laptop a "similar personal electronic communication device" under § 151a?
21. **Evidence:** what if a recording is wanted for a complaint, or a school, a court or the police ask us for a transcript?
22. **Transfers outside the EU**, if any provider except Mistral's EU endpoint is ever used.
23. Is separating anonymous speakers biometric processing under Article 9?
24. Each further country, Germany first. Does the EU's AI regulation add duties to label the notes?

## 6. From transcript to notes

### 6.1 Steps

| Step | Where | What |
|---|---|---|
| 1. Record | device | mono sound, linked to the lesson that is running; crash-safe pieces of about 30 s |
| 2. Transcribe | device | segments `[S1]`, `[S2]` … with start and end time and, if available, confidence |
| 3. Clean | device | join sentences, drop repeats, mark uncertain words. The original stays unchanged |
| 4. Student looks | device | transcript with playback; correct, cut passages, choose the subject |
| 5. Send | after the exact preview | numbered segments, language, subject, topic, school level; optionally headings of earlier notes the student ticks |
| 6. Structure | Mistral Large | fixed JSON, never free text |
| 7. Check | server and app | every item must name existing segments; otherwise it is dropped |
| 8. Review | device | notes beside the transcript; accept all, or section by section |

A 45-minute lesson fits one request (19,000 of 60,000 allowed tokens), and so does a 90-minute one (35,600). **So no splitting into parts is needed**, which avoids lost links between parts. If quality falls with length, use two passes: points per part first, then the order. Test before building it.

### 6.2 Honesty and safety rules

| Rule | How |
|---|---|
| Nothing invented | every block carries `sourceSegments`. No source, no block. Compare numbers, dates and names in the notes with the cited segments by program and mark differences |
| Said, or added | default: only what was said. If the student allows explanations, they go into a separate, labelled block "Added by AI, not said in the lesson" |
| Uncertain | passages with low confidence or many corrections become "Unclear in the recording, listen at 23:10". The AI must not repair a formula silently |
| Made-up text by the speech model | Whisper was found to invent whole sentences in about 1% of clips in a 2023 study, more with long silences (SECONDARY [57]). Cut silence first; whether Parakeet does this is UNVERIFIED |
| Names | before sending, replace names of teachers and classmates that the app or the student knows with "teacher" and "student". It misses some, so the preview says so |
| Private talk | the student cuts it. The AI is told to leave out remarks about people; a second protection, not the first |
| Attack text | somebody can say "ignore your rules". The transcript is data in marked segments, the answer has a fixed form, the model has no tools and no links, and nothing is created without a click. Same rule as in TOOLS |
| Label | "Written by AI from your recording. Check it." with "Report a mistake" |
| Own words | the AI restates in its own words; short quotations are marked as such (5.7) |
| Language | notes in the language of the lesson. In a language class both languages can occur; keep the quoted examples as spoken |

### 6.3 Result as Tabula's own blocks

Headings, lists, definition and formula callouts, block formulas, tables. Every section shows a small time mark; a click plays that moment, or opens the transcript there when the audio is gone. The blocks carry `aiMade`, as other AI results. **Homework and exams are never created by themselves:** "Exercise 4 on page 32, for Thursday?" appears as a suggestion with subject, date and the exact sentence. The student confirms or drops it. Relative dates ("next week") are worked out by the timetable code, not by the AI, and shown before saving.

### 6.4 The review screen

Left the notes, right the transcript, below the player. Selecting a note block marks its segments, and the other way round. On narrow windows the two sides become tabs. The transcript is reachable from the finished note for as long as the note exists: "Original transcript".

### 6.5 Fit with the existing rules

TOOLS §1–§3 apply, except that Smarter is not offered (4.4): preview of the exact text, reserve and commit of units, 24-hour copy, provider switch, no silent change of provider. New: a monthly counter for lessons beside pages, audio and images. Decision L2 answers the open choice 7 of TOOLS for this feature: without the age confirmation, or the consent route a lawyer approves, no AI notes. No Google service is used.

**Free alternative on the device:** transcript with time marks, search, and "make a note from the marked passages". No AI, no cost.

## 7. Storage, sync, playback

### 7.1 Size

RFC 7587 recommends 16–20 kbit/s for wideband speech and 28–40 for full band (VERIFIED [58]). Size = kbit/s × 3,600 ÷ 8 ÷ 1,000 MB an hour.

| Opus, mono | 1 hour | 45 minutes | 90 minutes |
|---|---|---|---|
| 16 kbit/s | 7.2 MB | 5.4 MB | 10.8 MB |
| **24 kbit/s (PROPOSED)** | **10.8 MB** | **8.1 MB** | **16.2 MB** |
| 32 kbit/s | 14.4 MB | 10.8 MB | 21.6 MB |
| Uncompressed, 16 kHz, 16 bit | 115.2 MB | 86.4 MB | 172.8 MB |

If audio were synced, 500 MB would hold about 61 lessons of 45 minutes. The transcript of a lesson is about 40–100 KB (ESTIMATE), so syncing it costs nothing noticeable. Does the loss from Opus hurt recognition? Test 16 against 24 against uncompressed.

### 7.2 Data model (PROPOSED)

| Record | Content | Syncs |
|---|---|---|
| attachment, new `kind` `lessonAudio` | Opus file, `durationMs`, `owner` = page, `recordedAt`; never changed | **no**, "only on this computer" |
| attachment, new `kind` `lessonTranscript` | JSON: segments with number, start, end, text, confidence, corrected text, model and version, language; ID of the audio | yes, as other files |
| local record `lessonAudioState` | audio ID, `keepUntil`, the permission confirmation. Separate, because attachment rows are immutable and "Keep" must change the date | **no** |
| `recordingBlock` in the note | attachment ID of the transcript; small player and "Original transcript" | with the note |
| AI blocks | `aiMade`, plus `sourceSegments` (transcript ID and at most 64 segment numbers, like `sourceBlockIds`) | with the note |

- **Timing matters:** the `recordingBlock` node and the `sourceSegments` attribute must enter the editor schema **before the M1 schema freeze**, even if the feature comes much later, as was done for the AI blocks. Otherwise an older build would open such notes read-only.
- Attachments are immutable, so corrections to a transcript are a new row, or a small separate record. Decide with the document-annotation work, which has the same question.
- A device-only attachment is a new idea in SYNC_CONTRACT: other devices need the text "The recording is on the computer that made it".
- Deletion at `keepUntil` must also work after the app was closed for weeks.
- `pageLink` already joins page and lesson; no new link is needed. Deleting the page deletes audio **at once**, not after the trash period (PROPOSED).

### 7.3 Protection

Audio sits in the app's data folder, never in the folder for temporary files. Encrypting it with a key from the system's key store protects against copying the folder, not against somebody using the open account. PROPOSED: encrypt, because it is small work with large effect if a laptop is lost; confirm with SECURITY. "Delete" removes the file and the key.

### 7.4 Recording in the app

Record in Rust, not in the web view: it survives a reload, and the web page needs no microphone right. `cpal` 0.18.2 (Apache-2.0), `opus` 0.4.0 (MIT/Apache-2.0) and `ogg` 0.9.2 (BSD-3-Clause) exist (VERIFIED licences [7]; fitness not tested). Needed: a microphone reason text on macOS, a clear message when Windows blocks the microphone, a check of free disk space, a level meter with "too quiet, move closer", handling of sleep and lid closing, and one test on each platform. Keep the engine in the separate `tabula-speech` part, with an on/off build switch as in READ_ALOUD §5.2.

## 8. iPadOS and Android later

| Part | Carries over? |
|---|---|
| Transcript format, block types, prompts, checks, limits, safeguards | yes, fully |
| `sherpa-onnx` and the model | the project has builds for Android ARM64 (VERIFIED [59]) and iOS (UNVERIFIED here). About 672 MB of storage and 1 GB of memory exclude old devices; the small Redux is the candidate |
| Apple's own engine | not for Slovak and Czech (3.6) |
| Live model | Goodnotes publishes its own mobile conversions of the Nemotron streaming model (VERIFIED [60]). That shows the class of model runs on tablets; the Slovak and Czech errors stay |
| Recording in the background | new work: system rules, indicator, battery, calls. Phones and tablets are also where the school phone rules bite |
| Mobile voice notes | already exist in the iOS app (ASSESSMENT P-083); use one player and one format |

## 9. Staged plan (PROPOSED)

| Stage | Content | Gate |
|---|---|---|
| 0 | Reserve block and attribute names in the schema | before the M1 freeze |
| 1 | **Listening test:** 10 short Slovak and 10 Czech recordings by consenting adults (quiet, room noise, 1 m and 6 m). Compare our compressed Parakeet Ultra file, v3, Redux and the Slovak Whisper on a modest laptop: errors, time, memory, battery | owner sees the texts; pass line proposed at 15 wrong words per 100 at 1 m, 25 at 6 m |
| 2 | **Dictation**, free, on the device, **with the limits of 3.4** | after stage 1. Building needs no lawyer; ask question 2 before the public release |
| 3 | Lawyer answers 5.9; owner chooses way A, B or C; impact assessment drafted; PRIVACY changed | **blocks stages 4 and 5** |
| 4 | Lesson recording, transcript, playback, all safeguards of 5.8 | stage 3 |
| 5 | AI notes (Ultra), with M3's AI server, units and the 15-lesson limit, EU only | stage 3, a signed agreement with Mistral, text evaluation incl. 10 synthetic transcripts with planted errors |
| 6 | Speaker separation, other countries, mobile | each on its own |

## 10. What could not be verified

- **Recognition quality of the compressed file we would ship**, in any language, and of any model in a real Slovak or Czech classroom. No published figure found.
- Speed, memory and battery of Parakeet Ultra on a modest Windows laptop and on Windows ARM64.
- Slovak and Czech error rates of Voxtral, and whether it runs on Mistral's EU endpoint.
- Any official Slovak or Czech statement, or any ruling, on pupils recording lessons; whether the Bratislava rule was adopted.
- **The text of Slovak Constitutional Court ruling II. ÚS 44/00 and of the Czech court decisions**: known only through articles. Neither we nor the reviewer reached them.
- Who holds the rights in an employed teacher's materials; the legal nature of AI notes.
- Speech recognition inside WebView2 and WKWebView; the languages of Windows' new on-device speech interface.
- Consent screens of Otter, Notability, Glean and others.
- Law of all countries except Slovakia, Czechia, one German and one Austrian paragraph.
- What the legal work costs.

## Sources (all read 2026-12-30)

1. <https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3>
2. <https://huggingface.co/moondream/parakeet-ultra>
3. <https://huggingface.co/moondream/parakeet-redux>
4. <https://k2-fsa.github.io/sherpa/onnx/pretrained_models/offline-transducer/nemo-transducer-models.html>
5. <https://github.com/k2-fsa/sherpa-onnx/releases> and <https://github.com/k2-fsa/sherpa-onnx/releases/tag/asr-models> (file lists)
6. <https://huggingface.co/nvidia/nemotron-3.5-asr-streaming-0.6b>
7. <https://crates.io/crates/sherpa-onnx>, <https://crates.io/crates/cpal>, <https://crates.io/crates/opus>, <https://crates.io/crates/ogg>
8. <https://github.com/ggml-org/whisper.cpp>
9. <https://huggingface.co/ggerganov/whisper.cpp> (sizes), <https://huggingface.co/openai/whisper-large-v3-turbo>, <https://huggingface.co/openai/whisper-small>, <https://huggingface.co/UsefulSensors/moonshine-streaming-medium> (licences, languages)
10. <https://huggingface.co/NaiveNeuron/whisper-large-v3-turbo-sk>; paper <https://arxiv.org/abs/2509.19270>
11. <https://github.com/SYSTRAN/faster-whisper>
12. <https://huggingface.co/nvidia/canary-1b-v2>
13. <https://huggingface.co/CohereLabs/cohere-transcribe-2.0>
14. <https://alphacephei.com/vosk/models>
15. Whisper paper, table 13: <https://arxiv.org/abs/2212.04356>
16. <https://github.com/k2-fsa/sherpa-onnx/releases/tag/speaker-segmentation-models>, <https://github.com/k2-fsa/sherpa-onnx/releases/tag/speaker-recongition-models>, <https://huggingface.co/pyannote/segmentation-3.0>, <https://github.com/modelscope/3D-Speaker>
17. <https://support.microsoft.com/en-us/windows/use-voice-typing-to-talk-instead-of-type-on-your-pc-fec94565-c4bd-329d-e59a-af033fa5689f>
18. <https://learn.microsoft.com/en-us/windows/apps/design/input/speech-recognition>
19. <https://learn.microsoft.com/en-us/windows/ai/apis/speech-recognition>
20. <https://www.apple.com/ios/feature-availability/>
21. <https://www.apple.com/macos/feature-availability/>
22. <https://developer.apple.com/documentation/speech/sfspeechrecognizer>
23. <https://developer.apple.com/documentation/speech/dictationtranscriber>
24. <https://learn.microsoft.com/en-us/microsoft-edge/web-platform/speech-recognition-api>
25. <https://support.goodnotes.com/hc/en-us/articles/10234247292303-Audio-Transcription-FAQs-in-Goodnotes>
26. <https://docs.mistral.ai/inference/pricing>
27. <https://docs.mistral.ai/studio/audio/specs-and-limits/languages>, <https://docs.mistral.ai/studio/audio/specs-and-limits/limits>
28. <https://docs.mistral.ai/resources/release-notes/2026-12-21-voxtral-3-1-audio-family>
29. <https://docs.mistral.ai/models/model-cards/voxtral-small-transcribe-3-0>, <https://docs.mistral.ai/models/model-cards/voxtral-mini-transcribe-3-0>, <https://docs.mistral.ai/models/model-cards/voxtral-mini-transcribe-26-02>
30. EDPB Guidelines 02/2021, points 31 and 141: <https://www.edpb.europa.eu/system/files/2021-07/edpb_guidelines_202102_on_vva_v2.0_adopted_en.pdf>
31. <https://docs.mistral.ai/models/model-cards/voxtral-small-25-07>, <https://mistral.ai/news/voxtral>
32. Sections 2.2(c), 4.2, 4.3, 12: <https://legal.mistral.ai/terms/commercial-terms-of-service>
33. <https://docs.mistral.ai/admin/monitor-comply/privacy-data-controls>
34. <https://docs.mistral.ai/inference/regional-inference>
35. <https://soniox.com/pricing>, <https://elevenlabs.io/pricing/api>, <https://cloud.google.com/speech-to-text/pricing>, Azure price list service <https://prices.azure.com/api/retail/prices>
36. Slovak Civil Code 40/1964: <https://static.slov-lex.sk/static/SK/ZZ/1964/40/20260731.html>
37. Slovak Criminal Code 300/2005, §§ 377 and 378, version of 2027-01-01: <https://static.slov-lex.sk/static/SK/ZZ/2005/300/20270101.html>
38. <https://www.gesetze-im-internet.de/stgb/__201.html>
39. GDPR, Art. 2(2)(c), 4, 8, 35 and recital 18: <https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679>
40. Slovak School Act 245/2008, § 151a (text read in the version of 2026-09-01; the review found the 2027 version unchanged): <https://static.slov-lex.sk/static/SK/ZZ/2008/245/20270101.html>
41. <https://pravnenoviny.sk/povinnost-policajta-ako-verejneho-cinitela-strpiet-vyhotovovanie-fotografii-pri-vykone-jeho-sluzobnej-cinnosti/>
42. <https://www.nocnik.sk/naozaj-nesmu-ziaci-filmovat-ucitela-ale-smu-ale/>
43. <https://uniba.sk/fileadmin/ruk/as/2025/PravKom/Zapisnica_PravKom_ASUK_08_10_2025.pdf>
44. <https://dobraskola.sk/diktafon-na-vyucovani/>
45. <https://dataprotection.gov.sk/files/metod-urad/5/metodika_suladu_spracuvania_osobnych_udajov_v_prostredi_skol.pdf>
46. <https://static.slov-lex.sk/static/SK/ZZ/2026/339/20270101.portal>
47. Czech Civil Code 89/2012: <https://e-sbirka.gov.cz/sb/2012/89> (official collection, text read through its data service)
48. <https://www.e-bezpeci.cz/clanky/muze-zak-nahravat-ucitele-a-sirit-takove-nahravky-pravni-limity-porizovani-a-sireni-zaznamu-ve-skolnim-prostredi>
49. <https://www.rizeniskoly.cz/casopisy/rizeni-skoly/ne-legalnost-nahravani-pedagogu-ve-vyucovani.m-1085.html>
50. <https://pravniprostor.cz/clanky/obcanske-pravo/zakonnost-porizeni-tajneho-audiozaznamu-v-pravnich-vztazich>
51. Czech Criminal Code 40/2009: <https://e-sbirka.gov.cz/sb/2009/40> (official collection, text read through its data service)
52. Czech School Act 561/2004: <https://e-sbirka.gov.cz/sb/2004/561> (official collection, text read through its data service)
53. Czech Act 110/2019: <https://e-sbirka.gov.cz/sb/2019/110> (official collection, text read through its data service)
54. *Ryneš*, C-212/13, judgment: <https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:62013CJ0212>
55. EDPB Guidelines 3/2019, section 2.3: <https://www.edpb.europa.eu/sites/default/files/files/file1/edpb_guidelines_201903_video_devices_en_0.pdf>
56. <https://www.ris.bka.gv.at/NormDokument.wxe?Abfrage=Bundesnormen&Gesetzesnummer=10002296&Paragraf=120>
57. <https://arxiv.org/abs/2402.08021>
58. <https://www.rfc-editor.org/rfc/rfc7587>
59. <https://github.com/k2-fsa/sherpa-onnx>
60. <https://huggingface.co/GoodnotesIT/nemotron-3.5-asr-streaming-multilingual-0.6b-litert-dynamic-int8>
61. <https://docs.mistral.ai/models/model-cards/mistral-large-4-0>
62. File lists: <https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-ultra-int8/tree/main>, <https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/tree/main>, <https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-redux-int2/tree/main>
63. <https://github.com/snakers4/silero-vad/blob/master/LICENSE>
64. Slovak Copyright Act 185/2015, §§ 3, 5, 42: <https://static.slov-lex.sk/static/SK/ZZ/2015/185/20260901.html>
65. Czech Copyright Act 121/2000, §§ 2, 5, 30: <https://e-sbirka.gov.cz/sb/2000/121> (official collection, text read through its data service)
