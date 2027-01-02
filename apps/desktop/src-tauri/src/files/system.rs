// SPDX-License-Identifier: AGPL-3.0-only
//! What only the system can do with a file: its dialogs, opening it in its default program, showing it in its folder, and the
//! mark "from the internet". Tabula never runs a file itself.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use tauri::{Runtime, WebviewWindow};

use super::Danger;

/// The answer of the student before something is run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Open,
    ShowInFolder,
    Cancel,
}

/// What the student sees of the system. The question comes from Rust and not from the page, because a script in the page
/// could answer it. The tests answer themselves.
pub trait Desktop: Send + Sync {
    /// Files to add; empty when it was cancelled.
    fn pick(&self, only_pictures: bool) -> Vec<PathBuf>;
    /// A calendar file to read.
    fn pick_calendar(&self) -> Option<PathBuf>;
    /// Where to save a copy.
    fn save_as(&self, name: &str) -> Option<PathBuf>;
    /// Before a program, a script or a shortcut. `language`: of the interface.
    fn ask(&self, name: &str, danger: Danger, language: &str) -> Choice;
    /// In its default program.
    fn open(&self, path: &Path) -> io::Result<()>;
    fn show(&self, path: &Path) -> io::Result<()>;
    /// Gives a file the mark "from the internet". Not every disk can keep it.
    fn mark(&self, path: &Path) -> io::Result<()>;
}

/// The real one, with the window that its dialogs belong to.
pub struct System<R: Runtime>(pub WebviewWindow<R>);

type Words = BTreeMap<String, String>;

fn all_words() -> BTreeMap<String, Words> {
    serde_json::from_str(include_str!("ask.json")).unwrap_or_default()
}

/// The question and the buttons in one language. An unknown one gets English.
fn words(language: &str) -> Words {
    let all = all_words();
    let words = all.get(language).or(all.get("en"));
    words.cloned().unwrap_or_default()
}

fn word(words: &Words, key: &str) -> String {
    words.get(key).cloned().unwrap_or_default()
}

fn question(words: &Words, name: &str, danger: Danger) -> String {
    let key = match danger {
        Danger::Program => "program",
        Danger::Script => "script",
        Danger::Shortcut => "shortcut",
    };
    word(words, key).replace("{name}", name)
}

/// The first button is the one that Enter and Space press (`nDefaultButton` of a task dialog, the first of an `NSAlert`), and
/// the question can come up while the student is typing. So it is the one that does nothing, and "Open" is the last.
fn buttons(words: &Words) -> MessageButtons {
    let [cancel, show, open] = ["cancel", "show", "open"].map(|key| word(words, key));
    MessageButtons::YesNoCancelCustom(cancel, show, open)
}

/// Only the word itself opens the file: Esc, a closed or failed dialog and everything unknown do not.
fn choice(words: &Words, answer: &MessageDialogResult) -> Choice {
    match answer {
        MessageDialogResult::Custom(label) if *label == word(words, "open") => Choice::Open,
        MessageDialogResult::Custom(label) if *label == word(words, "show") => Choice::ShowInFolder,
        _ => Choice::Cancel,
    }
}

impl<R: Runtime> Desktop for System<R> {
    fn pick(&self, only_pictures: bool) -> Vec<PathBuf> {
        let mut dialog = FileDialog::new().set_parent(&self.0);
        if only_pictures {
            let endings = ["png", "jpg", "jpeg", "webp", "gif", "avif", "bmp", "svg"];
            dialog = dialog.add_filter("PNG, JPEG, WebP, GIF, AVIF, BMP, SVG", &endings);
        }
        dialog.pick_files().unwrap_or_default()
    }

    fn pick_calendar(&self) -> Option<PathBuf> {
        let dialog = FileDialog::new().set_parent(&self.0);
        dialog.add_filter("iCalendar", &["ics", "ical"]).pick_file()
    }

    fn save_as(&self, name: &str) -> Option<PathBuf> {
        let mut dialog = FileDialog::new().set_parent(&self.0);
        if let Some((kind, ending)) = kind_of(name) {
            // Without a filter Windows adds no ending to a name that the student types.
            dialog = dialog.add_filter(kind, &[ending]);
        }
        dialog.set_file_name(name).save_file()
    }

    fn ask(&self, name: &str, danger: Danger, language: &str) -> Choice {
        let words = words(language);
        let answer = MessageDialog::new()
            .set_parent(&self.0)
            .set_level(MessageLevel::Warning)
            .set_title("Tabula Desktop")
            .set_description(question(&words, name, danger))
            .set_buttons(buttons(&words))
            .show();
        choice(&words, &answer)
    }

    fn open(&self, path: &Path) -> io::Result<()> {
        explore(path, false)
    }

    fn show(&self, path: &Path) -> io::Result<()> {
        explore(path, true)
    }

    fn mark(&self, path: &Path) -> io::Result<()> {
        mark_as_from_the_web(path)
    }
}

/// The file type that the save dialog names, for the endings of an export.
fn kind_of(name: &str) -> Option<(&'static str, &'static str)> {
    let ending = Path::new(name).extension()?.to_str()?;
    [
        ("Markdown", "md"),
        ("Word", "docx"),
        ("Text", "txt"),
        ("HTML", "html"),
        ("PDF", "pdf"),
    ]
    .into_iter()
    .find(|(_, known)| ending.eq_ignore_ascii_case(known))
}

