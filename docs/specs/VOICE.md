# Voice: dictation and lesson recording

Status: specification of the owner's decisions of 2026-12-30 ([DECISIONS.md](../DECISIONS.md), last two rows). Nothing implemented. Research: [voice research](../research/2026-12-30-voice-and-lesson-recording.md) ("RES"). Related: [EDITOR.md](EDITOR.md), [READ_ALOUD.md](READ_ALOUD.md), [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) ("TOOLS"), [AI_AND_COSTS.md](AI_AND_COSTS.md) ("COSTS"), [ENTITLEMENTS.md](ENTITLEMENTS.md), [DATA_MODEL.md](DATA_MODEL.md), [PRIVACY.md](PRIVACY.md), [prompts/LESSON_NOTES_PROMPT.md](prompts/LESSON_NOTES_PROMPT.md). Corrected after the [review](../reviews/2026-12-30-voice-spec.md).

Marks: **V** decided by the owner, or a fact read at its source; **P** proposed here. Numbers in brackets = sources at the end. ESTIMATE = our arithmetic. Interface texts are English drafts; they go through the normal translation workflow. Only the first-use terms (Appendix A) are drafted in every language here.

## 1. In short

| | Dictation | Lesson recording |
|---|---|---|
| What | speak, and the text appears in the note | record a lesson, get a transcript, let the AI write the summary and school notes |
| Plan | **free for everyone, no account** (V) | **Ultra only** (V) |
| Limits | **none**: no time limit, no forced stop, no gate, no warning (V) | recording and transcript: none but disk space. AI notes: no limit of their own; they use the student's one AI allowance (§5, V) |
| Where speech becomes text | on the computer | on the computer |
| Sound | only in memory | on the computer until the transcript is complete, **then deleted** (V) |
| Leaves the computer | nothing | the transcript text, when the student sends it to make notes; transcript and notes sync like other content |
| Before the first use | the system's microphone question | the terms in Appendix A, accepted once (V) |

The owner's words on dictation: "No restrictions will be given for dictation just to protect someone privacy … Everything can be misused but that is up to the user not the tool."

## 2. The engine and its pack

One engine and one model for both features.

| Item | Rule | Mark |
|---|---|---|
| Engine | `sherpa-onnx`, already planned for read-aloud (Rust crate 2.0.4, Apache-2.0; libraries for Windows x64, Windows ARM64 and macOS ARM64) [1][2] | V facts, P choice |
| Model | **Parakeet Ultra**, compressed (int8), by Moondream from NVIDIA's Parakeet v3; CC BY 4.0: both names, a link to the licence and "converted" on the Licences screen [3][4] | V facts, P choice |
| Voice detector | Silero, 0.6 MB, MIT [2][5] | V facts, P choice |
| Fallback model | Parakeet v3 int8, same size and form. Challenger for Slovak: Whisper large-v3-turbo tuned on Slovak parliament speech (RES §3.2). The listening test (§8) decides | P |
| Place in the code | inside `tabula-speech`, behind its own build switch `recognition`, one small interface: load, feed sound, get text with times, stop, release. If it cannot be built for a target, that target shows both features as not available there | P |
| Memory | about 1 GB while loaded (ESTIMATE). Loaded on first use, released 5 minutes after the last use | P |
| Sound capture | in Rust, not in the web view, so it survives a reload and the page needs no microphone right. `cpal` (Apache-2.0) is the candidate [6] | P |
| One user at a time | one microphone session in the whole app. Dictation is unavailable while a lesson is recorded; the button says why | P |

**Quality: claimed and measured**

| Words wrong in 100 | Slovak | Czech | Status |
|---|---|---|---|
| Maker's figures: full model, graphics card, read sentences | 7.0 | 10.0 | claimed [3] |
| **The compressed file we ship** | — | — | **not measured** |
| **A classroom** | — | — | **not measured, by anybody we found** |

Until §8 is done, no text in the app, on the website or in a store may name an accuracy.

**Languages.** The model recognises the language by itself (V [7]). Of the app's thirteen it covers **nine**: English, Slovak, Czech, German, French, Hungarian, Polish, Romanian, Ukrainian. **Serbian (both scripts), Japanese and Simplified Chinese are not covered.** The features follow the language **spoken**, not the language of the interface: a student with a Japanese interface can dictate English. In the three interfaces without support the pack card says: "Tabula can't understand spoken {language} yet. It understands: {list}."
Open for the test: whether very short phrases are taken for a neighbouring language (Slovak and Czech above all).

**The pack** follows READ_ALOUD §5.3 (own release, manifest in the app, hashes, plain files, resume, nothing starts without the button), with these differences:

| Item | Rule |
|---|---|
| Contents | encoder 653.3 MB, decoder 11.8 MB, joiner 6.4 MB, word lists 0.2 MB, voice detector 0.6 MB = **672.3 MB** [4][2] |
| One pack | for all nine languages and both features |
| Caps | READ_ALOUD's 200 MB a file and 400 MB a pack do not fit. For this pack: 700 MB a file, 720 MB in all |
| Text before the download | "Speech recognition: 672 MB, once. Works offline afterwards, in nine languages." |
| Place | app local data, `recognition/<component>/<version>/`; not synced, not in backups |
| Removal | Settings → Voice, with its size. Not possible while recording or transcribing |

## 3. Dictation

### 3.1 Where it starts

- **A microphone button in the editor's toolbar**, in group 7 (End), directly before Read aloud. In a narrow window it moves into "More" with its group, **except while it listens**: then it stays in the row. Drawing follows.
- Also: right-click menu ("Dictate here"), slash command `/dictate`, command palette, and the shortcut **Ctrl+Shift+D / Cmd+Shift+D** (P; free in [SHORTCUTS.md](SHORTCUTS.md), to be added there).
- Disabled, with the reason as tooltip, in a read-only note, in a code block, and with a formula, file or school block selected.
- First version: the note editor only. Task titles, search and other fields: later.

### 3.2 While it listens

