// SPDX-License-Identifier: AGPL-3.0-only
//! `list` prints what fetch.sh fetches; `build` makes `out/` from `sources/`. Run it in this folder.

use std::error::Error;
use std::fs;
use std::path::Path;

use tabula_dictionaries::recipes::RECIPES;
use tabula_dictionaries::{catalogue, make, sources, stored};

fn main() -> Result<(), Box<dyn Error>> {
    let command = std::env::args().nth(1).unwrap_or_default();
    match command.as_str() {
        "list" => {
            for (address, path) in sources() {
                println!("{address}\t{path}");
            }
            Ok(())
        }
        "build" => build(),
        _ => Err("usage: tabula-dictionaries list | build".into()),
    }
}

fn build() -> Result<(), Box<dyn Error>> {
    let (from, out) = (Path::new("sources"), Path::new("out"));
    if out.exists() {
        fs::remove_dir_all(out)?;
    }
    let (release, installed) = (out.join("release"), out.join("dictionaries"));
    fs::create_dir_all(&release)?;
    let mut packs = Vec::new();
    for recipe in RECIPES {
        let folder = from.join(recipe.language);
        let pack = make(recipe, |name| fs::read(folder.join(name)))?;
        let here = installed.join(&pack.language).join(&pack.version);
        fs::create_dir_all(&here)?;
        let prefix = format!("{}-{}", pack.language, pack.version);
        for (name, bytes) in &pack.files {
            fs::write(release.join(format!("{prefix}-{name}")), bytes)?;
            fs::write(here.join(name), bytes)?;
        }
        // The untouched originals lie beside the pack: every licence here asks for the source.
        for file in recipe.files {
            let name = stored(file.path);
            fs::copy(
                folder.join(name),
                release.join(format!("{prefix}-source-{name}")),
            )?;
        }
        println!("{prefix}: {}", pack.offer);
        packs.push(pack);
    }
    fs::write(out.join("catalogue.json"), catalogue(&packs))?;
    println!(
        "out/release: upload these files; out/catalogue.json: for the app; out/dictionaries: as if installed"
    );
    Ok(())
}
