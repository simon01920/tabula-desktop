// SPDX-License-Identifier: AGPL-3.0-only
//! Files in pages (DATA_MODEL §3.6, §3.7c). A record says what a file is and which page owns it; it never changes. The file
//! lies in `attachments/<SHA-256>`, once, however many records name it.
//!
//! **Order.** The file is complete and on the disk before its record is written, and both happen under the one writer of the
//! profile. So a process that ends at any moment leaves at most a file that nobody names, never a record without its file.
//!
//! **Who needs a file.** Every record that is here, except one that was released after an upload and whose page is purged;
//! and every record in a kept backup or a readable database in `set-aside`. [`Store::clean_attachments`] deletes the others.
//!
//! **How long a record stays.** As long as its page, also in "Recently deleted": every operation of a note is kept, so its
//! history can bring back any block. Only a purge of the page removes it. The one exception is a file that no operation has
//! ever named, because the block was not inserted: thirty days later its record goes. A page that names the record of a purged
//! one without a copy of its own gets that copy at the purge. A record of a kind that this build does not know is never released (SYNC_CONTRACT §9).

mod incoming;

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use tabula_core::{Hlc, Object, Uuid, derived_uuid};

pub use incoming::{Incoming, IncomingFile, MAX_FILE_BYTES};

use crate::backup::backups;
use crate::error::{Result, StoreError};
use crate::files::{MAX_STEP_MS, SET_ASIDE};
use crate::notes::pages::PageError;
use crate::notes::{NoteRefusal, TRASH_DAYS};
use crate::schema::{self, ATTACHMENTS};
use crate::store::{FILE, Reader, Session, Store, open_read_only};

const DAY_MS: i64 = 86_400_000;
/// The kinds of DATA_MODEL §3.6.
const KINDS: &str = "('file', 'aiPage', 'aiAudio', 'aiInfographic', 'lessonTranscript', 'slidePictures', 'imagePreview')";

/// Why a file was not stored or is not given out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentError {
    /// No such record, or its page is gone for good.
    NotFound,
    Empty,
    /// More than [`MAX_FILE_BYTES`].
    TooLarge,
    /// A folder, a device, a pipe.
    NotAFile,
    /// The file to be copied cannot be read.
    Unreadable,
    /// It changed while it was copied.
    Changed,
    /// The caller stopped it.
    Stopped,
    /// The record is here, its file is not.
    FileMissing,
    /// The file is not the one of the record any more.
    FileDamaged,
    /// A width or height that no record may have.
    BadPixels,
}

/// The immutable description of a file. Nothing in it is a path, and nothing about the content may be believed: the type
/// comes from the bytes each time they are used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub id: Uuid,
    /// Open; `file` for whatever the student put in.
    pub kind: String,
    pub sha256: [u8; 32],
    pub byte_count: u64,
    pub mime_type: String,
    /// For display only.
    pub file_name: String,
    /// The page, or the task.
    pub owner: Uuid,
    pub copy_of: Option<Uuid>,
    /// It came from the internet, as far as the system or the way in tells.
    pub web_mark: bool,
    /// Width and height of a picture as it stands upright. Only a hint for the layout. `None` also when one is missing or out
    /// of range, whatever is stored.
    pub pixels: Option<(u32, u32)>,
}

/// A file for [`Store::add_attachment`].
#[derive(Debug)]
pub struct NewAttachment {
    /// Random, of the caller.
    pub id: Uuid,
    pub page: Uuid,
    pub file: IncomingFile,
    pub mime_type: String,
    /// At most 255 characters.
    pub file_name: String,
    pub web_mark: bool,
    /// Outside of 1 to 100,000 it is refused.
    pub pixels: Option<(u32, u32)>,
}

/// What a side of a picture can have (DATA_MODEL §3.6).
const PIXELS: std::ops::RangeInclusive<u32> = 1..=100_000;

fn both_in_range(pixels: (u32, u32)) -> bool {
    PIXELS.contains(&pixels.0) && PIXELS.contains(&pixels.1)
}

