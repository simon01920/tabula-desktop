// SPDX-License-Identifier: AGPL-3.0-only
//! The workers: started when a language is needed, ended when it is not, killed and replaced when a word breaks one.
//!
//! Rules:
//! 1. **At most two workers** ([`MOST`]): a note has at most two languages. A third language ends the one not used longest.
//! 2. One request at a time, behind one lock. So a whole request has an [`Allowance`], besides the limit of each word:
//!    what is not answered in it is "not judged", and the next request gets its turn.
//! 3. Every question gets an answer. A word that broke a worker is "not judged" and is not asked again. Somebody else who
//!    ends a worker in the middle of a word gets that word blamed, until the app is started again.
//! 4. A suggestion that fails changes nothing about checking: not the marks, not the count towards the pause.
//! 5. What was learned about a pack (broken words, a pause) ends with that installation of it.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tabula_helper::{Fault, Helper, Killer, Limit, Program, frame};

use super::worker;
use crate::packs::{Pack, Packs, Texts, Unreadable};

pub const MOST: usize = 2;
/// Of one worker. The largest dictionary of the trial takes 28 MiB, and a text beside it while it is loaded.
pub const MEMORY: usize = 300 << 20;
/// Words sent at a time.
const PORTION: usize = 32;
/// Checks that broke a worker, in a minute, before the language rests until the app is started again.
const RESTARTS: usize = 3;
const MINUTE: Duration = Duration::from_secs(60);
/// After the system refused to start a worker or to read a pack.
const BEFORE_TRYING_AGAIN: Duration = Duration::from_secs(60);
pub const MAX_SUGGESTIONS: usize = 5;
/// Of the letters of a suggestion, and of all suggestions in bytes.
const LONGEST_SUGGESTION: usize = 80;
const LONGEST_ANSWER: usize = 1 << 20;

/// Processor time, and the outer bound by the clock (EDITOR §2.2).
#[derive(Clone, Copy)]
pub struct Limits {
    pub greeting: Limit,
    pub load: Limit,
    pub word: Limit,
    /// Of one request with all its words. Loading a dictionary does not count: it has its own.
    pub words: Limit,
    /// Of one request, in all its steps and languages.
    pub suggestions: Limit,
    /// A worker that nobody asked for so long ends.
    pub idle: Duration,
}

const fn limit(work: u64, clock: u64) -> Limit {
    Limit {
        work: Duration::from_millis(work),
        clock: Duration::from_millis(clock),
    }
}

pub const LIMITS: Limits = Limits {
    greeting: limit(5_000, 20_000),
    load: limit(10_000, 30_000),
    word: limit(500, 5_000),
    words: limit(2_000, 10_000),
    suggestions: limit(3_000, 10_000),
    idle: Duration::from_secs(5 * 60),
};

/// Why a language cannot judge words now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    NoPack,
    Damaged,
    Paused,
    /// The system starts no worker, or the app is ending.
    NoWorker,
}

struct Running {
    language: String,
    serial: u64,
    helper: Helper,
    used: Instant,
}

/// About one installation of a pack.
#[derive(Default)]
struct Learned {
    serial: u64,
    /// Checking them broke a worker.
    broken: HashSet<String>,
    /// Looking for suggestions did.
    mute: HashSet<String>,
    restarts: Vec<Instant>,
    is_paused: bool,
}

/// Ends workers from outside, whatever they do.
#[derive(Default)]
pub struct Guard {
    is_stopped: AtomicBool,
    /// Grows each time all workers are ended.
    cuts: AtomicU64,
    killers: Mutex<Vec<Killer>>,
}

impl Guard {
    fn killers(&self) -> MutexGuard<'_, Vec<Killer>> {
        self.killers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// False: no worker may run now.
    fn admit(&self, killer: Killer) -> bool {
        let mut killers = self.killers();
        if self.is_stopped() {
            return false;
        }
        // Only those that have ended are forgotten: `stop` must reach every other one.
        killers.retain(Killer::is_running);
        killers.push(killer);
        true
    }

