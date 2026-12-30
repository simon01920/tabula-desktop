// SPDX-License-Identifier: MIT OR Apache-2.0
//! Text for read-aloud: numbers, dates, units, abbreviations and signs as words, in Slovak, Czech
//! and English, cut into sentences, with a map back to the original characters.
//!
//! [`expand`] is the only way to make a [`Sentence`]. What it speaks contains no character that
//! Unicode counts as a number. The original is never changed.
//!
//! ```
//! use tabula_core::spoken::{Language, expand};
//!
//! let sentences = expand("Odovzdajte do 15. 3. Potom napíšte.", Language::Slovak);
//! assert_eq!(sentences[0].spoken(), "Odovzdajte do pätnásteho marca. ");
//! assert_eq!(sentences[0].range(), 0..20);
//! ```
//!
//! # Rules
//!
//! At each place every class proposes a match and the longest one wins (`rules`). To make a number
//! agree with its noun the rules look at the word list (`nouns`), then at the ending of the next
//! word, then at the preposition. Specification: `docs/specs/READ_ALOUD.md` §9.
//!
//! # Known limits
//!
//! Rules cannot decline a language fully. In doubt every word is kept and a number is never silent.
//!
//! | Case | What is spoken |
//! |---|---|
//! | A noun that is not in the word list and has no clear ending | the counting form: "dva" also for a feminine noun |
//! | "Skončil na 3." at the end | "na tri", although "third" may be meant; "3. Peter" is a heading number |
//! | A numeric date after "pred", "k", "po" | the genitive |
//! | `04/05/2025` in English | the day first |
//! | `602 123 456` without "tel."; `kapitola 5 200 strán` | one number in the millions or thousands |
//! | A unit after a preposition: `s 5 kg` | the form of the unit without the preposition |
//! | `Peter V.`, `Filip V.` | letters: only listed rulers have Roman numbers |
//! | A single capital letter with a full stop: `vitamín C. Potom` | the sentence goes on |
//! | `od V.A. Nováka`: initials that look like a class behind a preposition | a school class |
//! | Czech "století" without a preposition or a word such as "konec" | the nominative |
//! | Persons outside the list without "-ovia", "-telia" | "dva", "tri" |
//! | Ordinals above 100, numbers above 999 999 999 999 | cardinals; digit by digit |
//! | "3-izbový", "90-te" | number and word side by side |
//! | "v 3" | "v tri": words around the number never change |
//! | "sv." | always "svätý", "svatý" |
//! | `10 : 12` with spaces, without a word such as "zápas" | a division |
//! | `2^3`, `2*3`, `$5 million` | the sign is skipped; the currency comes first |
//! | Brackets, charges, "NaCl", foreign words | not treated specially |
mod abbreviations;
mod nouns;
mod rules;
mod text;
mod units;
mod words;

use std::ops::Range;

use rules::Hit;
use text::{Kind, Text};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    Slovak,
    Czech,
    English,
}

/// A piece of the original and what is spoken for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    original: Range<usize>,
    spoken: String,
}

impl Segment {
    /// The place in the original, in UTF-8 bytes. The segments of all sentences cover it without
    /// a gap.
    pub fn original(&self) -> Range<usize> {
        self.original.clone()
    }

    /// Empty for a sign that is skipped.
    pub fn spoken(&self) -> &str {
        &self.spoken
    }
}

/// A sentence to speak. Only [`expand`] makes one, so an engine that accepts only this type never
/// receives a digit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    segments: Vec<Segment>,
    /// The space behind the sentence is a segment of its own.
    space_behind: bool,
}

impl Sentence {
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// Everything the engine receives for this sentence.
    pub fn spoken(&self) -> String {
        self.segments.iter().map(Segment::spoken).collect()
    }

    /// The place to mark on screen, in UTF-8 bytes: without the space behind the sentence.
    pub fn range(&self) -> Range<usize> {
        let marked = self.segments.len() - usize::from(self.space_behind);
        let first = self.segments.first().map_or(0, |s| s.original.start);
        let last = self.segments[..marked]
            .last()
            .map_or(first, |s| s.original.end);
        first..last
    }
}

