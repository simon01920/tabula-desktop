// SPDX-License-Identifier: AGPL-3.0-only
//! The two lists. The **catalogue** is compiled into the signed app and names each pack with the hash of its manifest. The
//! **manifest** belongs to a pack, is downloaded with it, and names every file with size and hash. `tools/dictionaries`
//! writes both. Everything in a manifest is refused unless it is exactly what that tool writes.

use crate::state::notes::LANGUAGES;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MANIFEST: &str = "manifest.json";
pub const MAX_MANIFEST: usize = 64 * 1024;
pub const MAX_FILE: u64 = 20 * 1024 * 1024;
pub const MAX_PACK: u64 = 45 * 1024 * 1024;
const MAX_FILES: usize = 24;
/// British and American English are one pack.
const MAX_DICTIONARIES: usize = 2;
const MAX_TEXT: usize = 200;
/// Data and texts: nothing the system would run or open as a program.
const ENDINGS: [&str; 4] = ["aff", "dic", "md", "txt"];

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Offer {
    pub language: String,
    pub version: String,
    /// Of all files of the pack.
    pub bytes: u64,
    pub licence: String,
    /// The address where the original lies.
    pub source: String,
    pub manifest_sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalogue {
    format: u32,
    packs: Vec<Offer>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

/// The names of two files of the pack.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dictionary {
    pub rules: String,
    pub words: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: u32,
    pub language: String,
    pub version: String,
    pub licence: String,
    pub source: String,
    pub dictionaries: Vec<Dictionary>,
    pub files: Vec<File>,
}

pub fn sha256(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn is_hash(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// A name that is one plain file or folder on every system: letters, digits, `.`, `-` and `_`, no dot at either end.
fn is_plain(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with(['.', '-'])
        && !name.ends_with('.')
        && !name.contains("..")
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn is_file_name(name: &str) -> bool {
    let Some((stem, ending)) = name.rsplit_once('.') else {
        return false;
    };
    // Devices on Windows, whatever comes behind the first dot.
    let first = stem.split('.').next().unwrap_or(stem).to_ascii_uppercase();
    let is_device = ["CON", "PRN", "AUX", "NUL"].contains(&first.as_str())
        || (first.len() == 4 && (first.starts_with("COM") || first.starts_with("LPT")));
    is_plain(name) && !is_device && ENDINGS.contains(&ending) && !name.contains(".part")
}

/// Starts with a digit, so it cannot be a device either.
fn is_version(version: &str) -> bool {
    is_plain(version)
        && version.len() <= 32
        && version.as_bytes()[0].is_ascii_digit()
        && !version.ends_with("part")
}

fn is_label(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_TEXT && !text.contains(|c: char| c.is_control())
}

fn is_about(language: &str, version: &str, licence: &str, source: &str) -> bool {
    LANGUAGES.contains(&language)
        && is_version(version)
        && is_label(licence)
        && is_label(source)
        && source.starts_with("https://")
}

/// `None`: something in it is wrong, and then nothing of it counts.
pub fn catalogue(text: &str) -> Option<Vec<Offer>> {
    let Catalogue { format, packs } = serde_json::from_str(text).ok()?;
    let is_good = |(at, offer): (usize, &Offer)| {
        is_about(
            &offer.language,
            &offer.version,
            &offer.licence,
            &offer.source,
        ) && (1..=MAX_PACK).contains(&offer.bytes)
            && is_hash(&offer.manifest_sha256)
            && packs[..at]
                .iter()
                .all(|other| other.language != offer.language)
    };
    (format == 1 && packs.iter().enumerate().all(is_good)).then_some(packs)
}

impl Manifest {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_MANIFEST {
            return None;
        }
        let manifest: Manifest = serde_json::from_slice(bytes).ok()?;
        let files = &manifest.files;
        let is_listed = |name: &str, ending: &str| {
            name.ends_with(ending) && files.iter().any(|file| file.name == name)
        };
        let is_good = manifest.format == 1
            && is_about(
                &manifest.language,
                &manifest.version,
                &manifest.licence,
                &manifest.source,
            )
            && files.len() <= MAX_FILES
            && files.iter().enumerate().all(|(at, file)| {
                is_file_name(&file.name)
                    && file.bytes <= MAX_FILE
                    && is_hash(&file.sha256)
                    // Windows and macOS do not tell capitals from small letters.
                    && files[..at]
                        .iter()
                        .all(|other| !other.name.eq_ignore_ascii_case(&file.name))
            })
            && manifest.bytes() <= MAX_PACK
            && (1..=MAX_DICTIONARIES).contains(&manifest.dictionaries.len())
            && manifest
                .dictionaries
                .iter()
                .all(|one| is_listed(&one.rules, ".aff") && is_listed(&one.words, ".dic"));
        is_good.then_some(manifest)
    }

    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|file| file.bytes).sum()
    }

    /// Whether it is the one that the catalogue promises.
    pub fn fits(&self, offer: &Offer) -> bool {
        (&self.language, &self.version) == (&offer.language, &offer.version)
            && self.bytes() == offer.bytes
            && (&self.licence, &self.source) == (&offer.licence, &offer.source)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn good() -> Value {
        let file = |name: &str| json!({"name": name, "bytes": 3, "sha256": "ab".repeat(32)});
        json!({
            "format": 1, "language": "sk", "version": "2.4.9-1", "licence": "MPL-2.0", "source": "https://example.org/sk",
            "dictionaries": [{"rules": "sk.aff", "words": "sk.dic"}],
            "files": [file("sk.aff"), file("sk.dic"), file("LICENSE.txt")]
        })
    }

    fn read(value: &Value) -> Option<Manifest> {
        Manifest::read(value.to_string().as_bytes())
    }

    #[test]
    fn a_manifest_is_exactly_what_the_tool_writes_or_nothing() {
        assert_eq!(read(&good()).expect("good").bytes(), 9);
        let with = |path: &str, value: Value| {
            let mut bad = good();
            *bad.pointer_mut(path).expect(path) = value;
            bad
        };
        for name in [
            "../sk.aff",
            "..\\sk.aff",
            "a/b.aff",
            "C:sk.aff",
            "/sk.aff",
            ".aff",
            "sk.exe",
            "sk.aff.exe",
            "sk.lnk",
            "sk.aff ",
            "sk.aff.",
            "con.txt",
            "NUL.tar.txt",
            "com1.txt",
            "sk.aff:stream.txt",
            "sk..txt",
            "a.part.txt",
            "šk.txt",
            "",
            "sk",
            "SK.DIC",
            "-rf.txt",
            &"a".repeat(80),
        ] {
            let bad = with("/files/2/name", json!(name));
            assert_eq!(read(&bad), None, "{name}");
        }
        for (path, value) in [
            ("/format", json!(2)),
            ("/language", json!("../sk")),
            ("/language", json!("none")),
            ("/version", json!("..")),
            ("/version", json!("1/2")),
            ("/version", json!("v1")),
            ("/version", json!("")),
            ("/source", json!("file:///C:/")),
            ("/source", json!("javascript:alert(1)")),
            ("/licence", json!("a\nb")),
            ("/licence", json!("x".repeat(500))),
            ("/dictionaries", json!([])),
            (
                "/dictionaries/0/rules",
                json!("../../profile/tabula.sqlite"),
            ),
            ("/dictionaries/0/rules", json!("LICENSE.txt")),
            ("/files/0/bytes", json!(MAX_FILE + 1)),
            ("/files/0/bytes", json!(-1)),
            ("/files/0/sha256", json!("ab")),
            ("/files/0/sha256", json!("AB".repeat(32))),
            ("/files", json!([])),
        ] {
            assert_eq!(read(&with(path, value.clone())), None, "{path} {value}");
        }
        let mut extra = good();
        extra["run"] = json!("setup.exe");
        assert_eq!(read(&extra), None);
        let mut many = good();
        many["files"] = json!(vec![good()["files"][0].clone(); 30]);
        assert_eq!(read(&many), None);
        // Three files of 20 MB are each allowed and too much together.
        let mut large = good();
        for file in large["files"].as_array_mut().expect("list") {
            file["bytes"] = json!(MAX_FILE);
        }
        assert_eq!(read(&large), None);
        assert_eq!(Manifest::read(&vec![b' '; MAX_MANIFEST + 1]), None);
        assert_eq!(Manifest::read("[".repeat(60_000).as_bytes()), None);
    }

    #[test]
    fn the_catalogue_names_each_language_once() {
        let offer = json!({"language": "sk", "version": "1", "bytes": 9, "licence": "MPL-2.0",
            "source": "https://example.org", "manifestSha256": "ab".repeat(32)});
        let read = |packs: Value| catalogue(&json!({"format": 1, "packs": packs}).to_string());
        assert_eq!(read(json!([offer])).expect("good").len(), 1);
        assert_eq!(read(json!([])).expect("empty").len(), 0);
        assert!(read(json!([offer, offer])).is_none());
        let mut bad = offer.clone();
        bad["bytes"] = json!(0);
        assert!(read(json!([bad])).is_none());
        assert!(catalogue("").is_none());
    }
}