fn refuse<T>(error: AttachmentError) -> Result<T> {
    Err(StoreError::Attachment(error))
}

fn folder(dir: &Path) -> PathBuf {
    dir.join("attachments")
}

fn path(dir: &Path, sha256: &[u8; 32]) -> PathBuf {
    let name: String = sha256.iter().map(|byte| format!("{byte:02x}")).collect();
    folder(dir).join(name)
}

/// The record of a page for the file with this first original.
pub fn copy_id(page: Uuid, first_original: Uuid) -> Uuid {
    derived_uuid(&format!(
        "tabula.attachment.copy.v1|{page}|{first_original}"
    ))
}

/// Without the records of purged pages, which stay only until the server knows.
const SELECT: &str =
    "SELECT id, kind, sha256, byte_count, mime_type, file_name, owner_id, copy_of, web_mark,
        pixel_width, pixel_height
    FROM attachments a WHERE (owner_type <> 'page'
        OR EXISTS (SELECT 1 FROM entities e WHERE e.type = 'page' AND e.id = a.owner_id))";

fn read(row: &Row<'_>) -> Result<Attachment> {
    let copy_of: Option<String> = row.get(7)?;
    let side = |column| -> Result<Option<u32>> {
        let side: Option<i64> = row.get(column)?;
        Ok(side.and_then(|side| u32::try_from(side).ok()))
    };
    let pixels = side(9)?.zip(side(10)?).filter(|both| both_in_range(*both));
    Ok(Attachment {
        id: row.get::<_, String>(0)?.parse()?,
        kind: row.get(1)?,
        sha256: row.get(2)?,
        byte_count: u64::try_from(row.get::<_, i64>(3)?).unwrap_or(0),
        mime_type: row.get(4)?,
        file_name: row.get(5)?,
        owner: row.get::<_, String>(6)?.parse()?,
        copy_of: copy_of.map(|id| id.parse()).transpose()?,
        web_mark: row.get(8)?,
        pixels,
    })
}

fn one(conn: &Connection, condition: &str, values: &[&str]) -> Result<Option<Attachment>> {
    let mut statement = conn.prepare_cached(&format!("{SELECT} AND {condition}"))?;
    let mut rows = statement.query(rusqlite::params_from_iter(values))?;
    rows.next()?.map(read).transpose()
}

fn by_id(conn: &Connection, id: Uuid) -> Result<Option<Attachment>> {
    one(conn, "id = ?1", &[&id.to_string()])
}

/// The first original of a record (DATA_MODEL §3.7c), also of one whose page is purged; the ID itself if nobody knows it.
fn first_original(conn: &Connection, id: &str) -> Result<String> {
    let query = "SELECT coalesce(copy_of, id) FROM attachments WHERE id = ?1";
    let first = conn.query_row(query, [id], |row| row.get(0)).optional()?;
    Ok(first.unwrap_or_else(|| id.to_owned()))
}

/// The page's own record for the file that `id` names, however that got here.
fn owned(conn: &Connection, page: Uuid, id: Uuid) -> Result<Option<Attachment>> {
    let condition = "owner_type = 'page' AND owner_id = ?1 AND (id = ?2 OR copy_of = ?2)";
    let first = first_original(conn, &id.to_string())?;
    one(conn, condition, &[&page.to_string(), &first])
}

/// A record of the page for the file of `source`, in the same words. Gives its ID.
fn copy_record(tx: &Transaction<'_>, page: Uuid, source: &str) -> Result<String> {
    let id = copy_id(page, first_original(tx, source)?.parse()?).to_string();
    tx.execute(
        "INSERT OR IGNORE INTO attachments (id, kind, sha256, byte_count, mime_type, file_name, owner_type, owner_id,
                                            copy_of, web_mark, pixel_width, pixel_height, generated, derived)
         SELECT ?1, kind, sha256, byte_count, mime_type, file_name, 'page', ?2, coalesce(copy_of, id),
                web_mark, pixel_width, pixel_height, generated, derived FROM attachments WHERE id = ?3",
        [&*id, &page.to_string(), source],
    )?;
    Ok(id)
}

