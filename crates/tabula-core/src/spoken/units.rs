// SPDX-License-Identifier: MIT OR Apache-2.0
//! Units and currencies as words.

use super::Language::{self, Czech, English, Slovak};
use super::nouns::Gender::{self, Feminine, Masculine, Neuter};
use super::text::{Kind, Text};

/// Forms: for 1, for 2 to 4, for 0 and from 5, after a decimal. English: singular, plural.
struct Base {
    gender: Gender,
    sk: [&'static str; 4],
    cs: [&'static str; 4],
    en: [&'static str; 2],
}

const fn base(
    gender: Gender,
    sk: [&'static str; 4],
    cs: [&'static str; 4],
    en: [&'static str; 2],
) -> Base {
    Base { gender, sk, cs, en }
}

#[rustfmt::skip]
mod table {
    use super::*;
    pub const METRE: Base = base(Masculine, ["meter", "metre", "metrov", "metra"], ["metr", "metry", "metrů", "metru"], ["metre", "metres"]);
    pub const GRAM: Base = base(Masculine, ["gram", "gramy", "gramov", "gramu"], ["gram", "gramy", "gramů", "gramu"], ["gram", "grams"]);
    pub const LITRE: Base = base(Masculine, ["liter", "litre", "litrov", "litra"], ["litr", "litry", "litrů", "litru"], ["litre", "litres"]);
    pub const TONNE: Base = base(Feminine, ["tona", "tony", "ton", "tony"], ["tuna", "tuny", "tun", "tuny"], ["tonne", "tonnes"]);
    pub const SECOND: Base = base(Feminine, ["sekunda", "sekundy", "sekúnd", "sekundy"], ["sekunda", "sekundy", "sekund", "sekundy"], ["second", "seconds"]);
    pub const MINUTE: Base = base(Feminine, ["minúta", "minúty", "minút", "minúty"], ["minuta", "minuty", "minut", "minuty"], ["minute", "minutes"]);
    pub const HOUR: Base = base(Feminine, ["hodina", "hodiny", "hodín", "hodiny"], ["hodina", "hodiny", "hodin", "hodiny"], ["hour", "hours"]);
    pub const DEGREE: Base = base(Masculine, ["stupeň", "stupne", "stupňov", "stupňa"], ["stupeň", "stupně", "stupňů", "stupně"], ["degree", "degrees"]);
    pub const NEWTON: Base = base(Masculine, ["newton", "newtony", "newtonov", "newtonu"], ["newton", "newtony", "newtonů", "newtonu"], ["newton", "newtons"]);
    pub const JOULE: Base = base(Masculine, ["joule", "jouly", "joulov", "joulu"], ["joule", "jouly", "joulů", "joulu"], ["joule", "joules"]);
    pub const WATT: Base = base(Masculine, ["watt", "watty", "wattov", "wattu"], ["watt", "watty", "wattů", "wattu"], ["watt", "watts"]);
    pub const VOLT: Base = base(Masculine, ["volt", "volty", "voltov", "voltu"], ["volt", "volty", "voltů", "voltu"], ["volt", "volts"]);
    pub const AMPERE: Base = base(Masculine, ["ampér", "ampéry", "ampérov", "ampéra"], ["ampér", "ampéry", "ampérů", "ampéru"], ["ampere", "amperes"]);
    pub const HERTZ: Base = base(Masculine, ["hertz", "hertze", "hertzov", "hertza"], ["hertz", "hertze", "hertzů", "hertzu"], ["hertz", "hertz"]);
    pub const PASCAL: Base = base(Masculine, ["pascal", "pascaly", "pascalov", "pascalu"], ["pascal", "pascaly", "pascalů", "pascalu"], ["pascal", "pascals"]);
    pub const MOLE: Base = base(Masculine, ["mol", "moly", "molov", "molu"], ["mol", "moly", "molů", "molu"], ["mole", "moles"]);
    pub const PERCENT: Base = base(Neuter, ["percento", "percentá", "percent", "percenta"], ["procento", "procenta", "procent", "procenta"], ["per cent", "per cent"]);
    pub const EURO: Base = base(Neuter, ["euro", "eurá", "eur", "eura"], ["euro", "eura", "eur", "eura"], ["euro", "euros"]);
    pub const CROWN: Base = base(Feminine, ["koruna", "koruny", "korún", "koruny"], ["koruna", "koruny", "korun", "koruny"], ["crown", "crowns"]);
    pub const DOLLAR: Base = base(Masculine, ["dolár", "doláre", "dolárov", "dolára"], ["dolar", "dolary", "dolarů", "dolaru"], ["dollar", "dollars"]);
    pub const POUND: Base = base(Feminine, ["libra", "libry", "libier", "libry"], ["libra", "libry", "liber", "libry"], ["pound", "pounds"]);
    pub const CENT: Base = base(Masculine, ["cent", "centy", "centov", "centu"], ["cent", "centy", "centů", "centu"], ["cent", "cents"]);
    pub const HALER: Base = base(Masculine, ["halier", "haliere", "halierov", "haliera"], ["haléř", "haléře", "haléřů", "haléře"], ["heller", "hellers"]);
    pub const PENNY: Base = base(Feminine, ["penca", "pence", "pencí", "pence"], ["pence", "pence", "pencí", "pence"], ["penny", "pence"]);
    pub const THOUSAND: Base = base(Masculine, ["tisíc", "tisíc", "tisíc", "tisíca"], ["tisíc", "tisíce", "tisíc", "tisíce"], ["thousand", "thousand"]);
    pub const MILLION: Base = base(Masculine, ["milión", "milióny", "miliónov", "milióna"], ["milion", "miliony", "milionů", "milionu"], ["million", "million"]);
    pub const BILLION: Base = base(Feminine, ["miliarda", "miliardy", "miliárd", "miliardy"], ["miliarda", "miliardy", "miliard", "miliardy"], ["billion", "billion"]);
}
use table::*;

/// Symbol, prefix (Slovak and Czech, English), base.
const SYMBOLS: [(&str, [&str; 2], &Base); 31] = [
    ("mm", ["mili", "milli"], &METRE),
    ("cm", ["centi", "centi"], &METRE),
    ("dm", ["deci", "deci"], &METRE),
    ("m", ["", ""], &METRE),
    ("km", ["kilo", "kilo"], &METRE),
    ("g", ["", ""], &GRAM),
    ("dkg", ["deka", "deca"], &GRAM),
    ("kg", ["kilo", "kilo"], &GRAM),
    ("t", ["", ""], &TONNE),
    ("ml", ["mili", "milli"], &LITRE),
    ("dl", ["deci", "deci"], &LITRE),
    ("l", ["", ""], &LITRE),
    ("s", ["", ""], &SECOND),
    ("min", ["", ""], &MINUTE),
    ("h", ["", ""], &HOUR),
    ("hod", ["", ""], &HOUR),
    ("N", ["", ""], &NEWTON),
    ("J", ["", ""], &JOULE),
    ("kJ", ["kilo", "kilo"], &JOULE),
    ("W", ["", ""], &WATT),
    ("kW", ["kilo", "kilo"], &WATT),
    ("V", ["", ""], &VOLT),
    ("A", ["", ""], &AMPERE),
    ("Hz", ["", ""], &HERTZ),
    ("Pa", ["", ""], &PASCAL),
    ("kPa", ["kilo", "kilo"], &PASCAL),
    ("mol", ["", ""], &MOLE),
    ("Kč", ["", ""], &CROWN),
    ("tis", ["", ""], &THOUSAND),
    ("mil", ["", ""], &MILLION),
    ("mld", ["", ""], &BILLION),
];

/// The amount that decides the form of the unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Amount {
    Whole(u64),
    Decimal,
}

pub struct Unit {
    /// The token behind the unit.
    pub end: usize,
    /// The unit was written with a full stop, which belongs to it.
    pub stop: bool,
    prefix: [&'static str; 2],
    base: &'static Base,
    power: u8,
    /// Another unit behind: "za hodinu", "eur".
    tail: Tail,
}

enum Tail {
    None,
    Words([&'static str; 3]),
    /// "5 mil. €"
    Currency(&'static Base),
    /// "kg/m³"
    Per(Box<Unit>),
}

impl Unit {
    fn new(end: usize, base: &'static Base) -> Self {
        Unit {
            end,
            stop: false,
            prefix: ["", ""],
            base,
            power: 1,
            tail: Tail::None,
        }
    }

    pub fn gender(&self) -> Gender {
        self.base.gender
    }

    pub fn is_percent(&self) -> bool {
        self.base.en[0] == PERCENT.en[0]
    }

    pub fn is_scale(&self) -> bool {
        matches!(self.base.en[0], "thousand" | "million" | "billion")
    }

    /// The hundredth part of a currency.
    pub fn small_change(&self) -> Option<Unit> {
        let base = match self.base.en[0] {
            "euro" | "dollar" => &CENT,
            "crown" => &HALER,
            "pound" => &PENNY,
            _ => return None,
        };
        Some(Unit::new(self.end, base))
    }

    pub fn say(&self, language: Language, amount: Amount) -> String {
        let form = match amount {
            Amount::Whole(1) => 0,
            Amount::Whole(2..=4) => 1,
            Amount::Whole(_) => 2,
            Amount::Decimal => 3,
        };
        let word = match language {
            Slovak => format!("{}{}", self.prefix[0], self.base.sk[form]),
            Czech => format!("{}{}", self.prefix[0], self.base.cs[form]),
            English => format!("{}{}", self.prefix[1], self.base.en[form.min(1)]),
        };
        let mut text = match (language, self.power) {
            (_, 1) => word,
            (English, 2) => format!("square {word}"),
            (English, _) => format!("cubic {word}"),
            (Slovak, power) => {
                let stem = if power == 2 { "štvorcov" } else { "kubick" };
                format!("{stem}{} {word}", ["ý", "é", "ých", "ého"][form])
            }
            (_, power) => {
                let (stem, ending) = if power == 2 {
                    ("čtvereční", ["", "", "ch", "ho"][form])
                } else {
                    ("krychlov", ["ý", "é", "ých", "ého"][form])
                };
                format!("{word} {stem}{ending}")
            }
        };
        match &self.tail {
            Tail::None => {}
            Tail::Words(words) => {
                text.push(' ');
                text.push_str(words[language as usize]);
            }
            Tail::Currency(base) => {
                text.push(' ');
                text.push_str(match language {
                    Slovak => base.sk[2],
                    Czech => base.cs[2],
                    English => base.en[1],
                });
            }
            Tail::Per(below) => {
                let time = matches!(below.base.en[0], "second" | "minute" | "hour");
                let per = match language {
                    English => " per ",
                    _ if time || self.small_change().is_some() => " za ",
                    _ => " na ",
                };
                text.push_str(per);
                let mut below_text = below.say(language, Amount::Whole(1));
                // The accusative: "za hodinu".
                if language != English && below.gender() == Feminine && below_text.ends_with('a') {
                    below_text.pop();
                    below_text.push('u');
                }
                text.push_str(&below_text);
            }
        }
        text
    }
}

fn currency(sign: char) -> Option<&'static Base> {
    match sign {
        '€' => Some(&EURO),
        '$' => Some(&DOLLAR),
        '£' => Some(&POUND),
        _ => None,
    }
}

/// The currency sign at `i`, which may also stand before the number.
pub fn currency_at(text: &Text, i: usize) -> Option<Unit> {
    match text.kind(i)? {
        Kind::Sign(sign) => currency(sign).map(|base| Unit::new(i + 1, base)),
        _ => None,
    }
}

/// Whether a word is written like a unit.
pub fn is_symbol(word: &str) -> bool {
    SYMBOLS.iter().any(|(known, ..)| *known == word)
}

/// The unit behind a number that ends before token `number_end`, also one over another: "kg/m³".
pub fn unit_after(text: &Text, number_end: usize) -> Option<Unit> {
    single_unit(text, number_end).map(|unit| over(text, unit))
}

/// The unit with the one below the line behind it.
pub fn over(text: &Text, mut unit: Unit) -> Unit {
    if matches!(unit.tail, Tail::None)
        && !unit.stop
        && !unit.is_percent()
        && text.is(unit.end, '/')
        && let Some(below) = word_unit(text, unit.end + 1, false, true)
        && !below.is_scale()
    {
        (unit.end, unit.stop) = (below.end, below.stop);
        unit.tail = Tail::Per(Box::new(below));
    }
    unit
}

fn single_unit(text: &Text, number_end: usize) -> Option<Unit> {
    let i = text.skip_gap(number_end);
    let glued = i == number_end;
    match text.kind(i)? {
        Kind::Sign('%') => Some(Unit::new(i + 1, &PERCENT)),
        Kind::Sign('°') => {
            let celsius = text.at(i + 1) == "C";
            let mut unit = Unit::new(i + 1 + usize::from(celsius), &DEGREE);
            if celsius {
                unit.tail = Tail::Words(["Celzia", "Celsia", "Celsius"]);
            } else if text.word(i + 1).is_some() {
                return None;
            }
            Some(unit)
        }
        Kind::Sign(_) => currency_at(text, i),
        Kind::Word => word_unit(text, i, glued, false),
        _ => None,
    }
}

fn word_unit(text: &Text, i: usize, glued: bool, below: bool) -> Option<Unit> {
    let symbol = text.at(i);
    let &(_, prefix, base) = SYMBOLS.iter().find(|(known, ..)| *known == symbol)?;
    let mut unit = Unit::new(i + 1, base);
    unit.prefix = prefix;
    let stopped = text.is(i + 1, '.');
    match symbol {
        // "10 hod.", "10 min.", "5 tis."; without the full stop a scale needs a currency: "3 mil €".
        "tis" | "mil" | "mld" => {
            unit.end += usize::from(stopped);
            unit.stop = stopped;
            let next = text.skip_gap(unit.end);
            let behind = match text.kind(next) {
                Some(Kind::Sign(sign)) => currency(sign),
                Some(Kind::Word) if text.at(next) == "Kč" => Some(&CROWN),
                _ => None,
            };
            if let Some(base) = behind {
                (unit.end, unit.stop) = (next + 1, false);
                unit.tail = Tail::Currency(base);
            }
            return (stopped || behind.is_some()).then_some(unit);
        }
        "hod" | "min" if stopped => {
            (unit.end, unit.stop) = (i + 2, true);
            return Some(unit);
        }
        // "úloha 5 s riešením": a preposition.
        "s" if !below && !matches!(text.visible_after(i + 1), None | Some(Kind::Sign(_))) => {
            return None;
        }
        // "5A" is a class or a code; "5 A" are amperes.
        "A" if glued => return None,
        _ => {}
    }
    if symbol.ends_with('m') && unit.end == i + 1 {
        unit.power = match (text.kind(i + 1), text.at(i + 1)) {
            (Some(Kind::Sign('²')), _) | (Some(Kind::Digits), "2") => 2,
            (Some(Kind::Sign('³')), _) | (Some(Kind::Digits), "3") => 3,
            (Some(Kind::Digits), _) => return None,
            _ => 1,
        };
        unit.end += usize::from(unit.power > 1);
    }
    // "5 m2a" and "5 kg7" are codes.
    let behind = text.kind(unit.end);
    (!matches!(behind, Some(Kind::Digits)) && !(unit.power > 1 && behind == Some(Kind::Word)))
        .then_some(unit)
}
