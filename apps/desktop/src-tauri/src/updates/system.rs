// SPDX-License-Identifier: AGPL-3.0-only
//! What the updater asks of the computer. The tests put their own answers in its place.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_updater::{Update, UpdaterBuilder, UpdaterExt};

use super::guard;
use super::start::{Occasion, Place};
use super::status::UpdateError;
use crate::MAIN;
use crate::commands::{Today, today_view};
use crate::state::AppState;

pub trait System: Send + Sync {
    /// Milliseconds since 1970.
    fn now(&self) -> i64;
    /// Whether the connection costs money or volume. "Unknown" is not metered.
    fn is_metered(&self) -> bool;
    /// Bytes that this user may still write there.
    fn free_space(&self, directory: &Path) -> io::Result<u64>;
    /// Whether the app may replace itself without an administrator password.
    fn is_writable(&self) -> bool;
    /// Whether this program runs with administrator rights. Then it never starts an installer: the file lies in a folder that
    /// ordinary programs can write to, and one of them could gain those rights. And with another person's password the
    /// update would land in that person's folders.
    fn is_administrator(&self) -> bool;
    /// Of the student, the first choice first: `sk-SK`, `sk`, …
    fn languages(&self) -> Vec<String>;
    /// Knows the running version and program.
    fn updater(&self) -> UpdaterBuilder;

    // The steps of an installation, UPDATES §5.3, in this order. The tests write them down.

    /// Waits for a running save, then takes the verified backup. `Busy` or `Backup`.
    fn back_up(&self) -> Result<(), UpdateError>;
    /// Where the window is, to open it there again.
    fn place(&self) -> Option<Place>;
    /// Starts the guard beside the app, which brings Tabula back after a failure. Its files go into `directory`.
    fn start_guard(&self, directory: &Path) -> Result<(), UpdateError>;
    /// Reminders, store, window and tray, as at the end of the app.
    fn close(&self);
    /// Takes `close` back.
    fn reopen(&self);
    /// Starts the installer with the options that `update` was made with. `bytes` were verified a moment ago, and
    /// `update` verifies them again. On Windows this ends the program when it succeeds.
    fn run_installer(&self, update: &Update, bytes: &[u8]) -> Result<(), UpdateError>;
    /// The program was exchanged while this one runs (macOS).
    fn leave(&self, occasion: Occasion);

    /// Whether nobody has used the app for `resting` and nothing is due (UPDATES §5.3).
    fn is_resting(&self, resting: Duration) -> bool;
}

pub struct Computer<R: Runtime> {
    pub app: AppHandle<R>,
    /// The folder of the student's database.
    pub profile: PathBuf,
    /// Takes the tray icon away for good, or brings it back.
    pub tray: fn(&AppHandle<R>, bool),
    /// False only for the tests with installed builds: a hosted runner works as administrator.
    pub minds_rights: bool,
}

impl<R: Runtime> System for Computer<R> {
    fn now(&self) -> i64 {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        since.map_or(0, |time| {
            i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
        })
    }

    #[cfg(windows)]
    fn is_metered(&self) -> bool {
        use windows::Networking::Connectivity::{NetworkCostType, NetworkInformation};
        let ask = || {
            let cost = NetworkInformation::GetInternetConnectionProfile()?.GetConnectionCost()?;
            let kind = cost.NetworkCostType()?;
            let is_counted = kind == NetworkCostType::Fixed || kind == NetworkCostType::Variable;
            Ok::<_, windows::core::Error>(
                is_counted || cost.Roaming()? || cost.BackgroundDataUsageRestricted()?,
            )
        };
        ask().unwrap_or(false)
    }

    // shortcut: every connection counts as unmetered; read NWPath.isExpensive when macOS is built and can be tried.
    #[cfg(not(windows))]
    fn is_metered(&self) -> bool {
        false
    }

    fn free_space(&self, directory: &Path) -> io::Result<u64> {
        fs4::available_space(directory)
    }

