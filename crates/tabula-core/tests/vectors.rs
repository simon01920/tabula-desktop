// SPDX-License-Identifier: MIT OR Apache-2.0
//! Clock, stamper, merge and clean-up against vectors computed by the mobile Swift core
//! (`tests/fixtures/merge-vectors`). The number of cases is fixed here: a missing or shorter file fails.

use std::fs;
use std::path::PathBuf;

use tabula_core::sync::{
    HybridLogicalClock, clean_up_after_merge, merge_databases, merge_entities,
    obsolete_study_sessions, orphaned_absences, orphaned_grades, stamp,
};
use tabula_core::*;

fn file(name: &str) -> Vec<u8> {
    let folder =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/merge-vectors");
    fs::read(folder.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn cases(name: &str, format: &str, count: usize) -> Vec<Json> {
    let json = Json::parse(&file(name)).unwrap();
    assert_eq!(text(&json, "format"), format);
    let cases = items(&json, "cases").to_vec();
    assert_eq!(cases.len(), count, "{name}");
    cases
}

fn member<'a>(json: &'a Json, key: &str) -> &'a Json {
    json.get(key)
        .unwrap_or_else(|| panic!("no {key} in {}", json.to_canonical()))
}

fn text<'a>(json: &'a Json, key: &str) -> &'a str {
    member(json, key).as_str().unwrap()
}

fn items<'a>(json: &'a Json, key: &str) -> &'a [Json] {
    let Json::Array(items) = member(json, key) else {
        panic!("{key} is not an array")
    };
    items
}

fn int(json: &Json, key: &str) -> i64 {
    i64::from_json(member(json, key)).unwrap()
}

fn hlc(json: &Json, key: &str) -> Hlc {
    text(json, key).parse().unwrap()
}

fn node(json: &Json) -> u64 {
    u64::from_str_radix(text(json, "node"), 16).unwrap()
}

