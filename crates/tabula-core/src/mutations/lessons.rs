// SPDX-License-Identifier: MIT OR Apache-2.0
//! Recurring lessons.

use std::collections::{BTreeSet, HashSet};

use super::{EditError, Editing, Problem, clean_list, clean_option, no_meta, take_changes};
use crate::calendar::Calendar;
use crate::model::{
    Database, DayKey, Id, Lesson, LessonOccurrence, LessonSlot, LessonType, LessonValidity,
    OverrideChange, Rotation, ScheduleOverride, Subject, TaskItem, Timetable,
};
use crate::schedule::{Resolver, TemplateConflict};

/// Everything a lesson form shows. For an existing lesson, keep the form as it was opened for [`save_lesson`].
#[derive(Clone, Debug, PartialEq)]
pub struct LessonForm {
    pub subject_id: Option<Id<Subject>>,
    pub day: DayKey,
    /// Weeks of the week cycle, from 1. None or all of them = every week. Ignored without a week cycle.
    pub cycle_weeks: BTreeSet<i64>,
    /// `None` = no period chosen yet.
    pub slot: Option<LessonSlot>,
    pub validity: LessonValidity,
    /// An empty field takes the default of the subject.
    pub room: Option<String>,
    pub building: Option<String>,
    pub teacher: Option<String>,
    pub lesson_type: Option<LessonType>,
    pub notes: Option<String>,
    pub bring_list: Vec<String>,
}

impl LessonForm {
    /// The form of a new lesson, with the room and teacher of its subject.
    pub fn new(subject: Option<&Subject>, day: DayKey, slot: Option<LessonSlot>) -> Self {
        LessonForm {
            subject_id: subject.map(|subject| subject.id),
            day,
            cycle_weeks: BTreeSet::new(),
            slot,
            validity: LessonValidity::Always,
            room: subject.and_then(|subject| subject.default_room.clone()),
            building: subject.and_then(|subject| subject.default_building.clone()),
            teacher: subject.and_then(|subject| subject.default_teacher.clone()),
            lesson_type: None,
            notes: None,
            bring_list: Vec::new(),
        }
    }

    pub fn of(lesson: &Lesson) -> Self {
        LessonForm {
            subject_id: Some(lesson.subject_id),
            day: lesson.occurrence.day.clone(),
            cycle_weeks: lesson.occurrence.cycle_weeks.clone().unwrap_or_default(),
            slot: Some(lesson.slot.clone()),
            validity: lesson.validity.clone(),
            room: lesson.room.clone(),
            building: lesson.building.clone(),
            teacher: lesson.teacher.clone(),
            lesson_type: lesson.lesson_type.clone(),
            notes: lesson.notes.clone(),
            bring_list: lesson.bring_list.clone(),
        }
    }
}

pub(super) fn slot_problem(slot: &LessonSlot) -> Option<Problem> {
    match slot {
        LessonSlot::Time { start, end } if end <= start => Some(Problem::EndNotAfterStart),
        _ => None,
    }
}

