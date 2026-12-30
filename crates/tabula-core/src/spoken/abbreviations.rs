// SPDX-License-Identifier: MIT OR Apache-2.0
//! Abbreviations and their full words.

use super::Language::{self, Czech, English, Slovak};
use super::nouns::{self, Case};
use super::rules::{self, Hit};
use super::text::{Kind, Text};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    /// Anywhere; its full stop never ends a sentence.
    Always,
    /// Its full stop ends the sentence when a capital letter follows.
    CanEnd,
    /// Only before a number.
    Number,
    /// Only before a number: a listed noun that takes its case from the preposition.
    Noun,
    /// Only beside a number.
    Era,
    /// Only directly behind a number, and it may end the sentence.
    HalfDay,
    /// "tzv.": takes the ending of the next adjective.
    SoCalled,
    /// "p.": Mr or Mrs, by the surname.
    Person,
}
use Use::{Always, CanEnd, Era, HalfDay, Noun, Number, Person, SoCalled};

/// In the abbreviation a space may also be missing; `_` is a space that must be there.
type Entry = (&'static str, &'static str, Use);

const SK: &[Entry] = &[
    ("napr.", "napríklad", Always),
    ("atď.", "a tak ďalej", CanEnd),
    ("t. j.", "to jest", Always),
    ("tj.", "to jest", Always),
    ("tzv.", "", SoCalled),
    ("tzn.", "to znamená", Always),
    ("č.", "číslo", Noun),
    ("s.", "strana", Noun),
    ("str.", "strana", Noun),
    ("kap.", "kapitola", Noun),
    ("obr.", "obrázok", Noun),
    ("tab.", "tabuľka", Noun),
    ("cv.", "cvičenie", Noun),
    ("ods.", "odsek", Noun),
    ("cca", "cirka", Always),
    ("cca.", "cirka", Always),
    ("resp.", "respektíve", Always),
    ("a pod.", "a podobne", CanEnd),
    ("a_i.", "a iné", CanEnd),
    ("aj.", "a iné", CanEnd),
    ("tis.", "tisíc", Always),
    ("mil.", "miliónov", Always),
    ("mld.", "miliárd", Always),
    ("pr. n. l.", "pred naším letopočtom", CanEnd),
    ("n. l.", "nášho letopočtu", CanEnd),
    ("sv.", "svätý", Always),
    ("p.", "pán pani", Person),
    ("prof.", "profesor", Always),
    ("mj.", "medzi iným", Always),
    ("popr.", "poprípade", Always),
];

const CS: &[Entry] = &[
    ("např.", "například", Always),
    ("atd.", "a tak dále", CanEnd),
    ("t. j.", "to jest", Always),
    ("tj.", "to jest", Always),
    ("tzv.", "", SoCalled),
    ("tzn.", "to znamená", Always),
    ("č.", "číslo", Noun),
    ("s.", "strana", Noun),
    ("str.", "strana", Noun),
    ("kap.", "kapitola", Noun),
    ("obr.", "obrázek", Noun),
    ("tab.", "tabulka", Noun),
    ("cv.", "cvičení", Noun),
    ("ods.", "odstavec", Noun),
    ("odst.", "odstavec", Noun),
    ("cca", "cirka", Always),
    ("cca.", "cirka", Always),
    ("resp.", "respektive", Always),
    ("a pod.", "a podobně", CanEnd),
    ("a_j.", "a jiné", CanEnd),
    ("aj.", "a jiné", CanEnd),
    ("tis.", "tisíc", Always),
    ("mil.", "milionů", Always),
    ("mld.", "miliard", Always),
    ("př. n. l.", "před naším letopočtem", CanEnd),
    ("n. l.", "našeho letopočtu", CanEnd),
    ("sv.", "svatý", Always),
    ("p.", "pan paní", Person),
    ("prof.", "profesor", Always),
    ("mj.", "mimo jiné", Always),
    ("popř.", "popřípadě", Always),
];

