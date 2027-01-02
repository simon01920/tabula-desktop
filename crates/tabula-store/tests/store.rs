// SPDX-License-Identifier: AGPL-3.0-only
//! The public interface against real files: nothing is lost, nothing is half written, damage is found and repaired.

use std::fs;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rusqlite::Connection;
use tabula_core::sync::{
    HybridLogicalClock, delete, merge_databases, merge_entities, restore as undelete, stamp,
};
use tabula_core::{Database, EntityType, Hlc, Json, Subject, TaskItem, Uuid};
use tabula_store::{
    Change, Device, Reader, Reason, RecordType, Retention, Store, StoreError, backups,
    newest_good_backup, restore,
};
use tempfile::TempDir;

const NOW: i64 = 1_798_600_000_000;
const DAY: i64 = 86_400_000;
const A: Device = Device {
    id: Uuid::from_bytes([0xA; 16]),
    hlc_node: 0xA,
};
const B: Device = Device {
    id: Uuid::from_bytes([0xB; 16]),
    hlc_node: 0xB,
};

fn golden(name: &str) -> (Vec<u8>, Database) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/mobile-golden")
        .join(format!("{name}.database.json"));
    let bytes = fs::read(path).unwrap();
    let database = Database::open(&bytes).unwrap();
    (bytes, database)
}

fn open(dir: &Path) -> Store {
    Store::open(dir, A, NOW).unwrap()
}

fn filled(name: &str) -> (TempDir, Store, Database) {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    let database = golden(name).1;
    store.import(&database, NOW).unwrap();
    catch_up(&mut store);
    (dir, store, database)
}

/// Until the search index is complete.
fn catch_up(store: &mut Store) -> u32 {
    let mut portions = 1;
    while !store.catch_up_search().unwrap() {
        portions += 1;
    }
    assert!(store.search_is_complete().unwrap());
    portions
}

fn file(dir: &Path) -> PathBuf {
    dir.join("tabula.db")
}

fn sql(dir: &Path) -> Connection {
    Connection::open(file(dir)).unwrap()
}

/// Every authoritative row, for comparing before and after.
fn payloads(dir: &Path) -> Vec<(String, String, Vec<u8>)> {
    let conn = sql(dir);
    let mut statement = conn
        .prepare(
            "SELECT type, id, CAST(payload AS BLOB) FROM entities
             UNION ALL SELECT 'root', key, CAST(value AS BLOB) FROM root_values ORDER BY 1, 2",
        )
        .unwrap();
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn task(number: u32, title: &str, clock: &mut HybridLogicalClock) -> TaskItem {
    let json = format!(
        r#"{{"id":"{}","meta":{{"createdAt":"{zero}","fieldClocks":{{}},"isDeleted":false,"updatedAt":"{zero}"}},
            "title":"{title}","kind":"homework","priority":"normal","subtasks":[],"attachments":[]}}"#,
        Uuid::from_bytes(u128::from(number).to_be_bytes()),
        zero = Hlc::ZERO,
    );
    let task = <TaskItem as tabula_core::Record>::decode(json.as_bytes()).unwrap();
    stamp(None, &task, clock, NOW).unwrap()
}

#[test]
fn every_golden_database_comes_back_byte_for_byte() {
    for name in [
        "elementary",
        "preview",
        "secondary",
        "secondary-en",
        "university",
        "university-uk",
    ] {
        let (bytes, database) = golden(name);
        let dir = tempfile::tempdir().unwrap();
        let mut store = open(dir.path());
        store.import(&database, NOW).unwrap();
        catch_up(&mut store);
        assert!(store.load().unwrap().encode().as_bytes() == bytes, "{name}");
        drop(store);
        let store = open(dir.path());
        assert!(
            store.load().unwrap().encode().as_bytes() == bytes,
            "{name} reopened"
        );
        assert!(store.search_is_complete().unwrap());
    }
}

