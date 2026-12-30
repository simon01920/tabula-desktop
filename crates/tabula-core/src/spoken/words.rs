// SPDX-License-Identifier: MIT OR Apache-2.0
//! Numbers as words: cardinals, ordinals, years and single digits.

use super::Language::{self, Czech, English, Slovak};
use super::nouns::{Case, Gender};
use Case::{Accusative, Dative, Genitive, Instrumental, Locative, Nominative};
use Gender::{Feminine, Masculine, Neuter, Person};

/// The greatest number that is read as one; above it the digits are read.
pub const LARGEST: u64 = 999_999_999_999;

const SK: [&str; 20] = [
    "nula",
    "jeden",
    "dva",
    "tri",
    "štyri",
    "päť",
    "šesť",
    "sedem",
    "osem",
    "deväť",
    "desať",
    "jedenásť",
    "dvanásť",
    "trinásť",
    "štrnásť",
    "pätnásť",
    "šestnásť",
    "sedemnásť",
    "osemnásť",
    "devätnásť",
];
const SK_TENS: [&str; 10] = [
    "",
    "",
    "dvadsať",
    "tridsať",
    "štyridsať",
    "päťdesiat",
    "šesťdesiat",
    "sedemdesiat",
    "osemdesiat",
    "deväťdesiat",
];
const CS: [&str; 20] = [
    "nula",
    "jedna",
    "dva",
    "tři",
    "čtyři",
    "pět",
    "šest",
    "sedm",
    "osm",
    "devět",
    "deset",
    "jedenáct",
    "dvanáct",
    "třináct",
    "čtrnáct",
    "patnáct",
    "šestnáct",
    "sedmnáct",
    "osmnáct",
    "devatenáct",
];
const CS_TENS: [&str; 10] = [
    "",
    "",
    "dvacet",
    "třicet",
    "čtyřicet",
    "padesát",
    "šedesát",
    "sedmdesát",
    "osmdesát",
    "devadesát",
];
const EN: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const EN_TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

fn join(parts: &[String]) -> String {
    let mut text = String::new();
    for part in parts.iter().filter(|part| !part.is_empty()) {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(part);
    }
    text
}

/// The form for counting, without a noun: "dva", "jeden" (Slovak), "jedna" (Czech).
pub fn counting(language: Language, n: u64) -> String {
    cardinal(language, n, counting_gender(language, n), Nominative)
}

pub fn counting_gender(language: Language, n: u64) -> Gender {
    match (language, n) {
        (Czech, 1) => Feminine,
        _ => Masculine,
    }
}

/// `n` is at most [`LARGEST`].
pub fn cardinal(language: Language, n: u64, gender: Gender, case: Case) -> String {
    if language == English {
        return english(n);
    }
    if (1..=4).contains(&n) {
        return small(language, n, gender, case).to_owned();
    }
    if (5..100).contains(&n) && !matches!(case, Nominative | Accusative) {
        return oblique(language, n, case);
    }
    if language == Czech && case == Dative && (1_000..1_000_000).contains(&n) && n % 1_000 == 0 {
        // Only ratios ask for this.
        return match n / 1_000 {
            1 => "tisíci".to_owned(),
            count => format!("{} tisícům", cardinal(Czech, count, Masculine, Dative)),
        };
    }
    let scale = |n: u64, forms: [&str; 3], gender: Gender| match n {
        0 => String::new(),
        n => {
            let form = forms[match n {
                1 => 0,
                2..=4 => 1,
                _ => 2,
            }];
            format!("{} {form}", cardinal(language, n, gender, Nominative))
        }
    };
    let (billions, millions) = (n / 1_000_000_000, n / 1_000_000 % 1_000);
    let (thousands, rest) = (n / 1_000 % 1_000, n % 1_000);
    let (billion, million) = match language {
        Slovak => (
            ["miliarda", "miliardy", "miliárd"],
            ["milión", "milióny", "miliónov"],
        ),
        _ => (
            ["miliarda", "miliardy", "miliard"],
            ["milion", "miliony", "milionů"],
        ),
    };
    let thousand = match (language, thousands) {
        (_, 0) => String::new(),
        (_, 1) => "tisíc".to_owned(),
        (Slovak, 2) => "dvetisíc".to_owned(),
        (Slovak, n) => format!("{}tisíc", hundreds(Slovak, n).replace(' ', "")),
        (_, n) => scale(n, ["", "tisíce", "tisíc"], Masculine),
    };
    join(&[
        scale(billions, billion, Feminine),
        scale(millions, million, Masculine),
        thousand,
        match (n, rest) {
            (0, _) => "nula".to_owned(),
            (_, 0) => String::new(),
            _ => hundreds(language, rest),
        },
    ])
}

