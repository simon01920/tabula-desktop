// SPDX-License-Identifier: MIT OR Apache-2.0
//! Calendar files made to be slow. Prints the time of each; run with `--nocapture`.

mod common;

use std::time::Instant;

use common::calendar;
use tabula_core::Weekday;
use tabula_core::ics::{self, Options};

fn read(name: &str, bytes: &[u8]) {
    let options = Options {
        calendar: &calendar("Europe/Bratislava", Weekday::Monday),
        zones: &|zone| {
            jiff::tz::TimeZone::get(zone).ok()?;
            Some(calendar(zone, Weekday::Monday))
        },
        today: "2026-12-28".parse().unwrap(),
        languages: &["sk"],
        name: "Import",
        break_name: "x",
    };
    let started = Instant::now();
    let found = ics::read(bytes, &options);
    let read = started.elapsed();
    let started = Instant::now();
    let text = match found {
        Ok(file) => {
            let chosen = file.choose(&file.suggestions());
            format!(
                "{} singles, {:?}, {:?}",
                file.singles.len(),
                chosen.map(|it| (it.lessons.len(), it.exams.len())),
                file.notices
            )
        }
        Err(error) => error.to_string(),
    };
    println!("{name}: {read:?} + {:?}: {text}", started.elapsed());
    assert!(read.as_secs() < 60, "{name}");
}

fn calendar_of(events: impl Iterator<Item = String>) -> String {
    let mut text = "BEGIN:VCALENDAR\n".to_owned();
    for event in events {
        let event = format!("BEGIN:VEVENT\n{event}\nEND:VEVENT\n");
        if text.len() + event.len() + 20 > ics::MAX_BYTES {
            break;
        }
        text += &event;
    }
    text + "END:VCALENDAR\n"
}

#[test]
fn slow_files_end() {
    let start = "DTSTART:20270104T080000\nDURATION:PT1H";
    let many = |piece: &str, bytes: usize| piece.repeat(bytes / piece.len());
    let one = |body: String| calendar_of([body].into_iter());
    let files = [
        ("one line", many("a", ics::MAX_BYTES)),
        ("folds", format!("BEGIN:VCALENDAR\nX:{}", many("\n a", 590_000))),
        (
            "every second",
            one(format!("SUMMARY:x\n{start}\nRRULE:FREQ=SECONDLY")),
        ),
        (
            "exdates",
            one(format!("SUMMARY:x\n{start}\nRRULE:FREQ=DAILY\nEXDATE:{}", many("20270104,", 5_000_000))),
        ),
        (
            "rdates, one each",
            one(format!("SUMMARY:x\n{start}\nRDATE:{}", many("20270104T080000,", 5_000_000))),
        ),
        (
            "rdates in a zone",
            one(format!("SUMMARY:x\n{start}\nRDATE;TZID=America/New_York:{}", many("20270104T080000,", 5_000_000))),
        ),
        (
            "one series, replaced by all others",
            calendar_of((0..28_000).map(|n| {
                format!("UID:1\nSUMMARY:x\n{start}\nRECURRENCE-ID:{:04}0104T080000", 1 + n % 9999)
            })),
        ),
        (
            "one UID, half series and half replaced",
            calendar_of((0..28_000).map(|n| match n % 2 {
                0 => format!("UID:1\nSUMMARY:x\n{start}"),
                _ => format!("UID:1\nSUMMARY:x\n{start}\nRECURRENCE-ID:{:04}0104T080000", 1 + n % 9999),
            })),
        ),
        (
            "zones, each another",
            calendar_of((0..).map(|n| format!("SUMMARY:x\nDTSTART;TZID=a/b/{n}:20270104T080000\nDURATION:PT1H"))),
        ),
        (
            "days of exams",
            calendar_of((0..).map(|n| format!("SUMMARY:exam {n}\nDTSTART:20270104"))),
        ),
        (
            "1,999 lessons with holes",
            calendar_of((0..190).flat_map(|n| (0..10).map(move |m| format!(
                "SUMMARY:s{n}\nDTSTART:202701{:02}T{:02}0000\nDURATION:PT1H\nRRULE:FREQ=WEEKLY;INTERVAL={};COUNT=10", 1 + m, 7 + n % 12, 1 + n % 4
            )))),
        ),
        (
            "years 0001 and 9999",
            calendar_of(["00010101", "99991231"].into_iter().map(|day| format!(
                "SUMMARY:x\nDTSTART:{day}T080000\nDURATION:P999999W\nRRULE:FREQ=WEEKLY;INTERVAL=1000;COUNT=9223372036854775807"
            ))),
        ),
        ("end, never begun", "END:VCALENDAR\n".repeat(200_000)),
    ];
    for (name, text) in &files {
        read(name, text.as_bytes());
    }
    read(
        "zip",
        b"PK\x03\x04\x14\0\x06\0\x08\0\0\0!\0\xff\xfe\n\x80\x81:",
    );
    read("zeros", &vec![0; ics::MAX_BYTES]);
    read("0xFF", &vec![0xFF; ics::MAX_BYTES]);
    let mut broken =
        b"BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:20270104T080000\nDURATION:PT1H\nSUMMARY:".to_vec();
    broken.extend(vec![0xC3; 5_000_000]);
    broken.extend(b"\nEND:VEVENT\nEND:VCALENDAR");
    read("invalid UTF-8 name", &broken);
}
