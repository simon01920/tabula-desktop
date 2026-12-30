# QA review: P11, text expansion for read-aloud

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: REJECT.** The engine of this work is very good: nothing I threw at it broke it, and ordinary Slovak, Czech and English school sentences come out right. Two operators get lost, which turns a correct formula into a wrong one (B1, B2). Both fixes are small.

## 1. Reviewed content

Uncommitted files on base `09e1fb4`, copied to a git-ignored folder and built there. The live files had not changed at the end. SHA-256 over the list (`<blob>  <path>`, LF): `f7973f80c8df2cb074279fc345e0aa6c902ea8fd4975e716f45a82175bacdb69`

```
9ec1520a14aa99ad385f356309e1bd92c19f8995  crates/tabula-core/README.md
f43d90b6d0c2b741eb151401bb0a36a0419994c3  crates/tabula-core/src/lib.rs
34f595f7005062d93dd43c9d9d1af24add7fc016  crates/tabula-core/src/spoken/abbreviations.rs
8a5c48fb1cd52baac2869000a1dc89c8e6862253  crates/tabula-core/src/spoken/mod.rs
9fa464d0824b024ffcacad0ed16ded8690bab818  crates/tabula-core/src/spoken/nouns.rs
0fa7094184f7b5f8b00cda4b26db8bb6f05a7cc8  crates/tabula-core/src/spoken/rules.rs
7120c0e2e00363b44efefaab563797c95f68e94c  crates/tabula-core/src/spoken/text.rs
1f6cc60a1d96958170525a75744edadcfb6c347b  crates/tabula-core/src/spoken/units.rs
0364d9b70f7e02aa00480670c95308d3aabceb45  crates/tabula-core/src/spoken/words.rs
bdda4cf3b3c9c2603964cccd4702b0db1ddd373b  crates/tabula-core/tests/spoken.rs
368d2ac748b6f2c81216f8587b088c2b63fd1c6c  crates/tabula-core/tests/spoken_properties.rs
4b66c9561cb1f47a79a4607c0e4da32ad52628a7  tests/fixtures/spoken/REVIEW-cs.md
b471535dc4bed95ac2953754d1d7566a3363c800  tests/fixtures/spoken/REVIEW-sk.md
a1f7223c94ba3f4a8794b5a4226f67bf876d2d68  tests/fixtures/spoken/cs.json
4103fa46d73381cc225a72fde1626703b7393a52  tests/fixtures/spoken/en.json
1248e6477a7beb83ae25fc39d59d7ca4337aee24  tests/fixtures/spoken/sk.json
```

## 2. Results

| Check | Result |
|---|---|
| `cargo test`, Clippy with `-D warnings`, format (all for `tabula-core`) | pass |
| `cargo deny` for the core, licences and bans | pass; the only direct dependency is still `sha2` |
| Specification examples (§9.5) against the fixtures | **300 of 300 equal**, compared by script against the specification itself |
| Fixture counts | 171, 163, 78; † 61 and 60; as claimed |
| Own random and hostile text: 400,000 texts, each in three languages (mixed scripts, right-to-left, emoji, combining marks, all planes, all kinds of digits) | **0 failures**: no panic, no number left, no gap or overlap, no lost piece, every range on a character boundary |
| Worst speed found, from 3,000 random repeated patterns | linear: 60 ms, 610 ms, 3.2 s for 20 kB, 200 kB, 1 MB (`一`, a direction mark, `č.9a{` repeated) |
| 1 MB of digits; 100,000 full stops | 38 ms; 10 ms |
| Normal note text, release build | 2,300 to 3,100 characters per ms; a block of 2,000 characters 1.1 ms (p95; budget 5 ms) |
| Memory | at most 86 MB more for a 1 MB text of single digits |
| Stable: my 333 sentences of the first three lists expanded twice | no difference. This supports the claim beyond the author's phrases |
| Windows ARM64 | `cargo check` passes, no system library needed |
| Public API | additive: one new module |

## 3. Blocking findings

**B1. The minus disappears after a letter. The claim about `x−3` is false.** A comment in `sign_word` says that "x−3" with the real minus sign is a minus. It never gets there: `code` starts at the letter, takes `−` as a hyphen and wins by length. No fixture covers it.

