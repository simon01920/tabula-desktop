// SPDX-License-Identifier: AGPL-3.0-only
//! A call that arrives again is answered again, not done again (SECURITY §4.2). The web view can lose the answer of a command that has
//! run; `lib/channel.ts`, or Tauri itself, then sends the same call once more, with the same ID. `commands!` takes every command through
//! [`Once::answer`], so there is no command that could be forgotten.

use std::collections::{HashMap, VecDeque};
use std::future::Future;
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use tauri::http::HeaderMap;
use tauri::ipc::{InvokeResponseBody, Response};
use tokio::sync::watch;

use crate::commands::{CommandError, ErrorCode};

/// As in `lib/channel.ts`, which makes the ID.
const CALL: &str = "tabula-call";
/// A call is sent again within 3.8 s at most. At 500 calls in a second, the most that was ever tried, 1,900 others finish meanwhile.
/// Counted, not timed: a computer that sleeps between the two does not forget.
const MOST_CALLS: usize = 10_000;
/// Answers above this are dropped, the oldest first, but the ID stays: such a call is refused when it comes again.
const MOST_BYTES: usize = 8 * 1024 * 1024;

type Answer = Result<String, CommandError>;
/// `None` until the call is done. For good when it broke off, or its answer was dropped.
type Kept = watch::Receiver<Option<Answer>>;

#[derive(Default)]
pub struct Once(Mutex<Calls>);

#[derive(Default)]
struct Calls {
    /// Those that are still running too, which are never forgotten.
    known: HashMap<String, Kept>,
    /// Those that are done, the oldest first.
    done: VecDeque<String>,
    /// Of those, the last ones, which still have their answer; and its size.
    whole: VecDeque<(String, usize)>,
    bytes: usize,
}

impl Once {
    /// The first call with an ID runs `command`. Any other gets the same answer, and waits for it if need be. Errors are answers.
    pub async fn answer<T: Serialize>(
        &self,
        headers: &HeaderMap,
        command: impl Future<Output = Result<T, CommandError>>,
    ) -> Result<Response, CommandError> {
        let run = async {
            serde_json::to_string(&command.await?).map_err(|_| {
                CommandError::new(ErrorCode::InvalidArgument, "The answer cannot be written.")
            })
        };
        let id = headers.get(CALL).and_then(|id| id.to_str().ok());
        let answer = match id {
            Some(id) => self.first_answer(id, run).await,
            None => run.await,
        };
        answer.map(|text| Response::new(InvokeResponseBody::Json(text)))
    }

    async fn first_answer(&self, id: &str, run: impl Future<Output = Answer>) -> Answer {
        let (tell, kept) = watch::channel(None);
        let before = {
            let mut calls = self.calls();
            let before = calls.known.get(id).cloned();
            if before.is_none() {
                calls.known.insert(id.to_owned(), kept);
            }
            before
        };
        if let Some(mut before) = before {
            return match before.wait_for(Option::is_some).await.as_deref() {
                Ok(Some(answer)) => answer.clone(),
                _ => Err(CommandError::new(
                    ErrorCode::MayBeDone,
                    "The command was sent twice, and its answer is gone.",
                )),
            };
        }
        let answer = run.await;
        tell.send_replace(Some(answer.clone()));
        self.calls()
            .is_done(id, answer.as_ref().map_or(0, String::len));
        answer
    }

    /// As when the answer was pushed out by others.
    #[cfg(test)]
    pub(crate) fn forget(&self, id: &str) {
        self.calls()
            .known
            .insert(id.to_owned(), watch::channel(None).1);
    }

