// SPDX-License-Identifier: MIT OR Apache-2.0
//! Stores what a calendar file gave: a new timetable, or exams in one that is there.

use std::collections::HashSet;

use super::timetables::{NewTimes, NewTimetable, add_timetable, set_active_timetable};
use super::{EditError, Editing, no_meta};
use crate::ics::{ImportedExam, ImportedTimetable, exam_subject};
use crate::model::{
    BreakKind, CalendarBreak, DayKey, Density, Exam, Id, Lesson, LessonOccurrence, LessonSlot,
    LessonValidity, LocalDate, LocalTime, Subject, TextValue, Timetable, TimetableView, Uuid,
    Weekday,
};
use crate::text_fold::fold;

/// Adds an imported timetable at the end of the list and makes it the active one, as the mobile apps do.
pub fn add_imported_timetable(
    edit: &mut Editing,
    id: Id<Timetable>,
    imported: &ImportedTimetable,
    mut new_id: impl FnMut() -> Uuid,
) -> Result<(), EditError> {
    edit.whole(|edit| {
        let new = NewTimetable {
            name: imported.name.clone(),
            emoji: None,
            times: NewTimes::Free(imported.default_minutes),
            bell_name: String::new(),
            like: None,
            school_year: None,
            school: None,
        };
        add_timetable(edit, id, &new, &mut new_id)?;
        edit.put(&Timetable {
            enabled_days: imported.enabled_days.clone(),
            rotation: imported.rotation.clone(),
            rotation_week_start: Weekday::Monday,
            field_visibility: imported.fields.clone(),
            default_view: TimetableView::Grid,
            density: Density::Comfortable,
            ..edit.get(id)?
        })?;
        let mut subjects = Vec::new();
        for (index, subject) in imported.subjects.iter().enumerate() {
            subjects.push(Id::new(new_id()));
            edit.put(&Subject {
                id: subjects[index],
                meta: no_meta(),
                timetable_id: id,
                name: subject.name.clone(),
                short_name: None,
                color: subject.color,
                color_name: Some(TextValue::Key {
                    value: subject.color_key.clone(),
                }),
                symbol: None,
                default_room: None,
                default_building: None,
                default_teacher: None,
                notes: None,
                sort_index: Some(index as i64),
                absence_allowances: None,
                credits_hundredths: None,
                credits_earned: None,
                continues_subject_id: None,
                extra: Default::default(),
            })?;
        }
        for (name, range) in &imported.breaks {
            edit.put(&CalendarBreak {
                id: Id::new(new_id()),
                meta: no_meta(),
                timetable_id: Some(id),
                name: name.clone(),
                range: range.clone(),
                kind: BreakKind::NoSchool,
                extra: Default::default(),
            })?;
        }
        for lesson in &imported.lessons {
            edit.put(&Lesson {
                id: Id::new(new_id()),
                meta: no_meta(),
                timetable_id: id,
                subject_id: subjects[lesson.subject],
                occurrence: LessonOccurrence {
                    day: DayKey::Weekday {
                        weekday: lesson.weekday,
                    },
                    cycle_weeks: lesson.cycle_week.map(|week| [week].into()),
                },
                slot: LessonSlot::Time {
                    start: lesson.start,
                    end: lesson.end,
                },
                validity: LessonValidity::Range {
                    range: lesson.range.clone(),
                },
                room: lesson.room.clone(),
                building: None,
                teacher: None,
                lesson_type: lesson.lesson_type.clone(),
                notes: None,
                bring_list: Vec::new(),
                extra: Default::default(),
            })?;
        }
        for exam in &imported.exams {
            let subject = exam.subject.map(|subject| subjects[subject]);
            edit.put(&stored(Id::new(new_id()), exam, id, subject))?;
        }
        set_active_timetable(edit, id)
    })
}

fn stored(
    id: Id<Exam>,
    exam: &ImportedExam,
    timetable: Id<Timetable>,
    subject: Option<Id<Subject>>,
) -> Exam {
    Exam {
        id,
        meta: no_meta(),
        timetable_id: Some(timetable),
        subject_id: subject,
        title: exam.title.clone(),
        kind: exam.kind.clone(),
        date: exam.date,
        start: exam.start,
        end: exam.end,
        room: exam.room.clone(),
        building: None,
        topics: Vec::new(),
        notes: None,
        reminder_override: None,
        completed_at: None,
        extra: Default::default(),
    }
}

/// Which subject an exam for a timetable that is there gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExamSubject {
    /// The one that its title names, see [`exam_subject`].
    Named,
    Chosen(Option<Id<Subject>>),
}

/// Adds the exams of a calendar without lessons to a timetable that is there, and says how many of them it had already: the
/// same title, date and start, or the same exam twice in the file.
pub fn add_calendar_exams(
    edit: &mut Editing,
    timetable: Id<Timetable>,
    exams: &[(ImportedExam, ExamSubject)],
    mut new_id: impl FnMut() -> Uuid,
) -> Result<usize, EditError> {
    edit.whole(|edit| {
        edit.get(timetable)?;
        let subjects = edit.live(|subject: &Subject| subject.timetable_id == timetable);
        let key =
            |title: &str, date: LocalDate, start: Option<LocalTime>| (fold(title), date, start);
        let own = edit.live(|exam: &Exam| exam.timetable_id == Some(timetable));
        let own = own
            .iter()
            .map(|exam| key(&exam.title, exam.date, exam.start));
        let mut seen: HashSet<_> = own.collect();
        let mut skipped = 0;
        for (exam, subject) in exams {
            if !seen.insert(key(&exam.title, exam.date, exam.start)) {
                skipped += 1;
                continue;
            }
            let subject = match subject {
                ExamSubject::Chosen(subject) => *subject,
                ExamSubject::Named => {
                    let names = subjects.iter().map(|subject| &*subject.name);
                    exam_subject(&exam.title, names).map(|index| subjects[index].id)
                }
            };
            edit.put(&stored(Id::new(new_id()), exam, timetable, subject))?;
        }
        Ok(skipped)
    })
}
