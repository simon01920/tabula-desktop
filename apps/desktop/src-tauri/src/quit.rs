// SPDX-License-Identifier: AGPL-3.0-only
//! Quitting waits for the text of open notes (ADR-0003, "Crashes and interrupted saves"): the page stores what it has and
//! says so; when it cannot, the student decides. A page that does not even hear the question cannot keep the app open.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// So long a page may take to say that it has heard.
pub const DEAF: Duration = Duration::from_secs(3);

/// What the page answers to `quit-asked` (`Quit.svelte`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum QuitAnswer {
    /// It is storing; wait.
    Heard,
    /// Something cannot be stored: show the window, the student is asked.
    Asking,
    Quit,
    Stay,
}

/// `None`: nobody wants to quit. Else how often the page was asked, and its answer to the last time.
type Asked = Option<(u32, Option<QuitAnswer>)>;

#[derive(Default)]
pub struct Quit {
    asked: Mutex<Asked>,
    changed: Condvar,
    is_waited_for: AtomicBool,
}

impl Quit {
    fn lock(&self) -> MutexGuard<'_, Asked> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the page has to be asked now. False: it has been, and still has time to say that it has heard. An older
    /// answer does not count: the page that gave it may have been loaded again, or be gone.
    pub fn begin(&self) -> bool {
        let mut asked = self.lock();
        let round = match *asked {
            Some((_, None)) => return false,
            Some((round, Some(_))) => round.wrapping_add(1),
            None => 0,
        };
        *asked = Some((round, None));
        self.changed.notify_all();
        true
    }

    /// Only while there is a question.
    pub fn answer(&self, answer: QuitAnswer) {
        if let Some((_, last)) = self.lock().as_mut() {
            *last = Some(answer);
            self.changed.notify_all();
        }
    }

    /// Waits for the end of the question. True: quit. `show` runs when the student is asked. Only one waits; for a
    /// second it is false at once.
    pub fn wait(&self, deaf: Duration, show: impl FnMut()) -> bool {
        if self.is_waited_for.swap(true, Ordering::AcqRel) {
            return false;
        }
        self.wait_for(deaf, show)
    }

    fn wait_for(&self, deaf: Duration, mut show: impl FnMut()) -> bool {
        let mut asked = self.lock();
        let mut shown_in = None;
        loop {
            // `begin` comes before.
            let Some((round, answer)) = *asked else {
                return false;
            };
            match answer {
                None => {
                    let is_same = |asked: &mut Asked| *asked == Some((round, None));
                    let waited = self.changed.wait_timeout_while(asked, deaf, is_same);
                    let (next, time) = waited.unwrap_or_else(PoisonError::into_inner);
                    asked = next;
                    if time.timed_out() {
                        return true;
                    }
                }
                Some(QuitAnswer::Quit) => return true,
                Some(QuitAnswer::Stay) => {
                    *asked = None;
                    // Under the lock: the next question finds nobody waiting.
                    self.is_waited_for.store(false, Ordering::Release);
                    return false;
                }
                Some(QuitAnswer::Asking) if shown_in != Some(round) => {
                    shown_in = Some(round);
                    drop(asked);
                    show();
                    asked = self.lock();
                }
                Some(QuitAnswer::Asking | QuitAnswer::Heard) => {
                    let is_same = |now: &mut Asked| *now == Some((round, answer));
                    let waited = self.changed.wait_while(asked, is_same);
                    asked = waited.unwrap_or_else(PoisonError::into_inner);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, mpsc};
    use std::thread;

    use super::*;

    /// Longer than any test waits: only the answers count. The other limit is for a page that never answers.
    const LONG: Duration = Duration::from_secs(600);
    const SHORT: Duration = Duration::from_millis(50);

    /// The first answer is there before anybody waits for it, the others come once the student sees the window or after a
    /// moment; the result does not depend on when.
    fn run(deaf: Duration, answers: &[QuitAnswer]) -> (bool, usize) {
        let quit = Arc::new(Quit::default());
        assert!(quit.begin() && !quit.begin(), "asked once");
        if let Some(first) = answers.first() {
            quit.answer(*first);
        }
        let answers = answers.get(1..).unwrap_or_default().to_vec();
        let page = quit.clone();
        let (seen, sees) = mpsc::channel();
        let page = thread::spawn(move || {
            for answer in answers {
                if answer != QuitAnswer::Asking {
                    // Nothing, when the window is not shown for this one.
                    let _ = sees.recv_timeout(SHORT);
                }
                page.answer(answer);
            }
        });
        let mut shown = 0;
        let quits = quit.wait(deaf, || {
            shown += 1;
            let _ = seen.send(());
        });
        page.join().expect("page");
        if !quits {
            assert!(quit.begin(), "after staying it can be asked again");
            quit.answer(QuitAnswer::Quit);
            assert!(quit.wait(LONG, || ()), "and is waited for again");
        }
        (quits, shown)
    }

    #[test]
    fn it_quits_when_all_is_stored_or_nobody_hears() {
        use QuitAnswer::{Asking, Heard, Quit, Stay};
        assert_eq!(run(LONG, &[Heard, Quit]), (true, 0));
        assert_eq!(run(SHORT, &[]), (true, 0), "deaf");
        // Heard once, it may take longer than the page has to hear.
        assert_eq!(run(Duration::ZERO, &[Heard, Stay]), (false, 0));
        assert_eq!(run(LONG, &[Asking, Stay]), (false, 1));
        assert_eq!(run(LONG, &[Asking, Heard, Asking, Quit]), (true, 1));
    }

    #[test]
    fn an_answer_without_a_question_is_nothing() {
        let quit = Quit::default();
        quit.answer(QuitAnswer::Quit);
        assert!(quit.begin());
        quit.answer(QuitAnswer::Stay);
        assert!(!quit.wait(DEAF, || ()));
    }

    /// Review, 2026-12-31: the page that had heard is gone (loaded again, or its process died). Asking anew must be possible.
    #[test]
    fn a_page_that_was_loaded_again_can_be_asked_again() {
        let quit = Quit::default();
        assert!(quit.begin());
        quit.answer(QuitAnswer::Asking);
        assert!(quit.begin(), "the student closes the window once more");
    }

    /// The page of the first question is gone; that of the second answers, or nobody does.
    #[test]
    fn a_second_question_starts_anew_with_one_that_waits() {
        for (deaf, answers) in [(LONG, true), (SHORT, false)] {
            let quit = Arc::new(Quit::default());
            assert!(quit.begin());
            quit.answer(QuitAnswer::Asking);
            let app = quit.clone();
            let (seen, sees) = mpsc::channel();
            let first = thread::spawn(move || app.wait(deaf, || seen.send(()).expect("test")));
            sees.recv().expect("shown for the first question");
            assert!(quit.begin());
            assert!(!quit.wait(DEAF, || ()), "one waits already");
            if answers {
                quit.answer(QuitAnswer::Asking);
                sees.recv().expect("shown for the second one too");
                quit.answer(QuitAnswer::Quit);
            }
            assert!(first.join().expect("waits"));
            assert!(sees.recv().is_err(), "and not again");
        }
    }
}