    fn calls(&self) -> std::sync::MutexGuard<'_, Calls> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Calls {
    fn is_done(&mut self, id: &str, size: usize) {
        self.done.push_back(id.to_owned());
        self.whole.push_back((id.to_owned(), size));
        self.bytes += size;
        // The newest stays, however long it is.
        while self.whole.len() > 1
            && (self.bytes > MOST_BYTES || self.whole.len() > MOST_CALLS)
            && let Some((oldest, size)) = self.whole.pop_front()
        {
            self.bytes -= size;
            self.known.insert(oldest, watch::channel(None).1);
        }
        if self.done.len() > MOST_CALLS
            && let Some(oldest) = self.done.pop_front()
        {
            self.known.remove(&oldest);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn a_call_that_comes_again_meanwhile_waits_for_the_first() {
        let (once, runs) = (Once::default(), AtomicUsize::new(0));
        let slow = || {
            once.first_answer("a", async {
                let run = runs.fetch_add(1, Ordering::Relaxed);
                tokio::time::sleep(Duration::from_millis(50)).await;
                Ok(run.to_string())
            })
        };
        let (first, second) = tokio::join!(slow(), slow());
        assert_eq!((first.unwrap(), second.unwrap()), ("0".into(), "0".into()));
        assert_eq!(slow().await.unwrap(), "0", "and later");
    }

    #[tokio::test]
    async fn an_error_is_an_answer_and_a_call_that_broke_off_is_not_done_again() {
        let once = Once::default();
        let failed = async { Err(CommandError::new(ErrorCode::NotFound, "first")) };
        for answer in [
            once.first_answer("a", failed).await,
            once.first_answer("a", async { unreachable!() }).await,
        ] {
            assert_eq!(answer.unwrap_err().message, "first");
        }
        let broken = once.first_answer("b", std::future::pending());
        let broken = tokio::time::timeout(Duration::from_millis(1), broken);
        assert!(broken.await.is_err());
        let again = once.first_answer("b", async { unreachable!() }).await;
        assert!(again.is_err());
    }

    #[tokio::test]
    async fn what_is_kept_is_bounded_and_a_dropped_answer_is_refused() {
        let once = Once::default();
        let long = MOST_BYTES / 2;
        for id in ["a", "b", "c"] {
            let answer = async { Ok("x".repeat(long)) };
            once.first_answer(id, answer).await.unwrap();
        }
        assert!(once.calls().bytes <= MOST_BYTES);
        let again = |id| once.first_answer(id, async { unreachable!() });
        assert!(again("a").await.is_err(), "its answer is gone");
        assert_eq!(again("c").await.unwrap().len(), long);
        for number in 0..MOST_CALLS {
            let answer = async { Ok(String::new()) };
            let id = number.to_string();
            once.first_answer(&id, answer).await.unwrap();
        }
        let calls = once.calls();
        let kept = (calls.known.len(), calls.done.len(), calls.whole.len());
        assert_eq!(kept, (MOST_CALLS, MOST_CALLS, MOST_CALLS));
        assert_eq!(calls.bytes, 0);
    }

    /// Review, 2027-01-02. On real threads, with a command that blocks its thread as ours do.
    #[test]
    fn review_sixty_four_at_once_run_one_and_a_panic_is_not_run_again() {
        use std::sync::Arc;
        let (once, runs) = (Arc::new(Once::default()), Arc::new(AtomicUsize::new(0)));
        let send = |id: String, is_broken: bool| {
            let (once, runs) = (once.clone(), runs.clone());
            tauri::async_runtime::spawn(async move {
                let run = async {
                    let run = runs.fetch_add(1, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(5));
                    assert!(!is_broken, "a broken command");
                    Ok(run.to_string())
                };
                once.first_answer(&id, run).await
            })
        };
        for round in 0..20 {
            let calls: Vec<_> = (0..64).map(|_| send(round.to_string(), false)).collect();
            for call in calls {
                let answer = tauri::async_runtime::block_on(call).expect("call");
                assert_eq!(answer.expect("answer"), round.to_string());
            }
        }
        let calls: Vec<_> = (0..8).map(|_| send("broken".into(), true)).collect();
        let ends = calls.into_iter().map(tauri::async_runtime::block_on);
        let (panicked, refused): (Vec<_>, Vec<_>) = ends.partition(Result::is_err);
        assert_eq!(
            (panicked.len(), refused.len()),
            (1, 7),
            "nobody waits for ever"
        );
        assert!(refused.into_iter().all(|end| end.expect("end").is_err()));
        assert_eq!(runs.load(Ordering::SeqCst), 21);
    }

    /// Review, 2027-01-02. `cargo test -- --ignored --nocapture review_what_it_costs`
    #[tokio::test]
    #[ignore = "a measurement"]
    async fn review_what_it_costs() {
        for (size, times) in [(100, 20_000_u32), (100_000, 2_000), (4_000_000, 50)] {
            let once = Once::default();
            let text = "x".repeat(size);
            let begun = std::time::Instant::now();
            for number in 0..times {
                let id = format!("00000000-0000-4000-8000-{number:012}");
                once.first_answer(&id, async { Ok(text.clone()) })
                    .await
                    .unwrap();
            }
            let with = begun.elapsed() / times;
            let begun = std::time::Instant::now();
            for _ in 0..times {
                std::hint::black_box(async { Ok::<_, CommandError>(text.clone()) }.await).unwrap();
            }
            println!(
                "{size} bytes: {with:?} a call, {:?} without",
                begun.elapsed() / times
            );
        }
    }
}
