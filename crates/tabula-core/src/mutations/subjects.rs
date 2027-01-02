// SPDX-License-Identifier: MIT OR Apache-2.0
//! Subjects and their order.

use std::collections::HashSet;

use super::exams::{hundredths_text, parse_hundredths};
use super::lessons::{delete_lessons, names_lesson};
use super::{EditError, Editing, Problem, clean, clean_option, no_meta, take_changes};
use crate::credits::SubjectCredits;
use crate::model::{
    Color, Exam, Grade, Id, Lesson, OverrideChange, ScheduleOverride, Subject, SubjectSymbol,
    TextValue, Timetable,
};

/// Everything a subject form shows. For an existing subject, keep the form as it was opened for [`save_subject`].
#[derive(Clone, Debug, PartialEq)]
pub struct SubjectForm {
    pub name: String,
    pub short_name: Option<String>,
    pub color: Color,
    /// A colour of a palette has the key of its name.
    pub color_name: Option<TextValue>,
    /// An emoji is one character as the user sees it; the interface cuts it.
    pub symbol: Option<SubjectSymbol>,
    pub default_room: Option<String>,
    pub default_building: Option<String>,
    pub default_teacher: Option<String>,
    pub notes: Option<String>,
    /// The text that the user typed; empty = none.
    pub credits: String,
    /// Counts only with credits.
    pub credits_earned: bool,
}

impl SubjectForm {
    /// Credits with a decimal point; damaged ones are shown as none and stay until they are edited.
    pub fn of(subject: &Subject) -> Self {
        let credits = subject.credits();
        SubjectForm {
            name: subject.name.clone(),
            short_name: subject.short_name.clone(),
            color: subject.color,
            color_name: subject.color_name.clone(),
            symbol: subject.symbol.clone(),
            default_room: subject.default_room.clone(),
            default_building: subject.default_building.clone(),
            default_teacher: subject.default_teacher.clone(),
            notes: subject.notes.clone(),
            credits: credits
                .as_ref()
                .map_or_else(String::new, |credits| hundredths_text(credits.hundredths)),
            credits_earned: credits.is_some_and(|credits| credits.earned),
        }
    }
}

/// Creates a subject at the end of its timetable (`opened` is `None`) or saves the changes of its form.
///
/// `shown` is the order in which the interface shows the subjects of the timetable. It sorts names by the rules of the
/// language, which this crate does not know. It is needed when some have no position of their own yet.
pub fn save_subject(
    edit: &mut Editing,
    id: Id<Subject>,
    timetable_id: Id<Timetable>,
    shown: &[Id<Subject>],
    opened: Option<&SubjectForm>,
    form: &SubjectForm,
) -> Result<(), EditError> {
    edit.whole(|edit| {
        if opened.is_none() {
            edit.get(timetable_id)?;
        }
        let name = clean(&form.name);
        let has_new_credits = opened.is_none_or(|opened| opened.credits != form.credits);
        let credits = clean(&form.credits).map(|text| {
            parse_hundredths(&text).filter(|credits| SubjectCredits::RANGE.contains(credits))
        });
        let problems: Vec<_> = [
            (name.is_none(), Problem::NameMissing),
            (
                has_new_credits && credits == Some(None),
                Problem::CreditsInvalid,
            ),
        ]
        .into_iter()
        .filter_map(|(is_wrong, problem)| is_wrong.then_some(problem))
        .collect();
        let (Some(name), true) = (name, problems.is_empty()) else {
            return Err(EditError::Invalid(problems));
        };
        let new = Subject {
            id,
            meta: no_meta(),
            timetable_id,
            name: String::new(),
            short_name: None,
            color: form.color,
            color_name: None,
            symbol: None,
            default_room: None,
            default_building: None,
            default_teacher: None,
            notes: None,
            sort_index: None,
            absence_allowances: None,
            credits_hundredths: None,
            credits_earned: None,
            continues_subject_id: None,
            extra: Default::default(),
        };
        let mut subject = edit.target(id, opened.is_none(), new)?;
        let is_stored = edit.get(id).is_ok();
        take_changes!(form, opened => subject {
            name: name,
            short_name: clean_option(&form.short_name),
            color: form.color,
            color_name: form.color_name.clone(),
            default_room: clean_option(&form.default_room),
            default_building: clean_option(&form.default_building),
            default_teacher: clean_option(&form.default_teacher),
            notes: clean_option(&form.notes),
        });
        // The name of a palette colour does not fit another colour. A name the user wrote stays.
        let is_recolored = opened.is_some_and(|opened| {
            opened.color != form.color && opened.color_name == form.color_name
        });
        if is_recolored && matches!(subject.color_name, Some(TextValue::Key { .. })) {
            subject.color_name = None;
        }
        if opened.is_none_or(|opened| opened.symbol != form.symbol) {
            subject.symbol = match &form.symbol {
                Some(SubjectSymbol::Emoji { value }) => {
                    clean(value).map(|value| SubjectSymbol::Emoji { value })
                }
                Some(SubjectSymbol::SystemImage { value }) => {
                    clean(value).map(|value| SubjectSymbol::SystemImage { value })
                }
                None => None,
            };
        }
        let has_new_mark = opened.is_none_or(|opened| opened.credits_earned != form.credits_earned);
        if has_new_credits || has_new_mark {
            let stored = subject.credits();
            let hundredths = match has_new_credits {
                true => credits.flatten(),
                false => stored.as_ref().map(|credits| credits.hundredths),
            };
            let earned = match has_new_mark {
                true => form.credits_earned,
                false => stored.is_some_and(|credits| credits.earned),
            };
            subject.set_credits(hundredths.map(|hundredths| SubjectCredits { hundredths, earned }));
        }
        if !is_stored {
            let current = in_order(edit, timetable_id);
            let indices: Option<Vec<i64>> =
                current.iter().map(|subject| subject.sort_index).collect();
            let last = indices.map(|indices| indices.into_iter().max().unwrap_or(-1));
            subject.sort_index = match last.and_then(|last| last.checked_add(1)) {
                Some(next) => Some(next),
                None => {
                    reorder_subjects(edit, timetable_id, shown)?;
                    Some(current.len() as i64)
                }
            };
        }
        edit.put(&subject)
    })
}

