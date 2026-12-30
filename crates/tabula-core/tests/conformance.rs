// SPDX-License-Identifier: MIT OR Apache-2.0
//! Against files written by the mobile Swift core (`tests/fixtures/mobile-golden`).

use std::fs;
use std::path::PathBuf;

use sha2::{Digest, Sha256};
use tabula_core::backup::{Backup, BackupError};
use tabula_core::{
    AppSettings, Database, EntityMeta, Hlc, Json, JsonCodec, Millis, Object, OpenError, absence_id,
    lesson_occurrence_id,
};

/// The files with this ending; fails when there are not exactly six, so a missing folder cannot pass.
fn golden(ending: &str) -> Vec<(String, Vec<u8>)> {
    let folder =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/mobile-golden");
    let files: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_str().unwrap().ends_with(ending))
        .map(|path| {
            (
                path.file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .replace(ending, ""),
                fs::read(path).unwrap(),
            )
        })
        .collect();
    assert_eq!(files.len(), 6, "{ending}");
    files
}

#[test]
fn databases_re_encode_to_the_same_bytes() {
    for (name, bytes) in golden(".database.json") {
        let database = Database::open(&bytes).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(database.encode().as_bytes() == bytes, "{name}");
        // Everything in the files is known to the model, so the typed coding was really exercised.
        assert!(database.extra.is_empty(), "{name}");
        assert!(
            database.tasks.iter().all(|task| task.extra.is_empty()),
            "{name}"
        );
    }
}

#[test]
fn backups_are_valid_and_rebuild_to_the_same_bytes() {
    let databases = golden(".database.json");
    for (name, bytes) in golden(".tabulabackup") {
        let backup = Backup::read(&bytes).unwrap_or_else(|error| panic!("{name}: {error}"));
        let database = backup.database().unwrap();
        let (_, plain) = databases.iter().find(|(other, _)| *other == name).unwrap();
        assert!(database.encode().as_bytes() == plain, "{name}");
        assert!(
            Backup::new(&database, backup.manifest().created_at)
                .unwrap()
                .to_bytes()
                == bytes,
            "{name}"
        );
    }
}

