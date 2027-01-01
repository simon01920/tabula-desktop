// SPDX-License-Identifier: AGPL-3.0-only
//! Spell-check of notes (EDITOR §2.2): which words are wrong, and what could be meant. The words go to a worker process
//! (`engine`, `worker`) with the dictionary of a pack (`crate::packs`); they never leave the computer and are never
//! written down or logged. Nothing here starts a download.
//!
//! A word is wrong only when every language of the note that uses its script has refused it, and the student has not
//! accepted it. A language that cannot judge (no pack, paused) refuses nothing.

mod engine;
mod words;
pub mod worker;

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use crate::state::notes::{LANGUAGES, NO_LANGUAGE, normal_word};
use serde::Serialize;
use tabula_helper::Program;
use ts_rs::TS;

use crate::packs::{PackError, PackView, Packs, Site};
use engine::{Allowance, Engine, Guard, LIMITS, Limits, MAX_SUGGESTIONS, Trouble};
pub use words::Accepted;
use words::{Script, script, script_of_language};

/// The argument that makes this program the worker. `run` looks for it before anything else.
pub const FLAG: &str = "--spell-worker";
/// Of one request. The editor asks for a block or a screen at a time.
pub const MAX_WORDS: usize = 2_000;
/// Ignored until the app is started again.
const MAX_IGNORED: usize = 10_000;

/// Whether this process was started as the worker.
pub fn is_worker() -> bool {
    std::env::args_os().nth(1).is_some_and(|flag| flag == FLAG)
}

/// What a language of the note can do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SpellState {
    Checked,
    /// Spell-check is switched off on this computer.
    Off,
    /// "Do not check", a language without a dictionary, or one this version does not know.
    NotAvailable,
    /// A dictionary exists, but is not on this computer.
    NoPack,
    /// The dictionary here is of no use; Settings offers it again.
    Damaged,
    /// Too many words broke the worker. Until the app is started again.
    Paused,
    /// The worker cannot be started.
    NoWorker,
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpellCheck {
    /// The places of the wrong words in the list that was sent.
    pub wrong: Vec<u32>,
    /// The places of words that got no answer, although their language is `checked`: the request took too long, or the
    /// word broke the worker. Neither right nor wrong; asking once more, with fewer words, can help.
    pub unchecked: Vec<u32>,
    /// One for each language that was sent.
    pub states: Vec<SpellState>,
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Suggestions {
    /// At most five, the best first.
    pub words: Vec<String>,
    pub states: Vec<SpellState>,
}

/// Everything that Settings shows.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpellStatus {
    pub is_on: bool,
    /// False: this version of Tabula has no address for dictionaries yet.
    pub is_hosted: bool,
    /// Every language of the interface.
    pub packs: Vec<PackView>,
}

struct Shared {
    engine: Mutex<Engine>,
    packs: Packs,
    ignored: Mutex<Accepted>,
    is_on: AtomicBool,
    /// A thread ends idle workers.
    is_tended: AtomicBool,
    limits: Limits,
    guard: Arc<Guard>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone)]
pub struct Spelling(Arc<Shared>);

/// Waiting for a worker on a thread of the runtime: the others must go on.
fn patiently<T>(work: impl FnOnce() -> T) -> T {
    match tokio::runtime::Handle::try_current() {
        Ok(_) => tokio::task::block_in_place(work),
        Err(_) => work(),
    }
}

impl Spelling {
    /// `directory`: of the packs.
    pub fn open(directory: PathBuf, is_on: bool) -> Self {
        let program = Program {
            // Without a path of its own no worker starts, and nothing is marked.
            path: std::env::current_exe().unwrap_or_default(),
            arguments: vec![OsString::from(FLAG)],
        };
        Spelling::with(directory, is_on, Site::of_this_build(), program, LIMITS)
    }

    fn with(directory: PathBuf, is_on: bool, site: Site, program: Program, limits: Limits) -> Self {
        let guard = Arc::new(Guard::default());
        let (tried, watched) = (program.clone(), guard.clone());
        let proof = move |texts: &_| {
            let loaded = engine::can_load(&tried, &limits, &watched, texts);
            loaded.map_err(|trouble| match trouble {
                Trouble::Damaged => PackError::Damaged,
                _ => PackError::Internal,
            })
        };
        Spelling(Arc::new(Shared {
            engine: Mutex::new(Engine::new(program, limits, guard.clone())),
            packs: Packs::open(directory, site, Box::new(proof)),
            ignored: Mutex::default(),
            is_on: AtomicBool::new(is_on),
            is_tended: AtomicBool::new(false),
            limits,
            guard,
        }))
    }

