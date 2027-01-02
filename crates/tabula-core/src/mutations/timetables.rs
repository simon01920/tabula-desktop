// SPDX-License-Identifier: MIT OR Apache-2.0
//! Timetables: their settings, and the list of them with archive, copies and deletion.

use std::collections::{BTreeSet, HashMap, HashSet};

use super::bells::BellTemplate;
use super::lessons::delete_lessons;
use super::{EditError, Editing, Problem, clean, clean_option, no_meta, take_changes};
use crate::model::{
    Absence, BellSchedule, CalendarBreak, DayKey, Density, Exam, Grade, Id, Lesson, LessonField,
    LessonSlot, LessonValidity, LocalDateRange, Millis, OverrideChange, PalettePack, Period,
    Record, Rotation, ScheduleOverride, Subject, TaskItem, Term, TimeStructure, Timetable,
    TimetableView, Uuid, WeekCycleAnchor, Weekday,
};

/// Everything the settings of a timetable show. Keep the form as it was opened for [`save_timetable`].
#[derive(Clone, Debug, PartialEq)]
pub struct TimetableForm {
    pub name: String,
    /// One character as the user sees it; the interface cuts it.
    pub emoji: Option<String>,
    pub enabled_days: BTreeSet<Weekday>,
    pub rotation: Rotation,
    pub rotation_week_start: Weekday,
    /// The usual length of a lesson with free times; `None` = bell schedules.
    pub free_minutes: Option<i64>,
    pub field_visibility: BTreeSet<LessonField>,
    pub default_view: TimetableView,
    pub density: Density,
    pub palette_pack_id: Option<PalettePack>,
    pub school_year: Option<LocalDateRange>,
    pub school: Option<String>,
}

impl TimetableForm {
    pub fn of(timetable: &Timetable) -> Self {
        TimetableForm {
            name: timetable.name.clone(),
            emoji: timetable.emoji.clone(),
            enabled_days: timetable.enabled_days.clone(),
            rotation: timetable.rotation.clone(),
            rotation_week_start: timetable.rotation_week_start,
            free_minutes: match timetable.time_structure {
                TimeStructure::FreeForm {
                    default_duration_minutes,
                } => Some(default_duration_minutes),
                TimeStructure::BellSchedule { .. } => None,
            },
            field_visibility: timetable.field_visibility.clone(),
            default_view: timetable.default_view.clone(),
            density: timetable.density.clone(),
            palette_pack_id: timetable.palette_pack_id.clone(),
            school_year: timetable.school_year.clone(),
            school: timetable.school.clone(),
        }
    }
}

/// Saves the changes of the settings of a timetable.
///
/// The change to bell schedules takes the first existing one, or creates one named `bell_name` by the usual template.
pub fn save_timetable(
    edit: &mut Editing,
    id: Id<Timetable>,
    opened: &TimetableForm,
    form: &TimetableForm,
    bell_name: &str,
    new_id: impl FnMut() -> Uuid,
) -> Result<(), EditError> {
    edit.whole(|edit| {
        let mut timetable = edit.get(id)?;
        let mut problems = Vec::new();
        let name = clean(&form.name);
        if name.is_none() {
            problems.push(Problem::NameMissing);
        }
        if form.enabled_days.is_empty() {
            problems.push(Problem::DaysMissing);
        }
        let is_new_rotation = opened.rotation != form.rotation;
        if is_new_rotation {
            check_rotation(edit, &timetable, &form.rotation, &mut problems);
        }
        if form
            .school_year
            .as_ref()
            .is_some_and(LocalDateRange::is_empty)
        {
            problems.push(Problem::RangeEmpty);
        }
        let Some(name) = name.filter(|_| problems.is_empty()) else {
            return Err(EditError::Invalid(problems));
        };
        let opened = Some(opened);
        take_changes!(form, opened => timetable {
            name: name,
            emoji: clean_option(&form.emoji),
            enabled_days: form.enabled_days.clone(),
            rotation_week_start: form.rotation_week_start,
            field_visibility: form.field_visibility.clone(),
            default_view: form.default_view.clone(),
            density: form.density.clone(),
            palette_pack_id: form.palette_pack_id.clone(),
            school_year: form.school_year.clone(),
            school: clean_option(&form.school),
        });
        if is_new_rotation {
            timetable.rotation = cleaned_rotation(form.rotation.clone());
        }
        if opened.is_some_and(|opened| opened.free_minutes != form.free_minutes) {
            match (form.free_minutes, &timetable.time_structure) {
                (Some(minutes), _) => {
                    timetable.time_structure = TimeStructure::FreeForm {
                        default_duration_minutes: minutes.clamp(1, 24 * 60 - 1),
                    };
                }
                (None, TimeStructure::BellSchedule { .. }) => {}
                (None, TimeStructure::FreeForm { .. }) => {
                    let own = edit.live(|item: &BellSchedule| item.timetable_id == id);
                    let schedule = match own.first() {
                        Some(schedule) => schedule.id,
                        None => {
                            let template = BellTemplate::secondary_school();
                            add_bell_schedule(edit, id, bell_name, &template, new_id)?
                        }
                    };
                    timetable.time_structure = bell_schedule(schedule);
                }
            }
        }
        edit.put(&timetable)
    })
}