#[test]
fn absence_ids_derive_from_lesson_and_date() {
    let mut checked = 0;
    for (name, bytes) in golden(".database.json") {
        for absence in Database::open(&bytes).unwrap().absences {
            assert_eq!(
                absence.id,
                absence_id(absence.lesson_id, absence.date),
                "{name}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 14);
}

/// The schedule results of the Swift core name occurrences; absences mark some of them.
#[test]
fn occurrence_ids_have_the_form_the_swift_core_writes() {
    let results = golden(".results.json");
    let mut checked = 0;
    for (name, bytes) in golden(".database.json") {
        let text =
            std::str::from_utf8(&results.iter().find(|(other, _)| *other == name).unwrap().1)
                .unwrap();
        for absence in Database::open(&bytes).unwrap().absences {
            if text.contains(&lesson_occurrence_id(absence.lesson_id, absence.date)) {
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

/// Damages every golden file in many places: an error or a changed value is fine, a panic is not.
#[test]
fn damaged_files_never_panic() {
    for (name, bytes) in golden(".database.json") {
        for position in (0..bytes.len()).step_by(997) {
            let mut damaged = bytes.clone();
            damaged[position] = b"\"{[]}:,0-\\\xFF"[position % 11];
            let _ = Database::open(&damaged);
            assert!(
                Database::open(&bytes[..position]).is_err(),
                "{name} cut at {position}"
            );
        }
    }
    for (name, bytes) in golden(".tabulabackup") {
        let database_start =
            bytes.len() - Backup::read(&bytes).unwrap().manifest().database_byte_count as usize;
        for position in (0..bytes.len()).step_by(997) {
            let mut damaged = bytes.clone();
            damaged[position] ^= 1;
            assert!(
                Backup::read(&damaged).is_err() || position < database_start,
                "{name} at {position}"
            );
        }
    }
}

#[test]
fn hostile_backups_are_refused() {
    let (_, bytes) = golden(".tabulabackup").remove(0);
    let edit = |from: &str, to: &str| {
        let text = String::from_utf8(bytes.clone()).unwrap();
        assert!(text.contains(from), "{from}");
        Backup::read(text.replacen(from, to, 1).as_bytes())
    };
    assert_eq!(
        edit("TABULA-BACKUP", "TABULA-BACKUQ"),
        Err(BackupError::NotABackup)
    );
    assert_eq!(
        edit("tabula.backup", "other.backup"),
        Err(BackupError::NotABackup)
    );
    assert_eq!(
        edit("\"formatVersion\":1", "\"formatVersion\":2"),
        Err(BackupError::NewerFormat(2))
    );
    assert!(matches!(
        edit("\"formatVersion\":1", "\"formatVersion\":\"1\""),
        Err(BackupError::Manifest(_))
    ));
    assert!(matches!(
        edit("\"databaseByteCount\":", "\"databaseByteCount\":-"),
        Err(BackupError::WrongByteCount { .. })
    ));
    assert_eq!(
        edit("\"sha256\":\"", "\"sha256\":\"0"),
        Err(BackupError::WrongChecksum)
    );
    let mut changed = bytes.clone();
    let last = changed.len() - 3;
    changed[last] ^= 1;
    assert_eq!(Backup::read(&changed), Err(BackupError::WrongChecksum));
    assert!(matches!(
        Backup::read(&bytes[..bytes.len() - 1]),
        Err(BackupError::WrongByteCount { .. })
    ));
    for text in ["", "TABULA-BACKUP", "TABULA-BACKUP\n{}", "hello\n{}\n{}"] {
        assert_eq!(Backup::read(text.as_bytes()), Err(BackupError::NotABackup));
    }
    assert!(matches!(
        Backup::read(b"TABULA-BACKUP\n{bad}\n{}"),
        Err(BackupError::Manifest(_))
    ));
    let mut large = bytes;
    large.resize(tabula_core::backup::MAX_BACKUP_BYTES + 1, b' ');
    assert_eq!(Backup::read(&large), Err(BackupError::TooLarge));
}

/// A correctly signed backup of any database text, also of one that `Backup::new` refuses.
fn packed(database: &str) -> Vec<u8> {
    let sha256: String = Sha256::digest(database)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let count = database.len();
    format!(
        "TABULA-BACKUP\n{{\"createdAt\":0,\"databaseByteCount\":{count},\"entityCounts\":{{}},\"format\":\"tabula.backup\",\"formatVersion\":1,\"schemaVersion\":1,\"sha256\":\"{sha256}\"}}\n{database}"
    )
    .into_bytes()
}

#[test]
fn backups_that_could_not_be_read_are_not_written() {
    let with = |value: Json| {
        let mut database = Database::new(AppSettings::untouched());
        database.extra.insert("future".to_owned(), value);
        Backup::new(&database, Millis::new(0).unwrap()).map(|_| ())
    };
    let limit = tabula_core::backup::MAX_BACKUP_BYTES;
    assert_eq!(with(Json::String("x".repeat(limit - 10_000))), Ok(()));
    assert_eq!(
        with(Json::String("x".repeat(limit))),
        Err(BackupError::TooLarge)
    );
    let nested = (0..70).fold(Json::Null, |inner, _| Json::Array(vec![inner]));
    assert!(matches!(with(nested), Err(BackupError::Database(_))));
}

#[test]
fn other_schema_versions_are_recognised() {
    let (_, bytes) = golden(".database.json").remove(0);
    let mut database = Database::open(&bytes).unwrap();
    database.schema_version = 2;
    let newer = Err(BackupError::Database(OpenError::Newer(2)));
    assert_eq!(
        Backup::new(&database, Millis::new(0).unwrap()),
        newer,
        "not written either"
    );
    let read = Backup::read(&packed(&database.encode_pretty()))
        .unwrap()
        .database();
    assert_eq!(read, Err(BackupError::Database(OpenError::Newer(2))));
    // Even when the rest has a shape this version cannot read.
    assert_eq!(
        Database::open(br#"{"schemaVersion":3,"settings":7}"#),
        Err(OpenError::Newer(3))
    );
    assert_eq!(
        Database::open(br#"{"schemaVersion":0}"#),
        Err(OpenError::UnknownVersion(0))
    );
    assert!(matches!(Database::open(b"{}"), Err(OpenError::Decode(_))));
    assert!(matches!(Database::open(b"[]"), Err(OpenError::Decode(_))));
}

/// Puts `value` at `path`; numbers in the path are array positions.
fn set(json: &mut Json, path: &[&str], value: Json) {
    let Some((step, rest)) = path.split_first() else {
        *json = value;
        return;
    };
    match json {
        Json::Object(members) => {
            if !members.contains_key(step) {
                members.insert((*step).to_owned(), Json::Null);
            }
            set(members.get_mut(step).unwrap(), rest, value);
        }
        Json::Array(items) => set(&mut items[step.parse::<usize>().unwrap()], rest, value),
        other => panic!("{step} in {other:?}"),
    }
}

#[test]
fn unknown_keys_survive_an_edit_of_known_ones() {
    let (_, bytes) = golden(".database.json")
        .into_iter()
        .find(|(name, _)| name == "secondary")
        .unwrap();
    let mut json = Json::parse(&bytes).unwrap();
    let Some(Json::Array(tasks)) = json.get("tasks") else {
        panic!()
    };
    let with_subtasks = tasks
        .iter()
        .position(|task| task.get("subtasks") != Some(&Json::Array(vec![])))
        .unwrap();
    let task = with_subtasks.to_string();
    let future = Json::parse(br#"{"flags":[true,null,1.5],"n":7}"#).unwrap();
    let mut paths = vec![
        vec!["syncGeneration"],
        vec!["pages"],
        vec!["settings", "future"],
        vec!["tasks", &task, "subtasks", "0", "future"],
    ];
    let arrays = [
        "timetables",
        "subjects",
        "bellSchedules",
        "lessons",
        "terms",
        "breaks",
        "overrides",
        "tasks",
        "exams",
        "reminderRules",
        "grades",
    ];
    let filled = arrays.into_iter().filter(|key| {
        json.get(key)
            .is_some_and(|array| *array != Json::Array(vec![]))
    });
    let filled: Vec<&str> = filled.collect();
    assert!(filled.len() >= 9, "{filled:?}");
    paths.extend(filled.iter().map(|key| vec![*key, "0", "future"]));
    for path in &paths {
        set(&mut json, path, future.clone());
    }

    let mut database = Database::open(json.to_canonical().as_bytes()).unwrap();
    assert_eq!(database.encode(), json.to_canonical());
    database.tasks[with_subtasks].title = "Renamed".to_owned();
    database.lessons.reverse();
    set(&mut json, &["tasks", &task, "title"], Json::from("Renamed"));
    assert_eq!(database.encode(), json.to_canonical());
}

#[test]
fn wrong_shapes_name_the_place() {
    let (_, bytes) = golden(".database.json")
        .into_iter()
        .find(|(name, _)| name == "secondary")
        .unwrap();
    let error = |path: &[&str], value: &str| {
        let mut json = Json::parse(&bytes).unwrap();
        set(&mut json, path, Json::parse(value.as_bytes()).unwrap());
        Database::open(json.to_canonical().as_bytes())
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        error(&["tasks", "1", "priority"], "\"extreme\""),
        "tasks[1].priority: unknown value"
    );
    assert_eq!(
        error(&["tasks", "0", "title"], "5"),
        "tasks[0].title: expected a string, found an integer"
    );
    assert_eq!(
        error(&["lessons", "0", "slot"], "{\"kind\":\"orbit\"}"),
        "lessons[0].slot.kind: unknown kind"
    );
    assert_eq!(
        error(&["subjects", "0", "id"], "\"x\""),
        "subjects[0].id: not a UUID"
    );
    assert_eq!(
        error(&["exams", "0", "meta"], "{}"),
        "exams[0].meta.isDeleted: missing"
    );
    assert_eq!(
        error(&["settings"], "null"),
        "settings: expected an object, found null"
    );
    assert_eq!(
        error(&["terms"], "{}"),
        "terms: expected an array, found an object"
    );
}

/// The store keeps one row per record; a database taken apart and put together again is the same.
#[test]
fn databases_can_be_taken_apart_and_rebuilt() {
    let mut files = golden(".database.json");
    let vectors =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/merge-vectors");
    // This one has an unknown record array as well.
    files.push((
        "merged".to_owned(),
        fs::read(vectors.join("secondary-merge.merged.database.json")).unwrap(),
    ));
    for (name, bytes) in files {
        let database = Database::open(&bytes).unwrap();
        let mut rebuilt = Database::new(AppSettings::untouched());
        let mut rows = 0;
        for (root_key, record) in database.records() {
            rebuilt.insert(root_key, record).unwrap();
            rows += 1;
        }
        assert!(rows > 20, "{name}");
        for (key, value) in database
            .extra
            .iter()
            .filter(|(key, _)| !rebuilt.extra.contains_key(key))
        {
            assert!(
                !matches!(value, Json::Array(_)),
                "{name}: {key} is not a record array"
            );
        }
        let missing: Vec<_> = database
            .extra
            .iter()
            .filter(|(key, _)| !rebuilt.extra.contains_key(key))
            .collect();
        let missing: Vec<_> = missing
            .into_iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        for (key, value) in missing {
            rebuilt.extra.insert(key, value);
        }
        assert!(rebuilt.encode().as_bytes() == bytes, "{name}");
        // Inserting again replaces.
        let (root_key, record) = database.records().last().unwrap();
        rebuilt.insert(root_key, record).unwrap();
        assert!(rebuilt.encode().as_bytes() == bytes, "{name}");
    }
}

#[test]
fn inserting_something_that_is_not_a_record_fails() {
    let mut database = Database::new(AppSettings::untouched());
    let (_, record) = database.records().next().unwrap();
    database.extra.insert("generation".to_owned(), Json::Int(1));
    let before = database.clone();
    for root_key in ["tasks", "schemaVersion", "generation"] {
        assert!(
            database.insert(root_key, record.clone()).is_err(),
            "{root_key}"
        );
    }
    let mut no_meta = record;
    no_meta.remove("meta");
    assert!(database.insert("pages", no_meta).is_err());
    assert_eq!(database, before);
}

fn object(text: &str) -> Object {
    let Json::Object(object) = Json::parse(text.as_bytes()).unwrap() else {
        panic!("{text}")
    };
    object
}

/// One at a time and all at once, for a type this crate knows and one it does not.
#[test]
fn inserting_a_changed_record_replaces_the_old_one() {
    let meta = EntityMeta::created(Hlc::ZERO).to_json().to_canonical();
    let task = |number: u8, title: &str| {
        object(&format!(
            r#"{{"id":"00000000-0000-4000-8000-00000000000{number}","meta":{meta},"title":"{title}","kind":"todo",
            "priority":"normal","subtasks":[],"attachments":[]}}"#
        ))
    };
    let page = |number: u8, title: &str| {
        object(&format!(
            r#"{{"id":"P{number}","meta":{meta},"title":"{title}"}}"#
        ))
    };
    let titles = |database: &Database| {
        let records = database.records().filter(|(key, _)| *key != "settings");
        let title =
            |(key, record): (&str, Object)| format!("{key} {}", record["title"].as_str().unwrap());
        records.map(title).collect::<Vec<_>>().join(", ")
    };
    let records = [
        ("pages", page(1, "a")),
        ("tasks", task(1, "a")),
        ("pages", page(2, "b")),
        ("tasks", task(2, "b")),
        ("pages", page(1, "changed")),
        ("tasks", task(1, "changed")),
        ("tasks", task(3, "c")),
        ("pages", page(3, "c")),
    ];
    let expected = "tasks changed, tasks b, tasks c, pages changed, pages b, pages c";
    let mut single = Database::new(AppSettings::untouched());
    for (root_key, record) in records.clone() {
        single.insert(root_key, record).unwrap();
    }
    assert_eq!(titles(&single), expected);
    let mut bulk = Database::new(AppSettings::untouched());
    bulk.insert_all(records).unwrap();
    assert_eq!(bulk, single);

    // Into data that is there already.
    let changes = [
        ("pages", page(2, "new")),
        ("pages", page(4, "d")),
        ("tasks", task(3, "new")),
    ];
    bulk.insert_all(changes).unwrap();
    let expected = "tasks changed, tasks b, tasks new, pages changed, pages new, pages c, pages d";
    assert_eq!(titles(&bulk), expected);

    // One bad record, and nothing of the rest goes in.
    let before = bulk.clone();
    for bad in [
        ("pages", object(r#"{"id":"P9"}"#)),
        ("tasks", page(9, "no task")),
    ] {
        assert!(
            bulk.insert_all([("tasks", task(4, "x")), ("pages", page(5, "x")), bad])
                .is_err()
        );
        assert_eq!(bulk, before);
    }
}

/// As many cards as a student can have. Comparing each with all others would take minutes here.
#[test]
fn many_records_go_in_at_once() {
    let meta = EntityMeta::created(Hlc::ZERO).to_json().to_canonical();
    let cards = |side: &str| -> Vec<(&str, Object)> {
        let card = |number| {
            object(&format!(
                r#"{{"id":"{number}","meta":{meta},"side":"{side}"}}"#
            ))
        };
        (0..50_000).map(|number| ("cards", card(number))).collect()
    };
    let mut database = Database::new(AppSettings::untouched());
    database.insert_all(cards("old")).unwrap();
    database.insert_all(cards("new")).unwrap();
    let Json::Array(items) = &database.extra["cards"] else {
        panic!()
    };
    assert_eq!(items.len(), 50_000);
    assert!(
        items
            .iter()
            .all(|card| card.get("side") == Some(&Json::from("new")))
    );
}

/// Numbers in fields of newer versions keep their text through a decode, an edit elsewhere and an encode.
#[test]
fn unknown_numbers_are_never_rounded() {
    let numbers = "[1.50,1E+5,-0,9007199254740993,9007199254740993.5,4.958014810908467e+18,18446744073709551616]";
    let text = Database::new(AppSettings::untouched()).encode();
    let text = text
        .replacen('{', &format!("{{\"aaa\":{numbers},"), 1)
        .replacen(
            "\"hourCycle\"",
            &format!("\"future\":{numbers},\"hourCycle\""),
            1,
        );
    let mut database = Database::open(text.as_bytes()).unwrap();
    assert_eq!(database.encode(), text);
    database.settings.sync_enabled = false;
    assert_eq!(
        database.encode(),
        text.replace("\"syncEnabled\":true", "\"syncEnabled\":false")
    );
}
