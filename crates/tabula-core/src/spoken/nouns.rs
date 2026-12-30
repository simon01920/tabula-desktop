// SPDX-License-Identifier: MIT OR Apache-2.0
//! The word list: common school and measure nouns, months and rulers with their forms, as patterns.
//! To add a noun, add it to the line of the pattern whose example it follows.
//!
//! An entry is `stem`, `stem:special` or `nominative>stem:special`. In a pattern `0` is the
//! nominative, `*` the special form (mostly the genitive plural), `/` separates variants.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::Language::{self, Czech, English, Slovak};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    /// Masculine, but not a person.
    Masculine,
    /// Masculine and a person: "dvaja žiaci".
    Person,
    Feminine,
    Neuter,
}
use Gender::{Feminine, Masculine, Neuter, Person};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Case {
    Nominative,
    Genitive,
    Dative,
    Accusative,
    Locative,
    Instrumental,
}
use Case::{Accusative, Dative, Genitive, Instrumental, Locative, Nominative};

const CASES: [Case; 6] = [
    Nominative,
    Genitive,
    Dative,
    Accusative,
    Locative,
    Instrumental,
];

/// One reading of a written form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub gender: Gender,
    pub case: Case,
    pub plural: bool,
    /// 1 to 12 for a month.
    pub month: u8,
    /// A king or queen whose name may be followed by a Roman number.
    pub ruler: bool,
}

type Row = (Gender, &'static str, &'static str);

const SK_NOUNS: &[Row] = &[
    (
        Masculine,
        "0 u/a u 0 u/e om|y ov/* om y och mi/ami", // bod
        "rok bod príklad ročník obrázok>obrázk test projekt predmet papier atóm prvok>prvk \
      meter>metr kilometer>kilometr centimeter>centimetr milimeter>milimetr liter>litr gram \
      kilogram zošit list riadok>riadk odsek zákon pokus krok semester>semestr diel dom strom \
      roztok objekt štát graf víkend večer polrok program film vynález typ spôsob druh kus text \
      dokument jazyk milión uhol>uhl trojuholník bit bajt cent dolár stĺp obvod obsah zlomok>zlomk \
      protón elektrón neutrón oceán národ svetadiel článok>článk sviatok>sviatk hlas paragraf \
      autobus vlak pohár koláč lístok>lístk pojem>pojm dôkaz dátum odstavec>odstavc",
    ),
    (
        Masculine,
        "0 a/u u 0 i/u om|e/i ov/* om e/i och mi/ami", // stroj
        "deň>dň:dní týždeň>týždň mesiac stupeň>stupň vzorec>vzorc stĺpec>stĺpc štvorec>štvorc kľúč \
      počítač kraj stroj obyčaj koniec>konc",
    ),
    (
        Person,
        "0 a ovi a ovi om|i/ovia/ia/* ov om ov och mi/ami", // žiak
        "žiak:žiaci spolužiak:spolužiaci študent kamarát chlapec>chlapc autor vojak:vojaci hráč \
      súrodenec>súrodenc brat:bratia syn člen kráľ profesor herec>herc vedec>vedc básnik:básnici \
      učiteľ spisovateľ priateľ obyvateľ čitateľ muž",
    ),
    (
        Feminine,
        "a y e u e ou|y * ám/am y ách/ach ami", // žena
        "knih:kníh kapitol:kapitol stran:strán úloh:úloh otázk:otázok hodin:hodín minút:minút \
      sekund:sekúnd škol:škôl tried:tried skupin:skupín vet:viet tabuľk:tabuliek vojn:vojen \
      známk:známok prestávk:prestávok metód:metód korun:korún osob:osôb žen:žien hlav:hláv \
      poznámk:poznámok prednášk:prednášok skúšk:skúšok budov:budov krajin:krajín planét:planét \
      bunk:buniek molekul:molekúl látk:látok vrstv:vrstiev kamarátk:kamarátok žiačk:žiačok \
      učiteľk:učiteliek študentk:študentiek spolužiačk:spolužiačok príčin:príčin chyb:chýb izb:izieb \
      kyselin:kyselín kartičk:kartičiek stránk:stránok hor:hôr riek:riek rán:rán \
      zľav:zliav ton:ton hr:hier literatúr:literatúr drah:dráh hodnot:hodnôt \
      priamk:priamok úsečk:úsečiek jednotk:jednotiek dvojk:dvojok trojk:trojok",
    ),
    (
        Feminine,
        "a e i u i ou|e * iam/ám/am e iach/ách/ach ami", // ulica
        "ulic:ulíc rovnic:rovníc lekci:lekcií revolúci:revolúcií stanic:staníc generáci:generácií \
      učebň:učební fotografi:fotografií operáci:operácií funkci:funkcií prác:prác teóri:teórií \
      verzi:verzií prezentáci:prezentácií polovic:polovíc štvrtin:štvrtín \
      tabuľ:tabúľ",
    ),
    (
        Feminine,
        "0 i/e i 0 i ou|i/e í iam/am i/e iach/ach ami/mi", // časť
        "časť vlastnosť úroveň>úrovň odpoveď miestnosť \
      udalosť skutočnosť činnosť súťaž báseň>básň zem oblasť \
      veľmoc noc",
    ),
    (
        Neuter,
        "o a u o e/u om|á/a * ám/am á/a ách/ach ami", // mesto
        "slov:slov mest:miest miest:miest jablk:jabĺk čísl:čísel percent:percent kol:kôl okn:okien \
      písmen:písmen pravidl:pravidiel eur:eur tel:tiel vajíčk:vajíčok \
      zrn:zŕn jadr:jadier vreck:vreciek kil:kíl aut:áut per:pier kolen:kolien krídl:krídel \
      zvierat:zvierat lietadl:lietadiel divadl:divadiel jazer:jazier",
    ),
    (
        Neuter,
        "e a u e i om|ia/a * iam/am ia/a iach/ach ami", // srdce
        "srdc:sŕdc vajc:vajec pol:polí mor:morí ohnisk:ohnísk",
    ),
    (
        Neuter,
        "ie ia iu ie í ím|ia í iam ia iach iami", // cvičenie
        "storoč cvičen riešen obdob vysvedčen zadan poschod vydan umiestnen podujat opakovan desaťroč \
      tisícroč polroč meran",
    ),
];

