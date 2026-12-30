// SPDX-License-Identifier: MIT OR Apache-2.0
//! The classes of READ_ALOUD §9.5. Each rule looks at one place and proposes a match;
//! the longest one wins, and of two equally long ones the first in [`best`].

use std::cmp::Ordering;

use super::Language::{self, Czech, English, Slovak};
use super::abbreviations;
use super::nouns::{self, Case, Gender, Reading};
use super::text::{Kind, Text};
use super::units::{self, Amount, Unit};
use super::words::{self, Form};
use Case::{Accusative, Genitive, Instrumental, Nominative};
use Gender::{Feminine, Masculine, Neuter, Person};

/// Something to speak in place of the tokens up to `end`.
#[derive(Debug)]
pub struct Hit {
    pub end: usize,
    pub say: String,
    /// The last token is a full stop that may also end the sentence.
    pub stop: bool,
}

impl Hit {
    fn new(end: usize, say: String) -> Self {
        Hit {
            end,
            say,
            stop: false,
        }
    }
}

type Rule = fn(&Text, usize) -> Option<Hit>;

/// The match at token `i`, if any rule has one.
pub fn best(text: &Text, i: usize) -> Option<Hit> {
    // Within a kind the order decides between matches of equal length.
    const WORD: &[Rule] = &[
        link,
        account,
        abbreviations::hit,
        school_class,
        english_date,
        ruler,
        ordinal,
        roman_part,
        code,
        times_letter,
        power,
        letter,
    ];
    const DIGITS: &[Rule] = &[
        link,
        how_often,
        school_class,
        date,
        english_date,
        hours,
        time,
        ratio,
        section,
        digit_string,
        range,
        fraction,
        english_suffix,
        measure,
        ordinal,
        cardinal,
        code,
    ];
    const SIGN: &[Rule] = &[
        placeholder,
        abbreviations::paragraph,
        digit_string,
        money,
        negative,
        operator,
        power,
        fraction_sign,
        number_sign,
        silent,
    ];
    let rules = match text.kind(i)? {
        Kind::Word => WORD,
        Kind::Digits => DIGITS,
        Kind::Sign(_) => SIGN,
        Kind::Space => return None,
    };
    let mut best: Option<Hit> = None;
    for hit in rules.iter().filter_map(|rule| rule(text, i)) {
        if best.as_ref().is_none_or(|best| hit.end > best.end) {
            best = Some(hit);
        }
    }
    best
}

pub fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn pick<T>(language: Language, of: [T; 3]) -> T {
    let [slovak, czech, english] = of;
    match language {
        Slovak => slovak,
        Czech => czech,
        English => english,
    }
}

// Numbers as they are written

struct Number<'t> {
    end: usize,
    /// All digits before the decimal sign.
    digits: String,
    /// `None` above the greatest number that is read as one.
    value: Option<u64>,
    decimals: Option<&'t str>,
    grouped: bool,
}

/// The number at `i`, with thousands groups and decimals.
fn number<'t>(text: &Text<'t>, i: usize) -> Option<Number<'t>> {
    let english = text.language == English;
    let mut digits = text.digits(i)?.to_owned();
    let mut end = i + 1;
    let mut grouped = false;
    if digits.len() <= 3 && !digits.starts_with('0') {
        while (if english {
            text.is(end, ',')
        } else {
            text.is_gap(end)
        }) && text.digits(end + 1).is_some_and(|group| group.len() == 3)
        {
            digits.push_str(text.at(end + 1));
            (end, grouped) = (end + 2, true);
        }
    }
    let point = if english { '.' } else { ',' };
    // "1,2,3" is a list and "3.2.1" a section number.
    let listed = i >= 2 && text.is(i - 1, point) && text.digits(i - 2).is_some();
    let mut decimals = None;
    if !listed
        && text.is(end, point)
        && let Some(part) = text.digits(end + 1)
        && !(text.is(end + 2, point) && text.digits(end + 3).is_some())
    {
        (decimals, end) = (Some(part), end + 2);
    }
    let value = digits.parse().ok().filter(|value| *value <= words::LARGEST);
    Some(Number {
        end,
        digits,
        value,
        decimals,
        grouped,
    })
}

impl Number<'_> {
    /// The value, unless the digits are to be read one by one.
    fn plain(&self) -> Option<u64> {
        let zero = self.digits.len() > 1 && self.digits.starts_with('0');
        let long = self.digits.len() >= 7 && !self.grouped && !self.digits.ends_with("000");
        self.value.filter(|_| !zero && !long)
    }

    fn whole(&self) -> Option<u64> {
        self.plain().filter(|_| self.decimals.is_none())
    }

    fn amount(&self) -> Amount {
        match (self.decimals, self.plain()) {
            (Some(_), _) => Amount::Decimal,
            (None, value) => Amount::Whole(value.unwrap_or(LAST_FORM)),
        }
    }

    /// Four digits from 1000 to 2100.
    fn year(&self) -> Option<u64> {
        let year = self
            .whole()
            .filter(|_| !self.grouped && self.digits.len() == 4);
        year.filter(|year| (1000..=2100).contains(year))
    }

    fn compare(&self, other: &Number) -> Ordering {
        let decimals = |n: &Number| n.decimals.unwrap_or("").trim_end_matches('0').to_owned();
        let whole = self.value.cmp(&other.value);
        whole.then_with(|| decimals(self).cmp(&decimals(other)))
    }

    fn say(&self, language: Language, gender: Gender, case: Case) -> String {
        let Some(decimals) = self.decimals else {
            return match self.plain() {
                Some(value) => words::cardinal(language, value, gender, case),
                None => words::digits(language, &self.digits),
            };
        };
        let value = self.plain();
        if language == English {
            return format!(
                "{} point {}",
                self.whole_part(language),
                words::digits(language, decimals)
            );
        }
        let (whole, sign) = match value {
            Some(0) => ("nula".to_owned(), pick(language, ["celých", "celá", ""])),
            Some(1) => ("jedna".to_owned(), "celá"),
            Some(n @ 2..=4) => (words::cardinal(language, n, Feminine, Nominative), "celé"),
            _ => (self.whole_part(language), "celých"),
        };
        let part = match (decimals.len(), decimals.parse::<u64>()) {
            (places @ 1..=3, Ok(n)) => {
                let name = pick(
                    language,
                    [
                        ["desatin", "stotin", "tisícin"],
                        ["desetin", "setin", "tisícin"],
                        [""; 3],
                    ],
                )[places - 1];
                let count = words::cardinal(language, n, Feminine, Nominative);
                match n {
                    1 => format!("{count} {name}a"),
                    2..=4 => format!("{count} {name}y"),
                    _ if language == Slovak => format!("{count} {}ín", &name[..name.len() - 2]),
                    _ => format!("{count} {name}"),
                }
            }
            _ => words::digits(language, decimals),
        };
        format!("{whole} {sign} {part}")
    }

    fn whole_part(&self, language: Language) -> String {
        match self.plain() {
            Some(value) => words::counting(language, value),
            None => words::digits(language, &self.digits),
        }
    }

    fn count(&self, language: Language) -> String {
        let gender = words::counting_gender(language, self.plain().unwrap_or(0));
        self.say(language, gender, Nominative)
    }
}

/// A count that takes the form of "five and more".
const LAST_FORM: u64 = 5;

/// One group of digits: a cardinal, or digit by digit after a leading zero.
fn say_group(language: Language, digits: &str) -> String {
    match digits.parse() {
        Ok(value) if digits.len() < 7 && (digits.len() == 1 || !digits.starts_with('0')) => {
            words::counting(language, value)
        }
        _ => words::digits(language, digits),
    }
}

// What stands around a number

/// Words after which a number names a part of a text: "strana 2", "kapitola 3.2".
fn is_structure(language: Language, word: &str) -> bool {
    let stems: &[&str] = match language {
        Slovak => &[
            "kapitol", "cvičen", "úloh", "bod", "čast", "časť", "verzi", "obráz", "tabuľ", "stran",
            "strán", "príklad", "lekci", "otáz", "paragraf", "odsek", "odstav", "vzor", "učebň",
        ],
        Czech => &[
            "kapitol",
            "cvičen",
            "úloh",
            "úloz",
            "bod",
            "část",
            "verz",
            "obráz",
            "tabul",
            "stran",
            "příklad",
            "lekc",
            "otáz",
            "paragraf",
            "odstav",
            "vzor",
            "učebn",
            "díl",
        ],
        English => &[
            "chapter", "exercise", "task", "point", "part", "version", "figure", "table", "page",
            "section", "question", "room", "unit", "lesson", "number", "volume", "act",
        ],
    };
    // At most the ending "-iach" behind the stem.
    stems.iter().any(|stem| {
        word.strip_prefix(stem)
            .is_some_and(|ending| ending.chars().count() <= 4)
    })
}

/// Whether the number at `i` follows a structure word or its abbreviation.
fn after_structure(text: &Text, i: usize) -> bool {
    let abbreviations: &[&str] = match text.language {
        Slovak | Czech => &["kap", "cv", "obr", "tab", "č", "s", "str", "ods", "odst"],
        English => &["ch", "fig", "p", "pp", "no", "ex"],
    };
    if i > 0 && text.is(text.skip_back(i), '§') {
        return true;
    }
    match text.previous_word(i) {
        Some((word, true)) => abbreviations.contains(&text.lower(word).as_str()),
        Some((word, false)) => is_structure(text.language, &text.lower(word)),
        None => false,
    }
}

impl Text<'_> {
    /// The token before `i`, or before the one space there.
    pub fn skip_back(&self, i: usize) -> usize {
        match i {
            0 => 0,
            1 => 0,
            _ if self.is_gap(i - 1) => i - 2,
            _ => i - 1,
        }
    }

    /// Up to three words from `i` on with one space between them, in small letters.
    fn next_words(&self, i: usize) -> Vec<String> {
        let mut words = Vec::new();
        let mut i = i;
        while words.len() < 3 && self.is_gap(i) && self.word(i + 1).is_some() {
            words.push(self.lower(i + 1));
            i += 2;
        }
        words
    }
}

/// The first listed noun, with up to two adjectives before it.
fn noun_in(language: Language, words: &[String]) -> Option<&'static [Reading]> {
    for word in words {
        let readings = nouns::readings(language, word);
        if readings.iter().any(|r| !r.ruler) {
            return Some(readings);
        }
        if !nouns::like_adjective(word) {
            return None;
        }
    }
    None
}

