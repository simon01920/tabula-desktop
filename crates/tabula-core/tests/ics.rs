// SPDX-License-Identifier: MIT OR Apache-2.0
//! Calendar files against the mobile Swift core (`ics*.json` in `tests/fixtures/mobile-golden`), and hostile ones.

mod common;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use common::calendar;
use icu_normalizer::ComposingNormalizerBorrowed;
use proptest::prelude::*;
use sha2::{Digest, Sha256};
use tabula_core::calendar::Calendar;
use tabula_core::ics::{
    self, CalendarFile, Choice, ImportError, ImportedExam, ImportedSubject, ImportedTimetable,
    Notice, Options,
};
use tabula_core::mutations::import::{ExamSubject, add_calendar_exams, add_imported_timetable};
use tabula_core::mutations::{Applied, Editing};
use tabula_core::schedule::Resolver;
use tabula_core::sync::HybridLogicalClock;
use tabula_core::*;

const FOLDER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/mobile-golden/"
);

/// A zone by its exact name; the database of `jiff` does not mind the case.
fn zones(name: &str) -> Option<Calendar> {
    let zone = jiff::tz::TimeZone::get(name).ok()?;
    (zone.iana_name() == Some(name)).then(|| calendar(name, Weekday::Monday))
}

fn read(bytes: &[u8], zone: &str) -> Result<CalendarFile, ImportError> {
    let options = Options {
        calendar: &calendar(zone, Weekday::Monday),
        zones: &zones,
        today: "2026-12-28".parse().unwrap(),
        languages: &["sk"],
        name: "Import",
        break_name: "Bez vyučovania",
    };
    ics::read(bytes, &options)
}

fn nfc(text: &str) -> String {
    let form = ComposingNormalizerBorrowed::new_nfc();
    form.normalize(text).into_owned()
}

fn object<const N: usize>(members: [(&str, Option<Json>); N]) -> Json {
    let members = members.into_iter();
    Json::Object(
        members
            .filter_map(|(key, value)| Some((key.to_owned(), value?)))
            .collect(),
    )
}

/// The form in which the golden files hold a timetable: the one that the mobile apps share.
fn shared(timetable: &ImportedTimetable) -> String {
    let some = |value: &dyn Fn() -> Json| Some(value());
    let list = |items: Vec<Json>| (!items.is_empty()).then_some(Json::Array(items));
    let range = |range: &LocalDateRange| (Some(range.start.to_json()), Some(range.end.to_json()));
    let rotation = match &timetable.rotation {
        Rotation::WeekCycle { cycle } => {
            let anchor = match &cycle.anchor {
                WeekCycleAnchor::IsoWeekParity { policy, offset } => object([
                    ("k", Some(Json::from("iso"))),
                    ("p", Some(policy.to_json())),
                    ("o", Some(offset.to_json())),
                ]),
                WeekCycleAnchor::ReferenceWeek { date, cycle_week } => object([
                    ("k", Some(Json::from("ref"))),
                    ("d", Some(date.to_json())),
                    ("w", Some(cycle_week.to_json())),
                ]),
            };
            Some(object([
                ("k", Some(Json::from("w"))),
                ("n", Some(cycle.length.to_json())),
                ("a", Some(anchor)),
            ]))
        }
        _ => None,
    };
    let fields = timetable.fields.iter().map(JsonCodec::to_json).collect();
    let times = object([
        ("k", Some(Json::from("f"))),
        ("m", Some(timetable.default_minutes.to_json())),
    ]);
    let head = object([
        ("n", Some(timetable.name.to_json())),
        ("d", Some(timetable.enabled_days.to_json())),
        ("ro", rotation),
        ("ts", Some(times)),
        ("fv", list(fields)),
        ("dv", Some(Json::from("grid"))),
        ("de", Some(Json::from("comfortable"))),
    ]);
    let subject = |(index, subject): (usize, &ImportedSubject)| {
        object([
            ("n", Some(subject.name.to_json())),
            ("c", Some(subject.color.to_json())),
            ("ck", subject.color_name.to_json().get("value").cloned()),
            ("o", Some(Json::Int(index as i64))),
        ])
    };
    let lessons = timetable.lessons.iter().map(|lesson| {
        let (start, end) = range(&lesson.range);
        object([
            ("s", Some(Json::Int(lesson.subject as i64))),
            ("w", Some(lesson.weekday.to_json())),
            ("cw", lesson.cycle_week.map(|week| vec![week].to_json())),
            ("a", Some(lesson.start.to_json())),
            ("z", Some(lesson.end.to_json())),
            ("vr", Some(object([("a", start), ("z", end)]))),
            ("r", lesson.room.as_ref().map(JsonCodec::to_json)),
            ("ty", lesson.lesson_type.as_ref().map(JsonCodec::to_json)),
        ])
    });
    let breaks = timetable.breaks.iter().map(|(name, days)| {
        let (start, end) = range(days);
        object([
            ("n", Some(name.to_json())),
            ("a", start),
            ("z", end),
            ("t", Some(Json::from("noSchool"))),
        ])
    });
    let exams = timetable.exams.iter().map(|exam| {
        let subject = exam.subject.map(|subject| Json::Int(subject as i64));
        object([
            ("n", Some(exam.title.to_json())),
            // The usual kind is left out.
            (
                "t",
                (exam.kind != ExamKind::Written).then(|| exam.kind.to_json()),
            ),
            ("s", subject),
            ("d", Some(exam.date.to_json())),
            ("a", exam.start.as_ref().map(JsonCodec::to_json)),
            ("z", exam.end.as_ref().map(JsonCodec::to_json)),
            ("r", exam.room.as_ref().map(JsonCodec::to_json)),
        ])
    });
    let exams: Vec<_> = exams.collect();
    let has_exams = !exams.is_empty();
    let subjects = timetable.subjects.iter().enumerate().map(subject);
    let root = object([
        ("v", some(&|| Json::Int(1))),
        ("t", Some(head)),
        ("s", list(subjects.collect())),
        ("l", list(lessons.collect())),
        ("h", list(breaks.collect())),
        ("k", has_exams.then(|| Json::Array(Vec::new()))),
        ("x", has_exams.then_some(Json::Array(exams))),
    ]);
    root.to_canonical()
}

