# QA review: revised read-aloud specification

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: REJECT.** The owner's decisions are carried over faithfully and most of the language is right. Two things must change before this is built: the order of the expansion rules gives wrong readings for everyday school input (B1), and the terms paragraph for the Supertonic model can collide with the GPL and the AGPL (B2). Both are text changes.

## 1. Reviewed content

Uncommitted diff of `docs/` on base `03fca95`. SHA-256 over the list below (`<blob>  <path>`, LF): `847b9167e86512b9cc130c638e627d060adeb19de1729a29b7d3319e7ca69952`

```
701f2397f6aee150abb8a0582910cfd25d369092  docs/ARCHITECTURE.md
c04a2ddcee12e129bedcba3b45fd8b4e2f5a81ae  docs/PLAN.md
a7a74295e99e71bf6374a73f05a299615fb68326  docs/adr/0004-shared-core-licensing-boundary.md
955d876f2624df4eeb466b0bb83b60c022897b7e  docs/specs/EDITOR.md
9049534da4ea3d65e56eb364df55b12bb8f7a5fa  docs/specs/PRIVACY.md
738377f9c425f6fd48b789524706a686f9f3c098  docs/specs/READ_ALOUD.md
79936c6cf7b9d44b3f91d2f37b88246c28f1fa54  docs/specs/RELEASE_TEST_MATRIX.md
8593174dcdf7e3fa8d2ead976dfc99f6e80d3fc5  docs/specs/SECURITY.md
```

## 2. Method

Read all eight files, the owner's rows in `DECISIONS.md`, the listening-test results with their raw measurement files, and the voice research. Recomputed sizes from the files on disk. Read again at the source on this date: Piper's `COMMERCIAL_USE.md`, `LICENSING.md` and `libpiper/CMakeLists.txt`; the page of the cori author; the Supertonic model card and the full licence text; the state of its archived repository; GitHub's page on releases; the texts of GPL-3.0 and AGPL-3.0. The expansion rules were applied by hand to about 40 inputs: nothing is implemented, so this is a reading of the text, not a test.

## 3. Results in short

| # | Question | Result |
|---|---|---|
| 1 | Owner's decisions | **Faithful.** Lili and Jirka accepted; Supertonic for Slovak and Czech only with numbers written out; expansion for every engine; Piper stays; all three tested English voices offered; one pack per language, nothing bundled; male and female voice in each language. The defaults, hosting and decimal form are marked as proposals. Nothing dropped |
| 2 | Figures | Sizes, load times, memory and library sizes agree with the files, except S1 and S2 |
| 3 | Licences | Facts about the engines and voice data agree with the sources; one conflict missed (B2), one caveat missing (S3) |
| 4 | Language | 60 Slovak and 60 Czech examples in §9.5, and all sentences of §10.2, read. One wrong form, a few rules too wide, some forms missing (section 6) |
| 5 | Span map | Sound: pieces cover the input without gaps, one segment for everything decided together, UTF-8 to UTF-16 named and tested. Two gaps (S4) |
| 6 | Rule collisions | **B1** |
| 7 | Downloads | Pinned hashes inside the signed app stop a hostile host or network, a wrong voice and a downgrade. Gaps in S5 |
| 8 | Plan | P11 is placed and sized sensibly; the owner's complaint is tested; every point of the old acceptance is still there |
| 9 | Consistency | The eight files agree with each other. The ban "by name" exists only on paper (S6) |

## 4. Blocking findings

**B1. The order of the classes (§9.5) gives wrong readings for common school input.** The text says "the first one in this order wins: phone and code strings, dates, times, ratios, currency and units, ranges, Roman numerals, ordinals, …".

| Input | What wins by the text | Result | Expected |
|---|---|---|---|
| `01.09.2025`, `05. 03.` | code string: it "starts with 0" and only decimals and times are excepted | digit by digit | prvého septembra … |
| `0 °C`, `0 %` | code string takes the 0; the unit then has no number before it | "nula" and an unread sign | nula stupňov Celzia |
| `mierka 1:50 000`, `v pomere 1:10` | time: hour 0–24 and two-digit minutes; times come before ratios | a time of day | jedna ku päťdesiattisíc; jedna ku desiatim |
| `5–10 kg`, `15–20 °C` | the unit takes "10 kg" before the range is seen | "5–" is left over | päť až desať kilogramov |
| `3.A`, `v 3. A`, `II.B` | ordinal table line 6 ("any other capitalised word"): cardinal, **end of the sentence** | "Tri." and a new sentence | tretia A, v tretej A |
| `Pozri kapitolu 3.2.` or `obr. 3.2.` | date, unless "Not after kapitola" also covers other cases and abbreviations | tretieho februára | tri bodka dva |
| `Odovzdajte do 15. 3. Potom napíšte …` | line 1: "that class"; nothing says whether the sentence ends | two sentences may become one | end of sentence before a capital letter |
| `Jana D. a Peter V.` | Roman numeral "after a name" (D = 500, V = 5) comes before abbreviations | "päťsto", "Piaty" | the letter |