/// The cases the preposition before `i` asks for. Czech "se" is also the reflexive pronoun:
/// it counts as a preposition only before persons.
fn governed_at(text: &Text, i: usize, noun: Option<&[Reading]>) -> &'static [Case] {
    let word = text.previous_lower(i);
    if word == "se" && !noun.is_some_and(|noun| noun.iter().any(|r| r.gender == Person)) {
        return &[];
    }
    nouns::governed(text.language, &word)
}

/// Gender and case of the number `n` that starts at `i` and ends before `end`.
fn agreement(text: &Text, i: usize, end: usize, n: u64) -> (Gender, Case) {
    let language = text.language;
    let counting = (words::counting_gender(language, n), Nominative);
    if language == English || after_structure(text, i) {
        return counting;
    }
    // "√9": the root of; "≤ 3": equal to.
    let gender = if n == 1 { Feminine } else { Masculine };
    match text.visible_before(i) {
        Some(Kind::Sign('√')) => return (gender, Genitive),
        Some(Kind::Sign('≤' | '≥')) => return (gender, Case::Dative),
        _ => {}
    }
    let words = text.next_words(end);
    let noun = noun_in(language, &words);
    let governed = governed_at(text, i, noun);
    if let Some(form) = noun.and_then(|noun| nouns::agree(noun, n, governed)) {
        return form;
    }
    let ending = words.first();
    if let Some(form) =
        ending.and_then(|word| nouns::agree_by_ending(language, n, word, governed.is_empty()))
    {
        return form;
    }
    match governed {
        [case] => (counting.0, *case),
        _ => counting,
    }
}

/// The form of an ordinal or adjective that starts at `i` and whose noun follows `end`.
fn adjective_form(text: &Text, i: usize, end: usize) -> Form {
    let language = text.language;
    let words = text.next_words(end);
    let noun = noun_in(language, &words);
    let mut governed = governed_at(text, i, noun);
    if governed.is_empty() && GENITIVE_BEFORE.contains(&text.previous_lower(i).as_str()) {
        governed = &[Genitive];
    }
    let Some(noun) = noun else {
        // A conjunction or preposition says nothing about the noun.
        let word = words.first().filter(|word| word.chars().count() > 2);
        let word = word.map_or("", String::as_str);
        let (gender, case) = nouns::ordinal_by_ending(language, word, governed);
        return Form::new(gender, case);
    };
    let singular: Vec<Reading> = noun.iter().filter(|r| !r.plural).copied().collect();
    // "1. září": a date stands in the genitive unless a preposition says more.
    let date = governed.is_empty() && singular.iter().any(|r| r.month == 9 && r.gender == Neuter);
    let governed = if date { &[Genitive] } else { governed };
    let reading = nouns::choose(&singular, governed).or_else(|| nouns::choose(noun, governed));
    reading.map_or(Form::new(Masculine, Nominative), |r| Form {
        gender: r.gender,
        case: r.case,
        plural: r.plural,
    })
}

/// Words after which "století" stands in the genitive although it does not show it.
const GENITIVE_BEFORE: [&str; 18] = [
    "konec",
    "konci",
    "konce",
    "koncom",
    "koncem",
    "začátek",
    "začátku",
    "počátek",
    "počátku",
    "začiatok",
    "začiatku",
    "polovina",
    "polovině",
    "poloviny",
    "letech",
    "rokoch",
    "léta",
    "let",
];

fn dash_word(language: Language) -> &'static str {
    pick(language, [" až ", " až ", " to "])
}

fn minus(language: Language) -> &'static str {
    pick(language, ["mínus", "minus", "minus"])
}

// Plain numbers

fn cardinal(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let number = number(text, i)?;
    if let Some(year) = number.year()
        && is_year(text, i, number.end)
    {
        return Some(Hit::new(number.end, words::year(language, year)));
    }
    let (gender, case) = match number.whole() {
        Some(n) => agreement(text, i, number.end, n),
        None => (Masculine, Nominative),
    };
    Some(Hit::new(number.end, number.say(language, gender, case)))
}

/// For four digits that could be a year: whether a counted thing speaks against it.
fn is_year(text: &Text, i: usize, end: usize) -> bool {
    let before = text.previous_lower(i);
    let year_word = match text.language {
        Slovak => ["rok", "roku", "roka", "roky", "rokom", "rokoch", "rokov"].as_slice(),
        Czech => [
            "rok", "roku", "roce", "roky", "rokem", "letech", "léta", "let",
        ]
        .as_slice(),
        English => ["year", "in", "since", "by"].as_slice(),
    };
    let month = nouns::readings(text.language, &before)
        .iter()
        .any(|r| r.month > 0);
    if year_word.contains(&before.as_str()) || month || (i > 0 && text.is(i - 1, '(')) {
        return true;
    }
    let noun = noun_in(text.language, &text.next_words(end));
    !noun.is_some_and(|noun| noun.iter().any(|r| r.month == 0))
}

/// A number with its unit, percent sign or currency.
fn measure(text: &Text, i: usize) -> Option<Hit> {
    let number = number(text, i)?;
    let unit = units::unit_after(text, number.end)?;
    if let Some(hit) = percent_adjective(text, i, &number, &unit) {
        return Some(hit);
    }
    Some(Hit {
        end: unit.end,
        say: say_measure(text.language, &number, &unit),
        stop: unit.stop,
    })
}

fn say_measure(language: Language, number: &Number, unit: &Unit) -> String {
    // "4,50 €": euros and cents.
    if let (Some(decimals), Some(change), Some(n)) =
        (number.decimals, unit.small_change(), number.plain())
        && let (2, Ok(cents)) = (decimals.len(), decimals.parse::<u64>())
    {
        let count = |n, unit: &Unit| words::cardinal(language, n, unit.gender(), Nominative);
        if n == 0 && cents > 0 {
            return format!(
                "{} {}",
                count(cents, &change),
                change.say(language, Amount::Whole(cents))
            );
        }
        let mut say = format!(
            "{} {}",
            count(n, unit),
            unit.say(language, Amount::Whole(n))
        );
        if cents > 0 {
            say = format!("{say} {}", count(cents, &change));
            // "four pounds fifty"
            if language != English {
                say = format!("{say} {}", change.say(language, Amount::Whole(cents)));
            }
        }
        return say;
    }
    let count = number.say(language, unit.gender(), Nominative);
    format!("{count} {}", unit.say(language, number.amount()))
}

/// "10% roztok": without a space and before a noun that takes such an adjective.
fn percent_adjective(text: &Text, i: usize, number: &Number, unit: &Unit) -> Option<Hit> {
    const STEMS: [&str; 10] = [
        "roztok", "kyselin", "zľav", "slev", "podiel", "podíl", "úrok", "zisk", "nárast", "pokles",
    ];
    if text.language == English || !unit.is_percent() || unit.end != number.end + 1 {
        return None;
    }
    let n = number.whole()?;
    let words = text.next_words(unit.end);
    let noun = words
        .iter()
        .position(|word| STEMS.iter().any(|stem| word.starts_with(stem)))?;
    if !words[..noun].iter().all(|word| nouns::like_adjective(word)) {
        return None;
    }
    let form = adjective_form(text, i, unit.end);
    Some(Hit::new(
        unit.end,
        words::percent_adjective(text.language, n, form),
    ))
}

/// "€5", "£4.50"
fn money(text: &Text, i: usize) -> Option<Hit> {
    let mut unit = units::currency_at(text, i)?;
    let number = number(text, text.skip_gap(unit.end))?;
    // "£3/kg"
    unit.end = number.end;
    let unit = units::over(text, unit);
    Some(Hit::new(
        unit.end,
        say_measure(text.language, &number, &unit),
    ))
}

// Ranges, scores, ratios, fractions

fn is_maths(kind: Option<Kind>) -> bool {
    matches!(
        kind,
        Some(Kind::Sign(
            '=' | '+' | '×' | '·' | '÷' | '/' | '<' | '>' | '≤' | '≥' | '≈' | '±' | '√'
        ))
    )
}

/// Tokens that one formula may have on each side of a sign.
const MOST_OF_FORMULA: usize = 32;

/// Whether token `j` can belong to a formula.
fn in_expression(text: &Text, j: usize) -> bool {
    match text.kind(j) {
        Some(Kind::Digits) => true,
        Some(Kind::Space) => text.is_gap(j),
        Some(Kind::Sign('.' | ',')) => {
            j > 0 && text.digits(j - 1).is_some() && text.digits(j + 1).is_some()
        }
        Some(Kind::Sign(':')) => j > 0 && text.is_gap(j - 1) == text.is_gap(j + 1),
        Some(Kind::Sign('(' | ')' | '[' | ']' | '|' | '%' | '°' | '⁻')) => true,
        Some(Kind::Sign(sign)) => {
            sign.is_numeric() || text.is_dash(j) || is_maths(Some(Kind::Sign(sign)))
        }
        Some(Kind::Word) => {
            // A letter alone between spaces is a word: "5 a 6".
            let sign = |kind: Option<Kind>| matches!(kind, Some(Kind::Sign(sign)) if !matches!(sign, '.' | ',' | ';' | '!' | '?'));
            let letter = text.single_letter(j).is_some()
                && (matches!(text.before(j), Some(Kind::Digits))
                    || sign(text.visible_before(j))
                    || sign(text.visible_after(j + 1)));
            letter || is_unit(text, j) || is_times(text, j)
        }
        None => false,
    }
}

/// Whether the letter x at `i` stands for "times": `2 x 3`, `10 cm x 15 cm`.
fn is_times(text: &Text, i: usize) -> bool {
    if i == 0 || !matches!(text.at(i), "x" | "X") || text.is_gap(i - 1) != text.is_gap(i + 1) {
        return false;
    }
    let left = text.skip_back(i);
    // "0x1F" is a code.
    let number = text
        .digits(left)
        .is_some_and(|digits| digits != "0" || left < i - 1);
    (number || is_unit(text, left)) && text.digits(text.skip_gap(i + 1)).is_some()
}

fn times_letter(text: &Text, i: usize) -> Option<Hit> {
    let word = operator_word(text.language, '×')?;
    is_times(text, i).then(|| Hit::new(i + 1, word.to_owned()))
}

/// A unit behind its number.
fn is_unit(text: &Text, j: usize) -> bool {
    match text.kind(j) {
        Some(Kind::Sign('%' | '°')) => true,
        Some(Kind::Word) => {
            j > 0 && units::is_symbol(text.at(j)) && text.digits(text.skip_back(j)).is_some()
        }
        _ => false,
    }
}