| Topic | Rule | Mark |
|---|---|---|
| Getting ready | on the first use the model has to load. The button is pressed at once and says "Getting ready…"; what is spoken meanwhile is kept in memory and becomes text as soon as the model is there | P |
| State | the button is pressed (`aria-pressed`), its icon filled in the accent colour, with a thin ring that follows the loudness of the voice. Under reduced motion the ring is steady. The tooltip and the accessible name say "Dictating. Press to stop." | P |
| Live text | the current sentence appears at the caret in `pencil` grey, about a second behind the voice (ESTIMATE), and may still change. It is a decoration: no document change, no undo step, no sync operation | P |
| Final text | at a pause the sentence turns into normal text in the note: **one undo step per sentence**, saved like typing | P |
| Punctuation, capitals | from the model (V [7]) | V |
| Spaces | the app adds or drops the space at the join, and starts with a small letter when the caret stands inside a sentence | P |
| Formatting | dictated text takes the marks and the block type at the caret, like typed text | P |
| New paragraph | Enter on the keyboard at any time; dictation goes on in the new block. No spoken commands in the first version | P |
| Caret moved, or typing meanwhile | the open sentence is finished where it began; the next one starts at the new caret. Changes from another device move the place with the text | P |
| Pauses | silence does nothing. It listens until it is stopped (V: no forced stop) | V |
| Speaking without a pause | after 30 s, the longest piece the model takes, the sentence so far becomes final text and dictation goes on without a gap | P |
| Stop | the button, the shortcut or Esc (an open menu closes first). The open sentence is finished and kept | P |
| Note closed, other note opened | dictation ends, because its place is gone; the open sentence is kept | P |
| Another program in front, window minimised, **window closed to the tray** | **it goes on** until the student stops it; the text keeps arriving in the note. The tray icon carries a red dot, its tooltip says "Dictating", and the first line of the tray menu is **Stop dictation** | V: no forced stop; form P |
| Text while the window is hidden | the web view may be slowed down then, so finished sentences wait in Rust in their order until the editor has taken and saved them | P |
| Quit; the computer sleeps | ends, because the program or the microphone stops; finished sentences are saved, the open one is finished if possible | P |
| Screen readers | "Dictation on", "Dictation off". The text is not read out while speaking | P |

### 3.3 When something is missing

| Situation | What the student sees |
|---|---|
| Pack not installed | the pack card at the button, with **Download** and **Not now** |
| Pack missing and offline | "You need the internet once to download speech recognition." |
| System asks for the microphone (macOS, first time) | the system's own question. Our reason text (required by Apple [8]): "Tabula uses the microphone when you dictate or record a lesson." |
| Access refused | "Tabula isn't allowed to use the microphone." with **Open system settings**. On Windows 11 the switch for programs of this kind is "Let desktop apps access your microphone" (V [9]) |
| No microphone | "No microphone found. Connect one and try again." |
| Microphone lost while speaking | the open sentence is kept; "The microphone was disconnected. Dictation stopped." |
| Nothing heard for 10 s after the start | a quiet line: "I can't hear anything. Is the right microphone chosen?" with a link to the choice. Dictation goes on |
| Not enough memory, engine fails | "Speech recognition could not start. Your note is unaffected." |

Microphone choice: Settings → Voice, "System default" first. A level meter there shows that it works.

## 4. Lesson recording (Ultra)

### 4.1 Starting

**Record lesson** stands at: the running or next lesson on Today; a lesson in the Timetable (its panel and its context menu); the subject page; the "…" menu of a note and `/record` in it; the command palette; the tray menu for the running lesson (it opens the window).

| Step | Rule | Mark |
|---|---|---|
| 1. Plan | without Ultra: §6 | V |
| 2. First use | the terms of Appendix A (§7) | V |
| 3. Pack | the pack card, if it is not installed. **"Record now, download later"** is offered: recording needs no model, only the transcript does | P |
| 4. Microphone | as in §3.3 | P |
| 5. Disk | recording needs about 115 MB an hour (uncompressed, 16 kHz, 16 bit). Below 1 GB of free space the start says how long it will last | P |
| 6. The note | the note linked to this lesson and date; if there are several, the one opened last; if there is none, a new one is created in the subject, titled "{subject}, {date}", and linked. Started inside a note: that note | P |
| 7. Recording runs | with the first press of the button after steps 1–4; no further question | P |

Only one recording at a time. Starting a second one opens the first.

### 4.2 While it records

**The recording pill.** Quiet, like the lesson countdown: height 24, radius 12, 13 px, tabular figures; a red 8 px dot, "Recording 12:34", a pause and a stop button (each at least 24 × 24, with names). It sits in the title bar, so it is visible in every view, and in the note as the recording block. No blinking; the dot is steady, and "Paused 12:34" is said in words with a hollow dot, not by colour alone. A click on the time opens the note. Drawing follows.

| Topic | Rule | Mark |
|---|---|---|
| Student takes notes meanwhile | the note is a normal, editable note | P |
| Level | the recording block in the note shows a small level line. After 20 s without any sound: "Very quiet. Is the right microphone chosen?" Recording goes on | P |
| Pause | stops listening; the time stands still. The transcript marks the pause | P |
| Stop | ends the recording and starts the last part of the transcription. No question. "Record more" adds a second recording to the note | P |
| Length | no limit except the disk. Below 300 MB of free space the recording stops by itself, keeps everything, and says so | P |
| On the disk | pieces of 30 s, each closed and safe, in `recordings/<id>/` in the app's local data. Never in the sync, the backups, exports, the search or the system's temporary folder | P |
| **Window closed** | recording **goes on** in the tray, as the app does (V, tray decision). The tray icon carries a red dot, its tooltip says "Recording, 12:34", and the menu gets **Pause** and **Stop recording** at the top. The first time a small notice says so | P |
| **Quit** | always quits (V). The recording is ended and kept; the transcript is finished at the next start. The menu says "Stop recording and quit" while recording | P |
| **Sleep** | the app asks the system to stay awake while recording. That prevents falling asleep from inactivity, not a closed lid or the power button (V for Windows [10]; macOS P). When the computer sleeps, the piece is closed and the recording is **paused**. After waking: "Paused at 10:42 because the computer went to sleep." with **Continue** and **Stop**. It never continues by itself | P |
| Microphone lost | paused, with the reason; another microphone can be chosen | P |
| Crash, power cut | at most the last 30 s are lost. At the next start: "A recording from {date} was interrupted. It is being transcribed." | P |
| Update | the app never restarts itself for an update while it records or transcribes | P |
| Ultra ends meanwhile | the recording and its transcript are finished | P |

**Deleting the recording block or its note while the recording is not finished.** There is never a recording without a visible place. "Not finished" = recording, paused, transcribing, waiting or failed.