/// Forms that follow no pattern: form, gender, case, plural.
const SK_FORMS: &[(&str, Gender, Case, bool)] = &[
    ("človek", Person, Nominative, false),
    ("človeka", Person, Genitive, false),
    ("ľudia", Person, Nominative, true),
    ("ľudí", Person, Genitive, true),
    ("ľudí", Person, Accusative, true),
    ("ľuďom", Person, Dative, true),
    ("ľuďoch", Person, Locative, true),
    ("ľuďmi", Person, Instrumental, true),
    ("dieťa", Neuter, Nominative, false),
    ("dieťaťa", Neuter, Genitive, false),
    ("deti", Neuter, Nominative, true),
    ("detí", Neuter, Genitive, true),
    ("deťom", Neuter, Dative, true),
    ("deťoch", Neuter, Locative, true),
    ("deťmi", Neuter, Instrumental, true),
    ("dievča", Neuter, Nominative, false),
    ("dievčaťa", Neuter, Genitive, false),
    ("dievčatá", Neuter, Nominative, true),
    ("dievčat", Neuter, Genitive, true),
    ("dievčatám", Neuter, Dative, true),
    ("dievčatách", Neuter, Locative, true),
    ("dievčatami", Neuter, Instrumental, true),
];

const SK_MONTHS: Row = (
    Masculine,
    "0 a u 0 i om|e ov om e och mi",
    "január február marec>marc apríl máj jún júl august september>septembr október>októbr \
     november>novembr december>decembr",
);

/// Kings, emperors and popes. Names that many pupils have ("Filip V.") are left out on purpose.
const SK_RULERS: &[Row] = &[
    (
        Person,
        "0 a ovi a ovi om|ovia ov om ov och mi",
        "Karol Ľudovít Ferdinand Jozef Rudolf Leopold František>Františk Henrich Fridrich Žigmund \
      Vladislav Napoleon",
    ),
    (Feminine, "a y e u e ou|y * ám y ách ami", "Alžbet"),
];

