# QA review: P3, eleven further interface languages

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: REJECT**, narrowly. The copied texts, plurals, language choice and layout are right. But ten languages show English for texts the owner's catalogue **already has translated**, two of them in the most visible line of Today (B1). The fix is a small data change; a re-review can be limited to it.

## 1. Reviewed content

29 uncommitted files on base `eefc1c0`, unchanged at the end. SHA-256 over the list (`<blob>  <path>`, LF): `b44ebcbb75d8a5ef691395f02f6dcb8cd80a1bb09e7041c9edc52c2a6bf02c0b`

```
01d6e3ab256ed8f5119d5874aa70678a8dc54cab  apps/desktop/src/app.css
cb06b680e8a5f3adc66d5c1b0c281aa1a7505fc3  apps/desktop/src/lib/i18n/UNTRANSLATED.md
9eedc9dfed0207328bfbb9f5636d48653f354c31  apps/desktop/src/lib/i18n/core.ts
b06e829e79a2dce807dcf10a98100c6f517f8835  apps/desktop/src/lib/i18n/desktop.json
5360f3c40a6ece2efc9d3caf5d8ac9fe9b5991b9  apps/desktop/src/lib/i18n/index.svelte.ts
ddabb0c1fc78c1ee3233966495d629f39ba2ce1b  apps/desktop/src/lib/i18n/mobile.json
ff166d26a8865a3a2ac4f00e1daf7d30aa025b0d  apps/desktop/src/lib/views/Absences.svelte
e6dad211f7d207d251dd474ee46f12e8d3e7b66b  apps/desktop/src/lib/views/Exams.svelte
955d8fd63f2f41eba6a12603e6d73aa9702b571d  apps/desktop/src/lib/views/Failure.svelte
d25ae186a02ea91bb80a6a17a0852828ca37e612  apps/desktop/src/lib/views/LessonButton.svelte
6200965c2c99dacf05e46276d83c4012e8de489a  apps/desktop/src/lib/views/LessonPanel.svelte
9c16acba1a1cf397168696c5092bfd4548f8504b  apps/desktop/src/lib/views/Panel.svelte
3ca5c5472f63dcd6517e0863c7fd6ac0928c2fba  apps/desktop/src/lib/views/Subject.svelte
c4fd97e312788f25d6d0a901ab9de8d7d663368c  apps/desktop/src/lib/views/Tasks.svelte
c4794f7cd3f0403a233f57a2694c17f2d5c8a820  apps/desktop/src/lib/views/Timetable.svelte
2d828013e6de74eaded3d2906d24f8ddc437a1d0  apps/desktop/src/lib/views/Today.svelte
c6ff239ff55b21a03e4621dd21069bc4392fd33c  apps/desktop/src/lib/views/format.ts
c6f6c493e06de55c2d107495c76b09b8aae51aab  apps/desktop/src/lib/views/load.svelte.ts
d800ab9d3a8326f385577ea863363d4eccd93978  apps/desktop/src/lib/views/logic.ts
d005e9fe3ab38ff5eac6ca9e0745d2e9a2f9daf6  apps/desktop/src/lib/views/nav.ts
ccd02533701c2012fefa0cb9958321d8fecd0832  apps/desktop/src/routes/+layout.svelte
e300056ee10b819d4acccfbb655bcb6839077abd  apps/desktop/src/routes/+layout.ts
00aca1a6bedf6a8decb4abf54895a76368952d93  apps/desktop/src/routes/+page.svelte
ef1e426335437653e50a63f784960bcda92cd045  apps/desktop/src/routes/absences/+page.svelte
f555345b0d1a72d205ce747a1359a77ef97ba198  apps/desktop/src/routes/exams/+page.svelte
074a2d989a5c33978f5085ef1669a9f814853767  apps/desktop/src/routes/tasks/+page.svelte
cb24839d99b5e95c1e3d9d19de9d637a6cd70512  apps/desktop/src/routes/timetable/+page.svelte
5886d2219b1bd90b264560407c0756cb57180c5c  apps/desktop/tests/logic.test.ts
7042e80eb443ec645ea3043f12bc4f47afcbf613  apps/desktop/tests/render-check.mjs
```

