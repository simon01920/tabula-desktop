# Repair of the Slovak dictionary

`repair.txt` is applied to **copies** of the fetched files when the pack is made (`spell-spike pack`, function `repair` in `src/bench.rs`). Every line it takes out must be there exactly once; if not, the pack is not made. So it cannot be applied to another version by accident. The fetched files are never touched.

It fits hunspell-sk v2.4.9, commit `ee4ffc3`, only. A pack made with it is a changed work: it stays under the MPL-2.0, carries this folder, and says "based on hunspell-sk v2.4.9, changed by Tabula on (date)".

| § | Change | Why | Upstream |
|---|---|---|---|
| 1 | two rules added: "naj-" and "najne-" without the circumfix mark | najlepší, najvyšší, najviac, najskôr were refused: their basic form is already a comparative, so there is no ending that could carry the mark. Side effect: a few odd forms pass, such as "najhlavne" and "najneviac" | known: [issue 86](https://github.com/sk-spell/hunspell-sk/issues/86), open pull request 87, which marks 72 words one by one and has no such side effect |
| 2 | the three rules that turn -riť into -ri, -rime, -rite no longer apply after a short vowel; "vari" is listed as a word | "hovori", "hovorime", "hovorite" passed as right, and so for 161 of the 231 verbs in -riť. Those are typing without diacritics (hovorí, hovoríme, hovoríte). Kept after a consonant (opatri) and a long vowel (pári, mieri), where the form is right | **to be reported** |
| 3 | a new pattern `h` for dotyk, únik, kiosk, štrk, klobúk, padák, maják, dav, jav, and the forms klobúka, padáka, majáka | pattern `B` has no condition that fits them, so dotyku, dotykom, javy and so on were refused | known: [issues 66 and 68](https://github.com/sk-spell/hunspell-sk/issues/68). Issue 68 counts 106 such nouns; **most of them are still broken here**, among them foťák and pavúk |
| 4 | našom, našou, nášmu | the possessive pronouns have no pattern; their forms are listed one by one, and for náš these three were forgotten. môj, tvoj, svoj and váš are complete | known: issue 66 |
| 5 | flags for autobatéria, chloroplast, organela, priraďovací; the form organel | only the basic form was there, or a few forms | **to be reported** |
| 6 | ten school words | not in the dictionary. Patterns copied from rovnica, násobiť, podraďovací and the like | **to be reported** as proposals |
| 7 | 43 entries taken out (neskor, budu, podla, ludi and others) | words without their diacritics that are listed as if they were right | known and closed: [issue 80](https://github.com/sk-spell/hunspell-sk/issues/80) |

Left as it is: "pat", a real word (chess), although it is also "päť" without diacritics.

**Nothing was filed.** The report to file for 2, 5 and 6, in Slovak, by the owner or not at all:

> **Vzor E: tvary „hovori, hovorime, hovorite“ prejdú ako správne (v2.4.9)**
> Pravidlá `SFX E iť i riť`, `iť ime riť` a `iť ite riť` platia aj po krátkej samohláske. Hunspell preto prijme tvary bez dĺžňa: hovori, tvori, veri, hovorime, hovorite. Týka sa to 161 z 231 slovies na -riť s príznakom E. Pomohla by podmienka `[^aäeiouy]riť` a k nej `i[aeu]riť` pre mieriť a žiariť. Slovo „vari“ potom treba uviesť samostatne.
> Ďalej sa neohýbajú autobatéria, chloroplast, organela a priraďovací, a chýbajú nerovnica, roznásobiť, odštiepovať, predprítomný, eukaryotický, prokaryotický, jednoklíčnolistový, dvojklíčnolistový a fenolftaleín.

When a new upstream version is pinned: drop what it has repaired, then run the lists again. Issue 66 reports words that got lost after v2.4.9. A native speaker has checked neither the changes nor the Slovak text above.