fn require_page(session: &Session, page: Uuid) -> Result<()> {
    match session.notebook().page(page) {
        None => Err(PageError::NotFound.into()),
        Some(page) if page.is_deleted => Err(PageError::Deleted.into()),
        Some(page) if !page.is_note() => Err(StoreError::Note(NoteRefusal::NotANote)),
        Some(_) => Ok(()),
    }
}

/// A record that no note has named yet, since now by the age clock.
fn watch(tx: &Transaction<'_>, id: &str, age_ms: i64) -> Result<()> {
    tx.execute(
        "INSERT INTO unplaced_attachments (attachment_id, age_ms) VALUES (?1, ?2)
         ON CONFLICT DO UPDATE SET age_ms = ?2",
        params![id, age_ms],
    )?;
    Ok(())
}

/// Which of these records the notes of other pages name, as (page, record), also in operations that this build cannot read.
/// They hold their texts as plain bytes. One walk through all notes.
fn named_elsewhere(
    tx: &Transaction<'_>,
    page: &str,
    ids: &BTreeSet<String>,
) -> Result<BTreeSet<(String, String)>> {
    let mut named = BTreeSet::new();
    if ids.is_empty() {
        return Ok(named);
    }
    let mut all = tx.prepare(
        "SELECT page_id, bytes FROM note_ops WHERE page_id <> ?1 AND bytes IS NOT NULL
         UNION ALL SELECT page_id, bytes FROM note_snapshots WHERE page_id <> ?1",
    )?;
    let mut rows = all.query([page])?;
    while let Some(row) = rows.next()? {
        let bytes = row.get_ref(1)?.as_blob().map_err(rusqlite::Error::from)?;
        for part in bytes.windows(36) {
            if [8, 13, 18, 23].iter().all(|at| part[*at] == b'-')
                && let Ok(id) = std::str::from_utf8(part)
                && ids.contains(&id.to_ascii_uppercase())
            {
                named.insert((row.get(0)?, id.to_ascii_uppercase()));
            }
        }
    }
    Ok(named)
}

/// The page is gone for good, in the same transaction. A page that names one of its records, without having asked for a copy,
/// gets the copy now. A record that the server knows stays until sync has told it.
pub(crate) fn release_page(tx: &Transaction<'_>, page: &str) -> Result<Vec<Uuid>> {
    let is_ours = format!("owner_type = 'page' AND owner_id = ?1 AND kind IN {KINDS}");
    let mut ids = tx.prepare(&format!("SELECT id FROM attachments WHERE {is_ours}"))?;
    let ids = ids
        .query_map([page], |row| row.get(0))?
        .collect::<rusqlite::Result<BTreeSet<String>>>()?;
    let mut still_named = BTreeSet::new();
    for (other, id) in named_elsewhere(tx, page, &ids)? {
        let other: Uuid = other.parse()?;
        let own = match owned(tx, other, id.parse()?)? {
            Some(own) => own.id.to_string(),
            None => copy_record(tx, other, &id)?,
        };
        // It is used, although nobody names it by its own ID.
        tx.execute(
            "DELETE FROM unplaced_attachments WHERE attachment_id = ?1",
            [own],
        )?;
        still_named.insert(id);
    }
    for id in &ids {
        tx.execute(
            "DELETE FROM unplaced_attachments WHERE attachment_id = ?1",
            [id],
        )?;
        // Of a copy that is still named, the record says which the first original is. It holds no file any more.
        let is_needed = still_named.contains(id) && first_original(tx, id)? != *id;
        if !is_needed {
            let delete = "DELETE FROM attachments WHERE id = ?1 AND server_seq IS NULL";
            tx.execute(delete, [id])?;
        }
        tx.execute(
            "UPDATE attachments SET state = 'released' WHERE id = ?1",
            [id],
        )?;
    }
    ids.iter().map(|id| Ok(id.parse()?)).collect()
}

