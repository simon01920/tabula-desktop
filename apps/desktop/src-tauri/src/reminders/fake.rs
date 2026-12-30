// SPDX-License-Identifier: AGPL-3.0-only
//! A system in memory that writes down what it is given. It behaves as Windows was seen to behave: the same tag twice is
//! two toasts, a past time is refused, and an app it does not know loses its scheduled toasts without an error.

use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::texts::Style;
use super::{Allowed, Held, Kind, Platform, Refused, Toast, lock};

#[cfg_attr(not(test), allow(dead_code, reason = "read by the tests"))]
pub struct State {
    pub allowed: Allowed,
    /// Whether the first toast makes the app known.
    pub learns: bool,
    pub budget: usize,
    /// `None`: the computer's clock.
    pub now: Option<i64>,
    pub held: Vec<Toast>,
    pub shown: Vec<Toast>,
    /// The first toasts: whether each was visible.
    pub introduced: Vec<bool>,
    /// Calls that changed something.
    pub writes: usize,
}

pub struct Fake {
    kind: Kind,
    /// Set when a given clock advances.
    started: Option<Instant>,
    pub state: Mutex<State>,
}

impl Fake {
    pub fn new(kind: Kind, now: Option<i64>, now_runs: bool) -> Self {
        let state = State {
            allowed: Allowed::Unknown,
            learns: true,
            budget: 60,
            now,
            held: Vec::new(),
            shown: Vec::new(),
            introduced: Vec::new(),
            writes: 0,
        };
        Fake {
            kind,
            started: now_runs.then(Instant::now),
            state: Mutex::new(state),
        }
    }

    /// Runs `body` after everything that is due has fired.
    fn with<T>(&self, body: impl FnOnce(&mut State, i64) -> T) -> T {
        let mut state = lock(&self.state);
        let millis = |time: Duration| i64::try_from(time.as_millis()).unwrap_or(i64::MAX);
        let now = match state.now {
            Some(now) => now + self.started.map_or(0, |started| millis(started.elapsed())),
            None => SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, millis),
        };
        let held = std::mem::take(&mut state.held);
        let (due, waiting) = held.into_iter().partition(|toast| toast.held.at <= now);
        state.held = waiting;
        if state.allowed != Allowed::Unknown {
            state.shown.extend::<Vec<_>>(due);
        }
        body(&mut state, now)
    }

    fn take(list: &mut Vec<Toast>, toasts: &[Held]) {
        for toast in toasts {
            if let Some(index) = list.iter().position(|other| other.held == *toast) {
                list.remove(index);
            }
        }
    }
}

fn marks(toasts: &[Toast]) -> Vec<Held> {
    toasts.iter().map(|toast| toast.held.clone()).collect()
}

impl Platform for Fake {
    fn kind(&self) -> Kind {
        self.kind
    }

    fn budget(&self) -> usize {
        lock(&self.state).budget
    }

    fn style(&self) -> Style {
        Style::ENGLISH
    }

    fn allowed(&self) -> Allowed {
        lock(&self.state).allowed
    }

    fn introduce(&self, _: &[String], visible: bool) -> Result<(), Refused> {
        self.with(|state, _| {
            state.introduced.push(visible);
            if state.learns {
                state.allowed = Allowed::Yes;
            }
            Ok(())
        })
    }

    fn held(&self) -> Result<Vec<Held>, Refused> {
        self.with(|state, _| Ok(marks(&state.held)))
    }

    fn cancel(&self, toasts: &[Held]) -> Result<(), Refused> {
        self.with(|state, _| {
            state.writes += 1;
            Self::take(&mut state.held, toasts);
            Ok(())
        })
    }

    fn shown(&self) -> Result<Vec<Held>, Refused> {
        self.with(|state, _| Ok(marks(&state.shown)))
    }

    fn retract(&self, toasts: &[Held]) -> Result<(), Refused> {
        self.with(|state, _| {
            state.writes += 1;
            Self::take(&mut state.shown, toasts);
            Ok(())
        })
    }

    fn add(&self, toast: &Toast) -> Result<(), Refused> {
        self.with(|state, now| {
            if toast.held.at <= now {
                return Err(Refused("the time has passed".to_owned()));
            }
            state.writes += 1;
            state.held.push(toast.clone());
            Ok(())
        })
    }

    fn show(&self, toast: &Toast) -> Result<(), Refused> {
        self.with(|state, _| {
            state.writes += 1;
            state.shown.push(toast.clone());
            Ok(())
        })
    }
}
