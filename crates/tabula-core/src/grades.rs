// SPDX-License-Identifier: MIT OR Apache-2.0
//! Weighted averages of grades, in hundredths like the grades themselves.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use crate::absences::current_term;
use crate::model::{Database, Grade, Id, LocalDate, LocalDateRange, Record, Subject, Timetable};

/// Which grades count. Chosen in the view, never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradePeriod {
    /// The term with today. Without one the school year counts, and [`GradeSummary::period`] says so.
    Term,
    SchoolYear,
    All,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubjectAverage {
    pub subject_id: Id<Subject>,
    pub average: i64,
    /// Grades in it, at least 1.
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GradeSummary<'a> {
    /// What was counted: [`GradePeriod::SchoolYear`] when a term was asked for and there is none today.
    pub period: GradePeriod,
    /// The dates of it, both included; `None` for all grades.
    pub range: Option<LocalDateRange>,
    /// The mean of the subjects' means before they are rounded; every subject counts the same.
    pub overall: Option<i64>,
    /// By subject ID; subjects without grades are left out.
    pub subjects: Vec<SubjectAverage>,
    /// The latest first.
    pub grades: Vec<&'a Grade>,
}

/// Foreign data can hold anything.
fn is_valid(grade: &Grade) -> bool {
    (0..=100_000).contains(&grade.value_hundredths)
        && (1..=10_000).contains(&grade.weight_hundredths)
}

/// Points, weight and number of the valid grades of each subject, in the order of the IDs.
pub(crate) fn sums<'a>(
    grades: impl IntoIterator<Item = &'a Grade>,
) -> BTreeMap<Id<Subject>, (i64, i64, usize)> {
    let mut sums: BTreeMap<_, (i64, i64, usize)> = BTreeMap::new();
    for grade in grades.into_iter().filter(|grade| is_valid(grade)) {
        let (points, weight, count) = sums.entry(grade.subject_id).or_default();
        *points += grade.value_hundredths * grade.weight_hundredths;
        *weight += grade.weight_hundredths;
        *count += 1;
    }
    sums
}

/// The grades of a timetable and their averages, rounded half up. Grades of deleted subjects and grades outside the
/// valid range (0 to 1000, weight 0.01 to 100) are left out.
pub fn grade_summary(
    database: &Database,
    timetable_id: Id<Timetable>,
    period: GradePeriod,
    today: LocalDate,
) -> GradeSummary<'_> {
    let term = || current_term(database, timetable_id, today);
    let school_year = || Some(LocalDateRange::school_year(today));
    let (period, range) = match period {
        GradePeriod::Term => match term() {
            Some(range) => (GradePeriod::Term, Some(range)),
            None => (GradePeriod::SchoolYear, school_year()),
        },
        GradePeriod::SchoolYear => (period, school_year()),
        GradePeriod::All => (period, None),
    };
    let subjects = database.subjects.iter().filter(|item| !item.is_deleted());
    let subjects: BTreeSet<_> = subjects.map(|subject| subject.id).collect();
    let counts = |grade: &&Grade| {
        !grade.is_deleted()
            && grade.timetable_id == timetable_id
            && subjects.contains(&grade.subject_id)
            && is_valid(grade)
            && range
                .as_ref()
                .is_none_or(|range| range.contains(grade.date))
    };
    let mut grades: Vec<_> = database.grades.iter().filter(counts).collect();
    grades.sort_by_key(|grade| (Reverse(grade.date), grade.id));

    let sums = sums(grades.iter().copied());
    // In the order of the IDs: the mobile apps add the same doubles in the same order.
    let means: f64 = sums
        .values()
        .map(|(points, weight, _)| *points as f64 / *weight as f64)
        .sum();
    // The small extra keeps an exact half, like 1/3 + 1/6, from ending just below.
    let overall = (means / sums.len() as f64 + 0.5 + 1e-9).floor() as i64;
    let average = |(subject_id, (points, weight, count))| SubjectAverage {
        subject_id,
        average: (2 * points + weight) / (2 * weight),
        count,
    };
    GradeSummary {
        period,
        range,
        overall: (!sums.is_empty()).then_some(overall),
        subjects: sums.into_iter().map(average).collect(),
        grades,
    }
}
