// SPDX-License-Identifier: MIT OR Apache-2.0
//! Exams with their revision sessions, and grades.

use super::study::sessions_of;
use super::{EditError, Editing, Problem, clean, clean_list, clean_option, no_meta, take_changes};
use crate::model::{
    Exam, ExamKind, Grade, Id, LocalDate, LocalTime, Millis, ReminderOverride, Subject, TaskDue,
    TaskKind, Timetable,
};
use crate::sync::obsolete_study_sessions;

/// Everything an exam form shows. For an existing exam, keep the form as it was opened for [`save_exam`].
#[derive(Clone, Debug, PartialEq)]
pub struct ExamForm {
    pub timetable_id: Option<Id<Timetable>>,
    pub subject_id: Option<Id<Subject>>,
    pub title: String,
    pub kind: ExamKind,
    pub date: LocalDate,
    pub start: Option<LocalTime>,
    /// Ignored without a start.
    pub end: Option<LocalTime>,
    pub room: Option<String>,
    pub building: Option<String>,
    /// In the order shown; empty ones are left out.
    pub topics: Vec<String>,
    pub notes: Option<String>,
    pub reminder: Option<ReminderOverride>,
}

impl ExamForm {
    /// The form of a new exam, a week from today.
    pub fn new(subject: Option<&Subject>, today: LocalDate) -> Self {
        ExamForm {
            timetable_id: subject.map(|subject| subject.timetable_id),
            subject_id: subject.map(|subject| subject.id),
            title: String::new(),
            kind: ExamKind::Written,
            date: today.add_days(7),
            start: None,
            end: None,
            room: None,
            building: None,
            topics: Vec::new(),
            notes: None,
            reminder: None,
        }
    }

    pub fn of(exam: &Exam) -> Self {
        ExamForm {
            timetable_id: exam.timetable_id,
            subject_id: exam.subject_id,
            title: exam.title.clone(),
            kind: exam.kind.clone(),
            date: exam.date,
            start: exam.start,
            end: exam.end,
            room: exam.room.clone(),
            building: exam.building.clone(),
            topics: exam.topics.clone(),
            notes: exam.notes.clone(),
            reminder: exam.reminder_override.clone(),
        }
    }
}

/// Creates an exam (`opened` is `None`) or saves the changes of its form.
///
/// Open revision sessions follow: when the exam moves to an earlier date, those on or after it are deleted, and the
/// others take the new title, subject and timetable where they still had the old one.
pub fn save_exam(
    edit: &mut Editing,
    id: Id<Exam>,
    opened: Option<&ExamForm>,
    form: &ExamForm,
) -> Result<(), EditError> {
    edit.whole(|edit| {
        let title = clean(&form.title);
        let end = form.end.filter(|_| form.start.is_some());
        let mut problems = Vec::new();
        if title.is_none() {
            problems.push(Problem::TitleMissing);
        }
        if end.is_some() && end <= form.start {
            problems.push(Problem::EndNotAfterStart);
        }
        let Some(title) = title.filter(|_| problems.is_empty()) else {
            return Err(EditError::Invalid(problems));
        };
        let old = edit.get(id).ok();
        let new = Exam {
            id,
            meta: no_meta(),
            timetable_id: None,
            subject_id: None,
            title: String::new(),
            kind: ExamKind::Written,
            date: form.date,
            start: None,
            end: None,
            room: None,
            building: None,
            topics: Vec::new(),
            notes: None,
            reminder_override: None,
            completed_at: None,
            extra: Default::default(),
        };
        let mut exam = edit.target(id, opened.is_none(), new)?;
        take_changes!(form, opened => exam {
            timetable_id: form.timetable_id,
            subject_id: form.subject_id,
            title: title,
            kind: form.kind.clone(),
            date: form.date,
            room: clean_option(&form.room),
            building: clean_option(&form.building),
            topics: clean_list(&form.topics),
            notes: clean_option(&form.notes),
        });
        if opened.is_none_or(|opened| (opened.start, opened.end) != (form.start, form.end)) {
            (exam.start, exam.end) = (form.start, end);
        }
        if opened.is_none_or(|opened| opened.reminder != form.reminder) {
            exam.reminder_override = form.reminder.clone();
        }
        edit.put(&exam)?;

        let Some(old) = old else { return Ok(()) };
        for task in sessions_of(&edit.database, id) {
            if task.completed_at.is_some() || edit.is_archived(task.timetable_id) {
                continue;
            }
            let date = task.due.as_ref().and_then(TaskDue::date);
            if exam.date < old.date && date.is_some_and(|date| date >= exam.date) {
                edit.delete(task.id)?;
                continue;
            }
            let mut edited = task.clone();
            if task.title == old.title {
                edited.title.clone_from(&exam.title);
            }
            if task.subject_id == old.subject_id {
                edited.subject_id = exam.subject_id;
            }
            if task.timetable_id == old.timetable_id {
                edited.timetable_id = exam.timetable_id;
            }
            if edited != task {
                edit.put(&edited)?;
            }
        }
        Ok(())
    })
}