fn bell_schedule(id: Id<BellSchedule>) -> TimeStructure {
    TimeStructure::BellSchedule {
        default_id: id,
        per_weekday: Default::default(),
    }
}

fn add_bell_schedule(
    edit: &mut Editing,
    timetable_id: Id<Timetable>,
    name: &str,
    template: &BellTemplate,
    mut new_id: impl FnMut() -> Uuid,
) -> Result<Id<BellSchedule>, EditError> {
    let periods = template.periods(&mut new_id);
    let id = Id::new(new_id());
    edit.put(&BellSchedule {
        id,
        meta: no_meta(),
        timetable_id,
        name: name.to_owned(),
        periods,
        extra: Default::default(),
    })?;
    Ok(id)
}

/// Lessons name weekdays or cycle days, and weeks and days up to a number. The new rotation must have them.
fn check_rotation(
    edit: &Editing,
    timetable: &Timetable,
    rotation: &Rotation,
    problems: &mut Vec<Problem>,
) {
    let lessons = edit.live(|lesson: &Lesson| lesson.timetable_id == timetable.id);
    let is_day_cycle = |rotation: &Rotation| matches!(rotation, Rotation::DayCycle { .. });
    if is_day_cycle(rotation) != is_day_cycle(&timetable.rotation) && !lessons.is_empty() {
        problems.push(Problem::RotationHasLessons);
    }
    let occurrences = lessons.iter().map(|lesson| &lesson.occurrence);
    let (length, used, longest) = match rotation {
        Rotation::None => return,
        Rotation::WeekCycle { cycle } => {
            let weeks = occurrences.filter_map(|item| item.cycle_weeks.as_ref()?.last().copied());
            (cycle.length, weeks.max(), 6)
        }
        Rotation::DayCycle { cycle } => {
            if cycle.school_days.is_empty() {
                problems.push(Problem::SchoolDaysMissing);
            }
            let days = occurrences.filter_map(|item| match item.day {
                DayKey::CycleDay { index } => Some(index),
                DayKey::Weekday { .. } => None,
            });
            (cycle.length, days.max(), 10)
        }
    };
    if length < used.unwrap_or(0).clamp(2, longest) {
        problems.push(Problem::CycleTooShort);
    } else if length > longest {
        problems.push(Problem::CycleTooLong);
    }
}