/// The tokens of the formula around the sign at `i`.
fn expression(text: &Text, i: usize) -> std::ops::Range<usize> {
    let (mut start, mut end) = (i, i + 1);
    while start > 0 && i - start < MOST_OF_FORMULA && in_expression(text, start - 1) {
        start -= 1;
    }
    while end - i < MOST_OF_FORMULA && in_expression(text, end) {
        end += 1;
    }
    start..end
}

/// Whether the formula around the dash or colon at `i` has a sign that only maths uses.
/// A fraction line does not count: "A-1/2" may be a code.
fn in_formula(text: &Text, i: usize) -> bool {
    expression(text, i)
        .any(|j| j != i && !text.is(j, '/') && (is_maths(text.kind(j)) || is_times(text, j)))
}

/// Whether `i` has something to calculate with on its left and on its right side.
fn between_operands(text: &Text, i: usize, formula: bool) -> bool {
    if i == 0 {
        return false;
    }
    let (left, right) = (text.skip_back(i), text.skip_gap(i + 1));
    let left_side = is_operand(text, left)
        || is_unit(text, left)
        || (formula && matches!(text.kind(left), Some(Kind::Sign(')' | ']'))));
    let right_side = is_operand(text, right)
        || (text.is_dash(right) && is_operand(text, right + 1))
        || (formula && matches!(text.kind(right), Some(Kind::Sign('(' | '['))));
    left_side && right_side
}

/// Whether the dash at `i` between two operands is a minus: `x−3`, `2x-3 = 7`, `10 - 3`.
/// Without a sign of maths `A-12` stays a code and `3–2` a score.
fn is_minus(text: &Text, i: usize) -> bool {
    if !text.is_dash(i) {
        return false;
    }
    let formula = in_formula(text, i);
    if !between_operands(text, i, formula) {
        return false;
    }
    let spaced = (text.is_gap(i - 1), text.is_gap(i + 1));
    let power = matches!(text.kind(i - 1), Some(Kind::Sign(sign)) if raised(sign).is_some());
    formula
        || power
        || match spaced {
            (true, true) => !text.is(i, '–'),
            (false, false) => text.is(i, '−'),
            _ => false,
        }
}

/// Whether the colon at `i` divides: `12 : 4 = 3`. Without a sign of maths it needs spaces on both
/// sides and no word for a ratio or score nearby.
fn is_division(text: &Text, i: usize) -> bool {
    if i == 0 || !text.is(i, ':') || text.is_gap(i - 1) != text.is_gap(i + 1) {
        return false;
    }
    let formula = in_formula(text, i);
    if !between_operands(text, i, formula) || after_ratio_word(text, i) {
        return false;
    }
    let (left, right) = (text.skip_back(i), text.skip_gap(i + 1));
    if formula {
        // "8:45 + 15 min" is a time.
        let two = |i: usize| text.digits(i).is_some_and(|digits| digits.len() == 2);
        let time =
            left == i - 1 && right == i + 1 && two(right) && short(text, left, 0..=24).is_some();
        let preposition = matches!(
            text.previous_lower(left).as_str(),
            "o" | "od" | "do" | "v" | "at"
        );
        let hours = || expression(text, i).any(|j| matches!(text.at(j), "h" | "hod" | "min"));
        return !(time && (preposition || hours()));
    }
    let digits = text.digits(left).is_some() || text.digits(right).is_some();
    let grouped = number(text, right).is_some_and(|number| number.grouped);
    let chain = |j: usize| text.is(j, ':');
    let chained = chain(text.skip_gap(right + 1)) || left > 0 && chain(text.skip_back(left));
    text.is_gap(i - 1) && digits && !grouped && !chained && !near_score_word(text, i)
}

/// Whether the numbers around the colon at `i` are a score.
fn near_score_word(text: &Text, i: usize) -> bool {
    let end = number(text, text.skip_gap(i + 1)).map_or(i, |number| number.end);
    let behind = text.next_words(end);
    let winner = behind
        .first()
        .is_some_and(|word| matches!(word.as_str(), "pre" | "pro" | "for"));
    winner || after_score_word(text, i) || after_two_names(text, i)
}

/// "zápas", "vyhrali" or the like up to three words before `i`.
fn after_score_word(text: &Text, i: usize) -> bool {
    // "$": the whole word.
    let stems: &[&str] = match text.language {
        Slovak => &[
            "skóre", "zápas", "vyhral", "výhr", "prehral", "prehr", "remíz", "výsled", "porazi",
            "gól", "stav$", "stave$", "stavom$",
        ],
        Czech => &[
            "skóre", "zápas", "vyhrál", "výhr", "prohrál", "prohr", "remíz", "výsled", "porazi",
            "gól", "stav$", "stavu$", "stavem$",
        ],
        English => &[
            "score", "won$", "win$", "wins$", "lost$", "lose$", "beat", "match", "drew$", "result",
        ],
    };
    after_word(text, i, stems)
}

/// `Kanada - USA 4 : 2`: two capitalised names with a dash between them before the numbers at `i`.
/// Earlier results may stand between: `4 : 2 (1 : 0`.
fn after_two_names(text: &Text, i: usize) -> bool {
    let mut j = i;
    for _ in 0..24 {
        let result = matches!(
            text.before(j),
            Some(Kind::Digits | Kind::Space | Kind::Sign(':' | ',' | '(' | ')' | '-' | '–' | '−'))
        );
        if !result {
            break;
        }
        j -= 1;
    }
    // The second name has at most three words.
    for _ in 0..3 {
        if j == 0 || !text.is_capitalised(j - 1) {
            return false;
        }
        let before = text.skip_back(j - 1);
        if before > 0 && text.is_dash(before) {
            let name = text.skip_back(before);
            return name < before && text.is_capitalised(name);
        }
        j = before + 1;
    }
    false
}

/// Whether the two whole numbers around a dash are a score: both small, with nothing counted
/// behind them.
fn is_score(text: &Text, i: usize, first: &Number, second: &Number) -> bool {
    let small = |n: &Number| n.whole().is_some_and(|n| n < 100);
    small(first)
        && small(second)
        && units::unit_after(text, second.end).is_none()
        && noun_in(text.language, &text.next_words(second.end)).is_none()
        && !after_structure(text, i)
        && (after_score_word(text, i) || after_two_names(text, i))
}

/// `10–18` with an optional unit: a range, a minus or a score.
fn range(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    if after_digit_word(text, i) {
        return None;
    }
    let first = number(text, i)?;
    let dash = text.skip_gap(first.end);
    if !text.is_dash(dash) {
        return None;
    }
    let spaced = dash > first.end;
    if spaced && !text.is_gap(dash + 1) {
        return None;
    }
    let second = number(text, dash + 1 + usize::from(spaced))?;
    let rising = first.compare(&second) == Ordering::Less;
    let unit = units::unit_after(text, second.end);
    // Also a hyphen between spaces is a range when the second number is larger: "1939 - 1945".
    // It is a minus, see `is_minus`, in a formula and in a chain: "10 - 3 - 5".
    let score = is_score(text, i, &first, &second) && !in_formula(text, dash);
    if spaced && !text.is(dash, '–') && !score {
        let chained =
            is_minus(text, text.skip_back(i)) || is_minus(text, text.skip_gap(second.end));
        if !rising || in_formula(text, dash) || chained {
            return None;
        }
    }
    let end = unit.as_ref().map_or(second.end, |unit| unit.end);
    let maths = is_maths(text.visible_before(i))
        || is_maths(text.visible_after(end))
        || in_formula(text, dash)
        || (!rising && !spaced && text.is(dash, '−'));
    let joint = match (maths, rising) {
        (true, _) => format!(" {} ", minus(language)),
        (_, true) if !score => dash_word(language).to_owned(),
        _ => " ".to_owned(),
    };
    let say = |gender, case| {
        let numbers = [&first, &second].map(|n| match n.whole() {
            Some(1) if language == Czech && gender == Masculine && case == Nominative => {
                n.count(language)
            }
            _ => n.say(language, gender, case),
        });
        numbers.join(&joint)
    };
    let text_of = match (&unit, first.year(), second.year()) {
        (Some(unit), ..) => {
            let amount = second.amount();
            format!(
                "{} {}",
                say(unit.gender(), Nominative),
                unit.say(language, amount)
            )
        }
        (None, Some(from), Some(to)) if !maths => [from, to]
            .map(|year| words::year(language, year))
            .join(&joint),
        _ if maths || score || !rising => say(Masculine, Nominative),
        _ => {
            let (gender, case) = match second.whole() {
                Some(n) => agreement(text, i, second.end, n),
                None => (Masculine, Nominative),
            };
            say(gender, case)
        }
    };
    Some(Hit {
        end,
        say: text_of,
        stop: unit.is_some_and(|unit| unit.stop),
    })
}

/// Whether "mierka", "pomer" or the like stands up to three words before `i`.
fn after_ratio_word(text: &Text, i: usize) -> bool {
    let stems = [["pomer", "mierk"], ["poměr", "měřítk"], ["ratio", "scale"]];
    after_word(text, i, &pick(text.language, stems))
}

/// Whether a word with one of these beginnings stands up to three words before `i`.
fn after_word(text: &Text, i: usize, stems: &[&str]) -> bool {
    let mut words = 0;
    for j in (i.saturating_sub(12)..i).rev() {
        match text.kind(j) {
            Some(Kind::Sign('.')) if text.digits(j + 1).is_some() => {}
            Some(Kind::Sign('.' | '!' | '?' | ';')) => return false,
            Some(Kind::Word) => {
                let word = text.lower(j);
                let found = |stem: &&str| match stem.strip_suffix('$') {
                    Some(whole) => word == whole,
                    None => word.starts_with(*stem),
                };
                if stems.iter().any(found) {
                    return true;
                }
                words += 1;
                if words == 3 {
                    return false;
                }
            }
            _ => {}
        }
    }
    false
}

/// Numbers with colons: a ratio, or a score.
fn ratio(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let mut numbers = vec![number(text, i).filter(|n| n.decimals.is_none())?];
    let mut end = numbers[0].end;
    loop {
        // Spaces on both sides of the colon or on none.
        let spaced = text.is_gap(end);
        let colon = end + usize::from(spaced);
        if !text.is(colon, ':') || text.is_gap(colon + 1) != spaced || is_division(text, colon) {
            break;
        }
        let next = number(text, colon + 1 + usize::from(spaced));
        let Some(next) = next.filter(|n| n.decimals.is_none()) else {
            break;
        };
        end = next.end;
        numbers.push(next);
    }
    if let [first, second] = numbers.as_slice()
        && (second.grouped || after_ratio_word(text, i))
    {
        let first = match first.whole() {
            Some(1) => words::cardinal(language, 1, Feminine, Nominative),
            _ => first.count(language),
        };
        let second = match (second.whole(), language) {
            (Some(1), Slovak | Czech) => words::cardinal(language, 1, Feminine, Case::Dative),
            _ => second.say(language, Masculine, Case::Dative),
        };
        let to = pick(language, ["ku", "ku", "to"]);
        return Some(Hit::new(end, format!("{first} {to} {second}")));
    }
    (numbers.len() > 1).then(|| {
        let numbers: Vec<_> = numbers.iter().map(|n| n.count(language)).collect();
        Hit::new(end, numbers.join(" "))
    })
}

