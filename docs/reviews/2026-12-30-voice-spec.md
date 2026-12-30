# QA review: voice specification and lesson-notes prompt

Date: 2026-12-30. Reviewer: independent Opus QA; wrote none of the reviewed text. Documents only: nothing was built, started or recorded.

Reviewed, uncommitted, over `66e371d`:

| File | Blob |
|---|---|
| `docs/specs/VOICE.md` | `dc3b610138a87d9bb9c0b62756276efec0dd8eac` |
| `docs/specs/prompts/LESSON_NOTES_PROMPT.md` ("PROMPT") | `f6cc8e8b22f5e598aa85b8c7179a1422630a33d9` |
| `docs/research/2026-12-30-voice-and-lesson-recording.md`, paragraph "Owner's decision" | `3b818a0b2ebd28c62be00837b8c6d6cb5e997aa1` |

The owner's decisions in the last two rows of DECISIONS are the yardstick and are not reopened here.

**Current verdict: PASS after re-review (section 6).** First verdict below.

## First verdict: PASS WITH CONDITIONS

It does what the owner decided. Dictation is free and unlimited, recording is built for Ultra, the sound goes away after the transcript, the AI writes the notes. Two implementers could build dictation, the pack and most of recording from it today. Four gaps (C1 to C4) would make them guess or produce wrong results. C5 is a wording fix the owner will see first. All are small edits.

The two schema names can go into the M1 work now; no condition touches them.

## 1. Conditions

| # | Where | Problem | Fix |
|---|---|---|---|
| **C1** | PROMPT, "Before you answer, check": "No person is named or described" | **This removes the people a lesson is about.** History, literature, art and science notes need Štúr, Shakespeare or Newton. It also contradicts honesty rules 1 and 4, which treat names as lesson content. "Everything about persons" under "What to leave out" can be read the same way | Both places: "people **in the room** (pupils, teachers, their families). People who are part of the subject stay." Add a history transcript to the test set |
| **C2** | VOICE §5 "**always fits**", "at most $0.62" | True only for the assumed 130 words a minute. With 13 notes of 60 minutes at the output cap, the room left is 26,400 input tokens, about **143 words a minute**. At 160 it is 9.17M, at 180 it is 9.36M of 9M. Also undefined: **who measures the minutes**, from what (whole recording, or the passages ticked?), and how the server checks it, although T10 says the server refuses whatever the client says | Let the server count: one note = up to 60 minutes **and** up to 26,000 input tokens; more counts two, up to the 90-minute limit. Take minutes from the times of the segments sent. Then "always fits beside typical use on Normal" is really true. Otherwise write "fits at normal speaking speed" |
| **C3** | §4.2, §4.3, Appendix B.1 | **Deleting is not defined, and partly contradicts itself.** (a) Nothing says what happens when the recording block or its page is deleted while recording, while transcribing, or on another device. (b) B.1 deletes a waiting recording "at once" with the page, while §4.3 says nothing is deleted without the student, and a deleted page can come back from the trash without it. (c) Copying the block into another note: the transcript's owner is the first note | (a) Deleting the block never stops or loses a recording: the pill stays, and undo brings the block back. (b) Deleting a page with a waiting recording asks once: "Discard the recording too?"; otherwise the transcript is finished first. (c) A copy gets its own attachment row for the same file, as DATA_MODEL §3.9 already does for artefacts |
| **C4** | §4.5 "Notes ready", "the earlier result stays until the new one is accepted" | **No place to keep an unreviewed result.** The block holds only `transcriptId`, and the server deletes its copy once the app confirms receipt | Add a local table for pending results (transcript, request ID, JSON, provider, model, prompt version, time), deleted on accept or discard. State that another device does not see it |
| **C5** | Appendix A, Slovak button | "Súhlasím a pokračovať" mixes "I agree" with an infinitive | "Súhlasím a pokračujem", or "Súhlasiť a pokračovať" (matches "Zrušiť"). Czech and Ukrainian have the same slip |

## 2. Should fix

