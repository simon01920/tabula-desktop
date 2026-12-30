// SPDX-License-Identifier: MIT OR Apache-2.0
//! Changes to a single date: a lesson cancelled, changed, substituted, moved or added, a day off, other lesson times, or
//! the lessons of another day.

use super::lessons::slot_problem;
use super::{EditError, Editing, Problem, clean_list, clean_option, no_meta};
use crate::model::{
    Id, LessonPatch, LessonSlot, LocalDate, OneOffLesson, OverrideChange, ScheduleOverride,
    Timetable,
};

/// Adds a change to a date. A date can have several; which one counts is the matter of the schedule.
///
/// Text without content means "as usual". A substitution is a changed lesson with another subject or teacher, and a
/// lesson moves to another time of the same date with the slot of the patch.
pub fn add_day_change(
    edit: &mut Editing,
    id: Id<ScheduleOverride>,
    timetable_id: Id<Timetable>,
    date: LocalDate,
    change: &OverrideChange,
) -> Result<(), EditError> {
    edit.get(timetable_id)?;
    let change = match change.clone() {
        OverrideChange::ModifyLesson { lesson_id, patch } => {
            let patch = LessonPatch {
                room: clean_option(&patch.room),
                building: clean_option(&patch.building),
                teacher: clean_option(&patch.teacher),
                notes: clean_option(&patch.notes),
                ..patch
            };
            if patch == LessonPatch::default() {
                return Err(EditError::invalid(Problem::NothingChanged));
            }
            check_slot(patch.slot.as_ref())?;
            OverrideChange::ModifyLesson { lesson_id, patch }
        }
        OverrideChange::AddLesson { lesson } => {
            check_slot(Some(&lesson.slot))?;
            OverrideChange::AddLesson {
                lesson: OneOffLesson {
                    room: clean_option(&lesson.room),
                    building: clean_option(&lesson.building),
                    teacher: clean_option(&lesson.teacher),
                    notes: clean_option(&lesson.notes),
                    bring_list: clean_list(&lesson.bring_list),
                    ..lesson
                },
            }
        }
        OverrideChange::CancelDay { note } => OverrideChange::CancelDay {
            note: clean_option(&note),
        },
        OverrideChange::Unknown(_) => return Err(EditError::invalid(Problem::NothingChanged)),
        change => change,
    };
    let new = ScheduleOverride {
        id,
        meta: no_meta(),
        timetable_id,
        date,
        change,
        extra: Default::default(),
    };
    edit.put(&new)
}

fn check_slot(slot: Option<&LessonSlot>) -> Result<(), EditError> {
    match slot.and_then(slot_problem) {
        Some(problem) => Err(EditError::invalid(problem)),
        None => Ok(()),
    }
}

/// Takes a change away: the date is again as the timetable says.
pub fn delete_day_change(edit: &mut Editing, id: Id<ScheduleOverride>) -> Result<(), EditError> {
    edit.get(id)?;
    edit.delete(id)
}
