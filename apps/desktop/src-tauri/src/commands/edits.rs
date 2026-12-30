// SPDX-License-Identifier: AGPL-3.0-only
//! The commands that change the planner. Each reads its form, runs one edit of the core through [`AppState::change`] and
//! answers with what differs, or with why it was refused. Only what the rules of the planner refuse is an answer; a
//! request that the interface should never send, and a store that fails, are a [`CommandError`].

use std::cell::Cell;

use serde::Serialize;
use tabula_core::mutations::absences::{clear_absence, mark_absence};
use tabula_core::mutations::day_changes::{add_day_change, delete_day_change};
use tabula_core::mutations::exams::{ExamForm, delete_exam, save_exam};
use tabula_core::mutations::lessons::{LessonForm, delete_lesson, save_lesson};
use tabula_core::mutations::subjects::{SubjectForm, delete_subject, save_subject};
use tabula_core::mutations::tasks::{TaskForm, complete_task, delete_task, reopen_task, save_task};
use tabula_core::mutations::terms::{TermsForm, save_terms};
use tabula_core::mutations::timetables::{
    TimetableForm, add_timetable, delete_timetable, save_timetable, set_active_timetable,
};
use tabula_core::mutations::validation::{Issue, IssueCode, Severity};
use tabula_core::mutations::{EditError, Editing, Problem, SkipReason, Stored};
use tabula_core::{
    CalendarBreak, Database, EntityType, Exam, Id, Lesson, LocalDate, ScheduleOverride, Subject,
    TaskItem, Term, Timetable, Uuid, derived_uuid,
};
use tabula_store::Outcome;
use ts_rs::TS;

use super::forms::{
    AnyForm, Check, DayChangeInput, ExamInput, FieldError, FieldProblem, Input, LessonInput,
    NewTimetableInput, SubjectInput, TaskInput, TermsInput, TimetableInput, keeps_validity, new_id,
};
use super::{CommandError, ErrorCode, views};
use crate::state::{AppState, ChangeError, Changed, Step};