fn line(columns: &[&dyn ToString]) -> String {
    let columns: Vec<_> = columns.iter().map(|column| column.to_string()).collect();
    columns.join("|")
}

fn or_empty(value: Option<impl ToString>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

/// The student's own subjects that an exam may name.
const SUBJECTS: [&[&str]; 3] = [
    &[
        "Matematika",
        "Fyzika",
        "Chémia",
        "Lineárna algebra",
        "Lineárna algebra a geometria",
        "IT",
        "M",
        "Dejepis",
        "Fyzikálna chémia",
        "Právo",
    ],
    &[
        "Fyzika",
        "Fyzikum",
        "Biológia",
        "Biologie",
        "Ekonómia",
        "Ekonomika",
        "История",
        "数学",
        "Café",
        "Cafe\u{301}",
        "Anglický jazyk",
        "Nemecký jazyk",
    ],
    &[
        "Lab",
        "a b",
        "Informatika",
        "Informačné systémy",
        "Tělesná výchova",
        "Фізика",
        "Straße",
        "2",
        "Matematika 2",
        "Algebra lineárna",
    ],
];

fn edit(
    database: &Database,
    change: impl FnOnce(&mut Editing) -> Result<(), tabula_core::mutations::EditError>,
) -> Applied {
    let calendar = calendar("Europe/Bratislava", Weekday::Monday);
    let clock = HybridLogicalClock::new(0x1C5, database.latest_timestamp());
    let mut edit = Editing::new(database, &clock, &calendar, 1_800_000_000_000);
    change(&mut edit).unwrap();
    edit.finish().unwrap()
}

fn ids(mut count: u32) -> impl FnMut() -> Uuid {
    move || {
        count += 1;
        let text = format!("000001C5-0000-4000-8000-{count:012X}");
        text.parse().unwrap()
    }
}

/// The exams of a file, added to a timetable of the student that has one of them already, in capitals; and a second time.
fn added(exams: &[ImportedExam], lines: &mut Vec<String>) {
    for (number, names) in SUBJECTS.iter().enumerate() {
        let subject = |name: &&str| ImportedSubject {
            name: (*name).to_owned(),
            color: "#000000".parse().unwrap(),
            color_name: tabula_core::palette::classic(0).1,
        };
        let own = ImportedTimetable {
            name: "Own".to_owned(),
            enabled_days: Weekday::ALL[..5].iter().copied().collect(),
            rotation: Rotation::None,
            default_minutes: 45,
            fields: Default::default(),
            subjects: names.iter().map(subject).collect(),
            lessons: Vec::new(),
            breaks: Vec::new(),
            exams: vec![ImportedExam {
                title: exams[0].title.to_uppercase(),
                kind: ExamKind::Written,
                subject: None,
                end: None,
                room: None,
                ..exams[0].clone()
            }],
        };
        let mut next = ids(0);
        let id: Id<Timetable> = Id::new(next());
        let empty = Database::new(AppSettings::untouched());
        let own = edit(&empty, |edit| {
            add_imported_timetable(edit, id, &own, &mut next)
        });
        let wanted: Vec<_> = exams
            .iter()
            .map(|exam| (exam.clone(), ExamSubject::Named))
            .collect();
        let mut add = |database: &Database| {
            let mut skipped = 0;
            let done = edit(database, |edit| {
                skipped = add_calendar_exams(edit, id, &wanted, &mut next)?;
                Ok(())
            });
            (done.database, skipped)
        };
        let (database, skipped) = add(&own.database);
        let position = |exam: &Exam| {
            let mut subjects = own.database.subjects.iter();
            let found = subjects.position(|subject| Some(subject.id) == exam.subject_id);
            found.map_or("-".to_owned(), |index| index.to_string())
        };
        let new = &database.exams[1..];
        let positions: Vec<_> = new.iter().map(position).collect();
        if number == 0 {
            for (exam, subject) in new.iter().zip(&positions) {
                let (start, end, room) = (
                    or_empty(exam.start),
                    or_empty(exam.end),
                    or_empty(exam.room.clone()),
                );
                lines.push(line(&[
                    &"X",
                    &exam.id,
                    &exam.title,
                    subject,
                    &exam.kind.as_str(),
                    &exam.date,
                    &start,
                    &end,
                    &room,
                ]));
            }
        }
        lines.push(line(&[
            &"Y",
            &number,
            &positions.join(";"),
            &skipped,
            &add(&database).1,
        ]));
    }
}

fn lines(bytes: &[u8], zone: &str) -> Vec<String> {
    let file = match read(bytes, zone) {
        Ok(file) => file,
        Err(error) => return vec![format!("E|{error}")],
    };
    let mut lines = vec![format!("J|{}", shared(file.timetable()))];
    for notice in &file.notices {
        let text = match notice {
            Notice::OnlyPeriod(range) => format!("onlyPeriod({}, {})", range.start, range.end),
            Notice::UnknownTimeZone => "unknownTimeZone".to_owned(),
            Notice::ConvertedTimeZone(zone) => format!("convertedTimeZone({zone:?})"),
            Notice::UnsupportedRepeat(count) => format!("unsupportedRepeat({count})"),
            Notice::AllDay(count) => format!("allDay({count})"),
            Notice::OverMidnight(count) => format!("overMidnight({count})"),
            Notice::Unreadable(count) => format!("unreadable({count})"),
        };
        lines.push(format!("N|import.calendar.notice.{text}"));
    }
    // Every event with a time as a lesson on its date.
    let days = lessons(file.timetable());
    let first = days
        .first()
        .map(|(date, start, ..)| (date.to_string(), start.to_string()));
    let (date, start) = first.unwrap_or_default();
    lines.push(line(&[&"O", &days.len(), &date, &start]));
    if file.singles.is_empty() {
        return lines;
    }
    for single in &file.singles {
        let (start, end) = (or_empty(single.start), or_empty(single.end));
        let kind = or_empty(single.lesson_type.as_ref().map(LessonType::as_str));
        let exam = or_empty(single.exam_kind.as_ref().map(ExamKind::as_str));
        let room = or_empty(single.room.clone());
        lines.push(line(&[
            &"S",
            &single.date,
            &start,
            &end,
            &single.title,
            &kind,
            &room,
            &exam,
            &single.suggestion.as_str(),
        ]));
    }
    let chosen = |choices: &[Choice]| match file.choose(choices) {
        Ok(timetable) if timetable == *file.timetable() => "=".to_owned(),
        Ok(timetable) => shared(&timetable),
        Err(error) => format!("E.{error}"),
    };
    lines.push(format!("P|{}", chosen(&file.suggestions())));
    for pattern in 0..3 {
        let choices = (0..file.singles.len()).map(|index| Choice::ALL[(index + pattern) % 3]);
        let text = chosen(&choices.collect::<Vec<_>>());
        let digest = Sha256::digest(nfc(&text).as_bytes());
        let digest: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        lines.push(format!("C|{}", if text.len() < 20 { text } else { digest }));
    }
    let all = vec![Choice::Exam; file.singles.len()];
    added(&file.draft(&all).exams, &mut lines);
    lines
}

type Day = (LocalDate, LocalTime, LocalTime, String, String, String);

/// What the imported timetable has on each date, by the rules of the schedule.
fn lessons(timetable: &ImportedTimetable) -> Vec<Day> {
    let mut next = ids(0);
    let id = Id::new(next());
    let empty = Database::new(AppSettings::untouched());
    let stored = edit(&empty, |edit| {
        add_imported_timetable(edit, id, timetable, &mut next)
    });
    let calendar = calendar("Europe/Bratislava", Weekday::Monday);
    let resolver = Resolver::new(&stored.database, id, &calendar).unwrap();
    let mut days = Vec::new();
    let period = ics::period("2026-12-28".parse().unwrap());
    let mut date = period.start;
    while date <= period.end {
        for lesson in resolver.day(date).lessons {
            let kind = or_empty(lesson.lesson_type.as_ref().map(LessonType::as_str));
            let name = lesson.subject.name.clone();
            days.push((
                date,
                lesson.start_time,
                lesson.end_time,
                name,
                kind,
                or_empty(lesson.room.clone()),
            ));
        }
        date = date.add_days(1);
    }
    days.sort();
    days
}

fn golden(name: &str) -> BTreeMap<String, Vec<String>> {
    let bytes = std::fs::read(format!("{FOLDER}{name}")).unwrap();
    JsonCodec::from_json(&Json::parse(&bytes).unwrap()).unwrap()
}

/// How many are equal. The files hold an accent in the form of the calendar, this crate composes names.
fn compare(cases: impl Iterator<Item = (Vec<u8>, String, Vec<String>)>) -> usize {
    let mut equal = 0;
    let mut wrong = Vec::new();
    for (bytes, zone, expected) in cases {
        let (found, expected) = (
            nfc(&lines(&bytes, &zone).join("\n")),
            nfc(&expected.join("\n")),
        );
        if found == expected {
            equal += 1;
        } else {
            wrong.push(format!(
                "{}\nmobile: {expected}\n  here: {found}\n",
                String::from_utf8_lossy(&bytes)
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ, the first:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(3)].join("\n")
    );
    equal
}

#[test]
fn calendar_files_are_read_as_by_the_mobile_core() {
    let cases = golden("ics.json")
        .into_iter()
        .filter_map(|(key, expected)| {
            let (name, zone) = key.split_once('|').filter(|(name, _)| *name != "zone")?;
            let bytes = std::fs::read(format!("{FOLDER}ics/{name}.ics")).unwrap();
            Some((bytes, zone.to_owned(), expected))
        });
    assert_eq!(compare(cases), 15);
}

#[test]
fn zone_names_mean_what_they_mean_for_the_mobile_core() {
    let (mut equal, mut differ) = (0, Vec::new());
    for (key, expected) in golden("ics.json") {
        let Some(zone) = key.strip_prefix("zone|") else {
            continue;
        };
        let event = format!(
            "BEGIN:VCALENDAR\nBEGIN:VEVENT\nSUMMARY:x\nDTSTART;TZID=\"{zone}\":20270707T080000\nDURATION:PT1H\nEND:VEVENT\nEND:VCALENDAR"
        );
        if lines(event.as_bytes(), "Pacific/Kiritimati")[1..] == expected {
            equal += 1;
        } else {
            differ.push(zone.to_owned());
        }
    }
    // "BST" is Bangladesh there and Britain on a Mac: unknown here, with the notice. The other is no real zone.
    assert_eq!(differ, ["BST", "SystemV/EST5"]);
    assert_eq!(equal, 69);
}

fn fuzz(name: &str) -> usize {
    compare(
        golden(name)
            .into_iter()
            .map(|(file, expected)| (base64(&file), "Europe/Bratislava".to_owned(), expected)),
    )
}

fn base64(text: &str) -> Vec<u8> {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bytes, mut bits, mut count) = (Vec::new(), 0u32, 0);
    for letter in text.trim_end_matches('=').bytes() {
        bits = bits << 6 | LETTERS.iter().position(|known| *known == letter).unwrap() as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count) as u8);
        }
    }
    bytes
}