    /// Installed for one user, whose folder is always writable.
    #[cfg(windows)]
    fn is_writable(&self) -> bool {
        true
    }

    /// The bundle is swapped inside the folder that holds it.
    #[cfg(not(windows))]
    fn is_writable(&self) -> bool {
        let program = std::env::current_exe().unwrap_or_default();
        let bundle = program
            .ancestors()
            .find(|path| path.extension().is_some_and(|end| end == "app"));
        let Some(folder) = bundle.and_then(Path::parent) else {
            return false;
        };
        let probe = folder.join(format!(".tabula-{}", std::process::id()));
        std::fs::create_dir(&probe)
            .and_then(|()| std::fs::remove_dir(&probe))
            .is_ok()
    }

    fn is_administrator(&self) -> bool {
        self.minds_rights && has_administrator_rights()
    }

    fn languages(&self) -> Vec<String> {
        languages()
    }

    fn updater(&self) -> UpdaterBuilder {
        // By itself it would take the tray icon and the instance lock away before it knows whether the installer starts.
        self.app.updater_builder().on_before_exit(|| {})
    }

    fn back_up(&self) -> Result<(), UpdateError> {
        let state = self.app.try_state::<AppState>();
        match state.map(|state| state.back_up(REST)) {
            Some(Ok(true)) => Ok(()),
            Some(Err(error)) => Err(error),
            // Not open yet, or it cannot be opened: then the files as they are.
            Some(Ok(false)) | None => copy_files(&self.profile).map_err(|_| UpdateError::Backup),
        }
    }

    fn place(&self) -> Option<Place> {
        let window = self.app.get_webview_window(MAIN)?;
        let (position, size) = (window.outer_position().ok()?, window.inner_size().ok()?);
        Some(Place {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
            is_maximized: window.is_maximized().unwrap_or(false),
            path: window
                .url()
                .map_or_else(|_| "/".to_owned(), |url| url.path().to_owned()),
        })
    }

    fn start_guard(&self, directory: &Path) -> Result<(), UpdateError> {
        // The macOS updater exchanges the program while this one runs, and tells whether it succeeded.
        if cfg!(windows) {
            guard::start(directory).map_err(|_| UpdateError::Blocked)?;
        }
        Ok(())
    }

    // At the next start and in the recovery mode there is no `AppState` yet: then nothing is open, and what comes later
    // makes its own window and tray icon.
    fn close(&self) {
        if let Some(state) = self.app.try_state::<AppState>() {
            self.show(&state, false);
            state.pause();
        }
    }

    fn reopen(&self) {
        if let Some(state) = self.app.try_state::<AppState>() {
            // What went wrong is then the answer to every command, as after a start.
            let _ = state.reopen();
            self.show(&state, true);
        }
    }

    fn run_installer(&self, update: &Update, bytes: &[u8]) -> Result<(), UpdateError> {
        use tauri_plugin_updater::Error;
        update.install(bytes).map_err(|error| match error {
            Error::Io(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                UpdateError::Blocked
            }
            Error::Io(error) if error.kind() == io::ErrorKind::NotFound => UpdateError::Blocked,
            Error::Minisign(_)
            | Error::MissingSignedVersion
            | Error::SignedVersionMismatch { .. } => UpdateError::Verification,
            _ => UpdateError::Installer,
        })
    }

    fn leave(&self, occasion: Occasion) {
        match occasion {
            Occasion::Quit => self.app.exit(0),
            // Not `restart`: only this one is sure to deliver the events of an orderly end.
            Occasion::Restart | Occasion::Tray => self.app.request_restart(),
            // The event loop does not run yet, so nobody would act on a request.
            Occasion::NextStart | Occasion::Repair => self.app.restart(),
        }
    }