const EN: &[Entry] = &[
    ("e.g.", "for example", Always),
    ("i.e.", "that is", Always),
    ("etc.", "et cetera", CanEnd),
    ("etc", "et cetera", Always),
    ("approx.", "approximately", Always),
    ("No.", "number", Number),
    ("Mr", "mister", Always),
    ("Mr.", "mister", Always),
    ("Mrs", "missis", Always),
    ("Mrs.", "missis", Always),
    ("Dr", "doctor", Always),
    ("Dr.", "doctor", Always),
    ("vs", "versus", Always),
    ("vs.", "versus", Always),
    ("p.", "page", Number),
    ("pp.", "pages", Number),
    ("ch.", "chapter", Number),
    ("fig.", "figure", Number),
    ("BC", "B C", Era),
    ("AD", "A D", Era),
    ("am", "A M", HalfDay),
    ("pm", "P M", HalfDay),
    ("a.m.", "A M", HalfDay),
    ("p.m.", "P M", HalfDay),
];

/// Written as they are, but their full stop ends no sentence.
pub const NO_END: [&str; 25] = [
    "ing", "mgr", "bc", "dr", "mudr", "rndr", "phdr", "judr", "paeddr", "doc", "prof", "ul", "nám",
    "st", "min", "max", "r", "tel", "tzn", "sv", "stol", "stor", "prim", "vyd", "pol",
];

/// The token behind the abbreviation, if it stands at `i`.
fn end_of(text: &Text, i: usize, abbreviation: &str) -> Option<usize> {
    let start = text.tokens[i].start;
    let mut rest = text.text[start..].chars().peekable();
    let mut position = start;
    let mut first = true;
    for expected in abbreviation.chars() {
        let gap = matches!(rest.peek(), Some(' ' | '\u{A0}' | '\u{202F}'));
        match expected {
            ' ' if !gap => continue,
            ' ' | '_' if gap => position += rest.next()?.len_utf8(),
            '_' => return None,
            _ => {
                let found = rest.next()?;
                let same = found == expected
                    || (first && found.to_lowercase().eq(expected.to_lowercase()));
                if !same {
                    return None;
                }
                position += found.len_utf8();
            }
        }
        first = false;
    }
    (i..text.tokens.len())
        .take_while(|&j| text.tokens[j].end <= position)
        .find(|&j| text.tokens[j].end == position)
        .map(|j| j + 1)
}

pub fn hit(text: &Text, i: usize) -> Option<Hit> {
    let entries = match text.language {
        Slovak => SK,
        Czech => CS,
        English => EN,
    };
    let mut best: Option<Hit> = None;
    for (abbreviation, words, usage) in entries {
        let Some(end) = end_of(text, i, abbreviation) else {
            continue;
        };
        if best.as_ref().is_some_and(|best| best.end >= end) {
            continue;
        }
        if let Some(mut say) = expand(text, i, end, words, *usage) {
            if !matches!(usage, Era | HalfDay) && text.is_capitalised(i) {
                say = rules::capitalise(&say);
            }
            best = Some(Hit {
                end,
                say,
                stop: *usage == CanEnd || (*usage == HalfDay && abbreviation.ends_with('.')),
            });
        }
    }
    best
}

fn expand(text: &Text, i: usize, end: usize, words: &str, usage: Use) -> Option<String> {
    let language = text.language;
    let next = text.skip_gap(end);
    let number = text.digits(next).is_some() || rules::small_roman(text, next).is_some();
    match usage {
        Always | CanEnd => Some(words.to_owned()),
        Number => number.then(|| words.to_owned()),
        Noun if number => {
            let case = case_at(text, i, 3);
            // "s. 12–18": pages.
            let plural = text.digits(next).is_some() && !rules::is_code_number(text, next) && {
                let dash = text.skip_gap(next + 1);
                text.is_dash(dash) && text.digits(text.skip_gap(dash + 1)).is_some()
            };
            nouns::noun_form(language, words, case, plural)
        }
        Noun => None,
        Era => {
            let beside = i.checked_sub(2).and_then(|i| text.digits(i)).is_some();
            (number || beside).then(|| words.to_owned())
        }
        HalfDay => {
            let behind = i > 0 && text.digits(text.skip_back(i)).is_some();
            behind.then(|| words.to_owned())
        }
        SoCalled => Some(so_called(language, &text.lower(next))),
        Person => {
            let surname = text.is_capitalised(next).then(|| text.lower(next))?;
            let (man, woman) = words.split_once(' ')?;
            let is_woman = surname.ends_with('á') || surname.ends_with("ovej");
            Some(if is_woman { woman } else { man }.to_owned())
        }
    }
}

