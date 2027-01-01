// SPDX-License-Identifier: AGPL-3.0-only
//! Working copies: what other programs open instead of the stored file, which must never change (SECURITY §5).
//!
//! Each lies in a folder of its own, `opened/<place>/<name>`, and `opened/<place>.owner` says which attachment it belongs to,
//! the hash it is compared with, and its name. An attachment has at most one copy, and a copy one owner. After "Keep the new
//! version" the program still has the copy open and will save into it again, so the copy becomes that of the new attachment;
//! the old one gets another place when it is opened again.
//!
//! **Changed** means that the hash of the copy is not the one in its mark; times do not count. **A changed copy is never
//! deleted except by [`discard`], or with its page when the student has confirmed exactly this content ([`give_up`]).** What a program puts beside a copy is the student's, and stays always.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use tabula_core::Uuid;

const OWNER: &str = "owner";
/// Files that are being written. No program is ever given a path in here, so all of it is ours.
const UNFINISHED: &str = "unfinished";

/// The stored file that a copy is made from.
pub struct Original {
    pub id: Uuid,
    /// For the disk.
    pub name: String,
    pub sha256: [u8; 32],
    pub file: File,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Copy {
    None,
    Unchanged(PathBuf),
    Changed(PathBuf),
}

#[derive(Debug)]
pub enum CopyError {
    /// The stored file is not the one of its record any more.
    Damaged,
    Io(io::Error),
}

impl From<io::Error> for CopyError {
    fn from(error: io::Error) -> Self {
        CopyError::Io(error)
    }
}

pub fn hash(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub fn hash_of(file: &mut File) -> io::Result<[u8; 32]> {
    let mut hash = Sha256::new();
    copy_pieces(file, |piece| {
        hash.update(piece);
        Ok(())
    })?;
    Ok(hash.finalize().into())
}

fn copy_pieces(from: &mut File, mut to: impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<()> {
    let mut buffer = vec![0; 256 * 1024];
    loop {
        match from.read(&mut buffer)? {
            0 => return Ok(()),
            read => to(&buffer[..read])?,
        }
    }
}

fn unless_gone(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn hex(hash: &[u8; 32]) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A folder and whose copy is in it.
struct Place {
    folder: PathBuf,
    owner: String,
    sha256: String,
    name: String,
    /// The hash of a changed content that may go with the page.
    given_up: Option<String>,
}

impl Place {
    fn all(root: &Path) -> Vec<Place> {
        let entries = fs::read_dir(root).into_iter().flatten().flatten();
        let marks = entries.map(|entry| entry.path());
        let marks = marks.filter(|path| path.extension().is_some_and(|end| end == OWNER));
        marks.filter_map(|mark| Place::read(&mark)).collect()
    }

    fn read(mark: &Path) -> Option<Place> {
        let text = fs::read_to_string(mark).ok()?;
        let mut lines = text.lines().map(str::to_owned);
        Some(Place {
            folder: mark.with_extension(""),
            owner: lines.next()?,
            sha256: lines.next()?,
            name: lines.next()?,
            given_up: lines.next(),
        })
    }

    fn of(root: &Path, id: Uuid) -> Option<Place> {
        let id = id.to_string();
        Place::all(root).into_iter().find(|place| place.owner == id)
    }

    fn copy(&self) -> PathBuf {
        self.folder.join(&self.name)
    }

    fn mark(&self) -> PathBuf {
        self.folder.with_extension(OWNER)
    }

    /// Half a mark would lose a changed copy, so it is whole or the old one.
    fn write_mark(&self, root: &Path) -> io::Result<()> {
        let (owner, sha256, name) = (&self.owner, &self.sha256, &self.name);
        let unfinished = Unfinished::inside(root)?;
        let given_up = self.given_up.as_deref().unwrap_or_default();
        let text = format!("{owner}\n{sha256}\n{name}\n{given_up}\n");
        fs::write(&unfinished.0, text)?;
        fs::rename(&unfinished.0, self.mark())
    }

    fn hash(&self) -> io::Result<String> {
        Ok(hex(&hash_of(&mut File::open(self.copy())?)?))
    }

    fn is_changed(&self) -> io::Result<bool> {
        Ok(self.hash()? != self.sha256)
    }

    /// Deletes the copy, and the folder with its mark when nothing else is in it.
    fn remove_copy(&self) -> io::Result<()> {
        unless_gone(fs::remove_file(self.copy()))?;
        if fs::remove_dir(&self.folder).is_ok() || !self.folder.exists() {
            unless_gone(fs::remove_file(self.mark()))?;
        }
        Ok(())
    }
}

/// A file that has no name yet. Goes when it is dropped, unless it was renamed.
struct Unfinished(PathBuf);

impl Unfinished {
    fn name() -> io::Result<String> {
        let id = crate::commands::new_id();
        Ok(id
            .map_err(|error| io::Error::other(error.message))?
            .to_string())
    }

    fn inside(root: &Path) -> io::Result<Self> {
        let folder = root.join(UNFINISHED);
        fs::create_dir_all(&folder)?;
        Ok(Unfinished(folder.join(Unfinished::name()?)))
    }

    /// In a folder of the student, whose disk may be another one. The random name cannot be that of any file there.
    fn beside(path: &Path) -> io::Result<Self> {
        let name = format!(".tabula-{}", Unfinished::name()?);
        Ok(Unfinished(path.with_file_name(name)))
    }
}

impl Drop for Unfinished {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// The copy of an attachment, and whether it was changed.
// shortcut: reads all of a copy of the same length each time; remember the answer if a note with large open files is slow.
pub fn find(root: &Path, original: &Original) -> io::Result<Copy> {
    let Some(place) = Place::of(root, original.id) else {
        return Ok(Copy::None);
    };
    let path = place.copy();
    let length = match fs::metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Copy::None),
        data => data?.len(),
    };
    Ok(
        if length != original.file.metadata()?.len() || place.is_changed().unwrap_or(true) {
            // One that cannot be read is held by the program that has it open.
            Copy::Changed(path)
        } else {
            Copy::Unchanged(path)
        },
    )
}

/// Sets the mark "from the internet" on a file, if it needs one.
pub type Mark<'a> = &'a dyn Fn(&Path) -> io::Result<()>;

fn write(
    original: &mut Original,
    to: &Path,
    unfinished: &Unfinished,
    mark: Mark,
) -> Result<(), CopyError> {
    let mut options = File::options();
    let mut target = options.write(true).create_new(true).open(&unfinished.0)?;
    let mut hash = Sha256::new();
    copy_pieces(&mut original.file, |piece| {
        hash.update(piece);
        target.write_all(piece)
    })?;
    if <[u8; 32]>::from(hash.finalize()) != original.sha256 {
        return Err(CopyError::Damaged);
    }
    target.sync_all()?;
    drop(target);
    mark(&unfinished.0)?;
    Ok(fs::rename(&unfinished.0, to)?)
}

/// A text that the app made, at a place that the student chose: all of it or nothing.
pub fn save_text(text: &str, to: &Path) -> io::Result<()> {
    let unfinished = Unfinished::beside(to)?;
    let mut options = File::options();
    let mut target = options.write(true).create_new(true).open(&unfinished.0)?;
    target.write_all(text.as_bytes())?;
    target.sync_all()?;
    drop(target);
    fs::rename(&unfinished.0, to)
}

/// "Save a copy": all of it or nothing, at a place that the student chose.
pub fn save(original: &mut Original, to: &Path, mark: Mark) -> Result<(), CopyError> {
    write(original, to, &Unfinished::beside(to)?, mark)
}

/// The copy to open: the one that is there, also when it was changed, or a new one.
pub fn make(root: &Path, mut original: Original, mark: Mark) -> Result<PathBuf, CopyError> {
    if let Copy::Unchanged(path) | Copy::Changed(path) = find(root, &original)? {
        return Ok(path);
    }
    let place = match Place::of(root, original.id) {
        Some(place) => place,
        None => {
            fs::create_dir_all(root)?;
            let folder = (0_u32..)
                .map(|number| match number {
                    0 => root.join(original.id.to_string()),
                    _ => root.join(format!("{}-{number}", original.id)),
                })
                .find(|folder| !folder.exists() && !folder.with_extension(OWNER).exists());
            let place = Place {
                folder: folder.unwrap_or_else(|| root.join("full")),
                owner: original.id.to_string(),
                sha256: hex(&original.sha256),
                name: original.name.clone(),
                given_up: None,
            };
            place.write_mark(root)?;
            place
        }
    };
    fs::create_dir_all(&place.folder)?;
    let path = place.copy();
    write(&mut original, &path, &Unfinished::inside(root)?, mark)?;
    Ok(path)
}

/// The changed copy of `old` was stored as `new`, with this hash, and is its copy from now on.
pub fn hand_over(root: &Path, old: Uuid, new: Uuid, sha256: &[u8; 32]) -> io::Result<()> {
    let Some(place) = Place::of(root, old) else {
        return Ok(());
    };
    let place = Place {
        owner: new.to_string(),
        sha256: hex(sha256),
        given_up: None,
        ..place
    };
    place.write_mark(root)
}

/// Deletes the copy, changed or not, because the student said so. Gives the names of the files beside it, which stay. Fails
/// when another program holds the copy.
pub fn discard(root: &Path, id: Uuid) -> io::Result<Vec<String>> {
    let Some(place) = Place::of(root, id) else {
        return Ok(Vec::new());
    };
    place.remove_copy()?;
    let beside = fs::read_dir(&place.folder).into_iter().flatten().flatten();
    let names = beside.map(|entry| entry.file_name().to_string_lossy().into_owned());
    // Programs keep their own notes there, for example `~$essay.docx`.
    Ok(names.filter(|name| !name.starts_with(['~', '.'])).collect())
}

/// A copy that was changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    pub name: String,
    /// The hash of its content; `None` while another program holds it, so that nobody can say what it is.
    pub content: Option<String>,
}

/// The copy of an attachment, if it was changed, by its mark alone: the stored file may be gone.
pub fn changed(root: &Path, id: Uuid) -> Option<Changed> {
    let place = Place::of(root, id).filter(|place| place.copy().exists())?;
    let content = place.hash().ok();
    (content.as_ref() != Some(&place.sha256)).then_some(Changed {
        name: place.name,
        content,
    })
}

/// Before the page is deleted for good: the student has confirmed that this content goes with it. Written down first, so
/// that a start can finish it.
pub fn give_up(root: &Path, id: Uuid, content: String) -> io::Result<()> {
    match Place::of(root, id) {
        Some(place) => Place {
            given_up: Some(content),
            ..place
        }
        .write_mark(root),
        None => Ok(()),
    }
}

/// The record is gone for good: deletes its copy if it is unchanged, or what was given up.
pub fn forget(root: &Path, id: Uuid) -> io::Result<()> {
    let Some(place) = Place::of(root, id) else {
        return Ok(());
    };
    let can_go = !place.copy().exists() || {
        let content = place.hash()?;
        content == place.sha256 || Some(content) == place.given_up
    };
    if can_go { place.remove_copy() } else { Ok(()) }
}

/// At a start: deletes the unchanged copies whose content is stored. `is_stored` looks at the stored file itself, because a
/// copy can be the last one of a file that is lost. `is_gone`: the record was purged; then what was given up goes too.
pub fn tidy(
    root: &Path,
    is_stored: impl Fn([u8; 32]) -> bool,
    is_gone: impl Fn(Uuid) -> bool,
) -> io::Result<()> {
    for place in Place::all(root) {
        let sha256 = File::open(place.copy()).and_then(|mut copy| hash_of(&mut copy));
        let can_go = match sha256 {
            Ok(sha256) if Some(hex(&sha256)) == place.given_up => {
                place.owner.parse().is_ok_and(&is_gone)
            }
            Ok(sha256) => hex(&sha256) == place.sha256 && is_stored(sha256),
            Err(error) => error.kind() == io::ErrorKind::NotFound,
        };
        if can_go {
            // Best effort: another program may hold it.
            let _ = place.remove_copy();
        }
    }
    unless_gone(fs::remove_dir_all(root.join(UNFINISHED)))
}