/// 1 to 999 in the counting form.
fn hundreds(language: Language, n: u64) -> String {
    let (hundred, rest) = ((n / 100) as usize, (n % 100) as usize);
    let sk = language == Slovak;
    let hundred = match (hundred, sk) {
        (0, _) => String::new(),
        (1, _) => "sto".to_owned(),
        (2, true) => "dvesto".to_owned(),
        (n, true) => format!("{}sto", SK[n]),
        (2, false) => "dvě stě".to_owned(),
        (n @ (3 | 4), false) => format!("{} sta", CS[n]),
        (n, false) => format!("{} set", CS[n]),
    };
    let rest = match (rest, sk) {
        (0, _) => String::new(),
        (n @ 1..20, true) => SK[n].to_owned(),
        (n @ 1..20, false) => CS[n].to_owned(),
        (n, true) if n % 10 == 0 => SK_TENS[n / 10].to_owned(),
        (n, true) => format!("{}{}", SK_TENS[n / 10], SK[n % 10]),
        (n, false) if n % 10 == 0 => CS_TENS[n / 10].to_owned(),
        (n, false) => format!("{} {}", CS_TENS[n / 10], CS[n % 10]),
    };
    join(&[hundred, rest])
}

fn small(language: Language, n: u64, gender: Gender, case: Case) -> &'static str {
    let sk = language == Slovak;
    // The accusative of persons is that of the genitive.
    let case = match (case, gender) {
        (Accusative, Person) if n == 1 || sk => Genitive,
        (Accusative, Feminine) if n == 1 => return "jednu",
        (Accusative, _) => Nominative,
        (case, _) => case,
    };
    match (n, gender, case) {
        (1, Feminine, Nominative) => "jedna",
        (1, Feminine, Instrumental) => "jednou",
        (1, Feminine, _) if sk => "jednej",
        (1, Feminine, _) => "jedné",
        (1, Neuter, Nominative) => "jedno",
        (1, _, Nominative) => "jeden",
        (1, _, Genitive) if sk => "jedného",
        (1, _, Genitive) => "jednoho",
        (1, _, Dative) if sk => "jednému",
        (1, _, Dative) => "jednomu",
        (1, _, Locative) => "jednom",
        (1, ..) if sk => "jedným",
        (1, ..) => "jedním",
        (2, Person, Nominative) if sk => "dvaja",
        (3, Person, Nominative) if sk => "traja",
        (4, Person, Nominative) if sk => "štyria",
        (2, Feminine | Neuter, Nominative) if sk => "dve",
        (2, Feminine | Neuter, Nominative) => "dvě",
        (n, _, Nominative) if sk => SK[n as usize],
        (n, _, Nominative) => CS[n as usize],
        (2, _, Genitive | Locative) if sk => "dvoch",
        (2, _, Dative) if sk => "dvom",
        (2, ..) if sk => "dvoma",
        (3, _, Genitive | Locative) if sk => "troch",
        (3, _, Dative) if sk => "trom",
        (3, ..) if sk => "troma",
        (_, _, Genitive | Locative) if sk => "štyroch",
        (_, _, Dative) if sk => "štyrom",
        _ if sk => "štyrmi",
        (2, _, Genitive | Locative) => "dvou",
        (2, ..) => "dvěma",
        (3, _, Genitive) => "tří",
        (3, _, Dative) => "třem",
        (3, _, Locative) => "třech",
        (3, ..) => "třemi",
        (_, _, Genitive) => "čtyř",
        (_, _, Dative) => "čtyřem",
        (_, _, Locative) => "čtyřech",
        _ => "čtyřmi",
    }
}

