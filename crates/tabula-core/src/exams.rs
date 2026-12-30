// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exam list: how many days are left, what comes next, exam periods, weeks and history.

use std::cmp::Reverse;

use crate::calendar::Calendar;
use crate::model::{
    BreakKind, CalendarBreak, Database, Exam, Id, LocalDate, LocalDateRange, LocalTime, Profile,
    Record, Timetable,
};

/// How close an exam is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExamUrgency {
    /// Before today, or completed.
    Past,
    Today,
    Tomorrow,
    /// In 2 or 3 days.
    Soon,
    /// In 4 to 7 days.
    ThisWeek,
    Later,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExamRow<'a> {
    pub exam: &'a Exam,
    /// Whole days on the calendar, negative after the exam.
    pub days_until: i64,
    pub urgency: ExamUrgency,
}

impl<'a> ExamRow<'a> {
    pub fn new(exam: &'a Exam, today: LocalDate) -> Self {
        let days_until = today.days_until(exam.date);
        let urgency = match days_until {
            _ if exam.completed_at.is_some() => ExamUrgency::Past,
            ..0 => ExamUrgency::Past,
            0 => ExamUrgency::Today,
            1 => ExamUrgency::Tomorrow,
            2..=3 => ExamUrgency::Soon,
            4..=7 => ExamUrgency::ThisWeek,
            _ => ExamUrgency::Later,
        };
        ExamRow {
            exam,
            days_until,
            urgency,
        }
    }
}

/// An exam period that has not ended.
#[derive(Clone, Debug, PartialEq)]
pub struct ExamPeriod<'a> {
    /// `None` for a derived period.
    pub source: Option<&'a CalendarBreak>,
    pub range: LocalDateRange,
    /// The upcoming exams in it, without [`ExamList::next`].
    pub exams: Vec<ExamRow<'a>>,
    /// Whether [`ExamList::next`] is in it too.
    pub has_next: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExamWeek<'a> {
    /// The first day of the user's week.
    pub start: LocalDate,
    pub exams: Vec<ExamRow<'a>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExamList<'a> {
    /// The next exam. It is in none of the lists below.
    pub next: Option<ExamRow<'a>>,
    /// By start; empty without upcoming exams.
    pub periods: Vec<ExamPeriod<'a>>,
    /// Upcoming exams outside of all periods.
    pub weeks: Vec<ExamWeek<'a>>,
    /// Completed exams and those before today, the latest first.
    pub history: Vec<ExamRow<'a>>,
}

/// The exams as seen on `today`. An exam is upcoming until the end of its day, unless it is completed.
///
/// Exams and exam periods of archived timetables are left out. To show those of an earlier year, pass its exams to
/// [`ExamRow::new`].
///
/// Exam periods are breaks of the kind [`BreakKind::ExamPeriod`]. If there is none, a university student with two or more
/// upcoming exams gets one derived period from the first to the last of them.
pub fn exam_list<'a>(
    database: &'a Database,
    calendar: &Calendar,
    today: LocalDate,
) -> ExamList<'a> {
    let archived = database.archived_timetables();
    let is_in_use = |id: Option<Id<Timetable>>| id.is_none_or(|id| !archived.contains(&id));
    let (mut upcoming, mut history): (Vec<&Exam>, Vec<&Exam>) = database
        .exams
        .iter()
        .filter(|exam| !exam.is_deleted() && is_in_use(exam.timetable_id))
        .partition(|exam| exam.completed_at.is_none() && exam.date >= today);
    // Exams without a time come at the end of their day.
    upcoming.sort_by(|a, b| {
        let key = |exam: &Exam| (exam.date, exam.start.is_none(), exam.start);
        (key(a), &a.title, a.id).cmp(&(key(b), &b.title, b.id))
    });
    history.sort_by_key(|exam| {
        Reverse((
            exam.date,
            exam.start.unwrap_or(LocalTime::MIDNIGHT),
            exam.id,
        ))
    });

    let mut periods = exam_periods(database, &upcoming, today, is_in_use);
    let mut weeks: Vec<ExamWeek> = Vec::new();
    for (index, exam) in upcoming.iter().enumerate() {
        let period = periods.iter_mut().find(|period| period.applies_to(exam));
        let row = ExamRow::new(exam, today);
        match (index, period) {
            (0, Some(period)) => period.has_next = true,
            (0, None) => {}
            (_, Some(period)) => period.exams.push(row),
            (_, None) => {
                let start = calendar.start_of_week(exam.date);
                match weeks.last_mut() {
                    Some(week) if week.start == start => week.exams.push(row),
                    _ => weeks.push(ExamWeek {
                        start,
                        exams: vec![row],
                    }),
                }
            }
        }
    }
    let row = |exam: &&'a Exam| ExamRow::new(exam, today);
    ExamList {
        next: upcoming.first().map(row),
        periods,
        weeks,
        history: history.iter().map(row).collect(),
    }
}

impl ExamPeriod<'_> {
    fn applies_to(&self, exam: &Exam) -> bool {
        let own = self.source.and_then(|source| source.timetable_id);
        self.range.contains(exam.date)
            && (own.is_none() || exam.timetable_id.is_none() || own == exam.timetable_id)
    }
}

fn exam_periods<'a>(
    database: &'a Database,
    upcoming: &[&Exam],
    today: LocalDate,
    is_in_use: impl Fn(Option<Id<Timetable>>) -> bool,
) -> Vec<ExamPeriod<'a>> {
    let (Some(first), Some(last)) = (upcoming.first(), upcoming.last()) else {
        return Vec::new();
    };
    let period = |source, range| ExamPeriod {
        source,
        range,
        exams: Vec::new(),
        has_next: false,
    };
    let is_period = |item: &&CalendarBreak| {
        !item.is_deleted()
            && item.kind == BreakKind::ExamPeriod
            && !item.range.is_empty()
            && item.range.end >= today
            && is_in_use(item.timetable_id)
    };
    let mut breaks: Vec<_> = database.breaks.iter().filter(is_period).collect();
    breaks.sort_by_key(|item| (item.range.start, item.range.end, item.id));
    if breaks.is_empty() && database.settings.profile == Profile::University && upcoming.len() >= 2
    {
        let range = LocalDateRange {
            start: first.date,
            end: last.date,
        };
        return vec![period(None, range)];
    }
    let stored = breaks.into_iter();
    stored
        .map(|item| period(Some(item), item.range.clone()))
        .collect()
}
