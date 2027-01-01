// SPDX-License-Identifier: AGPL-3.0-only
//! The worker process: dictionaries and words come in through its input, answers go out. It opens no file and no
//! connection, and it keeps nothing. Everything that arrives is taken as hostile; whatever goes wrong here costs one word
//! and this process, never the app.

use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::state::notes::MAX_WORD;
use foldhash::fast::FixedState;
use tabula_helper::{child, parts};

/// Two packs' worth of text with room, far below the memory cap.
pub const MAX_REQUEST: usize = 48 << 20;
pub const LOAD: u8 = b'L';
pub const CHECK: u8 = b'C';
/// Suggestions by changing letters: fast.
pub const EDITS: u8 = b'E';
/// Suggestions by looking for similar words in the whole dictionary: slow.
pub const SIMILAR: u8 = b'S';
#[cfg(test)]
pub const HANG: u8 = b'H';

pub const WRONG: u8 = 0;
pub const RIGHT: u8 = 1;
pub const LOADED: &[u8] = b"ok";

type Dictionary = spellbook::Dictionary<FixedState>;

/// All a worker knows. British and American English are two dictionaries of one language.
#[derive(Default)]
pub struct Worker {
    dictionaries: Vec<Dictionary>,
}

pub fn run() -> ! {
    child::begin();
    let mut worker = Worker::default();
    while let Some(request) = child::read(MAX_REQUEST) {
        if worker.answer(&request, &mut child::piece).is_break() {
            break;
        }
    }
    std::process::exit(0);
}

fn word(bytes: &[u8]) -> Option<&str> {
    let word = std::str::from_utf8(bytes).ok()?;
    let is_word = !word.is_empty()
        && word.chars().count() <= MAX_WORD
        && !word.contains(|c: char| c.is_control() || c.is_whitespace());
    is_word.then_some(word)
}

/// Like [`child::reply`], through `out`.
fn reply(bytes: &[u8], out: &mut dyn FnMut(&[u8])) {
    let length = u32::try_from(bytes.len()).expect("short");
    out(&length.to_le_bytes());
    out(bytes);
}

impl Worker {
    /// Answers one request. `Break`: it makes no sense, and a worker that hears nonsense ends.
    pub fn answer(&mut self, request: &[u8], out: &mut dyn FnMut(&[u8])) -> ControlFlow<()> {
        let Some((&kind, rest)) = request.split_first() else {
            return ControlFlow::Break(());
        };
        let Some(given) = parts(rest) else {
            return ControlFlow::Break(());
        };
        match kind {
            // Once, before anything else.
            LOAD if self.dictionaries.is_empty() => {
                let loaded = load(&given);
                let answer = match loaded {
                    Some(_) => LOADED,
                    None => b"no",
                };
                self.dictionaries = loaded.unwrap_or_default();
                reply(answer, out);
            }
            // One byte per word, sent at once: should one hang, the app knows which.
            CHECK if !self.dictionaries.is_empty() => {
                for bytes in given {
                    let is_right = word(bytes).is_some_and(|word| self.is_right(word));
                    out(&[if is_right { RIGHT } else { WRONG }]);
                }
            }
            EDITS | SIMILAR if !self.dictionaries.is_empty() && given.len() == 1 => {
                let found = word(given[0]).map(|word| self.suggest(word, kind == SIMILAR));
                reply(found.unwrap_or_default().join("\n").as_bytes(), out);
            }
            #[cfg(test)]
            HANG => loop {
                std::hint::spin_loop();
            },
            _ => return ControlFlow::Break(()),
        }
        ControlFlow::Continue(())
    }

    fn is_right(&self, word: &str) -> bool {
        // The dictionaries know "atd." and "např." only with the full stop, and the editor cuts it off.
        let with_stop = format!("{word}.");
        self.dictionaries
            .iter()
            .any(|one| one.check(word) || one.check(&with_stop))
    }

    fn suggest(&self, word: &str, similar: bool) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for one in &self.dictionaries {
            let mut found = Vec::new();
            // `spellbook` 0.4.2 panics for some words (spikes/spell/REPORT.md §4). A stack overflow ends the process.
            let done = catch_unwind(AssertUnwindSafe(|| {
                let suggester = one.suggester().with_ngram_suggestions(similar);
                suggester.suggest(word, &mut found);
            }));
            if done.is_ok() {
                found.retain(|new| !new.contains('\n') && !all.contains(new));
                all.append(&mut found);
            }
        }
        all
    }
}

fn load(texts: &[&[u8]]) -> Option<Vec<Dictionary>> {
    let (pairs, rest) = texts.as_chunks::<2>();
    if pairs.is_empty() || !rest.is_empty() {
        return None;
    }
    let one = |[rules, words]: &[&[u8]; 2]| {
        let (rules, words) = (
            std::str::from_utf8(rules).ok()?,
            std::str::from_utf8(words).ok()?,
        );
        let read = || Dictionary::new_with_hasher(rules, words, FixedState::default()).ok();
        catch_unwind(read).ok().flatten()
    };
    pairs.iter().map(one).collect()
}