/// The live subjects of a timetable. The order of names is only a stand-in for the one of the language.
fn in_order(edit: &Editing, timetable: Id<Timetable>) -> Vec<Subject> {
    let mut subjects = edit.live(|subject: &Subject| subject.timetable_id == timetable);
    subjects.sort_by_cached_key(|subject| {
        let index = subject.sort_index;
        (
            index.is_none(),
            index,
            subject.name.to_lowercase(),
            subject.id,
        )
    });
    subjects
}

/// Gives the subjects of a timetable the order `order`; those that are not in it follow. Only positions that change are
/// written.
pub fn reorder_subjects(
    edit: &mut Editing,
    timetable: Id<Timetable>,
    order: &[Id<Subject>],
) -> Result<(), EditError> {
    edit.whole(|edit| {
        let mut subjects = in_order(edit, timetable);
        let position = |id| order.iter().position(|other| *other == id);
        subjects.sort_by_key(|subject| position(subject.id).unwrap_or(usize::MAX));
        for (index, mut subject) in subjects.into_iter().enumerate() {
            subject.sort_index = Some(index as i64);
            edit.put(&subject)?;
        }
        Ok(())
    })
}

/// Says that a subject continues one of an earlier year, or takes that back. A subject cannot continue itself, not even
/// over others.
pub fn set_continued_subject(
    edit: &mut Editing,
    id: Id<Subject>,
    earlier: Option<Id<Subject>>,
) -> Result<(), EditError> {
    let mut subject = edit.get(id)?;
    if let Some(earlier) = earlier {
        edit.get(earlier)?;
    }
    let mut seen = HashSet::new();
    let mut next = earlier;
    while let Some(earlier) = next.filter(|next| seen.insert(*next)) {
        if earlier == id {
            return Err(EditError::invalid(Problem::ContinuesItself));
        }
        let earlier = edit.get(earlier).ok();
        next = earlier.and_then(|earlier| earlier.continues_subject_id);
    }
    subject.continues_subject_id = earlier;
    edit.put(&subject)
}

/// Deletes a subject with its lessons, its grades and the day changes that name it. Its tasks and exams stay without a
/// subject, its absences keep counting under it.
pub fn delete_subject(edit: &mut Editing, id: Id<Subject>) -> Result<(), EditError> {
    edit.whole(|edit| {
        edit.get(id)?;
        let lessons = edit.live(|lesson: &Lesson| lesson.subject_id == id);
        let lessons: HashSet<_> = lessons.iter().map(|lesson| lesson.id).collect();
        delete_lessons(edit, &lessons, Some(id))?;
        let names_subject = |item: &ScheduleOverride| match &item.change {
            OverrideChange::ModifyLesson { patch, .. } => patch.subject_id == Some(id),
            OverrideChange::AddLesson { lesson } => lesson.subject_id == id,
            _ => false,
        };
        let changes = edit.live(|item: &ScheduleOverride| {
            names_subject(item) && !names_lesson(&item.change, &lessons)
        });
        for change in changes {
            edit.delete(change.id)?;
        }
        for mut exam in edit.live(|exam: &Exam| exam.subject_id == Some(id)) {
            exam.subject_id = None;
            edit.unlinked.insert(exam.id.uuid());
            edit.put(&exam)?;
        }
        for grade in edit.live(|grade: &Grade| grade.subject_id == id) {
            edit.delete(grade.id)?;
        }
        edit.delete(id)
    })
}