const CS_NOUNS: &[Row] = &[
    (
        Masculine,
        "0 u/a u 0 ě/u em|y ů/* ům y ech/ách y", // bod
        "rok bod příklad ročník obrázek>obrázk test projekt předmět papír atom prvek>prvk metr \
      kilometr centimetr milimetr litr gram kilogram sešit list řádek>řádk zákon pokus krok \
      semestr díl dům>dom strom roztok objekt stát graf víkend večer dolar cent program film \
      vynález typ způsob druh kus text dokument jazyk milion úhel>úhl trojúhelník bit bajt obvod \
      obsah zlomek>zlomk proton elektron neutron oceán národ světadíl článek>článk svátek>svátk paragraf \
      hlas autobus vlak lístek>lístk pojem>pojm důkaz",
    ),
    (
        Masculine,
        "0 e i 0 i em|e/y ů/* ům e/y ích/ech i/y", // stroj
        "den>dn:dní týden>týdn měsíc stupeň>stupň vzorec>vzorc sloupec>sloupc čtverec>čtverc počítač \
      klíč konec>konc kraj stroj odstavec>odstavc koláč",
    ),
    (
        Person,
        "0 a ovi/u a ovi/u em|i/ové/é/* ů ům y ech/ích y", // žák
        "žák:žáci spolužák:spolužáci student kamarád autor voják:vojáci bratr:bratři syn člen \
      profesor básník:básníci",
    ),
    (
        Person,
        "0 e i/ovi e i/ovi em|i/é/ové ů/* ům e ích i", // učitel
        "učitel přítel>přátel:přátel hráč chlapec>chlapc sourozenec>sourozenc spisovatel král \
      obyvatel:obyvatel čtenář herec>herc vědec>vědc muž",
    ),
    (
        Feminine,
        "a y ě u ě ou|y * ám y ách ami", // žena
        "knih:knih kapitol:kapitol stran:stran úloh:úloh otázk:otázek hodin:hodin minut:minut \
      sekund:sekund škol:škol tříd:tříd skupin:skupin vět:vět tabulk:tabulek válk:válek \
      známk:známek přestávk:přestávek metod:metod korun:korun osob:osob žen:žen hlav:hlav \
      poznámk:poznámek přednášk:přednášek zkoušk:zkoušek budov:budov planet:planet \
      molekul:molekul látk:látek vrstv:vrstev kamarádk:kamarádek žačk:žaček učitelk:učitelek \
      studentk:studentek spolužačk:spolužaček příčin:příčin chyb:chyb učebn:učeben \
      kyselin:kyselin kartičk:kartiček stránk:stránek hor:hor řek:řek slev:slev tun:tun \
      hr:her dívk:dívek buňk:buněk hodnot:hodnot dráh:drah přímk:přímek úsečk:úseček \
      jednotk:jednotek dvojk:dvojek trojk:trojek",
    ),
    (
        Feminine,
        "e e i i i í|e í/* ím e ích emi", // lekce
        "lekc revoluc rovnic:rovnic ulic:ulic stanic:stanic generac funkc teori fotografi verz \
      prezentac operac prác polic:polic",
    ),
    (
        Feminine,
        "0 i/ě/e i 0 i í|i/ě/e í ím/em i/ě/e ích/ech mi/emi", // část
        "část vlastnost úroveň>úrovň odpověď místnost událost skutečnost činnost soutěž \
      báseň>básň oblast velmoc noc",
    ),
    (
        Neuter,
        "o a u o ě/u em|a * ům a ech/ách y", // město
        "slov:slov měst:měst míst:míst jablk:jablek čísl:čísel procent:procent kol:kol okn:oken \
      písmen:písmen pravidl:pravidel eur:eur těl:těl zrn:zrn jádr:jader kil:kil aut:aut per:per kolen:kolen křídl:křídel \
      zvířat:zvířat letadl:letadel divadl:divadel jezer:jezer",
    ),
    (
        Neuter,
        "e e i e i em|e/a í/* ím e/a ích i/y",
        "pol moř srdc vejc:vajec ohnisk",
    ),
    (
        Neuter,
        "í í í í í ím|í í ím í ích ími", // cvičení
        "cvičen stolet řešen obdob vysvědčen zadán poschod vydán umístěn opakován desetilet \
      tisícilet pololet pohoř měřen",
    ),
];

