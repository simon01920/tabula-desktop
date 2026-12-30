# QA review: voice and lesson-recording research

Date: 2026-12-30. Reviewer: independent Opus QA; wrote none of the reviewed text. **Not legal advice.**
Reviewed: `docs/research/2026-12-30-voice-and-lesson-recording.md`, uncommitted, blob `685adf0716117abf834deec1fda8a88c6ebc387b`, over `66e371d`. Section numbers (§) are the report's unless another file is named.

**Current verdict: PASS after re-review (section 10), with two wording fixes to make before the owner reads it.** First verdict below.

## First verdict: PASS WITH CONDITIONS

The research is careful: almost every quoted law, price, size and error rate matched its source. Its conclusion (dictation first, recording off until a lawyer answers) stands. Four statements must be corrected before the report goes to the owner or the lawyer (B1–B4). The rest can follow in the same edit.

## 1. Blocking: correct before the owner reads it

| # | Where | Problem | Fix |
|---|---|---|---|
| **B1** | §1 point 6 ("Dictation has no such problem"), §3.4, §9 stage 2 ("no legal gate") | **Dictation can be used to transcribe a lesson.** It is free, unlimited, has no permission step, no visible notice to others, no 18+ gate and no time limit; it stops only after 60 s of silence. A student can start it and let the teacher talk. That avoids every safeguard of §5.7. Whether sound held only in memory plus a written transcript is a "recording" under Slovak § 12 is itself a legal question | Say "dictating **your own** voice raises far fewer questions". Add limits (for example a maximum length per dictation, a clear "for your own voice" text, a visible indicator). Add the question to §5.8 |
| **B2** | §5.1 point 3 | Says the GDPR "still applies to those who *provide the means*". Recital 18 says it applies to **"controllers or processors which provide the means"**. A company that only supplies software is not caught by that sentence. As written it also contradicts §5.5 row 1 ("probably neither") | Quote the full phrase; name the operative rule, **Art. 2(2)(c)**, which the report never cites. Careful version: "If transcripts are stored on or pass through our server, we very likely have GDPR duties, as controller or processor; which one is for the lawyer" |
| **B3** | §2.1 L2, §5.7 no. 8 | **18+ only shuts out most of the audience, and the owner is not told.** Tabula is for school students, many under 18. In a secondary school only some final-year students could use it; in effect it becomes a university feature, while Ultra is sold for it. The gate is also only a self-declared tick. L2 further covers recording **on the device**, but PRIVACY §1 and §3 promise "no account and no age question for local use"; P2 (free recording) makes that conflict sharper | State the consequence in L2 in plain words. Say who is left out, that the tick proves nothing, that the classmates recorded may still be minors, and that PRIVACY must change if local recording gets a gate |
| **B4** | §5.2 row 1 ("**Disputed**"), §1 point 6 | "Disputed" suggests legal authorities on both sides. The only source for "recording for study is lawful" [42] is a **2016 personal blog whose author calls it his "subjective view"** and says any lawyer may see it differently. The ruling it leans on concerns police officers acting **in public**. Also, § 12(1) covers recordings concerning a person **or** their expressions of a personal nature; §1 and §5.2 argue only the second half, so winning the "personal expression" point would not settle the matter | Write "**Unsettled: we found no court decision or official statement about lessons.** The text points to permission; one non-lawyer's blog argues the opposite". Describe [42] as a blog, not a commentator |

## 2. Should fix

