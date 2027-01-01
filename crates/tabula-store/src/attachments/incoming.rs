// SPDX-License-Identifier: AGPL-3.0-only
//! A file on its way in: hashed while it is written under a temporary name, and renamed to its hash only when it is complete
//! and flushed. A dropped one leaves nothing behind; what a killed process leaves goes at the next start.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};

use super::{AttachmentError, folder, refuse};
use crate::error::Result;

/// EDITOR §2.5: 2 GB per file.
pub const MAX_FILE_BYTES: u64 = 2 << 30;
/// How much of the beginning is kept, to tell the type.
const HEAD: usize = 8 * 1024;
const BUFFER: usize = 1024 * 1024;
const PARTIAL: &str = "partial-";
static NEXT: AtomicU64 = AtomicU64::new(0);

pub(super) fn is_partial(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    name.is_some_and(|name| name.starts_with(PARTIAL))
}

/// Removes the temporary file, unless it was renamed.
#[derive(Debug)]
struct Partial(PathBuf);

impl Drop for Partial {
    fn drop(&mut self) {
        // Best effort: the next start looks again.
        let _ = fs::remove_file(&self.0);
    }
}

/// Being written.
#[derive(Debug)]
pub struct Incoming {
    // Before `partial`: closed before it is removed.
    file: File,
    partial: Partial,
    hash: Sha256,
    head: Vec<u8>,
    pub(super) bytes: u64,
    /// A disk with this much room, for the tests.
    #[cfg(test)]
    pub(super) room: u64,
}

/// Complete and on the disk, but not stored yet.
#[derive(Debug)]
pub struct IncomingFile {
    partial: Partial,
    sha256: [u8; 32],
    head: Vec<u8>,
    bytes: u64,
}

impl Incoming {
    /// `dir` is the folder of the profile. Needs no [`Store`](crate::Store), so that a long copy holds up nobody.
    pub fn begin(dir: &Path) -> Result<Self> {
        let folder = folder(dir);
        fs::create_dir_all(&folder)?;
        // Only the holder of the lock writes here, and every start empties it.
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = folder.join(format!("{PARTIAL}{}-{number}", std::process::id()));
        let file = File::options().write(true).create_new(true).open(&path)?;
        Ok(Incoming {
            file,
            partial: Partial(path),
            hash: Sha256::new(),
            head: Vec::new(),
            bytes: 0,
            #[cfg(test)]
            room: u64::MAX,
        })
    }

    /// The bytes so far.
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// After an error it is of no use any more: drop it.
    pub fn write(&mut self, piece: &[u8]) -> Result<()> {
        let bytes = self.bytes + piece.len() as u64;
        if bytes > MAX_FILE_BYTES {
            return refuse(AttachmentError::TooLarge);
        }
        #[cfg(test)]
        if bytes > self.room {
            let _ = self.file.write_all(&piece[..piece.len() / 2]);
            return Err(std::io::Error::from(std::io::ErrorKind::StorageFull).into());
        }
        self.file.write_all(piece)?;
        self.hash.update(piece);
        let missing = HEAD - self.head.len();
        self.head
            .extend_from_slice(&piece[..piece.len().min(missing)]);
        self.bytes = bytes;
        Ok(())
    }

    /// Copies a file that the student chose. A link is followed: the path comes from the system's own dialog, and only
    /// the content of an ordinary file at its end is taken. `go_on` hears the bytes so far, and stops it with `false`.
    pub fn copy(&mut self, from: &Path, mut go_on: impl FnMut(u64) -> bool) -> Result<()> {
        let unreadable = |_| crate::StoreError::Attachment(AttachmentError::Unreadable);
        // Before it is opened: opening a pipe can wait for ever.
        if !fs::metadata(from).map_err(unreadable)?.is_file() {
            return refuse(AttachmentError::NotAFile);
        }
        let mut source = File::open(from).map_err(unreadable)?;
        let before = source.metadata().map_err(unreadable)?;
        if !before.is_file() {
            return refuse(AttachmentError::NotAFile);
        }
        if before.len() > MAX_FILE_BYTES {
            return refuse(AttachmentError::TooLarge);
        }
        let mut buffer = vec![0; BUFFER];
        let start = self.bytes;
        loop {
            let read = source.read(&mut buffer).map_err(unreadable)?;
            if read == 0 {
                break;
            }
            self.write(&buffer[..read])?;
            if !go_on(self.bytes) {
                return refuse(AttachmentError::Stopped);
            }
        }
        let after = source.metadata().map_err(unreadable)?;
        let is_same = after.len() == before.len()
            && self.bytes - start == before.len()
            && after.modified().ok() == before.modified().ok();
        if is_same {
            Ok(())
        } else {
            refuse(AttachmentError::Changed)
        }
    }

    /// Flushes it to the disk, which can take a while.
    pub fn finish(self) -> Result<IncomingFile> {
        if self.bytes == 0 {
            return refuse(AttachmentError::Empty);
        }
        self.file.sync_all()?;
        Ok(IncomingFile {
            partial: self.partial,
            sha256: self.hash.finalize().into(),
            head: self.head,
            bytes: self.bytes,
        })
    }
}

impl IncomingFile {
    pub fn sha256(&self) -> &[u8; 32] {
        &self.sha256
    }

    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// To read it before it is stored.
    pub fn open(&self) -> Result<File> {
        Ok(File::open(&self.partial.0)?)
    }

    /// The first 8 KB, or less.
    pub fn head(&self) -> &[u8] {
        &self.head
    }

    /// Gives it its name. One with the same content is replaced: this copy was just checked, that one may be damaged.
    pub(super) fn put(self, to: &Path) -> Result<()> {
        if let Err(error) = fs::rename(&self.partial.0, to) {
            // Another program holds the one that is there.
            let is_there = fs::metadata(to).is_ok_and(|there| there.len() == self.bytes);
            if !is_there {
                return Err(error.into());
            }
        }
        #[cfg(unix)]
        if let Some(folder) = to.parent() {
            File::open(folder)?.sync_all()?;
        }
        Ok(())
    }
}