    pub fn packs(&self) -> &Packs {
        &self.0.packs
    }

    pub fn status(&self) -> SpellStatus {
        SpellStatus {
            is_on: self.0.is_on.load(Ordering::Relaxed),
            is_hosted: self.0.packs.is_hosted(),
            packs: self.0.packs.views(),
        }
    }

    pub fn turn(&self, is_on: bool) {
        self.0.is_on.store(is_on, Ordering::SeqCst);
        if !is_on {
            // First, so that nobody waits for a slow request.
            self.0.guard.cut();
            patiently(|| lock(&self.0.engine).end_all());
        }
    }

    /// Accepts a word until the app ends. False: it is no word, or there are too many.
    pub fn ignore(&self, word: &str) -> bool {
        let mut ignored = lock(&self.0.ignored);
        match normal_word(word) {
            Some(word) if ignored.len() < MAX_IGNORED => {
                ignored.add(&word);
                true
            }
            _ => false,
        }
    }

    /// Takes a pack away, and the worker that holds it.
    pub fn remove(&self, language: &str) -> Result<(), PackError> {
        let removed = self.0.packs.remove(language);
        self.0.guard.cut();
        patiently(|| lock(&self.0.engine).end(language));
        removed
    }

    /// Ends every worker at once and lets none start: the app ends, or an update is about to replace its program.
    pub fn stop(&self) {
        self.0.packs.cancel_all();
        self.0.guard.stop();
    }

    /// Takes [`Spelling::stop`] back.
    pub fn resume(&self) {
        self.0.guard.resume();
    }

    fn states(&self, languages: &[String]) -> Vec<SpellState> {
        let is_on = self.0.is_on.load(Ordering::Relaxed);
        let views = self.0.packs.views();
        let state = |language: &String| {
            use crate::packs::PackState::*;
            let view = views.iter().find(|view| view.language == *language);
            match view.map(|view| view.state) {
                _ if !is_on => SpellState::Off,
                _ if language == NO_LANGUAGE => SpellState::NotAvailable,
                None | Some(NotOffered) => SpellState::NotAvailable,
                Some(Damaged) => SpellState::Damaged,
                // A newer version may be on its way while the old one works.
                Some(Ready | Downloading) if self.0.packs.get(language).is_some() => {
                    SpellState::Checked
                }
                Some(_) => SpellState::NoPack,
            }
        };
        languages.iter().map(state).collect()
    }

    /// `own`: the student's list. Words are looked at one by one; there is no text in between.
    pub fn check(&self, languages: &[String], words: &[String], own: &Accepted) -> SpellCheck {
        let mut states = self.states(languages);
        let normal: Vec<Option<(String, Script)>> = {
            let ignored = lock(&self.0.ignored);
            let normal = |word: &String| {
                let word = normal_word(word)?;
                let script = script(&word).filter(|script| *script != Script::Other)?;
                let is_accepted = own.has(&word) || ignored.has(&word);
                (!is_accepted).then_some((word, script))
            };
            words.iter().map(normal).collect()
        };
        // Still wrong after the languages so far. It starts with every word that some language could judge.
        let mut suspects: Vec<usize> = (0..normal.len())
            .filter(|&at| {
                let script = normal[at].as_ref().map(|(_, script)| *script);
                script.is_some_and(|script| {
                    languages
                        .iter()
                        .any(|language| is_of(language) == Some(script))
                })
            })
            .collect();
        let mut unchecked = Vec::new();
        let mut allowance = Allowance::new(self.0.limits.words);
        for (language, state) in languages.iter().zip(&mut states) {
            let script = is_of(language);
            let is_its_own = |at: &usize| normal[*at].as_ref().map(|(_, s)| *s) == script;
            if *state != SpellState::Checked {
                suspects.retain(|at| !is_its_own(at));
                continue;
            }
            let asked: Vec<usize> = suspects.iter().copied().filter(is_its_own).collect();
            if asked.is_empty() {
                continue;
            }
            let list: Vec<&str> = asked
                .iter()
                .filter_map(|&at| normal[at].as_ref().map(|(word, _)| word.as_str()))
                .collect();
            let (answers, trouble) = self.engine(|engine, packs| {
                // It may have been switched off while this waited.
                if !self.0.is_on.load(Ordering::SeqCst) {
                    return (vec![None; list.len()], Some(Trouble::NoWorker));
                }
                engine.check(packs, language, &list, &mut allowance)
            });
            if trouble.is_none() {
                let open = asked.iter().zip(&answers);
                let open = open.filter(|(_, answer)| answer.is_none());
                unchecked.extend(open.map(|(at, _)| *at as u32));
            }
            let refused: std::collections::HashSet<usize> = asked
                .iter()
                .zip(answers)
                .filter(|(_, answer)| *answer == Some(false))
                .map(|(at, _)| *at)
                .collect();
            suspects.retain(|at| !is_its_own(at) || refused.contains(at));
            *state = trouble.map_or(SpellState::Checked, SpellState::from);
        }
        let wrong = suspects.into_iter().map(|at| at as u32).collect();
        unchecked.sort_unstable();
        SpellCheck {
            wrong,
            unchecked,
            states,
        }
    }