| # | Where | Finding |
|---|---|---|
| S1 | §5.7 no. 2, L3 | The step asks "my teacher agreed" and "the class **knows**". Knowing is not permission. By the report's own reading of § 12, everyone who can be heard matters, and the law-faculty proposal required that **no student objects**. Use at least "nobody objected", and mark it provisional until question 1 is answered |
| S2 | §1, §3.1, §3.7 | **The download is not 488 MB in the design proposed.** 487.8 MB is the packed archive. §3.7 and READ_ALOUD §5.3 forbid archives; the plain files of the Ultra int8 set add up to **671.7 MB** (file list of the converter's repository), the encoder alone 653 MB. "About 640 MB" is the same size counted in MiB. The Ultra size is therefore no longer unverified |
| S3 | §1 point 2, §3.2 | 7.03 / 9.97 belong to the **full-precision model on an NVIDIA GPU in the maker's own runtime**. The recommended file is an int8 conversion by a third party. §3.2 says so; §1 does not. There is a published hint that this matters: the Redux card measures int8 in `sherpa-onnx` at 1.97 on English LibriSpeech, against 1.52 for the original (v3, same test set). Add both. "Maker" is **Moondream**, not NVIDIA |
| S4 | §4.3, §5.5, §6 | **"Smarter" is offered for lessons, but the legal chapter covers only Mistral in the EU.** Sonnet is processed in the US or globally (TOOLS §3.1). That breaks "EU endpoint" in §5.5 and adds a transfer of classmates' data outside the EU. Exclude Smarter from lesson notes in the first release, or assess it |
| S5 | §4.3 limit | "The other tools stay usable" is too positive. Typical Ultra use is 5.1M units (TOOLS §9); plus 20 lessons (4.1M) is **9.2M, above the 9M allowance**. Only the monthly plan is shown; on the yearly plan (€3.76 net) 20 lessons take **16%** (45 min) or **27%** (90 min) |
| S6 | §7.2 | `keepUntil` sits on the attachment, but attachment rows are immutable (DATA_MODEL §3.6) and "Keep" must change it. Put it in a separate local record. `sourceSegments` needs a cap like the 64 of `sourceBlockIds` (EDITOR §2) |
| S7 | §5.3 | § 88(1) protects the interests of **"other persons"** (`jiných osob`); the report drops these words. It also omits § 88(2) (official purposes; speaking publicly on a matter of public interest) and § 89 (science, art, news). §§ 81 and 87 also mention expressions of a personal nature, so "only private life" may be too narrow. Add to question 2 |
| S8 | §5.1 point 2 | Add "or a fine" for Germany, and that the attempt is punishable. For § 377: up to two years is the basic form; paragraphs 2 and 3 go to three and five years. Any summary must keep "**or uses it in another way**": passing on is not the only trigger |
| S9 | §5 | **Copyright is missing.** A lesson can be a protected work (Slovak Act 185/2015 § 3 lists spoken works; Czech Act 121/2000 § 2). Both have a private-use exception (§ 42; § 30) limited to non-commercial private use. Whether sending it to a paid AI service fits is a lawyer question |
| S10 | §2.1 L2, §6.5 | Say that L2 would in practice answer the open TOOLS choice 7 for this feature |

## 3. Notes

- **Law changes on 2027-01-01, two days after the report.** Slov-lex already shows new versions of the Criminal Code (Act 342/2026) and the School Act. I compared them: § 377 and § 151a are **unchanged**, but a new **§ 378** punishes harmful computer-made or altered recordings of a person. Cite the 2027 versions.
- Act 339/2026 also repeals decree 158/2018 on impact assessments. Relevant to question 12.
- [39] uses an unofficial GDPR copy; EUR-Lex and the full *Ryneš* judgment were reachable. Prefer them.
- §4.1: preview models are also "restricted to professional use only". "Cannot be used" is our judgement; the terms permit use but allow training. The wording in §4.1 is accurate.
- The Silero licence is no longer unverified: the project repository is MIT.
- §2.2 P3: 40 lessons use 8.28M units, 92%, not "the whole allowance".
- Large 4 left public preview: its model card now says generally available, so the preview problem does **not** hit the note-writing step. Say this; a reader will ask.

## 4. Law, provision by provision

| Provision | Result | Read at |
|---|---|---|
| Slovak Civil Code §§ 11–13 | **Correct.** Permission to make *or* use; exceptions: official purposes by law; science, art and news, used appropriately and not against the person's legitimate interests. See B4 | slov-lex, version 2026-07-31 |
| Slovak Criminal Code § 377 | **Correct**, see S8 | slov-lex, both versions |
| Slovak School Act § 151a | **Correct**, including the health exception. **In force since 2025-01-01**: absent from the version of 2024-09-01, present on 2025-01-01. It exempts devices owned or managed by the school; the report omits this | slov-lex |
| Czech Civil Code §§ 86–90 | Correct but incomplete (S7) | zakonyprolidi.cz (private publisher, not the official collection) |
| Czech Criminal Code §§ 182, 183 | Correctly described. "No offence found" is the author's conclusion and is labelled so | same |
| Czech School Act § 30(3) | Correct | same |
| Germany § 201 | Correct: recording alone is enough, if unauthorised and not public (S8) | gesetze-im-internet.de |
| Austria § 120 | Correct | ris.bka.gv.at |
| GDPR Art. 2(2)(c), 8, recital 18 | Art. 8 correct (16, states may lower it). Recital 18 **overstated** (B2) | EUR-Lex |
| Digital consent age | Slovakia 16 (Act 18/2018 § 15), Czechia 15 (Act 110/2019 § 7): **correct** | slov-lex; zakonyprolidi.cz |
| Act 18/2018 repealed by Act 339/2026 from 2027-01-01 | **Correct**: § 56 repeals it, Art. XI sets the date, and slov-lex ends 18/2018 on 2026-12-31. My search found no children's consent age in the new act; that GDPR's 16 then applies is a sound reading, not a quotation. **PRIVACY §3 needs the update** | slov-lex |
| EDPB voice and video guidelines | Points 31 and 141 and the tourist example correct. They concern voice assistants and cameras, not lessons | edpb.europa.eu |
| Law faculty minutes, 2025-10-08 | Correct; the committee recommended approval 10 to 0. Adoption unknown | uniba.sk |

**Not reached:** the text of II. ÚS 44/00 (my one guess at an address failed; read only through articles, as the report says), the Goodnotes help page (refused). **Not re-checked:** e-sbirka.cz, sources 49–50 and 57–60, the Windows and Apple rows of §3.6, the universities' practices.

### Lawyer questions

The 13 are the right ones. Add:

1. Dictation that picks up a teacher (B1): is live transcription without a stored recording covered by § 12?
2. The **teacher as employee**: can the teacher agree alone, or must the school? May a school ban override consent?
3. Our **liability for users' unlawful recordings**: civil and as an aider. Question 3 covers § 377 only.
4. **Copyright** in the lesson (S9).
5. **Withdrawn permission**: must the transcript, the AI notes and synced copies go too?
6. **Evidence**: what if a recording is wanted for a complaint, or a school, court or the police ask us for a transcript?
7. **Disability support**: does an agreed arrangement replace the others' permission?
8. **Sensitive content** in speech (health, religion): Art. 9 beyond voice recognition.
9. The stored "my teacher agreed" record is itself data about the teacher: basis and retention.
10. Transfers outside the EU, if any provider but Mistral EU is used (S4).
11. A minor's contract, if 18+ is ever lowered.

App stores (for us, not the lawyer): Apple guideline 2.5.14 requires explicit consent and a visible or audible sign while recording. Safeguard 3 fits; cite it for iPadOS.

## 5. Models

| Claim | Result |
|---|---|
| Parakeet Ultra exists; CC BY 4.0; 25 languages; no Serbian, Japanese or Chinese | Correct (model card). It is Moondream's further-trained version of NVIDIA's v3 |
| 487.8 MB | Correct for the archive only (S2) |
| 7.03 Slovak, 9.97 Czech | Correct: maker's figures, FLEURS test split, read Wikipedia sentences (S3) |
| Windows x64, Windows ARM64, macOS ARM64 | Libraries for all three are in release 2.0.4. That this model runs well on them is untested, as §10 says |
| Classroom 15–30 | Labelled as an estimate and a guess where it appears. Keep the label when quoting |
| Alternatives | Fair. Checked and correct: v3, Redux, Nemotron (OpenMDW 1.1), Canary, Whisper small to large-v2, and the Slovak Whisper (MIT; 6.4 and 13.2). Rightly named as the challenger |
| Non-commercial weights | None among the recommended models. CC BY needs visible credit to NVIDIA and Moondream |

## 6. Money

Recomputed from current price pages: Large 4 $0.70 / $2.10, +10% EU = $0.77 / $2.31. 19,000 in and 8,000 out = **$0.0331**; 90 minutes **$0.0548**; Voxtral Small $0.0044 × 45 = $0.198; total **$0.231**. Units 207,000 and 346,000, 43 lessons, 20 lessons = $0.66 / €0.62 / 11%: all correct. The inputs (130 words a minute, 8,000 output tokens) are estimates, so say "about 3 cents, estimated". Soniox, ElevenLabs v3, Google and Azure fast prices confirmed; Azure batch $0.18 not found in my query.

Mistral terms §§ 2.2(c), 4.2(d), 4.3 are **quoted correctly**: training on preview data, opt-outs and zero retention do not apply, no personal information of children under 13 "or the applicable age of digital consent". Voxtral 3.0 and 3.1 are marked Public Preview; version 2 is deprecated since 2026-10-31.

## 7. Safeguards and consistency

- The safeguards are proportionate and mostly complete. Gaps: B1, S1, S4, and how the "country switch" knows the country.
- Matches the recorded owner decisions (DECISIONS, "Documents, handwriting and voice in notes"): Ultra, transcript kept. P2 openly proposes a change and leaves it to the owner. Not syncing audio (L5) narrows his "everything … syncs"; **say so in L5**.
- **Schema timing is right.** Any added node or attribute makes a page read-only in older builds (DATA_MODEL, `block_schema`), so `recordingBlock` and `sourceSegments` must be in before the M1 freeze. New attachment kinds are safe later: `kind` is open.
- READ_ALOUD's caps (200 MB a file, 400 MB a pack) are quoted correctly; a 653 MB file needs an exception.
- `bash .work/linkcheck.sh`: no dead links. No private paths or names in the report.

## 8. What to tell the owner (first round; replaced by section 10.5)

**Safe today**

- Dictation of your own voice can run on the computer, free, in Slovak and Czech; the model exists and its licence allows it.
- Slovak law generally requires permission to record a person. We found no ruling or official statement on lessons.
- In Germany, unauthorised recording of non-public speech can be a crime by itself.
- Mistral's current Slovak and Czech transcription models are previews; its terms allow training on what is sent, despite opt-outs.
- Act 18/2018 ends on 2026-12-31; our privacy document needs an update.
- Two names must be reserved in the note format before the notes milestone freezes it.
- Lesson recording should stay off until a lawyer answers.

**Do not state as fact yet**

- "Dictation has no legal problem" (B1).
- "It is disputed whether teaching counts" (B4), or that asking the teacher is enough (S1).
- "Tabula is responsible" or "is not responsible" under the GDPR (B2).
- "7% and 10% errors" without "maker's figure, read sentences, not our file"; any classroom figure except as a guess.
- "488 MB download": about 672 MB as designed.
- "20 lessons fit beside everything else" (S5).
- "18+ solves it" (B3).

## 9. Limits of this review

Documents and web pages only; no model was run or downloaded, no app started. Czech law was read on a private publisher's site. A lawyer must confirm every legal reading here, mine included.

## 10. Re-review

Same day, same reviewer. Reviewed: blob `507d3fba9ab07d98c16b887db0942911b40283f2`, uncommitted. Documents and web sources only.

### Final verdict: PASS

All four blocking findings are fixed, and so are S1 to S10. Two sentences still say more than the figures or the law support (R1, R2). They are one-line edits and need no third review, but make them **before** the owner reads the summary.

### 10.1 Blocking findings

| # | Result | Evidence |
|---|---|---|
| B1 dictation | **Fixed** | §1 point 7: "far fewer questions, but not none". §3.4: 3 minutes per press, stop after 10 s of silence, a sign that cannot be switched off, stop on loss of focus or screen lock, no sound on disk, no file transcription. It says plainly that a student can press again, that a changed copy can remove the limits, and that "we must not claim" a guarantee. Lawyer question 2; public release waits for it (§9 stage 2) |
| B2 recital 18 | **Fixed** | §5.1 point 3 quotes "controllers or processors which provide the means" exactly, names Art. 2(2)(c), and says software makers are not caught automatically. Consistent with the role table in §5.5 |
| B3 adults only | **Fixed** | Stated in the summary, L2 and §5.5, with ways A, B, C and five alternatives, each with its weak point (a student's or parent's consent never covers the teacher or classmates). PRIVACY conflict: no age question for local features and dictation; one local question for lesson recording under way B; the exact PRIVACY lines to change are named. **PRIVACY itself is not changed yet**; stage 3 requires it |
| B4 "disputed" | **Fixed** | "Unsettled. No court decision and no official statement about lessons was found." The blog is called a blog and "not a legal source"; both halves of § 12(1) are used; the ruling is marked UNVERIFIED |

### 10.2 Numbers

| Item | Result |
|---|---|
| Download | **Correct.** 671.7 MB from the converter's file list; the smallest Redux 235.3 MB. The 653 MB file is flagged against the READ_ALOUD cap |
| Error rates | **Correct.** Labelled everywhere as the maker's figures for the full model on a graphics card; the file we would ship is "not measured" |
| Units | **Arithmetic correct:** 60 minutes = 122,500 + 130,200 = 252,700; × 15 = 3.79M; + 5.1M = **8.89M of 9M**. 15 × 45 minutes = 3.105M, together 8.205M. Two-count lessons use less per count. But see R1 |
| Share of income | **Correct:** $0.50 / $0.61, 8% / 10% monthly, 12% / 15% yearly |
| "Smarter" | **Removed** from lesson notes (P4, §4.4, §5.5, §6.5, stage 5), refused by the server too, also when a transcript is the source for another tool |

### 10.3 Law and sources

- "The class knows" is no longer an accepted answer (L3, §5.8 no. 2). Correctly marked provisional.
- **Copyright (§5.7): correct.** Slovak Act 185/2015 §§ 3, 5, 42 read on slov-lex; § 42 is the same in the 2027 version. Czech Act 121/2000 §§ 2(1), 2(6), 30(1), (2), (5) read in the **official e-Sbírka** through its data service.
- Czech Civil Code §§ 81, 86–90 now also read by me in e-Sbírka: as described. §§ 86, 88 and 90 are the same in the version of 2027-01-01.
- The lawyer questions include all of mine, are merged into 24 and sensibly ordered: blocking, before launch, single cases.
- UNVERIFIED marks are present for the Constitutional Court ruling, the Czech rulings, the rights in an employed teacher's material and the ownership of AI notes. Still not reached by me: the ruling's text and the Goodnotes help page.
- `bash .work/linkcheck.sh`: clean. No private paths or names.

### 10.4 Left to fix (wording only)

| # | Where | Finding | Fix |
|---|---|---|---|
| **R1** | §4.3, table row and "The **worst case** is 15 lessons of 60 minutes, and even that fits" | It is the *expected* use, not the worst case. It assumes 9,300 output tokens; the cap is 12,000. At the cap 15 × 60 minutes are 15 × 290,500 = 4.36M, with typical use **9.46M, over 9M** (15 × 45 minutes: 9.05M). Nothing breaks, because the balance is checked before sending | "Longest lessons at the **estimated** output; at the output cap it would pass 9M slightly" |
| **R2** | "For the owner", central tension | "The simplest **safe** rule, 'adults only'" reads as if adults may record lawfully. Age does not replace the permission of the people recorded | "The simplest rule". Add: "It does not by itself make recording lawful" |
| Note | Summary, way A | "No legal risk from recording" is true, but dictation, which stays, keeps a small one | optional: "dictation's small risk stays" |

Otherwise the summary is accurate and balanced: it recommends, shows what each way costs and loses, admits that C may turn out not to be allowed, and leaves legal conclusions to the lawyer. The build effort ("roughly the work of read-aloud") is an estimate and is labelled so.

### 10.5 Safe to tell the owner today

- Dictation of one's own voice can be built now, free, on the computer, in Slovak and Czech. The limits make misuse awkward and visible; **they cannot prevent it**. One short question goes to the lawyer before the public release.
- The download is about **670 MB**. The maker reports 7 and 10 wrong words per 100 on read sentences with its full model; **our file and real classrooms are unmeasured**.
- Lesson recording should wait for a lawyer. Slovak law generally asks for permission to record a person; we found no ruling or official statement on lessons.
- Adults only would leave out most school students, and it does not replace anyone's permission.
- In Germany, unauthorised recording of non-public speech can be a crime by itself.
- Mistral's current Slovak and Czech transcription models are previews whose terms allow training on the data. The model that would write the notes is a finished one.
- Lesson notes cost about 3 cents each (estimate). 15 lessons a month normally fit beside typical use of the other tools.
- Act 18/2018 ends on 2026-12-31; our privacy document needs an update.
- Two names must be reserved in the note format before the notes milestone freezes it.

**Still not facts:** any classroom error rate; that asking the teacher is enough; that way C is allowed; whether we are controller or processor; that private-use copying covers a paid AI service; who owns AI notes.