/// "tri štvrtiny"; `None` below the line for numbers without a name.
fn fraction_name(language: Language, above: u64, below: u64) -> Option<String> {
    let index = match below {
        2..=10 => below as usize - 2,
        100 => 9,
        _ => return None,
    };
    let count = words::cardinal(language, above, Feminine, Nominative);
    let name = match language {
        English => {
            let (one, more) = match below {
                2 => ("half".to_owned(), "halves".to_owned()),
                4 => ("quarter".to_owned(), "quarters".to_owned()),
                _ => {
                    let form = Form::new(Neuter, Nominative);
                    let name = match below {
                        100 => "hundredth".to_owned(),
                        _ => words::ordinal(English, below, form),
                    };
                    (name.clone(), format!("{name}s"))
                }
            };
            if above == 1 { one } else { more }
        }
        _ => {
            const SLOVAK: [&str; 10] = [
                "polovic", "tretin", "štvrtin", "pätin", "šestin", "sedmin", "osmin", "devätin",
                "desatin", "stotin",
            ];
            const CZECH: [&str; 10] = [
                "polovin", "třetin", "čtvrtin", "pětin", "šestin", "sedmin", "osmin", "devítin",
                "desetin", "setin",
            ];
            let stem = pick(language, [SLOVAK, CZECH, [""; 10]])[index];
            match above {
                1 => format!("{stem}a"),
                2..=4 if stem == "polovic" => format!("{stem}e"),
                2..=4 => format!("{stem}y"),
                _ if language == Slovak => {
                    format!("{}í{}", &stem[..stem.len() - 2], &stem[stem.len() - 1..])
                }
                _ => stem.to_owned(),
            }
        }
    };
    Some(format!("{count} {name}"))
}

/// A fraction with the unit behind it: "pol kilogramu", "tri štvrtiny kilogramu".
fn say_fraction(text: &Text, above: u64, below: u64, end: usize) -> Option<Hit> {
    let language = text.language;
    let name = fraction_name(language, above, below)?;
    let half = (above, below) == (1, 2);
    if let Some(unit) = units::unit_after(text, end) {
        let of = match language {
            English => unit.say(language, Amount::Whole(1)),
            _ => unit.say(language, Amount::Decimal),
        };
        let say = match (language, half) {
            (English, true) => format!("half a {of}"),
            (English, false) => format!("{name} of a {of}"),
            (_, true) => format!("{} {of}", pick(language, ["pol", "půl", ""])),
            (_, false) => format!("{name} {of}"),
        };
        return Some(Hit {
            end: unit.end,
            say,
            stop: unit.stop,
        });
    }
    if half && language != English {
        // "1/2 hodiny"
        let words = text.next_words(end);
        let noun = noun_in(language, &words).unwrap_or(&[]);
        if noun.iter().any(|r| r.case == Genitive && !r.plural) {
            return Some(Hit::new(end, pick(language, ["pol", "půl", ""]).to_owned()));
        }
    }
    Some(Hit::new(end, name))
}

fn fraction(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let first = number(text, i)?;
    // "2½"
    let sign = text.skip_gap(first.end);
    if let Some(Kind::Sign(sign_char)) = text.kind(sign)
        && let Some((above, below)) = vulgar_fraction(sign_char)
    {
        let and = pick(language, ["a", "a", "and"]);
        let part = match (language, above, below) {
            (Slovak, 1, 2) => "pol".to_owned(),
            (Czech, 1, 2) => "půl".to_owned(),
            (English, 1, 2) => "a half".to_owned(),
            _ => fraction_name(language, above, below)?,
        };
        let mut hit = Hit::new(sign + 1, format!("{} {and} {part}", first.count(language)));
        if let Some(unit) = units::unit_after(text, hit.end) {
            hit.say = format!("{} {}", hit.say, unit.say(language, Amount::Decimal));
            (hit.end, hit.stop) = (unit.end, unit.stop);
        }
        return Some(hit);
    }
    first.whole()?;
    let mut numbers = vec![first];
    let mut end = numbers[0].end;
    while text.is(end, '/')
        && let Some(next) = number(text, end + 1).filter(|n| n.decimals.is_none())
    {
        end = next.end;
        numbers.push(next);
    }
    if let [above, below] = numbers.as_slice()
        && let (Some(above @ 1..), Some(below)) = (above.whole(), below.whole())
        && let Some(hit) = say_fraction(text, above, below, end)
    {
        return Some(hit);
    }
    if numbers.len() < 2 {
        return None;
    }
    // "2026/2027" and "2026/27" are school years.
    let years = numbers[0].year().is_some();
    let over = match (language, years) {
        (English, true) => " slash ",
        (English, false) => " over ",
        _ => " lomeno ",
    };
    let say = |n: &Number| match n.year() {
        Some(year) if years => words::year(language, year),
        _ => n.count(language),
    };
    Some(Hit::new(
        end,
        numbers.iter().map(say).collect::<Vec<_>>().join(over),
    ))
}

fn vulgar_fraction(sign: char) -> Option<(u64, u64)> {
    Some(match sign {
        '½' => (1, 2),
        '⅓' => (1, 3),
        '⅔' => (2, 3),
        '¼' => (1, 4),
        '¾' => (3, 4),
        '⅕' => (1, 5),
        '⅖' => (2, 5),
        '⅗' => (3, 5),
        '⅘' => (4, 5),
        '⅙' => (1, 6),
        '⅚' => (5, 6),
        '⅐' => (1, 7),
        '⅛' => (1, 8),
        '⅜' => (3, 8),
        '⅝' => (5, 8),
        '⅞' => (7, 8),
        '⅑' => (1, 9),
        '⅒' => (1, 10),
        _ => return None,
    })
}

fn fraction_sign(text: &Text, i: usize) -> Option<Hit> {
    let Some(Kind::Sign(sign)) = text.kind(i) else {
        return None;
    };
    let (above, below) = vulgar_fraction(sign)?;
    say_fraction(text, above, below, i + 1)
}

/// `3.2.1`; in English a number with one point is a decimal.
fn section(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let mut parts = vec![say_group(language, text.digits(i)?)];
    let mut end = i + 1;
    while text.is(end, '.')
        && let Some(part) = text.digits(end + 1)
    {
        parts.push(say_group(language, part));
        end += 2;
    }
    let least = if language == English { 3 } else { 2 };
    let point = pick(language, [" bodka ", " tečka ", " point "]);
    (parts.len() >= least).then(|| Hit::new(end, parts.join(point)))
}

// Digit by digit

/// Words after which digits are a code.
const DIGIT_WORDS: [&str; 18] = [
    "tel",
    "telefón",
    "telefon",
    "telefóne",
    "telefonu",
    "mobil",
    "psč",
    "ičo",
    "dič",
    "kód",
    "kod",
    "pin",
    "heslo",
    "isbn",
    "phone",
    "code",
    "postcode",
    "iban",
];

fn after_digit_word(text: &Text, i: usize) -> bool {
    // "tel.: 602…"
    let i = if text.is(text.skip_back(i), ':') {
        text.skip_back(i)
    } else {
        i
    };
    let word = text.previous_word(i);
    word.is_some_and(|(word, _)| DIGIT_WORDS.contains(&text.lower(word).as_str()))
}

/// More groups than any telephone or account number has.
const MOST_GROUPS: usize = 20;

/// Groups of digits from `start` on; `next` finds the group behind the token it is given.
fn collect_groups<'t>(
    text: &Text<'t>,
    start: usize,
    next: impl Fn(usize) -> Option<usize>,
) -> (Vec<&'t str>, usize) {
    let mut groups = vec![text.at(start)];
    let mut end = start + 1;
    while groups.len() < MOST_GROUPS
        && let Some(group) = next(end)
    {
        groups.push(text.at(group));
        end = group + 1;
    }
    (groups, end)
}

/// Whether "č." or "No." stands before `i`.
fn after_number_word(text: &Text, i: usize) -> bool {
    let word = text.previous_word(i).filter(|(_, dotted)| *dotted);
    word.is_some_and(|(word, _)| matches!(text.lower(word).as_str(), "č" | "no"))
}

/// Whether the digits at `i` are read one by one.
pub fn is_code_number(text: &Text, i: usize) -> bool {
    digit_string(text, i).is_some()
}

/// An IBAN: two letters, two digits and groups of four, or all in one.
fn account(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let country = text.word(i)?;
    let check = text.digits(i + 1)?;
    if country.len() != 2 || !country.bytes().all(|b| b.is_ascii_uppercase()) {
        return None;
    }
    let (groups, end) = collect_groups(text, i + 1, |end| {
        let group = text.digits(end + 1).filter(|_| text.is_gap(end))?;
        (group.len() <= 4).then_some(end + 1)
    });
    let spaced = check.len() == 2 && groups.len() >= 4 && groups[1..4].iter().all(|g| g.len() == 4);
    if !spaced && !(14..=32).contains(&check.len()) {
        return None;
    }
    let (groups, end) = if spaced {
        (groups, end)
    } else {
        (vec![check], i + 2)
    };
    let letters: Vec<_> = country
        .chars()
        .map(|c| words::letter(language, c).map_or_else(|| c.to_string(), str::to_owned))
        .collect();
    let digits: Vec<_> = groups.iter().map(|g| words::digits(language, g)).collect();
    Some(Hit::new(
        end,
        format!("{} {}", letters.join(" "), digits.join(", ")),
    ))
}

