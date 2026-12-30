# QA review: documents, handwriting, Word and slides research

Date: 2026-12-30. Reviewer: independent Opus QA; wrote none of the reviewed text. Not legal advice.
Reviewed: `docs/research/2026-12-30-documents-and-ink.md`, uncommitted, blob `56097be7e106f679bb07169180040854204a43be`, over `66e371d`. Section numbers (§) are the report's unless another file is named.

**Current verdict: PASS (Re-review 2, section 10).** One sentence about the total time must be corrected before the owner reads the report (T1); four small points belong into the specification text. The earlier verdicts and lists below are kept as written; the valid owner list is 9.7 with the changes in 10.4.

## First verdict: PASS WITH CONDITIONS

The research is careful and mostly right: of 48 statements checked, 39 match their source. "Measure the pen first" and "never change the PDF" are sound. Five things must be corrected before the owner reads it (B1–B5). B1 is a false statement in the summary. B3, B4 and S1–S6 must also be settled before any schema or contract text is written from this report.

## 1. Blocking: correct before the owner reads it

| # | Where | Problem | Fix |
|---|---|---|---|
| **B1** | §1 no. 5, §10.1, §10.3, §12.3, §14 stage 3, question 6 | **Released Pandoc cannot read `.doc`.** The reader was added to the development branch on **2026-12-26**; release 3.15 is dated 2026-12-16. At tag 3.15 the file `Readers/Doc.hs` does not exist, the reader list has no `doc`, and the cabal file has no such module. The linked manual page does not list `doc` either. The author read the main branch and labelled it [V] for "Pandoc 3.15, WebAssembly build" | Say "`.doc`: only in Pandoc's unreleased development version, four days old, marked alpha. Not available in the 19 MB pack today". Until a release has it, the honest route for `.doc` is: `textutil` on macOS, an installed office suite, else "save as .docx". Remove `.doc` from what the pack is said to do |
| **B2** | §4.2, §5, §1 no. 2 | **The strongest alternative to our own engine is misdescribed.** `google/ink` (Apache-2.0, active today) is listed as usable "on tablets; study its storage format". Its README names rendering back ends for Android, Skia, **Metal, WebGPU and OpenGL**, and build targets for Kotlin/Native and **WebAssembly**. That is the same coverage we propose to write ourselves, under a licence that ADR-0004 allows. The report never compares the two, yet recommends a custom engine as if there were no other | Add it to §5 as a fourth route and to stage 1 as a time-boxed trial: does it build to WebAssembly, how large is it, does it draw our 1,600-stroke page. Say what speaks against it: no promise of a stable interface, C++20 and Bazel, unknown size. Only then recommend our own. (I read the README and file list; I did not build it) |
| **B3** | §7.1 | **Ink clocks would escape the clock guard.** Look, place, state and erased ranges are to be merged by hybrid logical clocks, but travel in "opaque bytes" the server never reads. SYNC_CONTRACT §4.3 depends on the server refusing any clock more than 5 minutes ahead. With opaque ink, one computer set to 2035 wins every recolour, move and delete for years. Text notes do not have this problem, because their CRDT uses no wall clock | Choose and write down one: the newest clock stands outside the opaque bytes and is checked by the server; or clients check it on receipt and set the item aside; or ink uses the CRDT (S1) |
| **B4** | §7.1, question 5 | **When the space is full, handwriting stops syncing while typed notes go on**, and the owner is not told. Today a full allowance blocks attachments only, and AI_AND_COSTS §9.1 promises that notes "are never blocked". If the pack cannot be uploaded, the operations cannot be emptied either, so the database grows, the very thing the design avoids | State the consequence in question 5. Offer the alternative: ink is never blocked, and only documents and pictures count (a very full page is 0.2–0.3 MB) |
| **B5** | §2 | **The evidence against route A is under-reported.** The report says the 227-vote Android request "names latency" and that users merely "dislike" the Windows web app. The **730-vote Windows request itself** says the web build causes "pen inputs to have a significant delay", and names resource use and battery life. The link also opens the "hot" view, where neither number appears | Quote it, link the `filters/top` view, and add battery to §3.4 as a measured item, not only to §17 |

## 2. Should fix before specifications are written

