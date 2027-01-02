// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finds the weekly pattern in lessons on their dates, and writes it as a timetable that has exactly them.
//!
//! The dates of one lesson become ranges. A range skips a week only when that day is in a break, and a break covers only days
//! without any lesson in the file. So nothing appears that the file does not have, and nothing is lost.

use std::collections::{BTreeMap, BTreeSet};

use super::{ImportedLesson, ImportedSubject, ImportedTimetable, MAX_BREAKS, Occurrence};
use crate::model::{
    Color, LessonField, LessonType, LocalDate, LocalDateRange, LocalTime, Rotation, WeekCycle,
    WeekCycleAnchor, WeekParityPolicy, Weekday,
};
use crate::schedule::cycle_week;

/// The "classic" palette of the mobile apps, in its order.
const COLORS: [(&str, u32); 12] = [
    ("red", 0xE53935),
    ("orange", 0xFB8C00),
    ("yellow", 0xFDD835),
    ("green", 0x43A047),
    ("teal", 0x00897B),
    ("cyan", 0x00ACC1),
    ("blue", 0x1E88E5),
    ("indigo", 0x3949AB),
    ("purple", 0x8E24AA),
    ("pink", 0xD81B60),
    ("brown", 0x6D4C41),
    ("gray", 0x757575),
];

#[derive(Clone, PartialEq)]
struct Slot {
    weekday: Weekday,
    start: LocalTime,
    end: LocalTime,
    subject: usize,
    lesson_type: Option<LessonType>,
    room: Option<String>,
}

struct Plan {
    rotation: Rotation,
    /// Slot, dates and the week of the cycle.
    runs: Vec<(usize, LocalDateRange, Option<i64>)>,
    breaks: Vec<LocalDateRange>,
}

/// A lesson of every week, and its dates.
type Group = (Slot, Vec<LocalDate>);

/// `occurrences` ascending. Without any it is an empty timetable with the usual length of a lesson.
pub(super) fn timetable(
    occurrences: &[Occurrence],
    name: &str,
    break_name: &str,
) -> ImportedTimetable {
    let mut timetable = ImportedTimetable {
        name: name.to_owned(),
        enabled_days: Weekday::ALL[..5].iter().copied().collect(),
        rotation: Rotation::None,
        default_minutes: 45,
        fields: BTreeSet::new(),
        subjects: Vec::new(),
        lessons: Vec::new(),
        breaks: Vec::new(),
        exams: Vec::new(),
    };
    let Some(first) = occurrences.first().map(|item| item.date) else {
        return timetable;
    };

    let mut subjects: BTreeMap<&str, usize> = BTreeMap::new();
    let mut places: BTreeMap<_, usize> = BTreeMap::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut lengths: BTreeMap<u16, usize> = BTreeMap::new();
    for item in occurrences {
        let subject = *subjects.entry(&item.subject).or_insert_with(|| {
            let (key, rgb) = COLORS[timetable.subjects.len() % COLORS.len()];
            let [_, red, green, blue] = rgb.to_be_bytes();
            timetable.subjects.push(ImportedSubject {
                name: item.subject.clone(),
                color: Color {
                    red,
                    green,
                    blue,
                    alpha: 255,
                },
                color_key: format!("palette.classic.color.{key}"),
            });
            timetable.subjects.len() - 1
        });
        let weekday = item.date.weekday();
        let key = (
            weekday,
            item.start,
            item.end,
            subject,
            &item.lesson_type,
            &item.room,
        );
        let place = *places.entry(key).or_insert_with(|| {
            let slot = Slot {
                weekday,
                start: item.start,
                end: item.end,
                subject,
                lesson_type: item.lesson_type.clone(),
                room: item.room.clone(),
            };
            groups.push((slot, Vec::new()));
            groups.len() - 1
        });
        groups[place].1.push(item.date);
        let minutes = item.end.minute_of_day() - item.start.minute_of_day();
        *lengths.entry(minutes).or_default() += 1;
    }

    let school_days: BTreeSet<_> = occurrences.iter().map(|item| item.date).collect();
    let cost = |plan: &Plan| plan.runs.len() + plan.breaks.len();
    let mut best = plan(&groups, &school_days, Rotation::None);
    // Odd and even weeks by the printed number, or strictly every second week: they differ after a year with 53 weeks.
    let every_second = |anchor| Rotation::WeekCycle {
        cycle: WeekCycle {
            length: 2,
            anchor,
            labels: None,
        },
    };
    let parity = every_second(WeekCycleAnchor::IsoWeekParity {
        policy: WeekParityPolicy::Strict,
        offset: 0,
    });
    let reference = every_second(WeekCycleAnchor::ReferenceWeek {
        date: first,
        cycle_week: cycle_week(&parity, first).unwrap_or(1),
    });
    for rotation in [parity, reference] {
        let is_alternating = |(_, dates): &Group| {
            let mut weeks = dates.iter().map(|date| cycle_week(&rotation, *date));
            let first = weeks.next();
            dates.len() >= 3 && weeks.all(|week| Some(week) == first)
        };
        if groups.iter().any(is_alternating) {
            let other = plan(&groups, &school_days, rotation);
            if cost(&other) < cost(&best) {
                best = other;
            }
        }
    }

    best.runs.sort_by_key(|(slot, range, _)| {
        let slot = &groups[*slot].0;
        (
            slot.weekday,
            slot.start,
            slot.end,
            range.start,
            slot.subject,
        )
    });
    let lesson = |(slot, range, cycle_week): (usize, LocalDateRange, Option<i64>)| {
        let slot = groups[slot].0.clone();
        ImportedLesson {
            subject: slot.subject,
            weekday: slot.weekday,
            cycle_week,
            start: slot.start,
            end: slot.end,
            range,
            room: slot.room,
            lesson_type: slot.lesson_type,
        }
    };
    timetable.lessons = best.runs.into_iter().map(lesson).collect();
    timetable.rotation = best.rotation;
    let named = |range| (break_name.to_owned(), range);
    timetable.breaks = best.breaks.into_iter().map(named).collect();
    // The most frequent length, of several the shortest.
    let usual = lengths.iter().rev().max_by_key(|(_, count)| **count);
    timetable.default_minutes = usual.map_or(45, |(minutes, _)| i64::from(*minutes));
    for (slot, _) in &groups {
        timetable.enabled_days.insert(slot.weekday);
        if slot.room.is_some() {
            timetable.fields.insert(LessonField::Room);
        }
        if slot.lesson_type.is_some() {
            timetable.fields.insert(LessonField::LessonType);
        }
    }
    timetable
}