macro_rules! answer {
    ($($(#[$meta:meta])* struct $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct $name { $($(#[$field_meta])* pub $field: $type),* }
    )*};
}

answer! {
    /// How many records of a type differ now: what the interface has to read again.
    struct ChangedCount {
        /// `task`, `exam`, `subject`, `lesson`, `scheduleOverride`, `settings`, …
        entity: String,
        count: u32,
    }

    /// Something odd in the data. No text of the user.
    struct IssueView {
        entity: String,
        id: String,
        /// The subtask or period.
        child: Option<String>,
        /// The record that is missing, deleted or foreign.
        related: Option<String>,
        /// The key of the record in the data format, for example `subjectID`.
        field: String,
        /// `danglingReference`, `referencesDeletedEntity`, `overlappingPeriods`, …
        code: String,
        is_error: bool,
    }

    /// The codes of the edits that undo and redo would take next, for example `task.create`; absent when there is none.
    struct UndoHistory { undo: Option<String>, redo: Option<String> }

    /// A saved edit. Without `changed`, the data was already like this.
    struct Saved {
        /// The record that the command was about; the new one after a creation.
        id: String,
        changed: Vec<ChangedCount>,
        /// New problems that did not stand in the way.
        warnings: Vec<IssueView>,
        history: UndoHistory,
    }

    struct Refusal {
        reason: RefusalReason,
        /// What to show beside the fields.
        fields: Vec<FieldError>,
        /// `rejected` only: every new error, also in other records.
        issues: Vec<IssueView>,
        /// `inUse` only: how many lessons or day changes need the record.
        count: Option<u32>,
    }

    /// The record is no longer as it was when the form was opened, and the form cannot be merged into it: a value that it
    /// keeps from then is not allowed any more. Show both. To save, send `current` as `opened` with a new form.
    struct ChangedMeanwhile {
        /// The form as it was sent, with everything the student wrote.
        yours: AnyForm,
        /// What is stored now.
        current: AnyForm,
    }

    /// Something that an undo left as it is.
    struct SkippedView { entity: String, id: String, reason: SkippedReason }

    struct UndoAnswer {
        outcome: UndoOutcome,
        /// The code of the edit.
        label: Option<String>,
        changed: Vec<ChangedCount>,
        /// What was not taken back, and why.
        skipped: Vec<SkippedView>,
        /// Show them: a record can come back with an old error, or refer to one that is deleted.
        warnings: Vec<IssueView>,
        refusal: Option<Refusal>,
        history: UndoHistory,
    }

    struct DayChangeView {
        id: String,
        date: String,
        /// Absent for a change of a newer app version.
        change: Option<DayChangeInput>,
    }

    /// The changes to single dates of a timetable, by date.
    struct DayChangeList { changes: Vec<DayChangeView> }
}

/// Whether an edit was saved. If not, nothing has changed. A form of a record that changed meanwhile is normally saved: the
/// student's fields are written, the others keep their newer values.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum EditAnswer {
    Saved(Saved),
    Refused(Refusal),
    Changed(Box<ChangedMeanwhile>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RefusalReason {
    /// The form is not complete or not right: see `fields`.
    Invalid,
    /// There is no such record.
    NotFound,
    /// It was deleted meanwhile. Offer to save the form as a new one, or its text is lost.
    Deleted,
    /// Lessons or day changes need what the edit would remove.
    InUse,
    /// The only timetable cannot be deleted.
    LastTimetable,
    /// The timetable is archived: restore it first.
    Archived,
    /// The data would have new errors.
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SkippedReason {
    /// Deleted since: it stays deleted.
    DeletedSince,
    /// A part has changed since and stays: fields with a newer value, or a subtask that was deleted. The rest went back.
    ChangedSince,
    /// It is not in the data any more.
    Missing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum UndoOutcome {
    Done,
    /// Only a part went back: see `skipped`.
    Partly,
    /// There is no edit to undo or repeat.
    Nothing,
    /// Everything the edit did has been changed again since. The next undo takes the edit before it.
    NothingLeft,
    /// The result is not allowed: see `refusal`. The next undo takes the edit before it.
    Refused,
}

/// Why a command ends early.
enum Stop {
    Refused(Refusal),
    Changed(Box<ChangedMeanwhile>),
    Failed(CommandError),
}

impl From<CommandError> for Stop {
    fn from(error: CommandError) -> Self {
        Stop::Failed(error)
    }
}

type Answer = Result<EditAnswer, CommandError>;

fn answer(done: Result<Saved, Stop>) -> Answer {
    match done {
        Ok(saved) => Ok(EditAnswer::Saved(saved)),
        Err(Stop::Refused(refusal)) => Ok(EditAnswer::Refused(refusal)),
        Err(Stop::Changed(both)) => Ok(EditAnswer::Changed(both)),
        Err(Stop::Failed(error)) => Err(error),
    }
}

fn invalid(message: &'static str) -> CommandError {
    CommandError::new(ErrorCode::InvalidArgument, message)
}

/// An ID that the interface got from us: a wrong one is a bug, not something the student typed.
fn parse_id<E>(id: &str) -> Result<Id<E>, CommandError> {
    id.parse().map_err(|_| invalid("That is not an ID."))
}

/// Which fields of a form a problem belongs to.
#[derive(Default)]
struct Fields {
    end: &'static str,
    range: &'static str,
    /// The record that the form is about.
    id: Option<Uuid>,
    /// Where the items of a list are: ID, list and position.
    items: Vec<(Uuid, &'static str, usize)>,
}

impl Fields {
    fn of<I: Input>() -> Self {
        Fields {
            end: I::END,
            range: I::RANGE,
            ..Fields::default()
        }
    }

    fn field(&self, problem: Problem) -> &'static str {
        match problem {
            Problem::TitleMissing => "title",
            Problem::NameMissing => "name",
            Problem::NextLessonNeedsSubject | Problem::SubjectMissing => "subjectId",
            Problem::NextLessonNotFound | Problem::RepeatNeedsDue => "due",
            Problem::UntilBeforeDue => "repeat",
            Problem::TooManyParts => "subtasks",
            Problem::EndNotAfterStart => self.end,
            Problem::RangeEmpty => self.range,
            Problem::GradeInvalid => "value",
            Problem::WeightInvalid => "weight",
            Problem::PeriodMissing => "slot",
            Problem::TermsMissing => "validity",
            Problem::NothingChanged => "change",
            Problem::DaysMissing => "enabledDays",
            Problem::SchoolDaysMissing
            | Problem::RotationHasLessons
            | Problem::CycleTooShort
            | Problem::CycleTooLong => "rotation",
            Problem::LessonPeriodMissing => "periods",
            Problem::ContinuesItself => "continuesSubjectId",
            Problem::NotScheduled | Problem::LessonCancelled | Problem::NotStarted => "date",
        }
    }

    /// The field of the form behind a key of the data format.
    fn of_issue(key: &'static str) -> &'static str {
        match key {
            "subjectID" => "subjectId",
            "timetableID" => "timetableId",
            "linkedLesson" => "due",
            "repeatRule" => "repeat",
            "occurrence" => "day",
            "occurrence.cycleWeeks" => "cycleWeeks",
            "timeStructure" => "times",
            key => key.split('.').next().unwrap_or(key),
        }
    }

    fn refusal(&self, error: EditError) -> Result<Refusal, CommandError> {
        let error_at = |field: &str, index, problem| FieldError {
            field: field.to_owned(),
            index,
            problem,
        };
        let mut refusal = Refusal {
            reason: RefusalReason::Invalid,
            fields: Vec::new(),
            issues: Vec::new(),
            count: None,
        };
        match error {
            EditError::Invalid(problems) => {
                let errors = problems.into_iter();
                refusal.fields = errors
                    .map(|problem| error_at(self.field(problem), None, problem.into()))
                    .collect();
            }
            EditError::InvalidItems(problems) => {
                refusal.fields = problems
                    .into_iter()
                    .map(|(id, problem)| {
                        let found = self.items.iter().find(|item| item.0 == id);
                        let index = found.and_then(|item| u32::try_from(item.2).ok());
                        let list = found.map_or(self.field(problem), |item| item.1);
                        error_at(list, index, problem.into())
                    })
                    .collect();
            }
            EditError::NotFound { .. } => refusal.reason = RefusalReason::NotFound,
            EditError::Deleted { .. } => refusal.reason = RefusalReason::Deleted,
            EditError::InUse { count, .. } => {
                refusal.reason = RefusalReason::InUse;
                refusal.count = Some(number(count));
            }
            EditError::LastTimetable => refusal.reason = RefusalReason::LastTimetable,
            EditError::Archived(_) => refusal.reason = RefusalReason::Archived,
            EditError::Rejected(issues) => {
                refusal.reason = RefusalReason::Rejected;
                let own = issues.iter().filter(|issue| Some(issue.id) == self.id);
                let fields = own.map(|issue| {
                    let problem = match issue.code {
                        IssueCode::DanglingReference => FieldProblem::NotFound,
                        _ => FieldProblem::Invalid,
                    };
                    error_at(Self::of_issue(issue.field), None, problem)
                });
                refusal.fields = fields.collect();
                refusal.issues = issues.iter().map(issue_view).collect();
            }
            EditError::Stamping(_) => {
                let message = "The change was not saved.";
                return Err(CommandError::new(ErrorCode::StorageUnavailable, message));
            }
        }
        Ok(refusal)
    }
}

fn number(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn issue_view(issue: &Issue) -> IssueView {
    let text = |id: Option<Uuid>| id.map(|id| id.to_string());
    IssueView {
        entity: issue.entity.to_owned(),
        id: issue.id.to_string(),
        child: text(issue.child),
        related: text(issue.related),
        field: issue.field.to_owned(),
        code: issue.code.as_str().to_owned(),
        is_error: issue.severity == Severity::Error,
    }
}

fn counts(changed: &[(EntityType, Uuid)]) -> Vec<ChangedCount> {
    let types = EntityType::ALL.iter();
    let count = |entity: &EntityType| ChangedCount {
        entity: entity.as_str().to_owned(),
        count: number(changed.iter().filter(|item| item.0 == *entity).count()),
    };
    types.map(count).filter(|item| item.count > 0).collect()
}

pub fn history(state: &AppState) -> Result<UndoHistory, CommandError> {
    let (undo, redo) = state.undo_labels()?;
    Ok(UndoHistory { undo, redo })
}

/// After a change: it is saved, so a history that cannot be read must not look like a failure.
fn history_after(state: &AppState) -> UndoHistory {
    history(state).unwrap_or(UndoHistory {
        undo: None,
        redo: None,
    })
}

type Change<'a> = dyn Fn(&mut Editing) -> Result<(), EditError> + 'a;

fn run(
    state: &AppState,
    label: &'static str,
    id: Uuid,
    fields: Fields,
    change: &Change,
) -> Result<Saved, Stop> {
    match state.change(Step::Edit(label, change)) {
        Ok(done) => Ok(Saved {
            id: id.to_string(),
            changed: counts(&done.changed),
            warnings: done.warnings.iter().map(issue_view).collect(),
            history: history_after(state),
        }),
        Err(ChangeError::Failed(error)) => Err(Stop::Failed(error)),
        Err(ChangeError::Refused(error)) => {
            let id = Some(id);
            let refusal = Fields { id, ..fields }.refusal(error)?;
            Err(Stop::Refused(refusal))
        }
    }
}

/// What `check` found, as a refusal.
fn checked<T>(value: Option<T>, check: Check) -> Result<T, Stop> {
    match value {
        Some(value) if check.errors.is_empty() => Ok(value),
        _ => Err(Stop::Refused(Refusal {
            reason: RefusalReason::Invalid,
            fields: check.errors,
            issues: Vec::new(),
            count: None,
        })),
    }
}

fn read<I: Input>(form: &I, stored: Option<&I>) -> Result<I::Form, Stop> {
    let mut check = Check::default();
    checked(form.read(stored, &mut check), check)
}

/// The opened form and the new one. `current` is the live record as it is now, if there is one.
fn read_both<I: Input>(
    opened: &I,
    form: &I,
    current: Option<&I>,
) -> Result<(I::Form, I::Form), Stop> {
    // It is only compared and never written, so it may hold whatever was stored when it was opened. It came from us: one
    // that cannot be read at all is a bug of the interface.
    let before = read(opened, Some(opened));
    let before = before.map_err(|_| invalid("The opened form is not valid."))?;
    match read(form, Some(current.unwrap_or(opened))) {
        Ok(form) => Ok((before, form)),
        Err(refused) => match current {
            // Good for the record that was opened, so it is not the student's mistake.
            Some(current) if read(form, Some(opened)).is_ok() => {
                Err(Stop::Changed(Box::new(ChangedMeanwhile {
                    yours: I::ANY(form.clone()),
                    current: I::ANY(current.clone()),
                })))
            }
            _ => Err(refused),
        },
    }
}

/// Creates a record, or saves the form of the one in `target`, with the form as it was opened.
fn save<E: Stored, I: Input>(
    state: &AppState,
    label: &'static str,
    target: Option<(&str, &I)>,
    form: &I,
    of: fn(&E) -> I::Form,
    save: impl Fn(&mut Editing, Id<E>, Option<&I::Form>, &I::Form) -> Result<(), EditError>,
) -> Result<Saved, Stop> {
    let (id, opened, form) = match target {
        None => (Id::new(new_id()?), None, read(form, None)?),
        Some((id, opened)) => {
            let id = parse_id::<E>(id)?;
            let data = state.data()?;
            let mut records = E::all(&data).iter();
            let current = records.find(|record| record.id() == id && !record.is_deleted());
            let current = current.map(|record| I::of(&of(record)));
            let (opened, form) = read_both(opened, form, current.as_ref())?;
            (id, Some(opened), form)
        }
    };
    let change = |edit: &mut Editing| save(edit, id, opened.as_ref(), &form);
    run(state, label, id.uuid(), Fields::of::<I>(), &change)
}

fn delete<E: Stored>(
    state: &AppState,
    label: &'static str,
    id: &str,
    delete: fn(&mut Editing, Id<E>) -> Result<(), EditError>,
) -> Answer {
    let id = parse_id::<E>(id)?;
    let change = |edit: &mut Editing| match delete(edit, id) {
        // Deleted elsewhere meanwhile: just what the student wants.
        Err(EditError::Deleted { id: gone, .. }) if gone == id.uuid() => Ok(()),
        done => done,
    };
    answer(run(state, label, id.uuid(), Fields::default(), &change))
}

/// The live record with this ID, for its form.
fn open<E: Stored, I: Input>(
    state: &AppState,
    id: &str,
    of: fn(&E) -> I::Form,
) -> Result<I, CommandError> {
    let id = parse_id::<E>(id)?;
    let data = state.data()?;
    let mut records = E::all(&data).iter();
    let record = records.find(|record| record.id() == id && !record.is_deleted());
    let missing = || CommandError::new(ErrorCode::NotFound, "There is no such record.");
    Ok(I::of(&of(record.ok_or_else(missing)?)))
}

/// The timetable of a record that is being edited.
fn timetable_of<E: Stored>(
    edit: &Editing,
    id: Id<E>,
    timetable: fn(&E) -> Id<Timetable>,
) -> Result<Id<Timetable>, EditError> {
    let mut records = E::all(edit.database()).iter();
    let record = records.find(|record| record.id() == id);
    let (entity, id) = (E::TYPE, id.uuid());
    let missing = EditError::NotFound { entity, id };
    record.map(timetable).ok_or(missing)
}

pub fn task_form(state: &AppState, id: &str) -> Result<TaskInput, CommandError> {
    open(state, id, TaskForm::of)
}

pub fn create_task(state: &AppState, form: &TaskInput) -> Answer {
    answer(save(
        state,
        "task.create",
        None,
        form,
        TaskForm::of,
        save_task,
    ))
}

pub fn update_task(state: &AppState, id: &str, opened: &TaskInput, form: &TaskInput) -> Answer {
    let target = Some((id, opened));
    answer(save(
        state,
        "task.update",
        target,
        form,
        TaskForm::of,
        save_task,
    ))
}

pub fn delete_task_command(state: &AppState, id: &str) -> Answer {
    delete(state, "task.delete", id, delete_task)
}

pub fn toggle_task(state: &AppState, id: &str, is_done: bool) -> Answer {
    let id: Id<TaskItem> = parse_id(id)?;
    let (label, change): (_, fn(&mut Editing, _) -> _) = match is_done {
        true => ("task.complete", complete_task),
        false => ("task.reopen", reopen_task),
    };
    let fields = Fields::default();
    answer(run(state, label, id.uuid(), fields, &|edit| {
        change(edit, id)
    }))
}

pub fn exam_form(state: &AppState, id: &str) -> Result<ExamInput, CommandError> {
    open(state, id, ExamForm::of)
}

pub fn create_exam(state: &AppState, form: &ExamInput) -> Answer {
    answer(save(
        state,
        "exam.create",
        None,
        form,
        ExamForm::of,
        save_exam,
    ))
}

pub fn update_exam(state: &AppState, id: &str, opened: &ExamInput, form: &ExamInput) -> Answer {
    let target = Some((id, opened));
    answer(save(
        state,
        "exam.update",
        target,
        form,
        ExamForm::of,
        save_exam,
    ))
}

pub fn delete_exam_command(state: &AppState, id: &str) -> Answer {
    delete::<Exam>(state, "exam.delete", id, delete_exam)
}

pub fn subject_form(state: &AppState, id: &str) -> Result<SubjectInput, CommandError> {
    open(state, id, SubjectForm::of)
}

pub fn create_subject(state: &AppState, timetable_id: &str, form: &SubjectInput) -> Answer {
    let timetable = parse_id(timetable_id)?;
    // The order that the student sees. It is written down when some subjects have no position yet.
    let shown = views::library_view(&*state.data()?).subjects;
    let shown = shown.iter().filter_map(|item| item.subject.id.parse().ok());
    let shown: Vec<Id<Subject>> = shown.collect();
    let create = |edit: &mut Editing, id, _: Option<&SubjectForm>, form: &SubjectForm| {
        save_subject(edit, id, timetable, &shown, None, form)
    };
    answer(save(
        state,
        "subject.create",
        None,
        form,
        SubjectForm::of,
        create,
    ))
}

pub fn update_subject(
    state: &AppState,
    id: &str,
    opened: &SubjectInput,
    form: &SubjectInput,
) -> Answer {
    let update = |edit: &mut Editing, id, opened: Option<&SubjectForm>, form: &SubjectForm| {
        let timetable = timetable_of(edit, id, |subject: &Subject| subject.timetable_id)?;
        save_subject(edit, id, timetable, &[], opened, form)
    };
    let target = Some((id, opened));
    answer(save(
        state,
        "subject.update",
        target,
        form,
        SubjectForm::of,
        update,
    ))
}

pub fn delete_subject_command(state: &AppState, id: &str) -> Answer {
    delete(state, "subject.delete", id, delete_subject)
}

pub fn lesson_form(state: &AppState, id: &str) -> Result<LessonInput, CommandError> {
    open(state, id, LessonForm::of)
}

pub fn create_lesson(state: &AppState, timetable_id: &str, form: &LessonInput) -> Answer {
    let timetable = parse_id(timetable_id)?;
    let create = |edit: &mut Editing, id, _: Option<&LessonForm>, form: &LessonForm| {
        keeps_validity(None, form)?;
        save_lesson(edit, id, timetable, None, form)
    };
    answer(save(
        state,
        "lesson.create",
        None,
        form,
        LessonForm::of,
        create,
    ))
}

pub fn update_lesson(
    state: &AppState,
    id: &str,
    opened: &LessonInput,
    form: &LessonInput,
) -> Answer {
    let update = |edit: &mut Editing, id, opened: Option<&LessonForm>, form: &LessonForm| {
        keeps_validity(opened, form)?;
        let timetable = timetable_of(edit, id, |lesson: &Lesson| lesson.timetable_id)?;
        save_lesson(edit, id, timetable, opened, form)
    };
    let target = Some((id, opened));
    answer(save(
        state,
        "lesson.update",
        target,
        form,
        LessonForm::of,
        update,
    ))
}

pub fn delete_lesson_command(state: &AppState, id: &str) -> Answer {
    delete(state, "lesson.delete", id, delete_lesson)
}

pub fn day_changes(state: &AppState, timetable_id: &str) -> Result<DayChangeList, CommandError> {
    let timetable: Id<Timetable> = parse_id(timetable_id)?;
    let data = state.data()?;
    let own = |item: &&ScheduleOverride| !item.meta.is_deleted && item.timetable_id == timetable;
    let mut changes: Vec<_> = data.overrides.iter().filter(own).collect();
    changes.sort_by_key(|item| (item.date, item.id));
    let view = |item: &ScheduleOverride| DayChangeView {
        id: item.id.to_string(),
        date: item.date.to_string(),
        change: DayChangeInput::of(&item.change),
    };
    let changes = changes.into_iter().map(view).collect();
    Ok(DayChangeList { changes })
}

pub fn create_day_change(
    state: &AppState,
    timetable_id: &str,
    date: &str,
    change: &DayChangeInput,
) -> Answer {
    let timetable = parse_id(timetable_id)?;
    let id: Id<ScheduleOverride> = Id::new(new_id()?);
    let mut check = Check::default();
    let (date, change) = (check.parse("date", date), change.read(&mut check));
    let (date, change) = match checked(date.zip(change), check) {
        Ok(form) => form,
        Err(stop) => return answer(Err(stop)),
    };
    let fields = Fields {
        end: "slot",
        ..Fields::default()
    };
    let add = |edit: &mut Editing| add_day_change(edit, id, timetable, date, &change);
    answer(run(state, "dayChange.create", id.uuid(), fields, &add))
}

pub fn delete_day_change_command(state: &AppState, id: &str) -> Answer {
    delete(state, "dayChange.delete", id, delete_day_change)
}

pub fn set_absence(state: &AppState, lesson_id: &str, date: &str, is_absent: bool) -> Answer {
    let lesson: Id<Lesson> = parse_id(lesson_id)?;
    let date: LocalDate = date
        .parse()
        .map_err(|_| invalid("A date has the form yyyy-MM-dd."))?;
    let (label, change): (_, fn(&mut Editing, _, _) -> _) = match is_absent {
        true => ("absence.mark", mark_absence),
        false => ("absence.clear", clear_absence),
    };
    let change = |edit: &mut Editing| change(edit, lesson, date);
    answer(run(state, label, lesson.uuid(), Fields::default(), &change))
}

pub fn terms_form(state: &AppState, timetable_id: &str) -> Result<TermsInput, CommandError> {
    let timetable = parse_id(timetable_id)?;
    Ok(stored_terms(&*state.data()?, timetable))
}

fn stored_terms(data: &Database, timetable: Id<Timetable>) -> TermsInput {
    TermsInput::of(&TermsForm::of(data, timetable))
}

pub fn save_terms_command(
    state: &AppState,
    timetable_id: &str,
    opened: &TermsInput,
    form: &TermsInput,
) -> Answer {
    let timetable = parse_id(timetable_id)?;
    let current = stored_terms(&*state.data()?, timetable);
    let (opened, form) = match read_both(opened, form, Some(&current)) {
        Ok(forms) => forms,
        Err(stop) => return answer(Err(stop)),
    };
    let terms = form.terms.iter().enumerate();
    let breaks = form.breaks.iter().enumerate();
    let terms = terms.map(|(index, item)| (item.id.uuid(), "terms", index));
    let breaks = breaks.map(|(index, item)| (item.id.uuid(), "breaks", index));
    let fields = Fields {
        items: terms.chain(breaks).collect(),
        ..Fields::of::<TermsInput>()
    };
    let save = |edit: &mut Editing| {
        for form in [&opened, &form] {
            refuse_foreign(edit.database(), timetable, form)?;
        }
        save_terms(edit, timetable, &opened, &form)
    };
    answer(run(state, "terms.update", timetable.uuid(), fields, &save))
}

/// The core takes every term and break of the form for one of its timetable. Those of another one are not there for it,
/// deleted ones included.
fn refuse_foreign(
    data: &Database,
    timetable: Id<Timetable>,
    form: &TermsForm,
) -> Result<(), EditError> {
    let is_named = |id: &Id<Term>| form.terms.iter().any(|item| item.id == *id);
    let mut terms = data.terms.iter();
    let term = terms.find(|item| item.timetable_id != timetable && is_named(&item.id));
    let is_named = |id: &Id<CalendarBreak>| form.breaks.iter().any(|item| item.id == *id);
    let mut breaks = data.breaks.iter();
    let item = breaks.find(|item| item.timetable_id != Some(timetable) && is_named(&item.id));
    let term = term.map(|term| (EntityType::Term, term.id.uuid()));
    let item = item.map(|item| (EntityType::CalendarBreak, item.id.uuid()));
    match term.or(item) {
        Some((entity, id)) => Err(EditError::NotFound { entity, id }),
        None => Ok(()),
    }
}

/// IDs for the periods and the bell schedule that come with a timetable.
fn ids(seed: Uuid) -> impl FnMut() -> Uuid {
    let count = Cell::new(0);
    move || {
        count.set(count.get() + 1);
        derived_uuid(&format!("{seed}/{}", count.get()))
    }
}

pub fn timetable_form(state: &AppState, id: &str) -> Result<TimetableInput, CommandError> {
    open(state, id, TimetableForm::of)
}

pub fn create_timetable(state: &AppState, form: &NewTimetableInput) -> Answer {
    let (id, seed) = (Id::new(new_id()?), new_id()?);
    let mut check = Check::default();
    let new = form.read(&mut check);
    let new = match checked(new, check) {
        Ok(new) => new,
        Err(stop) => return answer(Err(stop)),
    };
    let fields = Fields {
        range: "schoolYear",
        ..Fields::default()
    };
    // As in the apps, a new timetable is the active one from the start.
    let create = |edit: &mut Editing| {
        add_timetable(edit, id, &new, ids(seed))?;
        set_active_timetable(edit, id)
    };
    answer(run(state, "timetable.create", id.uuid(), fields, &create))
}

/// `bell_name` names the bell schedule that is made when the form turns free times into periods.
pub fn update_timetable(
    state: &AppState,
    id: &str,
    opened: &TimetableInput,
    form: &TimetableInput,
    bell_name: &str,
) -> Answer {
    if bell_name.chars().nth(100).is_some() {
        return Err(invalid("The name of the bell schedule is too long."));
    }
    let seed = new_id()?;
    let update = |edit: &mut Editing, id, opened: Option<&TimetableForm>, form: &TimetableForm| {
        save_timetable(edit, id, opened.unwrap_or(form), form, bell_name, ids(seed))
    };
    let (label, target) = ("timetable.update", Some((id, opened)));
    answer(save(state, label, target, form, TimetableForm::of, update))
}

pub fn delete_timetable_command(state: &AppState, id: &str) -> Answer {
    delete(state, "timetable.delete", id, delete_timetable)
}

pub fn take_back(state: &AppState, step: Step<'_>) -> Result<UndoAnswer, CommandError> {
    match state.change(step) {
        Ok(done) => undo_answer(done, history_after(state)),
        Err(ChangeError::Failed(error)) => Err(error),
        // The store keeps a refusal of an undo in the outcome.
        Err(ChangeError::Refused(_)) => {
            let message = "The change was not saved.";
            Err(CommandError::new(ErrorCode::StorageUnavailable, message))
        }
    }
}

pub fn undo_answer(done: Changed, history: UndoHistory) -> Result<UndoAnswer, CommandError> {
    let mut refusal = None;
    let outcome = match done.outcome {
        Outcome::Done if done.skipped.is_empty() => UndoOutcome::Done,
        Outcome::Done => UndoOutcome::Partly,
        Outcome::NothingLeft if done.label.is_none() => UndoOutcome::Nothing,
        Outcome::NothingLeft => UndoOutcome::NothingLeft,
        Outcome::Refused(error) => {
            refusal = Some(Fields::default().refusal(error)?);
            UndoOutcome::Refused
        }
    };
    let skipped = done.skipped.iter().map(|item| SkippedView {
        entity: item.entity.as_str().to_owned(),
        id: item.id.to_string(),
        reason: match item.reason {
            SkipReason::DeletedSince => SkippedReason::DeletedSince,
            SkipReason::ChangedSince => SkippedReason::ChangedSince,
            SkipReason::Missing => SkippedReason::Missing,
        },
    });
    Ok(UndoAnswer {
        outcome,
        label: done.label,
        changed: counts(&done.changed),
        skipped: skipped.collect(),
        warnings: done.warnings.iter().map(issue_view).collect(),
        refusal,
        history,
    })
}