fn digit_string(text: &Text, i: usize) -> Option<Hit> {
    let plus = text.is(i, '+');
    if plus && matches!(text.before(i), Some(Kind::Word | Kind::Digits)) {
        return None;
    }
    let start = i + usize::from(plus);
    let first = text.digits(start)?;
    let keyword = after_digit_word(text, i);
    let zero = first.len() > 1 && first.starts_with('0');
    // Groups with spaces (`shortest` digits each) or with hyphens.
    let groups = |shortest: usize, dashes: bool| {
        let is_joint = |end| match dashes {
            true => text.is_dash(end),
            false => text.is_gap(end),
        };
        collect_groups(text, start, |end| {
            let group = text.digits(end + 1).filter(|_| is_joint(end))?;
            (group.len() >= shortest).then_some(end + 1)
        })
    };
    // Groups with spaces, hyphens with or without spaces, or a slash: "0905 - 123 456".
    let any_groups = |shortest: usize| {
        collect_groups(text, start, |end| {
            let sign = text.skip_gap(end);
            let dash = text.is_dash(sign) || text.is(sign, '/');
            let next = if dash { text.skip_gap(sign + 1) } else { sign };
            let group = text.digits(next).filter(|_| next > end)?;
            let least = if dash && shortest < 3 { 1 } else { shortest };
            (group.len() >= least).then_some(next)
        })
    };
    let total = |groups: &[&str]| groups.iter().map(|group| group.len()).sum::<usize>();
    let hyphenated = groups(1, true);
    let numbered = after_number_word(text, i);
    let (groups, end) =
        if hyphenated.0.len() >= 3 && (plus || keyword || zero || !is_minus(text, start + 1)) {
            any_groups(2)
        } else if plus || keyword {
            let found = any_groups(2);
            if plus && total(&found.0) < 7 {
                return None;
            }
            found
        } else if zero {
            any_groups(3)
        } else if numbered && any_groups(2).0.len() >= 3 && number(text, i)?.end < any_groups(2).1 {
            // "č. 123 - 456 789"; "č. 214 - 218" are two numbers and "č. 1 250 000" is one.
            any_groups(2)
        } else {
            let found = groups(2, false);
            let (loose, _) = &found;
            let uneven = first.len() > 3 || loose.iter().skip(1).any(|group| group.len() != 3);
            let same = loose.iter().all(|group| group.len() == first.len());
            let is_code = loose.len() >= 3 && total(loose) >= 9 && uneven && !same;
            if is_code {
                found
            } else if first.len() >= 7 && !first.ends_with("000") {
                (vec![first], start + 1)
            } else {
                return None;
            }
        };
    let words: Vec<_> = groups
        .iter()
        .map(|group| words::digits(text.language, group))
        .collect();
    let plus = if plus { "plus " } else { "" };
    Some(Hit::new(end, format!("{plus}{}", words.join(", "))))
}

// Dates and times

struct Date {
    end: usize,
    /// The last token is the full stop of the month.
    stop: bool,
    day: u64,
    month: String,
    case: Case,
    year: Option<u64>,
}

impl Date {
    fn say_day(&self, language: Language, day: u64) -> String {
        words::ordinal(language, day, Form::new(Masculine, self.case))
    }

    fn say(&self, language: Language) -> String {
        let mut say = format!("{} {}", self.say_day(language, self.day), self.month);
        if let Some(year) = self.year {
            say = format!("{say} {}", words::year(language, year));
        }
        say
    }
}

/// A number of one or two digits in `range`; a leading zero is allowed.
fn short(text: &Text, i: usize, range: std::ops::RangeInclusive<u64>) -> Option<u64> {
    let digits = text.digits(i).filter(|digits| digits.len() <= 2)?;
    digits.parse().ok().filter(|n| range.contains(n))
}

fn year_at(text: &Text, i: usize) -> Option<u64> {
    let year = text
        .digits(i)
        .filter(|digits| digits.len() == 4)?
        .parse()
        .ok()?;
    (1000..=2100).contains(&year).then_some(year)
}

/// `2025-03-15`
fn iso_date(text: &Text, i: usize) -> Option<Date> {
    let year = year_at(text, i)?;
    let two = |i: usize, last| short(text, i, 1..=last).filter(|_| text.at(i).len() == 2);
    let month = text.is_dash(i + 1).then(|| two(i + 2, 12))??;
    let day = text.is_dash(i + 3).then(|| two(i + 4, 31))??;
    if text.is_dash(i + 5) && text.digits(i + 6).is_some() {
        return None;
    }
    Some(Date {
        end: i + 5,
        stop: false,
        day,
        month: nouns::month_name(text.language, month).to_owned(),
        case: Genitive,
        year: Some(year),
    })
}

/// `15. 3. 2025`, `15.3.`, `15. marca`
fn plain_date(text: &Text, i: usize) -> Option<Date> {
    let language = text.language;
    let day = short(text, i, 1..=31).filter(|_| text.is(i + 1, '.'))?;
    let j = text.skip_gap(i + 2);
    if text.word(j).is_some() {
        let months: Vec<_> = nouns::readings(language, &text.lower(j))
            .iter()
            .filter(|r| r.month > 0)
            .copied()
            .collect();
        let governed = governed_at(text, i, None);
        // "září" looks the same in most cases; a date is a genitive.
        let governed = match governed {
            [] if months.iter().any(|r| r.gender == Neuter) => &[Genitive],
            _ => governed,
        };
        let month = nouns::choose(&months, governed)?;
        let year = text.is_gap(j + 1).then(|| year_at(text, j + 2)).flatten();
        return Some(Date {
            end: if year.is_some() { j + 3 } else { j + 1 },
            stop: false,
            day,
            month: text.at(j).to_owned(),
            case: month.case,
            year,
        });
    }
    let month = short(text, j, 1..=12).filter(|_| text.is(j + 1, '.'))?;
    let k = text.skip_gap(j + 2);
    let year = year_at(text, k);
    if after_structure(text, i) || (year.is_none() && k == j + 2 && text.digits(k).is_some()) {
        return None;
    }
    Some(Date {
        end: if year.is_some() { k + 1 } else { j + 2 },
        stop: year.is_none(),
        day,
        month: nouns::month_name(language, month).to_owned(),
        case: Genitive,
        year,
    })
}

fn any_date(text: &Text, i: usize) -> Option<Date> {
    iso_date(text, i).or_else(|| plain_date(text, i))
}

/// Behind a dash with or without spaces.
fn behind_dash(text: &Text, i: usize) -> Option<usize> {
    let dash = text.skip_gap(i);
    text.is_dash(dash).then(|| text.skip_gap(dash + 1))
}

fn date(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    if language == English {
        return None;
    }
    let to = dash_word(language);
    let hit = |date: &Date, say| Hit {
        end: date.end,
        say,
        stop: date.stop,
    };
    if let Some(first) = any_date(text, i) {
        // "1. 9. 2025 – 30. 6. 2026"
        if let Some(last) = behind_dash(text, first.end).and_then(|j| any_date(text, j)) {
            return Some(hit(
                &last,
                format!("{}{to}{}", first.say(language), last.say(language)),
            ));
        }
        return Some(hit(&first, first.say(language)));
    }
    // "15.–20. 3."
    let day =
        short(text, i, 1..=31).filter(|_| text.is(i + 1, '.') && !after_structure(text, i))?;
    let last = behind_dash(text, i + 2).and_then(|j| plain_date(text, j))?;
    Some(hit(
        &last,
        format!("{}{to}{}", last.say_day(language, day), last.say(language)),
    ))
}

fn english_date(text: &Text, i: usize) -> Option<Hit> {
    if text.language != English {
        return None;
    }
    // The month and the token behind it: "March", "Mar", "Mar."
    let month_at = |i: usize| {
        let word = text.lower(i);
        let short = [
            "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
        ];
        let named = nouns::readings(English, &word)
            .iter()
            .map(|r| u64::from(r.month))
            .max();
        let month = match named {
            Some(month) => month,
            None => {
                let word = if word == "sept" { "sep" } else { &word };
                1 + short.iter().position(|short| *short == word)? as u64
            }
        };
        let dotted = named.is_none() && text.is(i + 1, '.') && text.is_gap(i + 2);
        (month > 0 && text.is_capitalised(i)).then_some((month, i + 1 + usize::from(dotted)))
    };
    let the = |i: usize| match text.previous_lower(i).as_str() {
        "the" => "",
        _ => "the ",
    };
    let ordinal = |day| words::ordinal(English, day, Form::new(Neuter, Nominative));
    let name = |month| nouns::month_name(English, month);
    let with_year = |say: String, year| format!("{say} {}", words::year(English, year));
    if let Some((month, after)) = month_at(i) {
        // "March 15", "March 15, 2025"
        let day = short(text, after + 1, 1..=31).filter(|_| text.is_gap(after))?;
        let next = after + 2;
        if matches!(
            text.kind(next),
            Some(Kind::Sign(':' | '–' | '-' | '%' | '/') | Kind::Word)
        ) {
            return None;
        }
        let say = format!("{} the {}", name(month), ordinal(day));
        let k = text.skip_gap(next + usize::from(text.is(next, ',')));
        if k > next
            && let Some(year) = year_at(text, k)
        {
            return Some(Hit::new(k + 1, with_year(say, year)));
        }
        return Some(Hit::new(next, say));
    }
    let say = |day, month| format!("{}{} of {}", the(i), ordinal(day), name(month));
    if let Some(date) = iso_date(text, i) {
        let month = short(text, i + 2, 1..=12)?;
        return Some(Hit::new(
            date.end,
            with_year(say(date.day, month), date.year?),
        ));
    }
    let day = short(text, i, 1..=31)?;
    // "15 March", "15th March"
    let after = i + 1 + usize::from(matches!(text.at(i + 1), "st" | "nd" | "rd" | "th"));
    if text.is_gap(after)
        && let Some((month, end)) = month_at(after + 1)
    {
        let year = text.is_gap(end).then(|| year_at(text, end + 1)).flatten();
        return Some(match year {
            Some(year) => Hit::new(end + 2, with_year(say(day, month), year)),
            None => Hit::new(end, say(day, month)),
        });
    }
    // "15/03/2025", "15.03.2025": the day first.
    let separator = ['/', '.'].into_iter().find(|sign| text.is(i + 1, *sign))?;
    let month = short(text, i + 2, 1..=12).filter(|_| text.is(i + 3, separator))?;
    let year = year_at(text, i + 4)?;
    Some(Hit::new(i + 5, with_year(say(day, month), year)))
}

struct Time {
    end: usize,
    hour: u64,
    minute: u64,
    stop: bool,
}