    /// Fast first, and the slow search only if that finds nothing. Between the two, checks get their turn.
    pub fn suggest(&self, languages: &[String], word: &str) -> Suggestions {
        let mut states = self.states(languages);
        let mut lists = Vec::new();
        // One letter: nothing sensible can be said, and `spellbook` panics for some of them.
        let word = normal_word(word).filter(|word| word.chars().count() > 1);
        let asked = word.and_then(|word| script(&word).map(|script| (word, script)));
        if let Some((word, script)) = asked {
            let mut allowance = Allowance::new(self.0.limits.suggestions);
            for similar in [false, true] {
                for (language, state) in languages.iter().zip(&mut states) {
                    if *state != SpellState::Checked || is_of(language) != Some(script) {
                        continue;
                    }
                    let found = self.engine(|engine, packs| {
                        engine.suggest(packs, language, &word, similar, &mut allowance)
                    });
                    match found {
                        Ok(found) => lists.push(found),
                        Err(trouble) => *state = trouble.into(),
                    }
                }
                if lists.iter().any(|list| !list.is_empty()) {
                    break;
                }
            }
        }
        // The best of each language first.
        let mut words: Vec<String> = Vec::new();
        for rank in 0..MAX_SUGGESTIONS {
            for found in lists.iter().filter_map(|list| list.get(rank)) {
                if words.len() < MAX_SUGGESTIONS && !words.contains(found) {
                    words.push(found.clone());
                }
            }
        }
        Suggestions { words, states }
    }

    fn engine<T>(&self, ask: impl FnOnce(&mut Engine, &Packs) -> T) -> T {
        let answer = patiently(|| ask(&mut lock(&self.0.engine), &self.0.packs));
        self.tend();
        answer
    }

    /// Sees to it that idle workers end. One thread, and only while there are workers.
    fn tend(&self) {
        if self.0.is_tended.swap(true, Ordering::SeqCst) {
            return;
        }
        let shared = Arc::downgrade(&self.0);
        let pause = (self.0.limits.idle / 4).max(Duration::from_millis(50));
        thread::spawn(move || {
            loop {
                thread::sleep(pause);
                let Some(shared) = shared.upgrade() else {
                    return;
                };
                let mut engine = lock(&shared.engine);
                if engine.rest() {
                    // Under the lock: whoever starts a worker next calls `tend` after it.
                    shared.is_tended.store(false, Ordering::SeqCst);
                    return;
                }
            }
        });
    }
}

/// The script a language is written in, if there can be a dictionary for it.
fn is_of(language: &str) -> Option<Script> {
    let is_known = LANGUAGES.contains(&language);
    let script = script_of_language(language);
    (is_known && script != Script::Other).then_some(script)
}

impl From<Trouble> for SpellState {
    fn from(trouble: Trouble) -> Self {
        match trouble {
            Trouble::NoPack => SpellState::NoPack,
            Trouble::Damaged => SpellState::Damaged,
            Trouble::Paused => SpellState::Paused,
            Trouble::NoWorker => SpellState::NoWorker,
        }
    }
}