*Fix:* (a) say that the **longest match** wins, and use the order only for equal length; (b) let dates come before code strings, and let a lone 0 be a cardinal; (c) let a ratio word before the number beat the time; (d) define "range + unit" and "fraction + unit" as one match; (e) add a class for school classes: number or Roman numeral, full stop, one capital letter; (f) say when the full stop of a date, an ordinal or a Roman numeral also ends the sentence; (g) allow a Roman numeral after a name only for the listed rulers; (h) put every line of this table into the fixtures.

**B2. The terms paragraph can become a "further restriction" on GPL and AGPL code.** The Supertonic licence (4a, 5) requires use restrictions that bind our users. §8, choice 6 puts them into "one paragraph in the app's terms". GPL-3.0 and AGPL-3.0 (section 10) forbid further restrictions on the rights they grant, and `libpiper` and eSpeak NG belong to other people, so the owner cannot waive that. The specification does not mention this.
*Fix:* say that the restrictions apply **only to the downloaded Supertonic model**, stand in a separate text accepted before that download, and never limit the use, change or passing on of the program. Add this question to the professional review. With this separation I see no conflict in shipping both in one paid AGPL app: GPL-3.0 section 13 and AGPL-3.0 section 13 expressly allow the combination (this can be VERIFIED, not ESTIMATE), selling is allowed, and the model is data that is offered separately. Not legal advice.

## 5. Should fix

- **S1. Pack sizes.** Recomputed from bytes: Slovak and Czech 208.54 MB, English 259.54 MB. The stated 208.5 and 259.5 are right **without** the MIT file of the converted package; with it and the readme they are 208.6 and 259.6. All three together are 386.0 MB, not 385.9 (sum of rounded numbers). List the exact files of the shared component; the MIT file should be among them, because its notice must be kept.
- **S2. Supertonic speed.** The table gives 0.40–0.58, which is the long passage only. The app works sentence by sentence, and there the raw data show 0.34–0.71, with one Slovak sentence (female) at **1.28**, slower than real time on the test PC. The male voice needed 0.51 for the same sentence and all are single runs, so it may be a disturbance. Give both ranges, measure again with repeats, and make "first sound" and "keeps up sentence by sentence" part of the spike.
- **S3. Piper voices: a caveat is missing.** Piper's own pages say that the project "makes no license grant of its own over voice models" and leaves the status of a trained model to a lawyer. "Model and data licence" in §3.4 should be "data licence", with this caveat. The training data of Supertonic are not described on its model card: say so. The CC BY 4.0 credit for the base voice is stated correctly.
- **S4. Span map.** The event carries a character range but no **block**; `speak` takes several blocks, so add the block's id. Say also to which sentence the space between two sentences belongs, and what the engine receives when a full stop is both part of a date and the end of the sentence (it needs the stop for its pause).
- **S5. Downloads.** Add to §5.3 and `SECURITY.md` §11.1: HTTPS only, also after a redirect; stop when more bytes arrive than the manifest says, otherwise a hostile host can fill the disk before the hash is compared; a pack is a list of single files, **no archive is unpacked**, and local names come from the manifest only (this rules out path traversal); whether the hash is checked again when a file is loaded or only after the download. "Never loads an unpinned file" promises the first.
- **S6. Ban by name.** §5.2 and ADR-0004 say that the engines "are banned by name". `deny-core.toml` has no `[bans]` section, and `scripts/gates.sh` runs only `check licenses`. The check that the core depends on no workspace member was not found either. No harm today: the crate arrows are right, `tabula-speech` depends on the core and never the reverse. Before P10 adds the engines, add a `[bans]` list (`tabula-speech`, `sherpa-onnx`, `sherpa-onnx-sys`, any `piper` or `espeak` crate), run `check bans licenses`, and add the dependency check. Name this step in P10.
- **S7. GitHub Releases.** The limits need not stay UNVERIFIED: GitHub's page states under 2 GiB per file and no limit on total size or bandwidth.
- **S8. Latest version.** The licence asks for reasonable efforts to use the latest model, while the project's repository is archived. Say who checks, and how often.

