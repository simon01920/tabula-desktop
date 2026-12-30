// SPDX-License-Identifier: MIT OR Apache-2.0
//! From the slot of a lesson to its times on a date.

use super::{ConflictKind, LessonPeriods};
use crate::model::{LessonSlot, LocalTime, PeriodKind};

pub(super) use bells::Bells;

mod bells {
    use std::collections::{BTreeMap, HashMap};

    use crate::model::{BellSchedule, Id, Period, PeriodKind};

    /// A bell schedule with its periods in the order of the day.
    ///
    /// Everything that needs a walk through the periods is prepared once: a damaged file can have thousands of them, and
    /// thousands of lessons that ask. After [`Bells::new`] a period is only reached through [`Bells::period`].
    pub(in crate::schedule) struct Bells<'a> {
        pub id: Id<BellSchedule>,
        periods: Vec<&'a Period>,
        /// Of periods with the same ID the first.
        positions: HashMap<Id<Period>, usize>,
        /// Positions of the periods of each kind.
        of_kind: BTreeMap<&'a PeriodKind, Vec<usize>>,
        /// For each period, how many of its kind come before it.
        numbers: Vec<usize>,
    }

    impl<'a> Bells<'a> {
        pub fn new(schedule: &'a BellSchedule) -> Self {
            let mut periods: Vec<_> = schedule.periods.iter().collect();
            periods.sort_by_key(|period| (period.start, period.end, period.id));
            let mut positions = HashMap::new();
            let mut of_kind: BTreeMap<_, Vec<usize>> = BTreeMap::new();
            let mut numbers = Vec::new();
            for (position, period) in periods.iter().enumerate() {
                positions.entry(period.id).or_insert(position);
                let same_kind = of_kind.entry(&period.kind).or_default();
                numbers.push(same_kind.len());
                same_kind.push(position);
            }
            Bells {
                id: schedule.id,
                periods,
                positions,
                of_kind,
                numbers,
            }
        }

        pub fn position(&self, id: Id<Period>) -> Option<usize> {
            self.positions.get(&id).copied()
        }

        pub fn period(&self, position: usize) -> &'a Period {
            #[cfg(test)]
            READS.with(|reads| reads.set(reads.get() + 1));
            self.periods[position]
        }

        /// Positions of the periods of this kind, ascending.
        pub fn of_kind(&self, kind: &PeriodKind) -> &[usize] {
            self.of_kind.get(kind).map_or(&[], Vec::as_slice)
        }

        /// How many periods of its kind come before this one.
        pub fn number(&self, position: usize) -> usize {
            self.numbers[position]
        }
    }

    #[cfg(test)]
    thread_local! {
        /// How many periods were looked at.
        pub static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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
        let (other, position) = known
            .iter()
            .find_map(|other| Some((other, other.position(period_id)?)))?;
        let same_kind = bells.of_kind(&other.period(position).kind);
        same_kind.get(other.number(position)).copied()
    };
    let first = own.or_else(by_number).ok_or(missing)?;

    let wanted = usize::try_from(span.max(1)).unwrap_or(usize::MAX);
    let lessons = bells.of_kind(&PeriodKind::Lesson);
    let following = &lessons[lessons.partition_point(|position| *position <= first)..];
    let following = &following[..following.len().min(wanted - 1)];
    let start = bells.period(first);
    let end = bells.period(*following.last().unwrap_or(&first));
    if end.end <= start.start {
        return Err(ConflictKind::InvalidTimeRange);
    }
    Ok(Placed {
        start: start.start,
        end: end.end,
        periods: Some(LessonPeriods {
            id: start.id,
            label: start.label.clone(),
            number: (start.kind == PeriodKind::Lesson).then(|| bells.number(first) + 1),
            span: following.len() + 1,
        }),
        is_mapped: own.is_none(),
        is_shortened: following.len() + 1 < wanted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Object;
    use crate::model::{BellSchedule, EntityMeta, Hlc, Id, Period, Uuid};

    fn id(number: u32) -> Id<Period> {
        let mut bytes = [0; 16];
        bytes[..4].copy_from_slice(&number.to_be_bytes());
        Id::new(Uuid::from_bytes(bytes))
    }

    /// Schedules with 20,000 periods, 20,000 lessons and the longest span: each lesson looks at three periods at most.
    #[test]
    fn the_number_of_periods_does_not_multiply_the_work() {
        const COUNT: u32 = 20_000;
        let time = |minute| LocalTime::from_minute_of_day(minute).unwrap();
        let schedule = |first_id: u32| BellSchedule {
            id: Id::new(Uuid::from_bytes([1; 16])),
            meta: EntityMeta::created(Hlc::ZERO),
            timetable_id: Id::new(Uuid::from_bytes([2; 16])),
            name: String::new(),
            periods: (0..COUNT)
                .map(|number| Period {
                    id: id(first_id + number),
                    label: None,
                    start: time((number / 20) as u16),
                    end: time((number / 20) as u16 + 1),
                    kind: PeriodKind::Lesson,
                })
                .collect(),
            extra: Object::new(),
        };
        let (here, elsewhere) = (schedule(0), schedule(COUNT));
        let (here, elsewhere) = (Bells::new(&here), Bells::new(&elsewhere));
        bells::READS.set(0);
        for number in 0..COUNT {
            // Half of the periods are found here, half by their number.
            let period_id = id(number * 2);
            let span = i64::MAX;
            let slot = LessonSlot::Period { period_id, span };
            let placed = place(&slot, Some(&here), &[&here, &elsewhere])
                .ok()
                .unwrap();
            let position = number * 2 % COUNT;
            let periods = placed.periods.unwrap();
            assert_eq!(periods.number, Some(position as usize + 1));
            assert_eq!(periods.span, (COUNT - position) as usize);
            assert_eq!(placed.is_mapped, number * 2 >= COUNT);
        }
        let reads = bells::READS.get();
        assert!(reads <= 3 * COUNT as usize, "{reads}");
    }
}
