// SPDX-License-Identifier: MIT OR Apache-2.0
//! Against `tests/fixtures/school/scenarios.json`, written by the mobile Swift core: random and damaged answers of invented
//! schools, two phones each.

use std::collections::{BTreeMap, BTreeSet};

use tabula_core::{Json, JsonCodec, Subject};
use tabula_school::{SchoolSnapshot, SchoolWeekCycle};

const FILE: &str = include_str!("../../../tests/fixtures/school/scenarios.json");

/// Every scenario with the line it was read from.
fn scenarios() -> Vec<(&'static str, Json)> {
    let lines = FILE.lines().filter(|line| line.starts_with('{'));
    let read = |line: &'static str| {
        let line = line.trim_end_matches(',');
        (line, Json::parse(line.as_bytes()).expect("JSON"))
    };
    lines.map(read).collect()
}

fn list<'a>(json: &'a Json, key: &str) -> &'a [Json] {
    match json.get(key) {
        Some(Json::Array(items)) => items,
        _ => &[],
    }
}

fn text<'a>(json: &'a Json, key: &str) -> &'a str {
    json.get(key).and_then(Json::as_str).unwrap_or_default()
}

/// Swift's answer under `key`, read into the types and written again to the bytes of the file.
fn snapshot(line: &str, out: &Json, key: &str) -> Option<SchoolSnapshot> {
    let json = out.get(key)?;
    let snapshot = SchoolSnapshot::from_json(json).unwrap_or_else(|error| panic!("{key}: {error}"));
    let bytes = snapshot.to_json().to_canonical();
    assert!(
        line.contains(&format!("\"{key}\":{bytes}")),
        "{key}: {bytes}"
    );
    Some(snapshot)
}

#[test]
fn snapshots_and_what_is_kept_of_them_are_those_of_the_mobile_core() {
    let (mut read, mut kept, mut recognised) = (0, 0, 0);
    for (line, scenario) in scenarios() {
        let mut phones: BTreeMap<&str, SchoolSnapshot> = BTreeMap::new();
        for step in list(&scenario, "steps") {
            let out = step.get("out").expect("out");
            recognised += usize::from(snapshot(line, out, "recognised").is_some());
            let Some(answer) = snapshot(line, out, "snapshot") else {
                continue;
            };
            read += 1;
            // Without a plan nothing was stored.
            if out.get("plan").is_none() {
                continue;
            }
            let phone = text(step, "phone");
            let stored = answer.keeping_unread(phones.get(phone));
            // The file says so only where it is not the answer itself.
            let expected = snapshot(line, out, "kept");
            kept += usize::from(expected.is_some());
            assert_eq!(
                stored,
                expected.unwrap_or(answer),
                "{}",
                text(&scenario, "name")
            );
            phones.insert(phone, stored);
        }
    }
    assert_eq!((read, kept, recognised), (143, 52, 10));
}

#[test]
fn derived_ids_are_those_of_the_mobile_core() {
    let mut checked = 0;
    for (line, scenario) in scenarios() {
        for step in list(&scenario, "steps") {
            let out = step.get("out").expect("out");
            let (Some(answer), Some(plan)) = (snapshot(line, out, "snapshot"), out.get("plan"))
            else {
                continue;
            };
            let subjects = answer.subjects.iter();
            let ids: BTreeSet<_> = subjects
                .map(|item| {
                    answer
                        .id::<Subject>("subject", &item.external_id)
                        .to_string()
                })
                .collect();
            for subject in list(plan, "subjects") {
                assert!(
                    ids.contains(text(subject, "id")),
                    "{}",
                    text(subject, "name")
                );
                let timetable = answer.timetable_id().to_string();
                assert_eq!(text(subject, "timetableID"), timetable);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 95);
}

#[test]
fn damaged_snapshots_are_an_error_and_never_a_panic() {
    let (_, scenario) = scenarios().remove(0);
    let out = list(&scenario, "steps")[0].get("out").expect("out");
    let bytes = out
        .get("snapshot")
        .expect("snapshot")
        .to_canonical()
        .into_bytes();
    for position in 0..bytes.len() {
        let mut damaged = bytes.clone();
        damaged[position] = b"\"{[]}:,0-\\\xFF"[position % 11];
        if let Ok(json) = Json::parse(&damaged) {
            let _ = SchoolSnapshot::from_json(&json);
        }
    }
    let empty = Json::parse(b"{}").expect("JSON");
    assert!(SchoolSnapshot::from_json(&empty).is_err());
}

/// The golden file has no credits: those scenarios name a real university.
#[test]
fn credits_that_were_not_read_stay() {
    let read = |subjects: &str| {
        let text = format!(
            r#"{{"name":"N","scope":"s","source":"mais","subjects":[{subjects}],"version":1}}"#
        );
        let snapshot = SchoolSnapshot::from_json(&Json::parse(text.as_bytes()).expect("JSON"));
        let snapshot = snapshot.expect("snapshot");
        assert_eq!(snapshot.to_json().to_canonical(), text);
        snapshot
    };
    let earned = r#"{"credits":{"earned":true,"hundredths":600},"externalID":"code:A","name":"A"}"#;
    let unread = r#"{"externalID":"code:A","name":"A"}"#;
    let zero = r#"{"credits":{"earned":false,"hundredths":0},"externalID":"code:A","name":"A"}"#;
    let previous = read(earned);
    assert_eq!(read(unread).keeping_unread(Some(&previous)), previous);
    assert_eq!(read(zero).keeping_unread(Some(&previous)), read(zero));
    // Nothing uses the subject any more, and another scope has nothing to do with it.
    assert_eq!(read("").keeping_unread(Some(&previous)), read(""));
    let mut other = previous.clone();
    other.scope.push('x');
    assert_eq!(read(unread).keeping_unread(Some(&other)), read(unread));
}

#[test]
fn a_week_cycle_counts_from_its_date_or_by_the_printed_week() {
    for (offset, anchor) in [
        (
            "",
            r#"{"cycleWeek":2,"date":"2026-09-07","kind":"referenceWeek"}"#,
        ),
        (
            r#","isoWeekParityOffset":1"#,
            r#"{"kind":"isoWeekParity","offset":1,"policy":"strict"}"#,
        ),
    ] {
        let text = format!(r#"{{"anchorDate":"2026-09-07","anchorWeek":2{offset},"length":2}}"#);
        let json = Json::parse(text.as_bytes()).expect("JSON");
        let cycle = SchoolWeekCycle::from_json(&json).expect("cycle");
        assert_eq!(cycle.anchor().to_json().to_canonical(), anchor);
    }
}