fn time_at(text: &Text, i: usize, preposition: &str) -> Option<Time> {
    let language = text.language;
    let hour = short(text, i, 0..=24)?;
    let minute = short(text, i + 2, 0..=59).filter(|_| text.at(i + 2).len() == 2)?;
    let mut time = Time {
        end: i + 3,
        hour,
        minute,
        stop: false,
    };
    let dotted = text.is(i + 1, '.');
    if !dotted && !text.is(i + 1, ':') {
        return None;
    }
    if is_division(text, i + 1) {
        return None;
    }
    // "8:45:30" and "8.45.2" are no times.
    if matches!(text.kind(i + 3), Some(Kind::Sign(':' | '.' | ','))) && text.digits(i + 4).is_some()
    {
        return None;
    }
    let marker = text.skip_gap(i + 3);
    let marked = language != English && matches!(text.at(marker), "h" | "hod");
    if marked {
        time.stop = text.is(marker + 1, '.') && text.at(marker) == "hod";
        time.end = marker + 1 + usize::from(time.stop);
    } else if dotted {
        let before_time = match language {
            Slovak => ["o", "od", "do", "po", "pred", "okolo"].contains(&preposition),
            Czech => ["v", "ve", "od", "do", "po", "před", "kolem", "okolo"].contains(&preposition),
            English => preposition == "at",
        };
        if !before_time || units::unit_after(text, i + 3).is_some() {
            return None;
        }
    }
    Some(time)
}

/// `o 14 hod.`, `pred 18 h`: a full hour; after "do", "od", "po" and "pred" only from 13 on, see
/// `hours`. After "od" also a bare number, if "do" with a time follows: `od 8 do 14:30`.
fn hour_at(text: &Text, i: usize, preposition: &str) -> Option<Time> {
    let hour = short(text, i, 0..=24)?;
    let mut time = Time {
        end: i + 1,
        hour,
        minute: 0,
        stop: false,
    };
    let at = match text.language {
        Slovak => preposition == "o" || (hour >= 13 && preposition == "pred"),
        Czech => matches!(preposition, "v" | "ve") || (hour >= 13 && preposition == "před"),
        English => return None,
    } || (hour >= 13 && matches!(preposition, "do" | "od" | "po"));
    let marker = text.skip_gap(i + 1);
    if at && matches!(text.at(marker), "h" | "hod") && !text.is(marker + 1, '/') {
        time.stop = text.at(marker) == "hod" && text.is(marker + 1, '.');
        time.end = marker + 1 + usize::from(time.stop);
        return Some(time);
    }
    let until = i + 4;
    let closed = preposition == "od"
        && text.is_gap(i + 1)
        && text.at(i + 2) == "do"
        && text.is_gap(i + 3)
        && (time_at(text, until, "do").is_some_and(|time| !text.is(until + 1, '.') || time.stop)
            || hour_at(text, until, "do").is_some());
    closed.then_some(time)
}

/// `do 2 h`, `po 2 hod.`: number and noun in the case of the preposition. That is right for a
/// duration and still understood for a time of day. From 13 to 24 it is a time, see `hour_at`.
fn hours(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let case = match (language, text.previous_lower(i).as_str()) {
        (English, _) => return None,
        (_, "do" | "od") => Genitive,
        (_, "po") => Case::Locative,
        (Slovak, "pred") | (Czech, "před") => Instrumental,
        _ => return None,
    };
    let n = number(text, i)?;
    let marker = text.skip_gap(n.end);
    if !matches!(text.at(marker), "h" | "hod") || text.is(marker + 1, '/') {
        return None;
    }
    let n = n.whole().filter(|n| !(13..=24).contains(n))?;
    let stop = text.at(marker) == "hod" && text.is(marker + 1, '.');
    let noun = nouns::noun_form(language, "hodina", case, n != 1)?;
    let count = words::cardinal(language, n, Feminine, case);
    Some(Hit {
        end: marker + 1 + usize::from(stop),
        say: format!("{count} {noun}"),
        stop,
    })
}

fn time(text: &Text, i: usize) -> Option<Hit> {
    let preposition = text.previous_lower(i);
    // "v pomere 1:10"
    if after_ratio_word(text, i) {
        return None;
    }
    let first = time_at(text, i, &preposition).or_else(|| hour_at(text, i, &preposition))?;
    if let Some(last) = behind_dash(text, first.end).and_then(|j| time_at(text, j, &preposition)) {
        let say = [&first, &last].map(|time| say_time(text, time, &preposition));
        return Some(Hit {
            end: last.end,
            say: say.join(dash_word(text.language)),
            stop: last.stop,
        });
    }
    Some(Hit {
        end: first.end,
        say: say_time(text, &first, &preposition),
        stop: first.stop,
    })
}

fn say_time(text: &Text, time: &Time, preposition: &str) -> String {
    let language = text.language;
    let (hour, minute) = (time.hour, time.minute);
    let minutes = match minute {
        0 => String::new(),
        1..=9 => {
            let zero = pick(language, [" nula ", " nula ", " oh "]);
            format!("{zero}{}", words::counting(language, minute))
        }
        _ => format!(" {}", words::counting(language, minute)),
    };
    // One o'clock is a cardinal also where the other hours are ordinals.
    let ordinal = |case| match hour {
        1 => words::cardinal(language, 1, Feminine, case),
        // "o nula tridsať"
        0 if minute > 0 => words::counting(language, 0),
        _ => words::ordinal(language, hour, Form::new(Feminine, case)),
    };
    let cardinal = |case| words::cardinal(language, hour, Feminine, case);
    let with_hours = |case| {
        let hours = match (language, hour, case) {
            (_, 1, Accusative) => "hodinu",
            (_, 1, _) => "hodina",
            (_, 2..=4, _) => "hodiny",
            (Slovak, ..) => "hodín",
            _ => "hodin",
        };
        format!("{} {hours}", cardinal(case))
    };
    let say = match (language, preposition) {
        (English, _) => {
            let next = text.lower(text.skip_gap(time.end));
            let half_day = matches!(next.as_str(), "am" | "pm")
                || (matches!(next.as_str(), "a" | "p")
                    && text.is(text.skip_gap(time.end) + 1, '.'));
            let clock = if minute == 0 && !half_day {
                " o'clock"
            } else {
                ""
            };
            format!("{}{clock}", words::counting(English, hour))
        }
        (Slovak, "o" | "od" | "do" | "po" | "okolo") => ordinal(Genitive),
        (Slovak, "pred") | (Czech, "před") => ordinal(Instrumental),
        (Czech, "po" | "kolem" | "okolo") => ordinal(Genitive),
        (Czech, "od" | "do") => cardinal(Genitive),
        (Czech, "v" | "ve") if minute == 0 => with_hours(Accusative),
        (Czech, "v" | "ve") => cardinal(Accusative),
        _ if minute == 0 => with_hours(Nominative),
        _ => words::counting(language, hour),
    };
    format!("{say}{minutes}")
}

// Ordinals, school classes, Roman numerals

/// A Roman number in capitals.
fn roman(text: &Text, i: usize) -> Option<u64> {
    text.word(i).and_then(words::roman)
}

/// A Roman number that counts parts of a text: only I, V and X, so that "časť C" stays a letter.
pub fn small_roman(text: &Text, i: usize) -> Option<u64> {
    roman(text, i).filter(|n| *n < 40)
}

/// "Jana V. kniha": one letter behind a name is an initial, not a Roman number.
fn is_initial(text: &Text, i: usize) -> bool {
    let name = text
        .previous_word(i)
        .filter(|(word, dotted)| !dotted && text.is_capitalised(*word));
    name.is_some_and(|(word, _)| nouns::governed(text.language, &text.lower(word)).is_empty())
        && text.single_letter(i).is_some()
}

/// `3.A`, `v 3. A`, `II.B`
fn school_class(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    if language == English || !text.is(i + 1, '.') {
        return None;
    }
    let is_roman = text.word(i).is_some();
    let n = match is_roman {
        true => roman(text, i).filter(|n| *n <= 13)?,
        false => short(text, i, 1..=13).filter(|_| !text.at(i).starts_with('0'))?,
    };
    let letter_at = text.skip_gap(i + 2);
    let letter = text
        .single_letter(letter_at)
        .filter(|c| ('A'..='H').contains(c))?;
    if text.digits(letter_at + 1).is_some() {
        return None;
    }
    let before = text.previous_lower(i);
    let class_word = |word: &str| word.starts_with("tried") || word.starts_with("tříd");
    let is_class = class_word(&before);
    // "5. A trieda"
    let behind = text.next_words(letter_at + 1);
    let behind = behind.first().filter(|word| class_word(word));
    let is_pupil = ["žiak", "žiac", "žák", "žác", "študent", "student"]
        .iter()
        .any(|stem| before.starts_with(stem));
    let governed = nouns::governed(language, &before);
    let sure = letter_at == i + 2 && !(is_roman && text.is(letter_at + 1, '.'));
    if !sure && !is_class && !is_pupil && governed.is_empty() && behind.is_none() {
        return None;
    }
    let singular_case = |word: &str, governed| {
        let readings = nouns::readings(language, word).iter().filter(|r| !r.plural);
        let readings: Vec<_> = readings.copied().collect();
        nouns::choose(&readings, governed).map_or(Nominative, |r| r.case)
    };
    let case = if let Some(word) = behind {
        singular_case(word, governed)
    } else if is_class {
        singular_case(&before, &[])
    } else if is_pupil {
        Genitive
    } else {
        governed.first().copied().unwrap_or(Nominative)
    };
    let number = words::ordinal(language, n, Form::new(Feminine, case));
    let letter = words::letter(language, letter)?;
    Some(Hit::new(letter_at + 1, format!("{number} {letter}")))
}

/// Words that may follow an ordinal with a capital letter.
fn capital_after_ordinal(language: Language, word: &str) -> bool {
    nouns::readings(language, word).iter().any(|r| r.month > 0)
        || ["svetov", "světov", "ročník", "storoč", "stolet"]
            .iter()
            .any(|stem| word.starts_with(stem))
}