| Situation | Rule (P) |
|---|---|
| The student deletes the block, a selection that contains it, or the note (or a parent note) | nothing is deleted yet; the app asks **once**. While recording: "This note is being recorded. Stop and discard the recording?" **Stop and discard** · **Keep recording**. Afterwards: "The recording has no finished transcript yet. Discard it?" **Discard** · **Keep** |
| Answer "discard" | the recording ends, the sound is deleted at once and for good, then the block or note is deleted as usual. Undo or Restore brings back the text and a block that says "Recording discarded"; the dialog says beforehand that the sound cannot come back |
| Answer "keep", or Esc | the block or note is not deleted, everything goes on |
| The block is deleted by a change from **another device** | the recording goes on, the pill stays. The block is put back at the end of the note when the recording ends, and the transcript is made as usual |
| The note is deleted on another device | the recording goes on, and the pill asks once: "The note of this recording was deleted on another device." **Continue in a new note** · **Stop and discard**. Without an answer it stays visible in the pill and in Settings → Voice, and nothing is thrown away |
| The block is copied | with a finished transcript, the copy gets its own attachment row for the same file, as other artefacts do (DATA_MODEL §3.9). Before that, the copy leaves the block out |
| The block or note is deleted **after** the transcript is done | as with any file: it goes to the trash with the note and comes back with it |

### 4.3 The transcript, on the computer

- **As it goes** (P): finished pieces are transcribed in the background at low priority, so the transcript is ready about a minute after the end. The model works roughly 17 to 36 times faster than real time on the machines reported so far (RES §3.3), so the load stays small; our own measurement is part of §8.
- **On battery below 30 %, in the system's energy saver, or without the pack:** only recording. Transcription follows on mains power, or at once with **Transcribe now**. ESTIMATE for a whole 45-minute lesson: 2 to 5 minutes.
- **The 30-second pieces are only storage. Speech is never cut at their borders:** the voice detector runs over the continuous sound and cuts at pauses, into segments of at most 30 s, which may reach from one piece into the next. If somebody speaks for longer without a pause, the next segment begins 2 s earlier, and words found twice are written once. Each segment has a number, start, end and text. Passages without speech give no segment.
- The language is recognised per segment; the language of the transcript is the most frequent one.
- **Speakers are not told apart.**
- Progress in the recording block: "Transcribing, 60 %". It goes on in the tray and continues after a restart.

**When is the transcript done? The sound is deleted at exactly this point** (V: "we do not store the audio file after the transcript is done"; the steps P):

1. the recording has ended;
2. every piece has been processed without an error, which means that all speech touching it has become text (a piece without speech counts as processed), or the student has chosen to leave out the damaged ones (below);
3. at least one segment with text exists;
4. the transcript file is written completely, read back, and its hash is right;
5. its attachment row is stored and the database has confirmed it;
6. then, without a question, all sound pieces of this recording are deleted. If a file cannot be deleted, it is tried again at once, at every start and every hour, and the block says so until it is gone.

After that the sound **cannot be heard or recovered in Tabula**. On macOS the `recordings/` folder is also marked as excluded from Time Machine (P). The files are deleted the normal way, not overwritten; a full-disk backup made by the student's own system in between could still hold them. Nobody can check the transcript against the sound later: that is the price of the decision, and the app says so in the transcript's header: "Made by speech recognition from a recording that has been deleted. It can contain mistakes."

**When it does not work.** The sound is kept only until a transcript succeeds or the student discards it. The block says this in words.

| Situation | Text and choices |
|---|---|
| An error in some pieces, still there after one more try | "3 minutes could not be transcribed. The recording is still on this computer." **Try again** · **Finish without them** (the transcript marks the gap; the sound is then deleted) · **Discard recording** |
| The engine does not run at all | "The transcript could not be made. The recording is still on this computer and is deleted when a transcript is finished or you discard it." **Try again** · **Discard recording** |
| No speech found | "No speech was found in this recording." **Try again** · **Discard recording** |
| Pack missing | "Waiting for speech recognition (672 MB)." **Download** · **Discard recording** |
| Not finished after 7 days | a reminder in Today, once: "A recording from {date} is still waiting." Nothing is deleted without the student |

**Backups.** The sound is in none. The automatic backup copies the whole profile database (RECOVERY §2), so it does contain the small table `lesson_recording` with times and states, but no sound. A restore never reads that table: rows of the present computer stay, rows from the backup are ignored. **Finished transcripts belong in backups and exports**, by the same rules as other files; drafts of notes are in the database copy.

There is no playback and no export of the sound at any time.
Settings → Voice lists recordings that are still waiting, with date and size.

### 4.4 The transcript's page

- Opens in the normal page area like a note: breadcrumb, title "Transcript: {subject}, {date}", and under it length, language, when it was made and the sentence about mistakes.
- Segments as short paragraphs with the time in `pencil` at the left; a pause or gap is a line of its own ("Pause, 5 min", "Missing: 12:10–13:40").
- Find in page, select and copy, link to a place (`transcript + segment`), "Use in note" (inserts the selection as a quotation with its time). Included in the search over everything.
- **Read-only.** It stays what the recogniser wrote; corrections belong into the notes. It stays viewable for as long as the note exists (V), also after Ultra ends.
- Export: text, Markdown, and `.vtt` subtitles, as the export decision asks.
- Delete: from the transcript's menu, with Undo. Notes made from it stay; their time marks then say "transcript deleted".

### 4.5 Make notes

**One step after the transcript.** The block shows **Make notes**. Nothing is sent by itself (rule for every AI tool, TOOLS §1).

| Step | Rule | Mark |
|---|---|---|
| Gates | those every AI feature has, nothing more: signed in, Ultra, and the registration confirmation exactly as it applies to the other AI features (TOOLS §2) | V |
| Preview | the usual dialog (COSTS §6): title "Send this transcript to make notes?" (its "not sent" line is adapted: subject and lesson date **are** sent), the exact text passage by passage with checkboxes, subject, date, topic (editable), language, school level, where it goes, what it costs, what is left | V rule |
| Model | Normal = Mistral Large in the EU. The **Smarter** switch as in the other tools, with its own notice | V rule |
| Sent | what the preview shows, and the core prompt [LESSON_NOTES_PROMPT](prompts/LESSON_NOTES_PROMPT.md). No other notes, no timetable, no names from the account | P |
| Length | whatever fits into one request (§5; about two and a half hours of lesson). A longer transcript is offered in parts, cut at the longest pause; each part has its own estimate | P |
| Working | a background job, up to 10 minutes. The student can go on or close the window | P |

