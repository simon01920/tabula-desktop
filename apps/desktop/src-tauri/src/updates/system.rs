// SPDX-License-Identifier: AGPL-3.0-only
//! What the updater asks of the computer. The tests put their own answers in its place.

use std::io;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Runtime};
use tauri_plugin_updater::{Update, UpdaterBuilder, UpdaterExt};

use super::status::{PrepareReason, UpdateError};

pub trait System: Send + Sync {
    /// Milliseconds since 1970.
    fn now(&self) -> i64;
    /// Whether the connection costs money or volume. "Unknown" is not metered.
    fn is_metered(&self) -> bool;
    /// Bytes that this user may still write there.
    fn free_space(&self, directory: &Path) -> io::Result<u64>;
    /// Whether the app may replace itself without an administrator password.
    fn is_writable(&self) -> bool;
    /// Of the student, the first choice first: `sk-SK`, `sk`, …
    fn languages(&self) -> Vec<String>;
    /// Knows the running version and program.
    fn updater(&self) -> UpdaterBuilder;
    /// Steps 3 and 5 to 9 of UPDATES §5.3. `bytes` were verified a moment ago, and `update` verifies them again. When it
    /// succeeds, this program ends.
    fn install(
        &self,
        update: &Update,
        bytes: &[u8],
        reason: PrepareReason,
    ) -> Result<(), UpdateError>;
}

pub struct Computer<R: Runtime>(pub AppHandle<R>);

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

    #[cfg(windows)]
    fn languages(&self) -> Vec<String> {
        use windows::System::UserProfile::GlobalizationPreferences;
        let tags = GlobalizationPreferences::Languages().into_iter().flatten();
        tags.flat_map(|tag| both(&tag.to_string())).collect()
    }

    // shortcut: English notes; read NSLocale when macOS is built and can be tried.
    #[cfg(not(windows))]
    fn languages(&self) -> Vec<String> {
        both("en")
    }

    fn updater(&self) -> UpdaterBuilder {
        self.0.updater_builder()
    }

    // The seam for step 3 of UPDATES §10: come to rest, back up, close, mark, guard, and `update.install`.
    fn install(&self, _: &Update, _: &[u8], _: PrepareReason) -> Result<(), UpdateError> {
        Err(UpdateError::Internal)
    }
}

/// `sk-SK` and `sk`.
fn both(tag: &str) -> Vec<String> {
    let short = tag.split('-').next().unwrap_or(tag);
    vec![tag.to_owned(), short.to_owned()]
}

/// Opens one of the compiled-in addresses in the student's browser.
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
