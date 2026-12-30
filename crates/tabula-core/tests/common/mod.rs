// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shared by the tests that compare with results of the mobile Swift core.
#![allow(dead_code)] // Every test file uses a part.

use std::fs;
use std::path::PathBuf;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use tabula_core::calendar::Calendar;
use tabula_core::{Database, Json, TimeZoneMode, Weekday};

/// The databases in `mobile-golden`.
pub const SCENARIOS: [&str; 6] = [
    "elementary",
    "preview",
    "secondary",
    "secondary-en",
    "university",
    "university-uk",
];

/// A file of `tests/fixtures`; a missing one fails the test.
pub fn fixture(path: &str) -> Vec<u8> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    fs::read(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

pub fn json(path: &str) -> Json {
    Json::parse(&fixture(path)).unwrap()
}

pub fn database(path: &str) -> Database {
    Database::open(&fixture(path)).unwrap()
}

/// The zone from the IANA data inside `jiff`, so that no test depends on the computer.
pub fn calendar(zone: &str, first_weekday: Weekday) -> Calendar {
    let zone = TimeZone::get(zone).unwrap();
    let offset = move |seconds: i64| {
        let range = Timestamp::MIN.as_second()..=Timestamp::MAX.as_second();
        let instant = Timestamp::from_second(seconds.clamp(*range.start(), *range.end()));
        zone.to_offset(instant.unwrap()).seconds()
    };
    Calendar::new(offset, first_weekday)
}

/// As the app does it: the choices in the settings, else what the device says.
pub fn calendar_of(database: &Database, device_zone: &str, device_weekday: Weekday) -> Calendar {
    let zone = match &database.settings.time_zone_mode {
        TimeZoneMode::Fixed { identifier } => identifier,
        TimeZoneMode::FollowDevice => device_zone,
    };
    let first = database.settings.week_start_override;
    calendar(zone, first.unwrap_or(device_weekday))
}

pub fn strings(json: &Json) -> Vec<String> {
    let Json::Array(items) = json else {
        panic!("not an array")
    };
    let text = |item: &Json| item.as_str().unwrap().to_owned();
    items.iter().map(text).collect()
}
