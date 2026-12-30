// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lessons at the same time, on a date and in the regular timetable.

use super::placement::place;
use super::{Conflict, ConflictKind, ResolvedLesson, Resolver};
use crate::model::{DayKey, Id, Lesson, LessonValidity, LocalDateRange, OccurrenceId, Rotation};

/// Longer cycles are not checked to their end. The apps allow 6 weeks; a damaged file can say anything.
const MAX_CYCLE_WEEKS: i64 = 1000;

/// Lessons of the regular timetable that overlap in time, week and validity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TemplateConflict {
    pub day_key: DayKey,
    /// `None` without a week cycle.
    pub cycle_week: Option<i64>,
    /// At least two, ascending. Each overlaps with another one, not necessarily with all.
    pub lessons: Vec<Id<Lesson>>,
}

/// The overlaps among the lessons of one date, given by start time. A lesson may start when another one ends.
pub(super) fn overlaps(lessons: &[ResolvedLesson]) -> Vec<Conflict> {
    let mut groups: Vec<Vec<OccurrenceId>> = Vec::new();
    let mut group_end = None;
    for lesson in lessons.iter().filter(|lesson| !lesson.is_cancelled()) {
        match groups.last_mut() {
            Some(group) if Some(lesson.start_time) < group_end => group.push(lesson.id),
            _ => {
                groups.push(vec![lesson.id]);
                group_end = None;
            }
        }
        group_end = group_end.max(Some(lesson.end_time));
    }
    groups.retain(|group| group.len() > 1);
    let conflict = |mut lessons: Vec<OccurrenceId>| {
        lessons.sort();
        let kind = ConflictKind::Overlap;
        Conflict { kind, lessons }
    };
    groups.into_iter().map(conflict).collect()
}

impl Resolver<'_> {
    /// Overlaps in the regular timetable, for its editor. Ascending by day, week and lessons. Lessons without valid
    /// times are left out; the dates on which they fall report them.
    pub fn template_conflicts(&self) -> Vec<TemplateConflict> {
        let weeks: Vec<Option<i64>> = match &self.timetable.rotation {
            Rotation::WeekCycle { cycle } => (1..=cycle.length.clamp(1, MAX_CYCLE_WEEKS))
                .map(Some)
                .collect(),
            _ => vec![None],
        };
        let mut conflicts = Vec::new();
        for (day_key, lessons) in &self.lessons {
            let default = self.default_bells();
            let bells = match day_key {
                DayKey::Weekday { weekday } => self.bells_on(*weekday),
                DayKey::CycleDay { .. } => default,
            };
            let known: Vec<_> = default.into_iter().chain(bells).collect();
            let mut placed: Vec<_> = lessons
                .iter()
                .filter_map(|lesson| Some((*lesson, place(&lesson.slot, bells, &known).ok()?)))
                .collect();
            placed.sort_by_key(|(_, times)| times.start);
            for week in &weeks {
                let running: Vec<_> = placed
                    .iter()
                    .filter(|(lesson, _)| self.runs_in_week(lesson, *week))
                    .collect();
                // Each lesson carries the number of its group; joining two groups renumbers one of them.
                let mut groups: Vec<usize> = (0..running.len()).collect();
                for (index, (lesson, times)) in running.iter().enumerate() {
                    let rest = running.iter().enumerate().skip(index + 1);
                    for (other, (other_lesson, _)) in
                        rest.take_while(|(_, (_, later))| later.start < times.end)
                    {
                        let (from, to) = (groups[other], groups[index]);
                        if from != to && self.can_meet(&lesson.validity, &other_lesson.validity) {
                            groups
                                .iter_mut()
                                .filter(|group| **group == from)
                                .for_each(|group| *group = to);
                        }
                    }
                }
                for group in 0..running.len() {
                    let members = running
                        .iter()
                        .zip(&groups)
                        .filter(|(_, own)| **own == group);
                    let mut lessons: Vec<_> = members.map(|((lesson, _), _)| lesson.id).collect();
                    if lessons.len() > 1 {
                        lessons.sort();
                        conflicts.push(TemplateConflict {
                            day_key: day_key.clone(),
                            cycle_week: *week,
                            lessons,
                        });
                    }
                }
            }
        }
        conflicts.sort();
        conflicts
    }

    /// Whether there is a date on which both are valid.
    fn can_meet(&self, a: &LessonValidity, b: &LessonValidity) -> bool {
        // `None` = every date.
        let ranges = |validity: &LessonValidity| -> Option<Vec<LocalDateRange>> {
            match validity {
                LessonValidity::Always => None,
                LessonValidity::Unknown(_) => Some(Vec::new()),
                LessonValidity::Range { range } => Some(vec![range.clone()]),
                LessonValidity::Terms { term_ids } => {
                    let terms = term_ids.iter().filter_map(|id| self.terms.get(id));
                    Some(terms.map(|term| term.range.clone()).collect())
                }
            }
        };
        match (ranges(a), ranges(b)) {
            (None, None) => true,
            (Some(only), None) | (None, Some(only)) => only.iter().any(|range| !range.is_empty()),
            (Some(a), Some(b)) => a.iter().any(|a| b.iter().any(|b| a.overlaps(b))),
        }
    }
}
