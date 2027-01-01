// SPDX-License-Identifier: AGPL-3.0-only
//! The files of a profile: the lock, and how a finished database gets into place.
//!
//! A database is always built under a temporary name. Renaming it to `ready.db` is the commit point; from then on
//! every start finishes the replacement. `tabula.db` itself is therefore never half made.

use std::fs::{self, File, TryLockError};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::backup;
use crate::error::{Result, StoreError};
use crate::schema;
use crate::store::{FILE, open_read_only};

const LOCK: &str = "tabula.lock";
const BUILDING: &str = "building.tmp";
const READY: &str = "ready.db";
pub(crate) const SET_ASIDE: &str = "set-aside";
const SINCE: &str = "since";
/// A database and the files SQLite puts beside it. The database is first: see `finish_replacement`.
const SUFFIXES: [&str; 4] = ["", "-wal", "-shm", "-journal"];

/// The most that one look at the system clock can add to the age of journals and set-aside files.
pub(crate) const MAX_STEP_MS: i64 = 14 * DAY_MS;

/// The content of the lock file.
#[derive(Clone, Copy)]
pub(crate) struct State {
    /// Number of batches written.
    pub writes: i64,
    /// Whether the next start has to check the whole file.
    pub check: bool,
    /// The age clock: see [`Lock::advance_age`].
    pub age_ms: i64,
    /// The system time of the last look.
    pub seen_ms: i64,
}

/// Held by the one writer of a directory. The file also says what the database must at least contain, so that an
/// older copy put in its place is noticed.
pub(crate) struct Lock(File);

impl Lock {
    pub(crate) fn take(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let mut options = File::options();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // FILE_SHARE_READ | FILE_SHARE_WRITE: nobody can delete or rename the file while it is open.
            options.share_mode(1 | 2);
        }
        let file = options.open(dir.join(LOCK))?;
        match file.try_lock() {
            Ok(()) => Ok(Lock(file)),
            Err(TryLockError::WouldBlock) => Err(StoreError::InUse),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }

    /// Refuses to go on when the lock file was deleted or replaced, because another writer may then hold a new one.
    /// Windows does not let that happen.
    #[cfg(unix)]
    pub(crate) fn require_in_place(&self, dir: &Path) -> Result<()> {
        use std::os::unix::fs::MetadataExt;
        let mine = self.0.metadata()?;
        match fs::metadata(dir.join(LOCK)) {
            Ok(there) if (there.dev(), there.ino()) == (mine.dev(), mine.ino()) => Ok(()),
            _ => Err(StoreError::InUse),
        }
    }
    #[cfg(not(unix))]
    pub(crate) fn require_in_place(&self, _dir: &Path) -> Result<()> {
        Ok(())
    }

    /// Unreadable = the default with a check.
    pub(crate) fn state(&self) -> Result<State> {
        let mut bytes = Vec::new();
        (&self.0).rewind()?;
        (&self.0).take(128).read_to_end(&mut bytes)?;
        let text = String::from_utf8_lossy(&bytes);
        let mut numbers = text.split_whitespace().map_while(|text| text.parse().ok());
        let mut next = || numbers.next();
        Ok(State {
            writes: next().unwrap_or(0),
            check: next().unwrap_or(1) != 0,
            age_ms: next().unwrap_or(0),
            seen_ms: next().unwrap_or(0),
        })
    }

    /// Always the same length, so one state replaces the other in a single write.
    pub(crate) fn set_state(&self, state: State) -> Result<()> {
        let State {
            writes,
            check,
            age_ms,
            seen_ms,
        } = state;
        (&self.0).rewind()?;
        let check = u8::from(check);
        let line = format!("{writes:020} {check} {age_ms:020} {seen_ms:020}\n");
        Ok((&self.0).write_all(line.as_bytes())?)
    }

    pub(crate) fn request_check(&self) -> Result<()> {
        let check = true;
        self.set_state(State {
            check,
            ..self.state()?
        })
    }