/// The file manager opens a file as a double click does, with the system's own checks.
#[cfg(windows)]
fn explore(path: &Path, only_show: bool) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    // Always in quotes, because a comma ends an argument of this program. A path cannot have quotes.
    let mut argument = std::ffi::OsString::from(if only_show { "/select,\"" } else { "\"" });
    argument.push(path);
    argument.push("\"");
    let mut explorer = Command::new("explorer.exe");
    explorer.raw_arg(argument).spawn().map(|_| ())
}

#[cfg(not(windows))]
fn explore(path: &Path, only_show: bool) -> io::Result<()> {
    let mut open = Command::new("/usr/bin/open");
    if only_show {
        open.arg("-R");
    }
    open.arg(path).spawn().map(|_| ())
}

#[cfg(windows)]
fn mark_of(path: &Path) -> PathBuf {
    let mut mark = path.as_os_str().to_owned();
    mark.push(":Zone.Identifier");
    mark.into()
}

/// Whether the system knows that this file came from the internet.
#[cfg(windows)]
pub fn is_from_the_web(path: &Path) -> bool {
    use std::io::Read;
    let mut text = Vec::new();
    if let Ok(mark) = std::fs::File::open(mark_of(path)) {
        let _ = mark.take(4096).read_to_end(&mut text);
    }
    // Some programs write UTF-16.
    let text = String::from_utf8_lossy(&text).replace([' ', '\0'], "");
    // Internet, and restricted sites.
    text.contains("ZoneId=3") || text.contains("ZoneId=4")
}

#[cfg(windows)]
pub fn mark_as_from_the_web(path: &Path) -> io::Result<()> {
    std::fs::write(mark_of(path), "[ZoneTransfer]\r\nZoneId=3\r\n")
}

// Not tried: there is no Mac in the project yet.
#[cfg(not(windows))]
const QUARANTINE: &str = "com.apple.quarantine";

#[cfg(not(windows))]
pub fn is_from_the_web(path: &Path) -> bool {
    let mut read = Command::new("/usr/bin/xattr");
    let read = read.args(["-p", QUARANTINE]).arg(path).output();
    read.is_ok_and(|read| read.status.success())
}

#[cfg(not(windows))]
pub fn mark_as_from_the_web(path: &Path) -> io::Result<()> {
    let mark = ["-w", QUARANTINE, "0081;00000000;Tabula Desktop;"];
    let done = Command::new("/usr/bin/xattr")
        .args(mark)
        .arg(path)
        .status()?;
    let failed = || io::Error::other("the mark could not be set");
    done.success().then_some(()).ok_or_else(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_has_all_its_words_in_every_language() {
        let all = all_words();
        assert_eq!(all.len(), languages().len());
        for language in languages() {
            let words = &all[language];
            for key in ["program", "script", "shortcut"] {
                assert_eq!(words[key].matches("{name}").count(), 1, "{language} {key}");
            }
            for key in ["open", "show", "cancel"] {
                assert!(!words[key].trim().is_empty(), "{language} {key}");
            }
            // The answers are told apart by their words.
            assert_ne!(words["open"], words["show"]);
            assert_eq!(words.len(), 6);
        }
        assert_eq!(words("tlh"), all["en"]);
    }

    /// Those of the interface.
    fn languages() -> [&'static str; 13] {
        [
            "en", "sk", "cs", "pl", "hu", "ro", "de", "fr", "uk", "sr", "sr-Latn", "ja", "zh-Hans",
        ]
    }

    #[test]
    fn enter_and_esc_never_open_a_program() {
        for (language, words) in all_words() {
            let MessageButtons::YesNoCancelCustom(first, second, third) = buttons(&words) else {
                panic!("three buttons")
            };
            let pressed = |label: String| choice(&words, &MessageDialogResult::Custom(label));
            assert_eq!(pressed(first), Choice::Cancel, "{language}: Enter");
            assert_eq!(pressed(second), Choice::ShowInFolder);
            assert_eq!(pressed(third), Choice::Open);
            // What the dialog library answers for Esc, a closed window and a failure; the others never come.
            for answer in [
                MessageDialogResult::Cancel,
                MessageDialogResult::Yes,
                MessageDialogResult::No,
                MessageDialogResult::Ok,
                MessageDialogResult::Custom(String::new()),
            ] {
                assert_eq!(
                    choice(&words, &answer),
                    Choice::Cancel,
                    "{language} {answer:?}"
                );
            }
            let question = question(&words, "a.exe", Danger::Program);
            assert!(question.contains("a.exe") && !question.contains('{'));
        }
    }

    #[test]
    fn the_mark_of_the_internet_is_read_and_written() {
        let dir = tempfile::tempdir().expect("directory");
        let file = dir.path().join("Úloha č. 1, nová.docm");
        std::fs::write(&file, "content").expect("file");
        assert!(!is_from_the_web(&file));
        mark_as_from_the_web(&file).expect("marked");
        assert!(is_from_the_web(&file));
        assert_eq!(std::fs::read(&file).expect("file"), b"content");
    }
}

#[cfg(test)]
mod dialog_tests {
    #[test]
    fn the_save_dialog_names_the_type_of_an_export() {
        assert_eq!(super::kind_of("Tides.v2.docx"), Some(("Word", "docx")));
        assert_eq!(super::kind_of("Tides.md"), Some(("Markdown", "md")));
        assert_eq!(super::kind_of("essay.odt"), None);
        assert_eq!(super::kind_of("docx"), None);
    }
}