    /// Ends every worker and lets none start until `resume`.
    pub fn stop(&self) {
        self.end(true);
    }

    /// Ends every worker. The request that waits for one gives up, and the next may start a new one.
    pub fn cut(&self) {
        self.end(false);
    }

    fn end(&self, for_good: bool) {
        let mut killers = self.killers();
        if for_good {
            self.is_stopped.store(true, Ordering::SeqCst);
        }
        self.cuts.fetch_add(1, Ordering::SeqCst);
        killers.drain(..).for_each(|killer| killer.kill());
    }

    fn cuts(&self) -> u64 {
        self.cuts.load(Ordering::SeqCst)
    }

    pub fn resume(&self) {
        self.is_stopped.store(false, Ordering::SeqCst);
    }

    fn is_stopped(&self) -> bool {
        self.is_stopped.load(Ordering::SeqCst)
    }
}

/// What is left for one request. Work, and time by the clock, both only while a worker is asked.
pub struct Allowance(Limit);

impl Allowance {
    pub fn new(limit: Limit) -> Self {
        Allowance(limit)
    }

    /// For one answer: its own limit, or what is left.
    fn at_most(&self, one: Limit) -> Limit {
        Limit {
            work: one.work.min(self.0.work),
            clock: one.clock.min(self.0.clock),
        }
    }

    fn spend(&mut self, work: Duration, clock: Duration) {
        self.0.work = self.0.work.saturating_sub(work);
        self.0.clock = self.0.clock.saturating_sub(clock);
    }

    fn is_spent(&self) -> bool {
        self.0.work.is_zero() || self.0.clock.is_zero()
    }
}

pub struct Engine {
    program: Program,
    limits: Limits,
    running: Vec<Running>,
    learned: HashMap<String, Learned>,
    refused: Option<Instant>,
    guard: Arc<Guard>,
}

/// One question to a fresh worker: can it load this? `NoWorker`: nobody could be asked.
pub fn can_load(
    program: &Program,
    limits: &Limits,
    guard: &Guard,
    texts: &Texts,
) -> Result<(), Trouble> {
    begin(program, limits, guard, texts).map(drop)
}

/// A worker with these dictionaries.
fn begin(
    program: &Program,
    limits: &Limits,
    guard: &Guard,
    texts: &Texts,
) -> Result<Helper, Trouble> {
    let cuts = guard.cuts();
    let helper = Helper::start(program, MEMORY);
    let mut helper = helper.map_err(|_| Trouble::NoWorker)?;
    // Until it has greeted us, whatever goes wrong is not the dictionary's fault.
    if !guard.admit(helper.killer()) || helper.greet(limits.greeting).is_err() {
        return Err(Trouble::NoWorker);
    }
    let pairs = texts.iter().flat_map(|(rules, words)| [&rules[..], words]);
    helper.send(frame(worker::LOAD, &pairs.collect::<Vec<_>>()));
    match helper.reply(LONGEST_ANSWER, limits.load).as_deref() {
        Ok(worker::LOADED) => Ok(helper),
        _ if guard.cuts() != cuts => Err(Trouble::NoWorker), // ended by us, which is no damage
        _ => Err(Trouble::Damaged),
    }
}

impl Engine {
    pub fn new(program: Program, limits: Limits, guard: Arc<Guard>) -> Self {
        Engine {
            program,
            limits,
            running: Vec::new(),
            learned: HashMap::new(),
            refused: None,
            guard,
        }
    }