const CS_FORMS: &[(&str, Gender, Case, bool)] = &[
    ("lidé", Person, Nominative, true),
    ("lidi", Person, Accusative, true),
    ("lidí", Person, Genitive, true),
    ("lidem", Person, Dative, true),
    ("lidech", Person, Locative, true),
    ("lidmi", Person, Instrumental, true),
    ("dítě", Neuter, Nominative, false),
    ("dítěte", Neuter, Genitive, false),
    ("děti", Feminine, Nominative, true),
    ("dětí", Feminine, Genitive, true),
    ("dětem", Feminine, Dative, true),
    ("dětech", Feminine, Locative, true),
    ("dětmi", Feminine, Instrumental, true),
    ("děvče", Neuter, Nominative, false),
    ("děvčata", Neuter, Nominative, true),
    ("děvčat", Neuter, Genitive, true),
    ("léta", Neuter, Nominative, true),
    ("let", Neuter, Genitive, true),
    ("letům", Neuter, Dative, true),
    ("letech", Neuter, Locative, true),
    ("lety", Neuter, Instrumental, true),
];

const CS_MONTHS: Row = (
    Masculine,
    "0 a/u/e u/i 0 u/i em|y ů ům y ech y",
    "leden>ledn únor březen>březn duben>dubn květen>květn červen>červn červenec>červenc srpen>srpn \
     září říjen>říjn listopad prosinec>prosinc",
);

const CS_RULERS: &[Row] = &[
    (
        Person,
        "0 a ovi/u a ovi/u em|ové ů ům y ech y",
        "Karel>Karl Ludvík Ferdinand Josef Rudolf Leopold František>Františk Fridrich Zikmund \
      Vladislav Přemysl Otakar Napoleon",
    ),
    (Person, "0 e i/ovi e i/ovi em|ové ů ům e ích i", "Jindřich"),
    (Feminine, "a y ě u ě ou|y * ám y ách ami", "Alžbět"),
];

/// English needs only to know that a counted thing follows, not its form.
const EN_NOUNS: &str = "pages page people pupils students books words years days weeks months hours \
    minutes seconds questions points children boys girls men women metres meters kilometres \
    kilometers litres grams kilograms euros pounds dollars cents crowns soldiers inhabitants times \
    copies lines cells atoms molecules schools teachers friends exercises tasks cards tickets seats \
    steps votes homes houses species stars units degrees calories tonnes miles";

const EN_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const EN_RULERS: &str = "Henry Louis Charles George Elizabeth Edward James Richard William Philip Napoleon Ferdinand \
     Rudolf Leopold Joseph Catherine";

/// The ending "ě" softens the consonant before it: kniha, knize.
fn soften(stem: &str) -> String {
    for (hard, soft) in [
        ("ch", "še"),
        ("k", "ce"),
        ("h", "ze"),
        ("g", "ze"),
        ("r", "ře"),
        ("l", "le"),
        ("s", "se"),
        ("z", "ze"),
    ] {
        if let Some(start) = stem.strip_suffix(hard) {
            return format!("{start}{soft}");
        }
    }
    format!("{stem}ě")
}

/// The stem with an ending. Before "e" and "i" a soft consonant is written without its mark.
fn attach(language: Language, stem: &str, ending: &str) -> String {
    if ending == "ě" {
        return soften(stem);
    }
    if ending.starts_with(['e', 'i', 'í']) {
        for (soft, plain) in [('ň', 'n'), ('ť', 't'), ('ď', 'd'), ('ľ', 'l')] {
            if let Some(start) = stem.strip_suffix(soft) {
                let ending = match ending.strip_prefix('e') {
                    Some(rest) if language == Czech => format!("ě{rest}"),
                    _ => ending.to_owned(),
                };
                return format!("{start}{plain}{ending}");
            }
        }
    }
    format!("{stem}{ending}")
}

type Forms = HashMap<String, Vec<Reading>>;