| Input | Spoken | Expected |
|---|---|---|
| `x−3` (real minus sign) | iks tri | iks mínus tri |
| `x-3 = 5`, `y = x-3` | iks tri rovná sa päť | iks mínus tri … |
| `2x-3 = 7` | dva iks tri rovná sa sedem | dva iks mínus tri … |
| `(x-3)(x+3)` | (iks tri)(iks plus tri) | iks mínus tri … |
| `x²-4 = 0` | iks na druhú-štyri … | … mínus štyri … |

*Fix:* `code` must not join over `−`. With a keyboard hyphen, a **single letter**, a number with a single letter, or a power beside the hyphen makes it a minus when the same expression holds a maths sign or stands in a bracket with one. Without that, `A-12` stays a code. The specification needs this exception too: its row "a letter directly on one side: silent" contradicts "a maths sign on either side makes it a minus".

**B2. The colon as a division sign must be read now.** It is **the** division sign in Slovak and Czech schools. `12 : 4 = 3` is spoken "dvanásť štyri rovná sa tri"; `12 × 3 : 4` "dvanásť krát tri štyri"; `(12 : 3) + 4` loses it as well. The author named this gap honestly; the specification has no rule.
*Fix:* a colon between two operands is "delené" / "děleno" when a maths sign stands on either side of the expression, or the colon has spaces on both sides and no ratio or score word is near. `3:2` and `10:12` alone stay as they are. Add the row to the specification.

## 4. Should fix, most important first

- **S1. "o 14 hod."** gives "o štrnásť hodín", which means "in 14 hours", not "at two". The same with `o 14 h`, `o 8 hod. ráno`, `od 8 do 14 h` ("od ôsmich do štrnásť hodín"). Expected "o štrnástej", "o ôsmej ráno", "od ôsmej do štrnástej". Very common in Slovak. The specification only knows times with minutes; add a rule for an hour with "h" or "hod." after a time preposition. Czech `v 14 hod.` is right.
- **S2. Compound units.** `1000 kg/m³` → "tisíc kilogramov em na tretiu"; `300 000 km/s` → "tristotisíc kilometrov s", also in English. Allow any listed unit over any listed unit.
- **S3. `3 mld. €`** → "Tri mld." and then an **empty** sentence: the currency is lost. Add "mld." and "miliarda".
- **S4. Two of an unlisted neuter noun:** `2 perá`, `2 autá`, `2 auta` → "dva perá", "dva autá", "dva auta"; expected "dve", "dvě". A safe rule: after 2 to 4, a noun in -á (Slovak) or -a (Czech, no preposition) is neuter plural. Add auto, pero and similar words to the lists.
- **S5. `2x týždenne`, `3x denne`** → "dva iks týždenne". Expected "dvakrát". `x` directly behind a number and before a word that is no maths sign means "krát".
- **S6. `s. 45 - 52`** → "štyridsaťpäť mínus päťdesiatdva". This follows the specification, which makes a hyphen with spaces a minus. After a structure word (strana, kapitola, cvičenie) it should be a range. Change both.
- **S7. `5. A trieda` at the start of a line** → "Päť." and a new sentence. A class word directly **after** the letter should count too.
- **S8. Case after an abbreviation:** `Podľa § 5` → "Podľa paragraf päť"; expected "paragrafu". `Prečítaj si s. 5` → "strana"; expected "stranu".
- **S9. `7./8. hodina`** → "Sedem.ôsma hodina".
- **S10. English:** `am` and `pm` go to the engine as words, so it may say the verb "am"; speak the letters. `Jan 5`, `5 Jan` are "Jan five"; add the short month names. `4th June` lacks "of".
- **S11. `docs/PROVENANCE.md`** needs its row before the commit.

## 5. The 82 additional fixtures and the maps

I read all 82 texts and all maps with more than one piece. The maps are right: one piece per decision, a shared full stop once. One exception is harmless: `10 m/s²` is cut into two pieces.

**These fixtures record what the code does, not what is right:**