    /// The pack, its worker, and what is known about it. Starts the worker if need be.
    fn ready(
        &mut self,
        packs: &Packs,
        language: &str,
    ) -> Result<(&mut Running, &mut Learned), Trouble> {
        if self.guard.is_stopped() {
            self.running.clear();
            return Err(Trouble::NoWorker);
        }
        let Some(pack) = packs.get(language) else {
            self.running.retain(|one| one.language != language);
            return Err(if packs.is_damaged(language) {
                Trouble::Damaged
            } else {
                Trouble::NoPack
            });
        };
        let learned = self.learned.entry(language.to_owned()).or_default();
        if learned.serial != pack.serial {
            *learned = Learned {
                serial: pack.serial,
                ..Learned::default()
            };
        }
        if learned.is_paused {
            return Err(Trouble::Paused);
        }
        // One that was ended from outside is replaced, and no word is blamed for it.
        let is_it = |one: &Running| {
            (one.language.as_str(), one.serial) == (language, pack.serial)
                && one.helper.is_running()
        };
        let at = match self.running.iter().position(is_it) {
            Some(at) => at,
            None => self.start(packs, &pack)?,
        };
        let running = &mut self.running[at];
        running.used = Instant::now();
        let learned = self.learned.get_mut(language).expect("made above");
        Ok((running, learned))
    }

    fn start(&mut self, packs: &Packs, pack: &Pack) -> Result<usize, Trouble> {
        let language = &pack.manifest.language;
        self.running.retain(|one| one.language != *language);
        if self
            .refused
            .is_some_and(|refused| refused.elapsed() < BEFORE_TRYING_AGAIN)
        {
            return Err(Trouble::NoWorker);
        }
        // Read before the other one goes: a pack that is not whole costs nobody his worker.
        let texts = match pack.texts() {
            Ok(texts) => texts,
            Err(Unreadable::Wrong) => {
                packs.damaged(pack, true);
                return Err(Trouble::Damaged);
            }
            Err(Unreadable::Now) => {
                self.refused = Some(Instant::now());
                return Err(Trouble::NoWorker);
            }
        };
        while self.running.len() >= MOST {
            let oldest = self.running.iter().enumerate();
            let oldest = oldest.min_by_key(|(_, one)| one.used).map(|(at, _)| at);
            self.running.remove(oldest.expect("not empty"));
        }
        let cuts = self.guard.cuts();
        let helper = match begin(&self.program, &self.limits, &self.guard, &texts) {
            Ok(helper) => helper,
            Err(trouble) => {
                if trouble == Trouble::Damaged {
                    packs.damaged(pack, false);
                } else if self.guard.cuts() == cuts {
                    self.refused = Some(Instant::now());
                }
                return Err(trouble);
            }
        };
        self.running.push(Running {
            language: language.clone(),
            serial: pack.serial,
            helper,
            used: Instant::now(),
        });
        Ok(self.running.len() - 1)
    }

    /// For each word whether it is right; `None`: not judged. And the trouble, if there is any.
    pub fn check(
        &mut self,
        packs: &Packs,
        language: &str,
        words: &[&str],
        allowance: &mut Allowance,
    ) -> (Vec<Option<bool>>, Option<Trouble>) {
        let mut answers: Vec<Option<bool>> = Vec::with_capacity(words.len());
        let word_limit = self.limits.word;
        let guard = self.guard.clone();
        let cuts = guard.cuts();
        while answers.len() < words.len() && !allowance.is_spent() {
            let (running, learned) = match self.ready(packs, language) {
                Ok(ready) => ready,
                Err(trouble) => {
                    answers.resize(words.len(), None);
                    return (answers, Some(trouble));
                }
            };
            let rest = &words[answers.len()..];
            if learned.broken.contains(rest[0]) {
                answers.push(None);
                continue;
            }
            // In small portions: what the allowance does not reach has not been sent, and the worker can stay.
            let asked: Vec<&[u8]> = rest
                .iter()
                .take(PORTION)
                .take_while(|word| !learned.broken.contains(**word))
                .map(|word| word.as_bytes())
                .collect();
            running.helper.send(frame(worker::CHECK, &asked));
            let mut is_whole = true;
            for _ in &asked {
                let limit = allowance.at_most(word_limit);
                let (start, budget) = (Instant::now(), running.helper.budget(limit));
                let answer = running.helper.take(1, &budget);
                allowance.spend(running.helper.spent(&budget), start.elapsed());
                match answer.as_deref() {
                    Ok([worker::RIGHT]) => answers.push(Some(true)),
                    Ok([worker::WRONG]) => answers.push(Some(false)),
                    _ => {
                        is_whole = false;
                        let is_late = matches!(answer, Err(Fault::Late));
                        // Not its own fault when the request ran out before the word did.
                        let is_to_blame = !is_late
                            || (limit.work, limit.clock) == (word_limit.work, word_limit.clock);
                        if guard.cuts() == cuts && is_to_blame {
                            learned.broken.insert(words[answers.len()].to_owned());
                            learned.restarts.retain(|time| time.elapsed() < MINUTE);
                            learned.restarts.push(Instant::now());
                            learned.is_paused = learned.restarts.len() > RESTARTS;
                        }
                        answers.push(None);
                        break;
                    }
                }
            }
            if !is_whole {
                self.end(language);
            }
            if guard.cuts() != cuts {
                // Ended from outside: switched off, removed, or the app goes.
                answers.resize(words.len(), None);
                return (answers, Some(Trouble::NoWorker));
            }
        }
        answers.resize(words.len(), None);
        (answers, None)
    }