#[test]
fn unknown_keys_and_root_values_survive() {
    let mut json = Json::parse(&golden("secondary").0).unwrap();
    let Json::Object(root) = &mut json else {
        unreachable!()
    };
    root.insert(
        "pages".into(),
        Json::parse(br#"[{"id":"2"},{"id":"1"}]"#).unwrap(),
    );
    root.insert(
        "future".into(),
        Json::parse(br#"{"b":1.5,"a":null}"#).unwrap(),
    );
    let Some(Json::Array(tasks)) = root.get_mut("tasks") else {
        unreachable!()
    };
    let Json::Object(first) = &mut tasks[0] else {
        unreachable!()
    };
    first.insert("newField".into(), Json::parse(br#"{"x":[1,2]}"#).unwrap());
    let text = json.to_canonical();

    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    store
        .import(&Database::open(text.as_bytes()).unwrap(), NOW)
        .unwrap();
    assert_eq!(store.load().unwrap().encode(), text);
}

#[test]
fn an_empty_store_is_an_untouched_planner() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    let database = store.load().unwrap();
    assert_eq!(
        database,
        Database::new(tabula_core::AppSettings::untouched())
    );
    assert_eq!(store.device_id().unwrap(), A.id);
    assert_eq!(store.clock(&database).unwrap().node(), 0xA);
    // The identity of the first start stays.
    drop(store);
    let store = Store::open(dir.path(), B, NOW).unwrap();
    assert_eq!(store.device_id().unwrap(), A.id);
}

#[test]
fn changes_and_the_clock_are_stored_together() {
    let (dir, mut store, mut database) = filled("secondary");
    let mut clock = store.clock(&database).unwrap();
    assert_eq!(clock.last(), database.latest_timestamp());

    let old = database.subjects[0].clone();
    let mut new = old.clone();
    new.name = "Šermovanie".to_owned();
    database.subjects[0] = stamp(Some(&old), &new, &mut clock, NOW).unwrap();
    database.tasks[0] = delete(&database.tasks[0], &mut clock, NOW).unwrap();
    let created = task(1, "Nová úloha", &mut clock);
    database.tasks.push(created.clone());
    let mut settings = database.settings.clone();
    settings.sync_enabled = !settings.sync_enabled;
    database.settings = stamp(Some(&database.settings), &settings, &mut clock, NOW).unwrap();
    store
        .apply(
            &[
                Change::new(&database.subjects[0]),
                Change::new(&database.tasks[0]),
                Change::new(&created),
                Change::new(&database.settings),
            ],
            &clock,
        )
        .unwrap();
    drop(store);

    let store = open(dir.path());
    assert_eq!(store.load().unwrap().encode(), database.encode());
    let stored: String = sql(dir.path())
        .query_row("SELECT hlc_last FROM sync_state", [], |row| row.get(0))
        .unwrap();
    assert_eq!(stored, clock.last().to_string());
    // The deleted task left the index, the others entered it.
    assert_eq!(store.search("sermovanie", 9).unwrap().hits.len(), 1);
    assert_eq!(store.search("nova uloha", 9).unwrap().hits.len(), 1);
    let id = database.tasks[0].id.to_string();
    let hits = store.search(&database.tasks[0].title, 99).unwrap().hits;
    assert!(hits.iter().all(|hit| hit.id != id));
}

#[test]
fn a_refused_change_refuses_the_whole_batch() {
    let (dir, mut store, database) = filled("secondary");
    let before = payloads(dir.path());
    let mut clock = store.clock(&database).unwrap();
    let old = Change::new(&database.subjects[0]);
    let mut subject: Subject = database.subjects[0].clone();
    subject.name = "Nový".to_owned();
    let subject = stamp(Some(&database.subjects[0]), &subject, &mut clock, NOW).unwrap();
    store.apply(&[Change::new(&subject)], &clock).unwrap();
    let after = payloads(dir.path());
    assert_ne!(before, after);

    let good = Change::new(&task(1, "Úloha", &mut clock));
    let error = store.apply(&[good.clone(), old, good], &clock).unwrap_err();
    assert!(
        matches!(&error, StoreError::Stale { entity: RecordType::Planner(EntityType::Subject), id } if *id == subject.id.to_string())
    );
    assert_eq!(payloads(dir.path()), after);
    // The same for an import of older data.
    assert!(matches!(
        store.import(&database, NOW),
        Err(StoreError::Stale { .. })
    ));
    assert_eq!(payloads(dir.path()), after);
}

#[test]
fn an_edit_of_an_old_copy_is_refused_until_it_is_merged() {
    let (dir, mut store, database) = filled("secondary");
    let mut clock = store.clock(&database).unwrap();
    let old = &database.tasks[0];
    let (mut a, mut b) = (old.clone(), old.clone());
    a.notes = Some("Strana 12".to_owned());
    b.title = "Iný názov".to_owned();
    let a = stamp(Some(old), &a, &mut clock, NOW).unwrap();
    let b = stamp(Some(old), &b, &mut clock, NOW + 5_000).unwrap();
    store.apply(&[Change::new(&a)], &clock).unwrap();
    // `b` is newer, but knows nothing of the notes.
    let before = payloads(dir.path());
    assert!(matches!(
        store.apply(&[Change::new(&b)], &clock),
        Err(StoreError::Stale { .. })
    ));
    let mut file = database.clone();
    file.tasks[0] = b.clone();
    assert!(matches!(
        store.import(&file, NOW),
        Err(StoreError::Stale { .. })
    ));
    assert_eq!(payloads(dir.path()), before);
    let merged = merge_entities(&a, &b).unwrap();
    store.apply(&[Change::new(&merged)], &clock).unwrap();
    let stored = store.load().unwrap();
    let stored = stored.tasks.iter().find(|task| task.id == old.id).unwrap();
    assert_eq!(stored.notes.as_deref(), Some("Strana 12"));
    assert_eq!(stored.title, "Iný názov");
    // Saving the same again is not an error, and neither is removing a child or undeleting.
    store.apply(&[Change::new(&merged)], &clock).unwrap();
    let parent = database
        .tasks
        .iter()
        .find(|task| !task.subtasks.is_empty())
        .unwrap();
    let mut without = parent.clone();
    without.subtasks.clear();
    let without = stamp(Some(parent), &without, &mut clock, NOW).unwrap();
    let deleted = delete(&without, &mut clock, NOW).unwrap();
    let back = undelete(&deleted, &mut clock, NOW).unwrap();
    for state in [without, deleted, back] {
        store.apply(&[Change::new(&state)], &clock).unwrap();
    }
}

#[test]
fn an_older_file_in_place_of_the_database_is_noticed() {
    let (dir, mut store, database) = filled("elementary");
    let mut clock = store.clock(&database).unwrap();
    let copy = store.backup(Reason::Manual, NOW).unwrap();
    store
        .apply(&[Change::new(&task(1, "Neskôr", &mut clock))], &clock)
        .unwrap();
    drop(store);
    let newest = fs::read(file(dir.path())).unwrap();
    fs::copy(&copy.path, file(dir.path())).unwrap();
    for _ in 0..2 {
        assert!(matches!(
            Store::open(dir.path(), A, NOW).err(),
            Some(StoreError::OlderFile { found: 1, last: 2 })
        ));
    }
    // The right file is accepted again.
    fs::write(file(dir.path()), newest).unwrap();
    assert_eq!(
        open(dir.path()).load().unwrap().tasks.len(),
        database.tasks.len() + 1
    );
    // Or the user accepts the old one, under a new identity.
    fs::copy(&copy.path, file(dir.path())).unwrap();
    let store = restore(dir.path(), &file(dir.path()), B, NOW).unwrap();
    assert_eq!(store.load().unwrap().encode(), database.encode());
    assert_eq!(store.device_id().unwrap(), B.id);
    drop(store);
    open(dir.path());
}

#[test]
fn one_writer_per_directory() {
    let (dir, store, database) = filled("elementary");
    let backup = store.backup(Reason::Manual, NOW).unwrap();
    assert!(matches!(
        Store::open(dir.path(), A, NOW).err(),
        Some(StoreError::InUse)
    ));
    let result = restore(dir.path(), &backup.path, B, NOW);
    assert!(matches!(result.err(), Some(StoreError::InUse)));
    let reader = Reader::open(dir.path()).unwrap();
    assert_eq!(reader.load().unwrap().encode(), database.encode());
    drop(store);
    // The reader does not keep the next writer out.
    drop(open(dir.path()));
    // Windows does not let go of a file in use: the restore fails as a whole, now and at the next start.
    if cfg!(windows) {
        let result = restore(dir.path(), &backup.path, B, NOW);
        assert!(matches!(result.err(), Some(StoreError::Io(_))));
        assert_eq!(open(dir.path()).device_id().unwrap(), A.id);
    }
    drop(reader);
    drop(restore(dir.path(), &backup.path, B, NOW).unwrap());
}

/// On Unix a child holds copies of all open files between its creation and its own program.
#[test]
fn a_store_can_be_opened_again_at_once_while_processes_start() {
    let dir = tempfile::tempdir().unwrap();
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                Command::new(std::env::current_exe().unwrap())
                    .arg("--list")
                    .stdout(Stdio::null())
                    .status()
                    .unwrap();
            }
        });
        let failed = (0..200)
            .filter(|_| Store::open(dir.path(), A, NOW).is_err())
            .count();
        done.store(true, Ordering::Relaxed);
        assert_eq!(failed, 0);
    });
}

