// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bell schedules: the times of the periods, edited as one form for a timetable.

use std::collections::{BTreeMap, BTreeSet};

use super::{EditError, Editing, Problem, clean, no_meta, take_changes};
use crate::model::{
    BellSchedule, Database, Entity, Id, LocalTime, OverrideChange, Period, PeriodKind, Record,
    ScheduleOverride, TimeStructure, Timetable, Uuid, Weekday,
};

#[derive(Clone, Debug, PartialEq)]
pub struct BellForm {
    pub id: Id<BellSchedule>,
    pub name: String,
    /// A copy of another schedule keeps the IDs of its periods, so that lessons find their period in both.
    pub periods: Vec<Period>,
    /// The weekdays that use this schedule. None for the usual one, which has all other days, and for one that is only
    /// used by day changes.
    pub weekdays: BTreeSet<Weekday>,
}

/// All bell schedules of a timetable. Keep the form as it was opened for [`save_bells`].
#[derive(Clone, Debug, PartialEq)]
pub struct BellsForm {
    pub usual: BellForm,
    pub others: Vec<BellForm>,
}

impl BellsForm {
    /// The schedules by their first weekday, then those without one by name. `None` when the timetable has no usual
    /// schedule, as with free times.
    pub fn of(database: &Database, timetable: &Timetable) -> Option<Self> {
        let TimeStructure::BellSchedule {
            default_id,
            per_weekday,
        } = &timetable.time_structure
        else {
            return None;
        };
        let schedules = database.bell_schedules.iter();
        let own = schedules.filter(|item| !item.is_deleted() && item.timetable_id == timetable.id);
        let mut forms: Vec<_> = own
            .map(|item| BellForm {
                id: item.id,
                name: item.name.clone(),
                periods: item.periods.clone(),
                weekdays: per_weekday
                    .iter()
                    .filter(|(_, id)| **id == item.id && item.id != *default_id)
                    .map(|(day, _)| *day)
                    .collect(),
            })
            .collect();
        let usual = forms.iter().position(|form| form.id == *default_id)?;
        let usual = forms.remove(usual);
        forms.sort_by(|a, b| {
            let key = |form: &BellForm| (form.weekdays.is_empty(), form.weekdays.first().copied());
            key(a)
                .cmp(&key(b))
                .then_with(|| (&a.name, a.id).cmp(&(&b.name, b.id)))
        });
        Some(BellsForm {
            usual,
            others: forms,
        })
    }

    fn all(&self) -> impl Iterator<Item = &BellForm> {
        std::iter::once(&self.usual).chain(&self.others)
    }

    fn time_structure(&self) -> TimeStructure {
        let days = |form: &BellForm| {
            let id = form.id;
            form.weekdays.clone().into_iter().map(move |day| (day, id))
        };
        TimeStructure::BellSchedule {
            default_id: self.usual.id,
            per_weekday: self.others.iter().flat_map(days).collect(),
        }
    }
}

/// How often lessons and day changes name each period. A period in use cannot be deleted.
pub fn period_usage(database: &Database, timetable: Id<Timetable>) -> BTreeMap<Id<Period>, usize> {
    super::validation::period_usage(database, timetable)
}

/// Saves the form: a new schedule is created, a missing one is deleted. Without an opened form the timetable had free
/// times and gets bell schedules now. Periods may overlap; that is a warning.
pub fn save_bells(
    edit: &mut Editing,
    timetable_id: Id<Timetable>,
    opened: Option<&BellsForm>,
    form: &BellsForm,
) -> Result<(), EditError> {
    edit.whole(|edit| {
        let mut timetable = edit.get(timetable_id)?;
        let mut problems = Vec::new();
        for item in form.all() {
            if clean(&item.name).is_none() {
                problems.push((item.id.uuid(), Problem::NameMissing));
            }
            let wrong = item
                .periods
                .iter()
                .filter(|period| period.end <= period.start);
            problems.extend(wrong.map(|period| (period.id.uuid(), Problem::EndNotAfterStart)));
        }
        let mut kinds = form.usual.periods.iter().map(|period| &period.kind);
        if !kinds.any(|kind| *kind == PeriodKind::Lesson) {
            problems.push((form.usual.id.uuid(), Problem::LessonPeriodMissing));
        }
        if !problems.is_empty() {
            return Err(EditError::InvalidItems(problems));
        }

        let usage = period_usage(&edit.database, timetable_id);
        let find = |form: &BellsForm, id| form.all().find(|item| item.id == id).cloned();
        let mut removed = Vec::new();
        for before in opened.into_iter().flat_map(BellsForm::all) {
            let Some(after) = find(form, before.id) else {
                if edit.get(before.id).is_err() {
                    continue;
                }
                let uses = |item: &ScheduleOverride| {
                    let id = before.id;
                    item.change
                        == OverrideChange::UseBellSchedule {
                            bell_schedule_id: id,
                        }
                };
                refuse_used::<BellSchedule>(before.id.uuid(), edit.live(uses).len())?;
                removed.push(before.id);
                continue;
            };
            for period in &before.periods {
                if !after.periods.iter().any(|other| other.id == period.id) {
                    let count = usage.get(&period.id).copied().unwrap_or(0);
                    refuse_used::<BellSchedule>(period.id.uuid(), count)?;
                }
            }
        }

        for item in form.all() {
            let before = opened.and_then(|opened| find(opened, item.id));
            let before = before.as_ref();
            // Another device may have deleted what the user did not touch.
            if before == Some(item) {
                continue;
            }
            let mut periods = item.periods.clone();
            periods.sort_by_key(|period| (period.start, period.end, period.id));
            let new = BellSchedule {
                id: item.id,
                meta: no_meta(),
                timetable_id,
                name: String::new(),
                periods: Vec::new(),
                extra: Default::default(),
            };
            let mut schedule = edit.target(item.id, before.is_none(), new)?;
            take_changes!(item, before => schedule {
                name: clean(&item.name).unwrap_or_default(),
                periods: periods,
            });
            edit.put(&schedule)?;
        }
        let mut structure = form.time_structure();
        if opened.is_none_or(|opened| opened.time_structure() != structure) {
            if let TimeStructure::BellSchedule { per_weekday, .. } = &mut structure {
                per_weekday.retain(|_, id| edit.get(*id).is_ok());
            }
            timetable.time_structure = structure;
            edit.put(&timetable)?;
        }
        for id in removed {
            edit.delete(id)?;
        }
        Ok(())
    })
}

