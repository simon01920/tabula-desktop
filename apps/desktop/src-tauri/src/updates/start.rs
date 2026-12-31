// SPDX-License-Identifier: AGPL-3.0-only
//! The first thing a start does, before the web view and the database (UPDATES §5.4 and §5.7): the lock, then the marks
//! of the last run, then the decision what kind of start this is.

use std::fs::{self, File, TryLockError};
use std::path::Path;
use std::thread;
use std::time::Duration;

use semver::Version;
use serde::{Deserialize, Serialize};

use super::core::{DAY, MINUTE};
use super::record::Record;
use super::status::PrepareReason;

/// Held by a running Tabula, by the recovery mode, and for a moment by whoever asks. The system gives it back also
/// after a crash.
const LOCK: &str = "run.lock";
/// An installation that is younger may still be running.
const INSTALLING: i64 = 3 * MINUTE;
/// How old a mark can be when the installer or the guard starts Tabula: the longest that the guard waits.
const COMES_BACK: i64 = 20 * MINUTE;
/// How long an update waits before the next start installs it first.
const WAITED: i64 = 3 * DAY;
/// Starts of one version that ended abnormally, one after the other, before the recovery mode.
const CRASHES: u32 = 2;
/// An argument for the program that the guard starts.
pub const AFTER_GUARD: &str = "--after-guard";

pub struct Lock(#[allow(dead_code, reason = "held, not used")] File);

impl Lock {
    /// `Ok(None)`: another one holds it.
    pub fn take(directory: &Path) -> std::io::Result<Option<Self>> {
        fs::create_dir_all(directory)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join(LOCK))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(Lock(file))),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    /// For a start that the running copy has not taken over: that one is just leaving, or the guard was looking.
    pub fn wait(directory: &Path, patience: Duration) -> std::io::Result<Option<Self>> {
        let step = Duration::from_millis(100);
        for _ in 0..=patience.as_millis() / step.as_millis() {
            if let Some(lock) = Lock::take(directory)? {
                return Ok(Some(lock));
            }
            thread::sleep(step);
        }
        Ok(None)
    }
}

/// When an installation takes place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Occasion {
    Restart,
    Quit,
    Tray,
    NextStart,
    Repair,
}

impl From<PrepareReason> for Occasion {
    fn from(reason: PrepareReason) -> Self {
        match reason {
            PrepareReason::Restart => Occasion::Restart,
            PrepareReason::Quit => Occasion::Quit,
            PrepareReason::Tray => Occasion::Tray,
        }
    }
}

impl Occasion {
    /// Whether Tabula comes back, and so whether the guard is needed.
    pub fn comes_back(self) -> bool {
        self != Occasion::Quit
    }

    /// For the installer, after its `/UPDATE`: `/S` shows nothing, `/P` only a progress window, `/R` starts Tabula again.
    /// None of them can ask for administrator rights: the installer is built for one user (`installMode: currentUser`).
    pub fn installer_options(self) -> &'static [&'static str] {
        match self {
            Occasion::Restart | Occasion::Tray => &["/S", "/R"],
            Occasion::Quit => &["/S"],
            Occasion::NextStart | Occasion::Repair => &["/P", "/R"],
        }
    }
}

/// The mark "installing": written just before the installer starts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Installing {
    pub from: Version,
    pub to: Version,
    pub at: i64,
    pub occasion: Occasion,
}

/// A start that has not proved healthy yet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Started {
    pub version: Version,
    pub at: i64,
    pub hidden: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Crashes {
    pub version: Version,
    pub count: u32,
}

/// Where the window was.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_maximized: bool,
    /// The open page: `/tasks`.
    pub path: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Arguments {
    /// The guard started this one, because the installation did not.
    pub by_guard: bool,
    /// Started without a link: neither a reminder nor anything else waits for the window.
    pub is_plain: bool,
}

impl Arguments {
    pub fn read(arguments: impl Iterator<Item = String>) -> Self {
        let mut read = Arguments {
            by_guard: false,
            is_plain: true,
        };
        for argument in arguments.skip(1) {
            if argument == AFTER_GUARD {
                read.by_guard = true;
            } else {
                read.is_plain = false;
            }
        }
        read
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Ordinary {
        /// In the tray, without a window: the installation came from there.
        is_hidden: bool,
        /// The version whose installation failed.
        failed: Option<Version>,
        /// An update has waited long enough: install it before anything opens.
        installs: bool,
    },
    /// The installer is at work: say so and leave.
    Updating,
    /// This version ended abnormally twice in a row.
    Recovery,
}

/// Reads and writes the marks. Only for the holder of the lock.
pub fn begin(record: &mut Record, current: &Version, now: i64, arguments: Arguments) -> Kind {
    let (mut is_hidden, mut failed) = (false, None);
    if let Some(mark) = record.installing.clone() {
        // Later it is the student who starts it, and wants to see it.
        let age = now.saturating_sub(mark.at);
        let is_from_tray = mark.occasion == Occasion::Tray && (0..COMES_BACK).contains(&age);
        if mark.to == *current {
            // The new version never ends because of its own mark. `Record::installing` stays until it is healthy.
            is_hidden = is_from_tray;
        } else if !arguments.by_guard && (0..INSTALLING).contains(&age) {
            return Kind::Updating;
        } else {
            record.installing = None;
            // Otherwise somebody installed another version by hand.
            if mark.from == *current {
                is_hidden = is_from_tray && arguments.by_guard;
                let count = record.failures.entry(mark.to.clone()).or_default();
                *count = count.saturating_add(1);
                failed = Some(mark.to);
            }
        }
    }

    let before = record
        .crashes
        .take()
        .filter(|crashes| crashes.version == *current);
    let has_crashed = record
        .start
        .take()
        .is_some_and(|start| start.version == *current);
    let count = before.map_or(0, |crashes| crashes.count) + u32::from(has_crashed);
    if count > 0 {
        record.crashes = Some(Crashes {
            version: current.clone(),
            count: count.min(CRASHES),
        });
    }
    if count >= CRASHES {
        return Kind::Recovery;
    }
    mark_start(record, current, now, is_hidden);
    let waited = record.known.as_ref().filter(|known| known.downloaded);
    Kind::Ordinary {
        is_hidden,
        installs: failed.is_none()
            && arguments.is_plain
            && !arguments.by_guard
            && waited.is_some_and(|known| now.saturating_sub(known.since) >= WAITED),
        failed,
    }
}

pub fn mark_start(record: &mut Record, current: &Version, now: i64, hidden: bool) {
    record.start = Some(Started {
        version: current.clone(),
        at: now,
        hidden,
    });
}
