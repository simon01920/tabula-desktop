// SPDX-License-Identifier: AGPL-3.0-only
//! Automatic backups, their retention, and putting one back.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, params};

use crate::error::{Result, StoreError};
use crate::files::{self, Lock};
use crate::notes;
use crate::schema::{self, MIGRATIONS};
use crate::store::{Device, Store, configure, node_text, open_read_only};

const DAY_MS: i64 = 86_400_000;
const BACKUPS: &str = "backups";

/// Why a backup was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Daily,
    Migration,
    Import,
    Manual,
    /// Before an installation of another version of the app.
    Update,
}

impl Reason {
    const ALL: [Reason; 5] = [
        Reason::Daily,
        Reason::Migration,
        Reason::Import,
        Reason::Manual,
        Reason::Update,
    ];

    fn name(self) -> &'static str {
        match self {
            Reason::Daily => "daily",
            Reason::Migration => "migration",
            Reason::Import => "import",
            Reason::Manual => "manual",
            Reason::Update => "update",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupFile {
    pub path: PathBuf,
    pub created_at_ms: i64,
    pub reason: Reason,
    pub bytes: u64,
}

/// Which backups to keep. Days, weeks (from Monday) and months are those of UTC; the newest backup of each counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Retention {
    pub days: i64,
    pub weeks: i64,
    pub months: i64,
    /// Days to keep the backups taken for another reason than the day.
    pub event_days: i64,
    /// All backups together. The oldest go first.
    pub max_bytes: u64,
    /// These many newest ones stay whatever the other rules say.
    pub always: usize,
}

impl Default for Retention {
    fn default() -> Self {
        Retention {
            days: 7,
            weeks: 4,
            months: 6,
            event_days: 30,
            max_bytes: 2 << 30,
            always: 3,
        }
    }
}

impl Retention {
    /// The backups to delete. `backups` is sorted from new to old.
    fn expired<'a>(&self, backups: &'a [BackupFile], now_ms: i64) -> Vec<&'a BackupFile> {
        let today = now_ms.div_euclid(DAY_MS);
        let mut seen = BTreeSet::new();
        let (mut total, mut full) = (0, false);
        let mut expired = Vec::new();
        for (index, backup) in backups.iter().enumerate() {
            let day = backup.created_at_ms.div_euclid(DAY_MS);
            let wanted = if backup.reason == Reason::Daily {
                // All three are asked, so that a backup counts for its week and month too.
                [
                    ('d', day, today - day < self.days),
                    ('w', week(day), week(today) - week(day) < self.weeks),
                    ('m', month(day), month(today) - month(day) < self.months),
                ]
                .map(|(unit, number, recent)| recent && seen.insert((unit, number)))
                .contains(&true)
            } else {
                today - day < self.event_days
            };
            full |= wanted && total + backup.bytes > self.max_bytes;
            if index < self.always || (wanted && !full) {
                total += backup.bytes;
            } else {
                expired.push(backup);
            }
        }
        expired
    }
}

/// Number of the week, from Monday; day 0 was a Thursday.
fn week(day: i64) -> i64 {
    (day + 3).div_euclid(7)
}

/// Months since year 0 of a day since 1970 (Gregorian calendar, years counted from March inside).
fn month(day: i64) -> i64 {
    let day = day + 719_468;
    let era = day.div_euclid(146_097);
    let day_of_era = day.rem_euclid(146_097);
    let year = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year + year / 4 - year / 100);
    (era * 400 + year) * 12 + (5 * day_of_year + 2) / 153 + 2
}

/// The backups of the profile in `dir`, from new to old. They are not opened.
pub fn backups(dir: &Path) -> Result<Vec<BackupFile>> {
    let folder = dir.join(BACKUPS);
    if !folder.try_exists()? {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let parts = name
            .to_str()
            .and_then(|name| name.strip_suffix(".db")?.split_once('-'));
        let Some((time, reason)) = parts else {
            continue;
        };
        let reason = Reason::ALL.into_iter().find(|known| known.name() == reason);
        if let (Ok(created_at_ms), Some(reason)) = (time.parse(), reason) {
            found.push(BackupFile {
                path: entry.path(),
                created_at_ms,
                reason,
                bytes: entry.metadata()?.len(),
            });
        }
    }
    found.sort_by_key(|backup| std::cmp::Reverse(backup.created_at_ms));
    Ok(found)
}

/// The newest backup that passes all checks. One dated after `now_ms` comes from a time when the clock was wrong, so
/// its age is unknown and it is left out; [`backups`] still lists it.
pub fn newest_good_backup(dir: &Path, now_ms: i64) -> Result<Option<BackupFile>> {
    Ok(backups(dir)?
        .into_iter()
        .filter(|backup| backup.created_at_ms <= now_ms)
        .find(|backup| open_verified(&backup.path, MIGRATIONS.len()).is_ok()))
}