fn refuse_used<E: Entity>(id: Uuid, count: usize) -> Result<(), EditError> {
    let entity = E::TYPE;
    match count {
        0 => Ok(()),
        _ => Err(EditError::InUse { entity, id, count }),
    }
}

/// A regular school day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BellTemplate {
    pub first_start: LocalTime,
    pub lesson_minutes: u16,
    /// The break after each lesson. The last one repeats; none = no breaks.
    pub break_minutes: Vec<u16>,
    pub lessons: usize,
}

impl BellTemplate {
    /// Eight lessons of 45 minutes from 8:00, with a long break after the second.
    pub fn secondary_school() -> Self {
        BellTemplate {
            first_start: LocalTime::from_minute_of_day(8 * 60).unwrap_or(LocalTime::MIDNIGHT),
            lesson_minutes: 45,
            break_minutes: vec![10, 20, 10],
            lessons: 8,
        }
    }

    /// Start and end of the lessons. Those that would end after midnight are left out.
    pub fn times(&self) -> Vec<(LocalTime, LocalTime)> {
        let mut times = Vec::new();
        let mut start = Some(self.first_start);
        let later = |time: LocalTime, minutes: u16| {
            let minute = time.minute_of_day().checked_add(minutes)?;
            LocalTime::from_minute_of_day(minute)
        };
        while let Some(from) =
            start.filter(|_| self.lesson_minutes > 0 && times.len() < self.lessons)
        {
            let Some(end) = later(from, self.lesson_minutes) else {
                break;
            };
            let breaks = &self.break_minutes;
            let pause = breaks.get(times.len()).or(breaks.last());
            times.push((from, end));
            start = later(end, pause.copied().unwrap_or(0));
        }
        times
    }

    /// New periods by this template.
    pub fn periods(&self, new_id: impl FnMut() -> Uuid) -> Vec<Period> {
        self.regenerate(&[], &BTreeSet::new(), new_id)
    }

    /// Gives a schedule the times of this template. The lesson periods keep their IDs and labels in order, so lessons stay
    /// in "period 3". Breaks go, and so do lesson periods that are too many, unless `in_use` has them.
    pub fn regenerate(
        &self,
        periods: &[Period],
        in_use: &BTreeSet<Id<Period>>,
        mut new_id: impl FnMut() -> Uuid,
    ) -> Vec<Period> {
        let mut old: Vec<_> = periods.iter().collect();
        old.sort_by_key(|period| (period.start, period.end, period.id));
        let is_lesson = |period: &&&Period| period.kind == PeriodKind::Lesson;
        let mut lessons = old.iter().filter(is_lesson);
        let mut result = Vec::new();
        for (start, end) in self.times() {
            let same = lessons.next();
            result.push(Period {
                id: same.map_or_else(|| Id::new(new_id()), |same| same.id),
                label: same.and_then(|same| same.label.clone()),
                start,
                end,
                kind: PeriodKind::Lesson,
            });
        }
        let is_left = |period: &&Period| !result.iter().any(|new| new.id == period.id);
        let left = old.into_iter().filter(|period| in_use.contains(&period.id));
        let left: Vec<_> = left.filter(is_left).cloned().collect();
        result.extend(left);
        result
    }
}
