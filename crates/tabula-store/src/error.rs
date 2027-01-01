// SPDX-License-Identifier: AGPL-3.0-only
use std::path::PathBuf;
use std::{fmt, io};

use rusqlite::ErrorCode;
use tabula_core::DecodeError;
use tabula_core::mutations::EditError;

use crate::attachments::AttachmentError;
use crate::notes::NoteRefusal;
use crate::notes::pages::{PageError, RecordType};

pub type Result<T, E = StoreError> = std::result::Result<T, E>;

/// Why the store refused or failed. Texts name tables, shapes and IDs, never the content of a record.
#[derive(Debug)]
pub enum StoreError {
    /// The file is not a sound database. No record was changed; offer [`restore`](crate::restore).
    Damaged(Vec<String>),
    /// No database, or an empty one, where backups or an interrupted restore show that there was data.
    Missing,
    /// Another [`Store`](crate::Store) has this directory open.
    InUse,
    /// The database is older than what this device last wrote: someone put an old copy in its place, or its WAL is
    /// gone. Nothing was changed. Find the newer file or a backup, or accept this one:
    /// `restore(dir, &dir.join("tabula.db"), new_device, now_ms)`.
    OlderFile {
        found: i64,
        last: i64,
    },
    /// Written by a newer app. [`Reader::open`](crate::Reader::open) can still read it.
    NewerSchema {
        found: usize,
        supported: usize,
    },
    /// Rolled back: the file is as before, and `backup` holds a verified copy.
    Migration {
        from: usize,
        to: usize,
        backup: Option<PathBuf>,
        source: Box<StoreError>,
    },
    /// A change was made from an old copy and lacks something that is stored: merge it with the stored record first
    /// (`merge_entities`). The whole batch was refused.
    Stale {
        entity: RecordType,
        id: String,
    },
    /// The database has changed since the session was read. Nothing was stored: read a new session and edit again.
    Changed,
    /// The edit itself is refused: see the error of the core.
    Edit(EditError),
    /// The same for pages and words.
    Page(PageError),
    /// The content of a page is not changed, and why.
    Note(NoteRefusal),
    /// A file is not stored, or not given out, and why.
    Attachment(AttachmentError),
    /// `create_linked_task` got an edit that does not create one task with a `source_note`.
    NotALinkedTask,
    /// A journal has no entry with this number any more, or its record is gone.
    NoSuchEntry(i64),
    /// An imported database holds two records with one ID. Nothing was imported.
    Duplicate {
        entity: RecordType,
        id: String,
    },
    /// The document to import has another domain schema version.
    UnsupportedDocument(i64),
    /// A stored record is of a type this version does not know.
    UnknownRecordType(String),
    /// A stored or imported record does not have the expected shape.
    Decode(DecodeError),
    /// Only the search index failed; the records are not affected. The next start repairs it,
    /// or `rebuild_search` now.
    SearchIndex(String),
    DiskFull,
    Sqlite(rusqlite::Error),
    Io(io::Error),
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => {
                StoreError::Damaged(vec![error.to_string()])
            }
            Some(ErrorCode::DiskFull) => StoreError::DiskFull,
            _ => StoreError::Sqlite(error),
        }
    }
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::StorageFull => StoreError::DiskFull,
            _ => StoreError::Io(error),
        }
    }
}

impl From<EditError> for StoreError {
    fn from(error: EditError) -> Self {
        StoreError::Edit(error)
    }
}

impl From<PageError> for StoreError {
    fn from(error: PageError) -> Self {
        StoreError::Page(error)
    }
}

impl From<DecodeError> for StoreError {
    fn from(error: DecodeError) -> Self {
        StoreError::Decode(error)
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Damaged(problems) => {
                write!(f, "the database is damaged: {}", problems.join("; "))
            }
            Self::Missing => f.write_str("the database is missing, but it existed before"),
            Self::InUse => f.write_str("the profile is already open"),
            Self::OlderFile { found, last } => {
                write!(
                    f,
                    "the database has {found} writes, but this device made {last}"
                )
            }
            Self::NewerSchema { found, supported } => {
                write!(f, "database schema {found} is newer than {supported}")
            }
            Self::Migration {
                from, to, source, ..
            } => write!(f, "migration from schema {from} to {to} failed: {source}"),
            Self::Stale { entity, id } => {
                write!(
                    f,
                    "{} {id}: the stored record has changes that this one lacks",
                    entity.as_str()
                )
            }
            Self::Changed => f.write_str("the database has changed since it was read"),
            Self::Edit(error) => error.fmt(f),
            Self::Page(error) => error.fmt(f),
            Self::Note(refusal) => write!(f, "the note was not changed: {refusal:?}"),
            Self::Attachment(error) => write!(f, "the file: {error:?}"),
            Self::NotALinkedTask => f.write_str("the edit does not create one linked task"),
            Self::NoSuchEntry(number) => write!(f, "no journal entry {number}"),
            Self::Duplicate { entity, id } => {
                write!(f, "{} {id} occurs more than once", entity.as_str())
            }
            Self::UnsupportedDocument(version) => {
                write!(f, "unsupported document schema version {version}")
            }
            Self::UnknownRecordType(name) => write!(f, "unknown record type {name}"),
            Self::Decode(error) => error.fmt(f),
            Self::SearchIndex(error) => write!(f, "search index: {error}"),
            Self::DiskFull => f.write_str("the disk is full"),
            Self::Sqlite(error) => error.fmt(f),
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for StoreError {}