#[test]
fn a_reader_skips_and_counts_unknown_record_types() {
    let (dir, store, database) = filled("elementary");
    drop(store);
    sql(dir.path())
        .execute(
            "INSERT INTO entities (type, id, payload, is_deleted) VALUES ('hologram', '1', '{}', 0)",
            [],
        )
        .unwrap();
    let reader = Reader::open(dir.path()).unwrap();
    assert_eq!(reader.load().unwrap().encode(), database.encode());
    assert_eq!(
        reader.unknown_types().unwrap(),
        [("hologram".to_owned(), 1)]
    );
    // The writer has the same schema and must not go on without them.
    let store = open(dir.path());
    assert!(matches!(store.load(), Err(StoreError::UnknownRecordType(name)) if name == "hologram"));
}

/// The states between the steps of a replacement, made by hand.
#[test]
fn interrupted_replacements_are_finished_or_forgotten() {
    // While building: nothing has happened yet.
    let (dir, store, database) = filled("elementary");
    let backup = store.backup(Reason::Manual, NOW).unwrap();
    drop(store);
    for name in ["building.tmp", "building.tmp-wal", "building.tmp-journal"] {
        fs::write(dir.path().join(name), b"half").unwrap();
    }
    assert_eq!(open(dir.path()).load().unwrap().encode(), database.encode());
    // Complete, with the old database still there, gone, or gone without its WAL.
    for (keep, wal) in [(true, false), (false, false), (false, true)] {
        fs::copy(&backup.path, dir.path().join("ready.db")).unwrap();
        if !keep {
            fs::remove_file(file(dir.path())).unwrap();
        }
        if wal {
            fs::write(dir.path().join("tabula.db-wal"), b"of the old one").unwrap();
        }
        assert_eq!(open(dir.path()).load().unwrap().encode(), database.encode());
        assert!(!dir.path().join("ready.db").exists());
    }
    // A left-over journal is set aside, not deleted, and an empty first start is simply made again.
    let set_aside = |dir: &Path| fs::read_dir(dir.join("set-aside")).unwrap().count();
    let before = set_aside(dir.path());
    fs::write(dir.path().join("tabula.db-journal"), b"stray").unwrap();
    assert_eq!(open(dir.path()).load().unwrap().encode(), database.encode());
    assert_eq!(set_aside(dir.path()), before + 1);

    let dir = tempfile::tempdir().unwrap();
    for name in ["tabula.db", "tabula.db-wal", "tabula.db-journal"] {
        fs::write(dir.path().join(name), b"").unwrap();
    }
    assert!(open(dir.path()).load().unwrap().tasks.is_empty());
}

/// Not a test: opens or restores once, for `killing_a_first_start_or_a_restore` to kill.
#[test]
#[ignore = "helper process"]
fn one_start() {
    let Ok(dir) = std::env::var("TABULA_STORE_KILL_DIR") else {
        return;
    };
    let dir = Path::new(&dir);
    writeln!(std::io::stderr(), "begin").unwrap();
    let store = match std::env::var("TABULA_STORE_KILL_BACKUP") {
        Ok(backup) => restore(dir, Path::new(&backup), B, NOW),
        Err(_) => Store::open(dir, A, NOW),
    };
    store.unwrap();
    writeln!(std::io::stderr(), "done").unwrap();
}

