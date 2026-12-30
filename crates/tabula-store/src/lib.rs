// SPDX-License-Identifier: AGPL-3.0-only
#![doc = include_str!("../README.md")]
mod backup;
mod error;
mod files;
mod journal;
mod schema;
mod search;
mod store;

pub use backup::{BackupFile, Reason, Retention, backups, newest_good_backup, restore};
pub use error::{Result, StoreError};
pub use journal::Overwritten;
pub use search::{Hit, SearchResults};
/// The database version that this build writes (`PRAGMA user_version`). An update must not bring an older one.
pub const SCHEMA_VERSION: u32 = schema::MIGRATIONS.len() as u32;
pub use store::{
    Change, Cleared, Device, Edited, NoteBlock, Outcome, Reader, Session, Store, Undone,
};
