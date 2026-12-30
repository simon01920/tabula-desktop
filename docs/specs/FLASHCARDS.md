# Flashcards and quiz specification

Status: P1 proposal. **Nothing is built or measured.** Related: [EDITOR.md](EDITOR.md), [PRIVACY.md](PRIVACY.md), [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md), [AI_AND_COSTS.md](AI_AND_COSTS.md), [ENTITLEMENTS.md](ENTITLEMENTS.md), ADR-0003 (authority), ADR-0005 (spaced repetition). Milestone: M2 (on-device cards and quiz, review); server generation M3.

**Tags:** **O** = observed 2026-12-29 (`formats` = formats/SRS study, `CRDT` = editor/CRDT study); **A** = assumed; **P** = proposed (all untagged design rows).

## 1. Two ways to get cards

| | Extraction on this computer | Generation on a server |
|---|---|---|
| In student words | "Tabula picks out questions and answers **you already wrote**." | "An AI **writes new questions** from text you send." |
| Good at | toggles, term lists, tables | plain paragraphs, rewording |
| Cannot | invent questions or summarise | be guaranteed correct: check every card |
| Network | none; nothing is sent anywhere | the shown text is sent |
| Price | free, unlimited, every plan | none on Free; Pro and Ultra, counting and limits: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §3, [ENTITLEMENTS.md](ENTITLEMENTS.md) |
| Starts | when you press the button | only when you press the button; never automatic, never as a fallback |

Writing a card by hand and reviewing cards are free on every plan.

## 2. On-device rules

Deterministic, over the page structure or extracted file text (O: formats recommends this; precision ratings are A).

| Rule | Example (invented) | Card(s) | Default | Known failures |
|---|---|---|---|---|
| Toggle | summary "What drives the Vell tide?" · body "Both moons pulling together." | Q = summary, A = body | on | summary that is just a title ("Extra"); empty body (skipped); very long body (flagged) |
| Term — definition | "Lumen drift — slow colour change in a heated crystal" | term → definition, optional reverse | on | term ≤8 words and definition ≥3 words. Colon form is weaker. Rejected: URLs, times (`8:15`), lines starting "Note:", "Example:", "Pozn.:", "Príklad:". Dashes used as punctuation still give false cards |
| Two-column table | header `Harbour signal | Meaning`; row `Red pennant | Channel closed` | col 1 → col 2 per row, header skipped, optional reverse | on | table used for layout or comparison; no header row (first row lost: preview says "first row treated as header", one click to include); merged cells skip the row |
| Highlight → cloze | "The charter was signed by **[the Reed Council]**." (highlighted) | sentence with a blank | on | decorative highlighting; a whole sentence highlighted (skipped); several highlights give several cards |
| Bold → cloze | "A **skerry post** marks shallow water." | sentence with a blank | off, offered as "suggested" | bold used for emphasis, labels |
| Heading + first paragraph | "Dock rotation" + first paragraph | "Dock rotation?" → paragraph | off, "suggested" | paragraph is an introduction, not an answer |

No rewriting, summarising, wrong-answer options or Slovak inflection handling: these need a language model (O: formats). Prompts stay neutral ("Define: …").

## 3. Flow