| Fixture | Recorded | I would expect |
|---|---|---|
| sk-more-26, cs-more-23 | "Prečítaj si strana päť", "Přečti si strana pět" | stranu |
| sk-more-27, cs-more-24 | "Podľa paragraf päť", "Podle paragraf pět" | paragrafu |
| sk-more-24, cs-more-20 | `2½ hodiny` → "dva a jedna polovica hodiny" | "dva a pol hodiny", "dva a půl hodiny" |
| en-more-05 | "two and one half hours" | "two and a half hours" |
| sk-more-20 | `0,50 €` → "nula eur päťdesiat centov" | "päťdesiat centov", as English does |
| en-more-03 | "eight forty-five am" | letters |
| en-more-07 | "before Christ", "anno Domini" | "B C", "A D" are what people say; owner's choice |

Doubtful, for the native speaker: "V triede tretej á" (perhaps "v triede tretia á"), "odmocnina z deväť" ("z deviatich"), "deväťdesiat te roky" (a stated limit, but it sounds broken).

## 6. My own sentences

266 Slovak, 51 Czech and 48 English inputs, among them all colliding inputs of the specification review. The collisions are all right, except the known `od V.A. Nováka`. Everything wrong is listed in sections 3 and 4, plus:

- `v 1. rade` → "v prvej rade" (adviser); a pupil means the row, "v prvom rade".
- `Ján Pavol II.` stays "II.": only single listed names are rulers.
- `2πr` leaves "πr"; `kWh`, `MB`, `mmHg` stay as written, as the specification says.
- `2^3` → "dva tri", `2*3=6` → "dva tri": common ways to type a power and a product.

Examples that are right: "od dvadsiateho deviateho októbra do druhého novembra", "o dvadsiatej prvej nula päť", "Skončil som na druhom mieste", "S dvoma kamarátkami", "Pred piatimi minútami", "s dvaceti pěti žáky", "ke třem kamarádům", "kolem osmé a před devátou", "Karel Čtvrtý se narodil roku třináct set šestnáct".

**Confidence:** high for the forms in the tables, medium for what sounds natural. I am not a native speaker; the review lists for the owner stay necessary.

## 7. The author's decisions

| Decision | Judgement |
|---|---|
| Capital letter and full stop for standalone examples | right |
| `x−3` is a minus | right as a rule, **not what the code does** (B1) |
| `5A` a code, `5 A` amperes | right |
| Up to four capitals or three mixed letters are spelled | right; put it into the specification |
| Adjective only before a short noun list | right |
| `od V.A. Nováka` read as a class | leave it. It follows the specification and is rare; the opposite rule would break `do II.B.` |
| A skipped sign between two words speaks a space | right |
| Rule form for choices 8 and 9 | right |
| Division colon left out | **fix now** (B2) |

## 8. API

Enough for both uses. `range()` marks the sentence. For timing by word, unchanged pieces have the same text on both sides, so a position inside maps one to one, and a changed piece maps as a whole. Three points for the documentation:

- A sentence can have an **empty** spoken text (a lone emoji or sign). The speech crate must skip it.
- A line break does not end a sentence: `Kúp chlieb`, new line, `Kúp mlieko` is one sentence without a pause. Consider ending a sentence there.
- There is no longest sentence. A text without full stops arrives in one piece; the speech crate needs its own limit.

## 9. Origin

The noun lists (235 Slovak, 221 Czech) are school words sorted under the author's own ending patterns, and the abbreviations are those of the specification. I see no sign of a copied dictionary or of a known number library. This is a judgement from reading, not a proof.

## 10. Not checked

- iOS: the target is not installed.
- How the engines pronounce the letter names and the remaining signs.
- The rest of the gates for the whole workspace.

## 11. Re-review (2026-12-30)

**VERDICT: PASS**, on condition that the `PROVENANCE.md` row (S11) is in the same commit. N1 to N4 below should follow soon.

SHA-256 over the list below (`<blob>  <path>`, LF): `07acc0a342294c79dc8fbe2041bf569579ddcdcb321c26350775a932f16120ff`. The live files had not changed at the end.