/// An ordinal, or a list of them, with the full stop of each: `3. kapitola`, `1., 2. a 3. ročník`.
fn ordinal(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    if language == English {
        return None;
    }
    let is_roman = text.word(i).is_some();
    let element = |i: usize| -> Option<u64> {
        if !text.is(i + 1, '.') {
            return None;
        }
        if is_roman {
            return small_roman(text, i).filter(|_| !is_initial(text, i));
        }
        let digits = text.digits(i).filter(|digits| digits.len() <= 9)?;
        digits
            .parse()
            .ok()
            .filter(|_| digits.len() == 1 || !digits.starts_with('0'))
    };
    let mut numbers = vec![element(i)?];
    let mut joints: Vec<String> = Vec::new();
    let mut end = i + 2;
    while numbers.len() < MOST_GROUPS {
        // ")" may close a bracket around the first one.
        let after = end + usize::from(text.is(end, ')'));
        let bracket = &text.at(end)[..usize::from(after > end)];
        let (joint, next) = if text.is(after, ',') && text.is_gap(after + 1) {
            (", ".to_owned(), after + 2)
        } else if text.is(after, '/') {
            (" lomeno ".to_owned(), after + 1)
        } else if let Some(next) = behind_dash(text, after) {
            (dash_word(language).to_owned(), next)
        } else if text.is_gap(after)
            && matches!(
                text.at(after + 1),
                "a" | "až" | "alebo" | "nebo" | "i" | "aj"
            )
            && text.is_gap(after + 2)
        {
            (format!(" {} ", text.at(after + 1)), after + 3)
        } else {
            break;
        };
        let Some(number) = element(next) else { break };
        numbers.push(number);
        joints.push(format!("{bracket}{joint}"));
        end = next + 2;
    }
    let next = text.skip_gap(end);
    let word = text.lower(next);
    // "v 20. st.", "v 19. stol."
    let century = matches!(word.as_str(), "st" | "stol" | "stor") && text.is(next + 1, '.');
    let mut stop = false;
    if is_roman {
        let words = text.next_words(end);
        let known = century
            || noun_in(language, &words).is_some()
            || words
                .first()
                .is_some_and(|word| capital_after_ordinal(language, word));
        if !known || text.is_capitalised(next) {
            return None;
        }
    } else if text.word(next).is_some() {
        let capital = text.is_capitalised(next);
        let follows = capital_after_ordinal(language, &word) && !text.starts_block(i);
        if capital && !follows {
            // The number is a cardinal and the full stop ends the sentence.
            if numbers.len() == 1 {
                return None;
            }
            stop = true;
        }
    } else if numbers.len() > 1 {
        stop = true;
    } else if !matches!(text.kind(end), Some(Kind::Sign(',' | ';'))) {
        return None;
    }
    if century {
        return Some(century_hit(text, i, &numbers, &joints, next + 2));
    }
    let form = adjective_form(text, i, end);
    Some(Hit {
        end,
        say: say_ordinals(language, &numbers, &joints, form),
        stop,
    })
}

fn say_ordinals(language: Language, numbers: &[u64], joints: &[String], form: Form) -> String {
    let mut say = words::ordinal(language, numbers[0], form);
    for (number, joint) in numbers[1..].iter().zip(joints) {
        say.push_str(joint);
        say.push_str(&words::ordinal(language, *number, form));
    }
    say
}

/// "20. st." with the noun written out.
fn century_hit(text: &Text, i: usize, numbers: &[u64], joints: &[String], end: usize) -> Hit {
    let language = text.language;
    let before = text.previous_lower(i);
    let case = match nouns::governed(language, &before).first() {
        Some(case) => *case,
        None if GENITIVE_BEFORE.contains(&before.as_str()) => Genitive,
        None => Nominative,
    };
    let noun = pick(language, ["storočie", "století", ""]);
    let noun = nouns::noun_form(language, noun, case, false).unwrap_or_default();
    let numbers = say_ordinals(language, numbers, joints, Form::new(Neuter, case));
    Hit {
        end,
        say: format!("{numbers} {noun}"),
        stop: true,
    }
}

/// `Karol IV.`: the number behind the name of a listed ruler.
fn ruler(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let n = roman(text, i).filter(|n| *n <= 100)?;
    let (name, dotted) = text.previous_word(i)?;
    if dotted || !text.is_capitalised(name) {
        return None;
    }
    let readings = nouns::readings(language, &text.lower(name));
    let readings: Vec<_> = readings
        .iter()
        .filter(|r| r.ruler && !r.plural)
        .copied()
        .collect();
    let governed = governed_at(text, name, Some(&readings));
    let reading = nouns::choose(&readings, governed)?;
    let form = Form::new(reading.gender, reading.case);
    let number = words::ordinal(language, n, form);
    let number: Vec<_> = number.split(' ').map(capitalise).collect();
    let the = if language == English { "the " } else { "" };
    let stop = language != English && text.is(i + 1, '.');
    Some(Hit {
        end: i + 1 + usize::from(stop),
        say: format!("{the}{}", number.join(" ")),
        stop,
    })
}

/// `kapitola IV`, `World War II`
fn roman_part(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let n = small_roman(text, i)?;
    let before = text.previous_lower(i);
    let war = language == English && before == "war";
    let initials = text.is(i + 1, '.') && text.word(i + 2).is_some();
    if initials || (!war && !after_structure(text, i)) {
        return None;
    }
    let mut say = words::counting(language, n);
    if war {
        say = capitalise(&say);
    }
    let stop = text.is(i + 1, '.');
    Some(Hit {
        end: i + 1 + usize::from(stop),
        say,
        stop,
    })
}

/// `3rd`, `1990s`
fn english_suffix(text: &Text, i: usize) -> Option<Hit> {
    if text.language != English {
        return None;
    }
    let number = number(text, i)?;
    let n = number.whole()?;
    let say = match text.word(number.end)? {
        "st" | "nd" | "rd" | "th" => words::ordinal(English, n, Form::new(Neuter, Nominative)),
        "s" if n.is_multiple_of(10) => {
            let decade = match number.year() {
                Some(year) => words::year(English, year),
                None => words::counting(English, n),
            };
            match decade.strip_suffix('y') {
                Some(tens) => format!("{tens}ies"),
                None => format!("{decade}s"),
            }
        }
        _ => return None,
    };
    Some(Hit::new(number.end + 1, say))
}

// Signs, letters, codes

fn operator_word(language: Language, sign: char) -> Option<&'static str> {
    Some(match sign {
        '+' => "plus",
        '=' => pick(language, ["rovná sa", "rovná se", "equals"]),
        '×' | '·' => pick(language, ["krát", "krát", "times"]),
        '÷' | ':' => pick(language, ["delené", "děleno", "divided by"]),
        '/' => pick(language, ["lomeno", "lomeno", "over"]),
        '<' => pick(language, ["je menšie ako", "je menší než", "is less than"]),
        '>' => pick(
            language,
            ["je väčšie ako", "je větší než", "is greater than"],
        ),
        '≤' => pick(
            language,
            [
                "je menšie alebo rovné",
                "je menší nebo rovno",
                "is less than or equal to",
            ],
        ),
        '≥' => pick(
            language,
            [
                "je väčšie alebo rovné",
                "je větší nebo rovno",
                "is greater than or equal to",
            ],
        ),
        '≈' => pick(
            language,
            ["je približne", "je přibližně", "is approximately"],
        ),
        '±' => pick(language, ["plus mínus", "plus minus", "plus or minus"]),
        '√' => pick(
            language,
            ["odmocnina z", "odmocnina z", "the square root of"],
        ),
        _ => return None,
    })
}

/// A number or a single letter that is no abbreviation.
fn is_operand(text: &Text, i: usize) -> bool {
    match text.kind(i) {
        Some(Kind::Digits) => true,
        Some(Kind::Sign(sign)) => sign.is_numeric() || sign == '√',
        Some(Kind::Word) => {
            text.single_letter(i).is_some()
                // The letter of a class: "2.A - 2.B".
                && !(i > 1 && text.is(i - 1, '.'))
                // "x." may end the sentence, "s. 5" is an abbreviation.
                && !(text.is(i + 1, '.') && !text.sentence_ends(i + 2, false))
        }
        _ => false,
    }
}

/// The words for the sign at `i`, if it stands in a formula.
fn sign_word(text: &Text, i: usize) -> Option<&'static str> {
    let Some(Kind::Sign(sign)) = text.kind(i) else {
        return None;
    };
    if text.is_dash(i) {
        // "= -x"
        let negative = i > 0
            && is_maths(text.kind(text.skip_back(i)))
            && text.word(i + 1).is_some()
            && is_operand(text, i + 1);
        return (negative || is_minus(text, i)).then(|| minus(text.language));
    }
    let word = operator_word(text.language, sign)?;
    let left = i > 0 && is_operand(text, text.skip_back(i));
    let right = is_operand(text, text.skip_gap(i + 1));
    let read = match sign {
        ':' => is_division(text, i),
        '/' => left && right,
        '√' => right,
        _ => left || right,
    };
    // "(a + b) · (c + d)"
    let brackets = || sign != ':' && in_formula(text, i) && between_operands(text, i, true);
    (read || brackets()).then_some(word)
}

fn operator(text: &Text, i: usize) -> Option<Hit> {
    sign_word(text, i).map(|word| Hit::new(i + 1, word.to_owned()))
}

/// `-5 - 3 °C`, `-10 – -5 °C`: a range that begins below zero.
fn negative_range(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let first = number(text, i + 1)?;
    let dash = text.skip_gap(first.end);
    let spaced = dash > first.end;
    if !text.is_dash(dash) || text.is_gap(dash + 1) != spaced {
        return None;
    }
    let start = text.skip_gap(dash + 1);
    let below_zero = text.is_dash(start);
    let second = number(text, start + usize::from(below_zero))?;
    let rising = !below_zero || first.compare(&second) == Ordering::Greater;
    let unit = units::unit_after(text, second.end);
    let behind = text.skip_gap(second.end);
    let chained = text.is_dash(behind) && text.digits(text.skip_gap(behind + 1)).is_some();
    if !rising || chained || in_formula(text, dash) {
        return None;
    }
    let gender = unit.as_ref().map_or(Masculine, Unit::gender);
    let minus = minus(language);
    let [from, to] = [&first, &second].map(|n| n.say(language, gender, Nominative));
    let sign = if below_zero {
        format!("{minus} ")
    } else {
        String::new()
    };
    let say = format!("{minus} {from}{}{sign}{to}", dash_word(language));
    Some(match unit {
        Some(unit) => Hit {
            end: unit.end,
            say: format!("{say} {}", unit.say(language, second.amount())),
            stop: unit.stop,
        },
        None => Hit::new(second.end, say),
    })
}

/// A minus directly before a number: `-5 °C`.
fn negative(text: &Text, i: usize) -> Option<Hit> {
    let free = match text.before(i) {
        None | Some(Kind::Space) => true,
        Some(Kind::Sign(sign)) => {
            matches!(sign, '(' | '[' | '{' | '„' | '"' | '“' | '|') || is_maths(text.before(i))
        }
        _ => false,
    };
    if !text.is_dash(i) || !free {
        return None;
    }
    if let Some(hit) = negative_range(text, i) {
        return Some(hit);
    }
    let numbers: [Rule; 4] = [range, fraction, measure, cardinal];
    let hits = numbers.iter().filter_map(|rule| rule(text, i + 1));
    let hit = hits.reduce(|best, hit| if hit.end > best.end { hit } else { best })?;
    Some(Hit {
        say: format!("{} {}", minus(text.language), hit.say),
        ..hit
    })
}

