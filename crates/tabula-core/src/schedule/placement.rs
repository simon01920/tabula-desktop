// SPDX-License-Identifier: MIT OR Apache-2.0
//! From the slot of a lesson to its times on a date.

use super::{ConflictKind, LessonPeriods};
use crate::model::{BellSchedule, Id, LessonSlot, LocalTime, Period, PeriodKind};

/// A bell schedule with its periods in the order of the day.
pub(super) struct Bells<'a> {
    pub id: Id<BellSchedule>,
    periods: Vec<&'a Period>,
}

impl<'a> Bells<'a> {
    pub fn new(schedule: &'a BellSchedule) -> Self {
        let mut periods: Vec<_> = schedule.periods.iter().collect();
        periods.sort_by_key(|period| (period.start, period.end, period.id));
        Bells {
            id: schedule.id,
            periods,
        }
    }

    fn position(&self, id: Id<Period>) -> Option<usize> {
        self.periods.iter().position(|period| period.id == id)
    }

    /// Positions of the periods of this kind.
    fn of_kind(&self, kind: &PeriodKind) -> impl Iterator<Item = usize> {
        let periods = self.periods.iter().enumerate();
        periods
            .filter(move |(_, period)| period.kind == *kind)
            .map(|(position, _)| position)
    }

    /// The kind of a period and how many of that kind come before it.
    fn ordinal(&self, id: Id<Period>) -> Option<(&'a PeriodKind, usize)> {
        let position = self.position(id)?;
        let kind = &self.periods[position].kind;
        let before = self.of_kind(kind).take_while(|other| *other < position);
        Some((kind, before.count()))
    }
}

pub(super) struct Placed {
    pub start: LocalTime,
    pub end: LocalTime,
    pub periods: Option<LessonPeriods>,
    /// The period is another one with the same number.
    pub is_mapped: bool,
    pub is_shortened: bool,
}

/// Finds the times of `slot` in the bell schedule of the day.
///
/// A period that is missing there is looked up in `known`: the first schedule that has it gives its number among the
/// periods of its kind, and the period with that number is taken. A span counts lesson periods only and runs over the
/// breaks between them; it ends with the day.
pub(super) fn place(
    slot: &LessonSlot,
    bells: Option<&Bells>,
    known: &[&Bells],
) -> Result<Placed, ConflictKind> {
    let (period_id, span) = match slot {
        LessonSlot::Time { start, end } if end > start => {
            return Ok(Placed {
                start: *start,
                end: *end,
                periods: None,
                is_mapped: false,
                is_shortened: false,
            });
        }
        LessonSlot::Time { .. } => return Err(ConflictKind::InvalidTimeRange),
        LessonSlot::Period { period_id, span } => (*period_id, *span),
    };
    let missing = ConflictKind::PeriodNotInSchedule;
    let bells = bells.ok_or(missing)?;
    let own = bells.position(period_id);
    let by_number = || {
        let (kind, number) = known.iter().find_map(|other| other.ordinal(period_id))?;
        bells.of_kind(kind).nth(number)
    };
    let first = own.or_else(by_number).ok_or(missing)?;

    let wanted = usize::try_from(span.max(1)).unwrap_or(usize::MAX);
    let following: Vec<usize> = bells
        .of_kind(&PeriodKind::Lesson)
        .filter(|position| *position > first)
        .take(wanted - 1)
        .collect();
    let start = bells.periods[first];
    let end = bells.periods[*following.last().unwrap_or(&first)];
    if end.end <= start.start {
        return Err(ConflictKind::InvalidTimeRange);
    }
    let number = bells
        .of_kind(&PeriodKind::Lesson)
        .position(|position| position == first);
    Ok(Placed {
        start: start.start,
        end: end.end,
        periods: Some(LessonPeriods {
            id: start.id,
            label: start.label.clone(),
            number: number.map(|index| index + 1),
            span: following.len() + 1,
        }),
        is_mapped: own.is_none(),
        is_shortened: following.len() + 1 < wanted,
    })
}
