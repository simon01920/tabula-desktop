// SPDX-License-Identifier: AGPL-3.0-only
//! The signed manifest, UPDATES §3.3 and §4.1.
//!
//! Which keys may sign is decided by the kind of object, before anybody looks at which of them did: manifests only the
//! manifest key or the spare, programs only the main key or the spare. The content names its kind as well.

use std::collections::{BTreeMap, BTreeSet};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::Deserialize;
use serde_json::Value;

use super::record::Record;
use super::status::Channel;

const KIND: &str = "tabula.update-manifest";
/// How far a manifest may be ahead of this computer's clock, in seconds.
const AHEAD: i64 = 2 * 24 * 60 * 60;
/// Of the release notes: hostile ones must not fill the screen.
const LINES: usize = 10;
const LINE: usize = 200;

/// The entry of this system in a manifest.
pub const TARGET: &str = if cfg!(target_os = "macos") {
    "darwin-aarch64"
} else if cfg!(target_arch = "aarch64") {
    "windows-aarch64"
} else {
    "windows-x86_64"
};

struct Key {
    /// As in the `.pub` file: base64 of two lines of text.
    text: String,
    /// Its second line, without the free comment: names the key in the record.
    id: String,
    /// The key itself, without the number that signatures name it by.
    material: Vec<u8>,
    key: PublicKey,
}

/// The public halves. A build without all three kinds never looks for updates. A hand-over release knows two main and two
/// manifest keys, the old one and the new one.
pub struct Keys {
    main: Vec<Key>,
    manifest: Vec<Key>,
    spare: Key,
}

fn decode(text: &str) -> Option<String> {
    String::from_utf8(STANDARD.decode(text.trim()).ok()?).ok()
}

impl Key {
    fn new(text: &str) -> Option<Self> {
        let lines = decode(text)?;
        // Refuses another length than 42 bytes and an unknown kind of key.
        let key = PublicKey::decode(&lines).ok()?;
        let id = lines.lines().nth(1)?.trim();
        // Two bytes for the kind of key, eight for its number.
        let material = STANDARD.decode(id).ok()?.get(10..)?.to_vec();
        Some(Key {
            text: text.trim().to_owned(),
            id: id.to_owned(),
            material,
            key,
        })
    }

    /// Whether the signature names this key. It proves nothing yet.
    fn is_named_by(&self, signature: &Signature) -> bool {
        self.key.verify_stream(signature).is_ok()
    }
}

impl Keys {
    /// `None` when a kind is missing, or when one is damaged or named twice, which would join their roles.
    pub fn new(main: &[&str], manifest: &[&str], spare: &str) -> Option<Self> {
        let read = |keys: &[&str]| {
            keys.iter()
                .map(|key| Key::new(key))
                .collect::<Option<Vec<_>>>()
        };
        let keys = Keys {
            main: read(main)?,
            manifest: read(manifest)?,
            spare: Key::new(spare)?,
        };
        let all = keys.main.iter().chain(&keys.manifest).chain([&keys.spare]);
        let different: BTreeSet<_> = all.map(|key| &key.material).collect();
        let is_right = !main.is_empty()
            && !manifest.is_empty()
            && different.len() == main.len() + manifest.len() + 1;
        is_right.then_some(keys)
    }

    /// The public key to check a program file with: of those that may sign one, the one its signature names.
    pub fn for_program(&self, signature: &str) -> Option<&str> {
        let signature = Signature::decode(&decode(signature)?).ok()?;
        let key = self
            .main
            .iter()
            .chain([&self.spare])
            .find(|key| key.is_named_by(&signature));
        key.map(|key| key.text.as_str())
    }
}

#[derive(Deserialize)]
struct Envelope {
    format: u32,
    manifest: String,
    signature: String,
}

#[derive(Deserialize)]
struct Text {
    version: Version,
    pub_date: Option<String>,
    platforms: BTreeMap<String, Entry>,
    tabula: Ours,
}

