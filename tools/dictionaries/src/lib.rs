// SPDX-License-Identifier: AGPL-3.0-only
//! Makes dictionary packs; see the README. The app reads what this writes, with a stricter reader of its own
//! (`apps/desktop/src-tauri/src/packs/manifest.rs`); a test there keeps the two together.

pub mod recipes;

use std::collections::BTreeMap;

use recipes::{Encoding, RECIPES, Recipe};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const MANIFEST: &str = "manifest.json";

pub fn sha256(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A finished pack: its files, `manifest.json` among them, and its line in the catalogue.
pub struct Pack {
    pub language: String,
    pub version: String,
    pub files: BTreeMap<String, Vec<u8>>,
    pub offer: Value,
}

/// Puts files together. The two dictionary files are `<language>.aff` and `<language>.dic`.
pub fn pack(
    language: &str,
    version: &str,
    licence: &str,
    source: &str,
    mut files: BTreeMap<String, Vec<u8>>,
) -> Pack {
    let listed: Vec<Value> = files
        .iter()
        .map(|(name, bytes)| json!({ "name": name, "bytes": bytes.len(), "sha256": sha256(bytes) }))
        .collect();
    let total: usize = files.values().map(Vec::len).sum();
    let manifest = json!({
        "format": 1, "language": language, "version": version, "licence": licence, "source": source,
        "dictionaries": [{ "rules": format!("{language}.aff"), "words": format!("{language}.dic") }],
        "files": listed,
    });
    let manifest = format!("{manifest:#}\n").into_bytes();
    let offer = json!({
        "language": language, "version": version, "bytes": total, "licence": licence, "source": source,
        "manifestSha256": sha256(&manifest),
    });
    files.insert(MANIFEST.to_owned(), manifest);
    Pack {
        language: language.to_owned(),
        version: version.to_owned(),
        files,
        offer,
    }
}

/// For `packs/catalogue.json` of the app.
pub fn catalogue(packs: &[Pack]) -> String {
    let offers: Vec<&Value> = packs.iter().map(|pack| &pack.offer).collect();
    format!("{:#}\n", json!({ "format": 1, "packs": offers }))
}

/// `read`: a file of `sources/<language>/`, by its name there.
pub fn make(
    recipe: &Recipe,
    read: impl Fn(&str) -> std::io::Result<Vec<u8>>,
) -> Result<Pack, String> {
    let language = recipe.language;
    let mut files = BTreeMap::new();
    for source in recipe.files {
        let bytes = read(stored(source.path))
            .map_err(|error| format!("{language}/{}: {error}. Run fetch.sh first", source.path))?;
        if sha256(&bytes) != source.sha256 {
            return Err(format!("{language}/{}: not the pinned file", source.path));
        }
        files.insert(source.name.to_owned(), bytes);
    }
    let (rules, words) = (format!("{language}.aff"), format!("{language}.dic"));
    let text = |name: &str| {
        let bytes = files.get(name).ok_or(format!("{language}: no {name}"))?;
        match recipe.encoding {
            Encoding::Utf8 => String::from_utf8(bytes.clone())
                .map_err(|_| format!("{language}/{name}: not UTF-8")),
            // Each byte is the character of the same number.
            Encoding::Latin1 => Ok(bytes.iter().map(|&byte| char::from(byte)).collect()),
        }
    };
    let (mut aff, mut dic) = (text(&rules)?, text(&words)?);
    if recipe.encoding == Encoding::Latin1 {
        let line = "SET ISO8859-1";
        if aff.lines().filter(|found| *found == line).count() != 1 {
            return Err(format!("{language}: no single line {line}"));
        }
        aff = aff.replacen(line, "SET UTF-8", 1);
    }
    if let Some((_, patch, why)) = recipe.repair {
        (aff, dic) = repair(patch, &aff, &dic)?;
        files.insert("repair.txt".to_owned(), patch.into());
        files.insert("repair.md".to_owned(), why.into());
    }
    files.insert(rules, aff.into_bytes());
    files.insert(words, dic.into_bytes());
    let changes = format!(
        "{}\nSource: {}\nLicence: {}\n",
        recipe.changes, recipe.source, recipe.licence
    );
    files.insert("CHANGES.txt".to_owned(), changes.into_bytes());
    Ok(pack(
        language,
        recipe.version,
        recipe.licence,
        recipe.source,
        files,
    ))
}

/// The name of a source file in `sources/<language>/`.
pub fn stored(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Address and place of every source file.
pub fn sources() -> impl Iterator<Item = (String, String)> {
    RECIPES.iter().flat_map(|recipe| {
        recipe.files.iter().map(|file| {
            (
                format!("{}{}", recipe.base, file.path),
                format!("{}/{}", recipe.language, stored(file.path)),
            )
        })
    })
}

/// Applies a repair file (its head explains the format) to copies of the two texts. Anything that does not fit is an
/// error, so that a new version of a dictionary cannot be repaired by accident.
pub fn repair(patch: &str, aff: &str, dic: &str) -> Result<(String, String), String> {
    let mut texts = [aff, dic].map(|t| t.lines().map(|line| vec![line]).collect::<Vec<_>>());
    let mut place = None;
    for line in patch.lines().filter(|line| !line.starts_with('#')) {
        if line.is_empty() {
            place = None;
            continue;
        }
        let (operation, text) = line.split_at_checked(6).ok_or(line)?;
        let file = ["aff", "dic"]
            .iter()
            .position(|name| operation.starts_with(name))
            .ok_or(line)?;
        let lines = &mut texts[file];
        match &operation[3..] {
            " - " => {
                let mut found = (0..lines.len()).filter(|&at| lines[at] == [text]);
                let (Some(at), None) = (found.next(), found.next()) else {
                    return Err(format!("not there exactly once: {line}"));
                };
                lines[at].clear();
                place = Some((file, at));
            }
            " + " => match place {
                Some((of, at)) if of == file => lines[at].push(text),
                _ => lines.push(vec![text]),
            },
            _ => return Err(line.into()),
        }
    }
    let [aff, dic] = texts.map(|lines| lines.concat().join("\n") + "\n");
    Ok((aff, dic))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repair_fits_or_fails() {
        let (aff, dic) = ("SET UTF-8\nold\nx", "2\na\nb\nb");
        let patch = "# why\n\naff - old\naff + new\naff + two\ndic - a\n";
        let (rules, words) = repair(patch, aff, dic).expect("fits");
        assert_eq!(rules, "SET UTF-8\nnew\ntwo\nx\n");
        assert_eq!(words, "2\nb\nb\n");
        let (_, words) = repair("dic - a\n\ndic + c", aff, dic).expect("fits");
        assert_eq!(words, "2\nb\nb\nc\n");
        for wrong in ["dic - c", "dic - b", "dic a", "xyz + a", "aff * old", "š"] {
            assert!(repair(wrong, aff, dic).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_changed_source_is_refused() {
        for recipe in RECIPES {
            let error = make(recipe, |_| Ok(b"something else".to_vec())).err();
            assert!(error.is_some_and(|error| error.ends_with("not the pinned file")));
        }
    }

    /// Needs `fetch.sh`. Prints the sizes.
    #[test]
    #[ignore]
    fn the_real_packs_can_be_made() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sources");
        for recipe in RECIPES {
            let folder = root.join(recipe.language);
            let pack = make(recipe, |name| std::fs::read(folder.join(name))).expect("pack");
            println!("{}", pack.offer);
        }
    }
}