```
10fad8b63c234ca8e72b463eb796187d28464817  crates/tabula-core/README.md
fbfe2a5b0912b7438fc7ecd6edadc0f72f8bd2f4  crates/tabula-core/src/lib.rs
e56e4f4cfdfc7ff73f14e54545ecf93f911714b9  crates/tabula-core/src/spoken/abbreviations.rs
1a552e297cb47e385152a569ba51fddb57b99f65  crates/tabula-core/src/spoken/mod.rs
691c71357803264ddaedb70725ca1ce081c72f4a  crates/tabula-core/src/spoken/nouns.rs
a0aa6ef400e17f53ca461e07216a4a1e581321ac  crates/tabula-core/src/spoken/rules.rs
7120c0e2e00363b44efefaab563797c95f68e94c  crates/tabula-core/src/spoken/text.rs
4c3d91d0dc339dded396febaf131eddea58b9b4d  crates/tabula-core/src/spoken/units.rs
50a60a0a4c8ec626408bf27f2bfbdcaa1ad3a6d5  crates/tabula-core/src/spoken/words.rs
53c5dac631f4364860334c3c055788f0b1121fba  crates/tabula-core/tests/spoken.rs
7949c9ce1329a031ba83d6f23df72385b4de92a0  crates/tabula-core/tests/spoken_properties.rs
5a3a80fa0ed2702c3a6b30844d7e71a7fbcc1881  docs/specs/READ_ALOUD.md
46d822fcfd996325fb793a038f19923d994c8813  tests/fixtures/spoken/REVIEW-cs.md
bcc145d34f2e1b553c21ca8a645e9e4f543dfff3  tests/fixtures/spoken/REVIEW-sk.md
af2b607bb879ecc645938c15423b4510aba6ff60  tests/fixtures/spoken/cs.json
16ee387d7d2e5488e6d940906a5bb12c9f87ba57  tests/fixtures/spoken/en.json
c5d573b2a30366200cdf638a2465ec017bd3dacb  tests/fixtures/spoken/sk.json
```

Built in a fresh copy. The library's 23 unit tests, 7 fixture and 6 property tests, format, and Clippy for the library and both `spoken` tests pass. Clippy for **all** targets does not build at the moment, because a test of the unfinished `mutations` module does not compile. That is not part of this work, but the gate stays red until it is done.

| Finding | State | Evidence with my own inputs |
|---|---|---|
| B1 lost minus | **RESOLVED** | `x−3`, `x-3 = 5`, `y = 2x-3`, `(x-3)(x+3)`, `3-x = 1`, `a-b = c`, `f(x) = x-1`, also in Czech and English. `x-3` alone is a code, as stated |
| B2 division | **RESOLVED** | `45 : 9 =`, `12 × 3 : 4`, `(12 : 3) + 4`, `12:4=3`; ratios, times and scores near a score word are unchanged |
| S1 hours | **RESOLVED** as decided; see N2 | `o 14 h` → "o štrnástej", `o 8 hod. ráno` → "o ôsmej ráno" |
| S2 compound units | **RESOLVED** | also `g/cm³`, `€/h`, `m/s²` |
| S3 `mld.` | **RESOLVED** | no empty sentence in 450,000 random runs |
| S4 to S7, S9, S10 | **RESOLVED** | "dve perá", "dvakrát denne", "strany štyridsaťpäť až päťdesiatdva", "piata á trieda", "siedma lomeno ôsma hodina", "A M", "January the fifth" |
| S8 case after an abbreviation | **RESOLVED** | "stranu päť", "paragrafu päť" |
| S11 provenance row | **NOT RESOLVED** | `PROVENANCE.md` does not mention the module |

**Hostile loop:** 150,000 new texts, each in three languages: 0 failures. Worst speed still linear, 4.0 s for 1 MB; 2,000 characters take 1.1 ms.

**Specification against fixtures:** 375 examples compared by script, all equal. The new rows describe what the code does, except for N1.

**Additional fixtures:** all 93 read again (44 Slovak, 32 Czech, 17 English). No wrong case or agreement found. The rows I had objected to are corrected.

### The two decisions, tried on student sentences

