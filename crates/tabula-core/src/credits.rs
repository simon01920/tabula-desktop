// SPDX-License-Identifier: MIT OR Apache-2.0
//! A course's credits: what a subject stores, the totals and the credit-weighted average, as on mobile
//! (docs/specs/DATA_MODEL.md §2).

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use crate::grades::sums;
use crate::model::{Database, Grade, Id, Subject, Timetable};

crate::value_object! {
    /// In hundredths, 7.5 credits = 750, and whether the student has earned them.
    #[derive(Copy, Eq)]
    SubjectCredits {
        hundredths: i64 = "hundredths",
        earned: bool = "earned",
    }
}

impl SubjectCredits {
    /// The valid hundredths: 0 to 60 credits.
    pub const RANGE: RangeInclusive<i64> = 0..=6000;
}

impl Subject {
    /// `None` without credits and for a number outside the range, which only damaged foreign data has.
    pub fn credits(&self) -> Option<SubjectCredits> {
        let hundredths = self.credits_hundredths;
        let hundredths = hundredths.filter(|credits| SubjectCredits::RANGE.contains(credits))?;
        Some(SubjectCredits {
            hundredths,
            earned: self.credits_earned == Some(true),
        })
    }

    /// Credits that are not earned are stored without the mark.
    pub fn set_credits(&mut self, credits: Option<SubjectCredits>) {
        self.credits_hundredths = credits.map(|credits| credits.hundredths);
        self.credits_earned = credits.filter(|credits| credits.earned).map(|_| true);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreditTotals {
    pub earned_hundredths: i64,
    pub total_hundredths: i64,
}

/// All live subjects of the timetable with credits, whatever the period; `None` when none has credits.
pub fn credit_totals(database: &Database, timetable_id: Id<Timetable>) -> Option<CreditTotals> {
    let subjects = database.subjects.iter();
    let own = subjects.filter(|item| !item.meta.is_deleted && item.timetable_id == timetable_id);
    own.filter_map(Subject::credits).fold(None, |sum, credits| {
        let sum = sum.unwrap_or(CreditTotals {
            earned_hundredths: 0,
            total_hundredths: 0,
        });
        Some(CreditTotals {
            earned_hundredths: sum.earned_hundredths
                + if credits.earned {
                    credits.hundredths
                } else {
                    0
                },
            total_hundredths: sum.total_hundredths + credits.hundredths,
        })
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeightedAverage {
    /// `None` when no subject with credits has a grade.
    pub average: Option<i64>,
    /// Subjects with grades but without credits (none or 0), which do not count.
    pub left_out: usize,
}

/// Sum of credits × unrounded subject mean over the sum of credits, rounded half up. `grades` are those of a
/// [`GradeSummary`](crate::grades::GradeSummary).
pub fn weighted_average<'a>(
    grades: impl IntoIterator<Item = &'a Grade>,
    subjects: &[Subject],
) -> WeightedAverage {
    let mut credits = BTreeMap::new();
    for subject in subjects {
        if let Some(own) = subject.credits() {
            credits.entry(subject.id).or_insert(own.hundredths);
        }
    }
    let (mut points, mut weight, mut left_out) = (0.0, 0, 0);
    // In the order of the IDs, each term computed in these steps: the mobile apps add the same doubles.
    for (subject, (own_points, own_weight, _)) in sums(grades) {
        match credits.get(&subject) {
            Some(&credits) if credits > 0 => {
                points += credits as f64 * own_points as f64 / own_weight as f64;
                weight += credits;
            }
            _ => left_out += 1,
        }
    }
    // The small extra keeps an exact half from ending just below, as in the plain average.
    let average = (points / weight as f64 + 0.5 + 1e-9).floor() as i64;
    WeightedAverage {
        average: (weight > 0).then_some(average),
        left_out,
    }
}
