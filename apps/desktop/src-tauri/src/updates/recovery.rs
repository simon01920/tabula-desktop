// SPDX-License-Identifier: AGPL-3.0-only
//! When this version ended abnormally twice in a row (UPDATES §5.7): a system dialog before the web view and the
//! database. It uses nothing of the planner.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::exit;

use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use semver::Version;

use super::site::RELEASES;
use super::system;

const TITLE: &str = "Tabula Desktop";

type Words = BTreeMap<String, String>;

/// The texts in the first language of the student that has them. They are read before anything else works.
struct Texts(Words);

impl Texts {
    fn of(languages: &[String]) -> Self {
        let all: BTreeMap<String, Words> =
            serde_json::from_str(include_str!("recovery.json")).unwrap_or_default();
        let found = languages.iter().find_map(|tag| all.get(known(tag)?));
        Texts(found.or(all.get("en")).cloned().unwrap_or_default())
    }

    fn get(&self, key: &str) -> String {
        self.0.get(key).cloned().unwrap_or_default()
    }

    fn found(&self, version: &Version, bytes: i64) -> String {
        let size = (bytes.max(0) + 500_000) / 1_000_000;
        let text = self.get("found").replace("{version}", &version.to_string());
        text.replace("{size}", &size.max(1).to_string())
    }
}

/// The app's name of a system language, as in `lib/i18n/core.ts`: script decides for Serbian and Chinese.
fn known(tag: &str) -> Option<&'static str> {
    let has = |part: &str| tag.split('-').any(|word| word.eq_ignore_ascii_case(part));
    let language = tag.split('-').next()?.to_ascii_lowercase();
    match language.as_str() {
        "sr" if has("Latn") => Some("sr-Latn"),
        "zh" if has("Hant") || has("TW") || has("HK") || has("MO") => None,
        "zh" => Some("zh-Hans"),
        name => [
            "en", "sk", "cs", "de", "fr", "hu", "ja", "pl", "ro", "sr", "uk",
        ]
        .into_iter()
        .find(|known| *known == name),
    }
}

/// What a dialog can answer. The tests answer themselves.
pub trait Ask {
    /// The number of the button: the last one also when it is closed.
    fn ask(&self, text: &str, buttons: &[String]) -> usize;
    fn open(&self, place: &str);
}

struct Dialogs;

impl Ask for Dialogs {
    fn ask(&self, text: &str, buttons: &[String]) -> usize {
        let choice = match buttons {
            [one] => MessageButtons::OkCustom(one.clone()),
            [one, two] => MessageButtons::OkCancelCustom(one.clone(), two.clone()),
            [one, two, three, ..] => {
                MessageButtons::YesNoCancelCustom(one.clone(), two.clone(), three.clone())
            }
            [] => MessageButtons::Ok,
        };
        let answer = MessageDialog::new()
            .set_level(MessageLevel::Warning)
            .set_title(TITLE)
            .set_description(text)
            .set_buttons(choice)
            .show();
        let last = buttons.len().saturating_sub(1);
        match answer {
            MessageDialogResult::Custom(label) => buttons
                .iter()
                .position(|button| *button == label)
                .unwrap_or(last),
            MessageDialogResult::Yes | MessageDialogResult::Ok => 0,
            MessageDialogResult::No => 1.min(last),
            MessageDialogResult::Cancel => last,
        }
    }

    fn open(&self, place: &str) {
        system::open(place);
    }
}

/// What the search for a repaired version can do: the real updater, without a window.
pub trait Repair {
    /// A newer version and its size.
    fn look(&self) -> Result<Option<(Version, i64)>, ()>;
    /// Not with administrator rights.
    fn may_install(&self) -> bool;
    /// Downloads, checks and installs it. Returns only when that failed.
    fn install(&self) -> Result<(), ()>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Choice {
    StartAnyway,
    Leave,
}

/// `repair`: `None` when not even the framework could be set up; then there is no button for it.
pub fn talk(ask: &dyn Ask, texts: &[String], repair: Option<&dyn Repair>, data: &Path) -> Choice {
    let texts = Texts::of(texts);
    let text = format!("{}\n\n{}", texts.get("title"), texts.get("text"));
    let [look, start, more] = ["look", "start", "more"].map(|key| texts.get(key));
    let tell = |key: &str| {
        let buttons = [texts.get("page"), texts.get("close")];
        if ask.ask(&texts.get(key), &buttons) == 0 {
            ask.open(RELEASES);
        }
    };
    loop {
        let mut buttons = vec![start.clone(), more.clone()];
        if repair.is_some() {
            buttons.insert(0, look.clone());
        }
        let answer = ask.ask(&text, &buttons);
        let label = &buttons[answer.min(buttons.len() - 1)];
        if *label == start {
            return Choice::StartAnyway;
        }
        if let (true, Some(repair)) = (*label == look, repair) {
            match repair.look() {
                Ok(Some(_)) if !repair.may_install() => tell("normal"),
                Ok(Some((version, bytes))) => {
                    let buttons = [texts.get("install"), texts.get("later")];
                    if ask.ask(&texts.found(&version, bytes), &buttons) == 0
                        && repair.install().is_err()
                    {
                        tell("again");
                    }
                }
                Ok(None) => tell("nothing"),
                Err(()) => tell("failed"),
            }
            continue;
        }
        // Closing the first dialog is "More…" too, whose last button closes everything.
        let buttons = ["page", "data", "close"].map(|key| texts.get(key));
        match ask.ask(&text, &buttons) {
            0 => ask.open(RELEASES),
            1 => ask.open(&data.to_string_lossy()),
            _ => return Choice::Leave,
        }
    }
}

/// The real dialogs. Returns when the student wants an ordinary start.
pub fn run(repair: Option<&dyn Repair>, data: &Path) {
    if talk(&Dialogs, &system::languages(), repair, data) == Choice::Leave {
        exit(0);
    }
}

/// For the guard, which has nothing else left to try.
pub fn say_install_again() {
    let texts = Texts::of(&system::languages());
    Dialogs.ask(&texts.get("again"), &[texts.get("page")]);
}

/// "Tabula is being updated. Open it again in a moment."
pub fn updating() -> String {
    Texts::of(&system::languages()).get("updating")
}

#[cfg(test)]
pub fn texts_of(language: &str) -> Words {
    Texts::of(&[language.to_owned()]).0
}