## 6. Language

My confidence: high for the forms listed as correct and for L1 to L3; medium for the rest. I am not a native speaker. The owner should decide the Slovak lines, a native speaker the Czech ones.

**I expect these to be wrong**

| # | Where | Text | Expected |
|---|---|---|---|
| L1 | Roman numerals, limits | Slovak `Karla IV.` → "Karla Štvrtého" | The Slovak genitive of Karol is **Karola**: "Karola Štvrtého". "Karla" is Czech |
| L2 | Times, rule | "Slovak uses the feminine ordinal after o, od, do, po" | Not for one o'clock: `o 1:00` → "o **jednej**", not "o prvej" |
| L3 | Times, rule | Czech covers only "v", "od", "do"; the rest falls back to "osm" | `po 8:00` → "po **osmé**", `před 8:00` → "před **osmou**", `kolem 8:00` → "kolem osmé". In Slovak also `pred 8:00` → "pred **ôsmou**" |

**Missing forms, add examples**

- Decimals agree with their last number: `3,2` → "tri celé dve desatiny" / "tři celé dvě desetiny"; `0,1` → "… jedna desatina" / "… jedna desetina"; `5,5` → "päť celých päť desatín" / "pět celých pět desetin". The word after zero ("celá" or "celých") is for the native speakers.
- Minutes under ten: `o 8:05`. Only English is defined.
- Feminine and neuter one and two with units and nouns: `1 €` → "jedno euro", `1 %` → "jedno percento", `2 hodiny` → "dve hodiny".

**Correct but perhaps unnatural; please listen**

- `3:2` as a ratio: "tri ku dvom" (I have also met "tri k dvom").
- `8:00–8:45`: "osem hodín až osem štyridsaťpäť" is stiff; "od ôsmej do ôsmej štyridsaťpäť" is what people say.
- The decimals with "stotín" / "setin", already marked unsure.
- `10% roztok` → "desať percent roztok": a known limit, but frequent in chemistry. "desaťpercentný roztok" is worth a rule.
- `21 žáků` → "dvacet jedna žáků": correct; "dvacet jeden žáků" is also used.

All other examples look right to me: counting after 1, 2–4 and 5+, "dvaja žiaci", "s troma kamarátmi", "se třemi kamarády", the years, the genitive dates, "v tretej kapitole", "ve třetí kapitole", decades and centuries, units, squares, currency, letters and signs. The 24 sentences of round 2 match the listening-test file word for word.

## 7. Notes

- Range or minus: `x = 10–3` is read as a score, because the rule looks only for a sign **after** the numbers; `x = 3–5` becomes a range. Let a sign on either side decide.
- A thousands group and two numbers side by side look the same (`kapitola 5 200 strán`). Unavoidable; name it as a limit.
- The review rule (every fixture approved) covers only what is in the fixtures. L2 and L3 would have passed it, since no example shows them. About 73 Slovak lines today, as the document says; the additions above bring about 20 more.
- P10 stays a Sonnet task with Opus review, although it now holds two native engines on three targets. The spike at least would be safer with Opus.
- PRIVACY and SECURITY say the same as READ_ALOUD about hosts, storage, removal and text staying on the device.
- READ_ALOUD does not say that downloads use HTTPS; SECURITY does (part of S5).

## 8. Not checked

- Pronunciation: no audio was heard.
- `libpiper` on any target, engine speed on a modest laptop, the installer estimate of 10–25 MB, the 5 ms budget.
- The cloud and system-voice research of §2, §3.1, §3.2 and §3.5, which this revision only carries over.
- The effort estimate, except its arithmetic, which is right.
- Whether the Supertonic voices belong to people who agreed to their use; the vendor does not say.
- All legal points need a professional.

## 9. Re-review (2026-12-30)

**VERDICT: REJECT**, narrowly: two sentences of rule text are missing (R1, R2). Everything else can be committed. This is the second rejection, so by the project's rules the lead may arbitrate. If R1 and R2 go in as worded below, I need no further full review, only a look at those lines.

SHA-256 over the list below (`<blob>  <path>`, LF): `0bfd4014ebdaaeccd10faff03601e7fd696b09cce2bd8e7898bb4dbc49f434ea`

