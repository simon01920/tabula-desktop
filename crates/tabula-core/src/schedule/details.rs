// SPDX-License-Identifier: MIT OR Apache-2.0
//! The optional fields of a lesson: change of the day, own value, default of the subject.

use crate::model::{Lesson, LessonPatch, LessonType, OneOffLesson, Subject};

#[derive(Clone)]
pub(super) struct Details {
    pub room: Option<String>,
    pub building: Option<String>,
    pub teacher: Option<String>,
    pub lesson_type: Option<LessonType>,
    pub notes: Option<String>,
    pub bring_list: Vec<String>,
}

macro_rules! details_of {
    ($($lesson:ty),*) => {$(
        impl From<&$lesson> for Details {
            fn from(lesson: &$lesson) -> Self {
                Details {
                    room: lesson.room.clone(),
                    building: lesson.building.clone(),
                    teacher: lesson.teacher.clone(),
                    lesson_type: lesson.lesson_type.clone(),
                    notes: lesson.notes.clone(),
                    bring_list: lesson.bring_list.clone(),
                }
            }
        }
    )*};
}
details_of!(Lesson, OneOffLesson);

impl Details {
    /// Applies `patch` and fills empty fields from `subject`. A blank text in the patch clears the field: then the
    /// subject's default does not count either. Its notes are about the subject, so they are no default.
    pub fn complete(self, subject: &Subject, patch: &LessonPatch) -> Self {
        let pick = |patch: &Option<String>, own: Option<String>, default: &Option<String>| {
            let text = match patch {
                Some(patch) => Some(patch.clone()),
                None => own.filter(|own| !is_blank(own)).or_else(|| default.clone()),
            };
            text.filter(|text| !is_blank(text))
        };
        let bring_list = patch.bring_list.clone().unwrap_or(self.bring_list);
        Details {
            room: pick(&patch.room, self.room, &subject.default_room),
            building: pick(&patch.building, self.building, &subject.default_building),
            teacher: pick(&patch.teacher, self.teacher, &subject.default_teacher),
            lesson_type: (patch.lesson_type.clone())
                .or(self.lesson_type)
                .filter(|lesson_type| !is_blank(lesson_type.as_str())),
            notes: pick(&patch.notes, self.notes, &None),
            bring_list: bring_list
                .into_iter()
                .filter(|item| !is_blank(item))
                .collect(),
        }
    }
}

/// Fields of `later` where it has them, else of `earlier`.
pub(super) fn merged(earlier: LessonPatch, later: &LessonPatch) -> LessonPatch {
    let later = later.clone();
    LessonPatch {
        subject_id: later.subject_id.or(earlier.subject_id),
        slot: later.slot.or(earlier.slot),
        room: later.room.or(earlier.room),
        building: later.building.or(earlier.building),
        teacher: later.teacher.or(earlier.teacher),
        lesson_type: later.lesson_type.or(earlier.lesson_type),
        notes: later.notes.or(earlier.notes),
        bring_list: later.bring_list.or(earlier.bring_list),
    }
}

/// White space as the mobile apps see it: with the zero-width space.
pub(crate) fn is_space(character: char) -> bool {
    character.is_whitespace() || character == '\u{200B}'
}

fn is_blank(text: &str) -> bool {
    text.chars().all(is_space)
}
