// SPDX-License-Identifier: AGPL-3.0-only
//! What is kept across restarts, in `updates/state.json`. Not in the database: the recovery of UPDATES §5.7 needs it
//! before the database opens. Nothing in it is trusted to choose a program: a waiting version is kept as its signed
//! manifest and checked again when it is read.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use semver::Version;
use serde::{Deserialize, Serialize};

use super::start::{Crashes, Installing, Place, Started};
use super::status::Channel;

const FILE: &str = "state.json";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Record {
    /// As chosen. It counts only together with `daily_check`.
    pub automatic: bool,
    pub daily_check: bool,
    pub channel: Channel,
    /// The highest sequence seen, per channel and per public key.
    pub highest: BTreeMap<String, BTreeMap<String, i64>>,
    /// Manifest keys that a manifest signed with the spare key has replaced.
    pub retired: BTreeSet<String>,
    pub last_success: Option<i64>,
    /// When the channel had no manifest yet.
    pub last_empty: Option<i64>,
    /// 1–100, drawn once and never sent.
    pub stage: Option<u8>,
    /// Of the newest manifest, so that a restart does not switch the online features on again.
    pub security_minimum: Option<Version>,
    pub known: Option<Known>,
    pub hidden: Option<Hidden>,
    /// Installations that failed.
    pub failures: BTreeMap<Version, u32>,
    /// Versions that are not tried by themselves before the given time.
    pub held: BTreeMap<Version, i64>,
    /// Set by the first healthy start after an installation, cleared by `update_seen`.
    pub updated_from: Option<String>,
    pub updated_while_closed: bool,
    /// The marks of `start`.
    pub installing: Option<Installing>,
    pub start: Option<Started>,
    pub crashes: Option<Crashes>,
    /// The last attempt to install from the tray.
    pub tray_at: Option<i64>,
    pub place: Option<Place>,
}

/// The newer version this computer knows of.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Known {
    pub envelope: String,
    /// Whether its file lies in the folder. The name follows from the version.
    pub downloaded: bool,
    pub scheduled: bool,
    /// When the file came.
    #[serde(default)]
    pub since: i64,
}

impl Known {
    /// Known, and not downloaded.
    pub fn only(envelope: &str) -> Self {
        Known {
            envelope: envelope.to_owned(),
            downloaded: false,
            scheduled: false,
            since: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hidden {
    pub version: Version,
    pub until: i64,
}

impl Default for Record {
    fn default() -> Self {
        Record {
            automatic: true,
            daily_check: true,
            channel: Channel::Stable,
            highest: BTreeMap::new(),
            retired: BTreeSet::new(),
            last_success: None,
            last_empty: None,
            stage: None,
            security_minimum: None,
            known: None,
            hidden: None,
            failures: BTreeMap::new(),
            held: BTreeMap::new(),
            updated_from: None,
            updated_while_closed: false,
            installing: None,
            start: None,
            crashes: None,
            tray_at: None,
            place: None,
        }
    }
}

fn name(channel: Channel) -> String {
    match channel {
        Channel::Stable => "stable",
        Channel::Beta => "beta",
    }
    .to_owned()
}

impl Record {
    /// A missing or damaged file means the defaults.
    pub fn load(directory: &Path) -> Self {
        let text = fs::read(directory.join(FILE)).unwrap_or_default();
        serde_json::from_slice(&text).unwrap_or_default()
    }

    /// Whole or not at all, also when the computer stops in between.
    pub fn save(&self, directory: &Path) -> io::Result<()> {
        write_whole(directory, FILE, &serde_json::to_vec_pretty(self)?)
    }

    pub fn highest(&self, channel: Channel, key: &str) -> Option<i64> {
        self.highest.get(&name(channel))?.get(key).copied()
    }

    pub fn remember(&mut self, channel: Channel, key: &str, sequence: i64) {
        let keys = self.highest.entry(name(channel)).or_default();
        let highest = keys.entry(key.to_owned()).or_insert(sequence);
        *highest = sequence.max(*highest);
    }

    /// In seconds. A replaced key no longer counts.
    pub fn newest(&self, channel: Channel) -> Option<i64> {
        let keys = self.highest.get(&name(channel))?;
        let valid = keys.iter().filter(|(key, _)| !self.retired.contains(*key));
        valid.map(|(_, sequence)| *sequence).max()
    }
}

/// Under a temporary name first, so that a half file never has the real one.
pub fn write_whole(directory: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let part = directory.join(format!("{name}.part"));
    let written = File::create(&part)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&part, directory.join(name)));
    if written.is_err() {
        // Best effort: the next start empties the folder.
        let _ = fs::remove_file(&part);
    }
    written
}
