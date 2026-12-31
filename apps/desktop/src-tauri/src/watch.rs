// SPDX-License-Identifier: AGPL-3.0-only
//! A process whose window or web view is gone must not live on: it holds the single-instance lock, so every new start
//! would be handed to something nobody can see.
//!
//! Only a reported failure ends a running app; silence does not (a message box, a dialog, a busy page). Seen on Windows:
//! a killed browser process is reported, a killed page process is only silent, so its blank window stays until the user
//! closes it.
//!
//! Before M1 puts unsaved text on a screen (docs/reviews/2026-12-30-w9-performance.md §3):
//! 1. Silence alone never ends or restarts the app; "dead" is a reported failure. (Done except while the first
//!    window is being made.)
//! 2. A dead page process is reloaded in the same window from the store; the app stays. (Needs WebView2's
//!    `ProcessFailed` and its macOS counterpart: `unsafe`, so a spike in a crate of its own.)
//! 3. Message boxes, print and file dialogs and "leave page?" questions pause the watchdog.
//! 4. A second start on an app that does not answer brings it to the front and asks "wait or restart".
//! 5. Typed text reaches Rust and the disk continuously; a test kills the page while typing.
//! 6. Before leaving, pending note operations are written; waiting for the store has a time limit.
//! 7. The user is told why the app closed. (Done: a notice at the next start.)
//! 8. A window closed to the tray is not a dead app. (Done: it is only hidden, its page still answers.) From M2: nor is
//!    one destroyed to save memory.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::state::AppState;
use crate::{MAIN, tray};

/// Between looks while all is well. Each one wakes the web view: at 5 s it doubled the app's idle CPU time.
const LOOK: Duration = Duration::from_secs(30);
/// Between looks after a failed one.
const PAUSE: Duration = Duration::from_secs(5);
const ANSWER: Duration = Duration::from_secs(10);
/// Failed looks in a row before the process gives up: it leaves within about 70 s, and a busy or just woken computer
/// is not taken for a dead app.
const STRIKES: u32 = 3;

static CREATED: AtomicBool = AtomicBool::new(false);
static STOPPED: AtomicBool = AtomicBool::new(false);

pub fn window_is_there() {
    CREATED.store(true, Ordering::Relaxed);
}

pub fn stop() {
    STOPPED.store(true, Ordering::Relaxed);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Alive,
    /// No answer in time: a message box, a dialog, a long script or a slow computer. Not proof of anything.
    Silent,
    /// No window, or the script was refused or dropped: the web view's processes reported a failure.
    Failed,
}

/// Silence only counts while the first window is being made: no page can hold a dialog open yet, and a web view whose
/// process froze there never answers.
fn is_dead(look: Look, created: bool) -> bool {
    look == Look::Failed || (look == Look::Silent && !created)
}

/// Asks the web view to run a script. The answer comes through the main loop.
fn look(app: &AppHandle, wait: Duration) -> Look {
    match ask(app, "1", wait) {
        Ok(value) if value == "1" => Look::Alive,
        Err(Some(RecvTimeoutError::Timeout)) => Look::Silent,
        _ => Look::Failed,
    }
}

/// Whether the page answers `true`.
pub fn says(app: &AppHandle, script: &str) -> bool {
    ask(app, script, PAUSE).is_ok_and(|value| value == "true")
}

fn ask(app: &AppHandle, script: &str, wait: Duration) -> Result<String, Option<RecvTimeoutError>> {
    let window = app.get_webview_window(MAIN).ok_or(None)?;
    let (answer, answered) = mpsc::channel();
    let asked = window.eval_with_callback(script, move |value| {
        // Nobody listens after `wait`.
        let _ = answer.send(value);
    });
    asked.map_err(|_| None)?;
    answered.recv_timeout(wait).map_err(Some)
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut strikes = 0;
        while strikes < STRIKES {
            thread::sleep(if strikes == 0 { LOOK } else { PAUSE });
            let dead = !STOPPED.load(Ordering::Relaxed)
                && is_dead(look(&app, ANSWER), CREATED.load(Ordering::Relaxed));
            strikes = if dead { strikes + 1 } else { 0 };
        }
        let state = app.state::<AppState>();
        state.leave_note("the window stopped responding, leaving");
        state.close();
        tray::remove(&app);
        std::process::exit(1);
    });
}

/// The user started the app again: a new instance takes this one's place only if its web view has failed. A slow one
/// keeps running; it was already brought to the front.
pub fn check_after_second_start(app: AppHandle) {
    // While the first window is still being made there is nothing to judge.
    if !CREATED.load(Ordering::Relaxed) {
        return;
    }
    thread::spawn(move || {
        if is_dead(look(&app, PAUSE), true) {
            app.state::<AppState>()
                .leave_note("the window had failed at a second start, restarting");
            app.restart();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_box_or_a_busy_page_does_not_end_a_running_app() {
        // Silence, whether from a dialog (S1) or a long script met by a second start (S2).
        assert!(!is_dead(Look::Silent, true));
        assert!(!is_dead(Look::Alive, true) && !is_dead(Look::Alive, false));
        assert!(is_dead(Look::Failed, true) && is_dead(Look::Failed, false));
        assert!(is_dead(Look::Silent, false), "frozen while being made");
    }
}
