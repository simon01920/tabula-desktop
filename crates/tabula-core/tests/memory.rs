// SPDX-License-Identifier: MIT OR Apache-2.0
//! Memory needed to read hostile files. A single test, because the counter covers the whole process.

use peak_alloc::PeakAlloc;
use sha2::{Digest, Sha256};
use tabula_core::backup::{Backup, BackupError};
use tabula_core::json::MAX_VALUES_PHONE;
use tabula_core::{AppSettings, Database, DecodeError, OpenError};

#[global_allocator]
static MEMORY: PeakAlloc = PeakAlloc;

const MB: usize = 1024 * 1024;

/// A valid, correctly signed backup of about `size` bytes with `item` repeated under an unknown key of the root or of the settings.
fn backup(item: &str, size: usize, in_settings: bool) -> Vec<u8> {
    let items = vec![item; size / (item.len() + 1)].join(",");
    let member = format!("\"aaa\":[{items}],");
    let database = Database::new(AppSettings::untouched()).encode();
    let database = match in_settings {
        true => database.replacen("\"settings\":{", &format!("\"settings\":{{{member}"), 1),
        false => database.replacen('{', &format!("{{{member}"), 1),
    };
    let sha256: String = Sha256::digest(&database)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let manifest = format!(
        r#"{{"createdAt":0,"databaseByteCount":{},"entityCounts":{{}},"format":"tabula.backup","formatVersion":1,"schemaVersion":1,"sha256":"{sha256}"}}"#,
        database.len()
    );
    format!("TABULA-BACKUP\n{manifest}\n{database}").into_bytes()
}

/// Reads the file and returns the result with the peak of additional memory.
fn read(bytes: &[u8]) -> (Result<(), BackupError>, usize) {
    let before = MEMORY.current_usage();
    MEMORY.reset_peak_usage();
    let result = Backup::read(bytes)
        .and_then(|backup| backup.database())
        .map(|_| ());
    (result, MEMORY.peak_usage() - before)
}

#[test]
fn memory_stays_a_small_multiple_of_the_file() {
    // The file of the review: 11 MB that needed 190 times as much.
    let (result, peak) = read(&backup("{\"\":0}", 11 * MB, false));
    assert_eq!(result, Ok(()));
    assert!(peak < 25 * 11 * MB, "{} MB", peak / MB);

    for item in [
        "{\"\":0}",
        "{}",
        "[]",
        "0",
        "\"\"",
        "\"a\"",
        "[0]",
        "[[0]]",
        "{\"a\":{\"b\":1.5}}",
        "1e1",
    ] {
        for in_settings in [false, true] {
            let bytes = backup(item, MB, in_settings);
            let (result, peak) = read(&bytes);
            let factor = peak as f64 / bytes.len() as f64;
            println!("{item:18} in settings: {in_settings:5} {factor:5.1}x {result:?}");
            assert!(factor < 40.0, "{item}: {factor}");
            assert_eq!(result, Ok(()), "{item}");
        }
    }
    // At the size limit too: a typed error, and less than a gigabyte.
    let bytes = backup("{\"\":0}", 63 * MB, false);
    let (result, peak) = read(&bytes);
    println!("63 MB: {} MB, {result:?}", peak / MB);
    assert_eq!(
        result,
        Err(BackupError::Database(OpenError::Decode(
            DecodeError::TooManyValues
        )))
    );
    assert!(peak < 1024 * MB, "{} MB", peak / MB);

    // The worst file of the review, different keys in the settings, with the limit for phones: just below it, and far
    // above it.
    for (count, is_accepted) in [(999_000, true), (4_400_000, false)] {
        let mut members = String::new();
        for number in 0..count {
            members.push_str(&format!("\"k{number}\":0,"));
        }
        let database = Database::new(AppSettings::untouched()).encode();
        let start = format!("\"settings\":{{{members}");
        let database = database.replacen("\"settings\":{", &start, 1);
        drop((members, start));
        let before = MEMORY.current_usage();
        MEMORY.reset_peak_usage();
        let result = Database::open_limited(database.as_bytes(), MAX_VALUES_PHONE).map(|_| ());
        let peak = MEMORY.peak_usage() - before;
        println!("phone, {count} keys: {} MB, {result:?}", peak / MB);
        let too_many = Err(OpenError::Decode(DecodeError::TooManyValues));
        assert_eq!(result, if is_accepted { Ok(()) } else { too_many });
        assert!(peak < 300 * MB, "{} MB", peak / MB);
    }
}