/// 5 to 99 in a case other than nominative and accusative.
fn oblique(language: Language, n: u64, case: Case) -> String {
    let (tens, unit) = (n / 10, n % 10);
    if language == Slovak {
        if n > 20 && unit != 0 {
            return hundreds(Slovak, n);
        }
        // The stem is that of the ordinal: piaty, piatich.
        let stem = sk_ordinal_stem(n).0;
        return match case {
            Dative => format!("{stem}im"),
            Instrumental => format!("{stem}imi"),
            _ => format!("{stem}ich"),
        };
    }
    match (n, tens, unit) {
        (9, ..) => "devíti".to_owned(),
        (..20, ..) => format!("{}i", CS[n as usize]),
        (_, tens, 0) => format!("{}i", CS_TENS[tens as usize]),
        (_, _, 1) => hundreds(Czech, n),
        (_, tens, unit) => format!(
            "{}i {}",
            CS_TENS[tens as usize],
            cardinal(Czech, unit, Masculine, case)
        ),
    }
}

fn english(n: u64) -> String {
    let below_hundred = |n: usize| match n {
        ..20 => EN[n].to_owned(),
        n if n % 10 == 0 => EN_TENS[n / 10].to_owned(),
        n => format!("{}-{}", EN_TENS[n / 10], EN[n % 10]),
    };
    let group = |n: usize| match (n / 100, n % 100) {
        (0, rest) => below_hundred(rest),
        (hundred, 0) => format!("{} hundred", EN[hundred]),
        (hundred, rest) => format!("{} hundred and {}", EN[hundred], below_hundred(rest)),
    };
    if n == 0 {
        return EN[0].to_owned();
    }
    let mut parts = Vec::new();
    for (size, name) in [
        (1_000_000_000, "billion"),
        (1_000_000, "million"),
        (1_000, "thousand"),
    ] {
        let count = (n / size % 1_000) as usize;
        if count > 0 {
            parts.push(format!("{} {name}", group(count)));
        }
    }
    let rest = (n % 1_000) as usize;
    if rest > 0 {
        let and = if n > 1_000 && rest < 100 { "and " } else { "" };
        parts.push(format!("{and}{}", group(rest)));
    }
    join(&parts)
}

/// A year from 1000 to 2100, or any other number as it is counted.
pub fn year(language: Language, n: u64) -> String {
    let (century, rest) = (n / 100, n % 100);
    match (language, century, rest) {
        (Czech, 11..=19, 0) => format!("{} set", CS[century as usize]),
        (Czech, 11..=19, _) => format!("{} set {}", CS[century as usize], counting(Czech, rest)),
        (English, 11..=19 | 21, 0) => format!("{} hundred", english(century)),
        (English, 11..=19, 1..=9) => format!("{} oh {}", english(century), english(rest)),
        (English, 10..=20, 10..) => format!("{} {}", english(century), english(rest)),
        _ => counting(language, n),
    }
}

/// The digits one after the other; other characters are left out.
pub fn digits(language: Language, digits: &str) -> String {
    let names = match language {
        Slovak => &SK,
        Czech => &CS,
        English => &EN,
    };
    let mut text = String::new();
    for digit in digits.chars().filter_map(|c| c.to_digit(10)) {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(names[digit as usize]);
    }
    text
}

/// How an ordinal is declined.
#[derive(Clone, Copy)]
enum Pattern {
    /// prvý, druhý
    Long,
    /// piaty: a short ending behind a long syllable
    Short,
    /// tretí, první
    Soft,
}

fn sk_ordinal_stem(n: u64) -> (&'static str, Pattern) {
    use Pattern::{Long, Short, Soft};
    match n {
        0 => ("nult", Long),
        1 => ("prv", Long),
        2 => ("druh", Long),
        3 => ("tret", Soft),
        4 => ("štvrt", Long),
        5 => ("piat", Short),
        6 => ("šiest", Short),
        7 => ("siedm", Short),
        8 => ("ôsm", Short),
        9 => ("deviat", Short),
        10 => ("desiat", Short),
        11 => ("jedenást", Short),
        12 => ("dvanást", Short),
        13 => ("trinást", Short),
        14 => ("štrnást", Short),
        15 => ("pätnást", Short),
        16 => ("šestnást", Short),
        17 => ("sedemnást", Short),
        18 => ("osemnást", Short),
        19 => ("devätnást", Short),
        20 => ("dvadsiat", Short),
        30 => ("tridsiat", Short),
        40 => ("štyridsiat", Short),
        50 => ("päťdesiat", Short),
        60 => ("šesťdesiat", Short),
        70 => ("sedemdesiat", Short),
        80 => ("osemdesiat", Short),
        90 => ("deväťdesiat", Short),
        _ => ("st", Long),
    }
}