#[derive(Clone, Deserialize)]
pub struct Entry {
    pub url: String,
    pub signature: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Ours {
    kind: String,
    channel: Channel,
    sequence: i64,
    bytes: BTreeMap<String, u64>,
    #[serde(default)]
    notes: Notes,
    rollout: u8,
    #[serde(default)]
    withdrawn: Vec<Version>,
    security_minimum: Option<Version>,
    database_schema: u32,
    #[serde(default)]
    manual_only: bool,
}

/// Lines per language.
pub type Notes = BTreeMap<String, Vec<String>>;

/// One whose signature and kind are right.
#[derive(Clone)]
pub struct Manifest {
    /// The published file, to be kept and checked again.
    pub envelope: String,
    /// The signed text, for the plugin.
    pub raw: Value,
    pub version: Version,
    pub channel: Channel,
    /// The time of signing in seconds.
    pub sequence: i64,
    pub published_at: i64,
    /// The file for this system and its size, unless it was not built.
    pub entry: Option<(Entry, u64)>,
    pub notes: Notes,
    pub rollout: u8,
    pub withdrawn: Vec<Version>,
    pub security_minimum: Option<Version>,
    pub database_schema: u32,
    pub manual_only: bool,
    /// The public key that signed it.
    pub signer: String,
    /// The manifest keys that this one replaces: those of the build, when the spare key signed.
    pub replaces: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not ours, or not a manifest of this channel.
    Invalid,
    /// An older one than was seen before.
    Old,
    /// Dated too far ahead of this computer's clock.
    TooNew,
}

impl Manifest {
    /// Signature and kind only: also for a manifest read back from disk.
    pub fn open(envelope: &str, keys: &Keys, record: &Record) -> Option<Self> {
        let file: Envelope = serde_json::from_str(envelope).ok()?;
        let signature = Signature::decode(&decode(&file.signature)?).ok()?;
        let manifests = keys.manifest.iter();
        let manifests = manifests.filter(|key| !record.retired.contains(&key.id));
        let signer = manifests
            .chain([&keys.spare])
            .find(|key| key.is_named_by(&signature))?;
        signer
            .key
            .verify(file.manifest.as_bytes(), &signature, false)
            .ok()?;

        // One reading for us and for the plugin, so that both see the same values.
        let raw: Value = serde_json::from_str(&file.manifest).ok()?;
        if file.format != 1 || raw["tabula"]["kind"] != KIND {
            return None;
        }
        let text: Text = serde_json::from_value(raw.clone()).ok()?;
        let ours = text.tabula;
        let is_plain = text.version.pre.is_empty() && text.version.build.is_empty();
        if ours.kind != KIND || !is_plain {
            return None;
        }
        let published = text
            .pub_date
            .and_then(|date| date.parse::<jiff::Timestamp>().ok());
        let entry = text.platforms.get(TARGET).cloned();
        let is_spare = signer.id == keys.spare.id;
        Some(Manifest {
            envelope: envelope.to_owned(),
            raw,
            version: text.version,
            channel: ours.channel,
            sequence: ours.sequence,
            published_at: published.map_or(ours.sequence.saturating_mul(1000), |time| {
                time.as_millisecond()
            }),
            entry: entry.zip(ours.bytes.get(TARGET).copied()),
            notes: ours.notes,
            rollout: ours.rollout,
            withdrawn: ours.withdrawn,
            security_minimum: ours.security_minimum,
            database_schema: ours.database_schema,
            manual_only: ours.manual_only,
            signer: signer.id.clone(),
            replaces: if is_spare {
                keys.manifest.iter().map(|key| key.id.clone()).collect()
            } else {
                Vec::new()
            },
        })
    }

    /// One from the network: signature, kind, channel, sequence, in this order. `now` in milliseconds.
    pub fn accept(envelope: &str, keys: &Keys, record: &Record, now: i64) -> Result<Self, Refusal> {
        let manifest = Self::open(envelope, keys, record).ok_or(Refusal::Invalid)?;
        if manifest.channel != record.channel {
            return Err(Refusal::Invalid);
        }
        if manifest.sequence > (now / 1000).saturating_add(AHEAD) {
            return Err(Refusal::TooNew);
        }
        let highest = record.highest(manifest.channel, &manifest.signer);
        if highest.is_some_and(|highest| manifest.sequence < highest) {
            return Err(Refusal::Old);
        }
        Ok(manifest)
    }

    pub fn is_after(&self, built_at: i64) -> bool {
        self.sequence >= built_at
    }
}

/// The notes in the first of these languages that has them, else in English, and that language. They are shown as plain
/// text; control and direction characters go, long ones are cut.
pub fn notes_in(notes: &Notes, languages: &[String]) -> (Vec<String>, String) {
    let english = "en".to_owned();
    let wanted = languages.iter().chain([&english]);
    let found = wanted
        .into_iter()
        .find_map(|name| notes.get_key_value(name));
    let Some((language, lines)) = found else {
        return (Vec::new(), english);
    };
    let is_plain = |character: &char| {
        !character.is_control()
            && !matches!(character, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    let lines = lines.iter().take(LINES);
    let lines = lines.map(|line| line.chars().filter(is_plain).take(LINE).collect());
    (lines.collect(), language.clone())
}