/// The same weekday in the weeks after `from` and before `to`.
fn weeks_between(from: LocalDate, to: LocalDate) -> impl Iterator<Item = LocalDate> {
    let weeks = from.days_until(to) / 7;
    (1..weeks).map(move |week| from.add_days(week * 7))
}

fn plan(groups: &[Group], school_days: &BTreeSet<LocalDate>, rotation: Rotation) -> Plan {
    let week_of = |date: LocalDate| cycle_week(&rotation, date);

    // Days on which a regular lesson is missing and nothing else takes place.
    let mut missing = BTreeSet::new();
    for (_, dates) in groups.iter().filter(|(_, dates)| dates.len() >= 3) {
        let (first, last) = (dates[0], dates[dates.len() - 1]);
        let weeks: BTreeSet<_> = dates.iter().map(|date| week_of(*date)).collect();
        let between = weeks_between(first, last);
        let expected = [first].into_iter().chain(between).chain([last]);
        let is_expected = |date: &LocalDate| weeks.len() > 1 || weeks.contains(&week_of(*date));
        let expected: Vec<_> = expected.filter(is_expected).collect();
        // A few scattered dates are no weekly lesson.
        if dates.len() * 3 > expected.len() * 2 {
            missing.extend(
                expected
                    .into_iter()
                    .filter(|date| !school_days.contains(date)),
            );
        }
    }
    let mut breaks: Vec<LocalDateRange> = Vec::new();
    for day in missing {
        match breaks.last_mut() {
            Some(last)
                if last.end.days_until(day) <= 7
                    && school_days.range(last.end..=day).next().is_none() =>
            {
                last.end = day;
            }
            _ => breaks.push(LocalDateRange {
                start: day,
                end: day,
            }),
        }
    }
    breaks.truncate(MAX_BREAKS);
    let is_free = |date: LocalDate| {
        let after = breaks.partition_point(|range| range.start <= date);
        after > 0 && breaks[after - 1].contains(date)
    };

    let mut runs = Vec::new();
    for (slot, (_, dates)) in groups.iter().enumerate() {
        // The last date of a run: every week in between has the lesson, is in a break or not in this week of the cycle.
        let reach = |first: usize, week: Option<i64>| {
            let is_other = |date| week.is_some() && week_of(date) != week;
            let mut last = first;
            while let Some(next) = dates.get(last + 1) {
                let mut skipped = weeks_between(dates[last], *next);
                if is_other(*next) || !skipped.all(|date| is_free(date) || is_other(date)) {
                    break;
                }
                last += 1;
            }
            last
        };
        let mut first = 0;
        while first < dates.len() {
            let week = week_of(dates[first]);
            let every = reach(first, None);
            let alternating = if week.is_some() {
                reach(first, week)
            } else {
                first
            };
            let last = every.max(alternating);
            let range = LocalDateRange {
                start: dates[first],
                end: dates[last],
            };
            runs.push((slot, range, week.filter(|_| alternating > every)));
            first = last + 1;
        }
    }
    Plan {
        rotation,
        runs,
        breaks,
    }
}