/// Kills `one_start` after `delay`; without one, returns how long it takes. True = it was not finished.
fn run_start(dir: &Path, backup: Option<&Path>, delay: Option<Duration>) -> (bool, Duration) {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["one_start", "--exact", "--ignored", "--nocapture"])
        .env("TABULA_STORE_KILL_DIR", dir)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if let Some(backup) = backup {
        command.env("TABULA_STORE_KILL_BACKUP", backup);
    }
    let mut child = command.spawn().unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    while lines.next().unwrap().unwrap() != "begin" {}
    let start = Instant::now();
    if let Some(delay) = delay {
        while start.elapsed() < delay {
            std::hint::spin_loop();
        }
        child.kill().unwrap();
    }
    let done = lines.map_while(Result::ok).any(|line| line == "done");
    let time = start.elapsed();
    child.wait().unwrap();
    (!done, time)
}

/// `TABULA_STORE_KILLS=200 cargo test -p tabula-store --test store killing_a_first -- --nocapture`
#[test]
fn killing_a_first_start_or_a_restore() {
    let kills: u32 = std::env::var("TABULA_STORE_KILLS").map_or(12, |text| text.parse().unwrap());

    let whole = run_start(tempfile::tempdir().unwrap().path(), None, None).1;
    let mut killed = 0;
    let mut failures = Vec::new();
    for number in 0..kills {
        let dir = tempfile::tempdir().unwrap();
        killed += u32::from(run_start(dir.path(), None, Some(whole * number / kills)).0);
        match Store::open(dir.path(), A, NOW).and_then(|store| store.load()) {
            Ok(database) => assert!(database.tasks.is_empty()),
            Err(error) => failures.push(format!("first start {number}: {error:?}")),
        }
    }
    println!("first start: {killed} of {kills} killed before the end of {whole:?}");

    let (dir, mut store, database) = filled("secondary");
    let backup = store.backup(Reason::Manual, NOW).unwrap().path;
    let whole = {
        let dir = tempfile::tempdir().unwrap();
        drop(open(dir.path()));
        run_start(dir.path(), Some(&backup), None).1
    };
    let (mut killed_restores, mut restored) = (0, 0);
    for number in 0..kills {
        // A task that the backup does not have shows which database is there.
        let current = store.load().unwrap();
        let mut clock = store.clock(&current).unwrap();
        store
            .apply(&[Change::new(&task(1, "Po zálohe", &mut clock))], &clock)
            .unwrap_or_else(|error| assert!(matches!(error, StoreError::Stale { .. })));
        let old = store.load().unwrap().encode();
        drop(store);
        // Twice the time of an undisturbed one, so that some land in and after the replacement on a busy machine.
        let delay = Some(whole * 2 * number / kills);
        killed_restores += u32::from(run_start(dir.path(), Some(&backup), delay).0);
        store = match Store::open(dir.path(), A, NOW) {
            Ok(store) => store,
            Err(error) => {
                failures.push(format!("restore {number}: {error:?}"));
                restore(dir.path(), &backup, A, NOW).unwrap()
            }
        };
        let now = store.load().unwrap().encode();
        assert!(
            now == old || now == database.encode(),
            "restore {number}: a mixture"
        );
        restored += u32::from(now != old);
        let _ = fs::remove_dir_all(dir.path().join("set-aside"));
    }
    println!(
        "restore: {killed_restores} of {kills} killed before the end of {whole:?}, {restored} took effect"
    );
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(killed > 0 && killed_restores > 0);
}

#[test]
fn an_error_of_the_storage_layer_rolls_the_batch_back() {
    let (dir, mut store, database) = filled("secondary");
    let before = payloads(dir.path());
    let mut clock = store.clock(&database).unwrap();
    let changes: Vec<_> = (1..=20)
        .map(|number| Change::new(&task(number, "Úloha", &mut clock)))
        .collect();
    let last = Uuid::from_bytes(20u128.to_be_bytes());
    sql(dir.path())
        .execute_batch(&format!(
            "CREATE TRIGGER fail BEFORE INSERT ON entities WHEN new.id = '{last}'
             BEGIN SELECT RAISE(ABORT, 'simulated'); END"
        ))
        .unwrap();
    assert!(matches!(
        store.apply(&changes, &clock),
        Err(StoreError::Sqlite(_))
    ));
    assert_eq!(payloads(dir.path()), before);
    sql(dir.path()).execute_batch("DROP TRIGGER fail").unwrap();
    // The caller can try again with the same changes.
    store.apply(&changes, &clock).unwrap();
    assert_eq!(payloads(dir.path()).len(), before.len() + 20);
}

const BATCH: u32 = 40;

/// Not a test: the process that `killing_the_writer_never_splits_a_batch` kills.
#[test]
#[ignore = "helper process"]
fn endless_writer() {
    let Ok(dir) = std::env::var("TABULA_STORE_KILL_DIR") else {
        return;
    };
    let mut store = open(Path::new(&dir));
    let database = store.load().unwrap();
    let mut clock = store.clock(&database).unwrap();
    let mut tasks = database.tasks;
    let first = tasks.first().map_or(0, |task| task.title.parse().unwrap());
    for round in first + 1..=u32::MAX {
        let title = round.to_string();
        tasks = (0..BATCH)
            .map(|number| match tasks.get(number as usize) {
                None => task(number, &title, &mut clock),
                Some(old) => {
                    let mut new = old.clone();
                    new.title = title.clone();
                    // Large enough for one batch to span many pages.
                    new.notes = Some(title.repeat(2_000));
                    stamp(Some(old), &new, &mut clock, NOW).unwrap()
                }
            })
            .collect();
        let changes: Vec<_> = tasks.iter().map(Change::new).collect();
        store.apply(&changes, &clock).unwrap();
        // Past the capture of the test harness; a closed pipe means the parent is gone.
        writeln!(std::io::stderr(), "saved {round}").unwrap();
    }
}