fn cs_ordinal_stem(n: u64) -> (&'static str, Pattern) {
    use Pattern::{Long, Soft};
    let stem = match n {
        0 => "nult",
        1 => return ("prvn", Soft),
        2 => "druh",
        3 => return ("třet", Soft),
        4 => "čtvrt",
        5 => "pát",
        6 => "šest",
        7 => "sedm",
        8 => "osm",
        9 => "devát",
        10 => "desát",
        11 => "jedenáct",
        12 => "dvanáct",
        13 => "třináct",
        14 => "čtrnáct",
        15 => "patnáct",
        16 => "šestnáct",
        17 => "sedmnáct",
        18 => "osmnáct",
        19 => "devatenáct",
        20 => "dvacát",
        30 => "třicát",
        40 => "čtyřicát",
        50 => "padesát",
        60 => "šedesát",
        70 => "sedmdesát",
        80 => "osmdesát",
        90 => "devadesát",
        _ => "st",
    };
    (stem, Long)
}

/// The stem of an adjective with its ending: "prv" gives "prvého".
fn decline(language: Language, stem: &str, pattern: Pattern, form: Form) -> String {
    let Form {
        gender,
        case,
        plural,
    } = form;
    let case = match (case, gender) {
        (Accusative, Person) if !plural => Genitive,
        (Accusative, Masculine | Neuter) => Nominative,
        (Accusative, _) if plural => Nominative,
        (case, _) => case,
    };
    let of = |endings: [&'static str; 6]| endings[case as usize];
    let ending = match (language, pattern, gender, plural) {
        (Slovak, Pattern::Long, _, true) => of(["é", "ých", "ým", "é", "ých", "ými"]),
        (Slovak, Pattern::Short, _, true) => of(["e", "ych", "ym", "e", "ych", "ymi"]),
        (Slovak, Pattern::Soft, _, true) => of(["ie", "ích", "ím", "ie", "ích", "ími"]),
        (Slovak, Pattern::Long, Feminine, _) => of(["á", "ej", "ej", "ú", "ej", "ou"]),
        (Slovak, Pattern::Short, Feminine, _) => of(["a", "ej", "ej", "u", "ej", "ou"]),
        (Slovak, Pattern::Soft, Feminine, _) => {
            if case == Instrumental {
                return "treťou".to_owned();
            }
            of(["ia", "ej", "ej", "iu", "ej", ""])
        }
        (Slovak, Pattern::Soft, _, _) => match (case, gender) {
            (Locative, _) => return "treťom".to_owned(),
            (Nominative, Neuter) => "ie",
            _ => of(["í", "ieho", "iemu", "í", "", "ím"]),
        },
        (Slovak, Pattern::Long, Neuter, _) if case == Nominative => "é",
        (Slovak, Pattern::Short, Neuter, _) if case == Nominative => "e",
        (Slovak, Pattern::Long, ..) => of(["ý", "ého", "ému", "ý", "om", "ým"]),
        (Slovak, Pattern::Short, ..) => of(["y", "eho", "emu", "y", "om", "ym"]),
        (_, Pattern::Soft, _, true) => of(["í", "ích", "ím", "í", "ích", "ími"]),
        (_, Pattern::Soft, Feminine, _) => "í",
        (_, Pattern::Soft, ..) => of(["í", "ího", "ímu", "í", "ím", "ím"]),
        (_, _, Neuter, true) if case == Nominative => "á",
        (_, _, _, true) => of(["é", "ých", "ým", "é", "ých", "ými"]),
        (_, _, Feminine, _) => of(["á", "é", "é", "ou", "é", "ou"]),
        (_, _, Neuter, _) if case == Nominative => "é",
        _ => of(["ý", "ého", "ému", "ý", "ém", "ým"]),
    };
    format!("{stem}{ending}")
}

/// The form of an adjective or ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Form {
    pub gender: Gender,
    pub case: Case,
    pub plural: bool,
}