/// Marks an exam as done now. From its day on, open revision sessions have no purpose any more and are deleted.
pub fn complete_exam(edit: &mut Editing, id: Id<Exam>) -> Result<(), EditError> {
    edit.whole(|edit| {
        let mut exam = edit.get(id)?;
        if exam.completed_at.is_some() {
            return Ok(());
        }
        exam.completed_at = Millis::new(edit.now);
        edit.put(&exam)?;
        for task in obsolete_study_sessions(&edit.database, edit.today()) {
            let session = edit.get(task)?;
            if session.exam_id == Some(id) && !edit.is_archived(session.timetable_id) {
                edit.delete(task)?;
            }
        }
        Ok(())
    })
}

/// Deletes the open revision sessions of all exams that are finished and over. For the start of the app and a new day.
/// Those of archived timetables stay.
pub fn delete_obsolete_sessions(edit: &mut Editing) -> Result<(), EditError> {
    edit.whole(|edit| {
        for task in obsolete_study_sessions(&edit.database, edit.today()) {
            let timetable = edit.get(task)?.timetable_id;
            if !edit.is_archived(timetable) {
                edit.delete(task)?;
            }
        }
        Ok(())
    })
}

/// Opens a finished exam again. Sessions that went with it do not come back; the undo of the completion restores them.
pub fn reopen_exam(edit: &mut Editing, id: Id<Exam>) -> Result<(), EditError> {
    let mut exam = edit.get(id)?;
    exam.completed_at = None;
    edit.put(&exam)
}

/// Deletes an exam and its open revision sessions. Finished sessions and grades stay without the link. Open sessions of an
/// archived timetable, which the exam once belonged to, stay as they are; so they do in all functions here.
pub fn delete_exam(edit: &mut Editing, id: Id<Exam>) -> Result<(), EditError> {
    edit.whole(|edit| {
        edit.get(id)?;
        for mut task in edit.live(|task: &crate::model::TaskItem| task.exam_id == Some(id)) {
            if task.kind == TaskKind::Study && task.completed_at.is_none() {
                if !edit.is_archived(task.timetable_id) {
                    edit.delete(task.id)?;
                }
            } else {
                task.exam_id = None;
                edit.unlinked.insert(task.id.uuid());
                edit.put(&task)?;
            }
        }
        for mut grade in edit.live(|grade: &Grade| grade.exam_id == Some(id)) {
            grade.exam_id = None;
            edit.unlinked.insert(grade.id.uuid());
            edit.put(&grade)?;
        }
        edit.delete(id)
    })
}

/// Everything a grade form shows. The numbers are the text that the user typed.
#[derive(Clone, Debug, PartialEq)]
pub struct GradeForm {
    /// Its timetable becomes the one of the grade.
    pub subject_id: Option<Id<Subject>>,
    /// May be empty.
    pub title: String,
    pub value: String,
    pub weight: String,
    pub date: LocalDate,
    /// Set when the grade is made from a finished exam; not to be edited.
    pub exam_id: Option<Id<Exam>>,
}

impl GradeForm {
    /// The form of a new grade, for an exam with its title, subject and date.
    pub fn new(subject: Option<Id<Subject>>, exam: Option<&Exam>, today: LocalDate) -> Self {
        GradeForm {
            subject_id: subject.or(exam.and_then(|exam| exam.subject_id)),
            title: exam.map(|exam| exam.title.clone()).unwrap_or_default(),
            value: String::new(),
            weight: "1".to_owned(),
            date: exam.map_or(today, |exam| exam.date.min(today)),
            exam_id: exam.map(|exam| exam.id),
        }
    }