## 2. Method

The files were put on a clean copy of the base commit and built there with its own app identifier. `commands.ts` and the bindings came from the base commit, so the unfinished reminder import of another workstream is **set aside**. In that copy `gates.sh frontend` passes, 13 of 13 unit tests included. The app was driven in fixture mode with my own scripts.

## 3. Results

| # | Check | Result |
|---|---|---|
| 1 | Copied texts against the catalogue, all by script | 128 keys × 13 languages = **1,664 entries, 0 differences**. No comments or states were copied. All copied keys are used; the three dropped ones are not |
| 2 | Plural calls: 8 plural texts × 13 languages × 310 numbers (0 to 300, large, decimal) | 32,240 calls: never empty, never a raw key or placeholder |
| 2 | 0, 1, 2, 5, 11, 21, 22, 101, 1.5 in cs, pl, uk, sr, ro, fr | right category every time, for example uk "21 завдання", "11 завдань"; pl "22 zadania"; ro "21 de sarcini"; fr "0 tâche" |
| 2 | Missing category | only French `many` (exact millions); `other` is used |
| 3 | English stand-ins | 27 keys, each flagged for the same ten languages and listed in `UNTRANSLATED.md`. English plural rules are applied to them |
| 4 | System language, 30 tags | `sr-RS`, `sr-Cyrl-RS`, `sr-BA` → Cyrillic; `sr-Latn-RS`, `sr-ME` → Latin; `zh-CN`, `zh-SG` → Simplified. **Traditional Chinese (`zh-TW`, `zh-HK`) gets English**, or the next language in the system list. Unknown languages get English |
| 4 | First start in the running app | `sr-Latn-RS`, `zh-TW`, `uk-UA` as above; an invalid stored value falls back to the system language |
| 5 | Dates, times, numbers, "in 9 days" | from `Intl`, right script and order in all 13 |
| 6 | Layout: de, hu, uk, ja, zh-Hans, fr, ro, sr at 1024×640, 800×600, 600, 560 and 480×360; Today, five timetable views, Tasks, three Exams views | **400 checks: 0** clipped, overlapping or sideways-scrolling. The check does find the old fault: with 76 px it reports French "Aujourd’hui" |
| 6 | Contrast | 2,648 text nodes, 0 under 4.5:1 |
| 7 | Day column of 92 px | no harm: at 480×360 the list is shown; at 600 to 800 px no subject code is cut |

## 4. Blocking finding

**B1. Existing translations are not used.** `UNTRANSLATED.md` says that its 27 texts "are not in the mobile string catalogue". Five are, in all 13 languages, under other keys:

| Desktop key | English | Catalogue key | German, for example |
|---|---|---|---|
| `today.left` | %@ left | `widget.countdown.leftPhrase` | noch %@ |
| `today.startsIn` | in %@ | `widget.countdown.inPhrase` | in %@ |
| `nav.language` | Language | `settings.language.title` | Sprache |
| `timetable.view.label` | View | `timetable.options.view` | Ansicht |
| `absences.empty.off` | Absence tracking is switched off. | `onboarding.absences.off` ("Absence tracking is off.") | |

Today therefore shows "25 Min. left", "25 хв left", "25 分 left", "in 5 p". The catalogue's comments describe exactly this use ("the time left, e.g. '25 min left'").
*Fix:* use these keys and drop the five desktop ones. `a11y.task.repeats` ("repeats") can replace `tasks.repeats` too, with a capital letter where the language uses one. That leaves 21 or 22 texts to translate.

## 5. Condition for the commit

**C1.** The `PROVENANCE.md` row for `mobile.json` still says "in English and Slovak". It must say all 13 languages.

## 6. Should fix