/// Creates a lesson (`opened` is `None`) or saves the changes of its form. Lessons may overlap: see [`lesson_conflicts`].
pub fn save_lesson(
    edit: &mut Editing,
    id: Id<Lesson>,
    timetable_id: Id<Timetable>,
    opened: Option<&LessonForm>,
    form: &LessonForm,
) -> Result<(), EditError> {
    let timetable = edit.get(timetable_id)?;
    let mut problems = Vec::new();
    if form.subject_id.is_none() {
        problems.push(Problem::SubjectMissing);
    }
    match &form.validity {
        LessonValidity::Terms { term_ids } if term_ids.is_empty() => {
            problems.push(Problem::TermsMissing);
        }
        LessonValidity::Range { range } if range.is_empty() => problems.push(Problem::RangeEmpty),
        _ => {}
    }
    match &form.slot {
        None => problems.push(Problem::PeriodMissing),
        Some(slot) => problems.extend(slot_problem(slot)),
    }
    let (Some(subject_id), Some(slot), true) =
        (form.subject_id, form.slot.clone(), problems.is_empty())
    else {
        return Err(EditError::Invalid(problems));
    };
    let new = Lesson {
        id,
        meta: no_meta(),
        timetable_id,
        subject_id,
        occurrence: LessonOccurrence {
            day: form.day.clone(),
            cycle_weeks: None,
        },
        slot: slot.clone(),
        validity: LessonValidity::Always,
        room: None,
        building: None,
        teacher: None,
        lesson_type: None,
        notes: None,
        bring_list: Vec::new(),
        extra: Default::default(),
    };
    let mut lesson = edit.target(id, opened.is_none(), new)?;
    take_changes!(form, opened => lesson {
        validity: form.validity.clone(),
        room: clean_option(&form.room),
        building: clean_option(&form.building),
        teacher: clean_option(&form.teacher),
        lesson_type: form.lesson_type.clone(),
        notes: clean_option(&form.notes),
        bring_list: clean_list(&form.bring_list),
    });
    if opened.is_none_or(|opened| opened.subject_id != form.subject_id) {
        lesson.subject_id = subject_id;
    }
    if opened.is_none_or(|opened| opened.slot != form.slot) {
        lesson.slot = slot;
    }
    if opened.is_none_or(|opened| opened.day != form.day) {
        lesson.occurrence.day = form.day.clone();
    }
    // Without a week cycle the weeks stay as they are, for the case that it comes back.
    if let Rotation::WeekCycle { cycle } = &timetable.rotation
        && opened.is_none_or(|opened| opened.cycle_weeks != form.cycle_weeks)
    {
        let weeks = form.cycle_weeks.range(1..=cycle.length.max(1));
        let weeks: BTreeSet<i64> = weeks.copied().collect();
        let is_every_week =
            weeks.is_empty() || i64::try_from(weeks.len()) == Ok(cycle.length.max(1));
        lesson.occurrence.cycle_weeks = (!is_every_week).then_some(weeks);
    }
    edit.put(&lesson)
}

/// The overlaps of one lesson with others of its timetable. A warning, not a problem.
pub fn lesson_conflicts(
    database: &Database,
    calendar: &Calendar,
    id: Id<Lesson>,
) -> Vec<TemplateConflict> {
    let lesson = database.lessons.iter().find(|lesson| lesson.id == id);
    let resolver = lesson.and_then(|lesson| Resolver::new(database, lesson.timetable_id, calendar));
    let conflicts = resolver.map(|resolver| resolver.template_conflicts());
    let mut conflicts = conflicts.unwrap_or_default();
    conflicts.retain(|conflict| conflict.lessons.contains(&id));
    conflicts
}

/// Deletes a lesson with the day changes that name it. Tasks lose the link to it and stay due as they were. Absences stay.
pub fn delete_lesson(edit: &mut Editing, id: Id<Lesson>) -> Result<(), EditError> {
    edit.whole(|edit| {
        edit.get(id)?;
        delete_lessons(edit, &HashSet::from([id]), None)
    })
}

pub(super) fn names_lesson(change: &OverrideChange, lessons: &HashSet<Id<Lesson>>) -> bool {
    match change {
        OverrideChange::CancelLesson { lesson_id }
        | OverrideChange::ModifyLesson { lesson_id, .. } => lessons.contains(lesson_id),
        _ => false,
    }
}

/// Deletes lessons and what names them. Tasks of `subject`, which is about to be deleted, lose it too.
pub(super) fn delete_lessons(
    edit: &mut Editing,
    lessons: &HashSet<Id<Lesson>>,
    subject: Option<Id<Subject>>,
) -> Result<(), EditError> {
    for lesson in edit.live(|lesson: &Lesson| lessons.contains(&lesson.id)) {
        edit.delete(lesson.id)?;
    }
    for change in edit.live(|item: &ScheduleOverride| names_lesson(&item.change, lessons)) {
        edit.delete(change.id)?;
    }
    for task in edit.live(|_: &TaskItem| true) {
        let mut unlinked = task.clone();
        let link = task.linked_lesson.as_ref();
        if link.is_some_and(|link| lessons.contains(&link.lesson_id)) {
            unlinked.linked_lesson = None;
        }
        if subject.is_some() && task.subject_id == subject {
            unlinked.subject_id = None;
        }
        if unlinked != task {
            edit.unlinked.insert(task.id.uuid());
            edit.put(&unlinked)?;
        }
    }
    Ok(())
}