fn add_row(language: Language, forms: &mut Forms, row: &Row, months: bool, ruler: bool) {
    let (gender, pattern, entries) = row;
    for (index, entry) in entries.split_whitespace().enumerate() {
        let (entry, special) = entry.split_once(':').unwrap_or((entry, ""));
        let (nominative, stem) = entry.split_once('>').unwrap_or((entry, entry));
        for (number, endings) in pattern.split('|').enumerate() {
            for (case, variants) in CASES.into_iter().zip(endings.split_whitespace()) {
                for ending in variants.split('/') {
                    let form = match ending {
                        "0" => nominative.to_owned(),
                        "*" if special.is_empty() => continue,
                        "*" => special.to_owned(),
                        _ => attach(language, stem, ending),
                    };
                    let reading = Reading {
                        gender: *gender,
                        case,
                        plural: number == 1,
                        month: if months { index as u8 + 1 } else { 0 },
                        ruler,
                    };
                    let readings = forms.entry(form.to_lowercase()).or_default();
                    if !readings.contains(&reading) {
                        readings.push(reading);
                    }
                }
            }
        }
    }
}

fn build(language: Language) -> Forms {
    let mut forms = Forms::new();
    let (nouns, irregular, months, rulers) = match language {
        Slovak => (SK_NOUNS, SK_FORMS, &SK_MONTHS, SK_RULERS),
        Czech => (CS_NOUNS, CS_FORMS, &CS_MONTHS, CS_RULERS),
        English => {
            let reading = |month, ruler| Reading {
                gender: Neuter,
                case: Nominative,
                plural: !ruler,
                month,
                ruler,
            };
            for noun in EN_NOUNS.split_whitespace() {
                forms.insert(noun.to_owned(), vec![reading(0, false)]);
            }
            for (month, name) in (1..).zip(EN_MONTHS) {
                forms.insert(name.to_lowercase(), vec![reading(month, false)]);
            }
            for name in EN_RULERS.split_whitespace() {
                forms.insert(name.to_lowercase(), vec![reading(0, true)]);
            }
            return forms;
        }
    };
    for row in nouns {
        add_row(language, &mut forms, row, false, false);
    }
    for &(form, gender, case, plural) in irregular {
        forms.entry(form.to_owned()).or_default().push(Reading {
            gender,
            case,
            plural,
            month: 0,
            ruler: false,
        });
    }
    add_row(language, &mut forms, months, true, false);
    if language == Czech {
        // "září" has one form for almost every case.
        for case in [Genitive, Dative, Locative] {
            forms.entry("září".to_owned()).or_default().push(Reading {
                gender: Neuter,
                case,
                plural: false,
                month: 9,
                ruler: false,
            });
        }
    }
    for row in rulers {
        add_row(language, &mut forms, row, false, true);
    }
    forms
}

/// The readings of a word in small letters; empty for a word that is not listed.
pub fn readings(language: Language, word: &str) -> &'static [Reading] {
    static FORMS: [OnceLock<Forms>; 3] = [const { OnceLock::new() }; 3];
    if word.is_empty() {
        return &[];
    }
    FORMS[language as usize]
        .get_or_init(|| build(language))
        .get(word)
        .map_or(&[], Vec::as_slice)
}

/// The form of a listed noun, given in the nominative.
pub fn noun_form(language: Language, noun: &str, case: Case, plural: bool) -> Option<String> {
    let rows = match language {
        Slovak => SK_NOUNS,
        Czech => CS_NOUNS,
        English => return None,
    };
    for (_, pattern, entries) in rows {
        let form = |entry: &str, number: usize, case: Case| {
            let (entry, special) = entry.split_once(':').unwrap_or((entry, ""));
            let (nominative, stem) = entry.split_once('>').unwrap_or((entry, entry));
            let endings = pattern.split('|').nth(number)?;
            let ending = endings.split_whitespace().nth(case as usize)?;
            Some(match ending.split('/').next()? {
                "0" => nominative.to_owned(),
                "*" => special.to_owned(),
                ending => attach(language, stem, ending),
            })
        };
        let mut entries = entries.split_whitespace();
        if let Some(entry) = entries.find(|e| form(e, 0, Nominative).as_deref() == Some(noun)) {
            return form(entry, usize::from(plural), case);
        }
    }
    None
}

/// The name of a month in the genitive, in English its only form.
pub fn month_name(language: Language, month: u64) -> &'static str {
    let names = match language {
        Slovak => [
            "januára",
            "februára",
            "marca",
            "apríla",
            "mája",
            "júna",
            "júla",
            "augusta",
            "septembra",
            "októbra",
            "novembra",
            "decembra",
        ],
        Czech => [
            "ledna",
            "února",
            "března",
            "dubna",
            "května",
            "června",
            "července",
            "srpna",
            "září",
            "října",
            "listopadu",
            "prosince",
        ],
        English => EN_MONTHS,
    };
    names[(month as usize - 1) % 12]
}