/// The backup of the day: `None` if there is one. Else takes it, and deletes what `retention` does not keep.
pub(crate) fn daily(
    conn: &Connection,
    dir: &Path,
    retention: &Retention,
    now_ms: i64,
) -> Result<Option<(BackupFile, bool)>> {
    if has_daily(dir, now_ms)? {
        return Ok(None);
    }
    let created = create(conn, dir, Reason::Daily, now_ms, MIGRATIONS)?;
    delete_expired(dir, retention, now_ms)?;
    Ok(Some(created))
}

fn open_verified(path: &Path, supported: usize) -> Result<Connection> {
    let conn = open_read_only(path)?;
    let found = schema::version(&conn)?;
    if found > supported {
        return Err(StoreError::NewerSchema { found, supported });
    }
    let mut problems = schema::problems(&conn)?;
    if found == 0 {
        problems.push("not a Tabula database".to_owned());
    }
    if problems.is_empty() {
        Ok(conn)
    } else {
        Err(StoreError::Damaged(problems))
    }
}

/// Copies a live database into one new file and compares the content.
fn copy(from: &Connection, to: &Path) -> Result<()> {
    let mut target = Connection::open(to)?;
    rusqlite::backup::Backup::new(from, &mut target)?.run_to_completion(
        i32::MAX,
        Duration::from_millis(50),
        None,
    )?;
    // Without a WAL the backup is complete in this one file.
    target.pragma_update(None, "journal_mode", "DELETE")?;
    schema::forget_edits(&target)?;
    let mut problems = schema::problems(&target)?;
    let version = schema::version(from)?;
    if schema::fingerprint(from, version)? != schema::fingerprint(&target, version)? {
        problems.push("the copy differs".to_owned());
    }
    if !problems.is_empty() {
        return Err(StoreError::Damaged(problems));
    }
    files::close(target, to)
}

/// Takes a backup. The check of the copy is also the full check of the database: when it finds that only the search
/// index is damaged, the backup is made without it, and the second value is true.
pub(crate) fn create(
    conn: &Connection,
    dir: &Path,
    reason: Reason,
    now_ms: i64,
    migrations: &[&str],
) -> Result<(BackupFile, bool)> {
    let folder = dir.join(BACKUPS);
    fs::create_dir_all(&folder)?;
    // One name for each reason: the backup of the day can run beside another one.
    let partial = folder.join(format!("partial-{}.tmp", reason.name()));
    let clear = || match fs::remove_file(&partial) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    };
    clear()?;
    let run = || -> Result<bool> {
        // One read transaction, because a store can write meanwhile through its own connection.
        let moment = conn.unchecked_transaction()?;
        // It begins with the first read.
        moment.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))?;
        let Err(error) = copy(&moment, &partial) else {
            return Ok(false);
        };
        drop(moment);
        let version = schema::version(conn)?;
        if !matches!(error, StoreError::Damaged(_))
            || !schema::content_problems(conn, version, "integrity_check")?.is_empty()
        {
            return Err(error);
        }
        clear()?;
        let mut target = Connection::open(&partial)?;
        schema::copy_content(conn, &mut target, migrations)?;
        schema::forget_edits(&target)?;
        files::close(target, &partial)?;
        Ok(true)
    };
    let index_is_damaged = run().inspect_err(|_| {
        // The first error is the one to report.
        let _ = clear();
    })?;
    let mut created_at_ms = now_ms.max(0);
    let path = loop {
        let path = folder.join(format!("{created_at_ms:015}-{}.db", reason.name()));
        if !path.try_exists()? {
            break path;
        }
        created_at_ms += 1;
    };
    fs::rename(&partial, &path)?;
    let backup = BackupFile {
        bytes: fs::metadata(&path)?.len(),
        path,
        created_at_ms,
        reason,
    };
    Ok((backup, index_is_damaged))
}

fn has_daily(dir: &Path, now_ms: i64) -> Result<bool> {
    let today = now_ms.div_euclid(DAY_MS);
    Ok(backups(dir)?.iter().any(|backup| {
        backup.reason == Reason::Daily && backup.created_at_ms.div_euclid(DAY_MS) == today
    }))
}

fn delete_expired(dir: &Path, retention: &Retention, now_ms: i64) -> Result<()> {
    for expired in retention.expired(&backups(dir)?, now_ms) {
        fs::remove_file(&expired.path)?;
    }
    Ok(())
}