    fn is_resting(&self, resting: Duration) -> bool {
        let Some(state) = self.app.try_state::<AppState>() else {
            return false;
        };
        let (Ok(data), now) = (state.data(), state.now()) else {
            return false;
        };
        let is_closed = state.hidden_for().is_some_and(|time| time >= resting);
        is_closed && {
            let today = today_view(&data, &state.calendar(), now);
            let reminders = state
                .reminders()
                .status(&data, &state.calendar(), &|| state.now());
            nothing_is_due(&today, reminders.next.map(|next| next.at), now)
        }
    }
}

/// How long an installation waits for a save that is under way.
const REST: Duration = Duration::from_secs(10);
/// No lesson runs or begins in this time, and no reminder comes in that one.
const LESSON: i64 = 15 * 60_000;
const REMINDER: i64 = 10 * 60_000;

pub fn nothing_is_due(today: &Today, reminder: Option<i64>, now: i64) -> bool {
    let is_free = today.current.is_none() && today.until_next_ms.is_none_or(|time| time > LESSON);
    is_free && reminder.is_none_or(|at| at > now.saturating_add(REMINDER))
}

impl<R: Runtime> Computer<R> {
    /// Window and tray icon. The window comes back only if it was there.
    fn show(&self, state: &AppState, is_shown: bool) {
        // It must be gone before the installer runs: that ends this process at once, Windows would keep the icon, and the
        // new version adds its own.
        (self.tray)(&self.app, is_shown);
        // Best effort: nobody is there to report to.
        let stays_closed = state.hidden_for().is_some();
        if let Some(window) = self.app.get_webview_window(MAIN)
            && !stays_closed
        {
            let _ = if is_shown {
                window.show()
            } else {
                window.hide()
            };
        }
    }
}

/// The database files as they are, without opening them: for a version that cannot even start. One copy is kept.
fn copy_files(profile: &Path) -> io::Result<()> {
    let target = profile.join("before-repair");
    let entries = match std::fs::read_dir(profile) {
        Ok(entries) => entries,
        // Nothing to lose yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    match std::fs::remove_dir_all(&target) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => std::fs::create_dir_all(&target)?,
    }
    for entry in entries {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with("tabula.db") {
            std::fs::copy(entry.path(), target.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// Asks for the right to write where only administrators may. Nothing is written.
#[cfg(windows)]
fn has_administrator_rights() -> bool {
    let machine = windows_registry::LOCAL_MACHINE;
    machine.options().write().open("SOFTWARE").is_ok()
}

// shortcut: nobody starts a macOS app as root; look at the user ID when macOS is built and can be tried.
#[cfg(not(windows))]
fn has_administrator_rights() -> bool {
    false
}

/// The folders the plugin leaves in the temporary folder: its copies of the installer.
pub fn leftovers() -> Vec<PathBuf> {
    let entries = std::fs::read_dir(std::env::temp_dir())
        .into_iter()
        .flatten()
        .flatten();
    let ours = entries.filter(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        name.starts_with("Tabula Desktop-") && name.contains("-updater-")
    });
    ours.map(|entry| entry.path()).collect()
}

#[cfg(windows)]
pub fn languages() -> Vec<String> {
    use windows::System::UserProfile::GlobalizationPreferences;
    let tags = GlobalizationPreferences::Languages().into_iter().flatten();
    tags.flat_map(|tag| both(&tag.to_string())).collect()
}

// shortcut: English; read NSLocale when macOS is built and can be tried.
#[cfg(not(windows))]
pub fn languages() -> Vec<String> {
    both("en")
}

/// `sk-SK` and `sk`.
fn both(tag: &str) -> Vec<String> {
    let short = tag.split('-').next().unwrap_or(tag);
    vec![tag.to_owned(), short.to_owned()]
}

/// Opens one of the compiled-in addresses in the student's browser, or a folder in the file manager.
pub fn open(address: &str) {
    let program = if cfg!(windows) {
        "explorer.exe"
    } else {
        "open"
    };
    if let Err(error) = std::process::Command::new(program).arg(address).spawn() {
        eprintln!("updates: no browser: {error}");
    }
}
