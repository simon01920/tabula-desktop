// SPDX-License-Identifier: MIT OR Apache-2.0
//! Credits of a subject: the stored fields, totals and the weighted average, against `tests/fixtures/school/credits.json`
//! from the mobile Swift core.

use tabula_core::credits::{SubjectCredits, credit_totals, weighted_average};
use tabula_core::mutations::validation::{Severity, validate};
use tabula_core::{Database, Grade, Json, JsonCodec, Record, Subject};

const FILE: &str = include_str!("../../../tests/fixtures/school/credits.json");
const TIMETABLE: &str = "00000000-0000-4000-8000-00000000000A";

fn credits(hundredths: i64, earned: bool) -> Option<SubjectCredits> {
    Some(SubjectCredits { hundredths, earned })
}

fn subject(number: u32, fields: &str) -> Subject {
    let stamp = "001798700000000-0000000001-000000000000000a";
    let text = format!(
        r##"{{"color":"#285AA0","id":"00000000-0000-4000-9000-{number:012}","meta":{{"createdAt":"{stamp}","fieldClocks":{{}},"isDeleted":false,"updatedAt":"{stamp}"}},"name":"S","timetableID":"{TIMETABLE}"{fields}}}"##
    );
    Subject::decode(text.as_bytes()).expect("subject")
}

fn grade(number: u32, subject: u32, value: i64, weight: i64) -> Grade {
    let stamp = "001798700000000-0000000001-000000000000000a";
    let text = format!(
        r#"{{"date":"2027-01-05","id":"00000000-0000-4000-A000-{number:012}","meta":{{"createdAt":"{stamp}","fieldClocks":{{}},"isDeleted":false,"updatedAt":"{stamp}"}},"subjectID":"00000000-0000-4000-9000-{subject:012}","timetableID":"{TIMETABLE}","title":"","valueHundredths":{value},"weightHundredths":{weight}}}"#
    );
    Grade::decode(text.as_bytes()).expect("grade")
}

/// Bytes, totals, averages and the subjects left out.
#[test]
fn stored_credits_and_their_sums_are_those_of_the_mobile_core() {
    let (mut cases, mut sums) = (0, 0);
    for line in FILE.lines().filter(|line| line.starts_with('{')) {
        let line = line.trim_end_matches(',');
        let case = Json::parse(line.as_bytes()).expect("JSON");
        let from = case.get("from").and_then(Json::as_str).expect("from");
        let text = case.get("database").expect("database").to_canonical();
        assert!(line.contains(&text), "{from}");
        let database = Database::open(text.as_bytes()).expect(from);
        assert_eq!(database.encode(), text, "{from}");
        assert!(database.subjects.iter().all(|item| item.extra.is_empty()));

        let rows = database.timetables.iter().filter_map(|timetable| {
            let totals = credit_totals(&database, timetable.id)?;
            let own = |item: &&Grade| !item.is_deleted() && item.timetable_id == timetable.id;
            let grades = database.grades.iter().filter(own);
            let weighted = weighted_average(grades, &database.subjects);
            Some(vec![
                totals.earned_hundredths,
                totals.total_hundredths,
                weighted.average.unwrap_or(-1),
                weighted.left_out as i64,
            ])
        });
        let rows: Vec<_> = rows.collect();
        assert_eq!(
            &rows.to_json(),
            case.get("credits").expect("credits"),
            "{from}"
        );
        (cases, sums) = (cases + 1, sums + rows.len());
    }
    assert_eq!((cases, sums), (14, 13));
}