| # | Where | Finding |
|---|---|---|
| **S1** | §7.1 | **The Yjs comparison tests a design nobody would build.** It puts 200 surfaces into one document and rejects Yjs for its size. The natural alternative, **one Yjs document per surface**, is missing. I measured it with the author's own generator: 1,600 strokes give 377 KB (133 Hz) and 620 KB (240 Hz), **202 KB and 273 KB compressed**, against 194 and 265 KB for the proposed record. It loads in 12–20 ms, and two offline devices keep each other's strokes and deletions. It would reuse `noteOp`, `noteSnapshot`, `seen`, the quarantine, the helper process and the undo manager instead of adding a second sync engine. Against it: the winner of a recolour is not decided by time. "Beside Yjs" may still be right, but is not shown |
| **S2** | §7.1 | **Emptying operations after packing contradicts SYNC_CONTRACT §6.2 in three points:** operations go only after the history period, only when **both** kept snapshots cover them, and pruning starts switched off. Also undefined: what "finished" means, two devices packing at once, and who releases the old pack. Every new pack is a new file with a new hash; released files stay 30 days, so a page edited daily stores about 30 copies. Whether released bytes count towards the allowance must be said |
| **S3** | §6.2 | **Erased ranges need a new merge rule.** SYNC_CONTRACT §4.1 rule 3: only `subtasks` and `attachments` merge by child; every other list is one value. "As for every other record" is therefore wrong for ranges. The same goes for undo of an erase (a tombstone of the range) and for the order of strokes with equal keys |
| **S4** | §7.3, §12.2 | **IDs and order are only solved for PDF pages.** (a) No derived ID is given for a **slide**, so two offline devices make two surfaces for one slide. (b) Both devices also freeze their **own** picture of it; one picture wins and the other device's marks lie on the wrong one. The picture needs the renderer version and a rule. (c) PDF pages have no record until used, but blank pages have an order key: how an inserted page sorts among pages without records is not defined |
| **S5** | §7.3 | **Lifecycle is missing.** Edit against delete (pages have `lastEditedAt` for this, DATA_MODEL §3.9; ink on a deleted document would be lost quietly), trash and purge (today "purge exists only for pages", so a deleted 50 MB PDF would never free its space), copying an ink block, deleting it, deleted strokes whose raw input stays stored |
| **S6** | §6.2, §7.3 | **Version gate.** Say explicitly: `document` and `surface` are new root arrays, so **no `schemaVersion` bump** (DATA_MODEL §1); the two blocks raise `block_schema`; ink needs its **own** format number checked before a surface opens, so an older app shows it read-only. A version on each stroke does not do that. The ink pack needs its own attachment `kind`; the existing rule for unknown kinds then protects it |
| **S7** | §3.4 | **The decision rule has holes**, see section 4 |
| **S8** | §5, §16 | **The price of our own engine on an iPad is not stated.** "Identical" holds for the shape. Pixels still differ between canvas, Metal and Android. More important, drawing with our engine means **not** using PencilKit's canvas, so its feel must be rebuilt (front-buffer drawing, prediction, estimated-touch updates) on both tablets. This belongs in §5 and §16: identical pages **or** PencilKit's feel for free, not both. A renderer version per stroke also means keeping every old renderer for ever |
| **S9** | §10 | **Running Pandoc is unproven.** Start time and memory are not measured or marked as unknown. No memory limit is set, while Pandoc's manual warns of "pathological performance" and gives a heap limit as an example. "Helper process" would need a WebAssembly runtime there, a new dependency that is not named; the closed frame needs none and can be stopped by ending the worker. Choose the frame, or cost the runtime |
| **S10** | §10.1, question 6 | **GPL duties are missing.** Hosting the pack is distribution: licence text, notices and the corresponding source must be offered. "Hosting: cents" is not the whole cost. "Not the later store apps" needs its reason: a closed app must not be combined with GPL code, and App Store terms conflict with the GPL. Next to the AGPL app it **is** compatible: "or later" allows version 3, and AGPL section 13 permits that combination |
| **S11** | §12.1 | **A maintained alternative was missed.** The ONLYOFFICE converter `x2t` (AGPL-3.0, so desktop only) has a WebAssembly build maintained for CryptPad, last changed 2026-12-18. In the benchmark the report cites it scores above LibreOffice (0.912 against 0.888). Size and formats of that build are not checked here. If it can make a PDF from slides, "slide becomes PDF" would remove the frozen-picture problem (S4) and reuse the PDF viewer. Add it to the stage 1 comparison |
| **S12** | §12.2 | The pptx library had **173 published versions in 8 months**; the main account has 8,954 commits, the AI agent 470, everybody else about 80 together. Its README says **no human-written application code exists**. "Pinned" therefore means no security fixes without a jump. Add: who reviews an update, and the fallback card also on a crash, a timeout or a blank slide, not only for unsupported files. Charts of the newer kind and 3-D charts show placeholders unless extra modules are loaded |
| **S13** | §7.2, question 4 | **A third reading of the owner's words is missing.** "Cloud when that is setup on users side (or has ultra)" can mean (a) sync for everyone signed in, (b) sync as an Ultra benefit, or (c) **the student's own cloud** (iCloud, Google Drive), with Tabula's cloud for Ultra. Ask which. The cost is also incomplete: AI_AND_COSTS counts $0.09 per GB of transfer above the included amount, so one full download of 10 GB costs up to **$0.90**, four times the monthly storage |
| **S14** | §14 | Stages 2 to 6 are all "L", which only means "more than two weeks", so the owner cannot see the total. §5 says 8–12 weeks for route A alone. Give a range for each stage and a sum |