- **S1. Language of the English stand-ins.** The page says `lang="de"`, and no stand-in is marked as English (0 elements with `lang`), so a screen reader speaks English words with German rules (WCAG 3.1.2). It goes away for good when the texts are translated. If any language ships with stand-ins, mark at least the visible ones: "Break or free period", "List", "Swap days and periods", "Nothing is due today.", the error sentences.
- **S2. Tests miss three cases.** I damaged the data in a scratch copy, eleven ways. Seven are caught: a missing language, a missing or empty plural form, an empty text, a stand-in that differs from English, a key missing in the list. **Not caught:** a key that a view uses is deleted (the raw key would be shown); a placeholder is lost in one language ("%@" gone); a flag is removed, or a whole language section disappears from `UNTRANSLATED.md`. Add: every literal key in the views exists; placeholders are the same in every language; desktop texts equal to English are flagged.
- **S3. Week start.** The core always uses Monday unless the data says otherwise. Of the 13 default regions this is wrong for **Japan** (Sunday), and also for some regions of a supported language, above all English in the United States and Canada. The setting itself is parity row P-123, REQUIRED in M2, so it belongs to that work, not to this change. Name it there.

## 7. Notes

- The catalogue marks every text except English as "needs_review", Slovak included. "Copied unchanged" is not "checked".
- Slovak and Czech proposals read well. For 2 to 4, "zostáva" and "zbývá" are strictly "zostávajú" and "zbývají"; with B1 the first pair is no longer needed.
- Japanese shows the week as "10月12日～2026年10月18日", with the year in the middle. `Intl.DateTimeFormat.formatRange` would do better in every language.
- Traditional Chinese readers getting English is a sound default, because Simplified is not theirs. Tell the owner.
- An invalid tag would make `pickLocale` throw and leave the page empty. Browsers do not report such tags, so this is only a remark.

## 8. Not checked

- The quality of the translations in the eleven languages.
- A real screen reader, macOS, and fonts for Japanese and Chinese on a system without them.
- The author's own render check and screenshots; I used my own.
- The interface together with the unfinished reminder work.

## 9. Re-review (2026-12-30)

**VERDICT: PASS**, on condition that the `PROVENANCE.md` row (C1) is corrected in the same commit: it still says "in English and Slovak".

29 files, SHA-256 over `<blob>  <path>` (LF, sorted): `603fac70838606c4b3eb4a63915ee96042505a36bc7fb836431ea8436630f3f8`. Built on a clean copy of the last commit as before, without the unfinished reminder import; there the frontend gate passes with 16 of 16 tests.

| Finding | State | Evidence |
|---|---|---|
| B1 existing translations | **RESOLVED** | All 140 copied keys × 13 languages (1,820 entries) equal the catalogue, the twelve new ones included. In the app: "noch 25 Min.", "in 5 Min.", "залишилось 25 хв", "через 5 хв", "2 von 5 Teilaufgaben erledigt", "1 von 2 Fehlzeiten genutzt · noch 1" |
| C1 provenance | **NOT RESOLVED** | see the condition |
| S1 language of stand-ins | **RESOLVED** | `lang="en"` on "List", "Break or free period" and its spoken status; none on translated texts |
| S2 tests | **RESOLVED**, one gap (N1) | caught now: a deleted key, a lost placeholder, a missing flag, a missing list section |
| S3 week start | open by design | helper present and tested, waits for the commands (P-123) |

**The twelve keys fit their places.** Meaning and placeholders are right, including the changed argument order of `absences.line.used` (allowance first). "Periods in rows" describes the state, so the button now has a pressed state, and it matches the table that is shown. "Something went wrong. Try again." for an invalid argument is general but fair. Capitals: "repeats" is raised in code. The countdown and the subtask line start with a small letter in several languages ("noch 25 Min.", "zostáva 25 min"), as on mobile; acceptable.

**N1 (should fix).** The new key test takes the known families from the data itself. If the **only** key of a family is deleted, the family is unknown and the test stays green: I removed `now.marker` and `onboarding.absences.off` in turn and it passed, although views use both. `share.error.failed` is the third such key. Compare with a fixed list of families, or treat every `t("…")` literal as a key.