/// The sentences of one block of a note. `text` has U+FFFC in place of each formula.
/// A block in which nothing is spoken, such as a lone emoji, gives no sentence; no sentence is silent.
/// Linear in the length of the text; no input fails.
pub fn expand(text: &str, language: Language) -> Vec<Sentence> {
    let text = Text::new(text, language);
    let mut writer = Writer::default();
    let mut i = 0;
    // A full stop, question or exclamation mark ended the sentence; closing quotes still belong to it.
    let mut ended = false;
    // The token before this one was spoken as written.
    let mut kept_until = 0;
    while i < text.tokens.len() {
        if ended && !text.is_closer(i) {
            ended = false;
            if text.kind(i) == Some(Kind::Space) {
                writer.end_sentence(&text, i);
                i += 1;
                continue;
            }
        }
        let Some(hit) = rules::best(&text, i) else {
            writer.keep(&text, i);
            ended |= ends_sentence(&text, i, kept_until == i);
            kept_until = i + 1;
            i += 1;
            continue;
        };
        let end = hit.end;
        ended = hit.stop && text.sentence_ends(end, false);
        writer.replace(&text, i, hit, ended);
        i = end;
    }
    writer.finish(&text)
}

/// Whether the mark at `i`, spoken as written, ends the sentence.
fn ends_sentence(text: &Text, i: usize, after_kept: bool) -> bool {
    match text.kind(i) {
        Some(Kind::Sign('.')) => {
            // "J. Novák", "R.U.R.", "Ing. Novák"
            let initial = after_kept
                && i > 0
                && (text.single_letter(i - 1).is_some_and(char::is_uppercase)
                    || abbreviations::NO_END.contains(&text.lower(i - 1).as_str()));
            !initial && text.sentence_ends(i + 1, true)
        }
        Some(Kind::Sign('!' | '?' | '…')) => text.sentence_ends(i + 1, true),
        _ => false,
    }
}

#[derive(Default)]
struct Writer {
    sentences: Vec<Sentence>,
    segments: Vec<Segment>,
    /// Where the running piece without a change began.
    kept: Option<usize>,
    /// The last character spoken in this sentence.
    last: Option<char>,
    has_letter: bool,
}

impl Writer {
    fn keep(&mut self, text: &Text, i: usize) {
        self.kept.get_or_insert(text.tokens[i].start);
        self.last = text.at(i).chars().last().or(self.last);
        self.has_letter |= text.word(i).is_some();
    }

    fn close_kept(&mut self, text: &Text, end: usize) {
        if let Some(start) = self.kept.take()
            && start < end
        {
            self.segments.push(Segment {
                original: start..end,
                spoken: text.text[start..end].to_owned(),
            });
        }
    }

    fn replace(&mut self, text: &Text, i: usize, hit: Hit, ended: bool) {
        let range = text.tokens[i].start..text.tokens[hit.end - 1].end;
        self.close_kept(text, range.start);
        let mut say = hit.say;
        if !self.has_letter && !say.is_empty() {
            say = rules::capitalise(&say);
        }
        self.has_letter |= !say.is_empty();
        // Words that stood together with a digit or sign must not grow into one.
        let glued = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let bracket = matches!(self.last, Some(')' | ']'));
        if (glued(self.last) || bracket) && glued(say.chars().next()) {
            say.insert(0, ' ');
        }
        if ended {
            say.push('.');
        } else if matches!(
            text.kind(hit.end),
            Some(Kind::Word | Kind::Digits | Kind::Sign('(' | '['))
        ) && glued(say.chars().last().or(self.last))
        {
            say.push(' ');
        }
        self.last = say.chars().last().or(self.last);
        self.segments.push(Segment {
            original: range,
            spoken: say,
        });
    }

    fn end_sentence(&mut self, text: &Text, space: usize) {
        let token = text.tokens[space];
        self.close_kept(text, token.start);
        self.segments.push(Segment {
            original: token.start..token.end,
            spoken: text.at(space).to_owned(),
        });
        self.push_sentence(true);
    }

    fn push_sentence(&mut self, space_behind: bool) {
        // A piece in which nothing is spoken joins the sentence before it, or the next one.
        let speaks = |s: &Segment| s.spoken.contains(char::is_alphanumeric);
        if !self.segments.iter().any(speaks) {
            if let Some(sentence) = self.sentences.last_mut() {
                sentence.segments.append(&mut self.segments);
                sentence.space_behind = space_behind;
            }
            return;
        }
        self.sentences.push(Sentence {
            segments: std::mem::take(&mut self.segments),
            space_behind,
        });
        (self.last, self.has_letter) = (None, false);
    }

    fn finish(mut self, text: &Text) -> Vec<Sentence> {
        self.close_kept(text, text.text.len());
        if !self.segments.is_empty() {
            self.push_sentence(false);
        }
        self.sentences
    }
}
