# Review: spell-check specification

Date: 2026-12-30. Reviewer: independent gate, documents only. Reviewed: working tree on `feature/shell` over `2b8efcb`, uncommitted: [EDITOR.md](../specs/EDITOR.md) §2.2 and §9 (blob `0e1b2d6`), [PLAN.md](../PLAN.md) N11 (`81cebd1`), [RELEASE_TEST_MATRIX.md](../specs/RELEASE_TEST_MATRIX.md) §6.2 (`1f1c8ba`), and the new rows of [DECISIONS.md](../DECISIONS.md). The app was not built or started.

Beyond reading, a small throwaway program outside the repository loaded `spellbook` 0.4.2 (release build, Windows x64 development PC) with the dictionaries the specification names. Figures marked **MEASURED** come from it: single runs, a handful of words per language, so rough sizes and not a quality test.

## Verdict: PASS WITH CONDITIONS

The direction is right: one checker of our own on both platforms, drawn as decorations, the web view's checker off, nothing in `tabula-core`. The facts are nearly all correct and honestly labelled. B1 to B3 must be in the text before N11 starts, and the N4 part of S1 before the schema freeze.

## Blocking (correct the specification first)

**B1. `spellbook` can hang or crash the app, and the specification does not say so (§2.2 "Editor-level checkers", "Recommended design"; PLAN N11).** The project's open issue [#22](https://github.com/helix-editor/spellbook/issues/22) reports stack overflows, exponential time and a panic; the exponential case also occurs with the published **Hungarian** dictionary. MEASURED with that dictionary: one 96-letter nonsense word took **26 s to check**, and its suggestions had not finished when stopped at 60 s. A pasted string is enough. "Alpha" and "complex compounding may work less well" do not convey this.
*Fix:* name the issue, and require: checks and suggestions on a worker thread, never on the UI or a shared command thread; a maximum word length (the issue's reporter uses 40 letters); a time limit after which the word is left unmarked and the worker abandoned; `catch_unwind` (it does not catch a stack overflow, so only our own pinned dictionaries are loaded). Add the long Hungarian word to the fixtures and "a hostile word never blocks typing or closes the app" to the acceptance criteria. The fallback trigger to C++ Hunspell needs numbers, not only "fails".

**B2. The Slovak dictionary named is from 2011 (§2.2 "Dictionaries").** The owner's most important language would get the oldest file. The [wooorm build script](https://github.com/wooorm/dictionaries/blob/main/script/crawl.sh) packages `hunspell-sk-20110228`. The upstream project [sk-spell/hunspell-sk](https://github.com/sk-spell/hunspell-sk) released v2.4.9 on 2026-09-25, was active yesterday, and its LICENSE is **MPL-2.0**: clean, and already allowed. MEASURED, old against v2.4.9: load 173 / 49 ms, memory 18.6 / 9.2 MB; for "ucitelka" the old file suggests only the wrong "učitelíka", the new one "učiteľka".
*Fix:* take Slovak from sk-spell at a pinned release. Do not use wooorm as the single source (last pushed 2024-09, Polish data from 2008): compare each language with its upstream or LibreOffice, and record source, version and date. Note that LibreOffice's Hungarian file is not UTF-8 and must be converted at build time.

**B3. The delivery decision changed during this review (§2.2 S2, PLAN N11, matrix §6.2).** DECISIONS now has a row "Spell-check dictionaries come as packs". The three documents still recommend the installer, list S2 as open, put dictionaries "in the bundle" and in `src-tauri/dictionaries`, and expect a capture with no request at all.
*Fix:* rewrite S2 as decided and specify: the downloader in M1, before read-aloud builds it ([READ_ALOUD.md](../specs/READ_ALOUD.md) §5.3); which pack is offered at first run and by whom it is started; states for not downloaded, downloading, failed, offline and damaged; removal; how a pack is renewed; hosting; licence and source shown for each pack. "Works offline" becomes "after the download". Tests for each of these.
*For the owner's information:* the compressed size, left UNVERIFIED, is small. MEASURED: all twelve files 37.9 MB unpacked, **6.2 MB** with xz, 8.1 MB with gzip; a single language is 0.2 to 1.1 MB (new Slovak 0.55 MB). [UPDATES.md](../specs/UPDATES.md) §3.7 expects 15 to 40 MB per update, so bundling would have added about 6 to 8 MB to each. The choice was put to the owner as "less than 38 MB"; he may keep it, but should know the real figure.

## Should fix

**S1. The personal dictionary needs a schema decision too (§2.2 "Personal dictionary", PLAN N11).** The author is right that the note's languages belong on the page row before the freeze: [DATA_MODEL.md](../specs/DATA_MODEL.md) §3.1 has no such field. The mobile apps are **not affected**: `page` is a new desktop record, and unknown roots and fields survive on mobile (§1). Two optional fields are not strictly impossible later, but older builds would then ignore them, so before is better. N11 mentions only page fields, however. If S3 may later sync words, the list needs record IDs, `meta` and tombstones now, or a removed word returns from another device. Name both in N4 and DATA_MODEL, with the allowed values (BCP 47 tags, "none", absent = app language **at creation**).

**S2. The reason for rejecting system checkers is incomplete (§2.2 "Recommended design").** F4 and F9 concern the *web view*. Both systems have native interfaces that take a language and return suggestions: [`ISpellCheckerFactory::CreateSpellChecker`](https://learn.microsoft.com/en-us/windows/win32/api/spellcheck/nf-spellcheck-ispellcheckerfactory-createspellchecker) and `NSSpellChecker.checkSpelling(of:startingAt:language:…)` with `guesses(…language:…)`. Rust could feed them into the same decorations. I still agree with the outcome: results would depend on installed language packs, coverage is unproven, two more code paths need testing without a Mac, and our own path is needed anyway. Add them as a candidate with these reasons, and keep them as the fallback for a language `spellbook` fails.

**S3. F13 is too weak to design on, though the design does not need it.** The [macReports article](https://macreports.com/how-to-add-a-new-language-to-macs-spell-check/) is from January 2024, several macOS versions ago, and undated in the specification. Apple's user guide gives no list; I found no Apple source. The same article explains that macOS accepts Hunspell files in `~/Library/Spelling`, which is omitted. The per-language table prints "**not listed**" in bold as if settled. Add the date, and state that the recommendation stands even if macOS has all three. A Mac can answer it with `availableLanguages`.

**S4. Czech and Ukrainian are clearer than stated (§2.2 "Dictionaries").**
- *Czech.* No file says "GPL-2.0 only". The README says "GNU/GPL" and attaches version 2, and section 9 of that text lets the recipient choose any version when none is specified. The older [ispell_czech](https://github.com/tvondra/ispell_czech) source it points to states GPLv3. So GPL-3.0, compatible with AGPL-3.0, is a defensible reading; "listed as GPL-2.0" is the packager's label. Ask the 2021 author for one confirming sentence. The CC0 rewrite is the clean alternative once its quality is tested.
- *Ukrainian.* The specification rightly says non-commercial terms "would not do"; say that this is a **blocker, because the app has paid tiers**. It misses the sentence in the [project's README](https://github.com/brown-uk/dict_uk) that derivative projects under `distr/` have their own licences; `distr/hunspell` states MPL-1.1. That supports the built files being free of the non-commercial term. The GPL-3.0 label comes from the packager copying the repository's *software* licence. Take the project's own or LibreOffice's build, record MPL-1.1, get written confirmation, and ship nothing until then. MPL-1.1 alone is not GPL-compatible, so this one depends on staying a separate data file.

**S5. "Separate data file" is defensible but under-argued, and source is missing.** Files that are read at run time, replaceable, and never compiled in are reasonably "mere aggregation"; packs strengthen this. Do not use `include_str!`. But GPL, LGPL and MPL files also require the **source** to be available, and several `.dic` files are generated (de, hu, uk). Shipping the licence and README is not enough: add the pinned source address or archive per dictionary. `deny.toml` checks crates only, so add a small manifest check (source, version, hash, licence) to the gates. "For the professional review" is the right reservation.

**S6. Suggestions are slow; the menu must allow for it (§2.2, PLAN N11).** MEASURED: checking 10,000 words took 2 to 390 ms, loading 28 to 554 ms, about 2 to 25 MB per dictionary, 150 MB if all were loaded. Suggestions usually took 20 to 700 ms, but 1.1 s for a Czech word, 2.3 s and 2.6 s for long Czech and German ones. Open the menu at once with "Add" and "Ignore" and fill in suggestions when ready, cancelled on close. State when a dictionary is released, and count two loaded ones (about 40 MB) against the 250 MB idle target. Issue [#21](https://github.com/helix-editor/spellbook/issues/21) (split words ranked before the right one) belongs in the spike's quality measure: "intended word among the first five".

**S7. The stated long-note target is not tested (§9, N11, §6.2).** All three use a 10,000-**word** note, which already meets the budget (6.4 ms). At 10,000 **blocks** typing takes 48 to 89 ms, at 3,000 up to 19.5 ms. Measure with checking on and off at 1,000, 3,000 and 10,000 blocks, and set a limit for the difference (for example 1 ms at p95). Say that decorations are mapped and only changed blocks rebuilt, and that a first pass is spread over idle time. "No visible typing delay" in §6.2 is not measurable.

**S8. Japanese and Chinese: honest, with three gaps (§2.2 S1).** "11 of 13" and "the requirement is then not met literally" are plain and right, and leaving character choice to the input method is sensible. But (a) DECISIONS still says "working spell-check in all 13", so S1 needs the owner's explicit yes, not "recommendation used" if deferred; (b) a Japanese note with English as second language should still check its English words; (c) no rule covers words in a script neither language uses. In a Slovak note every Japanese or Cyrillic word would be marked. Rule: a word whose script belongs to neither language is not checked.

## Smaller points

- **English variant.** "en" has two files; nothing says which applies. MEASURED: en-US refuses "organisation". Accept both or offer the choice; §6.2 has no pass criterion for "British and American spellings".
- **Title.** The web view's checker is turned off there, but the title is a metadata field outside the document. Say whether ours checks it.
- **`spellcheck="false"` is only a hint (F10).** §6.2 tests it; add that macOS autocorrection may need its own attribute or native setting.
- **F5 can be raised.** I requested the files: `de-de-3-1`, `hu-hu-3-1`, `en-us-10-2` give 400, their predecessors 200. Serbian and Ukrainian names in Chromium are now `-4-0` and `-5-0`; I did not test those.
- **Stale:** KNOWN_ISSUES "Spellcheck for Slovak in the … web views" and P1_OWNER_SUMMARY, same row; PLAN §5 "N4 to N10 has not started".
- **Tier.** Given B1, the Rust side of N11 (worker, limits) should be Opus, not only its review.
- **Native speakers.** N11 names them for Slovak and Czech only. State that the other nine have fixture-level assurance.

## Facts checked

| Statement | Result |
|---|---|
| F1 Chromium's hybrid checker; F2 language list, no ja or zh | confirmed in source |
| F3 Basic typing "if available for the language" | confirmed |
| F4 #5294: one language, `lang` ignored, reproduced by a Microsoft employee; #5817: no API; both open | confirmed |
| F4 `Language` documented for UI and `accept-languages` | confirmed |
| F5 #5868, open, 2026-12-24, listed languages | confirmed, and partly repeated |
| F6 #5728 names ProseMirror and Tiptap, open | confirmed |
| F7 wry 0.58.2 sets the display language; no spelling setting there or in Tauri 2.13.1 | confirmed in the pinned crates |
| F10 hint; possible third-party sending | confirmed |
| F12 `NSSpellChecker` members | confirmed |
| F13, F14 | confirmed as reports, see S3 |
| `spellbook`: MPL-2.0, 0.4.2 of 2026-06-03, alpha, Nuspell rewrite; not archived, last push 2026-07 | confirmed; limits understated, B1 |
| Benchmark under 1 µs per word, en_US | confirmed as their figure |
| `hunspell-rs` 0.4.0, 2022, Apache-2.0 | confirmed |
| Dictionary sizes (all twelve) and "about 38 MB" | confirmed: 37.9 MB |
| Licence labels: en, sk, cs, de, fr, hu, pl, ro, sr, uk | confirmed as wooorm lists them; see B2, S4 |
| LibreOffice licences for hu, sr, uk; Romanian "or later" | confirmed |

## Measured quality, first impression

All eleven languages load without error. Every listed right word was accepted except "organisation" (en-US) and "házifeladat", which is my own fixture error (it is written as two words). Slovak, Czech, Polish, Romanian and Ukrainian inflected forms passed, as did German compounds. The spike is therefore likely to succeed on quality; its real subject is B1.

## Decisions and other rows

- **DECISIONS:** the update-screens, spell-check and packs rows each have four cells and are public-safe. The first two match the owner's messages word for word. The packs quotation was added while I worked and I cannot confirm it.
- **Owner decisions:** S1 and S3 are listed as open with costs. S2: see B3.
- **Accessibility:** wavy shape, 3:1 contrast, keyboard menu, "next misspelling" and focus return are right; screen-reader support is honestly UNVERIFIED and tested in §6.2.
- **Privacy, `tabula-core`:** rules are correct and tested.
- **Links:** `bash .work/linkcheck.sh` reports nothing (it does not check anchors; the new ones match their headings).

## Not checked

Any behaviour in WebView2 or WKWebView; macOS and Windows ARM64; whether WebView2's context menu exposes suggestions (F9); C++ Hunspell for comparison; the npm wrappers and `harper`; legal conclusions, which remain for the professional review.

---

# Re-review

Date: 2026-12-30. Reviewed: the corrected, uncommitted EDITOR §2.2 and §9, PLAN N11, RELEASE_TEST_MATRIX §6.2, and the proposed DATA_MODEL text (not applied, judged below). Documents only.

## Final verdict: PASS

B1, B2 and B3 are fixed, and so is every should-fix item except the DATA_MODEL part of S1, which waits for the notes milestone on purpose. The documents may be committed. Points R1 to R4 belong in §2.2 before the worker is written; they do not block the commit.

The packs quotation I could not confirm: the lead confirms it as the owner's words, "use packs for dictionaries, keep going with the build".

| Item | Result |
|---|---|
| B1 hang and crash | fixed: killable process, 40-letter cap, time limits, restart limit, acceptance and tests; see R1 to R3 |
| B2 sources | fixed. Versions and dates of sk, en, cs, de, fr, hu, pl, ro, sr and uk confirmed at the source, as were the licence texts for hu and the Apache-2.0 option for pl. Slovak v2.4.9 measures 3.6 MB, so "about 4 (not measured)" can be replaced |
| B3 packs | fixed: offer at the first note, one click, manifest with hashes, size cap, HTTPS only, offline, damaged, removal, renewal, shared downloader in M1; 6 to 8 MB compressed recorded |
| Ukrainian | fixed: blocked until written confirmation, 10 languages then 11, paid tiers named as the reason |
| Native OS APIs | fixed: evaluated, and the fallback for a language our engine fails |
| Suggestions, memory, blocks, scripts, English variants, title | fixed, with measurable limits |
| Owner decisions | S1 needs an explicit yes and blocks the end of M1; S3 and S4 open with costs; S2 decided |

## Is a separate process the right design?

**Yes, and it is proportionate.** The author's argument is correct: a Rust thread cannot be stopped, and a stack overflow ends the whole process.

- *Start-up and memory:* the worker starts only with a note that has a pack, so the app's cold start is untouched. The real cost after a kill is loading the dictionary again (28 to 554 ms MEASURED earlier). Dictionary memory is the same in any design; the process itself adds a few MB (ESTIMATE, to be measured in the spike and counted in the idle target).
- *Antivirus:* starting the **same** installed program with an argument is the mildest form: no second executable, nothing downloaded is executed, no network in the worker. A false positive is still possible while the app is unsigned. If the worker cannot start, the app must simply run without marks.
- *WebAssembly in a page worker* is a genuine alternative and equally safe against hangs and crashes: `terminate()` stops it, and a stack overflow is a trap inside it. It avoids process handling and antivirus questions. Against it: today's content policy (`script-src 'self'`) would need `'wasm-unsafe-eval'`, loosening the page that shows notes; dictionaries of up to 9 MB must be passed into the page; the C++ fallback would need a second toolchain; the native-API fallback is impossible there. The process is the better choice. The table's "not needed: the Rust side is there" should give these reasons, and name WebAssembly as the way out if antivirus trouble appears.

## Add to §2.2 before the worker is written

- **R1. Start the worker before anything else in `main`.** The app's first plugin is the single-instance check: a second start hands over to the running app and exits. `--spell-worker` must branch off before Tauri, the store and that check, or it would never work and could bring the main window forward. No window and no console may appear, in development builds too, and a crash must not open a system error dialog.
- **R2. End the worker with the app.** It must exit when its input closes, and on Windows also belong to a job object that ends it with the parent. It uses the installed program file, so [UPDATES.md](../specs/UPDATES.md)'s "come to rest" step must stop it before the installer runs. Add a test: update while a worker is hanging.
- **R3. The hostile test no longer tests the kill.** The 96-letter word and "100 similar strings" are stopped by the 40-letter cap and never reach the worker. Keep them, and add a word of at most 40 letters that exceeds the limit, or a test-only command that hangs and one that overflows the stack. Give loading its own limit (for example 10 s): with 500 ms per word, a first check that includes a 554 ms load would kill a healthy worker.
- **R4. Source for the packs.** A pinned address can disappear (the Polish file name changes with its date). Put the source archive beside the packs in our own release.

Smaller: KNOWN_ISSUES and P1_OWNER_SUMMARY still carry the old row on Slovak spell-check. DECISIONS' spell-check row still says "all 13", which is right until S1 is answered. READ_ALOUD §5.3 should say that the downloader now comes from N11, and PRIVACY should name the dictionary host.

## The proposed DATA_MODEL edit

**Judgement: consistent with the rules; apply it with N4, with the additions below.**

| Question | Answer |
|---|---|
| Schema version | no bump: new optional top-level fields and a new root array are allowed without one (§1) |
| Merge | two separate top-level fields merge one by one by their clocks; no nested object, so nothing is lost inside a value |
| Derived ID | right pattern (`tabula.<type>.v1\|…`, UUIDv8). The word comes last and a language tag has no `\|`, so names cannot collide. The same word added on two devices becomes one record |
| Tombstone | right. Adding a removed word again falls under §3.9: stamp against the tombstone, a restore |
| "Mobile is unaffected" | **true.** No mobile record changes. Today's mobile app has no connection to this sync. In a backup file it preserves unknown root arrays of records and merges them by ID (confirmed in the mobile merge code). A future mobile client asks only for the `types` it knows |

Add when applying:

1. **Normalise before hashing:** NFC, typographic apostrophe to `'`, surrounding space removed, and the letter case kept as typed. Say how case is compared (suggestion: a lower-case entry also accepts the capitalised form). Otherwise two devices derive different IDs for one word. Give one check value, as §3.2 does.
2. **`word` and `language` never change** after creation; correcting a word is remove and add, because the ID is made from them.
3. **`language` uses the app's own codes** (`sr` and `sr-Latn` separate, one `en` for both spellings), never `none`. The same list applies to `spellLanguage`; unknown values are kept and mean "not checked".
4. **`spellLanguage2`:** absent = no second language, never `none`. Ignored when equal to the first, which a merge can produce, or when the first is `none`.
5. **Absent `spellLanguage`** follows each reader's app language, so two devices can differ. Acceptable for imported or older notes only; subpages, daily notes and pages from templates must write it at creation too.
6. **Changing the note language does not touch `lastEditedAt`.**
7. **Complete the neighbours:** root key `dictionaryWords` reserved for mobile; a row in §3.9 (delete); the record named in §3.10 as never touched by clean-ups; the type in SYNC_CONTRACT and a merge vector; PRIVACY. Before S3 is answered the records stay local. The list may hold names of people, and a tombstone keeps the word, so say when removed words are finally purged.

## Checks

`bash .work/linkcheck.sh`: clean. Not checked: no worker or pack exists, so process cost, antivirus behaviour and WebAssembly speed are judgement, not measurement. The new files other than Slovak were not loaded into `spellbook`; the spike must do that, since their sizes and rules differ from those measured. Licence readings remain for the professional review.