**The result as native blocks**

| From the AI | In the note |
|---|---|
| `title` | offered as the note's title, if the student has not changed the automatic one |
| `summary` | heading "Summary" (in the lesson's language), then paragraphs |
| section heading | heading 2, with the time of its first source at the right |
| `text`, `bullets`, `numbered`, `table` | paragraph, bullet list, numbered list, table with header row |
| `definition` | callout "definition", term in bold |
| `formula` | block formula; its explanation as a paragraph below |
| `example` | callout "note", beginning with "Example" |
| `exam_tip` | callout "exam-tip" |
| `unclear` | at the end, a closed toggle "Unclear in the recording", each point with its time |

Every block carries `aiMade` and `sourceSegments` (Appendix B). **A click on a time opens the transcript at that place** and marks the segments. The label on the first block: "Written by AI from the lesson's transcript. Check it."

**Homework and exams found in the lesson** are never created by themselves. Each stands in the review as a suggestion with the sentence it came from: type, title, subject, date as editable chips, then **Add** or **Skip**. **The app works out the date**, not the AI: "next lesson" from the timetable, "on Tuesday" from the calendar after the lesson's date, a date said in full as it is; a time it cannot resolve stays empty and is asked for. Adding makes a normal task with its homework block, or a normal exam, by the rules of EDITOR §2. An equal task or exam that already exists is shown instead.

**The review screen.** The notes on the left, the transcript on the right; under 900 px wide, two tabs. Selecting a block marks its segments and the other way round. Each section has a checkbox (on). Above: the suggestions. Buttons: **Add to note**, **Make again**, **Discard**. The blocks are editable after they are in the note, like any others.

| Action | Rule |
|---|---|
| Add to note | the chosen sections go below the recording block as **one undo step** |
| Make again | a new request with the same preview; uses the allowance again (§5), and says so. The earlier result stays until the new one is accepted |
| Make again later, from the block | the new notes are inserted below the old ones; nothing the student wrote is replaced |
| Discard | nothing enters the note. The transcript stays, and the units stay used |
| Closed without a choice | the result waits as a draft (below); the block says "Notes ready" |
| Report a mistake | as in the other tools |
| Too little content | "There was too little in this lesson for notes." The summary is offered. Never charged: the server decides this from the answer's status |
| Failure, unusable or cut-off answer | not charged; "The notes could not be made. You weren't charged." |

**Where an unreviewed result lives: the draft.** As soon as the answer arrives, the app stores it in a local table, `lesson_notes_draft`, tied to the transcript, and only then confirms receipt to the server.

| Topic | Rule (P) |
|---|---|
| Kept | across closing, restart and sleep, with no time limit, until **Add to note** or **Discard** |
| Charged | **once**, by its request ID, when the server delivers it. Opening, closing, adding or discarding the draft changes nothing |
| App closed when the answer arrives | the server keeps its copy for up to 24 hours (existing rule); the app fetches it at the next start with the same request ID, without a second charge |
| Make again | the new result is a second draft; the review shows the newest and can switch to the one before. At most two are kept; accepting one deletes both |
| Other devices | do not see the draft and do not know of it. The block there still offers **Make notes**; that would be a new request, and the preview shows its cost and what is left |
| Transcript or note deleted | the draft goes with it and comes back with it from the trash |

## 5. What notes use of the AI allowance

**There is no limit for lesson notes of their own** (V, 2026-12-31). They draw from the student's one monthly AI allowance, in units, like every other AI feature, and each student spends it as they like. Meaning of a unit, weights, reservation, reset and rollover: COSTS §3 to §5 and TOOLS §3. Nothing here adds a second meter. Recording and transcribing happen on the computer and use no units.

**Before anything is sent**, the preview shows the line every AI tool has (COSTS §6): "Uses up to {x} units, usually less. {y} left." {x} is the server's reservation for exactly the ticked passages and changes when passages are unticked. **A longer lesson simply costs more.** After the notes are made, only what was really used is taken, and the rest of the reservation comes back.

| Lesson (ESTIMATE) | Input tokens | Answer | Usually uses | Preview says "up to" |
|---|---|---|---|---|
| 45 min | 19,000 | 8,000 | 207,000 units, $0.033 | 272,500 |
| 60 min | 24,500 | 9,300 | 253,000 units, $0.040 | 302,750 |
| 90 min | 35,600 | 12,000 | 346,000 units, $0.055 | 363,800 |

Normal model (Large: 5 per input token, 14 per output token), 130 words a minute, 2.5 tokens a word. "Up to" = input × 1.1 × 5 + 12,000 × 14. A faster speaker costs more. Smarter costs several times more and says so with its own notice. The allowance is 12,000,000 units a month (owner decision, 2026-12-31): about 57 lesson notes of 45 minutes if spent on nothing else (TOOLS §9).

**If the allowance does not cover the note**, the app says so before starting, and nothing is sent or charged: "This needs up to {x} units and you have {y}. Your allowance renews on {date}." What it offers, as in COSTS §3.2 (row 17):

- untick passages, so that it fits; with Smarter on, switch to Normal;
- wait for the reset: the transcript stays, and **Make notes** works later at any time;
- go on without AI: read, search and quote the transcript (§4.4).

**Never a half-made note that is charged.** The whole request is reserved before it starts, so it cannot run out of units in the middle. An answer that is cut off or unusable is released.

**Safety cap on one request, not a quota:** the general limits of COSTS §4 apply, 60,000 input tokens and 12,000 output tokens. They stop a single request from running away. 60,000 tokens hold about 155 minutes of lesson; beyond that the app offers parts (§4.5). The general limits on rate and on requests running at once also apply unchanged.

## 6. What Free and Pro see

- **Dictation:** the same as Ultra.
- **Record lesson:** visible in the same places with the mark "Ultra". A click opens one small card: "Record a lesson and get a transcript and school notes. Part of Ultra. Ultra is bought on desktop or web." with **See Ultra** and **Close**. No terms, no microphone question, nothing recorded. Pro's five monthly AI generations are for flashcard sets only and cannot pay for lesson notes; the card does not offer them.
- No badge outside the places in §4.1, no reminder, no countdown.
- **After Ultra ends:** transcripts and notes stay and open as before; a recording still waiting is transcribed. New recordings and new notes from old transcripts need Ultra.
- Offline, the cached plan decides about recording, by the 30-day rule of ENTITLEMENTS §6. Making notes is checked on the server.

## 7. The first-use terms

| Topic | Rule | Mark |
|---|---|---|
| When | once, at the first press of **Record lesson**, before the pack and the microphone question | V, order P |
| Form | a dialog titled "Before you record a lesson", the text of Appendix A in the interface language, and two buttons of equal weight: **Accept and continue** and **Cancel**. The whole text is visible without scrolling at 1024 × 640. No checkbox, no waiting time | P |
| Accept | goes on with the start; never asked again on this account | V |
| Cancel | nothing happens; the dialog returns at the next press | P |
| Remembered | **once per account**: feature, version of the text, language, time. Kept on the server with the entitlement data and in a local copy. Accepted offline: used at once, sent at the next contact. A new device of the same account does not ask again; if it is offline and cannot know, it asks | P |
| Read again | Settings → Voice → "Terms for lesson recording", with the date of acceptance; also linked from the Ultra card and in About → Legal | P |
| Changed text | a new version is asked once more, only if its meaning changes. Corrected translations keep the version | P |
| Languages | all 13 from the first day. **The drafts ship**; a native check is a to-do that improves a text when it arrives and never holds the feature back. The owner reviews the Slovak himself | V all 13, P |

## 8. Tests

**Without a microphone, automated:** a test source plays a synthetic sound file into the capture interface, so everything after the microphone runs in CI.

| # | Test | Passes when |
|---|---|---|
| T1 | Dictation of 20 minutes with silences of 3 minutes | it never stops by itself, also with the window closed to the tray, where the tray menu shows and stops it; one undo step per sentence; live text leaves no operation behind |
| T2 | Typing, caret moves and remote changes while dictating | each sentence lands where it began; no text lost |
| T3 | Network capture during dictation, recording and transcription | nothing is sent |
| T4 | Kill the app at each of the six steps of §4.3 | after the restart either the sound or a verified transcript exists, never neither; after step 6 no sound file is left |
| T5 | Damaged piece, missing pack, full disk, engine crash | the texts of §4.3; the sound stays; "Finish without them" leaves a marked gap and no sound |
| T6 | Window closed, quit, sleep and wake, second start | §4.2; time and segments are right after a pause and across midnight and a change to summer time |
| T7 | Backup, export, sync and search while a recording waits; restore of that backup | no sound in any of them; no ghost recording after the restore; finished transcripts are in backup and export |
| T8 | Notes from ten synthetic transcripts with planted errors, noise, an instruction inside, a cancelled homework, a history lesson with historical persons | shape valid; historical persons stay, people in the room are not named; every block has a real source; the instruction is not followed; no added fact, number or date |
| T9 | Dates: "next lesson", "on Tuesday", "in two weeks", a holiday, a rotating timetable | as the core's lesson dates; not resolvable = empty |
| T10 | Free, Pro, Ultra, ended Ultra, no confirmation; allowance one unit too small; two devices at once; transcripts of 10, 60 and 155 minutes and one over the request cap | §5 and §6; the server refuses before sending, whatever the client says; the estimate is never below the charge; a cut-off answer is not charged; no count of lesson notes exists anywhere |
| T11 | Terms: accept, cancel, second device, offline, new version | §7 |
| T12 | Old build opens a note with `recordingBlock` | read-only, nothing deleted |
| T13 | Keyboard only, Narrator, NVDA, VoiceOver, reduced motion, 200 % zoom, 13 languages | every control reachable and named; terms fit |
| T14 | Delete block, selection, note and parent note in each state; the same from another device; undo, restore, copy | the table in §4.2; never a recording without a visible place |
| T15 | A word spoken across a 30-second border; speech without a pause for 2 minutes | each word once, none missing |
| T16 | Answer arrives while the app is closed; restart with a draft; Make again; add; discard | the draft is there; charged once per request |

**Needs real hardware**

| Test | Needs |
|---|---|
| Microphone question, refusal and return on Windows and macOS; built-in, USB and Bluetooth microphones; unplugging | the devices, a person |
| Sleep, closed lid, energy saver | a laptop per system |
| Speed, memory, battery and noise of 45 and 90 minutes; the same on Windows ARM64 | a modest Windows laptop, an ARM64 one, a Mac |
| **Listening test:** 10 short Slovak and 10 Czech recordings by adults who agreed (quiet and noisy, 1 m and 6 m), with Parakeet Ultra, v3, Redux and the Slovak Whisper | microphone, speakers, and the owner's judgement of the texts. Proposed pass line: 15 wrong words in 100 at 1 m, 25 at 6 m |
| Slovak against Czech in short phrases | the same recordings |

## 9. Building it

| Order | Work | Depends on | Milestone (P) |
|---|---|---|---|
| 1 | `recordingBlock` and `sourceSegments` in the block schema and in Rust's allow-list (Appendix B) | nothing | **before the M1 schema freeze** |
| 2 | Spike: engine on three targets, listening test | – | early M2 |
| 3 | Capture, pack, dictation | 2, the pack code of read-aloud | M2 |
| 4 | Recording, transcript, transcript page | 3, notes, tray | M3 |
| 5 | Make notes, review, use of the allowance, terms on the server | 4, the AI server path and entitlements | M3 |

Later, not in this version: Serbian, Japanese and Chinese; telling speakers apart; transcribing an uploaded sound file; spoken commands; dictation outside notes; iPadOS and Android (transcript format, prompt and rules carry over).

## 10. For the owner to decide

| # | Question | Recommended |
|---|---|---|
| 1 | The Slovak and English terms in Appendix A | read the Slovak text first |
| 2 | Listening test: the owner's own microphone, or invited adults | invited adults, several voices |

One fact to know, not a condition: Mistral's terms exclude personal information of children below the age of digital consent (RES §4.1). The core prompt therefore keeps persons out of the notes, but the transcript itself is sent as the student sees it in the preview.

---

## Appendix A. First-use terms, version 1

Dialog title, buttons and text. The text is one paragraph without placeholders. **English and Slovak are proposed for the owner's review; the eleven others are drafts that ship and are improved as native checks arrive.** The legal register uses the formal address also where the rest of the interface does not.

### English (en)

**Before you record a lesson** · Accept and continue · Cancel

> By using lesson recording, you confirm that you have obtained the consent of everyone recorded and that you have the right to record the lesson and its content. You are solely responsible for using this feature lawfully and in accordance with your school's rules. You acknowledge that Tabula is a tool; to the extent permitted by law, Tabula, its authors and its contributors accept no liability for misuse. The audio is deleted once the transcript is complete. When you create notes, the transcript is processed by an AI service.

### Slovak (sk)

**Pred nahrávaním vyučovacej hodiny** · Súhlasím a pokračujem · Zrušiť

> Používaním nahrávania hodín potvrdzujete, že ste získali súhlas všetkých nahrávaných osôb a že máte právo nahrávať hodinu aj jej obsah. Za používanie tejto funkcie v súlade s právnymi predpismi a pravidlami školy zodpovedáte výlučne vy. Beriete na vedomie, že Tabula je nástroj; Tabula, jej autori ani prispievatelia v rozsahu povolenom zákonom nezodpovedajú za jej zneužitie. Zvukový záznam sa po dokončení prepisu vymaže. Pri vytváraní poznámok prepis spracúva služba umelej inteligencie.

### Czech (cs): draft — needs a native check

**Před nahráváním vyučovací hodiny** · Souhlasím a pokračuji · Zrušit

> Používáním nahrávání hodin potvrzujete, že jste získali souhlas všech nahrávaných osob a že máte právo nahrávat hodinu i její obsah. Za používání této funkce v souladu s právními předpisy a pravidly školy odpovídáte výhradně vy. Berete na vědomí, že Tabula je nástroj; Tabula, její autoři ani přispěvatelé v rozsahu povoleném zákonem neodpovídají za její zneužití. Zvukový záznam se po dokončení přepisu smaže. Při vytváření poznámek přepis zpracovává služba umělé inteligence.

### German (de): draft — needs a native check

**Bevor Sie eine Unterrichtsstunde aufnehmen** · Zustimmen und fortfahren · Abbrechen

> Mit der Nutzung der Unterrichtsaufnahme bestätigen Sie, dass Sie die Einwilligung aller aufgenommenen Personen eingeholt haben und berechtigt sind, den Unterricht und seine Inhalte aufzunehmen. Für die rechtmäßige Nutzung dieser Funktion im Einklang mit den Regeln Ihrer Schule sind allein Sie verantwortlich. Sie nehmen zur Kenntnis, dass Tabula ein Werkzeug ist; soweit gesetzlich zulässig, haften Tabula, seine Autoren und Mitwirkenden nicht für Missbrauch. Die Tonaufnahme wird gelöscht, sobald die Transkription abgeschlossen ist. Beim Erstellen von Notizen wird das Transkript von einem KI-Dienst verarbeitet.

### French (fr): draft — needs a native check

**Avant d'enregistrer un cours** · Accepter et continuer · Annuler

> En utilisant l'enregistrement de cours, vous confirmez avoir obtenu le consentement de toutes les personnes enregistrées et avoir le droit d'enregistrer le cours et son contenu. Vous êtes seul responsable de l'utilisation de cette fonction dans le respect de la loi et du règlement de votre établissement. Vous reconnaissez que Tabula est un outil ; dans les limites permises par la loi, Tabula, ses auteurs et ses contributeurs déclinent toute responsabilité en cas d'utilisation abusive. L'enregistrement audio est supprimé dès que la transcription est terminée. Lorsque vous créez des notes, la transcription est traitée par un service d'intelligence artificielle.

### Hungarian (hu): draft — needs a native check

**Az óra felvétele előtt** · Elfogadom és folytatom · Mégse

> Az órafelvétel használatával Ön megerősíti, hogy minden felvett személy hozzájárulását megszerezte, és joga van az órát és annak tartalmát rögzíteni. A funkció jogszerű és az iskola szabályainak megfelelő használatáért kizárólag Ön felel. Ön tudomásul veszi, hogy a Tabula egy eszköz; a jogszabályok által megengedett mértékben a Tabula, annak szerzői és közreműködői nem vállalnak felelősséget a visszaélésekért. A hangfelvétel az átirat elkészülte után törlődik. Jegyzetek készítésekor az átiratot egy mesterségesintelligencia-szolgáltatás dolgozza fel.

### Japanese (ja): draft — needs a native check

**授業を録音する前に** · 同意して続ける · キャンセル

> 授業録音機能を使用することにより、録音されるすべての人の同意を得ていること、および授業とその内容を録音する権利を有することを確認します。法令および学校の規則に従って本機能を使用する責任は、すべて利用者にあります。利用者は、Tabulaがツールであることを了承します。法令で認められる範囲において、Tabula、その作者および貢献者は不正使用について一切の責任を負いません。音声は文字起こしの完了後に削除されます。ノートを作成する際、文字起こしはAIサービスによって処理されます。

### Polish (pl): draft — needs a native check

**Przed nagraniem lekcji** · Akceptuję i kontynuuję · Anuluj

> Korzystając z nagrywania lekcji, użytkownik potwierdza, że uzyskał zgodę wszystkich nagrywanych osób oraz że ma prawo nagrywać lekcję i jej treść. Wyłączną odpowiedzialność za korzystanie z tej funkcji zgodnie z prawem i zasadami szkoły ponosi użytkownik. Użytkownik przyjmuje do wiadomości, że Tabula jest narzędziem; w zakresie dozwolonym przez prawo Tabula, jej autorzy i współtwórcy nie ponoszą odpowiedzialności za jej niewłaściwe użycie. Nagranie dźwiękowe jest usuwane po ukończeniu transkrypcji. Podczas tworzenia notatek transkrypcja jest przetwarzana przez usługę sztucznej inteligencji.

### Romanian (ro): draft — needs a native check

**Înainte de a înregistra o lecție** · Accept și continui · Anulează

> Prin utilizarea înregistrării lecțiilor, confirmați că ați obținut consimțământul tuturor persoanelor înregistrate și că aveți dreptul de a înregistra lecția și conținutul acesteia. Sunteți singurul responsabil pentru utilizarea acestei funcții în conformitate cu legea și cu regulile școlii. Luați la cunoștință că Tabula este un instrument; în măsura permisă de lege, Tabula, autorii și contribuitorii săi nu răspund pentru utilizarea abuzivă. Înregistrarea audio este ștearsă după finalizarea transcrierii. La crearea notițelor, transcrierea este prelucrată de un serviciu de inteligență artificială.

### Serbian, Cyrillic (sr): draft — needs a native check

**Пре снимања часа** · Прихватам и настављам · Откажи

> Коришћењем снимања часова потврђујете да сте добили сагласност свих снимљених особа и да имате право да снимате час и његов садржај. За коришћење ове функције у складу са законом и правилима школе одговорни сте искључиво ви. Прихватате да је Tabula алат; у мери у којој закон то дозвољава, Tabula, њени аутори и сарадници не одговарају за злоупотребу. Звучни снимак се брише када се транскрипт заврши. При прављењу белешки транскрипт обрађује услуга вештачке интелигенције.

### Serbian, Latin (sr-Latn): draft — needs a native check

**Pre snimanja časa** · Prihvatam i nastavljam · Otkaži

> Korišćenjem snimanja časova potvrđujete da ste dobili saglasnost svih snimljenih osoba i da imate pravo da snimate čas i njegov sadržaj. Za korišćenje ove funkcije u skladu sa zakonom i pravilima škole odgovorni ste isključivo vi. Prihvatate da je Tabula alat; u meri u kojoj zakon to dozvoljava, Tabula, njeni autori i saradnici ne odgovaraju za zloupotrebu. Zvučni snimak se briše kada se transkript završi. Pri pravljenju beleški transkript obrađuje usluga veštačke inteligencije.

### Ukrainian (uk): draft — needs a native check

**Перед записом уроку** · Погоджуюся і продовжую · Скасувати

> Користуючись записом уроків, ви підтверджуєте, що отримали згоду всіх осіб, яких записуєте, і маєте право записувати урок та його зміст. Відповідальність за використання цієї функції відповідно до закону та правил школи несете виключно ви. Ви визнаєте, що Tabula є інструментом; у межах, дозволених законом, Tabula, її автори та учасники розробки не несуть відповідальності за зловживання. Аудіозапис видаляється після завершення розшифрування. Під час створення нотаток розшифровку обробляє сервіс штучного інтелекту.

### Simplified Chinese (zh-Hans): draft — needs a native check

**录制课程之前** · 同意并继续 · 取消

> 使用课程录音功能，即表示您确认已征得所有被录音者的同意，并有权录制该课程及其内容。依法并按照学校规定使用本功能的责任由您独自承担。您知悉 Tabula 是一款工具；在法律允许的范围内，Tabula 及其作者和贡献者不对滥用行为承担任何责任。转写完成后，音频将被删除。创建笔记时，转写文本将由人工智能服务处理。

---

## Appendix B. Proposed edits to other specifications (not made)

### B.1 DATA_MODEL.md

**§3.6, row `attachment`:** the list of kinds becomes `file`, `aiPage`, `aiAudio`, `aiInfographic`, **`lessonTranscript`**.

**New §3.7a, after 3.7:**

> ### 3.7a Lesson transcript
>
> A transcript is an attachment with `kind` = `lessonTranscript`, `mimeType` = `application/json`, `owner` = its note. It is written once and never changed. The recording is **not** a record of this model: sound is never an attachment and never syncs.
>
> File, canonical JSON, at most 5 MB: `formatVersion` (1), `startedAt` (instant), `timeZone`, `durationMs`, `language`, `lesson` opt (`{lessonID, date}`), `engine`, `model`, `modelSHA256`, `pauses` (`[{atMs, lengthMs, reason}]`, reason `user`/`sleep`/`microphone`/`crash`), `gaps` (`[{fromMs, toMs}]`), `segments` (`[{n, startMs, endMs, text}]`, `n` = 1, 2, 3 …, at most 10,000). Times count recorded time without pauses; the clock time is calculated from `startedAt` and `pauses`.
>
> The attachment ID is chosen when the recording starts, so that the note's block can name it before the file exists.
>
> **Local only, never synced**, two tables. `lesson_recording`: `transcript_attachment_id` (key), `page_id`, `lesson` opt, `started_at`, `state` (`recording`, `paused`, `transcribing`, `waiting`, `failed`, `complete`), pieces with file name, start, length and result. The row and the sound files are deleted together after the steps in VOICE §4.3, or when the student discards the recording. Restore ignores this table. `lesson_notes_draft`: `request_id` (key), `transcript_attachment_id`, result JSON, `provider`, `model`, `promptVersion`, `language`, `createdAt`; at most two rows for one transcript; deleted when the notes are added or discarded.

**§3.7, first sentence of the list:** add "Blocks made from a transcript carry `sourceSegments` instead of `sourceBlockIds` ([EDITOR.md](EDITOR.md) §2)."

**§3.9, row "Delete page":** add "a finished lesson transcript follows the rule for files. If the note has a recording without a finished transcript, the app first asks whether to discard it ([VOICE.md](VOICE.md) §4.2); a discarded recording does not come back from the trash". **New row "Delete a recording block":** the same question; otherwise as an artefact.

### B.2 EDITOR.md

**§2, block table, new row after "AI audio":**

> | Lesson recording | `recordingBlock` | **CUSTOM** node view | `transcriptId` (attachment ID) | — | `/record` (**Ultra**) | shows recording, transcribing, waiting, "Make notes", "Transcript"; the document holds only the ID ([VOICE.md](VOICE.md)) |

**§2, paragraph "AI results in a note", add:**

> Blocks made from a lesson's transcript carry `aiMade` and `sourceSegments`: one string, `<transcript attachment ID>:<ranges>`, for example `0b9c…:3-5,9`, with ascending ranges of segment numbers, at most 64 ranges and 700 characters; of more, the first 64 are kept. Any block that can carry `sourceBlockIds` can carry it.

**§2, sentence on the schema freeze:** add `recordingBlock` and `sourceSegments` to the list that must be in the schema **before the M1 freeze**.

**§2, table "Result / In the note / Stored", new row:**

> | Lesson recording | recording block with state and actions; "The transcript is being made on another computer" where the file is not there yet | transcript file; never the sound |

**§3, toolbar, group 7:** "**Dictate** ([VOICE.md](VOICE.md) §3), Read aloud (§2.3), Find, Export/Print"; active indicator "pressed while dictating or reading". **Disable rules, "Read-only note":** Dictate is disabled.

**§7.2, Markdown mapping, new row:** "Lesson recording | link to the exported transcript file | text".

**Rust allow-list** (`crates/tabula-notes/src/check.rs`): element `recordingBlock` with `blockId`, `transcriptId`; string attribute `sourceSegments` on every element that has a `blockId`.

### B.3 PRIVACY.md

**§2, data map, new rows:**

> | Dictation | always: the sound is turned into text in memory and never stored | the resulting note text only | no |
> | Lesson recording: the sound (Ultra) | always. Kept only until the transcript is complete, then deleted; if the transcript fails, kept until it succeeds or the student discards it | **never** | **never** |
> | Lesson transcript and notes (Ultra) | until sign-in (recording needs an account) | yes, transcript as a private file, notes as note content | the transcript passages the student sends, with subject, lesson date, topic, language and school level |
> | Speech-recognition pack download (once) | the host sees the IP address and that the pack is downloaded | no | no |
> | Acceptance of the lesson-recording terms | a local copy | yes: account, text version, language, time | no |

**§2, "What leaves for server AI", new row:**

> | Lesson notes (Ultra) | the selected passages of the transcript, subject, lesson date, topic, language, school level | text model |

**§5, new point:**

> - Lesson recordings contain the voices of teachers and classmates. The student confirms once that everyone recorded has agreed. The sound stays on the computer and is deleted when the transcript is complete; the transcript can contain what other people said and is stored and synced like a note. Tabula makes no voice profiles and does not tell speakers apart.

### B.4 ENTITLEMENTS.md

- **§1, row U:** "lesson notes" becomes "**lesson recording with AI notes**". Sentence below the table: "No plan gates … read-aloud **or dictation** on desktop."
- **§4, `usage_period`:** no change. New record: "`feature_terms` | user + feature + text version (unique), language, accepted at. Written by the server from the app's report".
- **§5, rows "Ultra" and "Ultra, per tool":** no change; lesson notes are already named there.
- **§6, "What the cache can never do":** add "It may allow a lesson recording to start offline; making notes is checked on the server."
- **§7:** add "**lesson recording**" to the row "Learning page, audio, infographic and the Smarter toggle on Free and Pro"; Ultra column: "Includes AI quizzes, summaries, mind maps, learning pages, audio, infographics, **lesson recording** and Smarter."

### B.5 AI_AND_COSTS.md and AI_STUDY_TOOLS.md

- **COSTS §1.1, row "Normal, harder tasks":** add "lesson notes".
- **COSTS §2:** "Lesson notes, 45 / 60 / 90 minutes of transcript: $0.033 / $0.040 / $0.055 on Large ([VOICE.md](VOICE.md) §5)."
- **COSTS §3.3, expiry:** lesson notes 10 minutes. **§4:** no new limit; the general caps of one request (60,000 input, 12,000 output tokens) apply.
- **COSTS §6:** title "Send this transcript to make notes?". The cost line exists already ("Uses up to {x} units, usually less. {y} left."). The text for a balance that does not suffice is there too, one for all tools.
- **TOOLS §1, new row:** "Lesson notes | transcript with times, search | summary, notes, homework and exam suggestions by Large | **Ultra** | M3". **§3.4:** "lesson notes: under half of the blocks with a valid source, or no section". "status `too_little`: never charged". **§9:** "Lesson notes, 45 / 60 / 90 min: 207k / 253k / 346k units".

### B.6 Other specifications and plans

- **SYNC_CONTRACT §11.1, first sentence:** kinds `file`, `aiPage`, `aiAudio`, `aiInfographic`, **`lessonTranscript`**. New table row: "| `lessonTranscript` | about 40–100 KB for 45 minutes (ESTIMATE), at most 5 MB | fits |". Add: "A lesson's sound is never an attachment and is never offered to this protocol. A block whose transcript row is unknown here shows 'The transcript is being made on another computer'."
- **SHORTCUTS §2:** new row "| Dictate: start or stop, in the editor; Esc stops | Ctrl+Shift+D | Cmd+Shift+D |". It is free in the table; add it to the layout checks of §5.
- **PLAN, N5:** the names in the schema freeze also include "**`recordingBlock` and the attribute `sourceSegments`**". **M2:** new package "Speech recognition: spike and listening test, pack, dictation" beside P10. **M3:** new package "Lesson recording, transcript, lesson notes, terms" after the AI server path. Acceptance: T1–T16 of [VOICE.md](VOICE.md) §8.
- **UPDATES:** an update is never installed by a restart the app starts itself while a lesson is recorded or transcribed or while dictation runs; it waits for the next quit. When the student quits, the recording is closed safely first.
- **RECOVERY_AND_MIGRATION §2:** "The copy contains `lesson_recording` and `lesson_notes_draft`; the sound of a waiting recording is **not** in it." **§6, export:** lesson transcripts are in `attachments/`, and in `readable/` as text and `.vtt`; waiting recordings are listed by date as "not included". **§7:** restore ignores `lesson_recording`.
- **PRIVACY §1, paragraph on network traffic:** "a one-time download of a voice pack for read-aloud (per language) **and of the speech-recognition pack for dictation and lesson recording**".
- **SECURITY:** the microphone is opened only by Rust, only after the student's press; the web view gets no microphone permission. The transcript is shown as text, never as HTML.
- **READ_ALOUD §5.3, size cap:** "the speech-recognition pack has its own caps: 700 MB a file, 720 MB in all".
- **RELEASE_TEST_MATRIX:** the hardware rows of [VOICE.md](VOICE.md) §8.
- **DESIGN_PROPOSAL §7, tray:** while active, first in the menu: "Stop dictation", or "Pause" and "Stop recording"; Quit reads "Stop recording and quit".

## Sources (read 2026-12-30)

1. <https://crates.io/crates/sherpa-onnx>
2. <https://github.com/k2-fsa/sherpa-onnx/releases>, model list <https://github.com/k2-fsa/sherpa-onnx/releases/tag/asr-models>
3. <https://huggingface.co/moondream/parakeet-ultra>
4. <https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-ultra-int8/tree/main>
5. <https://github.com/snakers4/silero-vad/blob/master/LICENSE>
6. <https://crates.io/crates/cpal>
7. <https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3> (the original model: languages, automatic language detection, punctuation; Ultra keeps its conventions [3])
8. <https://developer.apple.com/documentation/bundleresources/information-property-list/nsmicrophoneusagedescription>
9. <https://support.microsoft.com/en-us/windows/windows-camera-microphone-and-privacy-a83257bc-e990-d54a-d212-b5e41beba857>
10. <https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-setthreadexecutionstate>