#[test]
fn killing_the_writer_never_splits_a_batch() {
    let dir = tempfile::tempdir().unwrap();
    let mut before = 0;
    for run in 0..8u64 {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["endless_writer", "--exact", "--ignored", "--nocapture"])
            .env("TABULA_STORE_KILL_DIR", dir.path())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
        let mut acknowledged = 0;
        let mut read = |line: String| {
            if let Some(round) = line.strip_prefix("saved ") {
                acknowledged = round.parse::<u64>().unwrap();
            }
        };
        for _ in 0..4 {
            read(lines.next().expect("the writer stopped by itself").unwrap());
        }
        // Different moments of the next batch.
        std::thread::sleep(Duration::from_micros(run * 1_700));
        child.kill().unwrap();
        child.wait().unwrap();
        lines.map_while(Result::ok).for_each(&mut read);
        assert!(acknowledged > before);

        let tasks = open(dir.path()).load().unwrap().tasks;
        assert_eq!(tasks.len(), BATCH as usize);
        let stored: u64 = tasks[0].title.parse().unwrap();
        assert!(tasks.iter().all(|task| task.title == tasks[0].title));
        assert!(stored == acknowledged || stored == acknowledged + 1);
        before = stored;
    }
}

#[test]
fn readers_see_whole_batches_while_a_writer_commits() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    let mut clock = store.clock(&store.load().unwrap()).unwrap();
    let mut tasks: Vec<_> = (0..BATCH).map(|n| task(n, "0", &mut clock)).collect();
    let changes = |tasks: &[TaskItem]| tasks.iter().map(Change::new).collect::<Vec<_>>();
    store.apply(&changes(&tasks), &clock).unwrap();
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let readers: Vec<_> = (0..3)
            .map(|_| {
                let reader = store.reader().unwrap();
                let done = &done;
                scope.spawn(move || {
                    let (mut last, mut reads) = (0, 0);
                    while !done.load(Ordering::Relaxed) {
                        let tasks = reader.load().unwrap().tasks;
                        assert!(tasks.iter().all(|task| task.title == tasks[0].title));
                        let round: u32 = tasks[0].title.parse().unwrap();
                        assert!(round >= last);
                        reader.search("0", 5).unwrap();
                        (last, reads) = (round, reads + 1);
                    }
                    reads
                })
            })
            .collect();
        for round in 1..=60 {
            for task in &mut tasks {
                let mut new = task.clone();
                new.title = round.to_string();
                *task = stamp(Some(task), &new, &mut clock, NOW).unwrap();
            }
            store.apply(&changes(&tasks), &clock).unwrap();
        }
        done.store(true, Ordering::Relaxed);
        for reader in readers {
            assert!(reader.join().unwrap() > 1);
        }
    });
    assert_eq!(store.search("60", 99).unwrap().hits.len(), BATCH as usize);
}

#[test]
fn import_into_a_filled_store_needs_a_merge_and_takes_a_backup() {
    let (dir, mut store, database) = filled("secondary");
    assert!(backups(dir.path()).unwrap().is_empty());
    let mut clock = HybridLogicalClock::new(0xC, database.latest_timestamp());
    let mut other = database.clone();
    let mut exam = other.exams[0].clone();
    exam.topics.push("Kvadratické rovnice".to_owned());
    other.exams[0] = stamp(Some(&other.exams[0]), &exam, &mut clock, NOW).unwrap();
    let merged = merge_databases(&store.load().unwrap(), &other).unwrap();
    store.import(&merged, NOW).unwrap();
    assert_eq!(store.load().unwrap().encode(), merged.encode());
    let hits = store.search("kvadraticke rov", 9).unwrap().hits;
    let id = exam.id.to_string();
    assert!(hits.iter().any(|hit| hit.kind == "exam" && hit.id == id));
    let kept = backups(dir.path()).unwrap();
    assert_eq!((kept.len(), kept[0].reason), (1, Reason::Import));

    // Refused documents
    let before = payloads(dir.path());
    let mut twice = database.clone();
    twice.tasks.push(twice.tasks[0].clone());
    assert!(matches!(
        store.import(&twice, NOW),
        Err(StoreError::Duplicate { .. })
    ));
    let mut newer = database;
    newer.schema_version = 2;
    assert!(matches!(
        store.import(&newer, NOW),
        Err(StoreError::UnsupportedDocument(2))
    ));
    assert_eq!(payloads(dir.path()), before);
}

