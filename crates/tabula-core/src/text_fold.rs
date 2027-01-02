// SPDX-License-Identifier: MIT OR Apache-2.0
//! Text as the mobile apps clean, fold and cut it. They count and compare characters as the user sees them; so does this.

use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};
use unicode_segmentation::UnicodeSegmentation;

use crate::schedule::is_space;

/// The composed form, so that equal names are one name.
pub(crate) fn nfc(text: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(text)
        .into_owned()
}

/// White space on one line: `is_space` without line breaks.
pub(crate) fn is_blank(character: char) -> bool {
    let is_break = matches!(character, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}');
    is_space(character) && !is_break
}

/// Lower case, without accents, trimmed: "Štvrtok" is "stvrtok", "Środa" is "sroda".
pub(crate) fn fold(text: &str) -> String {
    let letter = |character| match character {
        'ł' => 'l',
        'đ' => 'd',
        'ı' => 'i',
        'ø' => 'o',
        other => other,
    };
    let folded: String = without_marks(text).chars().map(letter).collect();
    folded.trim_matches(is_space).to_owned()
}

/// Marks go from Latin, Greek and Cyrillic letters only: "ガ" keeps its own.
fn without_marks(text: &str) -> String {
    // Through upper case, so that "ß" and ligatures become two letters. "ı" has no other case here.
    let parts = text
        .split('ı')
        .map(|part| part.to_uppercase().to_lowercase());
    let folded = parts.collect::<Vec<_>>().join("ı");
    let folded = folded.replace('ς', "σ").replace('ß', "ss");
    if folded.is_ascii() {
        return folded;
    }
    let mut plain = String::with_capacity(folded.len());
    let decomposed = DecomposingNormalizerBorrowed::new_nfd().normalize(&folded);
    for character in decomposed.chars() {
        let is_mark = matches!(character, '\u{300}'..='\u{36F}' | '\u{483}'..='\u{487}');
        if !(is_mark && plain.ends_with(|last| last < '\u{2000}')) {
            plain.push(character);
        }
    }
    nfc(&plain)
}

/// The parts between characters whose first code point is a separator. A mark belongs to the letter before it.
pub(crate) fn parts(text: &str, is_separator: impl Fn(char) -> bool) -> Vec<&str> {
    let (mut parts, mut start) = (Vec::new(), None);
    for (index, character) in text.grapheme_indices(true) {
        let separates = character.chars().next().is_some_and(&is_separator);
        match (separates, start) {
            (true, Some(from)) => {
                parts.push(&text[from..index]);
                start = None;
            }
            (false, None) => start = Some(index),
            _ => {}
        }
    }
    parts.extend(start.map(|from| &text[from..]));
    parts
}

/// The characters that a user counts.
pub(crate) fn characters(text: &str) -> Vec<&str> {
    text.graphemes(true).collect()
}

/// Longest name, title or room, in code points.
pub(crate) const MAX_NAME: usize = 100;
/// Of a text that becomes a name, so much is looked at.
const MAX_TEXT: usize = 4_000;

/// One line of at most [`MAX_NAME`] code points, without control and direction characters, runs of white space as one
/// space, composed.
pub(crate) fn clean_line(text: &str) -> String {
    let long = limited(text, MAX_TEXT);
    let line = nfc(&parts(&long, char::is_whitespace).join(" "));
    limited(&line, MAX_NAME).trim_matches(is_blank).to_owned()
}

/// Allowed characters only, cut between characters.
fn limited(text: &str, limit: usize) -> String {
    let is_allowed = |character: &char| {
        let code = u32::from(*character);
        !matches!(code, 0..=0x1F | 0x7F..=0x9F | 0x202A..=0x202E | 0x2066..=0x2069 | 0xFFF9..=0xFFFB | 0xFDD0..=0xFDEF)
            && code & 0xFFFE != 0xFFFE
    };
    let line = |character| match character {
        '\t' | '\n' | '\r' | '\u{2028}' | '\u{2029}' => ' ',
        other => other,
    };
    // Enough to cut the right number, however long the text is.
    let allowed = text.chars().map(line).filter(is_allowed);
    let text: String = allowed.take(limit * 8).collect();
    let mut count = 0;
    let fits = |character: &&str| {
        count += character.chars().count();
        count <= limit
    };
    text.graphemes(true).take_while(fits).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_folded_and_cleaned_as_on_mobile() {
        for (text, folded) in [
            (" Štvrtok ", "stvrtok"),
            ("Środa", "sroda"),
            ("Łódź", "lodz"),
            ("Straße", "strasse"),
            ("ﬁnal", "final"),
            ("Ｉ", "ｉ"),
            ("İstanbul", "istanbul"),
            ("ガ", "ガ"),
            ("іспит", "іспит"),
        ] {
            assert_eq!(fold(text), folded, "{text}");
        }
        assert_eq!(clean_line("a\u{202E}\tb\r\n  c\u{A0}"), "a b c");
        assert_eq!(clean_line("Cafe\u{301}"), "Café");
        assert_eq!(clean_line(&"é".repeat(500)).chars().count(), 100);
        assert_eq!(
            parts("a, b\u{301}", |c| c == ',' || c == ' '),
            ["a", "b\u{301}"]
        );
    }
}