| # | Where | Finding |
|---|---|---|
| S1 | §3.2, "Window closed to the tray … ends" | §1 promises no forced stop. Closing hides the window; the note is still loaded, and recording goes on in the same case. Let dictation go on too, or give the technical reason. Ending when the note itself closes is fine: the text has no place to go |
| S2 | §7, last row: "does not ship in a language whose text has not had its native check" | Marked P, but it could hold recording back in eleven languages. The owner asked for a full translation, not for this. Use the normal translation workflow and treat the check as a to-do |
| S3 | B.1: `lesson_recording` "never in a backup" | The automatic backup copies the **whole profile database** (RECOVERY §2), so the row would be in it, and a restore would bring back a row whose sound is gone. No sound leaks. Keep the table in a separate device-only file, or clear such rows on restore. Add to T7 |
| S4 | §4.3 | Pieces are cut every 30 s, but speech must not be. If each piece is recognised alone, words at the borders break. Say: the voice detector runs over the continuous sound; pieces are only storage. "Processed" then means all speech touching the piece is done |
| S5 | §3.2 | No state for **loading the model** (hundreds of MB on first use). Show "Getting ready…", keep the sound spoken meanwhile in memory, and transcribe it. Also say what happens to someone who speaks without a pause: close the sentence at the model's segment limit (30 s) and go on |
| S6 | §4.5 "Too little content … counts only if it is accepted" | COSTS §3 and TOOLS §3.4 let the **server's** check decide the charge; the client never does. PROMPT calls `too_little` usable. Pick one server rule; simplest: `too_little` is never counted |
| S7 | PROMPT, example 2 | The model answer breaks its own rule 1: the summary says a short circuit is "**dangerous**"; the transcript says only that the wire gets hot. Write "why the wire gets hot in a short circuit" |
| S8 | PROMPT, inputs | `{{language}}` stands **outside** the markers and "the student can change it". Say that it, `{{student_language}}` and `{{school_level}}` come from fixed server lists, never free text. For a foreign-language lesson the most frequent language can be the taught one, so the last check should read "explanations in the language the teacher explained in" |
| S9 | Appendix B | **Missing edits:** SYNC_CONTRACT §11.1 (list of kinds), SHORTCUTS (Ctrl/Cmd+Shift+D; it is free), PLAN N5 (names in the freeze), UPDATES (no restart while recording), RECOVERY (transcripts in the export), PRIVACY §1 (the traffic paragraph names only voice packs). Wrong reference: "Delete page" is in DATA_MODEL **§3.9**, not §4 |
| S10 | Appendix A, English | The owner's "I **acknowledge** that Tabula is a tool" became a plain statement. "You acknowledge that Tabula is a tool; …" is closer and costs two words. Same in all languages |

## 3. Notes

- §4.3 is honest about the student's own full-disk backups. On macOS the recordings folder can be marked as excluded from Time Machine; a cheap improvement.
- Say whether the two examples in PROMPT are sent to the model. The unit count assumes not.
- PROMPT's text is about 7,000 characters, more than the 800 tokens COSTS assumes for instructions. The 2,300 in the estimate still covers it, because no other subject context is sent.
- The research body still shows 15 lessons a month and the old summary; the new top paragraph replaces decisions L1 to L8 but does not name the limit. Add "and the limit of 4.3".
- The generic preview line "Your … timetable … not sent" needs a lesson version: subject and date are sent.

## 4. What was checked

**1. Faithfulness.** No cap, timer, warning or gate on dictation; T1 tests 20 minutes with long silences. "I can't hear anything" is help, not a stop. Recording has no length limit and no legal gate. The terms appear once per account, before the first use, and can be read again in Settings, About and the Ultra card. Only S1 and S2 lean the other way.

**2. Flows.** Complete for permission, missing or lost microphone, offline, disk space, tray, quit, sleep, crash and update. **The deletion point is defined exactly and truthfully:** six ordered steps, the transcript read back and confirmed before anything is deleted, retries, and a text for each failure. Missing speech, a missing pack or a broken engine keep the sound until success or discard, and the block says so. No temp folder, no sync, no export. The registration confirmation applies exactly as for the other AI tools; nothing new. Free and Pro see one card and nothing is recorded. Gaps: C3, C4, S3 to S5.

**3. Limit, recomputed.** 24,500 × 5 + 12,000 × 14 = 290,500. × 13 = 3,776,500, + 5,100,000 = **8,876,500**; 15 would be 9,457,500. Six of 90 minutes = 2,076,000. Cost $0.623 = €0.58, 10 % and 16 % of net. Reservation 302,750. Smarter 1.25M. **All correct under the stated assumptions**; see C2 for the word "always".

**4. Terms.** English and Slovak say the same: consent of everyone, right to record the lesson and its content, sole responsibility, tool, no liability "to the extent permitted by law", sound deleted once the transcript is complete, transcript processed by an AI service. Each promise matches the specification. Short, plain, right register. Slovak grammar of the paragraph is correct; "Pred nahrávaním **vyučovacej** hodiny" would avoid reading "hodina" as sixty minutes. All 13 languages are present and the eleven are marked as drafts. For the native check:

| Language | Point |
|---|---|
| Japanese | "確認したものとみなされます" = "you are **deemed** to have confirmed"; the English says "you confirm" |
| Chinese | "须自行负责" = "you must take responsibility yourself"; "**solely**" is weaker |
| German | title "eine Stunde aufnehmen" can mean "an hour"; better "eine Unterrichtsstunde" |
| Hungarian | "az óra és annak tartalma rögzítésére" is clumsy; check the possessive |
| Polish | title is informal ("Zanim nagrasz"), the text formal |
| Czech, Ukrainian | button, see C5 |

I found no other difference in meaning. I am not a native reader of these languages.