/// Replaces the database in `dir` by a copy of the file `from` and opens it. The replaced files are kept in
/// `set-aside`, also when they are damaged. `device` must be new: under the old identity, new changes could repeat
/// numbers that other devices have already seen. No [`Store`] or [`Reader`](crate::Reader) of `dir` may be open.
/// A process that dies in here leaves the old database or the restored one.
///
/// All notes of the file count as not checked, also those of an own backup (DATA_MODEL §6.1): they are kept, but nobody
/// gets them to read until the helper process of ADR-0003 has checked them. **It does not exist yet, so do not offer a
/// restore before it does.** Pages in the trash of the file stay for thirty days from now.
pub fn restore(dir: &Path, from: &Path, device: Device, now_ms: i64) -> Result<Store> {
    restore_with(dir, from, device, now_ms, MIGRATIONS)
}

pub(crate) fn restore_with(
    dir: &Path,
    from: &Path,
    device: Device,
    now_ms: i64,
    migrations: &[&str],
) -> Result<Store> {
    let lock = Lock::take(dir)?;
    files::replace(dir, &lock, now_ms, |path| {
        copy(&open_verified(from, migrations.len())?, path)?;
        let mut conn = Connection::open(path)?;
        conn.execute(
            "UPDATE sync_state SET device_id = ?1, hlc_node = ?2",
            params![device.id.to_string(), node_text(device)],
        )?;
        notes::make_restored(&mut conn)?;
        configure(&conn)?;
        files::close(conn, path)
    })?;
    Store::open_locked(dir, lock, device, now_ms, migrations)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-30, a Wednesday
    const TODAY: i64 = 20_817;

    fn file(day: i64, reason: Reason, bytes: u64) -> BackupFile {
        BackupFile {
            path: PathBuf::new(),
            created_at_ms: day * DAY_MS + 1,
            reason,
            bytes,
        }
    }

    /// Days before today of the backups that stay.
    fn kept(files: &[BackupFile], retention: Retention) -> Vec<i64> {
        let expired = retention.expired(files, TODAY * DAY_MS + 5);
        files
            .iter()
            .filter(|file| !expired.contains(file))
            .map(|file| TODAY - file.created_at_ms.div_euclid(DAY_MS))
            .collect()
    }

    #[test]
    fn calendar() {
        // 1970-01-01, 2000-02-29, 2000-03-01, 2026-12-30, 2027-01-01
        for (day, year, number) in [
            (0, 1970, 1),
            (11_016, 2000, 2),
            (11_017, 2000, 3),
            (TODAY, 2026, 12),
            (TODAY + 2, 2027, 1),
            (-1, 1969, 12),
        ] {
            assert_eq!(month(day), year * 12 + number - 1, "{day}");
        }
        // Monday 28 December to Sunday 3 January
        assert_eq!(week(TODAY - 2), week(TODAY + 4));
        assert_eq!(week(TODAY - 3) + 1, week(TODAY));
    }

    #[test]
    fn a_backup_every_day_leaves_days_weeks_and_months() {
        let files: Vec<_> = (0..400)
            .map(|ago| file(TODAY - ago, Reason::Daily, 1))
            .collect();
        assert_eq!(
            kept(&files, Retention::default()),
            [
                0, 1, 2, 3, 4, 5, 6, // days
                10, 17, // Sundays 20 and 13 December; the 27th is among the days
                30, 60, 91, 121, 152, // last days of November to July
            ]
        );
    }

    #[test]
    fn applying_the_rules_every_day_gives_the_same() {
        let mut files: Vec<BackupFile> = Vec::new();
        for day in TODAY - 399..=TODAY {
            files.insert(0, file(day, Reason::Daily, 1));
            let expired: Vec<_> = Retention::default()
                .expired(&files, day * DAY_MS + 5)
                .into_iter()
                .cloned()
                .collect();
            files.retain(|file| !expired.contains(file));
        }
        assert_eq!(
            kept(&files, Retention::default()),
            [0, 1, 2, 3, 4, 5, 6, 10, 17, 30, 60, 91, 121, 152]
        );
    }

    #[test]
    fn events_stay_thirty_days_and_the_newest_three_always() {
        let events: Vec<_> = [5, 29, 30, 31]
            .map(|ago| file(TODAY - ago, Reason::Import, 1))
            .into();
        assert_eq!(kept(&events, Retention::default()), [5, 29, 30]);
        let old: Vec<_> = (500..510)
            .map(|ago| file(TODAY - ago, Reason::Daily, 1))
            .collect();
        assert_eq!(kept(&old, Retention::default()), [500, 501, 502]);
        assert_eq!(kept(&[], Retention::default()), []);
    }

    #[test]
    fn the_oldest_go_first_when_there_is_too_much() {
        let files: Vec<_> = (0..7)
            .map(|ago| file(TODAY - ago, Reason::Daily, 10))
            .collect();
        let capped = |max_bytes| Retention {
            max_bytes,
            ..Retention::default()
        };
        assert_eq!(kept(&files, capped(50)), [0, 1, 2, 3, 4]);
        assert_eq!(kept(&files, capped(49)), [0, 1, 2, 3]);
        assert_eq!(kept(&files, capped(1)), [0, 1, 2]);
    }
}