impl Form {
    pub fn new(gender: Gender, case: Case) -> Self {
        Form {
            gender,
            case,
            plural: false,
        }
    }
}

/// Slovak and Czech: 0 to 100 declined, above that the cardinal. English: any number.
pub fn ordinal(language: Language, n: u64, form: Form) -> String {
    if language == English {
        return english_ordinal(n);
    }
    if n > 100 {
        return counting(language, n);
    }
    let part = |n| {
        let (stem, pattern) = match language {
            Slovak => sk_ordinal_stem(n),
            _ => cs_ordinal_stem(n),
        };
        decline(language, stem, pattern, form)
    };
    if n > 20 && !n.is_multiple_of(10) {
        format!("{} {}", part(n - n % 10), part(n % 10))
    } else {
        part(n)
    }
}

fn english_ordinal(n: u64) -> String {
    let text = english(n);
    let cut = text.rfind([' ', '-']).map_or(0, |i| i + 1);
    let last = match &text[cut..] {
        "one" => "first".to_owned(),
        "two" => "second".to_owned(),
        "three" => "third".to_owned(),
        "five" => "fifth".to_owned(),
        "eight" => "eighth".to_owned(),
        "nine" => "ninth".to_owned(),
        "twelve" => "twelfth".to_owned(),
        last => match last.strip_suffix('y') {
            Some(tens) => format!("{tens}ieth"),
            None => format!("{last}th"),
        },
    };
    format!("{}{last}", &text[..cut])
}

/// "desaťpercentný", "desetiprocentní" for a whole number.
pub fn percent_adjective(language: Language, n: u64, form: Form) -> String {
    let count = match (language, n) {
        (_, 1) => "jedno".to_owned(),
        (Slovak, 2) => "dvoj".to_owned(),
        (Slovak, 3) => "troj".to_owned(),
        (Slovak, 4) => "štvor".to_owned(),
        (Czech, 2..100) => cardinal(Czech, n, Masculine, Genitive).replace(' ', ""),
        _ => counting(language, n).replace(' ', ""),
    };
    match language {
        Slovak => decline(Slovak, &format!("{count}percentn"), Pattern::Long, form),
        _ => decline(language, &format!("{count}procentn"), Pattern::Soft, form),
    }
}

/// "dvakrát", "päťkrát", "two times"
pub fn times(language: Language, n: u64, word: &str) -> String {
    match (language, n) {
        (English, 1) => "one time".to_owned(),
        (English, _) => format!("{} times", english(n)),
        (_, 1) => format!("jeden{word}"),
        _ => format!("{}{word}", counting(language, n).replace(' ', "")),
    }
}

/// The value of a Roman number in its one correct spelling, up to 3999.
pub fn roman(text: &str) -> Option<u64> {
    const PARTS: [(u64, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    if text.is_empty() || text.len() > 15 {
        return None;
    }
    let (mut rest, mut value) = (text, 0);
    for (size, letters) in PARTS {
        let most = if letters.len() == 1 && !matches!(letters, "D" | "L" | "V") {
            3
        } else {
            1
        };
        for _ in 0..most {
            let Some(tail) = rest.strip_prefix(letters) else {
                break;
            };
            (rest, value) = (tail, value + size);
        }
    }
    rest.is_empty().then_some(value)
}

/// The name of a letter; `None`: the voice reads the letter itself.
pub fn letter(language: Language, letter: char) -> Option<&'static str> {
    if language == English {
        return None;
    }
    Some(match letter.to_ascii_lowercase() {
        'a' => "á",
        'b' => "bé",
        'c' => "cé",
        'd' => "dé",
        'e' => "é",
        'f' => "ef",
        'g' => "gé",
        'h' => "há",
        'i' => "í",
        'j' => "jé",
        'k' => "ká",
        'l' => "el",
        'm' => "em",
        'n' => "en",
        'o' => "ó",
        'p' => "pé",
        'q' => "kvé",
        'r' => "er",
        's' => "es",
        't' => "té",
        'u' => "ú",
        'v' => "vé",
        'w' => "dvojité vé",
        'x' => "iks",
        'y' => "ypsilon",
        'z' => "zet",
        _ => return None,
    })
}
