// SPDX-License-Identifier: AGPL-3.0-only
#![doc = include_str!("../README.md")]
mod attachments;
mod backup;
mod error;
mod files;
mod journal;
mod notes;
mod schema;
mod search;
mod store;

pub use attachments::{
    Attachment, AttachmentError, Incoming, IncomingFile, MAX_FILE_BYTES, NewAttachment, copy_id,
};
pub use backup::{BackupFile, Reason, Retention, backups, newest_good_backup, restore};
pub use error::{Result, StoreError};
pub use journal::Overwritten;
pub use notes::pages::{
    DictionaryWord, LANGUAGES, MAX_ICON, MAX_LEVELS, MAX_TITLE, MAX_WORD, NO_LANGUAGE, NewPage,
    Notebook, NotebookEdit, PAPERS, Page, PageError, RecordType, normal_word, word_id,
};
pub use notes::{
    Bytes, Engine, Gate, MAIN, MAX_BATCH, MAX_BATCH_BYTES, MAX_NOTE_BYTES, MAX_SEEN, NOTE_ENGINE,
    NewOperation, NoteBlock, NoteRefusal, Operation, OperationState, Recovered, RecoveredText,
    Seen, Snapshot, StaleNote, StoredNote, TRASH_DAYS, is_part_name,
};
pub use search::{Hit, SearchResults};
/// The database version that this build writes (`PRAGMA user_version`). An update must not bring an older one.
pub const SCHEMA_VERSION: u32 = schema::MIGRATIONS.len() as u32;
pub use store::{
    Change, Cleared, Device, Edited, EditedNotebook, Outcome, Reader, Session, Store, Undone,
};