/// After a restore: ages are those of another time, and "it may be run" was said on another computer or long ago.
pub(crate) fn make_restored(conn: &Connection) -> Result<()> {
    if schema::version(conn)? >= ATTACHMENTS {
        // Ahead of every clock: counts from the next look on.
        conn.execute("UPDATE unplaced_attachments SET age_ms = ?1", [i64::MAX])?;
        conn.execute("DELETE FROM run_allowed", [])?;
    }
    Ok(())
}

/// What a process that ended while copying has left. Only for the holder of the lock.
pub(crate) fn clear_partial(dir: &Path) -> Result<()> {
    for path in entries(dir)? {
        if incoming::is_partial(&path) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn entries(dir: &Path) -> Result<Vec<PathBuf>> {
    let folder = folder(dir);
    if !folder.try_exists()? {
        return Ok(Vec::new());
    }
    let paths = fs::read_dir(folder)?.map(|entry| Ok(entry?.path()));
    paths.collect()
}

fn add_hashes(conn: &Connection, held: &mut BTreeSet<[u8; 32]>) -> Result<()> {
    if schema::version(conn)? < ATTACHMENTS {
        return Ok(());
    }
    // A record that is released and whose page is gone waits only for sync.
    let mut hashes = conn.prepare(
        "SELECT DISTINCT sha256 FROM attachments WHERE NOT (state = 'released' AND owner_type = 'page'
             AND NOT EXISTS (SELECT 1 FROM entities WHERE type = 'page' AND id = owner_id))",
    )?;
    for hash in hashes.query_map([], |row| row.get(0))? {
        held.insert(hash?);
    }
    Ok(())
}

/// Whether any operation or snapshot names the record. Its own page may do so by the ID of the record it was copied from.
fn is_named(tx: &Transaction<'_>, id: &str) -> Result<bool> {
    let names = |scope: &str, name: &str| -> Result<bool> {
        for table in ["note_ops", "note_snapshots"] {
            let query = format!(
                "SELECT EXISTS (SELECT 1 FROM {table} WHERE {scope} AND (instr(bytes, ?1) OR instr(bytes, ?2)))"
            );
            let (upper, lower) = (name.to_ascii_uppercase(), name.to_ascii_lowercase());
            let values = params![upper.as_bytes(), lower.as_bytes(), id];
            if tx.query_row(&query, values, |row| row.get(0))? {
                return Ok(true);
            }
        }
        Ok(false)
    };
    let first = first_original(tx, id)?;
    let mut same = tx.prepare("SELECT id FROM attachments WHERE copy_of = ?1")?;
    let same = same.query_map([&first], |row| row.get(0))?;
    let same = same.collect::<rusqlite::Result<Vec<String>>>()?;
    for name in same.iter().chain([&first]) {
        if names(
            "page_id = (SELECT owner_id FROM attachments WHERE id = ?3)",
            name,
        )? {
            return Ok(true);
        }
    }
    // The rest is a walk through all notes.
    names("?3 = ?3", id)
}

impl Store {
    /// Stores a finished file and its record. On the disk when this returns `Ok`. No step of undo.
    pub fn add_attachment(
        &mut self,
        session: &Session,
        new: NewAttachment,
        now_ms: i64,
    ) -> Result<Session> {
        self.require_current(session)?;
        require_page(session, new.page)?;
        if new.pixels.is_some_and(|both| !both_in_range(both)) {
            return refuse(AttachmentError::BadPixels);
        }
        let age_ms = self.lock.advance_age(now_ms)?;
        let NewAttachment { id, page, .. } = new;
        let byte_count = i64::try_from(new.file.bytes()).unwrap_or(i64::MAX);
        let sha256 = *new.file.sha256();
        new.file.put(&path(&self.dir, &sha256))?;
        let pixels = new.pixels.unzip();
        let name: String = new.file_name.chars().take(255).collect();
        self.write(&[], &Object::new(), Hlc::ZERO, |tx| {
            tx.execute(
                "INSERT INTO attachments (id, kind, sha256, byte_count, mime_type, file_name, owner_type, owner_id, web_mark,
                                          pixel_width, pixel_height)
                 VALUES (?1, 'file', ?2, ?3, ?4, ?5, 'page', ?6, ?7, ?8, ?9)",
                params![
                    id.to_string(),
                    sha256,
                    byte_count,
                    new.mime_type,
                    name,
                    page.to_string(),
                    new.web_mark,
                    pixels.0,
                    pixels.1
                ],
            )?;
            watch(tx, &id.to_string(), age_ms)
        })?;
        Ok(self.renewed(session))
    }

    /// Gives a page its own records for files of other pages, before a block that names them is put into it. Goes through
    /// `ids`; one whose record is gone is passed over. Gives the new records; [`Reader::attachment_in`] tells which is which.
    pub fn copy_attachments(
        &mut self,
        session: &Session,
        page: Uuid,
        ids: &[Uuid],
        now_ms: i64,
    ) -> Result<(Session, Vec<Uuid>)> {
        self.require_current(session)?;
        require_page(session, page)?;
        let age_ms = self.lock.advance_age(now_ms)?;
        let mut made: Vec<Uuid> = Vec::new();
        let mut sources = Vec::new();
        for id in ids {
            if owned(&self.conn, page, *id)?.is_some() {
                continue;
            }
            let Some(source) = by_id(&self.conn, *id)? else {
                continue;
            };
            let copy = copy_id(page, source.copy_of.unwrap_or(source.id));
            if !made.contains(&copy) {
                made.push(copy);
                sources.push(source.id);
            }
        }
        if made.is_empty() {
            return Ok((session.clone(), made));
        }
        self.write(&[], &Object::new(), Hlc::ZERO, |tx| {
            for source in &sources {
                let id = copy_record(tx, page, &source.to_string())?;
                watch(tx, &id, age_ms)?;
            }
            Ok(())
        })?;
        Ok((self.renewed(session), made))
    }

    /// Removes the records that nobody has ever used, and then every file that nobody needs: see the top of this file. Call
    /// it once a day after the backup, and never beside a backup that is just being made. A backup that cannot be read may
    /// need any file, so nothing is deleted then. Gives the number of deleted files.
    pub fn clean_attachments(&mut self, now_ms: i64) -> Result<usize> {
        let age_ms = self.lock.advance_age(now_ms)?;
        self.write_notes(|tx| {
            tx.execute(
                "UPDATE unplaced_attachments SET age_ms = ?1 WHERE age_ms > ?1",
                [age_ms],
            )?;
            let mut waiting =
                tx.prepare("SELECT attachment_id, age_ms FROM unplaced_attachments")?;
            let waiting = waiting
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<Vec<(String, i64)>>>()?;
            for (id, since) in waiting {
                // shortcut: a record that was named once is not asked again, because operations are never pruned; ask all
                // of them again when they are.
                let mut is_done = is_named(tx, &id)?;
                if !is_done && age_ms - since > TRASH_DAYS * DAY_MS {
                    is_done = true;
                    let file = "id = ?1 AND kind = 'file'";
                    let delete =
                        format!("DELETE FROM attachments WHERE {file} AND server_seq IS NULL");
                    tx.execute(&delete, [&id])?;
                    let release = format!("UPDATE attachments SET state = 'released' WHERE {file}");
                    tx.execute(&release, [&id])?;
                }
                if is_done {
                    tx.execute(
                        "DELETE FROM unplaced_attachments WHERE attachment_id = ?1",
                        [&id],
                    )?;
                }
            }
            Ok(())
        })?;

        let mut held = BTreeSet::new();
        add_hashes(&self.conn, &mut held)?;
        for backup in backups(&self.dir)? {
            add_hashes(&open_read_only(&backup.path)?, &mut held)?;
        }
        let aside = self.dir.join(SET_ASIDE);
        if aside.try_exists()? {
            for entry in fs::read_dir(aside)? {
                // Often there because it is damaged; that must not keep every file for good.
                let old = open_read_only(&entry?.path().join(FILE));
                let _ = old.and_then(|conn| add_hashes(&conn, &mut held));
            }
        }
        let held: BTreeSet<PathBuf> = held.iter().map(|hash| path(&self.dir, hash)).collect();
        let is_hash = |path: &PathBuf| {
            let name = path.file_name().and_then(|name| name.to_str());
            name.is_some_and(|name| name.len() == 64 && name.bytes().all(|b| b.is_ascii_hexdigit()))
        };
        let mut deleted = 0;
        for path in entries(&self.dir)? {
            if is_hash(&path) && !held.contains(&path) {
                fs::remove_file(path)?;
                deleted += 1;
            }
        }
        Ok(deleted)
    }

    /// The student has answered that this file may be run. `ending` is that of the name it is opened under.
    pub fn allow_run(&mut self, sha256: &[u8; 32], ending: &str) -> Result<()> {
        self.write_notes(|tx| {
            let add = "INSERT OR IGNORE INTO run_allowed (sha256, ending) VALUES (?1, ?2)";
            tx.execute(add, params![sha256, ending])?;
            Ok(())
        })
    }
}

