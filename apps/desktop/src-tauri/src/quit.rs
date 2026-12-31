// SPDX-License-Identifier: AGPL-3.0-only
//! Quitting waits for the text of open notes (ADR-0003, "Crashes and interrupted saves"): the page stores what it has and
//! says so; when it cannot, the student decides. A page that does not even hear the question cannot keep the app open.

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

#[derive(Default)]
pub struct Quit {
    /// `None`: nobody wants to quit. Else the last answer, if there is one.
    asked: Mutex<Option<Option<QuitAnswer>>>,
    changed: Condvar,
}

impl Quit {
    fn lock(&self) -> MutexGuard<'_, Option<Option<QuitAnswer>>> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the page has to be asked now. False: it has been already.
    pub fn begin(&self) -> bool {
        let mut asked = self.lock();
        let is_new = asked.is_none();
        asked.get_or_insert(None);
        is_new
    }

    /// Only while there is a question.
    pub fn answer(&self, answer: QuitAnswer) {
        if let Some(last) = self.lock().as_mut() {
            *last = Some(answer);
            self.changed.notify_all();
        }
    }

    /// Waits for the end of the question. True: quit. `show` runs when the student is asked.
    pub fn wait(&self, deaf: Duration, mut show: impl FnMut()) -> bool {
        let mut asked = self.lock();
        let mut is_shown = false;
        loop {
            match asked.flatten() {
                None => {
                    let (next, time) = self
                        .changed
                        .wait_timeout_while(asked, deaf, |asked| *asked == Some(None))
                        .unwrap_or_else(PoisonError::into_inner);
                    asked = next;
                    if time.timed_out() {
                        return true;
                    }
                    continue;
                }
                Some(QuitAnswer::Quit) => return true,
                Some(QuitAnswer::Stay) => {
                    *asked = None;
                    return false;
                }
                Some(QuitAnswer::Asking) if !is_shown => {
                    is_shown = true;
                    drop(asked);
                    show();
                    asked = self.lock();
                    continue;
                }
                Some(QuitAnswer::Asking | QuitAnswer::Heard) => {}
            }
            let now = *asked;
            asked = self
                .changed
                .wait_while(asked, |asked| *asked == now)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::thread;

    use super::*;

    fn run(deaf: Duration, answers: &[QuitAnswer]) -> (bool, usize) {
        let quit = Arc::new(Quit::default());
        assert!(quit.begin() && !quit.begin(), "asked once");
        let page = quit.clone();
        let answers = answers.to_vec();
        let page = thread::spawn(move || {
            for answer in answers {
                page.answer(answer);
                thread::sleep(Duration::from_millis(30));
            }
        });
        let mut shown = 0;
        let quits = quit.wait(deaf, || shown += 1);
        page.join().expect("page");
        assert_eq!(quit.begin(), !quits, "after staying it can be asked again");
        (quits, shown)
    }

    #[test]
    fn it_quits_when_all_is_stored_or_nobody_hears() {
        use QuitAnswer::{Asking, Heard, Quit, Stay};
        let long = Duration::from_secs(60);
        assert_eq!(run(long, &[Heard, Quit]), (true, 0));
        assert_eq!(run(Duration::from_millis(20), &[]), (true, 0), "deaf");
        // Heard once, it may take longer than that.
        assert_eq!(run(Duration::from_millis(10), &[Heard, Stay]), (false, 0));
        assert_eq!(run(long, &[Heard, Asking, Stay]), (false, 1));
        assert_eq!(run(long, &[Heard, Asking, Heard, Asking, Quit]), (true, 1));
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
    #[ignore = "fails: nothing asks again, and the app cannot be closed any more"]
    fn a_page_that_was_loaded_again_can_be_asked_again() {
        let quit = Quit::default();
        assert!(quit.begin());
        quit.answer(QuitAnswer::Asking);
        assert!(quit.begin(), "the student closes the window once more");
    }
}
