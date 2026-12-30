// SPDX-License-Identifier: MIT OR Apache-2.0
//! Instants, wall-clock dates and times.

use std::fmt;
use std::str::FromStr;

use crate::json::codec::{put, read_member, value_object};
use crate::json::{DecodeError, Json, JsonCodec, Object};

/// An instant in whole milliseconds since 1970, inside the range the mobile apps can store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Millis(i64);

impl Millis {
    /// 0001-01-02T00:00:00.000Z
    pub const MIN: Millis = Millis(-62_135_510_400_000);
    /// 9999-12-30T23:59:59.999Z
    pub const MAX: Millis = Millis(253_402_214_399_999);

    /// `None` outside [`Millis::MIN`]..=[`Millis::MAX`].
    pub fn new(millis: i64) -> Option<Self> {
        (Self::MIN.0..=Self::MAX.0)
            .contains(&millis)
            .then_some(Millis(millis))
    }

    pub const fn get(self) -> i64 {
        self.0
    }
}

impl JsonCodec for Millis {
    fn to_json(&self) -> Json {
        Json::Int(self.0)
    }
    /// Fractions are rounded to the nearest millisecond.
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        let millis = match json {
            Json::Int(millis) => *millis,
            // The cast saturates, so a huge number stays out of range.
            Json::Number(millis) => millis
                .as_i64()
                .unwrap_or_else(|| millis.as_f64().round() as i64),
            other => return Err(DecodeError::expected("milliseconds since 1970", other)),
        };
        Millis::new(millis).ok_or_else(|| DecodeError::invalid("instant out of range"))
    }
}

/// Implements the JSON form of a type through its text form.
macro_rules! text_codec {
    ($type:ty) => {
        impl JsonCodec for $type {
            fn to_json(&self) -> Json {
                Json::String(self.to_string())
            }
            fn from_json(json: &Json) -> Result<Self, DecodeError> {
                json.as_str()
                    .ok_or_else(|| DecodeError::expected("a string", json))?
                    .parse()
            }
        }
    };
}
pub(super) use text_codec;

/// The value of ASCII digits; `None` for anything else.
pub(super) fn digits(text: &[u8]) -> Option<u64> {
    text.iter().try_fold(0u64, |value, byte| {
        let digit = char::from(*byte).to_digit(10)?;
        value.checked_mul(10)?.checked_add(u64::from(digit))
    })
}

/// A calendar date in the years 1 to 9999, written `yyyy-MM-dd`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalDate {
    year: u16,
    month: u8,
    day: u8,
}

impl LocalDate {
    /// `None` when there is no such day.
    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let leap = year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
        let days = match month {
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            1..=12 => 31,
            _ => return None,
        };
        ((1..=9999).contains(&year) && (1..=days).contains(&day)).then_some(LocalDate {
            year,
            month,
            day,
        })
    }

    pub const fn year(self) -> u16 {
        self.year
    }
    pub const fn month(self) -> u8 {
        self.month
    }
    pub const fn day(self) -> u8 {
        self.day
    }
}

impl fmt::Display for LocalDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for LocalDate {
    type Err = DecodeError;
    fn from_str(text: &str) -> Result<Self, DecodeError> {
        let parse = |bytes: &[u8]| match bytes {
            [year @ .., b'-', m1, m2, b'-', d1, d2] if year.len() == 4 => LocalDate::new(
                digits(year)? as u16,
                digits(&[*m1, *m2])? as u8,
                digits(&[*d1, *d2])? as u8,
            ),
            _ => None,
        };
        parse(text.as_bytes())
            .ok_or_else(|| DecodeError::invalid("not a date in the form yyyy-MM-dd"))
    }
}
text_codec!(LocalDate);

/// A time of day from 00:00 to 23:59, written `HH:mm`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalTime(u16);

impl LocalTime {
    /// `None` from 1440 on.
    pub fn from_minute_of_day(minute: u16) -> Option<Self> {
        (minute < 24 * 60).then_some(LocalTime(minute))
    }

    pub const fn minute_of_day(self) -> u16 {
        self.0
    }
}

impl fmt::Display for LocalTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}

impl FromStr for LocalTime {
    type Err = DecodeError;
    fn from_str(text: &str) -> Result<Self, DecodeError> {
        let parse = |bytes: &[u8]| match bytes {
            [h1, h2, b':', m1, m2] => {
                let (hour, minute) = (digits(&[*h1, *h2])?, digits(&[*m1, *m2])?);
                (hour < 24 && minute < 60).then_some(LocalTime((hour * 60 + minute) as u16))
            }
            _ => None,
        };
        parse(text.as_bytes()).ok_or_else(|| DecodeError::invalid("not a time in the form HH:mm"))
    }
}
text_codec!(LocalTime);

value_object! {
    /// Dates from `start` to `end`, both included. `end` before `start` is an empty range, not an error.
    LocalDateRange {
        start: LocalDate = "start",
        end: LocalDate = "end",
    }
}

/// ISO day of the week, stored as 1 (Monday) to 7 (Sunday).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    Monday = 1,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    pub const ALL: [Weekday; 7] = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];

    pub fn from_iso(number: i64) -> Option<Self> {
        Self::ALL.into_iter().find(|day| day.iso() == number)
    }

    pub const fn iso(self) -> i64 {
        self as i64
    }
}

impl JsonCodec for Weekday {
    fn to_json(&self) -> Json {
        Json::Int(self.iso())
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        Weekday::from_iso(i64::from_json(json)?)
            .ok_or_else(|| DecodeError::invalid("not a weekday from 1 to 7"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_times_are_strict() {
        for good in ["0001-01-01", "2028-02-29", "2000-02-29", "9999-12-31"] {
            assert_eq!(good.parse::<LocalDate>().unwrap().to_string(), good);
        }
        for bad in [
            "2026-02-29",
            "1900-02-29",
            "2026-13-01",
            "2026-04-31",
            "0000-01-01",
            "2026-1-01",
            "2026-01-00",
            "+026-01-01",
            "2026-01-01 ",
        ] {
            assert!(bad.parse::<LocalDate>().is_err(), "{bad}");
        }
        for good in ["00:00", "23:59"] {
            assert_eq!(good.parse::<LocalTime>().unwrap().to_string(), good);
        }
        for bad in ["24:00", "12:60", "8:00", "08:00:00", "0800", "+8:00"] {
            assert!(bad.parse::<LocalTime>().is_err(), "{bad}");
        }
    }

    #[test]
    fn instants_are_range_checked() {
        let read =
            |text: &str| Millis::from_json(&Json::parse(text.as_bytes()).unwrap()).map(Millis::get);
        assert_eq!(read("1791280800000.5"), Ok(1_791_280_800_001));
        assert_eq!(read("-1.5"), Ok(-2));
        assert_eq!(read("253402214399999"), Ok(Millis::MAX.get()));
        for bad in [
            "253402214400000",
            "-62135510400001",
            "1e300",
            "-1e300",
            "true",
            "\"1\"",
            "null",
            "9223372036854775807",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }
}