/// The case of a noun written as an abbreviation at `i`: from the preposition or verb before it,
/// or from the part named before it: "podľa § 5 ods. 2", "prečítaj s. 5 a kap. 3".
fn case_at(text: &Text, i: usize, depth: usize) -> Case {
    // Beginnings of verbs that ask for an accusative.
    const SLOVAK: [&str; 16] = [
        "prečíta",
        "čítaj",
        "pozr",
        "otvor",
        "vyrieš",
        "rieš",
        "urob",
        "vypracuj",
        "napíš",
        "nauč",
        "zopakuj",
        "vypočíta",
        "doplň",
        "preštud",
        "precvič",
        "viď",
    ];
    const CZECH: [&str; 16] = [
        "přečt",
        "přečíst",
        "čtěte",
        "otevř",
        "vyřeš",
        "řeš",
        "uděl",
        "vypracuj",
        "napiš",
        "nauč",
        "zopak",
        "vypočít",
        "doplň",
        "prostud",
        "procvič",
        "viz",
    ];
    let Some((mut word, dotted)) = text.previous_word(i) else {
        // "s. 5, kap. 3" and "§ 5 ods. 2"
        let Some(back) = i.checked_sub(1).map(|_| text.skip_back(i)) else {
            return Case::Nominative;
        };
        let number = if text.is(back, ',') {
            back.saturating_sub(1)
        } else {
            back
        };
        return case_of_part(text, number, depth);
    };
    if dotted {
        return Case::Nominative;
    }
    let mut lower = text.lower(word);
    if matches!(lower.as_str(), "a" | "i" | "aj") && word > 0 {
        return case_of_part(text, text.skip_back(word), depth);
    }
    // "prečítaj si"
    if matches!(lower.as_str(), "si" | "sa" | "se")
        && let Some((verb, false)) = text.previous_word(word)
    {
        word = verb;
        lower = text.lower(word);
    }
    if let [case, ..] = nouns::governed(text.language, &lower) {
        return *case;
    }
    let verbs: &[&str] = match text.language {
        Slovak => &SLOVAK,
        _ => &CZECH,
    };
    match verbs.iter().any(|verb| lower.starts_with(verb)) {
        true => Case::Accusative,
        false => Case::Nominative,
    }
}

/// The case of the part whose number stands at `number`: "§ 5", "s. 5".
fn case_of_part(text: &Text, number: usize, depth: usize) -> Case {
    if depth == 0 || number == 0 || text.digits(number).is_none() {
        return Case::Nominative;
    }
    let sign = text.skip_back(number);
    if text.is(sign, '§') {
        return case_at(text, sign, depth - 1);
    }
    match text.previous_word(number) {
        Some((word, true)) => case_at(text, word, depth - 1),
        _ => Case::Nominative,
    }
}

/// "takzvaný" with the ending of the adjective behind it; otherwise as it is.
fn so_called(language: Language, next: &str) -> String {
    const SLOVAK: [&str; 11] = [
        "ého", "ému", "ými", "ých", "ým", "ej", "ou", "om", "ú", "á", "é",
    ];
    const CZECH: [&str; 9] = ["ého", "ému", "ými", "ých", "ým", "ém", "ou", "á", "é"];
    let (stem, endings) = match language {
        Slovak => ("takzvan", &SLOVAK[..]),
        _ => ("takzvan", &CZECH[..]),
    };
    let ending = endings.iter().find(|ending| next.ends_with(**ending));
    format!("{stem}{}", ending.unwrap_or(&"ý"))
}

/// "§" before a number.
pub fn paragraph(text: &Text, i: usize) -> Option<Hit> {
    let next = text.skip_gap(i + 1);
    let number = text.is(i, '§') && text.kind(next) == Some(Kind::Digits);
    number.then(|| Hit {
        end: i + 1,
        say: match text.language {
            English => "section".to_owned(),
            language => nouns::noun_form(language, "paragraf", case_at(text, i, 3), false)
                .unwrap_or_default(),
        },
        stop: false,
    })
}