    /// At most [`MAX_SUGGESTIONS`]. Empty also when it took too long.
    pub fn suggest(
        &mut self,
        packs: &Packs,
        language: &str,
        word: &str,
        similar: bool,
        allowance: &mut Allowance,
    ) -> Result<Vec<String>, Trouble> {
        let limit = allowance.at_most(self.limits.suggestions);
        let guard = self.guard.clone();
        let cuts = guard.cuts();
        let (running, learned) = self.ready(packs, language)?;
        if allowance.is_spent() || learned.broken.contains(word) || learned.mute.contains(word) {
            return Ok(Vec::new());
        }
        let kind = if similar {
            worker::SIMILAR
        } else {
            worker::EDITS
        };
        let (start, budget) = (Instant::now(), running.helper.budget(limit));
        running.helper.send(frame(kind, &[word.as_bytes()]));
        let answer = running.helper.reply(LONGEST_ANSWER, limit).ok();
        allowance.spend(running.helper.spent(&budget), start.elapsed());
        let Some(text) = answer.and_then(|bytes| String::from_utf8(bytes).ok()) else {
            if guard.cuts() == cuts {
                learned.mute.insert(word.to_owned());
            }
            self.end(language);
            return Ok(Vec::new());
        };
        let is_fit = |found: &&str| {
            !found.is_empty()
                && *found != word
                && found.chars().count() <= LONGEST_SUGGESTION
                && found
                    .chars()
                    .all(|c| c.is_alphanumeric() || " .-'’·".contains(c))
        };
        let found = text.split('\n').filter(is_fit).take(MAX_SUGGESTIONS);
        Ok(found.map(str::to_owned).collect())
    }

    pub fn end(&mut self, language: &str) {
        self.running.retain(|one| one.language != language);
    }

    pub fn end_all(&mut self) {
        self.running.clear();
    }

    /// Ends the workers that nobody needs. True: none is left.
    pub fn rest(&mut self) -> bool {
        let idle = self.limits.idle;
        self.running.retain(|one| one.used.elapsed() < idle);
        self.running.is_empty()
    }

    #[cfg(test)]
    pub fn languages(&self) -> Vec<&str> {
        self.running
            .iter()
            .map(|one| one.language.as_str())
            .collect()
    }

    /// In the last minute.
    #[cfg(test)]
    pub fn restarts(&self, language: &str) -> usize {
        self.learned
            .get(language)
            .map_or(0, |known| known.restarts.len())
    }

    #[cfg(test)]
    pub fn worker(&mut self, language: &str) -> Option<&mut Helper> {
        let mut running = self.running.iter_mut();
        let found = running.find(|one| one.language == language);
        found.map(|one| &mut one.helper)
    }
}