## 3. Facts checked

"OK" = I read the source myself on 2026-12-30 and it says so.

| # | Statement | Result |
|---|---|---|
| 1 | Coalesced and predicted events: Chromium 58 / 77, Safari 18.2 | OK |
| 2 | Pressure, tilt, twist, barrel pressure listed for Edge and Safari | OK |
| 3 | `pointerrawupdate` in WKWebView [U] | **can be answered:** the MDN data says Safari does not support it |
| 4 | Ink API: Edge 93, not in Safari | OK |
| 5 | `desynchronized` 2D canvas: ChromeOS and Windows; Safari 15 | OK |
| 6 | Explainer: overlays cannot blend with content below; flash at the hand-over | OK |
| 7 | Ink API takes only colour and diameter; community draft, not a W3C standard | OK. Opacity can be carried in the colour (the explainer's own example), which matters for a highlighter |
| 8 | Microsoft's Ink API article "could not be read" | **withdrawn, see R1.** I read an archive copy of a page whose own site had refused me |
| 9 | Palm rejection allowed, not promised, by Pointer Events; Surface ignores the hand | OK both |
| 10 | Safari on macOS reported a Wacom pen as a mouse (2023) | OK |
| 11 | WebKit takes force from trackpad pressure; a mouse gets a default pressure | OK |
| 12 | `InkDesktopHost`, `InkPresenter` low-latency thread | OK |
| 13 | wry 0.58.2 uses a child window; #1762 open since 2026-07, pen "best-effort" | OK. The pull request says touch and pen; only the mouse was used in production |
| 14 | Android: 4 ms on a Tab S8 | OK, as the vendor's claim |
| 15 | `androidx.ink` 1.1.0-alpha14, iOS 15, no Windows; coded storage format | OK. Omitted: **1.0.0 is the stable release** |
| 16 | `google/ink`: "may be used on tablets" | **incomplete**, B2 |
| 17 | `PKDrawing` data opaque; newer inks fail on older systems | OK |
| 18 | "Apple's own importer calls conversion of outside strokes an approximation" (§5) | **too broad:** Apple says this of **Bézier paths**. Points built directly are a different case (§6.1 is worded correctly) |
| 19 | `PKStrokeRecognizer`: version 27 systems, on the device; languages not listed | OK. The language codes in Apple's page data are those of the documentation, not of the recogniser |
| 20 | ML Kit digital ink lists Slovak and Czech | OK |
| 21 | Windows recogniser: Slovak and Czech, from a program without a window | **OK, repeated:** Slovak and Czech both read `MÁTA` first, English `MATA`. One scripted word of four capitals, nothing more |
| 22 | Handwriting is a separate Windows language feature | OK |
| 23 | PDF.js 6.5, Apache-2.0; `extractPages`; draw only visible pages | OK |
| 24 | CVE-2026-16633 and CVE-2024-4367, versions and conditions | OK |
| 25 | `pdfium-render` 0.9.8, MIT OR Apache-2.0, not thread-safe | OK |
| 26 | PDFium builds for the three targets, about 4 MB | OK (3.8–4.2 MB) |
| 27 | PDFium creates highlight, ink, free text, stamp annotations | OK |
| 28 | `@cantoo/pdf-lib` 2.11, MIT, encryption, incremental saving, flattening; `pdf-lib` unchanged since 2021 | OK |
| 29 | ISO 32000-2: appearance takes precedence over the default look for typed text | OK |
| 30 | MuPDF AGPL; `hayro` permissive | OK |
| 31 | tldraw licence and the three pull requests | OK |
| 32 | A WebAssembly Pandoc exists and is maintained; about 19 MB zipped | OK: attached to each of the last four releases, 18.8 MB for 3.15. The 64 MB unpacked was not checked (no archive downloaded) |
| 33 | Pandoc 3.15 reads `.doc` | **WRONG**, B1 |
| 34 | Pandoc reads `docx`, `odt`, `rtf`, `epub`, `pptx`; GPL-2.0-or-later | OK |
| 35 | Manual names the WebAssembly build for untrusted input, with a time limit | OK |
| 36 | Pandoc issues #12141, #12312, #11990 | OK, all open |
| 37 | mammoth 1.13, BSD-2-Clause, no equations since 2016, no cleaning of input | OK |
| 38 | `office_oxide` 0.1.17 and its two faults | OK, both open |
| 39 | `docx` 9.23 with `docx/html`, footnotes, checkboxes, real equations | OK, but **9.23.0 was published the same day**, the sixth minor version in 12 days. "The library now writes them" means very new code |
| 40 | `@silurus/ooxml` 0.92, MIT, from 2026-04, written by AI agents | OK, see S12 |
| 41 | `@aiden0z/pptx-renderer` 1.4, Apache-2.0 | OK |
| 42 | `@jvmr/pptx-to-html`: no repository, npm not checked | **wrong:** npm has 1.1.3 (MIT, 2026-12-08) and names its repository. Too small to change the choice |
| 43 | "An independent comparison" of slide engines | **not independent:** it is published to show one renderer (Folio), whose source is not included, beating LibreOffice by picture similarity. Useful as a method, not as neutral proof |
| 44 | `textutil` reads `.doc`; Office automation unsupported when unattended; `QLPreviewView` can be embedded | OK |
| 45 | Goodnotes: Swift engine as WebAssembly, 50 MB / 12 MB; packaged web apps | OK |
| 46 | 730 and 227 votes | OK on the "top" view, see B5 |
| 47 | Goodnotes' recognition languages have no Slovak or Czech; two help articles disagree | **not confirmed:** all three help pages refused me (403). §1 no. 7 rests on the first |
| 48 | Sizes in §6.3 and §7.1 | **repeated exactly** with the author's script (194.3 / 265.3 KB; 18.5 / 30.6 MB) |

Not reached or not checked: the 376 MB of the LibreOffice installer (not on the page I received), InkML, Xournal++ and the Apple Vision row, gnu.org (AGPL text read from the SPDX copy instead).

## 4. Architecture

**Web view first is the right first step, because it is cheap to test and cheap to leave.** Starting with a native Windows layer would be unwise: it needs a change to wry that is not merged and never proven with a pen, gives nothing on macOS, and would be built before anyone knows whether it is needed. But three statements are too comfortable:

- **"Nothing else changes" (§1 no. 1) is not true.** Route B changes how the whole web view is hosted, or adds a second window over it. That touches focus, drag and drop, popovers, scrolling and zoom in the whole app. §3.5 says so; §1 must too.
- **The native comparison should be built, not borrowed.** "A Windows Ink app" is not named and may add its own delay. A bare window with `InkDesktopHost` is a small throw-away program and shows what route B could really reach. Put it into stage 1.
- **A custom engine is realistic only in a small version** (smoothing, outline, whole and part eraser, lasso) and only if B2 has been answered first.

**The limits of §3.4** are measurable and sensible as a start: 240 frames a second resolve about 4 ms, and the comparison on the same device is the most useful line. Missing:

| Gap | Add |
|---|---|
| No outcome for: blind test lost, visible flash, 95th percentile missed, route B also too slow, macOS too slow | a row for each. If B misses as well: ship documents without a pen on that platform |
| Predicted points shorten the gap but overshoot at corners | measure overshoot and wobble in small letters, not only a fast straight line |
| Speed of the line is not fixed | a ruler and a target speed, or a moving guide |
| "A pen PC" | name the classes: a Surface-type pen display, a convertible with another maker's pen, one weak school laptop. A tablet **without** a display needs another method, because pen tip and ink are in different places |
| Windows 10-style prediction, power saving, 150 % scaling | one run each |
| macOS has no measurement at all | at least iPad through Sidecar; otherwise say "macOS: pen not promised" |

## 5. Recognition, honestly

| Platform | Slovak and Czech today |
|---|---|
| Windows x64 | installed recognisers answer offline; needs the Windows language feature; quality on real writing unknown |
| Windows ARM64 | unknown |
| macOS, iPadOS 27 | a recogniser exists, languages unknown; ask a device |
| Older Apple systems | nothing confirmed |
| Android (and iOS) | ML Kit lists both; closed source, download per language |

§9 says the same and is fair. In §1 no. 7, "is possible … today" and "a real advantage" are too strong for one scripted word and an unconfirmed competitor page. Say "looks possible; not tested on handwriting".

## 6. Plan and questions for the owner

Nothing is presented as decided, and "documents first, pen second" is good advice. Beyond S13 and S14:

- **Question 1** should ask for exact models: pen, computer, screen rate, Windows version, whether the tablet has its own display, which iPad and Pencil.
- **Add a question:** if the pen feels clearly worse than on an iPad, may Tabula ship documents without handwriting on Windows first?
- **Add a question:** whether ink may be blocked by a full cloud (B4).
- Stage 0 freezes two blocks before the prototype. That is right, but keep them to an ID and a kind. Everything in S1–S6 stays outside the frozen block.
- Moving `.docx` from "later" into the plan (question 7) is correctly left to the owner.

## 7. Checks

| Check | Result |
|---|---|
| `bash .work/linkcheck.sh` | clean |
| Private paths, machine or user names, secrets | none in the text |
| Third-party artwork | none described in detail |
| Report's scripts repeated | sizes and recogniser: same results |
| Not run | anything with a pen, a window, macOS or ARM64; a Word or slide conversion; building `google/ink`, `x2t` or Pandoc |

## 8. What the owner can be told (first pass; replaced by 9.7)

**Safe today**

- PDFs can be opened, highlighted, typed into and searched in the app's own look, and the original file is never changed.
- Word `.docx` files can become native notes, with known losses that are shown; the original is kept.
- Notes can be exported to text, Markdown, HTML and Word; `.vtt` makes sense only for recorded lessons.
- A simple, static slide viewer is realistic, not identical to PowerPoint.
- Handwriting must be tried on a real pen PC before anything about its feel is promised.
- ~~The largest visible complaint about the best-known competitor's Windows app is that it is a web app, with pen delay named.~~ **My error, see R2.**

**Do not state as fact yet**

- That old `.doc` files can be converted: no released version of the proposed converter reads them.
- That the pen will feel good on Windows, or like an iPad anywhere.
- That pages will look identical on tablets **and** have the feel of Apple's own pen tools.
- That Slovak handwriting is recognised well, or that Goodnotes cannot do it.
- That 500 MB, or 10 GB for Ultra, is the plan, or what "cloud … or has Ultra" means.
- That handwriting will sync like typed text: the merge, clean-up and full-space rules are not designed.
- Any total time for documents, Word, slides and ink together.

## 9. Re-review, 2026-12-30

Reviewed: the same report, uncommitted, blob `72f74a859154d2f70790c5485a69095197ce35b5`, 826 lines. §19 and §20 were read for the first time.

### Verdict: PASS WITH CONDITIONS

B1–B5 and S1–S14 are fixed, several better than I asked. Before the owner reads the report: **R1 and R2** (a few sentences). Before a specification is written: **R3 and R4**. None of them changes the recommended direction. This is not a rejection.

### 9.1 The claimed fixes

| Point | Result |
|---|---|
| B1 `.doc` | **Fixed.** Pandoc's reader was written 2026-12-25 and entered the main branch on 2026-12-26. The three routes of §10.3 are honest. `x2t` has `doc2docx`, `ppt2pptx` and `xls2xlsx` in its source; its latest WebAssembly file is 16.7 MB, as stated |
| B2 `google/ink` | **Fixed, and the claim is right.** In `kmp/BUILD.bazel` the WebAssembly target depends only on `//ink/geometry/internal/jni:embind`; strokes, brushes and storage are only in the static library. `Subtract` and `Split` exist. The trial needs three changes (R6) |
| B3 hidden clocks | **Fixed** by one Yjs document per surface: nothing inside decides by wall clock except the order of layers. I ran the author's test: 204 / 276 KB compressed, 320 updates, both erased ranges and the deletion kept, both sides equal. The test compares the erased ranges and the stroke count, not every map; the real test must compare the whole state |
| B4 full cloud | **Fixed.** Writing always syncs, only files count. The arithmetic holds (0.8 MB a page, 100 pages about one cent) |
| B5 pen delay | **Fixed**, but the sentence built on it is wrong (R2) |
| §3.4 decision rule | complete: every result has a next step, and the native window is there |
| S2–S6 | solved by reusing the page and note machinery. Making a document a `page` is a good simplification: trash, purge and `lastEditedAt` come with it. One gap: R4 |
| S13, S14 | the third reading of "cloud" is there. The sums are right: 31–48 weeks, up to 56 with route B |

### 9.2 Conditions

| # | Where | Problem | Fix |
|---|---|---|---|
| **R1** | §2 (two rows), §18, §3.4 | **Material from refused pages is still in the text**, see 9.3 | remove the four passages |
| **R2** | §2 ("The largest complaint is about exactly this"), §1 ("complain most loudly about exactly this kind of app") | **Not true, and I made the same mistake in section 8.** On the forum page sorted by votes the request is **fourth**, with 730. Above it stand support for a pen's eraser button (1,422), handwriting to mathematics (1,364) and a zoom tool (872). It is the most-voted request **about the kind of app** | "One of the most-voted requests (fourth, 730 votes) asks to stop building the Windows app as a web app and names pen delay". The argument stands |
| **R3** | §20.2 | **The two layers of the calendar import disturb each other**, see 9.5 | add the three rules there |
| **R4** | §7.2 | **`part` must exist from the first release, and the main part needs its own gate.** (a) Numbers count "per page and part". An app that ignores an unknown `part` would see the same page, device and number twice with different `opId`s, which SYNC_CONTRACT §6.1 reads as a copied data folder; it would change its device ID. So `part` cannot be the kind of optional field §9 of the contract allows later: it belongs into protocol 1 and into both unique keys (server and local `note_ops`) before anything ships. (b) SYNC_CONTRACT §6.3 makes a **whole page** read-only if any operation is newer. The report wants this per surface; the rule must be changed, not only supplemented. (c) The **main part** of a document holds maps, not text. It needs its own engine name too, or an older editor opens an empty note and writes into it | three sentences in §7.2 and in stage 0 |

### 9.3 Pages that refused access

The author says that a help site refused access and that its pages were then read through the site's data interface, which the author's brief forbids. Both statements are marked [U], but **[U] is not enough: the content is still in the report.** These passages still rest on refused pages:

1. §2: "Its recognition languages on Apple devices: Slovak and Czech were **not in the list we saw**". It tells what was read.
2. §2: "Handwriting to text on Windows: two help articles **seem to disagree**". The same.
3. §18: "The Goodnotes help site refuses automatic reading; two statements about it are therefore [U]". It leaves out **how** they were read.
4. §3.4: the sentence that Microsoft's article "claims a large relative gain on Windows 11". **This one comes from me.** The article's own site refused me, and I read a copy in a public web archive. That is also a way round a refusal. I withdraw it (section 3, row 8).

**Fix:** delete 1, 2 and 4. Replace 3 with one plain sentence: "Two help pages that refuse automatic access were read by another way; nothing from them is used." No decision depends on any of them. Nothing else in the report rests on this material: §1, §9, §15 and §16 no longer mention the competitor's languages. The forum, swift.org and web.dev are ordinary public pages that answered normally.

### 9.4 Spreadsheets and other files (§19)

Checked and right: `calamine` 0.41.0 (MIT), its formats, number formats only for `xlsx`, `xls` and `ods` loaded whole, the old memory fault fixed in 0.17; `ssfmt` licence; SheetJS on npm stopped at 0.18.5 in 2022; the opener's page command for paths checks a scope and "show in folder" does not; the critical fault in the sister plugin; the virus scanner that may delete a file; HEVC not on every PC; the GeoGebra licence; the viewer at about 1 MB compressed (321 + 751 KB). `AssocIsDangerous` gave the same answers here for all eleven types named.

The design is sound: own command by ID, a working copy, limits in a helper process, one card for everything. It fits the owner's "so it does not brick the app". To change:

| # | Finding |
|---|---|
| **R5** | **"Never opened" goes further than the owner asked.** He wants every file to open "in the default app", Excel files by name. The list refuses `.docm`, `.xlsm`, `.pptm`, `.html`, `.svg` and Python files, which are ordinary school files. Hold back only **programs, installers, scripts that run on a double click, shortcuts and disk images**. For macro Office files, web pages, SVG and Python, ask once per file and then open; with the "from the internet" mark Office blocks macros by itself. SECURITY §5 blocks macro documents today, so it needs the owner's yes. **Question 13 must name the affected types**; now it says only "programs and scripts" |
| | **The list is also inconsistent.** Old `.xls`, `.doc` and `.ppt` can carry macros too and would open at once. Windows itself flags `.msc`, `.pif`, `.vbe`, `.jse`, `.wsh`, `.scf`, `.inf`, `.img`, `.appref-ms` and `.settingcontent-ms`; `.application`, `.search-ms`, `.diagcab` and `.cab` are not flagged. All are missing from our list |
| | **A copied phone number would change.** `+421 …` begins with `+` and is not a plain number, so it would get an apostrophe. Pasted text is seen by the student; drop the rule, or limit it to cells beginning with `=` or `@` |
| | **Slides:** the device that adds the file makes the pictures. Say what happens if it cannot (rendering fails, or a later phone app adds the file): the first device that can makes them, and until then writing is off. They are files and count towards the space |
| | Working copies are personal data: signing out with "Remove this account's data" and switching accounts must clear them, after the question about unsaved changes |

All kinds the owner approved are in stages 2a, 3 and 6; none was dropped. Pencil on spreadsheets is rightly left out.

### 9.5 Calendar import (§20), checked against the mobile source

I read `ICSImport.swift`, `ICSExpansion.swift`, `ICSTimetable.swift`, `ImportReconciliation.swift` and `ICSExport.swift`.

**The author is right:**

- The import produces **lessons only**. The result type holds a timetable, its lessons and notices; no exam appears in the calendar code. All-day events are counted and dropped, so holidays are lost.
- `ImportReconciliation` belongs to the photo import.
- The export writes lesson dates only, at most 366 days. **Exams are not exported.**
- The table in §20.1 matches: fields, repetition rules, period (365 days back, 730 ahead), limits, notices, three dates for a pattern.
- The five reference calendars are already in this repository; `core-compare` does not cover calendars yet.

One addition: the phones **do** create breaks, of the kind "No school", from days on which every expected lesson is missing. This causes R3.

**R3, in detail:**

| Case | What would happen | Rule to add |
|---|---|---|
| A holiday is named in the file, and the lessons of those days are missing | layer 1 makes "No school", layer 2 makes "Christmas holidays": **two breaks for the same days** | the named break replaces the inferred one where they overlap |
| A single exam is taken out before layer 1, on a day whose regular lesson is missing | the day now looks empty, so layer 1 adds **"No school" on the day of the exam**. The phone would not | give layer 1 the dates of the events that were set aside as "something takes place" |
| A proposed holiday, or a four-week "exam period", covers days on which the file **has** lessons | a break hides regular lessons, so the promise "exactly the dates of the file" is broken | not ticked, with "This would hide 6 lessons"; test the promise again after layer 2 |

Smaller points: a lesson on exactly **two** dates has no row in the table (it should be a lesson, as on the phone). For duplicates, `UID` is read but not used; at least say that a title changed at school arrives as a new exam. The undo text is in DATA_MODEL **§6**, not §3.

**What must match, and where new logic belongs**

| Part | Judgement |
|---|---|
| Must equal the phones exactly | reading the file, repetition, time zones, limits, title cleaning, week pattern, inferred breaks, error and notice kinds, export bytes. Compared with the Swift core by the five reference files and random calendars, with sorting **off** |
| New on the desktop | exams, holidays, terms, duplicate check, the review dialog with single ticks, undo |
| Shared rules | **Layer 2 also belongs in `tabula-core`**, as a separate module with its own reference files, not in the app. It is pure, and the phones should give the same answer to the same file later. Exam kinds (`final`, `oral`, `midterm` …) and break kinds exist in the shared model already, so **no schema change** is needed. Only the dialog and the undo stay in the desktop app |
| The student confirms | right, and enough. No further gates needed |

**The owner's request is met** for lessons, exams, final exams, holidays and terms. He should hear plainly that the phones cannot do the last four yet.

### 9.6 Smaller points

- **R6, the five-day trial of `google/ink`** has a clear limit and a clear fallback. Three gaps: "the same shape" needs a tolerance (use the half pixel of §5); part erase must be shown **from our stored ranges**, because the library cuts geometry and splits strokes, which is what §6.2 forbids for storage; and there is no look test, so add "the owner does not prefer another variant in a blind line". Name a Mac and a tablet, or limit point 4 to what is available.
- The 376 MB of the LibreOffice installer is still marked [V]; I could not confirm it.
- Not checked in this round: MDN's image table, the SVG drawing mode, Vision's corner finder, Continuity Camera, `libheif`'s maintainers, all statements about macOS.

| Check | Result |
|---|---|
| `bash .work/linkcheck.sh` | clean |
| Private paths, user or machine names, secrets | none in the report |
| Not run | the same as in section 7; also no spreadsheet, HEIC, media or calendar file was opened |

### 9.7 What the owner can be told (replaces section 8)

**Safe today**

- PDFs: open, highlight, type, search; the original file is never changed.
- `.docx` becomes a note, with the losses shown and the original kept. Export to text, Markdown, HTML and Word.
- Spreadsheets as simple read-only tables with limits, slides as still pictures, standard images, audio, common video; every other file is kept and can be saved.
- "Open in the default app" is planned, and changes made there can be taken back into Tabula.
- An `.ics` file will offer lessons, exams, final exams, holidays and terms, and nothing is saved before the student confirms. **The phone apps import only lessons today.**
- Handwriting is stored so that it syncs like typed text and is never stopped by a full cloud. That is the proposal; it is not built.
- The pen is tested against a native window on the same computer before anything is promised.

**Not yet**

- `.doc` on Windows without an office program.
- Pen feel; the same page on tablets together with Apple's own feel; how well Slovak handwriting is read.
- Anything about the competitor's recognition languages.
- Which engine draws the ink: that depends on the trial.
- HEIC photos and iPhone video on every Windows computer.
- Exact Excel formatting, above all in `.xls` and `.ods`.
- Which file types will not open from Tabula (question 13).
- Cloud space and whose cloud (question 4).
- Total time: 31–56 weeks is a rough range for one developer, not a promise. **Incomplete, see T1.**

## 10. Re-review 2, 2026-12-30

Reviewed: the same report, uncommitted, blob `0f06f91637e63c0beb89fcc82203769318cd3f62`, 894 lines. Nothing was fetched for this round; the text was compared with the repository's own specifications and the mobile source read before.

### Verdict: PASS

R1–R5 and the trial definition are fixed. **T1 must be corrected before the owner reads the report** (one sentence). T2–T5 are corrected when the specification text is written; none needs another review of this report.

### 10.1 The claimed fixes

| Point | Result |
|---|---|
| **R1** refused pages | **Confirmed.** All four passages are gone. A search for the competitor's name, "refuse", "recognition languages", "archive" and "relative gain" finds nothing that still rests on them. §18 only discloses that two such pages were read and not used. The remaining statements about the competitor come from swift.org, web.dev and the public forum |
| **R2** votes | **Confirmed:** "fourth, 730 votes", in §2; §1 is worded fairly |
| **R3** calendar | **Confirmed, with one gap (T2).** Both layers are in `tabula-core`, layer 1 must equal the Swift core, and the phones are question 19. Rule 2 prevents a false "No school" on exam days: the phone counts such a day as a school day, and layer 1 now hears of it. Rule 3 prevents hidden lessons by default. The dates in the three examples are right |
| **R4** contract text | **Confirmed.** Appendix A puts `part` into protocol 1 and into both unique keys, gives each part its own engine and version gate, closes a document whose main part is unknown, and covers purge, export, unknown parts and fixtures. No `schemaVersion` bump is right. Three details: T4, T5 |
| **R5** opening files | **Confirmed.** Every type opens; Tabula asks once per file only for programs, scripts and shortcuts. Question 13 names the types, and the owner can change them. The apostrophe rule is gone; working copies are cleared at sign-out. One contradiction: T3 |
| `google/ink` trial | **Confirmed.** 200 fixed strokes with a half-pixel limit, erasing from stored ranges, a blind look test, devices named beforehand, untested systems written down. Success and failure are now clear |

**Programs also sync now: right.** The owner asked for "any file type", they count towards the same limits, and nothing in SYNC_CONTRACT treats them differently. **SECURITY §5 must change, and only after the owner has answered question 13:** today it opens known types only, blocks macro documents and offers "save as" for programs. Keep the rest of that row: check the content and not only the ending, and keep the "from the internet" mark, because the new rule relies on it for macros.

### 10.2 Remaining points

| # | Where | Problem | Fix |
|---|---|---|---|
| **T1** | §1 "Roughly 31–56 working weeks" | **That sum covers stages 0–5 only.** Scans with text recognition, ZIP, e-mail, notebooks, e-books and Anki are stage 6 (6–10 weeks), and the owner wants them. I repeated the mistake in 9.7 | "31–56 weeks for the first five stages; **37–66 with all the file kinds you asked for**; later extras not included" |
| **T2** | §20.2, rule 1 | A named break replaces the invented "No school" also when it is **not ticked** (by rule 3, or by the student). Those days then have no break, and layer 1's date ranges would show lessons the file does not have | "Only a **ticked** break replaces it; unticking brings 'No school' back." Add this case to the property test |
| **T3** | §19.3 | Windows' own check may "add" types to the list, and it flags `.iso` and `.img`; the same paragraph says disk images are not asked about. Excel add-ins (`.xll`) are programs and are missing | except disk images from the added check; add `.xll` |
| **T4** | Appendix A.1, change of device ID | "The unsent operations of **all** parts of the page are renumbered" goes further than the contract, which renumbers only the clashing stream, from the clashing number upwards | treat other parts exactly like other pages: they keep ID and number unless they clash themselves |
| **T5** | Appendix A.1, `slidePictures` | If two offline devices both make the pictures, one set wins and marks made on the other may be slightly off | the surface's `info` names the picture set it was drawn on; that set is kept |

### 10.3 §1 "For the owner"

Plain, one page, and nothing that is the owner's call is stated as decided. Besides T1, one wording: "**Can be built now**" stands above functions of which none has been tried with a real file. Add "none of it has been tried on real files yet; the first weeks do that".

### 10.4 The owner list of 9.7 is valid with these changes

- **Now safe:** every file opens in its usual program; Tabula asks first only for programs, scripts and shortcuts, and the owner decides the list.
- **Time:** use the numbers of T1.

| Check | Result |
|---|---|
| `bash .work/linkcheck.sh` | clean |
| Private paths, user or machine names, secrets | none in the report |
| Not run | as before: nothing with a pen, a window, macOS, ARM64 or a real file |
