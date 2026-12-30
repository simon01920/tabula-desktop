// SPDX-License-Identifier: MIT OR Apache-2.0
//! The text cut into tokens, and the questions the rules ask about neighbours.
//! Every look around is bounded, so that a whole text costs linear time.

use super::Language;
use super::rules::is_silent;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Letters.
    Word,
    /// The digits 0 to 9.
    Digits,
    Space,
    /// Any other character, alone.
    Sign(char),
}

#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}

/// Longer words are in no list; this keeps the look around cheap.
const LONGEST_WORD: usize = 40;

pub struct Text<'t> {
    pub text: &'t str,
    pub tokens: Vec<Token>,
    pub language: Language,
}

fn kind(c: char, previous: Option<Kind>) -> Kind {
    if c.is_ascii_digit() {
        Kind::Digits
    } else if c.is_whitespace() {
        Kind::Space
    } else if c.is_numeric() {
        // Before the test for letters: Unicode counts "Ⅳ" as both.
        Kind::Sign(c)
    } else if c.is_alphabetic()
        // Accents and joiners belong to the letter before them.
        || (previous == Some(Kind::Word) && matches!(c, '\u{300}'..='\u{36F}' | '\u{200C}' | '\u{200D}'))
    {
        Kind::Word
    } else {
        Kind::Sign(c)
    }
}

impl<'t> Text<'t> {
    pub fn new(text: &'t str, language: Language) -> Self {
        let mut tokens: Vec<Token> = Vec::new();
        for (start, c) in text.char_indices() {
            let end = start + c.len_utf8();
            let kind = kind(c, tokens.last().map(|token| token.kind));
            match tokens.last_mut() {
                Some(last) if last.kind == kind && !matches!(kind, Kind::Sign(_)) => last.end = end,
                _ => tokens.push(Token { kind, start, end }),
            }
        }
        Text {
            text,
            tokens,
            language,
        }
    }

    pub fn kind(&self, i: usize) -> Option<Kind> {
        self.tokens.get(i).map(|token| token.kind)
    }

    /// The kind of the token before `i`.
    pub fn before(&self, i: usize) -> Option<Kind> {
        i.checked_sub(1).and_then(|i| self.kind(i))
    }

    /// The text of token `i`; empty behind the end.
    pub fn at(&self, i: usize) -> &'t str {
        self.tokens
            .get(i)
            .map_or("", |token| &self.text[token.start..token.end])
    }

    pub fn is(&self, i: usize, sign: char) -> bool {
        self.kind(i) == Some(Kind::Sign(sign))
    }

    pub fn word(&self, i: usize) -> Option<&'t str> {
        (self.kind(i) == Some(Kind::Word)).then(|| self.at(i))
    }

    pub fn digits(&self, i: usize) -> Option<&'t str> {
        (self.kind(i) == Some(Kind::Digits)).then(|| self.at(i))
    }

    /// A word in small letters; empty for another token and for a very long word.
    pub fn lower(&self, i: usize) -> String {
        match self.word(i) {
            Some(word) if word.len() <= LONGEST_WORD => word.to_lowercase(),
            _ => String::new(),
        }
    }

    /// One space, also a non-breaking or thin one, that is not a line break.
    pub fn is_gap(&self, i: usize) -> bool {
        self.kind(i) == Some(Kind::Space)
            && matches!(self.at(i), " " | "\u{A0}" | "\u{202F}" | "\u{2009}")
    }

    /// Behind one optional space.
    pub fn skip_gap(&self, i: usize) -> usize {
        i + usize::from(self.is_gap(i))
    }

    pub fn is_dash(&self, i: usize) -> bool {
        matches!(self.kind(i), Some(Kind::Sign('-' | '–' | '−')))
    }

    /// The word directly before `i`, with one space between, and whether it had a full stop.
    pub fn previous_word(&self, i: usize) -> Option<(usize, bool)> {
        let mut i = i.checked_sub(1)?;
        if self.is_gap(i) {
            i = i.checked_sub(1)?;
        }
        let dotted = self.is(i, '.');
        if dotted {
            i = i.checked_sub(1)?;
        }
        // The "s" of "it's" is no word.
        let cut = matches!(self.before(i), Some(Kind::Sign('\'' | '’')));
        self.word(i).filter(|_| !cut).map(|_| (i, dotted))
    }

    /// The word directly before `i` in small letters, if no full stop is between.
    pub fn previous_lower(&self, i: usize) -> String {
        match self.previous_word(i) {
            Some((word, false)) => self.lower(word),
            _ => String::new(),
        }
    }

    /// The next sign or word before `i`, without spaces.
    pub fn visible_before(&self, i: usize) -> Option<Kind> {
        match self.before(i)? {
            Kind::Space => self.before(i - 1),
            kind => Some(kind),
        }
    }

    pub fn visible_after(&self, i: usize) -> Option<Kind> {
        match self.kind(i)? {
            Kind::Space => self.kind(i + 1),
            kind => Some(kind),
        }
    }

    pub fn starts_block(&self, i: usize) -> bool {
        i == 0 || (i == 1 && self.kind(0) == Some(Kind::Space))
    }

    pub fn single_letter(&self, i: usize) -> Option<char> {
        let mut letters = self.word(i)?.chars();
        letters.next().filter(|_| letters.next().is_none())
    }

    pub fn is_capitalised(&self, i: usize) -> bool {
        self.word(i)
            .and_then(|word| word.chars().next())
            .is_some_and(char::is_uppercase)
    }

    /// Whether a sentence that has its full stop before `i` ends there.
    /// `numbers`: a number may start the next sentence.
    pub fn sentence_ends(&self, mut i: usize, numbers: bool) -> bool {
        while self.is_closer(i) {
            i += 1;
        }
        if i >= self.tokens.len() {
            return true;
        }
        if self.kind(i) != Some(Kind::Space) {
            return false;
        }
        i += 1;
        // A few emoji may stand before the next sentence.
        for _ in 0..4 {
            if matches!(self.kind(i), Some(Kind::Sign(sign)) if is_silent(sign)) {
                i = self.skip_gap(i + 1);
            }
        }
        // One quotation mark or bracket, or a dash with its space.
        if matches!(
            self.kind(i),
            Some(Kind::Sign(
                '„' | '“' | '"' | '«' | '»' | '(' | '[' | '‚' | '‘' | '\''
            ))
        ) {
            i += 1;
        } else if self.is_dash(i) && self.is_gap(i + 1) {
            i += 2;
        }
        i >= self.tokens.len()
            || self.is_capitalised(i)
            || (numbers && self.kind(i) == Some(Kind::Digits))
    }

    /// A quotation mark or bracket that closes.
    pub fn is_closer(&self, i: usize) -> bool {
        matches!(
            self.kind(i),
            Some(Kind::Sign(
                '"' | '“' | '”' | '»' | '«' | ')' | ']' | '\'' | '’' | '‘'
            ))
        )
    }
}
