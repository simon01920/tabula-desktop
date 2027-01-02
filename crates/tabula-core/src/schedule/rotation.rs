// SPDX-License-Identifier: MIT OR Apache-2.0
//! The place of a date in an A/B week or a day cycle. Changes of single days never shift it.

use std::collections::BTreeSet;

use crate::model::{
    DayCycle, DayKey, LocalDate, LocalDateRange, Rotation, Timetable, WeekCycle, WeekCycleAnchor,
    WeekParityPolicy, Weekday,
};

pub(super) struct RotationCalendar<'a> {
    rotation: &'a Rotation,
    week_start: Weekday,
    /// Breaks that stop a day cycle, as days since 1970, both ends included; ascending and apart from each other.
    pauses: Vec<(i64, i64)>,
}

impl<'a> RotationCalendar<'a> {
    pub fn new<'b>(
        timetable: &'a Timetable,
        breaks: impl Iterator<Item = &'b LocalDateRange>,
    ) -> Self {
        let mut pauses: Vec<(i64, i64)> = Vec::new();
        if let Rotation::DayCycle { cycle } = &timetable.rotation
            && cycle.skips_breaks
        {
            let mut days: Vec<_> = breaks
                .filter(|range| !range.is_empty())
                .map(|range| (range.start.days_since_epoch(), range.end.days_since_epoch()))
                .collect();
            days.sort_unstable();
            for (start, end) in days {
                match pauses.last_mut() {
                    Some(last) if start <= last.1 => last.1 = last.1.max(end),
                    _ => pauses.push((start, end)),
                }
            }
        }
        RotationCalendar {
            rotation: &timetable.rotation,
            week_start: timetable.rotation_week_start,
            pauses,
        }
    }

    pub fn cycle_week(&self, date: LocalDate) -> Option<i64> {
        let Rotation::WeekCycle { cycle } = self.rotation else {
            return None;
        };
        let length = cycle.length.max(1);
        let week = date.start_of_week(self.week_start);
        Some(match &cycle.anchor {
            WeekCycleAnchor::ReferenceWeek { date, cycle_week } => {
                let weeks = date.start_of_week(self.week_start).days_until(week) / 7;
                number_after(*cycle_week, weeks, length)
            }
            WeekCycleAnchor::IsoWeekParity { policy, offset } => {
                let first = number_after(1, *offset, length);
                number_after(first, iso_index(date, week, policy), length)
            }
        })
    }

    /// `None` on days that do not count: no school day of the cycle, or a break that stops it.
    pub fn cycle_day(&self, date: LocalDate) -> Option<i64> {
        let Rotation::DayCycle { cycle } = self.rotation else {
            return None;
        };
        let day = date.days_since_epoch();
        let is_paused = self
            .pauses
            .iter()
            .any(|(start, end)| (*start..=*end).contains(&day));
        if cycle.length < 1 || is_paused || !cycle.school_days.contains(&date.weekday()) {
            return None;
        }
        // The anchor's number belongs to the first counting day from the anchor on.
        let anchor = cycle.anchor_date.days_since_epoch();
        let steps = if day >= anchor {
            self.counted_days(cycle, anchor, day) - 1
        } else {
            -self.counted_days(cycle, day, anchor - 1)
        };
        Some(number_after(cycle.anchor_index, steps, cycle.length))
    }

    /// Days from `first` to `last`, both included, that move the cycle on.
    fn counted_days(&self, cycle: &DayCycle, first: i64, last: i64) -> i64 {
        let days = &cycle.school_days;
        let paused = self
            .pauses
            .iter()
            .map(|(start, end)| school_days_between(days, (*start).max(first), (*end).min(last)));
        school_days_between(days, first, last) - paused.sum::<i64>()
    }

    /// The day of the timetable, whatever breaks and enabled days say.
    pub fn day_key(&self, date: LocalDate) -> Option<DayKey> {
        match self.rotation {
            Rotation::None | Rotation::WeekCycle { .. } => Some(DayKey::Weekday {
                weekday: date.weekday(),
            }),
            Rotation::DayCycle { .. } => {
                self.cycle_day(date).map(|index| DayKey::CycleDay { index })
            }
        }
    }

    /// The user's name for the cycle week or day.
    pub fn label(&self, day_key: Option<&DayKey>, cycle_week: Option<i64>) -> Option<String> {
        let (labels, number) = match (self.rotation, day_key) {
            (
                Rotation::WeekCycle {
                    cycle: WeekCycle { labels, .. },
                },
                _,
            ) => (labels, cycle_week?),
            (
                Rotation::DayCycle {
                    cycle: DayCycle { labels, .. },
                },
                Some(DayKey::CycleDay { index }),
            ) => (labels, *index),
            _ => return None,
        };
        let position = usize::try_from(number.checked_sub(1)?).ok()?;
        labels.as_ref()?.get(position).cloned()
    }

    pub fn has_kind(&self, day: &DayKey) -> bool {
        matches!(day, DayKey::CycleDay { .. }) == matches!(self.rotation, Rotation::DayCycle { .. })
    }
}

/// The week of an A/B rotation with weeks from Monday; `None` for another rotation.
pub(crate) fn cycle_week(rotation: &Rotation, date: LocalDate) -> Option<i64> {
    let calendar = RotationCalendar {
        rotation,
        week_start: Weekday::Monday,
        pauses: Vec::new(),
    };
    calendar.cycle_week(date)
}

/// The number, from 1 to `length`, that comes `steps` after `number`. Stored numbers can be anything, so the sum is
/// made with more bits.
fn number_after(number: i64, steps: i64, length: i64) -> i64 {
    let index = i128::from(number) - 1 + i128::from(steps);
    // Below `length`, which is an i64.
    index.rem_euclid(i128::from(length)) as i64 + 1
}

/// The number of the week in the sequence of ISO weeks, from 0. `week` is the first day of the user's week with `date`.
fn iso_index(date: LocalDate, week: LocalDate, policy: &WeekParityPolicy) -> i64 {
    // The middle day decides, so that a week from Sunday to Saturday lies in one ISO week.
    let monday = date
        .add_days(3 - week.days_until(date))
        .start_of_week(Weekday::Monday);
    let printed = |monday: LocalDate| i64::from(monday.iso_week().1) - 1;
    if *policy != WeekParityPolicy::Continuous {
        return printed(monday);
    }
    // Counted on from the week with 1 September, so that week 53 and week 1 differ.
    let september = |year| LocalDate::new(year, 9, 1).map(|day| day.start_of_week(Weekday::Monday));
    let start = september(monday.year())
        .filter(|start| *start <= monday)
        .or_else(|| september(monday.year() - 1));
    match start {
        Some(start) => printed(start) + start.days_until(monday) / 7,
        None => printed(monday),
    }
}

/// The number of `days` from `first` to `last`, both included, as days since 1970.
fn school_days_between(days: &BTreeSet<Weekday>, first: i64, last: i64) -> i64 {
    let total = last - first + 1;
    if total <= 0 {
        return 0;
    }
    let start = Weekday::Thursday.plus(first);
    let rest = (0..total % 7).filter(|day| days.contains(&start.plus(*day)));
    total / 7 * days.len() as i64 + rest.count() as i64
}