    /// Moves the age clock on by the time since the last look and returns it. It counts at most `MAX_STEP_MS` for one
    /// step and never runs back, so a system clock that is wrong for a while cannot make everything expire.
    pub(crate) fn advance_age(&self, now_ms: i64) -> Result<i64> {
        let mut state = self.state()?;
        let now_ms = now_ms.max(0);
        state.age_ms += now_ms.saturating_sub(state.seen_ms).clamp(0, MAX_STEP_MS);
        state.seen_ms = now_ms;
        self.set_state(state)?;
        Ok(state.age_ms)
    }
}

impl Drop for Lock {
    /// Closing alone is not enough on Unix: the lock belongs to the open file, and a process that is being started has
    /// a copy of it until it runs its own program. Unlocking ends the lock for all copies.
    fn drop(&mut self) {
        // If it fails, closing the file is what is left.
        let _ = self.0.unlock();
    }
}

pub(crate) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

fn remove_database(path: &Path) -> Result<()> {
    for suffix in SUFFIXES {
        let path = with_suffix(path, suffix);
        if path.try_exists()? {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// Closes a new database and flushes its one file.
pub(crate) fn close(conn: Connection, path: &Path) -> Result<()> {
    conn.close().map_err(|(_, error)| error)?;
    Ok(File::options().write(true).open(path)?.sync_all()?)
}

/// Makes renames survive a power cut. Windows has no such call for folders.
fn sync_folder(_dir: &Path) -> Result<()> {
    #[cfg(unix)]
    File::open(_dir)?.sync_all()?;
    Ok(())
}

/// Replaces the database by the one `build` writes to the given path and closes. Until that is complete, nothing
/// changes.
pub(crate) fn replace(
    dir: &Path,
    lock: &Lock,
    now_ms: i64,
    build: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let building = dir.join(BUILDING);
    remove_database(&building)?;
    build(&building).inspect_err(|_| {
        // The first error is the one to report; the next build removes what is left.
        let _ = remove_database(&building);
    })?;
    fs::rename(building, dir.join(READY))?;
    sync_folder(dir)?;
    finish_replacement(dir, lock, now_ms).inspect_err(|_| {
        // The old database is still in place (a reader may hold it): the caller hears of a failure, so a later
        // start must not carry it out after all.
        if dir.join(FILE).exists() {
            let _ = fs::remove_file(dir.join(READY));
        }
    })
}

/// Puts `ready.db` into place, if there is one. Can be repeated after an interruption at any step.
pub(crate) fn finish_replacement(dir: &Path, lock: &Lock, now_ms: i64) -> Result<()> {
    let ready = dir.join(READY);
    if !ready.try_exists()? {
        return Ok(());
    }
    // The database goes first and the new one comes last, so neither ever stands beside the WAL or the journal of
    // the other.
    let mut aside = None;
    for suffix in SUFFIXES {
        let name = format!("{FILE}{suffix}");
        if dir.join(&name).try_exists()? {
            if aside.is_none() {
                aside = Some(new_set_aside(dir, now_ms)?);
            }
            if let Some(aside) = &aside {
                fs::rename(dir.join(&name), aside.join(&name))?;
            }
        }
    }
    lock.set_state(State {
        writes: 0,
        check: false,
        ..lock.state()?
    })?;
    fs::rename(ready, dir.join(FILE))?;
    sync_folder(dir)
}

/// Folders in `set-aside` stay this long, and only the newest `MAX_SET_ASIDE` of them.
const SET_ASIDE_DAYS: i64 = 30;
const MAX_SET_ASIDE: usize = 10;
const DAY_MS: i64 = 86_400_000;

/// Deletes what has been in `set-aside` for too long, but never the newest, and empties the undo journal of the databases
/// that stay, as far as they can be read. `age_ms` is the age clock; a file in each folder says when it got there.
pub(crate) fn tidy_set_aside(dir: &Path, age_ms: i64) -> Result<()> {
    let folder = dir.join(SET_ASIDE);
    if !folder.try_exists()? {
        return Ok(());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(&folder)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        let Some(number) = name.and_then(|name| name.parse::<i64>().ok()) else {
            continue;
        };
        let since = fs::read_to_string(path.join(SINCE)).ok();
        let since = since.and_then(|text| text.parse::<i64>().ok());
        // New here, or the age clock began again with a new lock file.
        let since = match since.filter(|since| *since <= age_ms) {
            Some(since) => since,
            None => {
                fs::write(path.join(SINCE), age_ms.to_string())?;
                age_ms
            }
        };
        found.push((since, number, path));
    }
    found.sort_by_key(|(since, number, _)| std::cmp::Reverse((*since, *number)));
    for (place, (since, _, path)) in found.into_iter().enumerate() {
        let is_old = age_ms - since > SET_ASIDE_DAYS * DAY_MS || place >= MAX_SET_ASIDE;
        if is_old && place > 0 {
            fs::remove_dir_all(path)?;
        } else {
            // A damaged one stays as it is.
            let _ = forget_edits_in(&path.join(FILE));
        }
    }
    Ok(())
}

fn forget_edits_in(database: &Path) -> Result<()> {
    let conn = open_read_only(database)?;
    let query = "SELECT EXISTS (SELECT 1 FROM edit_journal)";
    let has_edits: bool = conn.query_row(query, [], |row| row.get(0))?;
    let version = schema::version(&conn)?;
    if !has_edits || !schema::content_problems(&conn, version, "quick_check")?.is_empty() {
        return Ok(());
    }
    drop(conn);
    let conn = Connection::open(database)?;
    schema::forget_edits(&conn)?;
    conn.close().map_err(|(_, error)| error)?;
    Ok(())
}

fn new_set_aside(dir: &Path, now_ms: i64) -> Result<PathBuf> {
    let folder = dir.join(SET_ASIDE);
    let mut number = now_ms.max(0);
    while folder.join(number.to_string()).try_exists()? {
        number += 1;
    }
    let folder = folder.join(number.to_string());
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// Rolls back what an interrupted process left in a rollback journal, which a read-only connection cannot do. Only
/// the change to WAL mode uses one. A copy of both files is kept first.
pub(crate) fn recover_journal(dir: &Path, now_ms: i64) -> Result<()> {
    let database = dir.join(FILE);
    let journal = with_suffix(&database, "-journal");
    if !database.try_exists()? || !journal.try_exists()? {
        return Ok(());
    }
    let aside = new_set_aside(dir, now_ms)?;
    for path in [&database, &journal] {
        if let Some(name) = path.file_name() {
            fs::copy(path, aside.join(name))?;
        }
    }
    let conn = Connection::open(&database)?;
    // Any read triggers the rollback. Damage is reported by the checks that follow.
    let _ = conn.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()));
    drop(conn);
    if journal.try_exists()? {
        fs::remove_file(journal)?;
    }
    Ok(())
}

/// Whether the last writer did not close the database: SQLite removes the WAL when it is closed.
pub(crate) fn was_interrupted(dir: &Path) -> bool {
    let wal = with_suffix(&dir.join(FILE), "-wal");
    fs::metadata(wal).is_ok_and(|wal| wal.len() > 0)
}

/// Whether there was a database with content, asked when it is missing or has no tables.
pub(crate) fn had_data(dir: &Path, lock: &Lock) -> Result<bool> {
    let database = dir.join(FILE);
    Ok(!backup::backups(dir)?.is_empty()
        || lock.state()?.writes > 0
        || (!database.try_exists()? && with_suffix(&database, "-wal").try_exists()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A process that is just being started holds copies of all open files until it runs its own program.
    #[test]
    fn a_dropped_lock_is_free_although_a_copy_of_the_file_is_open() {
        let dir = tempfile::tempdir().unwrap();
        let lock = Lock::take(dir.path()).unwrap();
        let copy = lock.0.try_clone().unwrap();
        assert!(matches!(Lock::take(dir.path()), Err(StoreError::InUse)));
        drop(lock);
        let next = Lock::take(dir.path()).unwrap();
        // Closing the copy does not take the lock from its new holder.
        drop(copy);
        assert!(matches!(Lock::take(dir.path()), Err(StoreError::InUse)));
        drop(next);
    }
}
