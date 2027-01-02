// SPDX-License-Identifier: AGPL-3.0-only
//! Where updates come from and which keys count: compiled in. Without it, as in every development build, nothing of this
//! module does anything.
//!
//! Only a build with the `dev-switches` feature can be pointed somewhere else, for the tests with installed builds
//! (UPDATES §8): by `update-site.json` in its data folder, because the installer starts the app without the environment.

use std::path::Path;
use std::time::Duration;

use super::manifest::Keys;
use crate::state::DEV;

/// The public halves of the manifest key and the spare key, as in their `.pub` files. The main one is `pubkey` in
/// `tauri.release.conf.json`. Empty until the owner has made them (UPDATES §9). A hand-over release also names the
/// old main and manifest keys, unless they leaked.
const MANIFEST_KEYS: &[&str] = &[];
const OLD_MAIN_KEYS: &[&str] = &[];
const SPARE_KEY: &str = "";
/// Changes with the keys: `-2`, …: UPDATES §4.1, "generations".
const GENERATION: &str = "";
/// Where the manifests lie: GitHub, then the project's own domain.
pub const HOSTS: [&str; 2] = [
    "https://github.com/simon01920/tabula-desktop/releases/download/updates",
    "https://tabula.simondev.app/updates",
];
pub const RELEASES: &str = "https://github.com/simon01920/tabula-desktop/releases";

/// Before the first look, counted from when Today is there; and between looks at the clock.
const TICK: Duration = Duration::from_secs(60);
/// How long the window must have been closed before an installation from the tray.
const RESTING: Duration = Duration::from_secs(30 * 60);

pub struct Site {
    pub keys: Keys,
    /// Of the manifests, per channel, in the order they are asked.
    pub stable: Vec<String>,
    pub beta: Vec<String>,
    pub tick: Duration,
    pub resting: Duration,
    /// `http://127.0.0.1` is allowed too.
    #[cfg(any(test, debug_assertions, feature = "dev-switches"))]
    pub is_local: bool,
    /// Whether administrator rights stand in the way. Always, except for a test that asks otherwise.
    pub minds_rights: bool,
}

pub fn addresses(channel: &str) -> Vec<String> {
    HOSTS
        .map(|host| format!("{host}/latest-{channel}{GENERATION}.json"))
        .to_vec()
}

impl Site {
    /// `directory`: the app's local data folder.
    pub fn of(config: &tauri::Config, directory: &Path) -> Option<Self> {
        #[cfg(feature = "dev-switches")]
        if let Some(site) = test::read(directory) {
            return Some(site);
        }
        let _ = directory;
        let main = config.plugins.0.get("updater")?["pubkey"].as_str()?;
        let keys = Keys::new(&[&[main], OLD_MAIN_KEYS].concat(), MANIFEST_KEYS, SPARE_KEY)?;
        (!DEV).then(|| Site {
            keys,
            stable: addresses("stable"),
            beta: addresses("beta"),
            tick: TICK,
            resting: RESTING,
            #[cfg(any(test, debug_assertions, feature = "dev-switches"))]
            is_local: false,
            minds_rights: true,
        })
    }
}

/// Points of a start where a test can break a version (UPDATES §8, test 13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Start,
    Migration,
    Interface,
}

#[cfg(not(feature = "dev-switches"))]
pub fn break_at(_: Point, _: &Path, _: &semver::Version) {}

#[cfg(feature = "dev-switches")]
pub use test::break_at;

#[cfg(feature = "dev-switches")]
mod test {
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::time::Duration;

    use serde::Deserialize;

    use super::{Point, Site};
    use crate::updates::manifest::Keys;

    #[derive(Deserialize)]
    struct File {
        main: String,
        manifest: String,
        spare: String,
        stable: Vec<String>,
        beta: Vec<String>,
        /// Seconds.
        tick: u64,
        resting: u64,
        #[serde(default)]
        minds_rights: bool,
        /// Per version: `start`, `migration`, `interface` or `hang`.
        #[serde(default)]
        breaks: BTreeMap<String, String>,
    }

    fn file(directory: &Path) -> Option<File> {
        let text = std::fs::read(directory.join("update-site.json")).ok()?;
        serde_json::from_slice(&text).ok()
    }

    pub fn read(directory: &Path) -> Option<Site> {
        let file = file(directory)?;
        Some(Site {
            keys: Keys::new(&[&file.main], &[&file.manifest], &file.spare)?,
            stable: file.stable,
            beta: file.beta,
            tick: Duration::from_secs(file.tick.max(1)),
            resting: Duration::from_secs(file.resting),
            is_local: true,
            minds_rights: file.minds_rights,
        })
    }

    pub fn break_at(point: Point, directory: &Path, version: &semver::Version) {
        let file = file(directory);
        let wanted = file.and_then(|file| file.breaks.get(&version.to_string()).cloned());
        match (wanted.as_deref(), point) {
            (Some("start"), Point::Start)
            | (Some("migration"), Point::Migration)
            | (Some("interface"), Point::Interface) => std::process::abort(),
            (Some("hang"), Point::Migration) => loop {
                std::thread::sleep(Duration::from_secs(60));
            },
            _ => {}
        }
    }
}