#[test]
fn unsent_follows_the_acknowledged_hash() {
    use sha2::{Digest, Sha256};
    let (dir, mut store, database) = filled("secondary");
    let all = payloads(dir.path());
    assert_eq!(store.unsent().unwrap().len(), all.len());
    let conn = sql(dir.path());
    for (kind, id, payload) in &all {
        conn.execute(
            "UPDATE entities SET acked_sha256 = ?3, row_version = 5 WHERE type = ?1 AND id = ?2",
            rusqlite::params![kind, id, &Sha256::digest(payload)[..]],
        )
        .unwrap();
    }
    assert_eq!(store.unsent().unwrap(), []);
    let mut clock = store.clock(&database).unwrap();
    let changed = delete(&database.tasks[0], &mut clock, NOW).unwrap();
    store.apply(&[Change::new(&changed)], &clock).unwrap();
    let id = changed.id.to_string();
    assert_eq!(store.unsent().unwrap(), [("task".to_owned(), id.clone())]);
    let version: i64 = conn
        .query_row(
            "SELECT row_version FROM entities WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(version, 5);
}

/// Overwrites the middle of the database file, as a failing disk would.
fn damage(dir: &Path) -> Vec<u8> {
    let mut handle = fs::File::options()
        .read(true)
        .write(true)
        .open(file(dir))
        .unwrap();
    let length = handle.metadata().unwrap().len();
    handle.seek(SeekFrom::Start(4_096)).unwrap();
    handle.write_all(&vec![0x5A; length as usize / 2]).unwrap();
    handle.rewind().unwrap();
    let mut bytes = Vec::new();
    handle.read_to_end(&mut bytes).unwrap();
    bytes
}

#[test]
fn a_damaged_database_is_refused_and_the_newest_good_backup_put_back() {
    let (dir, store, database) = filled("university");
    let good = store.backup(Reason::Manual, NOW).unwrap();
    let bad = store.backup(Reason::Manual, NOW + 1).unwrap();
    fs::write(
        &bad.path,
        b"not a database at all, but long enough to be looked at",
    )
    .unwrap();
    drop(store);
    let damaged = damage(dir.path());

    let error = Store::open(dir.path(), A, NOW).err().unwrap();
    assert!(
        matches!(error, StoreError::Damaged(ref problems) if !problems.is_empty()),
        "{error:?}"
    );
    // Looking did not change the damaged file.
    assert_eq!(fs::read(file(dir.path())).unwrap(), damaged);

    assert_eq!(
        newest_good_backup(dir.path(), NOW + 1).unwrap(),
        Some(good.clone())
    );
    let result = restore(dir.path(), &bad.path, B, NOW);
    assert!(matches!(result.err(), Some(StoreError::Damaged(_))));
    assert_eq!(fs::read(file(dir.path())).unwrap(), damaged);

    let store = restore(dir.path(), &good.path, B, NOW).unwrap();
    assert_eq!(store.load().unwrap().encode(), database.encode());
    assert_eq!(store.device_id().unwrap(), B.id);
    assert_eq!(store.clock(&database).unwrap().node(), 0xB);
    let aside = dir
        .path()
        .join("set-aside")
        .join(NOW.to_string())
        .join("tabula.db");
    assert_eq!(fs::read(aside).unwrap(), damaged);
    assert!(good.path.exists());
    assert!(!dir.path().join("restoring.tmp").exists());
}

/// The names in a folder, for the message of a failed check.
fn names(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn other_kinds_of_damage() {
    // Not a database
    let (dir, store, _) = filled("elementary");
    drop(store);
    fs::write(file(dir.path()), vec![7; 9_000]).unwrap();
    assert!(matches!(
        Store::open(dir.path(), A, NOW).err(),
        Some(StoreError::Damaged(_))
    ));

    // Gone, or cut to nothing: never replaced by a new empty planner
    let (dir, store, database) = filled("elementary");
    let backup = store.backup(Reason::Manual, NOW).unwrap();
    drop(store);
    fs::remove_file(file(dir.path())).unwrap();
    // The message names what came back and what lies in the folder: this failed on macOS only.
    let gone = Store::open(dir.path(), A, NOW).err();
    assert!(
        matches!(gone, Some(StoreError::Missing)),
        "{gone:?}, folder: {:?}",
        names(dir.path())
    );
    assert!(!file(dir.path()).exists());
    fs::write(file(dir.path()), b"").unwrap();
    let empty = Store::open(dir.path(), A, NOW).err();
    assert!(
        matches!(empty, Some(StoreError::Missing)),
        "{empty:?}, folder: {:?}",
        names(dir.path())
    );
    let store = restore(dir.path(), &backup.path, B, NOW).unwrap();
    assert_eq!(store.load().unwrap().encode(), database.encode());
}

#[test]
fn a_damaged_search_index_is_repaired_and_reported_as_that() {
    let (dir, store, database) = filled("secondary");
    let hits = store.search("matematika", 50).unwrap().hits;
    assert!(!hits.is_empty());
    drop(store);
    sql(dir.path())
        .execute("DELETE FROM search_fts_data WHERE id > 10", [])
        .unwrap();
    // The quick start check looks at the records only; the backup looks at everything and still succeeds.
    let store = open(dir.path());
    assert!(!store.index_was_repaired());
    let backup = store.backup(Reason::Manual, NOW).unwrap();
    drop(store);
    let mut store = open(dir.path());
    assert!(store.index_was_repaired());
    assert!(!store.search("matematika", 50).unwrap().is_complete);
    catch_up(&mut store);
    assert!(store.search_is_complete().unwrap());
    assert_eq!(store.search("matematika", 50).unwrap().hits, hits);
    assert_eq!(store.load().unwrap().encode(), database.encode());
    assert_eq!(store.device_id().unwrap(), A.id);
    drop(store);
    assert!(!open(dir.path()).index_was_repaired());
    let store = restore(dir.path(), &backup.path, B, NOW).unwrap();
    assert_eq!(store.load().unwrap().encode(), database.encode());
}

/// Any page: either the records are damaged and nothing opens, or everything is there.
#[test]
fn one_damaged_page_never_gives_wrong_records() {
    let (dir, store, database) = filled("secondary");
    drop(store);
    let sound = fs::read(file(dir.path())).unwrap();
    let (mut refused, mut repaired) = (0, 0);
    for page in 0..sound.len() / 4_096 {
        let mut bytes = sound.clone();
        bytes[page * 4_096..][..4_096].fill(0x5A);
        let dir = tempfile::tempdir().unwrap();
        fs::write(file(dir.path()), bytes).unwrap();
        // "1" asks for the full check, as after a crash.
        fs::write(dir.path().join("tabula.lock"), "0 1").unwrap();
        match Store::open(dir.path(), A, NOW) {
            Err(StoreError::Damaged(_)) => refused += 1,
            Err(error) => panic!("page {page}: {error:?}"),
            Ok(mut store) => {
                assert_eq!(store.load().unwrap().encode(), database.encode());
                // A page that is not in use may hold anything.
                let is_unused = store.reader().unwrap().check().is_ok();
                assert!(store.index_was_repaired() || is_unused, "page {page}");
                catch_up(&mut store);
                assert!(store.search_is_complete().unwrap());
                store.backup(Reason::Manual, NOW).unwrap();
                repaired += u32::from(store.index_was_repaired());
            }
        }
    }
    println!("{refused} refused, {repaired} repaired");
    assert!(refused > 0 && repaired > 0);
}

#[test]
fn rebuilding_the_index_changes_no_stored_byte() {
    let (dir, mut store, _) = filled("secondary");
    let before = payloads(dir.path());
    let queries = ["matematika", "a", "test", "uloha", "pr", "slov"];
    let answers = |store: &Store| {
        queries.map(|query| {
            let mut ids: Vec<_> = store
                .search(query, 99)
                .unwrap()
                .hits
                .into_iter()
                .map(|hit| hit.id)
                .collect();
            ids.sort();
            ids
        })
    };
    let found = answers(&store);
    assert!(found.iter().any(|ids| !ids.is_empty()));
    store.rebuild_search().unwrap();
    catch_up(&mut store);
    assert_eq!(answers(&store), found);
    assert_eq!(payloads(dir.path()), before);

    // An index that is missing or behind is noticed at the next start.
    drop(store);
    sql(dir.path())
        .execute_batch(
            "DROP TABLE search_fts; DROP TABLE search_docs; UPDATE search_state SET version = 0;",
        )
        .unwrap();
    let mut store = open(dir.path());
    catch_up(&mut store);
    assert_eq!(answers(&store), found);
    assert_eq!(payloads(dir.path()), before);
}

fn many_tasks(count: u32) -> (TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    let mut clock = store.clock(&store.load().unwrap()).unwrap();
    let changes: Vec<_> = (0..count)
        .map(|n| Change::new(&task(n, &format!("Úloha číslo{n}"), &mut clock)))
        .collect();
    store.apply(&changes, &clock).unwrap();
    (dir, store)
}

/// What the index holds, without row IDs, after its own check against its content.
fn index_content(dir: &Path) -> Vec<(String, String)> {
    let conn = sql(dir);
    conn.execute(
        "INSERT INTO search_fts (search_fts) VALUES ('integrity-check')",
        [],
    )
    .unwrap();
    let query = "SELECT d.id, f.title || '|' || f.body || '|' || d.title || '|' || d.body
                 FROM search_docs d LEFT JOIN search_fts f ON f.rowid = d.rowid ORDER BY 1";
    let mut statement = conn.prepare(query).unwrap();
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn saves_and_searches_go_on_while_the_index_is_built() {
    // Of a large batch only a portion is indexed with the save.
    let (dir, mut store) = many_tasks(1_500);
    let results = store.search("uloha", 9_999).unwrap();
    assert!(!results.is_complete && !results.hits.is_empty() && results.hits.len() < 1_500);
    assert!(catch_up(&mut store) > 2);
    store.rebuild_search().unwrap();
    assert!(store.search("uloha", 9).unwrap().hits.is_empty());

    let mut clock = store.clock(&store.load().unwrap()).unwrap();
    let mut number = 0;
    while !store.catch_up_search().unwrap() {
        // One new, one changed and one deleted record between portions; some of them still wait, some do not.
        let tasks = store.load().unwrap().tasks;
        let mut changed = tasks[number * 2].clone();
        changed.title = format!("Zmena{number}");
        let changed = stamp(Some(&tasks[number * 2]), &changed, &mut clock, NOW).unwrap();
        let deleted = delete(&tasks[1_400 - number], &mut clock, NOW).unwrap();
        let new = task(
            5_000 + number as u32,
            &format!("Prírastok{number}"),
            &mut clock,
        );
        let changes = [
            Change::new(&changed),
            Change::new(&deleted),
            Change::new(&new),
        ];
        store.apply(&changes, &clock).unwrap();
        for word in ["zmena", "prirastok"] {
            assert_eq!(
                store
                    .search(&format!("{word}{number}"), 9)
                    .unwrap()
                    .hits
                    .len(),
                1
            );
        }
        number += 1;
    }
    assert!(number > 2);
    assert!(store.search("uloha", 9).unwrap().is_complete);
    let portions = index_content(dir.path());
    assert_eq!(portions.len(), 1_500);
    store.rebuild_search().unwrap();
    catch_up(&mut store);
    assert_eq!(index_content(dir.path()), portions);
}

/// Not a test: rebuilds the index, for `a_killed_rebuild_goes_on_where_it_stopped` to kill.
#[test]
#[ignore = "helper process"]
fn endless_rebuild() {
    let Ok(dir) = std::env::var("TABULA_STORE_KILL_DIR") else {
        return;
    };
    let mut store = open(Path::new(&dir));
    loop {
        store.rebuild_search().unwrap();
        while !store.catch_up_search().unwrap() {
            writeln!(std::io::stderr(), "portion").unwrap();
        }
    }
}

#[test]
fn a_killed_rebuild_goes_on_where_it_stopped() {
    let (dir, mut store) = many_tasks(1_500);
    let whole = catch_up(&mut store) + 1;
    let expected = index_content(dir.path());
    drop(store);
    let mut resumed = 0;
    for run in 0..8 {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["endless_rebuild", "--exact", "--ignored", "--nocapture"])
            .env("TABULA_STORE_KILL_DIR", dir.path())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
        for _ in 0..3 {
            while lines.next().unwrap().unwrap() != "portion" {}
        }
        std::thread::sleep(Duration::from_millis(run * 3));
        child.kill().unwrap();
        child.wait().unwrap();

        let mut store = open(dir.path());
        assert!(store.check_is_due());
        if !store.search_is_complete().unwrap() {
            resumed += u32::from(catch_up(&mut store) < whole);
        }
        assert_eq!(index_content(dir.path()), expected);
        store.reader().unwrap().check().unwrap();
        drop(store);
        assert!(!open(dir.path()).check_is_due());
    }
    assert!(resumed > 0);
}

#[test]
fn a_check_beside_the_writer_tells_index_from_records() {
    let (dir, store, _) = filled("secondary");
    sql(dir.path())
        .execute("DELETE FROM search_fts_data WHERE id > 10", [])
        .unwrap();
    let result = Reader::open(dir.path()).unwrap().check();
    assert!(matches!(result, Err(StoreError::SearchIndex(_))));
    store.repair_at_next_start().unwrap();
    drop(store);
    assert!(open(dir.path()).index_was_repaired());
}

#[test]
fn a_backup_from_the_future_is_not_the_newest_good_one() {
    let (dir, store, _) = filled("elementary");
    let good = store.backup(Reason::Manual, NOW).unwrap();
    let future = store.backup(Reason::Daily, NOW + 3_650 * DAY).unwrap();
    assert_eq!(
        newest_good_backup(dir.path(), NOW + DAY).unwrap(),
        Some(good)
    );
    assert_eq!(backups(dir.path()).unwrap()[0], future);
}

#[test]
fn the_lock_file_cannot_be_taken_away() {
    let (dir, mut store, database) = filled("elementary");
    let removed = fs::remove_file(dir.path().join("tabula.lock"));
    if cfg!(windows) {
        removed.unwrap_err();
        assert!(matches!(
            Store::open(dir.path(), A, NOW).err(),
            Some(StoreError::InUse)
        ));
    } else {
        // It can, but the store then stops writing.
        removed.unwrap();
        let clock = store.clock(&database).unwrap();
        assert!(matches!(store.apply(&[], &clock), Err(StoreError::InUse)));
    }
}

#[test]
fn a_failing_index_does_not_fail_the_save() {
    let (dir, mut store, database) = filled("secondary");
    let mut clock = store.clock(&database).unwrap();
    sql(dir.path())
        .execute_batch("DROP TABLE search_docs")
        .unwrap();
    let new = task(1, "Ťava", &mut clock);
    store.apply(&[Change::new(&new)], &clock).unwrap();
    assert!(!store.search_is_complete().unwrap());
    assert!(matches!(
        store.search("tava", 9),
        Err(StoreError::SearchIndex(_))
    ));
    let next = task(2, "Žirafa", &mut clock);
    store.apply(&[Change::new(&next)], &clock).unwrap();
    assert!(matches!(
        store.catch_up_search(),
        Err(StoreError::SearchIndex(_))
    ));
    // The next start repairs it, including what the failed saves left out.
    drop(store);
    let mut store = open(dir.path());
    catch_up(&mut store);
    assert_eq!(store.search("tava", 9).unwrap().hits.len(), 1);
    assert_eq!(store.search("zirafa", 9).unwrap().hits.len(), 1);
}

#[test]
fn one_backup_a_day_with_retention() {
    let (dir, store, database) = filled("elementary");
    let retention = Retention {
        days: 2,
        weeks: 0,
        months: 0,
        always: 1,
        ..Retention::default()
    };
    for day in 0..4 {
        let now = NOW + day * DAY;
        assert!(store.daily_backup(&retention, now).unwrap().is_some());
        assert!(store.daily_backup(&retention, now + 1).unwrap().is_none());
    }
    let kept = backups(dir.path()).unwrap();
    let days: Vec<_> = kept
        .iter()
        .map(|backup| (backup.created_at_ms - NOW) / DAY)
        .collect();
    assert_eq!(days, [3, 2]);
    assert_eq!(fs::read_dir(dir.path().join("backups")).unwrap().count(), 2);
    for backup in kept {
        let store = restore(dir.path().join("other").as_path(), &backup.path, B, NOW);
        // `restore` also fills a directory that does not exist yet.
        assert_eq!(store.unwrap().load().unwrap().encode(), database.encode());
    }
}

#[test]
fn a_reader_does_not_create_a_database() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Reader::open(dir.path()).is_err());
    assert!(!file(dir.path()).exists());
}

/// Through the store and its backup file, and back out of both.
#[test]
fn credits_of_a_subject_are_stored_and_backed_up() {
    let (bytes, database) = golden("university");
    let credits = |database: &Database| {
        let subjects = database.subjects.iter();
        subjects
            .filter(|item| item.credits().is_some())
            .map(|item| (item.id, item.credits_hundredths, item.credits_earned))
            .collect::<Vec<_>>()
    };
    assert_eq!(credits(&database).len(), 5);
    let (_dir, store, _) = filled("university");
    let loaded = store.load().unwrap();
    assert_eq!(credits(&loaded), credits(&database));
    let backup = tabula_core::backup::Backup::new(&loaded, tabula_core::Millis::new(NOW).unwrap());
    let backup = tabula_core::backup::Backup::read(&backup.unwrap().to_bytes()).unwrap();
    assert_eq!(backup.database().unwrap().encode().as_bytes(), bytes);
}