impl Reader {
    pub fn attachment(&self, id: Uuid) -> Result<Option<Attachment>> {
        by_id(&self.conn, id)
    }

    /// The record that a block of `page` means with `id`: the page's own one, else the one with this ID.
    pub fn attachment_in(&self, page: Uuid, id: Uuid) -> Result<Option<Attachment>> {
        match owned(&self.conn, page, id)? {
            Some(own) => Ok(Some(own)),
            None => by_id(&self.conn, id),
        }
    }

    /// The records of a page.
    pub fn attachments_of(&self, page: Uuid) -> Result<Vec<Attachment>> {
        let condition = "owner_type = 'page' AND owner_id = ?1 ORDER BY file_name, id";
        let mut statement = self.conn.prepare(&format!("{SELECT} AND {condition}"))?;
        let mut rows = statement.query([page.to_string()])?;
        let mut found = Vec::new();
        while let Some(row) = rows.next()? {
            found.push(read(row)?);
        }
        Ok(found)
    }

    /// The stored file, to read. Only its size is compared; whoever reads all of it compares the hash too.
    pub fn attachment_file(&self, attachment: &Attachment) -> Result<File> {
        let file = match File::open(path(&self.dir, &attachment.sha256)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return refuse(AttachmentError::FileMissing);
            }
            file => file?,
        };
        if file.metadata()?.len() != attachment.byte_count {
            return refuse(AttachmentError::FileDamaged);
        }
        Ok(file)
    }

    /// The records whose file is not here or has another size: what to say after a restore, and what sync will fetch.
    pub fn missing_attachments(&self) -> Result<Vec<Attachment>> {
        let mut missing = Vec::new();
        let mut statement = self.conn.prepare(&format!("{SELECT} ORDER BY id"))?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let attachment = read(row)?;
            match self.attachment_file(&attachment) {
                Ok(_) => {}
                Err(StoreError::Attachment(_)) => missing.push(attachment),
                Err(error) => return Err(error),
            }
        }
        Ok(missing)
    }

    /// The stored file with this hash, if a record names it and it is there.
    pub fn content(&self, sha256: &[u8; 32]) -> Result<Option<File>> {
        let query = "SELECT EXISTS (SELECT 1 FROM attachments WHERE sha256 = ?1)";
        if !self.conn.query_row(query, [sha256], |row| row.get(0))? {
            return Ok(None);
        }
        Ok(File::open(path(&self.dir, sha256)).ok())
    }

    pub fn may_run(&self, sha256: &[u8; 32], ending: &str) -> Result<bool> {
        let query = "SELECT EXISTS (SELECT 1 FROM run_allowed WHERE sha256 = ?1 AND ending = ?2)";
        let values = params![sha256, ending];
        Ok(self.conn.query_row(query, values, |row| row.get(0))?)
    }
}

// One look of the age clock is far shorter than the thirty days.
const _: () = assert!(MAX_STEP_MS < TRASH_DAYS * DAY_MS);

#[cfg(test)]
mod tests;