| Step | On device | Server |
|---|---|---|
| 1 Choose source | current note; a subject (its pages, each with a checkbox); selected files | selection, one page or chosen files; a subject lists pages with checkboxes. Never a whole workspace in one action |
| 2 Before running | rules on/off | preview of the **exact text** to be sent, plus file name, page range, size, provider and region; bytes sent equal what is shown ([PRIVACY.md](PRIVACY.md) §6). **Normal** models by default. **Smarter is Ultra only**: Pro always runs on Normal and sees the toggle marked "Ultra"; for Ultra it shows its disclaimer with what it takes from the allowance above Send ([AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §3.1). Allowance left is shown; closing before Send costs nothing. Age gate: AI_STUDY_TOOLS §2 |
| 3 Run | local, cancellable, progress per page | progress; no silent retry that costs a generation |
| 4 Preview list | each card: front, back, rule or "AI", source excerpt, duplicate flag | same |
| 5 Decide | accept, edit, reject per card; select all; keys: ↑/↓, `A` accept, `E` edit, `R` reject (also listed in [SHORTCUTS.md](SHORTCUTS.md)) | same |
| 6 Save | only accepted cards are written, in one undoable action | same |

Every card keeps a source link: page id + block id (+ rule). File cards keep attachment id + page number. Clicking opens the source. A table row or cloze also keeps a row or span key so two cards from one block stay distinct (P).

| State | Shown to the student |
|---|---|
| Empty result | "No cards found" + which rules ran, one example of each pattern, "Make a card by hand". Never an automatic offer that sends text |
| Partial processing | "Read 34 of 40 pages. 6 pages are pictures and were skipped." Cards from read parts are usable; skipped pages listed |
| Cancelled | on device: cards found so far stay in the preview, marked incomplete. Server: a cancel after the start still counts (AI_STUDY_TOOLS §3.4). Nothing saved until accepted |
| Failed file | named with reason; other files continue |
| Preview closed unsaved | kept on this device until discarded |
| Server offline, refused or out of allowance | plain message; offline or refused sends nothing and charges nothing. The server's checks decide the charge and release an unusable result ([AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §3.4) |

## 4. Duplicates, changes and history

Card fields (P, from O: formats): `id, source_note_id, source_block_id, kind, front, back, content_hash, suspended, created/updated/deleted_at`. The review log is separate and append-only.

| Case | Rule |
|---|---|
| Exact duplicate (NFC, lower case, collapsed spaces/punctuation, front+back) | not created; preview shows "already exists" |
| Possible duplicate (same front, or differs only by diacritics) | warning; student decides. Diacritics can change meaning, so never merged automatically |
| Regenerate, same block + rule + row/span, text unchanged | nothing happens |
| Source edited | preview shows old vs new; Update keeps card id, review history and schedule; optional "start over" adds a reset entry, deletes nothing; Keep old leaves the card |
| Card edited by hand, then source edited | hand edit wins unless the student picks the new text |
| Previously rejected candidate | stays rejected for the same content hash |
| Source block, page or file deleted | card stays and stays reviewable, labelled "source removed" |
| Block moved, or split/copied | move keeps the link; a copy gets a new block id and does not steal the link |
| Server regeneration (different wording) | cannot be matched reliably: shown as new candidates with possible-duplicate flags |
| Card deleted by the student | soft delete; review log kept; restorable |

**History is never removed by regeneration, source changes or card deletion.** Only full account/workspace deletion erases it (GDPR, [PRIVACY.md](PRIVACY.md)).

## 5. Files

### 5.1 Types and limits (limits are PROPOSED, unmeasured)

| Type | Extractor (licence) | Limit | Notes |
|---|---|---|---|
| Text PDF | `pdfium-render` (MIT/Apache) + bundled pdfium; fallback `pdf-extract` (MIT) (O: formats) | 25 MB, 200 pages; page-range picker | test Slovak diacritics on real handouts first (A: fallback may break them) |
| DOCX | `zip` + `quick-xml` (MIT) | 25 MB, 100 MB unzipped | text, tables, bold, highlight |
| PPTX | same | 25 MB, 100 MB unzipped, 200 slides | slide order from presentation relations; notes included |
| Markdown | `comrak` (BSD-2) | 5 MB | same rules as notes |
| TXT | built in | 5 MB | detect CP1250 |
| Scanned PDF, images | none in v1 | — | "These pages are pictures. Tabula cannot read text in pictures yet." |
| Encrypted, corrupt, other types (incl. old `.doc`/`.ppt`, spreadsheets) | none | — | named, reason given, nothing partially saved |

Also: at most 500 candidates per run; a time limit per file; parser crashes must not take down the app; content is data and is never executed; macros ignored ([SECURITY.md](SECURITY.md)). A scanned page is detected by near-zero extracted text (A: threshold to tune).

### 5.2 OCR

| | |
|---|---|
| Recommend | **not in v1**; detect picture pages and say so |
| Alternative (v1.x) | `tesseract.js` (Apache-2.0) with bundled Slovak + English data; native Tesseract is better performing but a large cross-platform build (O: formats, L) |
| Missing evidence | diacritic error rate on 20 real pages; package size and speed on a low-end PC; whether macOS Vision supports Slovak (unverified); Windows OCR Slovak is an optional OS feature that may be absent (A); how often students' handouts are scans |

## 6. Review

**Algorithm (ADR-0005):** FSRS-7 via the `fsrs` crate (BSD-3, exact version pinned, 7.0.0 today) in the Rust core, default parameters, no optimiser in v1 (O: formats). No retention percentage claims in the UI or marketing: none is proven for school students.

| Grade | Key | Meaning |
|---|---|---|
| Again | `1` | did not know |
| Hard | `2` | knew with effort |
| Good | `3` | knew |
| Easy | `4` | instant |

Session-only keys below; app-wide assignments live in [SHORTCUTS.md](SHORTCUTS.md).

| Key | Action |
|---|---|
| `Space` / `Enter` | show answer (grade keys do nothing before this) |
| `Ctrl/Cmd+Z` | undo last grade (adds an undo entry; deletes nothing) |
| `E` / `S` / `O` | edit / suspend / open source |
| `Esc` | leave the session |

| Topic | Rule |
|---|---|
| Session | choose subject or deck; due cards first, then new up to a daily limit; progress "7 of 20"; ends with "Done for today"; no streak penalties. Buttons show the next interval |
| Interruption | each grade is committed at once; reopening (also offline) rebuilds the queue from stored state, so graded cards are not repeated and the unanswered card comes back with its answer hidden |
| Time stored | `reviewed_at` as UTC milliseconds + local time zone |
| What a "day" is | local date with rollover at 04:00 (A: common convention), in the device's current zone. `due_at` is an instant; due today = before the next rollover. Travel may make one day shorter or longer; accepted |
| Clock errors | negative elapsed time counts as 0; ties ordered by entry id |
| Daily limits | counted from all synced log entries since the rollover; two offline devices can exceed a limit |

### 6.1 Sync

| Data | Rule |
|---|---|
| Cards | structured rows, last-write-wins |
| Review log (incl. undo and reset entries) | append-only, merged by union on id; **never last-write-wins** |
| Schedule (stability, difficulty, due) | derived by replaying the card's log in (`reviewed_at`, id) order; a cache, never synced as truth. Parameter and algorithm version stored with entries |
| Session queue, window state | not synced |

Requires an account only for sync; review works fully offline. Review history is never sent to an AI provider ([PRIVACY.md](PRIVACY.md) §2).

## 7. Tests

| Test | Procedure | Pass |
|---|---|---|
| Rules | golden fixtures per rule, including the failure cases | exact expected candidates |
| Unsupported file | image, `.xls`, encrypted PDF, zip bomb, truncated DOCX | named error, no card, no crash, limits hold |
| Empty result | page with plain prose only | empty state; no network request |
| Partial processing | PDF with mixed text and picture pages; cancel halfway | correct page counts; skipped pages listed; nothing saved unaccepted |
| No network on device path | run all sources with network blocked and monitored | zero requests |
| Server preview | capture the request | body equals previewed text; nothing extra; no call without the button |
| Duplicate handling | run twice; edit source; rerun; diacritic-only variant | no second copy; update keeps history; variant flagged only |
| Source deleted | delete block, page, attachment | card reviewable, "source removed", history intact |
| Offline resume | grade 5, kill the app, reopen offline | 5 entries, queue continues at card 6 |
| Two devices, same card offline | grade A = Good, B = Again, sync in both orders, deliver twice | both logs kept once each; identical schedule on both |
| Undo | grade, undo, sync | undo entry; schedule equals pre-grade on both |
| Day boundary | review at 03:59 and 04:01; DST change; time-zone change | due list follows §6 rule |
| Keyboard only | generate, preview, review a session | no mouse needed; answers announced by screen reader |

## 8. Owner choices

| Choice | Recommended default | Strongest alternative | If deferred | Latest useful point |
|---|---|---|---|---|
| Rule defaults | toggle, term, table, highlight on; bold, heading off | explicit markup only (`Q :: A`): no false cards, less magic | recommended defaults ship | before M2 |
| OCR | out of v1 | tesseract.js in v1 | picture pages skipped | after the 20-page accuracy trial |
| File types | PDF, DOCX, PPTX, MD, TXT | notes + PDF only (less work) | list stands | before M2 |
| Daily rollover | 04:00, adjustable later | midnight | 04:00 | before M2 |
| New cards per day | 20 (A) | no limit | 20 | before M2 |
| Users without the 18+ confirmation and non-Google server AI | **open**, no recommendation: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §12 choice 7 | 18+ unlocks all server AI, or a guardian-consent step | they get no server AI; on-device unaffected | before M3 |

## 9. Quiz

A quiz is a set of question rows; its block in a note holds only `quizId` ([EDITOR.md](EDITOR.md) §2). Two kinds: **choice** (pick an option) and **recall** (answer, reveal, "I knew it" / "Not yet").

| | On this computer (free, unlimited, M2) | Written by AI (M3) |
|---|---|---|
| Source | the student's cards of a note, deck or subject | selected blocks, page or files, with the preview of §3 |
| Questions | each card as recall; choice uses other cards' answers as wrong options (needs 4+ different answers; can be obvious) | new questions, wrong answers and explanation |
| Model, mode, cost | none | Normal; Smarter for Ultra only, with the disclaimer; model, counting and limits: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §3, §4 |
| Guard | — | a question without an existing source block is dropped; student edits or reports; charging of unusable results: §3.4 there |

| Data (P) | Rule |
|---|---|
| Quiz, question | kind, prompt, options, correct answer, explanation, source link as in §3; edited rows keep their id; deleting a block keeps the quiz |
| Attempt | append-only log like the review log ([DATA_MODEL.md](DATA_MODEL.md) §3.6): one row per answered question, never overwritten. **Syncs** when signed in, merged by union on id; scores are computed from it. Never sent to an AI provider |
| Schedule | a quiz answer does **not** change a card's review schedule |

| Test | Pass |
|---|---|
| Device quiz with 3 and with 4+ cards, duplicate answers | no choice question under 4 different answers; correct option appears once; no network request |
| AI result with an unknown source block or malformed question | question dropped; charge follows AI_STUDY_TOOLS §3.4 |
| Attempt, kill the app, reopen offline; delete and restore the block | attempts and quiz intact |
| Two devices answer the same quiz offline, sync in both orders, deliver twice | every attempt kept once; same scores on both |