    /// The numbers with a decimal point.
    pub fn of(grade: &Grade) -> Self {
        GradeForm {
            subject_id: Some(grade.subject_id),
            title: grade.title.clone(),
            value: hundredths_text(grade.value_hundredths),
            weight: hundredths_text(grade.weight_hundredths),
            date: grade.date,
            exam_id: grade.exam_id,
        }
    }
}

pub(super) fn hundredths_text(hundredths: i64) -> String {
    let (whole, rest) = (hundredths / 100, hundredths % 100);
    match (rest, rest % 10) {
        (0, _) => whole.to_string(),
        (_, 0) => format!("{whole}.{}", rest / 10),
        _ => format!("{whole}.{rest:02}"),
    }
}

/// Reads "1", "1.5" or "1,25" as hundredths. `None` for anything else, also for more than two decimals or six digits.
pub fn parse_hundredths(text: &str) -> Option<i64> {
    let text = text.trim_matches(crate::schedule::is_space);
    let mut parts = text.split(['.', ',', '．', '，']);
    let (whole, decimals) = (parts.next()?, parts.next());
    let whole_length = whole.chars().count();
    let decimals = decimals.unwrap_or("0");
    let decimals_length = decimals.chars().count();
    if parts.next().is_some()
        || !(1..=6).contains(&whole_length)
        || !(1..=2).contains(&decimals_length)
    {
        return None;
    }
    let digit = |character: char| {
        // Digits of full width too: Japanese and Chinese input methods write them.
        let wide = u32::from(character).checked_sub(u32::from('０'));
        character.to_digit(10).or(wide.filter(|digit| *digit < 10))
    };
    let padding = if decimals_length == 1 { "0" } else { "" };
    let digits = whole.chars().chain(decimals.chars()).chain(padding.chars());
    digits
        .map(digit)
        .try_fold(0, |value, digit| Some(value * 10 + i64::from(digit?)))
}

/// Creates a grade (`opened` is `None`) or saves the changes of its form.
pub fn save_grade(
    edit: &mut Editing,
    id: Id<Grade>,
    opened: Option<&GradeForm>,
    form: &GradeForm,
) -> Result<(), EditError> {
    // A grade can outlive its subject on another device; then only a new choice needs one.
    let is_new_subject = opened.is_none_or(|opened| opened.subject_id != form.subject_id);
    let subject = form.subject_id.filter(|_| is_new_subject);
    let subject = subject.and_then(|id| edit.get(id).ok());
    let value = parse_hundredths(&form.value).filter(|value| (0..=100_000).contains(value));
    let weight = parse_hundredths(&form.weight).filter(|weight| (1..=10_000).contains(weight));
    let problems: Vec<_> = [
        (is_new_subject && subject.is_none(), Problem::SubjectMissing),
        (value.is_none(), Problem::GradeInvalid),
        (weight.is_none(), Problem::WeightInvalid),
    ]
    .into_iter()
    .filter_map(|(is_wrong, problem)| is_wrong.then_some(problem))
    .collect();
    let (Some(value), Some(weight), true) = (value, weight, problems.is_empty()) else {
        return Err(EditError::Invalid(problems));
    };
    let mut grade = match (&subject, opened) {
        (Some(subject), None) => {
            let new = Grade {
                id,
                meta: no_meta(),
                timetable_id: subject.timetable_id,
                subject_id: subject.id,
                title: String::new(),
                value_hundredths: value,
                weight_hundredths: weight,
                date: form.date,
                exam_id: form.exam_id,
                extra: Default::default(),
            };
            edit.target(id, true, new)?
        }
        _ => edit.get(id)?,
    };
    take_changes!(form, opened => grade {
        title: clean(&form.title).unwrap_or_default(),
        date: form.date,
    });
    if let Some(subject) = subject {
        (grade.subject_id, grade.timetable_id) = (subject.id, subject.timetable_id);
    }
    if opened.is_none_or(|opened| opened.value != form.value) {
        grade.value_hundredths = value;
    }
    if opened.is_none_or(|opened| opened.weight != form.weight) {
        grade.weight_hundredths = weight;
    }
    edit.put(&grade)
}

pub fn delete_grade(edit: &mut Editing, id: Id<Grade>) -> Result<(), EditError> {
    edit.get(id)?;
    edit.delete(id)
}