**5. Prompt.** Good structure and honesty rules: every item names its segments, garbled numbers go to "unclear", gaps are not bridged, dates are never computed. Instructions inside the transcript are treated as speech, markers are stripped, and the server drops anything without a real source. Every block type maps to a block and callout kind that exists in EDITOR §2. Example 1 is correct against its transcript. Both examples are invented. Same pattern as the interactive-page prompt. Fix C1, S7, S8.

**6. Data.** `recordingBlock` holding only an ID, and `sourceSegments` as one string, fit the note format: the checker allows one string per attribute, and `kind` is open. 64 ranges fit in 700 characters. **Both must be in the schema and the Rust allow-list before the M1 freeze**, as §9 says; otherwise older builds open such notes read-only.

**7. Privacy sentences.** True to the design. The rows for dictation, sound, transcript, pack and acceptance match VOICE. Add the traffic paragraph (S9).

**8. Tests.** Well split between automated ones with a fake sound source and those that need real hardware. Add: deleting block and page in each state (C3), restore from a backup (S3), a word across a piece border (S4), a fast speaker at the limit (C2), a history lesson (C1). A real microphone, a closed lid, battery use, Windows ARM64 and the listening test need devices and people, as listed.

`bash .work/linkcheck.sh`: clean. No private paths or names.

## 5. Limits

The prompt is untested, and so is the recognition file. Engine facts were checked in the [research review](2026-12-30-voice-research.md); sources 8 to 10 of VOICE were not opened again.

## 6. Re-review

Same day, same reviewer. Reviewed, uncommitted: VOICE blob `7a0f7692f0cdc30ff1faf5244fa96cb4f11801ac`, PROMPT blob `bc1618dfc4ce84f25fa28e1a335349479fd14c3f`. Read as documents; nothing was built or run.

### Final verdict: PASS

All five conditions and S1 to S10 are fixed. Two implementers can build from it.

| # | Result | Evidence |
|---|---|---|
| C1 names | **Fixed** | The rule and the final check cover only people in the room and their families; authors, scientists and historical persons stay. History and literature lessons are in the test set |
| C2 limit | **Fixed** | Counted by the server. 26,000 × 5 + 12,000 × 14 = 298,000; × 13 = 3,874,000; + 5,100,000 = **8,974,000 of 9,000,000**. A double note is at most 428,000, less than two singles. Cost $0.64 = €0.60, 10 % and 16 %. Reservation 311,000. The text admits that 60 minutes above about 140 words a minute can count as two, and that typical use is an estimate |
| C3 deleting | **Fixed** | §4.2 covers block, selection, note and parent note, another device, undo, copy, and deletion after the transcript. Nothing is lost without the student's answer. T14 tests it |
| C4 drafts | **Fixed** | Local table `lesson_notes_draft`: stored before the receipt is confirmed, charged once per request ID, at most two, other devices do not see it |
| C5 buttons | **Fixed** | Slovak "Súhlasím a pokračujem", Czech "Souhlasím a pokračuji", Ukrainian "Погоджуюся і продовжую" |
| S1 dictation | **Fixed** | Goes on with the window closed to the tray; red dot, "Dictating", and **Stop dictation** first in the menu. Only quit, sleep or a closed note end it, each for a technical reason |
| S2 drafts of the terms | **Fixed** | All 13 ship; native checks never hold the feature back |
| S3 backups | **Fixed** | The copy holds the small table, never the sound; a restore ignores it |
| S4, S5 | **Fixed** | Detector runs over the continuous sound, pieces are only storage; "Getting ready…" keeps the first words; long speech without a pause is closed at 30 s and goes on |
| S6 to S8 | **Fixed** | `too_little` is never counted, decided by the server; example 2 says only what was said; language and level come from fixed lists |
| S9 Appendix B | **Complete** | SYNC_CONTRACT, SHORTCUTS, PLAN, UPDATES, RECOVERY, PRIVACY §1, SECURITY, READ_ALOUD, the test matrix and the tray added; DATA_MODEL §3.9 corrected. Still proposals, **not applied** |

### The terms, read once more

- **English:** correct and close to the owner's words: approval of everyone recorded, the right to record the lesson and its content, "You acknowledge that Tabula is a tool", no liability of Tabula, its authors and contributors for misuse. Nothing promised that the design does not keep.
- **Slovak:** same meaning, grammatically correct, right register. "Beriete na vedomie, že Tabula je nástroj" and "Pred nahrávaním vyučovacej hodiny" are good.
- The other eleven carry the new sentence too. The points from section 4 on Japanese, Chinese, German, Hungarian and Polish were taken up. I am not a native reader of them.

### Small leftovers, not conditions

1. VOICE §10, last paragraph: "keeps persons out of the notes" should now read "keeps the people in the room out of the notes".
2. VOICE §5 does not say what happens when **one** note is left and the request counts two. Suggested: refuse before sending and offer to untick passages or send a part.

Linkcheck clean. No private paths or names. Untested as before: the prompt, the recognition file and everything that needs a microphone.