```
387df57bf394a981f420d9636a30e1fd394a9065  deny-core.toml
701f2397f6aee150abb8a0582910cfd25d369092  docs/ARCHITECTURE.md
4d56effbea01948c6cf1c29a1254898216ed1fd5  docs/PLAN.md
3df079cfb0f5b7519531d5f4ee428266408f41c5  docs/adr/0004-shared-core-licensing-boundary.md
955d876f2624df4eeb466b0bb83b60c022897b7e  docs/specs/EDITOR.md
9049534da4ea3d65e56eb364df55b12bb8f7a5fa  docs/specs/PRIVACY.md
e6754f9ce73a4997c1060b5a551a109553c8a660  docs/specs/READ_ALOUD.md
7b7e023551b467c095a2b57bf493ace4bbd59bbf  docs/specs/RELEASE_TEST_MATRIX.md
1193ed8ecacfb82368693686ea97476fa8b522fc  docs/specs/SECURITY.md
8e83b18ac37a000932bdae1684c56173b29212f2  scripts/gates.sh
```

### Findings of the first round

| Finding | State | Evidence |
|---|---|---|
| B1 rule collisions | **NOT RESOLVED**, one case left (R1) | Longest match plus the table gives the expected reading for every input of section 4. All of them are fixtures, in Slovak and Czech |
| B2 model terms | **RESOLVED** | READ_ALOUD §3.4 and §8 (choice 6) and ADR-0004 say the same: only the downloaded model, a separate text, never in the terms of the program, no limit on using, changing or sharing it. Who declines gets the Piper voices. I see no remaining clash with section 10 of the AGPL or GPL. For the professional review |
| S1 sizes | **RESOLVED** | recomputed with the listed files: 208.54, 259.54 and 386.0 MB |
| S2 speed | **RESOLVED** | all four ranges match the raw files; the 1.28 is stated and marked for repeating |
| S3 Piper caveat | **RESOLVED** | also the missing description of Supertonic's training data |
| S4 span map | **RESOLVED** | block id, space between sentences, shared full stop |
| S5 downloads | **RESOLVED** | READ_ALOUD, SECURITY and the test matrix agree |
| S6 ban by name | **RESOLVED** for the core | tested, see below. The check for workspace dependencies is planned in P10 |
| S7, S8 | **RESOLVED** | |
| L1 to L3, missing forms | **RESOLVED** | "za Karola Štvrtého", "o jednej", "pred ôsmou", "po osmé", decimals, minutes under ten, "jedno euro" are right as far as I can judge |

**The disagreement about `3.A`: the author is right.** "tretia á" writes the name of the letter, as "á štyri" does for `A4`. A bare "A" could be spoken as the short word "a" (and).

### Inputs walked through the new text

| Input | What the text makes the app say | Right? |
|---|---|---|
| `do 01.09.2025. Potom` | prvého septembra dvetisíc dvadsaťpäť. New sentence | yes |
| `15. 3. 2025. Potom` | pätnásteho marca dvetisíc dvadsaťpäť. New sentence | yes |
| `do 15. 3. o 8:45` | pätnásteho marca o ôsmej štyridsaťpäť, one sentence | yes |
| `V mierke 1:50 000 sme o 8:45 …` | jedna ku päťdesiattisíc … o ôsmej štyridsaťpäť | yes, if "mierke" counts as the listed word (R3) |
| `Mierka mapy je 1:50 000` | unclear: does the ratio word have to stand directly before the number? | R3 |
| `5–10 kg`, `0,5 %` | päť až desať kilogramov; nula celých päť desatín percenta | yes |
| `v 3.A sa učíme` | v tretej á | yes |
| `Chodím do 3.A.` | "do tri." and then "A." | **no, R1** |
| `V.A. Novák` | initials unchanged | yes |
| `Peter V. a Jana D. píšu` | unchanged, one sentence | yes |
| `Výsledok je 3,14. Potom` | tri celé štrnásť stotín. New sentence | yes |
| `z −5 °C na −12 °C` (minus sign) | mínus päť … mínus dvanásť stupňov Celzia | yes |
| `-5 °C` (keyboard hyphen) | the sign has no rule and is skipped: päť stupňov Celzia | **no, R2** |
| `strany 12-18` (keyboard hyphen) | not defined | **R2** |
| `v rokoch 1939–1945.` | tisíc deväťsto tridsaťdeväť až tisíc deväťsto štyridsaťpäť | yes |
| `Vyhrali sme 3:2. Potom` | tri dva. New sentence | yes |
| `Prehrali sme 2:10. Potom` | taken as a time, but the words are the same: dva desať | yes |
| `1. 9. 2025 – 30. 6. 2026` | both dates; the dash is silent | acceptable; add "až" |

