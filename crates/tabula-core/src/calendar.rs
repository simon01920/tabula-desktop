// SPDX-License-Identifier: MIT OR Apache-2.0
//! Wall-clock times and instants. Instants are milliseconds since 1970, everywhere in this crate.

use std::fmt;
use std::sync::Arc;

use crate::model::{LocalDate, LocalTime, Weekday};

const DAY: i64 = 86_400;

/// A time zone and the user's first day of the week.
///
/// The crate has no time-zone data. The caller passes the rules as a function from an instant, in **seconds** since
/// 1970, to the offset from UTC in seconds, for example from a crate with the IANA database. Which zone it is, is the
/// caller's choice too: [`TimeZoneMode::Fixed`](crate::TimeZoneMode) names one, and a name the caller does not know
/// means the zone of the device.
#[derive(Clone)]
pub struct Calendar {
    offset: Arc<dyn Fn(i64) -> i32 + Send + Sync>,
    /// For the weeks a user sees. A/B weeks have their own in the timetable.
    pub first_weekday: Weekday,
}

impl fmt::Debug for Calendar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Calendar")
            .field("first_weekday", &self.first_weekday)
            .finish_non_exhaustive()
    }
}

impl Calendar {
    pub fn new(
        offset: impl Fn(i64) -> i32 + Send + Sync + 'static,
        first_weekday: Weekday,
    ) -> Self {
        Calendar {
            offset: Arc::new(offset),
            first_weekday,
        }
    }

    /// Seconds from UTC at an instant.
    pub(crate) fn offset(&self, instant: i64) -> i32 {
        (self.offset)(instant.div_euclid(1000))
    }

    /// The instant of a wall-clock time. A time that a clock change skips moves forward by the length of the gap; of a
    /// time that occurs twice the first is meant.
    pub fn instant(&self, date: LocalDate, time: LocalTime) -> i64 {
        self.instants(date, time).0
    }

    /// The first and the last instant with this wall-clock time; equal except where a clock change repeats it.
    pub(crate) fn instants(&self, date: LocalDate, time: LocalTime) -> (i64, i64) {
        let local = date.days_since_epoch() * DAY + i64::from(time.minute_of_day()) * 60;
        let offset = |seconds: i64| i64::from((self.offset)(seconds));
        // No zone changes twice within four days, so these are the offsets on both sides of a change.
        let (before, after) = (offset(local - 2 * DAY), offset(local + 2 * DAY));
        // Clocks set back repeat the times between the two instants, clocks set forward skip them. Reading a skipped
        // time with the old offset moves it past the gap.
        let (early, late) = (local - before, local - after);
        let (first, last) = match (offset(early) == before, offset(late) == after) {
            (false, true) => (late, late),
            (true, true) => (early, late),
            _ => (early, early),
        };
        (first * 1000, last * 1000)
    }

    /// The wall-clock date and time of an instant, seconds cut off. Stops at the first and last minute of the years 1
    /// to 9999.
    pub fn local(&self, instant: i64) -> (LocalDate, LocalTime) {
        let seconds = instant.div_euclid(1000);
        let local = seconds + i64::from((self.offset)(seconds));
        let days = local.div_euclid(DAY);
        let minute = (local.rem_euclid(DAY) / 60) as u16;
        let at = |minute| LocalTime::from_minute_of_day(minute).unwrap_or(LocalTime::MIDNIGHT);
        match LocalDate::from_days_since_epoch(days) {
            Some(date) => (date, at(minute)),
            None if days < 0 => (LocalDate::MIN, LocalTime::MIDNIGHT),
            None => (LocalDate::MAX, at(24 * 60 - 1)),
        }
    }

    /// The first instant of a date: midnight, or the end of the gap when a clock change skips it. Also the moment when
    /// the app has to move on to a new "today".
    pub fn start_of_day(&self, date: LocalDate) -> i64 {
        self.instant(date, LocalTime::MIDNIGHT)
    }

    /// The first day of the user's week with this date.
    pub fn start_of_week(&self, date: LocalDate) -> LocalDate {
        date.start_of_week(self.first_weekday)
    }
}