/// The cases a preposition governs, the more likely one after a number first.
pub fn governed(language: Language, word: &str) -> &'static [Case] {
    match (language, word) {
        (English, _) => &[],
        (_, "do" | "od" | "z" | "bez" | "u" | "okolo") => &[Genitive],
        (Slovak, "zo" | "spod" | "počas" | "podľa" | "vedľa" | "blízko" | "uprostred") => {
            &[Genitive]
        }
        (Czech, "ze" | "kolem" | "během" | "podle" | "vedle" | "blízko" | "uprostřed") => {
            &[Genitive]
        }
        (_, "k" | "ku" | "proti") => &[Dative],
        (Slovak, "kvôli" | "vďaka") | (Czech, "ke" | "kvůli" | "díky") => &[Dative],
        (Slovak, "pre" | "cez") | (Czech, "pro" | "přes") => &[Accusative],
        (Slovak, "pri") | (Czech, "při") => &[Locative],
        (_, "s") | (Slovak, "so") | (Czech, "se") => &[Instrumental],
        (_, "v" | "na" | "o" | "po") | (Slovak, "vo") | (Czech, "ve") => &[Locative, Accusative],
        (_, "nad" | "pod" | "za") => &[Instrumental, Accusative],
        (Slovak, "pred" | "medzi") | (Czech, "před" | "mezi") => &[Instrumental, Accusative],
        _ => &[],
    }
}

/// Without a preposition that decides, the first of these that fits.
const LIKELY: [Case; 6] = [
    Nominative,
    Accusative,
    Genitive,
    Dative,
    Locative,
    Instrumental,
];

/// The reading that fits the preposition, else the likeliest one.
pub fn choose(readings: &[Reading], governed: &[Case]) -> Option<Reading> {
    let mut cases = governed.iter().chain(&LIKELY);
    cases
        .find_map(|case| readings.iter().find(|r| r.case == *case))
        .copied()
}

/// Gender and case of `n` before a listed noun.
pub fn agree(readings: &[Reading], n: u64, governed: &[Case]) -> Option<(Gender, Case)> {
    let fitting: Vec<Reading> = readings
        .iter()
        .filter(|r| r.plural == (n != 1))
        // From five on, "päť kníh" is the nominative and accusative.
        .filter(|r| n < 5 || !matches!(r.case, Nominative | Accusative))
        .copied()
        .collect();
    let reading = choose(&fitting, governed)?;
    let counted = n >= 5 && reading.case == Genitive && !governed.contains(&Genitive);
    let case = if counted { Nominative } else { reading.case };
    Some((reading.gender, case))
}

/// Words that end like a declined noun and are none.
const NOT_NOUNS: [&str; 16] = [
    "potom",
    "pritom",
    "predtým",
    "velmi",
    "všetkom",
    "všech",
    "přitom",
    "medzitým",
    "doma",
    "včera",
    "zajtra",
    "zítra",
    "sama",
    "treba",
    "třeba",
    "znova",
];