#[test]
fn damaged_files_are_read_as_by_the_mobile_core() {
    assert_eq!(fuzz("ics-fuzz.json"), golden("ics-fuzz.json").len());
}

#[test]
fn calendars_of_exams_are_read_as_by_the_mobile_core() {
    assert_eq!(
        fuzz("ics-exams-fuzz.json"),
        golden("ics-exams-fuzz.json").len()
    );
}

fn event(body: &str) -> String {
    format!("BEGIN:VCALENDAR\nBEGIN:VEVENT\n{body}\nEND:VEVENT\nEND:VCALENDAR\n")
}

/// Each bound, one over it.
#[test]
fn hostile_files_end_in_bounded_time() {
    let daily = "DTSTART:00010101T080000\nDURATION:PT1H\nRRULE:FREQ=DAILY";
    let files = [
        (" ".repeat(ics::MAX_BYTES + 1), ImportError::TooLarge),
        ("\n".repeat(200_001), ImportError::TooLarge),
        // Dates computed for repetitions.
        (
            event(&format!("SUMMARY:x\n{daily}\nEND:VEVENT\nBEGIN:VEVENT\nSUMMARY:y\n{daily}")),
            ImportError::TooLarge,
        ),
        // Lessons on their dates.
        (
            (0..40).fold("BEGIN:VCALENDAR\n".to_owned(), |file, number| {
                file + &format!("BEGIN:VEVENT\nSUMMARY:{number}\nDTSTART:20260101T080000\nDURATION:PT1H\nRRULE:FREQ=DAILY\nEND:VEVENT\n")
            }) + "END:VCALENDAR",
            ImportError::TooLarge,
        ),
        ("BEGIN:A\n".repeat(9), ImportError::Damaged),
        ("<html><body>Sign in</body></html>".to_owned(), ImportError::NotACalendar),
        (event("SUMMARY:x"), ImportError::NoLessons),
        (event("SUMMARY:x\nDTSTART:20270104T080000\nDURATION:P999999W999999W"), ImportError::NoLessons),
    ];
    for (file, expected) in files {
        let started = Instant::now();
        let found = read(file.as_bytes(), "Europe/Bratislava").map(|file| file.singles.len());
        let name: String = file.chars().take(60).collect();
        assert_eq!(found, Err(expected), "{name:?}");
        assert!(started.elapsed() < Duration::from_secs(20), "{name:?}");
    }
    // The largest texts that one property can have.
    for name in [
        "SUMMARY",
        "LOCATION",
        "CATEGORIES",
        "UID",
        "RRULE",
        "EXDATE",
        "RDATE",
        "DURATION",
        "X",
    ] {
        for piece in [
            "a\u{301}",
            "(",
            "\\",
            ",",
            "1W",
            "20270104T080000,",
            ";A=\"",
            "\u{1F469}\u{200D}",
        ] {
            let text = piece.repeat(4_000_000 / piece.len());
            let file = event(&format!(
                "SUMMARY:x\nDTSTART:20270104T080000\nDURATION:PT1H\n{name}:{text}"
            ));
            let started = Instant::now();
            let _ = read(file.as_bytes(), "Europe/Bratislava");
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "{name} {piece:?}"
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// Random bytes, and real files with random damage.
    #[test]
    fn no_file_makes_it_panic(
        noise in prop::collection::vec(any::<u8>(), 0..300),
        name in prop::sample::select(vec!["alternating", "dst", "google", "outlook", "unicode"]),
        damage in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 0..12),
        cut in any::<prop::sample::Index>(),
    ) {
        let _ = read(&noise, "Europe/Bratislava");
        let mut bytes = std::fs::read(format!("{FOLDER}ics/{name}.ics")).unwrap();
        for (at, byte) in damage {
            let at = at.index(bytes.len());
            bytes[at] = byte;
        }
        if let Ok(file) = read(&bytes, "America/New_York") {
            let _ = file.choose(&file.suggestions());
        }
        // Half a timetable is never taken for a whole one.
        let cut = cut.index(bytes.len() - 15);
        prop_assert!(read(&bytes[..cut], "Europe/Bratislava").is_err());
    }
}