### New findings

**Blocking**

- **R1. A school class at the end of a sentence is not recognised.** The condition says the letter "is not followed by a letter or full stop". So `Chodím do 3.A.` fails, although the rule just below lists the school class among those whose full stop may end a sentence. *Fix:* "… not followed by a letter. A full stop after the letter ends the sentence. With a **Roman** number and a full stop after the letter, a preposition or a word for class or pupils must stand before it; otherwise the letters are initials." Fixtures: `Chodím do 3.A.`, `Chodím do 3.A. Potom idem domov.`, `Chodím do II.B.`, `V.A. Novák`.
- **R2. The keyboard hyphen is not defined.** Students type `-`, not `−` or `–`. By the text `-5 °C` loses its sign and is read as **plus** five, against the document's own principle that nothing about a number may go missing; and `12-18` is neither "a dash" nor "a hyphen with spaces". Not found in the first round. *Fix:* treat `-`, `–` and `−` alike: directly before a number, with a space, a bracket, an operator or the start before it, it is a minus; between two numbers without spaces it follows the range, score and maths rule. Fixtures: `-5 °C`, `strany 12-18`, `x = -3`, `5-10 kg`.

**Should fix**

- **R3. Ratio words.** Say that they count in every case ("v mierke") and up to a few words before the number. Simpler and safer: a colon followed by a number with a thousands group is always a ratio.
- **R4. Collision rows without a fixture:** `10:12`, `kapitola 8.45`, `3–2`, `CD`, `MIX`, `1989 korún`, `kapitola 5 200 strán`, `602 123 456`. They stand in the table with a winner but without the spoken text.
- **R5. More wrapper names exist** on crates.io: `piper1-rs`, `piper-tts-rs`, `piper-tts-rs-sys`, `piper-phonemize`, `piper-phonemize-sys`, `espeak-ng-oxide`, `espeakng-sys`. A name list is never complete; the real protection is that the core has one dependency and every new one is reviewed. Add these and say so.
- **R6. Old wording.** ADR-0004 says "active once the gate runs `check bans licenses`", and P10 lists it as still to do. It is active now.

### The ban, tested

In a scratch copy, with the same command as the gate:

| Change to the core | Result |
|---|---|
| none | exit 0 |
| an unlisted crate with an MIT licence (control) | exit 0 |
| a crate named `sherpa-onnx` that declares MIT | **exit 2**, "explicitly banned"; the licence check alone passes it |
| a harmless-looking wrapper that depends on `espeak-ng-sys` | **exit 2**, found through the wrapper |

`gates.sh` stops at the first failing step, so the gate fails.

**Not checked:** as in section 8. The rules were applied by hand; there is no program yet. The whole `gates.sh` was not run, only its command for the core.

## 10. Third check (2026-12-30)

**VERDICT: PASS.** R1 to R6 are **RESOLVED**; B1 is closed. Checked only the changed lines. The diff of `docs/` (without the reviews), `deny-core.toml` and `scripts/gates.sh` has this SHA-256 over `<blob>  <path>` (10 files, sorted by path): `44eda73c9c3741a373f7994bbe404ed816b2c1ccefd7b9dd85c7939637c9d5c7`.

| Input | What the text makes the app say | Fixture, Slovak and Czech |
|---|---|---|
| `Chodím do 3.A.` | Chodím do tretej á. | yes, also with a following sentence |
| `(3.A)` | tretia á | yes, inside a sentence |
| `-5 °C` | mínus päť stupňov Celzia | yes |
| `strany 12-18` | strany dvanásť až osemnásť | yes |
| `A-12` | á dvanásť | yes |
| `2025-03-15` | pätnásteho marca dvetisíc dvadsaťpäť | yes |
| `5 - 3 = 2` | päť mínus tri rovná sa dva | not this input; `10 - 3` covers the rule. Add it with the equals sign |

The eight missing collision fixtures are there, twenty crate names are banned, and the gate's command for the core reports bans ok, licenses ok.

One form for the Czech reviewer: `602 123 456` → "šest set dva milionů"; "miliony" may be preferred after "dva". All forms marked † still wait for native speakers, and the legal points for a professional.