#[test]
fn absent_present_and_damaged_credits() {
    for (fields, expected) in [
        ("", None),
        (r#","creditsHundredths":0"#, credits(0, false)),
        (r#","creditsHundredths":6000"#, credits(6000, false)),
        (
            r#","creditsEarned":true,"creditsHundredths":750"#,
            credits(750, true),
        ),
        (
            r#","creditsEarned":false,"creditsHundredths":750"#,
            credits(750, false),
        ),
        // Earned without a number means nothing.
        (r#","creditsEarned":true"#, None),
        (r#","creditsHundredths":6001"#, None),
        (r#","creditsHundredths":-1"#, None),
    ] {
        let subject = subject(1, fields);
        assert_eq!(subject.credits(), expected, "{fields}");
        // Whatever it is, it is written back as it was.
        let expected = Json::parse(format!("{{{}}}", fields.trim_start_matches(',')).as_bytes());
        for key in ["creditsHundredths", "creditsEarned"] {
            let member = subject.to_object();
            assert_eq!(
                member.get(key),
                expected.as_ref().unwrap().get(key),
                "{fields}"
            );
        }
    }
    let text = br#"{"creditsHundredths":7.5}"#;
    assert!(Subject::from_json(&Json::parse(text).unwrap()).is_err());

    let mut edited = subject(1, r#","creditsEarned":true,"creditsHundredths":750"#);
    edited.set_credits(credits(750, false));
    assert_eq!(
        (edited.credits_hundredths, edited.credits_earned),
        (Some(750), None)
    );
    edited.set_credits(None);
    assert_eq!(
        (edited.credits_hundredths, edited.credits_earned),
        (None, None)
    );
}

#[test]
fn damaged_credits_are_reported() {
    let case = FILE.lines().nth(1).expect("case").trim_end_matches(',');
    let case = Json::parse(case.as_bytes()).expect("JSON");
    let mut database = Database::from_json(case.get("database").expect("database")).expect("data");
    assert!(validate(&database).is_empty());
    database.subjects[0].credits_hundredths = Some(6000);
    assert!(validate(&database).is_empty());
    database.subjects[0].credits_hundredths = Some(6001);
    database.subjects[1].credits_hundredths = Some(-1);
    let issues = validate(&database);
    assert_eq!(issues.len(), 2);
    for issue in issues {
        assert_eq!(
            (issue.field, issue.severity),
            ("creditsHundredths", Severity::Error)
        );
    }
}

/// The cases of the mobile unit tests.
#[test]
fn the_weighted_average_uses_unrounded_means() {
    let credited = |values: [i64; 3]| {
        let number = |(index, value)| {
            subject(
                index as u32 + 1,
                &format!(r#","creditsHundredths":{value}"#),
            )
        };
        values
            .into_iter()
            .enumerate()
            .map(number)
            .collect::<Vec<_>>()
    };
    let average = |grades: &[Grade], subjects: &[Subject]| {
        let result = weighted_average(grades, subjects);
        (result.average, result.left_out)
    };
    let subjects = credited([600, 300, 0]);
    // (6 × 1/3 + 3 × 2) / 9 = 0.888…
    let thirds = [
        grade(1, 1, 0, 100),
        grade(2, 1, 0, 100),
        grade(3, 1, 1, 100),
        grade(4, 2, 2, 100),
    ];
    assert_eq!(average(&thirds, &subjects), (Some(1), 0));
    // (6 × 1.75 + 3 × 3) / 9 = 2.1666…; no credits and an unknown subject are left out.
    let more = [
        grade(1, 1, 100, 100),
        grade(2, 1, 200, 300),
        grade(3, 2, 300, 100),
        grade(4, 3, 100, 100),
        grade(5, 99, 100, 100),
    ];
    assert_eq!(average(&more, &subjects), (Some(217), 2));
    assert_eq!(average(&[], &subjects), (None, 0));
    assert_eq!(average(&more[3..4], &subjects), (None, 1));
    // An exact half rounds up.
    let halves = credited([100, 100, 0]);
    assert_eq!(
        average(&[grade(1, 1, 1, 100), grade(2, 2, 2, 100)], &halves),
        (Some(2), 0)
    );
    // Damaged grades do not count and cannot overflow.
    let huge = [
        grade(1, 1, 100_000, 10_000),
        grade(2, 2, i64::MAX, i64::MAX),
    ];
    assert_eq!(
        average(&huge, &credited([6000, 6000, 0])),
        (Some(100_000), 0)
    );
}

/// A course that was deleted is in neither number, and one of another timetable neither.
#[test]
fn deleted_subjects_do_not_count() {
    let mut database = Database::new(tabula_core::AppSettings::untouched());
    let credited = |number, earned: &str| {
        subject(
            number,
            &format!(r#","creditsEarned":{earned},"creditsHundredths":600"#),
        )
    };
    database.subjects = vec![credited(1, "true"), credited(2, "false")];
    let timetable = database.subjects[0].timetable_id;
    let sums = |database: &Database, id| {
        credit_totals(database, id).map(|sum| (sum.earned_hundredths, sum.total_hundredths))
    };
    assert_eq!(sums(&database, timetable), Some((600, 1200)));
    assert_eq!(
        sums(
            &database,
            tabula_core::Id::new(tabula_core::derived_uuid("other"))
        ),
        None
    );
    database.subjects[0].meta.is_deleted = true;
    assert_eq!(sums(&database, timetable), Some((0, 600)));
    database.subjects[1].meta.is_deleted = true;
    assert_eq!(sums(&database, timetable), None);
}
