// SPDX-License-Identifier: AGPL-3.0-only
//! Which words are checked at all, and which the student has accepted.

use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    Latin,
    Cyrillic,
    /// Japanese and Chinese, for which there is no dictionary.
    Other,
}

pub fn script_of_language(language: &str) -> Script {
    match language {
        "uk" | "sr" => Script::Cyrillic,
        "ja" | "zh-Hans" => Script::Other,
        _ => Script::Latin,
    }
}

/// `None`: not a word to check, because it has a digit, no letter at all, or letters of two scripts.
pub fn script(word: &str) -> Option<Script> {
    let of = |letter: char| match letter {
        'A'..='Z' | 'a'..='z' | 'ª' | 'º' | '\u{C0}'..='\u{24F}' | '\u{1E00}'..='\u{1EFF}' => {
            Script::Latin
        }
        '\u{400}'..='\u{52F}' => Script::Cyrillic,
        _ => Script::Other,
    };
    if word.contains(char::is_numeric) {
        return None;
    }
    let mut scripts = word.chars().filter(|c| c.is_alphabetic()).map(of);
    let first = scripts.next()?;
    scripts.all(|next| next == first).then_some(first)
}

/// The student's own words in the languages of a note (DATA_MODEL §3.5a), or the ones to ignore.
#[derive(Default)]
pub struct Accepted {
    words: HashSet<String>,
    /// In capitals.
    shouted: HashSet<String>,
}

impl Accepted {
    pub fn add(&mut self, word: &str) {
        self.shouted.insert(word.to_uppercase());
        self.words.insert(word.to_owned());
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    /// A word in small letters also counts with a capital and in capitals; one with capitals only as it is and in capitals.
    pub fn has(&self, word: &str) -> bool {
        if self.words.is_empty() {
            return false;
        }
        let lower = word.to_lowercase();
        let mut letters = lower.chars();
        let title = letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect::<String>());
        self.words.contains(word)
            || (title.as_deref() == Some(word) && self.words.contains(&lower))
            || (word == word.to_uppercase() && self.shouted.contains(word))
    }
}

impl<'a> FromIterator<&'a str> for Accepted {
    fn from_iter<T: IntoIterator<Item = &'a str>>(words: T) -> Self {
        let mut accepted = Accepted::default();
        words.into_iter().for_each(|word| accepted.add(word));
        accepted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_words_count_as_the_data_model_says() {
        let own: Accepted = ["fyzikárka", "Štúr", "NaCl", ""].into_iter().collect();
        for word in [
            "fyzikárka",
            "Fyzikárka",
            "FYZIKÁRKA",
            "Štúr",
            "ŠTÚR",
            "NaCl",
            "NACL",
        ] {
            assert!(own.has(word), "{word}");
        }
        for word in ["fyziKárka", "štúr", "nacl", "Nacl", "fyzikár"] {
            assert!(!own.has(word), "{word}");
        }
        assert!(!Accepted::default().has(""));
    }

    #[test]
    fn a_word_has_one_script_or_is_not_checked() {
        for (word, expected) in [
            ("škola", Some(Script::Latin)),
            ("Đorđe", Some(Script::Latin)),
            ("l'école", Some(Script::Latin)),
            ("школа", Some(Script::Cyrillic)),
            ("がっこう", Some(Script::Other)),
            ("Ωmega", None),
            ("шkola", None),
            ("H2O", None),
            ("m²", None),
            ("2026", None),
            ("…", None),
            ("", None),
        ] {
            assert_eq!(script(word), expected, "{word}");
        }
    }
}