/// `rotation` has passed [`check_rotation`].
fn cleaned_rotation(mut rotation: Rotation) -> Rotation {
    let clean_labels = |labels: &mut Option<Vec<String>>, length: i64| {
        let given = labels.take().unwrap_or_default();
        let label = |index| given.get(index as usize).and_then(|label| clean(label));
        let cleaned: Vec<String> = (0..length)
            .map(|index| label(index).unwrap_or_default())
            .collect();
        *labels = Some(cleaned).filter(|labels| labels.iter().any(|label| !label.is_empty()));
    };
    match &mut rotation {
        Rotation::None => {}
        Rotation::WeekCycle { cycle } => {
            clean_labels(&mut cycle.labels, cycle.length);
            if let WeekCycleAnchor::ReferenceWeek { cycle_week, .. } = &mut cycle.anchor {
                *cycle_week = (*cycle_week).clamp(1, cycle.length);
            }
        }
        Rotation::DayCycle { cycle } => {
            clean_labels(&mut cycle.labels, cycle.length);
            cycle.anchor_index = cycle.anchor_index.clamp(1, cycle.length);
        }
    }
    rotation
}

/// How a new timetable gets its times.
#[derive(Clone, Debug, PartialEq)]
pub enum NewTimes {
    /// Free times with this usual length in minutes.
    Free(i64),
    Template(BellTemplate),
    /// The usual bell schedule of another timetable. Free times when it has none.
    CopyOf(Id<Timetable>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewTimetable {
    pub name: String,
    pub emoji: Option<String>,
    pub times: NewTimes,
    /// The name of its bell schedule, for example "Regular".
    pub bell_name: String,
    /// Shows its lessons like this one.
    pub like: Option<Id<Timetable>>,
    pub school_year: Option<LocalDateRange>,
    pub school: Option<String>,
}

/// Adds an empty timetable at the end of the list. The apps make it the active one in the same edit.
pub fn add_timetable(
    edit: &mut Editing,
    id: Id<Timetable>,
    new: &NewTimetable,
    mut new_id: impl FnMut() -> Uuid,
) -> Result<(), EditError> {
    edit.whole(|edit| {
        let name = clean(&new.name).ok_or(EditError::invalid(Problem::NameMissing))?;
        let sort_index = next_sort_index(edit)?;
        let time_structure = match &new.times {
            NewTimes::Free(minutes) => TimeStructure::FreeForm {
                default_duration_minutes: *minutes,
            },
            NewTimes::Template(template) => bell_schedule(add_bell_schedule(
                edit,
                id,
                &new.bell_name,
                template,
                &mut new_id,
            )?),
            NewTimes::CopyOf(other) => {
                let source = match edit.get(*other).map(|timetable| timetable.time_structure) {
                    Ok(TimeStructure::BellSchedule { default_id, .. }) => edit.get(default_id).ok(),
                    _ => None,
                };
                match source {
                    Some(mut schedule) => {
                        schedule = BellSchedule {
                            id: Id::new(new_id()),
                            meta: no_meta(),
                            timetable_id: id,
                            name: new.bell_name.clone(),
                            periods: schedule.periods,
                            extra: Default::default(),
                        };
                        for period in &mut schedule.periods {
                            period.id = Id::new(new_id());
                        }
                        edit.put(&schedule)?;
                        bell_schedule(schedule.id)
                    }
                    None => TimeStructure::FreeForm {
                        default_duration_minutes: 45,
                    },
                }
            }
        };
        let like = new.like.and_then(|id| edit.get(id).ok());
        let like = like.as_ref();
        edit.put(&Timetable {
            id,
            meta: no_meta(),
            name,
            emoji: clean_option(&new.emoji),
            enabled_days: Weekday::ALL[..5].iter().copied().collect(),
            rotation: Rotation::None,
            rotation_week_start: like.map_or(Weekday::Monday, |like| like.rotation_week_start),
            time_structure,
            field_visibility: like
                .map(|like| like.field_visibility.clone())
                .unwrap_or_default(),
            default_view: like.map_or(TimetableView::Grid, |like| like.default_view.clone()),
            density: like.map_or(Density::Comfortable, |like| like.density.clone()),
            palette_pack_id: like.and_then(|like| like.palette_pack_id.clone()),
            sort_index,
            archived_at: None,
            school_year: new.school_year.clone(),
            school: clean_option(&new.school),
            extra: Default::default(),
        })
    })
}

/// Live timetables in the order of the list, archived ones included.
fn in_order(edit: &Editing) -> Vec<Timetable> {
    let mut timetables = edit.live(|_: &Timetable| true);
    timetables.sort_by(|a, b| (a.sort_index, &a.name, a.id).cmp(&(b.sort_index, &b.name, b.id)));
    timetables
}

/// The position after the last one. Numbers the list anew when there is none.
pub fn next_sort_index(edit: &mut Editing) -> Result<i64, EditError> {
    let current = in_order(edit);
    let last = current.last().map_or(-1, |timetable| timetable.sort_index);
    if let Some(next) = last.checked_add(1) {
        return Ok(next);
    }
    reorder_timetables(edit, &[])?;
    Ok(current.len() as i64)
}

/// Gives the timetables the order `order`; those that are not in it follow. Only positions that change are written.
pub fn reorder_timetables(edit: &mut Editing, order: &[Id<Timetable>]) -> Result<(), EditError> {
    edit.whole(|edit| {
        let mut timetables = in_order(edit);
        let position = |id| order.iter().position(|other| *other == id);
        timetables.sort_by_key(|timetable| position(timetable.id).unwrap_or(usize::MAX));
        for (index, mut timetable) in timetables.into_iter().enumerate() {
            timetable.sort_index = index as i64;
            edit.put(&timetable)?;
        }
        Ok(())
    })
}

/// Makes a timetable the active one on all devices. The desktop only does this for a new timetable; its own choice is a
/// setting of the device (DATA_MODEL §7).
pub fn set_active_timetable(edit: &mut Editing, id: Id<Timetable>) -> Result<(), EditError> {
    if edit.get(id)?.archived_at.is_some() {
        return Err(EditError::Archived(id));
    }
    edit.settings(|settings| settings.active_timetable_id = Some(id))
}

/// Puts a timetable away. Its data stays and can be read. If the settings name it, they name the next one in use.
pub fn archive_timetable(edit: &mut Editing, id: Id<Timetable>) -> Result<(), EditError> {
    edit.whole(|edit| {
        let mut timetable = edit.get(id)?;
        if timetable.archived_at.is_some() {
            return Ok(());
        }
        timetable.archived_at = Millis::new(edit.now);
        edit.put(&timetable)?;
        match next_active(edit, id) {
            Some(next) => edit.settings(|settings| settings.active_timetable_id = Some(next)),
            None => Ok(()),
        }
    })
}

/// Takes a timetable back into use.
pub fn restore_timetable(edit: &mut Editing, id: Id<Timetable>) -> Result<(), EditError> {
    let mut timetable = edit.get(id)?;
    timetable.archived_at = None;
    edit.put(&timetable)
}

/// The timetable in use that replaces `id` in the settings. `None` when they do not name `id`, or there is no other.
fn next_active(edit: &Editing, id: Id<Timetable>) -> Option<Id<Timetable>> {
    if edit.database.settings.active_timetable_id != Some(id) {
        return None;
    }
    let mut others = in_order(edit).into_iter();
    let next = others.find(|other| other.id != id && other.archived_at.is_none());
    next.map(|next| next.id)
}

/// The IDs of a copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Copied {
    pub timetable: Id<Timetable>,
    /// Old and new subjects, for the question whether they continue
    /// ([`set_continued_subject`](super::subjects::set_continued_subject)).
    pub subjects: Vec<(Id<Subject>, Id<Subject>)>,
}

/// Copies a timetable with everything in it but tasks, exams, grades and absences, under new IDs. The copy of an archived
/// one is in use.
pub fn duplicate_timetable(
    edit: &mut Editing,
    source: Id<Timetable>,
    name: &str,
    mut new_id: impl FnMut() -> Uuid,
) -> Result<Copied, EditError> {
    edit.whole(|edit| {
        let mut timetable = edit.get(source)?;
        let name = clean(name).ok_or(EditError::invalid(Problem::NameMissing))?;
        let sort_index = next_sort_index(edit)?;
        let id = Id::new(new_id());

        let mut periods: HashMap<Id<Period>, Id<Period>> = HashMap::new();
        let mut bells = HashMap::new();
        for mut schedule in edit.live(|item: &BellSchedule| item.timetable_id == source) {
            let copy = Id::new(new_id());
            bells.insert(schedule.id, copy);
            (schedule.id, schedule.meta, schedule.timetable_id) = (copy, no_meta(), id);
            for period in &mut schedule.periods {
                // The same period in two schedules stays one.
                let copy = periods
                    .entry(period.id)
                    .or_insert_with(|| Id::new(new_id()));
                period.id = *copy;
            }
            edit.put(&schedule)?;
        }
        let mut subjects = Vec::new();
        for mut subject in edit.live(|item: &Subject| item.timetable_id == source) {
            let copy = Id::new(new_id());
            subjects.push((subject.id, copy));
            (subject.id, subject.meta, subject.timetable_id) = (copy, no_meta(), id);
            edit.put(&subject)?;
        }
        let mut terms = HashMap::new();
        for mut term in edit.live(|item: &Term| item.timetable_id == source) {
            let copy = Id::new(new_id());
            terms.insert(term.id, copy);
            (term.id, term.meta, term.timetable_id) = (copy, no_meta(), id);
            edit.put(&term)?;
        }
        let new_subjects: HashMap<_, _> = subjects.iter().copied().collect();
        let copy_subject = |id: &mut Id<Subject>| *id = *new_subjects.get(id).unwrap_or(id);
        let copy_slot = |slot: &mut LessonSlot| {
            if let LessonSlot::Period { period_id, .. } = slot {
                *period_id = *periods.get(period_id).unwrap_or(period_id);
            }
        };
        let mut lessons = HashMap::new();
        for mut lesson in edit.live(|item: &Lesson| item.timetable_id == source) {
            let copy = Id::new(new_id());
            lessons.insert(lesson.id, copy);
            (lesson.id, lesson.meta, lesson.timetable_id) = (copy, no_meta(), id);
            copy_subject(&mut lesson.subject_id);
            copy_slot(&mut lesson.slot);
            if let LessonValidity::Terms { term_ids } = &mut lesson.validity {
                let copies = term_ids.iter().map(|id| *terms.get(id).unwrap_or(id));
                *term_ids = copies.collect();
            }
            edit.put(&lesson)?;
        }
        for mut item in edit.live(|item: &ScheduleOverride| item.timetable_id == source) {
            (item.id, item.meta, item.timetable_id) = (Id::new(new_id()), no_meta(), id);
            match &mut item.change {
                OverrideChange::CancelLesson { lesson_id } => {
                    *lesson_id = *lessons.get(lesson_id).unwrap_or(lesson_id);
                }
                OverrideChange::ModifyLesson { lesson_id, patch } => {
                    *lesson_id = *lessons.get(lesson_id).unwrap_or(lesson_id);
                    patch.subject_id.as_mut().map(copy_subject);
                    patch.slot.as_mut().map(copy_slot);
                }
                OverrideChange::AddLesson { lesson } => {
                    copy_subject(&mut lesson.subject_id);
                    copy_slot(&mut lesson.slot);
                }
                OverrideChange::UseBellSchedule { bell_schedule_id } => {
                    *bell_schedule_id = *bells.get(bell_schedule_id).unwrap_or(bell_schedule_id);
                }
                OverrideChange::CancelDay { .. }
                | OverrideChange::FollowDay { .. }
                | OverrideChange::Unknown(_) => {}
            }
            edit.put(&item)?;
        }
        for mut item in edit.live(|item: &CalendarBreak| item.timetable_id == Some(source)) {
            (item.id, item.meta, item.timetable_id) = (Id::new(new_id()), no_meta(), Some(id));
            edit.put(&item)?;
        }
        (timetable.id, timetable.meta) = (id, no_meta());
        timetable.name = name;
        timetable.sort_index = sort_index;
        timetable.archived_at = None;
        if let TimeStructure::BellSchedule {
            default_id,
            per_weekday,
        } = &mut timetable.time_structure
        {
            for id in std::iter::once(default_id).chain(per_weekday.values_mut()) {
                *id = *bells.get(id).unwrap_or(id);
            }
        }
        edit.put(&timetable)?;
        Ok(Copied {
            timetable: id,
            subjects,
        })
    })
}

/// Deletes all lessons of a timetable with the day changes that name them. Subjects, times, terms and the other day changes
/// stay.
pub fn reset_timetable(edit: &mut Editing, id: Id<Timetable>) -> Result<(), EditError> {
    edit.whole(|edit| {
        edit.get(id)?;
        let lessons = edit.live(|lesson: &Lesson| lesson.timetable_id == id);
        let lessons = lessons.iter().map(|lesson| lesson.id).collect();
        delete_lessons(edit, &lessons, None)
    })
}

/// Deletes a timetable with everything in it, also its absences and grades. Its tasks and exams stay without it. The only
/// timetable cannot be deleted.
///
/// To tell the user before what goes, finish the edit, count [`Applied::changes`](super::Applied::changes) and drop it.
pub fn delete_timetable(edit: &mut Editing, id: Id<Timetable>) -> Result<(), EditError> {
    edit.whole(|edit| {
        edit.get(id)?;
        if in_order(edit).len() <= 1 {
            return Err(EditError::LastTimetable);
        }
        let mut lessons = HashSet::new();
        for lesson in edit.live(|item: &Lesson| item.timetable_id == id) {
            lessons.insert(lesson.id);
            edit.delete(lesson.id)?;
        }
        let mut subjects = HashSet::new();
        for subject in edit.live(|item: &Subject| item.timetable_id == id) {
            subjects.insert(subject.id);
            edit.delete(subject.id)?;
        }
        for item in edit.live(|item: &BellSchedule| item.timetable_id == id) {
            edit.delete(item.id)?;
        }
        for item in edit.live(|item: &Term| item.timetable_id == id) {
            edit.delete(item.id)?;
        }
        for item in edit.live(|item: &CalendarBreak| item.timetable_id == Some(id)) {
            edit.delete(item.id)?;
        }
        for item in edit.live(|item: &ScheduleOverride| item.timetable_id == id) {
            edit.delete(item.id)?;
        }
        for item in edit.live(|item: &Absence| item.timetable_id == id) {
            edit.delete(item.id)?;
        }
        for item in edit.live(|item: &Grade| item.timetable_id == id) {
            edit.delete(item.id)?;
        }
        for mut task in edit.live(|_: &TaskItem| true) {
            task.timetable_id = task.timetable_id.filter(|other| *other != id);
            task.subject_id = task.subject_id.filter(|id| !subjects.contains(id));
            let link = task.linked_lesson.take();
            task.linked_lesson = link.filter(|link| !lessons.contains(&link.lesson_id));
            unlink(edit, &task)?;
        }
        for mut exam in edit.live(|_: &Exam| true) {
            exam.timetable_id = exam.timetable_id.filter(|other| *other != id);
            exam.subject_id = exam.subject_id.filter(|id| !subjects.contains(id));
            unlink(edit, &exam)?;
        }
        edit.delete(id)?;
        if edit.database.settings.active_timetable_id == Some(id) {
            let next = next_active(edit, id);
            edit.settings(|settings| settings.active_timetable_id = next)?;
        }
        Ok(())
    })
}

/// Stores a record that has lost a link, whatever timetable it belongs to.
fn unlink<E: super::Stored + Record>(edit: &mut Editing, record: &E) -> Result<(), EditError> {
    edit.unlinked.insert(record.id().uuid());
    edit.put(record)
}
