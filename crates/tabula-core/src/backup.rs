// SPDX-License-Identifier: MIT OR Apache-2.0
//! The `.tabulabackup` file:
//!
//! ```text
//! TABULA-BACKUP
//! {"createdAt":…,"databaseByteCount":…,"entityCounts":{…},"format":"tabula.backup","formatVersion":1,"schemaVersion":1,"sha256":"…"}
//! <indented database JSON of exactly databaseByteCount bytes>
//! ```
//!
//! Attachment files are not included.

use std::collections::BTreeMap;
use std::fmt;

use sha2::{Digest, Sha256};

use crate::json::codec::{put, read_member, value_object};
use crate::json::{DecodeError, Json, JsonCodec, MAX_VALUES, Object};
use crate::model::{Database, Entity, EntityType, Millis, OpenError, with_collections};

/// Larger files are refused. Check the size of a file against this before reading it into memory.
pub const MAX_BACKUP_BYTES: usize = 64 * 1024 * 1024;

/// The manifest has about 20 values; the rest is room for newer formats.
const MAX_MANIFEST_VALUES: usize = 10_000;

const MAGIC_LINE: &[u8] = b"TABULA-BACKUP";
const FORMAT: &str = "tabula.backup";
const FORMAT_VERSION: i64 = 1;

value_object! {
    /// What a backup says about itself.
    BackupManifest {
        format: String = "format",
        format_version: i64 = "formatVersion",
        schema_version: i64 = "schemaVersion",
        created_at: Millis = "createdAt",
        /// Records that are not deleted, by the name of their [`EntityType`]. Informative only.
        entity_counts: BTreeMap<String, i64> = "entityCounts",
        database_byte_count: i64 = "databaseByteCount",
        /// SHA-256 of the database bytes in hexadecimal.
        sha256: String = "sha256",
    }
}

/// A backup whose size and checksum are correct.
#[derive(Clone, Debug, PartialEq)]
pub struct Backup {
    manifest: BackupManifest,
    database: Vec<u8>,
}

impl Backup {
    /// Packs a database. What [`Backup::read`] and [`Backup::database`] would refuse is refused here too, so every
    /// backup that is written can be restored.
    pub fn new(database: &Database, created_at: Millis) -> Result<Self, BackupError> {
        fn live<E: Entity>(records: &[E]) -> (String, i64) {
            (
                E::TYPE.as_str().to_owned(),
                records.iter().filter(|record| !record.is_deleted()).count() as i64,
            )
        }
        macro_rules! counts {
            ($($field:ident),*) => { BTreeMap::from([$(live(&database.$field)),*]) };
        }
        let mut entity_counts = with_collections!(counts);
        entity_counts.insert(EntityType::Settings.as_str().to_owned(), 1);
        let bytes = database.encode_pretty().into_bytes();
        let manifest = BackupManifest {
            format: FORMAT.to_owned(),
            format_version: FORMAT_VERSION,
            schema_version: database.schema_version,
            created_at,
            entity_counts,
            database_byte_count: bytes.len() as i64,
            sha256: checksum(&bytes),
        };
        let backup = Backup {
            manifest,
            database: bytes,
        };
        if backup.to_bytes().len() > MAX_BACKUP_BYTES {
            return Err(BackupError::TooLarge);
        }
        backup.database()?;
        Ok(backup)
    }

    /// The bytes of the file.
    pub fn to_bytes(&self) -> Vec<u8> {
        let manifest = self.manifest.to_json().to_canonical();
        [
            MAGIC_LINE,
            b"\n",
            manifest.as_bytes(),
            b"\n",
            &self.database,
        ]
        .concat()
    }

    /// Reads an untrusted file and checks size, format, byte count and checksum. Does not read the database yet.
    pub fn read(bytes: &[u8]) -> Result<Self, BackupError> {
        if bytes.len() > MAX_BACKUP_BYTES {
            return Err(BackupError::TooLarge);
        }
        let mut parts = bytes.splitn(3, |byte| *byte == b'\n');
        let (Some(MAGIC_LINE), Some(manifest), Some(database)) =
            (parts.next(), parts.next(), parts.next())
        else {
            return Err(BackupError::NotABackup);
        };
        let manifest = Json::parse_limited(manifest, MAX_MANIFEST_VALUES)
            .and_then(|json| BackupManifest::from_json(&json))
            .map_err(BackupError::Manifest)?;
        if manifest.format != FORMAT {
            return Err(BackupError::NotABackup);
        }
        if manifest.format_version > FORMAT_VERSION {
            return Err(BackupError::NewerFormat(manifest.format_version));
        }
        if usize::try_from(manifest.database_byte_count) != Ok(database.len()) {
            return Err(BackupError::WrongByteCount {
                expected: manifest.database_byte_count,
                found: database.len(),
            });
        }
        if !manifest.sha256.eq_ignore_ascii_case(&checksum(database)) {
            return Err(BackupError::WrongChecksum);
        }
        Ok(Backup {
            manifest,
            database: database.to_vec(),
        })
    }

    pub fn manifest(&self) -> &BackupManifest {
        &self.manifest
    }

    /// The database inside, when this version can use it.
    pub fn database(&self) -> Result<Database, BackupError> {
        self.database_limited(MAX_VALUES)
    }

    /// [`Backup::database`] with another limit for the number of values, on a phone
    /// [`MAX_VALUES_PHONE`](crate::json::MAX_VALUES_PHONE).
    pub fn database_limited(&self, max_values: usize) -> Result<Database, BackupError> {
        Database::open_limited(&self.database, max_values).map_err(BackupError::Database)
    }
}

fn checksum(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Why a file cannot be restored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackupError {
    TooLarge,
    NotABackup,
    /// The file format is of a newer app version.
    NewerFormat(i64),
    Manifest(DecodeError),
    /// Cut off or extended.
    WrongByteCount {
        expected: i64,
        found: usize,
    },
    WrongChecksum,
    /// The database is damaged or of another schema version.
    Database(OpenError),
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackupError::TooLarge => f.write_str("the file is too large"),
            BackupError::NotABackup => f.write_str("not a Tabula backup"),
            BackupError::NewerFormat(version) => {
                write!(f, "backup format {version} needs a newer app")
            }
            BackupError::Manifest(error) => write!(f, "damaged manifest: {error}"),
            BackupError::WrongByteCount { expected, found } => {
                write!(f, "expected {expected} database bytes, found {found}")
            }
            BackupError::WrongChecksum => f.write_str("the checksum does not match"),
            BackupError::Database(error) => write!(f, "damaged database: {error}"),
        }
    }
}

impl std::error::Error for BackupError {}