/// Gender and case of `n` before a word that is not listed, from its ending.
/// `alone`: no preposition stands before the number.
pub fn agree_by_ending(
    language: Language,
    n: u64,
    word: &str,
    alone: bool,
) -> Option<(Gender, Case)> {
    if word.chars().count() < 4 || NOT_NOUNS.contains(&word) {
        return None;
    }
    let one: &[(&str, Gender, Case)] = match language {
        Slovak => &[
            ("ého", Masculine, Genitive),
            ("eho", Masculine, Genitive),
            ("ej", Feminine, Genitive),
            ("ou", Feminine, Instrumental),
            ("ým", Masculine, Instrumental),
            ("á", Feminine, Nominative),
            ("a", Feminine, Nominative),
            ("ú", Feminine, Accusative),
            ("o", Neuter, Nominative),
            ("é", Neuter, Nominative),
            ("ie", Neuter, Nominative),
        ],
        _ => &[
            ("ého", Masculine, Genitive),
            ("ým", Masculine, Instrumental),
            ("á", Feminine, Nominative),
            ("a", Feminine, Nominative),
            ("ou", Feminine, Accusative),
            ("o", Neuter, Nominative),
            ("é", Neuter, Nominative),
            ("ý", Masculine, Nominative),
        ],
    };
    let more: &[(&str, Gender, Case)] = match language {
        Slovak => &[
            ("ovia", Person, Nominative),
            ("telia", Person, Nominative),
            ("mi", Masculine, Instrumental),
            ("och", Masculine, Locative),
            ("ách", Masculine, Locative),
            ("ach", Masculine, Locative),
            ("om", Masculine, Dative),
            ("ám", Masculine, Dative),
            ("iam", Masculine, Dative),
        ],
        _ => &[
            ("mi", Masculine, Instrumental),
            ("ech", Masculine, Locative),
            ("ách", Masculine, Locative),
            ("ích", Masculine, Locative),
            ("ům", Masculine, Dative),
            ("ám", Masculine, Dative),
        ],
    };
    // "2 perá", "2 auta": the plural of a neuter noun. A person ends in "-ia" in Slovak.
    let neuter = match language {
        Slovak => word.ends_with('á') || (alone && word.ends_with('a') && !word.ends_with("ia")),
        _ => alone && word.ends_with('a'),
    };
    if (2..=4).contains(&n) && neuter {
        return Some((Neuter, Nominative));
    }
    let endings = if n == 1 { one } else { more };
    let found = endings.iter().find(|(ending, ..)| word.ends_with(ending));
    found.map(|&(_, gender, case)| (gender, case))
}

/// Gender and case of an ordinal before a word that is not listed.
pub fn ordinal_by_ending(language: Language, word: &str, governed: &[Case]) -> (Gender, Case) {
    let is = |endings: &[&str]| endings.iter().any(|ending| word.ends_with(ending));
    let after = |case| governed.contains(&case);
    // Adjectives, whose endings are clear.
    let sk = language == Slovak;
    if is(&["ého"]) || (sk && is(&["eho"])) {
        return (Masculine, Genitive);
    }
    if is(&["ému"]) || (sk && is(&["emu"])) {
        return (Masculine, Dative);
    }
    if is(&["ou"]) {
        let case = if sk || after(Instrumental) {
            Instrumental
        } else {
            Accusative
        };
        return (Feminine, case);
    }
    if is(&["ým"]) {
        return (Masculine, Instrumental);
    }
    if sk && is(&["ej"]) {
        return (Feminine, Genitive);
    }
    if sk && is(&["ú"]) {
        return (Feminine, Accusative);
    }
    if !sk && is(&["é"]) && !governed.is_empty() {
        return (Feminine, Genitive);
    }
    // Nouns after a preposition.
    if after(Genitive) || after(Dative) {
        let case = governed[0];
        if is(&["u"]) || (case == Genitive && is(&["a"])) {
            return (Masculine, case);
        }
        if is(&["y", "e", "i", "ě"]) {
            return (Feminine, case);
        }
    }
    if after(Locative) && is(&["e", "i", "ě"]) && !is(&["ie"]) {
        return (Feminine, Locative);
    }
    if after(Locative) && !after(Accusative) && is(&["u"]) {
        return (Masculine, Locative);
    }
    if after(Instrumental) && is(&["om", "em"]) {
        return (Masculine, Instrumental);
    }
    if after(Accusative) && is(&["u"]) {
        return (Feminine, Accusative);
    }
    if is(&["a", "á"]) {
        (Feminine, Nominative)
    } else if is(&["o", "e", "é"]) || (!sk && is(&["í"])) {
        (Neuter, Nominative)
    } else {
        (Masculine, Nominative)
    }
}

/// Whether a word may be an adjective between a number and its noun.
pub fn like_adjective(word: &str) -> bool {
    const ENDINGS: [&str; 20] = [
        "ý", "á", "é", "í", "ej", "ú", "ou", "ých", "ým", "ými", "ého", "ému", "ie", "ia", "ich",
        "ych", "ymi", "ím", "ími", "ích",
    ];
    word.chars().count() > 3
        && (ENDINGS.iter().any(|ending| word.ends_with(ending))
            // Short endings behind a long syllable: "biele", "krásna".
            || word.ends_with(['a', 'e', 'y']))
}