/// Fails with every mismatch, not only the first.
fn report(mismatches: &[String]) {
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

fn compare(mismatches: &mut Vec<String>, name: &str, found: &str, expected: &str) {
    if found != expected {
        mismatches.push(format!("{name}\n  found    {found}\n  expected {expected}"));
    }
}

/// Calls the generic function `$function` for the record type named `$name`.
macro_rules! for_type {
    ($name:expr, $function:ident($($argument:expr),*)) => {
        match EntityType::from_name($name).unwrap() {
            EntityType::Timetable => $function::<Timetable>($($argument),*),
            EntityType::Subject => $function::<Subject>($($argument),*),
            EntityType::BellSchedule => $function::<BellSchedule>($($argument),*),
            EntityType::Lesson => $function::<Lesson>($($argument),*),
            EntityType::Term => $function::<Term>($($argument),*),
            EntityType::CalendarBreak => $function::<CalendarBreak>($($argument),*),
            EntityType::ScheduleOverride => $function::<ScheduleOverride>($($argument),*),
            EntityType::Task => $function::<TaskItem>($($argument),*),
            EntityType::Exam => $function::<Exam>($($argument),*),
            EntityType::ReminderRule => $function::<ReminderRule>($($argument),*),
            EntityType::Settings => $function::<AppSettings>($($argument),*),
            EntityType::Absence => $function::<Absence>($($argument),*),
            EntityType::Grade => $function::<Grade>($($argument),*),
        }
    };
}

#[test]
fn clock() {
    let mut mismatches = Vec::new();
    let mut kinds = std::collections::BTreeMap::new();
    for case in cases("clock.json", "hlc-clock/1", 84) {
        let kind = text(&case, "kind");
        *kinds.entry(kind.to_owned()).or_insert(0) += 1;
        match kind {
            "format" => {
                let input = member(&case, "input");
                let (millis, counter) = (int(input, "physicalMillis"), int(input, "logical"));
                let time = Hlc::new(
                    millis.try_into().unwrap(),
                    counter.try_into().unwrap(),
                    node(input),
                )
                .unwrap();
                compare(
                    &mut mismatches,
                    kind,
                    &time.to_string(),
                    text(&case, "expected"),
                );
            }
            "parse" => {
                let input = text(&case, "input");
                let found = input
                    .parse::<Hlc>()
                    .ok()
                    .map(|time| (time.millis() as i64, i64::from(time.counter()), time.node()));
                let expected = match member(&case, "expected") {
                    Json::Null => None,
                    parts => Some((
                        int(parts, "physicalMillis"),
                        int(parts, "logical"),
                        node(parts),
                    )),
                };
                compare(
                    &mut mismatches,
                    input,
                    &format!("{found:?}"),
                    &format!("{expected:?}"),
                );
            }
            "order" => {
                let mut times: Vec<Hlc> = items(&case, "input")
                    .iter()
                    .map(|time| Hlc::from_json(time).unwrap())
                    .collect();
                times.sort();
                compare(
                    &mut mismatches,
                    kind,
                    &times.to_json().to_canonical(),
                    &member(&case, "expected").to_canonical(),
                );
            }
            "sequence" => {
                let start = case.get("clock").unwrap_or(&case);
                let mut clock = HybridLogicalClock::new(node(start), hlc(start, "last"));
                for (index, event) in items(&case, "events").iter().enumerate() {
                    let now = int(event, "nowMs");
                    let found = match text(event, "op") {
                        "tick" => clock.tick(now),
                        "receive" => clock.receive(hlc(event, "remote"), now),
                        other => panic!("unknown op {other}"),
                    };
                    compare(
                        &mut mismatches,
                        &format!("event {index}"),
                        &found.to_string(),
                        text(event, "expected"),
                    );
                }
            }
            other => panic!("unknown kind {other}"),
        }
    }
    assert_eq!(kinds.len(), 4, "{kinds:?}");
    report(&mismatches);
}

#[test]
fn stamper() {
    fn run<E: Entity>(case: &Json, clock: &mut HybridLogicalClock) -> String {
        let before: Option<E> = Option::from_json(member(case, "before")).unwrap();
        let after = E::from_json(member(case, "after")).unwrap();
        stamp(before.as_ref(), &after, clock, int(case, "nowMs"))
            .unwrap()
            .encode()
    }
    let mut mismatches = Vec::new();
    for case in cases("stamper.json", "mutation-stamper/1", 24) {
        let name = text(&case, "name");
        let start = member(&case, "clock");
        let mut clock = HybridLogicalClock::new(node(start), hlc(start, "last"));
        let found = for_type!(text(&case, "type"), run(&case, &mut clock));
        compare(
            &mut mismatches,
            name,
            &found,
            &member(&case, "expected").to_canonical(),
        );
        compare(
            &mut mismatches,
            name,
            &clock.last().to_string(),
            text(&case, "expectedClockLast"),
        );
    }
    report(&mismatches);
}

fn check_record_merges(file: &str, count: usize, refused: usize) {
    fn run<E: Entity>(a: &Json, b: &Json) -> Result<String, String> {
        let [a, b] = [a, b].map(|json| E::from_json(json).map_err(|error| error.to_string()));
        merge_entities(&a?, &b?)
            .map(|merged| merged.encode())
            .map_err(|error| error.to_string())
    }
    let mut mismatches = Vec::new();
    let mut errors = 0;
    for case in cases(file, "record-merge/1", count) {
        let (name, entity) = (text(&case, "name"), text(&case, "type"));
        let [local, remote] = ["local", "remote"].map(|key| member(&case, key));
        if case.get("expectedError").is_some() {
            assert_eq!(member(&case, "expectedError"), &Json::Bool(true));
            errors += 1;
            for (a, b) in [(local, remote), (remote, local)] {
                if let Ok(merged) = for_type!(entity, run(a, b)) {
                    mismatches.push(format!("{name}: accepted as {merged}"));
                }
            }
            continue;
        }
        let expected = member(&case, "expected");
        for (a, b) in [
            (local, remote),
            (remote, local),
            (expected, local),
            (remote, expected),
        ] {
            let found = for_type!(entity, run(a, b)).unwrap_or_else(|error| error);
            compare(&mut mismatches, name, &found, &expected.to_canonical());
        }
    }
    assert_eq!(errors, refused, "{file}: cases that must be refused");
    report(&mismatches);
}

#[test]
fn record_merge_rules() {
    check_record_merges("record-merge.json", 65, 1);
}

#[test]
fn record_merge_random() {
    check_record_merges("record-merge-random.json", 300, 0);
}

#[test]
fn duplicates() {
    let mut mismatches = Vec::new();
    for case in cases("duplicates.json", "merge-duplicates/1", 9) {
        let name = text(&case, "name");
        assert_eq!(text(&case, "type"), "task");
        let [local, remote] = ["local", "remote"].map(|key| {
            let mut database = Database::new(AppSettings::untouched());
            database.tasks = Vec::from_json(member(&case, key)).unwrap();
            database
        });
        for (a, b) in [(&local, &remote), (&remote, &local)] {
            let found = merge_databases(a, b)
                .unwrap()
                .tasks
                .to_json()
                .to_canonical();
            compare(
                &mut mismatches,
                name,
                &found,
                &member(&case, "expected").to_canonical(),
            );
        }
    }
    report(&mismatches);
}

#[test]
fn derived_ids() {
    let mut mismatches = Vec::new();
    let mut schemes = std::collections::BTreeSet::new();
    for case in cases("derived-ids.json", "derived-ids/1", 32) {
        let (name, scheme) = (text(&case, "name"), text(&case, "scheme"));
        schemes.insert(scheme.to_owned());
        let parts: Vec<&str> = name.split('|').collect();
        let found = match scheme {
            "taskNext" => next_task_id(parts[1].parse().unwrap()).uuid(),
            "subtaskNext" => {
                next_subtask_id(parts[1].parse().unwrap(), parts[2].parse().unwrap()).uuid()
            }
            "absence" => absence_id(parts[1].parse().unwrap(), parts[2].parse().unwrap()).uuid(),
            "study" => {
                let attempt = parts.get(4).map_or(0, |attempt| attempt.parse().unwrap());
                let [exam, date, start] = [parts[1], parts[2], parts[3]];
                study_session_id(
                    exam.parse().unwrap(),
                    date.parse().unwrap(),
                    start.parse().unwrap(),
                    attempt,
                )
                .uuid()
            }
            other => panic!("unknown scheme {other}"),
        };
        compare(
            &mut mismatches,
            name,
            &found.to_string(),
            text(&case, "expected"),
        );
        compare(
            &mut mismatches,
            name,
            &derived_uuid(name).to_string(),
            text(&case, "expected"),
        );
    }
    assert_eq!(schemes.len(), 4);
    report(&mismatches);
}

/// Every vector file is read by a test here; a new one must be added.
#[test]
fn no_file_is_left_out() {
    let folder =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/merge-vectors");
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let expected = [
        "README.md",
        "cleanup.json",
        "clock.json",
        "database-merge.json",
        "derived-ids.json",
        "duplicates.json",
        "record-merge-random.json",
        "record-merge.json",
        "secondary-merge.local.database.json",
        "secondary-merge.merged.database.json",
        "secondary-merge.remote.database.json",
        "stamper.json",
    ];
    assert_eq!(names, expected);
}

fn id_texts<E: Entity>(ids: Vec<Id<E>>) -> Vec<Json> {
    ids.iter().map(Id::to_json).collect()
}

#[test]
fn database_merge() {
    for case in cases("database-merge.json", "database-merge/1", 1) {
        let [local, remote] = ["local", "remote"].map(|key| {
            let bytes = file(text(&case, key));
            let database = Database::open(&bytes).unwrap();
            assert!(
                database.encode().as_bytes() == bytes,
                "{key} re-encodes to the same bytes"
            );
            database
        });
        let expected = file(text(&case, "expected"));
        let merged = merge_databases(&local, &remote).unwrap();
        assert!(merged.encode().as_bytes() == expected, "local + remote");
        assert!(
            merge_databases(&remote, &local)
                .unwrap()
                .encode()
                .as_bytes()
                == expected,
            "remote + local"
        );

        let latest = merged.latest_timestamp();
        assert_eq!(latest, hlc(&case, "expectedLatestTimestamp"));
        let receive = member(&case, "receiveAfterMerge");
        let mut clock = HybridLogicalClock::new(node(receive), hlc(receive, "last"));
        assert_eq!(
            clock.receive(latest, int(receive, "nowMs")),
            hlc(receive, "expected")
        );
        assert_eq!(
            id_texts(orphaned_absences(&merged)),
            items(&case, "expectedOrphanedAbsenceIDs")
        );
        assert_eq!(
            id_texts(orphaned_grades(&merged)),
            items(&case, "expectedOrphanedGradeIDs")
        );
    }
}

#[test]
fn clean_up() {
    let mut mismatches = Vec::new();
    for case in cases("cleanup.json", "merge-cleanup/1", 4) {
        let name = text(&case, "name");
        let mut database = Database::from_json(member(&case, "input")).unwrap();
        // The vectors cover absences and grades; the third clean-up must have nothing to add to them.
        let today = "2026-10-13".parse().unwrap();
        assert!(
            obsolete_study_sessions(&database, today).is_empty(),
            "{name}"
        );
        assert_eq!(
            id_texts(orphaned_absences(&database)),
            items(&case, "expectedAbsenceIDs"),
            "{name}"
        );
        assert_eq!(
            id_texts(orphaned_grades(&database)),
            items(&case, "expectedGradeIDs"),
            "{name}"
        );
        let mut clock = HybridLogicalClock::new(node(&case), database.latest_timestamp());
        clean_up_after_merge(&mut database, today, &mut clock, int(&case, "nowMs")).unwrap();
        compare(
            &mut mismatches,
            name,
            &database.encode(),
            &member(&case, "expected").to_canonical(),
        );
    }
    report(&mismatches);
}