| Input | Spoken | Judgement |
|---|---|---|
| `12 - 15 rokov`, `5 - 10 €`, `po 5 - 10 minútach`, `8 - 16 hod.` | ranges, right cases | right |
| `15. - 20. 3.`, `2. - 6. september`, `s. 3 - 5, 8 - 10, 15`, `8:00 - 8:45` | ranges | right |
| `8 - 5 °C` | osem mínus päť stupňov | as decided; rare |
| `-5 - 3 °C`, `-10 - -5 °C` | "mínus päť mínus tri stupne", "mínus desať mínus mínus päť" | **wrong**, N1 |
| `Vyhrali sme 3 - 2.` / `Prehrali sme 2 - 5.` | "tri mínus dva" / "dva až päť" | **wrong**, N3 |
| `Vypočítaj 3 - 5` | tri až päť | the stated limit |
| `do 2 h`, `Meškal 2 h.` | do dvoch hodín, dve hodiny | right |
| `príď pred 18 h` | "pred osemnástimi hodinami" | means "18 hours ago", N2 |

The range as the default is a good decision.

### New findings (should fix, not blocking)

- **N1. Temperature ranges that begin below zero.** `-5 - 3 °C` becomes a calculation, `-5 – 3 °C` "mínus päť tri stupne". The sign of the first number seems to count as "another operator", and the comparison ignores it. By the specification the second number is larger, so this is a range: "mínus päť až tri stupne Celzia". Compare with the sign, and add fixtures for all three.
- **N2. Hours from 13 on are clock times** in nearly every sentence: `pred 18 h`, `do 20 h`, `po 15 hod.`. Use "pred osemnástou", "do dvadsiatej", "po pätnástej" there, and keep the cardinal for smaller numbers. This changes the decision, so it is the lead's choice.
- **N3. Score words should work for the hyphen too** (`Skóre 3 - 2`, `Stav 0 - 0`), as they do for the colon. And `Kanada - USA 4 : 2` without a score word is now a division; two capitalised names with a dash before the numbers could count as a score.
- **N4. Telephone numbers with a spaced hyphen:** `Tel. 0905 - 123 456` → "nula deväť nula päť až stodvadsaťtritisíc …". A number with a leading zero, or one after "tel.", is never the start of a range.
- **N5.** The letter x between two numbers (`2 x 3 = 6`) is "x" and not "krát"; `2 x denne` with a space likewise.

**Not checked:** as in section 10, and the finished workspace gates.

## 12. Third check (2026-12-30)

**VERDICT: PASS.** N1 to N5 are **RESOLVED**, and the `PROVENANCE.md` row (S11) is there. Checked: the uncommitted changes on top of `e8c67ac`, in a fresh copy. SHA-256 over `<blob>  <path>` of `src/spoken`, `tests/spoken*`, `tests/fixtures/spoken` and `READ_ALOUD.md` (sorted, LF): `63a4f49246b7fc5a7fce3e7dec738cb57bf0de4720937bb163fc2c52f17bb0d6`.

| Finding | Inputs and what is spoken |
|---|---|
| N1 | `-5 - 3 °C`, `-5 – 3 °C`, `−5 - 3 °C` → mínus päť až tri stupne; `-10 - -5 °C` → mínus desať až mínus päť; `x = -5 - 3` stays a calculation |
| N2 | `pred 18 h` → pred osemnástou; `do 20 h.`, `po 15 hod.`, `od 14 do 16 h` as clock times; `do 12 h`, `do 30 h`, `po 36 h` stay durations |
| N3 | `Vyhrali sme 3 - 2.`, `Prehrali sme 2 - 5.`, `Kanada - USA 4 : 2`, `Stav 0 - 0` → two numbers; `Bratislava - Košice 5 - 8 h` stays a range |
| N4 | `Tel. 0905 - 123 456`, `tel. 02/1234 5678`, IBAN, PSČ → digit by digit; `č. 214 - 218` a range |
| N5 | `2 x 3 = 6`, `4 x 100 m`, `2x3` → krát; `2 x denne` → dvakrát; `2 x + 3 = 5` keeps the letter |

Czech and English neighbours are right too. 23 unit, 7 fixture and 6 property tests, format, and Clippy for the library and the `spoken` tests pass; fixtures 225, 213 and 101. 100,000 hostile texts in three languages: 0 failures. Worst speed is linear: 6.0 s for 1 MB of `24²č.`, 0.12 s for 20 kB.

Two rare readings to know, no action needed: `-3 - -8 °C` (falling, both below zero) → "mínus tri mínus mínus osem"; `Vyhrali sme 3 - 5 cien.` → "tri päť cien". The native-speaker review stays open.