/// A single letter in a formula gets its name, else "v" would sound like the preposition.
fn letter(text: &Text, i: usize) -> Option<Hit> {
    let letter = text.single_letter(i)?;
    let beside = |j: usize| sign_word(text, j).is_some();
    if !(beside(text.skip_gap(i + 1)) || i > 0 && beside(text.skip_back(i))) {
        return None;
    }
    words::letter(text.language, letter).map(|name| Hit::new(i + 1, name.to_owned()))
}

/// The digit of a small raised number.
fn raised(sign: char) -> Option<char> {
    Some(match sign {
        '⁰' => '0',
        '¹' => '1',
        '²' => '2',
        '³' => '3',
        '⁴'..='⁹' => char::from(b'4' + (sign as u32 - '⁴' as u32) as u8),
        _ => return None,
    })
}

/// The digit of a small lowered number.
fn lowered(sign: char) -> Option<char> {
    ('₀'..='₉')
        .contains(&sign)
        .then(|| char::from(b'0' + (sign as u32 - '₀' as u32) as u8))
}

/// A power, alone or with the single letter before it: `a²`.
fn power(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let letter = text.single_letter(i);
    let mut end = i + usize::from(letter.is_some());
    let negative = text.is(end, '⁻');
    end += usize::from(negative);
    let mut digits = String::new();
    while let Some(Kind::Sign(sign)) = text.kind(end)
        && let Some(digit) = raised(sign)
    {
        digits.push(digit);
        end += 1;
    }
    if digits.is_empty() {
        return None;
    }
    let say = match (language, digits.as_str(), negative) {
        (English, "2", false) => "squared".to_owned(),
        (English, "3", false) => "cubed".to_owned(),
        _ => {
            let to = pick(language, ["na", "na", "to the power of"]);
            let sign = if negative { minus(language) } else { "" };
            let number = match digits.parse::<u64>() {
                Ok(n @ 0..=100) if language != English => {
                    words::ordinal(language, n, Form::new(Feminine, Accusative))
                }
                _ => say_group(language, &digits),
            };
            [to, sign, &number]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        }
    };
    Some(Hit::new(
        end,
        match letter {
            None => say,
            Some(letter) => match words::letter(language, letter) {
                Some(name) => format!("{name} {say}"),
                None => format!("{letter} {say}"),
            },
        },
    ))
}

/// No code or formula has more parts.
const MOST_PARTS: usize = 64;

/// Letters and digits in one: `H₂O`, `A4`, `A-12`, `5-krát`, `3-izbový`.
fn code(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let is_part = |j: usize| match text.kind(j) {
        Some(Kind::Word | Kind::Digits) => true,
        Some(Kind::Sign(sign)) => lowered(sign).is_some(),
        _ => false,
    };
    let mut end = i;
    while end < i + MOST_PARTS && (is_part(end) || (text.is_dash(end) && is_part(end + 1))) {
        end += 1;
    }
    let mixed = |end: usize| {
        (i..end).any(|j| is_part(j) && text.word(j).is_none())
            && (i..end).any(|j| text.word(j).is_some())
    };
    if !mixed(end) {
        return None;
    }
    // Only now, as it costs more: a minus or a times sign ends the code.
    let sign = |&j: &usize| is_minus(text, j) || is_times(text, j);
    end = (i..end).find(sign).unwrap_or(end);
    if !mixed(end) {
        return None;
    }
    // "5-krát", "5krát"
    let times = i + 1 + usize::from(text.is_dash(i + 1));
    if let Some(digits) = text.digits(i)
        && matches!(text.at(times), "krát" | "kráte")
    {
        let word = text.at(times);
        let say = match digits.parse() {
            Ok(n @ 0..1_000_000) => words::times(language, n, word),
            _ => format!("{} {word}", say_group(language, digits)),
        };
        return Some(Hit::new(times + 1, say));
    }
    // "8am": the number alone, the letters follow.
    if language == English && matches!(text.at(i + 1), "am" | "pm") && text.digits(i).is_some() {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    let mut j = i;
    while j < end {
        if let Some(word) = text.word(j) {
            let count = word.chars().count();
            let capitals = word.chars().filter(|c| c.is_uppercase()).count();
            let beside_number = |j: usize| is_part(j) && text.word(j).is_none();
            let joined = beside_number(j + 1) || (j > i && beside_number(j - 1));
            let spelled = count == 1
                || joined && (capitals == count && count <= 4 || capitals > 0 && count <= 3);
            if spelled {
                parts.extend(word.chars().map(|c| match words::letter(language, c) {
                    Some(name) => name.to_owned(),
                    None => c.to_string(),
                }));
            } else {
                parts.push(word.to_owned());
            }
            j += 1;
        } else if let Some(digits) = text.digits(j) {
            parts.push(say_group(language, digits));
            j += 1;
        } else {
            let mut digits = String::new();
            while let Some(Kind::Sign(sign)) = text.kind(j)
                && let Some(digit) = lowered(sign)
            {
                digits.push(digit);
                j += 1;
            }
            if digits.is_empty() {
                j += 1; // A hyphen.
            } else {
                parts.push(say_group(language, &digits));
            }
        }
    }
    Some(Hit::new(end.max(j), parts.join(" ")))
}

/// `2x denne`: how often. Before anything but a word "2x" is two times the unknown x.
fn how_often(text: &Text, i: usize) -> Option<Hit> {
    let language = text.language;
    let n = text
        .digits(i)?
        .parse()
        .ok()
        .filter(|n| (1..1_000_000).contains(n))?;
    // "2x denne", "2 x denne"
    let sign = text.skip_gap(i + 1);
    if !matches!(text.at(sign), "x" | "×") || !text.is_gap(sign + 1) || in_formula(text, sign) {
        return None;
    }
    let word = text.word(sign + 2)?;
    let counted = text.single_letter(sign + 2).is_none() || (language == English && word == "a");
    counted.then(|| Hit::new(sign + 1, words::times(language, n, "krát")))
}

/// The placeholder of a formula block.
fn placeholder(text: &Text, i: usize) -> Option<Hit> {
    let word = pick(text.language, ["vzorec", "vzorec", "formula"]);
    text.is(i, '\u{FFFC}')
        .then(|| Hit::new(i + 1, word.to_owned()))
}

/// A bare web or e-mail address.
fn link(text: &Text, i: usize) -> Option<Hit> {
    let bracket = i > 0
        && matches!(text.kind(i - 1), Some(Kind::Sign('(' | '<' | '„' | '"')))
        && matches!(text.before(i - 1), None | Some(Kind::Space));
    if !matches!(text.before(i), None | Some(Kind::Space)) && !bracket {
        return None;
    }
    let mut end = i;
    while end < text.tokens.len() && text.kind(end) != Some(Kind::Space) {
        end += 1;
    }
    while end > i
        && matches!(text.kind(end - 1), Some(Kind::Sign(c)) if !matches!(c, '/' | '-' | '_'))
    {
        end -= 1;
    }
    let (from, to) = (
        text.tokens[i].start,
        text.tokens.get(end.checked_sub(1)?)?.end,
    );
    let run = text.text.get(from..to)?;
    let web = run.contains("://")
        || run
            .get(..4)
            .is_some_and(|www| www.eq_ignore_ascii_case("www."));
    let mail = run.split_once('@').is_some_and(|(name, host)| {
        !name.is_empty()
            && host
                .split_once('.')
                .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())
    });
    (web || mail).then(|| {
        Hit::new(
            end,
            pick(text.language, ["odkaz", "odkaz", "link"]).to_owned(),
        )
    })
}

/// Any other character that Unicode counts as a number.
fn number_sign(text: &Text, i: usize) -> Option<Hit> {
    let Some(Kind::Sign(sign)) = text.kind(i) else {
        return None;
    };
    if !sign.is_numeric() {
        return None;
    }
    // First character, last character, value of the first.
    const RUNS: [(char, char, u32); 16] = [
        ('₀', '₉', 0),
        ('Ⅰ', 'Ⅻ', 1),
        ('ⅰ', 'ⅻ', 1),
        ('①', '⑳', 1),
        ('⑴', '⒇', 1),
        ('⒈', '⒛', 1),
        ('❶', '❿', 1),
        ('➀', '➉', 1),
        ('➊', '➓', 1),
        ('０', '９', 0),
        ('٠', '٩', 0),
        ('۰', '۹', 0),
        ('०', '९', 0),
        ('০', '৯', 0),
        ('๐', '๙', 0),
        ('⓪', '⓪', 0),
    ];
    let run = RUNS
        .iter()
        .find(|(first, last, _)| (*first..=*last).contains(&sign));
    let value = match (run, sign) {
        (Some((first, _, value)), _) => Some(sign as u32 - *first as u32 + value),
        // Mathematical digits: five alphabets of ten.
        (_, '\u{1D7CE}'..='\u{1D7FF}') => Some((sign as u32 - 0x1D7CE) % 10),
        _ => None,
    };
    Some(Hit::new(
        i + 1,
        match value {
            Some(value) => words::counting(text.language, u64::from(value)),
            // A number nobody here can read is still announced.
            None => pick(text.language, ["číslo", "číslo", "number"]).to_owned(),
        },
    ))
}

/// Signs and emoji without a rule are skipped. Punctuation and unknown characters are kept.
pub fn is_silent(sign: char) -> bool {
    matches!(
        sign,
        '#' | '$' | '%' | '&' | '*' | '+' | '/' | '<' | '=' | '>' | '@' | '\\' | '^' | '_' | '`'
            | '{' | '|' | '}' | '~' | '¢'..='©' | '¬'..='´' | '¶' | '·' | '¸' | '×' | '÷'
            | '⁰'..='₎' | '\u{20A0}'..='\u{20CF}' | '\u{20D0}'..='\u{20FF}' | '\u{2100}'..='\u{2BFF}'
            | '\u{200D}' | '\u{FE00}'..='\u{FE0F}' | '\u{1F000}'..='\u{1FAFF}'
            | '\u{E0020}'..='\u{E007F}'
    )
}

fn silent(text: &Text, i: usize) -> Option<Hit> {
    match text.kind(i) {
        Some(Kind::Sign(sign)) if is_silent(sign) => Some(Hit::new(i + 1, String::new())),
        _ => None,
    }
}
