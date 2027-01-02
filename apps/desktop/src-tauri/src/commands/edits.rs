// SPDX-License-Identifier: AGPL-3.0-only
//! The commands that change the planner. Each reads its form, runs one edit of the core through [`AppState::change`] and
//! answers with what differs, or with why it was refused. Only what the rules of the planner refuse is an answer; a
//! request that the interface should never send, and a store that fails, are a [`CommandError`].

use std::cell::Cell;
use std::collections::{BTreeMap, HashSet};

use serde::Serialize;
use tabula_core::absences::absence_summary;
use tabula_core::mutations::absences::{
    AbsenceSettingsForm, clear_absence, mark_absence, save_absence_settings, set_subject_allowance,
};
use tabula_core::mutations::bells::{BellForm, BellsForm, period_usage, save_bells};
use tabula_core::mutations::day_changes::{add_day_change, delete_day_change};
use tabula_core::mutations::exams::{
    ExamForm, GradeForm, complete_exam, delete_exam, delete_grade, reopen_exam, save_exam,
    save_grade,
};
use tabula_core::mutations::lessons::{LessonForm, delete_lesson, save_lesson};
use tabula_core::mutations::study::{StudyPlanner, sessions_of, set_study_plan};
use tabula_core::mutations::subjects::{SubjectForm, delete_subject, save_subject};
use tabula_core::mutations::tasks::{TaskForm, complete_task, delete_task, reopen_task, save_task};
use tabula_core::mutations::terms::{TermsForm, save_terms};
use tabula_core::mutations::timetables::{
    TimetableForm, add_timetable, archive_timetable, delete_timetable, restore_timetable,
    save_timetable, set_active_timetable,
};
use tabula_core::mutations::validation::{Issue, IssueCode, Severity};
use tabula_core::mutations::{EditError, Editing, Problem, SkipReason, Stored};
use tabula_core::{
    BellSchedule, CalendarBreak, Database, EntityType, Exam, Grade, Id, Lesson, LessonType,
    LocalDate, ScheduleOverride, SourceNote, Subject, TaskItem, Term, Timetable, Uuid,
    derived_uuid,
};
use tabula_store::Outcome;
use ts_rs::TS;

use super::forms::{
    AbsencePeriodInput, AbsenceSettingsInput, AnyForm, BellsInput, Check, DayChangeInput,
    ExamInput, FieldError, FieldProblem, GradeInput, Input, LessonInput, NewTimetableInput,
    StudyOptionsInput, StudySessionInput, SubjectInput, TaskInput, TermsInput, TimetableInput,
    keeps_validity, new_id, read_sessions,
};
use super::types::{SubjectView, TaskView};
use super::{CommandError, ErrorCode, views};
use crate::state::notes::{BlockError, NoteRefusal, RecordType, Refused};
use crate::state::{AppState, ChangeError, Changed, Step};

macro_rules! answer {
    ($($(#[$meta:meta])* struct $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct $name { $($(#[$field_meta])* pub $field: $type),* }
    )*};
}

/// Open and finished revision sessions of an exam, by time. Each is a task: the task commands tick, change and delete it.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StudySessions {
    pub sessions: Vec<TaskView>,
}

/// A missed lesson. `set_absence` with its lesson and date takes the mark away.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AbsenceRecordView {
    pub id: String,
    pub lesson_id: String,
    pub date: String,
    pub subject: Option<SubjectView>,
    pub lesson_type: Option<String>,
    /// The lesson was cancelled after it was marked: ask whether to remove the mark.
    pub is_cancelled: bool,
}

/// The marks of the active timetable in the period that counts, the newest first.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AbsenceList {
    pub records: Vec<AbsenceRecordView>,
}

answer! {
    /// A proposal; nothing is saved. Send `sessions` to `set_study_plan` to make it the plan.
    struct StudyPlanAnswer {
        /// Those that were used: the given ones, or what the dialog opens with.
        options: StudyOptionsInput,
        sessions: Vec<StudySessionInput>,
        /// Sessions that found no place.
        unplaced: u32,
        /// How many there is room for.
        capacity: u32,
    }

    /// The limits that a subject has itself, by lesson type; the empty key is "no type". Others come from the settings.
    struct SubjectAllowances { allowances: BTreeMap<String, i64> }

    struct BellsAnswer {
        /// Absent when the timetable has free times.
        form: Option<BellsInput>,
        /// How many lessons and day changes need a period, by its ID. Such a period cannot be deleted.
        usage: BTreeMap<String, u32>,
    }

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
        /// New problems that did not stand in the way, at most 100.
        warnings: Vec<IssueView>,
        history: UndoHistory,
    }

    struct Refusal {
        reason: RefusalReason,
        /// What to show beside the fields.
        fields: Vec<FieldError>,
        /// `rejected` only: the new errors, also in other records, at most 100.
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
    /// Only for a task that is made in a note.
    Note(NoteRefusal),
    Failed(CommandError),
}

impl From<CommandError> for Stop {
    fn from(error: CommandError) -> Self {
        Stop::Failed(error)
    }
}

pub(super) type Answer = Result<EditAnswer, CommandError>;

fn answer(done: Result<Saved, Stop>) -> Answer {
    match done {
        Ok(saved) => Ok(EditAnswer::Saved(saved)),
        Err(Stop::Refused(refusal)) => Ok(EditAnswer::Refused(refusal)),
        Err(Stop::Changed(both)) => Ok(EditAnswer::Changed(both)),
        Err(Stop::Note(_)) => Err(not_saved()),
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
    items: Vec<(Uuid, String, Option<usize>)>,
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
            Problem::CreditsInvalid => "credits",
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
            "creditsHundredths" => "credits",
            "absenceAllowances" => "allowance",
            "absenceDefaultAllowance" => "defaultAllowance",
            "absenceTypeAllowances" => "typeAllowances",
            "absencePeriod" => "period",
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
                // One period can be in several schedules: its problems come in the order of the form.
                let mut used = HashSet::new();
                for (id, problem) in problems {
                    let mut items = self.items.iter().enumerate();
                    let found = items.find(|(position, item)| {
                        item.0 == id && !used.contains(&(*position, problem))
                    });
                    used.extend(found.map(|(position, _)| (position, problem)));
                    let index = found.and_then(|(_, item)| u32::try_from(item.2?).ok());
                    let list = found.map_or(self.field(problem), |(_, item)| &*item.1);
                    refusal.fields.push(error_at(list, index, problem.into()));
                }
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
                refusal.issues = issue_views(&issues);
            }
            EditError::Stamping(_) => {
                let message = "The change was not saved.";
                return Err(CommandError::new(ErrorCode::StorageUnavailable, message));
            }
        }
        refusal.fields.truncate(MOST);
        Ok(refusal)
    }
}

pub(super) fn number(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Problems in one answer. Damaged or hostile data can have a great many.
const MOST: usize = 100;

/// The first ones, errors before warnings.
fn issue_views(issues: &[Issue]) -> Vec<IssueView> {
    let of = |severity| {
        issues
            .iter()
            .filter(move |issue| issue.severity == severity)
    };
    let sorted = of(Severity::Error).chain(of(Severity::Warning));
    sorted.take(MOST).map(issue_view).collect()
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

pub(super) fn counts(changed: &[(RecordType, Uuid)]) -> Vec<ChangedCount> {
    let planner = EntityType::ALL.iter().copied().map(RecordType::Planner);
    let types = planner.chain([
        RecordType::Page,
        RecordType::DictionaryWord,
        RecordType::Attachment,
    ]);
    let count = |entity: RecordType| ChangedCount {
        entity: entity.as_str().to_owned(),
        count: number(changed.iter().filter(|item| item.0 == entity).count()),
    };
    types.map(count).filter(|item| item.count > 0).collect()
}

pub fn history(state: &AppState) -> Result<UndoHistory, CommandError> {
    let (undo, redo) = state.undo_labels()?;
    Ok(UndoHistory { undo, redo })
}

/// After a change: it is saved, so a history that cannot be read must not look like a failure.
pub(super) fn history_after(state: &AppState) -> UndoHistory {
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
    run_step(state, Step::Edit(Some(label), change), id, fields)
}

/// An edit that comes from a file and not from a form.
pub(super) fn save_import(
    state: &AppState,
    label: &'static str,
    id: Uuid,
    change: &Change,
) -> Answer {
    answer(run(state, label, id, Fields::default(), change))
}

fn run_step(state: &AppState, step: Step<'_>, id: Uuid, fields: Fields) -> Result<Saved, Stop> {
    match state.change(step) {
        Ok(done) => Ok(Saved {
            id: id.to_string(),
            changed: counts(&done.changed),
            warnings: issue_views(&done.warnings),
            history: history_after(state),
        }),
        Err(ChangeError::Failed(error)) => Err(Stop::Failed(error)),
        // Only steps of pages and files answer like this.
        Err(ChangeError::Page(_) | ChangeError::File(_)) => Err(Stop::Failed(not_saved())),
        Err(ChangeError::Note(refusal)) => Err(Stop::Note(refusal)),
        Err(ChangeError::Refused(error)) => {
            let id = Some(id);
            let refusal = Fields { id, ..fields }.refusal(error)?;
            Err(Stop::Refused(refusal))
        }
    }
}

/// What `check` found, as a refusal.
fn checked<T>(value: Option<T>, mut check: Check) -> Result<T, Stop> {
    check.errors.truncate(MOST);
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

/// The opened form and the new one. `current` is the live record as it is now. Its values are the only ones that may be
/// beyond the limits; what the web view says it opened only decides between `changed` and a refusal.
fn read_both<I: Input>(opened: &I, form: &I, current: &I) -> Result<(I::Form, I::Form), Stop> {
    // It is only compared and never written, so it may hold whatever was stored when it was opened. It came from us: one
    // that cannot be read at all is a bug of the interface.
    let before = read(opened, Some(opened));
    let before = before.map_err(|_| invalid("The opened form is not valid."))?;
    let refused = match read(form, Some(current)) {
        Ok(form) => return Ok((before, form)),
        Err(refused) => refused,
    };
    // Good for the record that was opened, so it is not the student's mistake.
    if read(form, Some(opened)).is_err() {
        return Err(refused);
    }
    // Outdated values that the student left alone are not written and do not count.
    let (mut before, mut after) = (opened.clone(), form.clone());
    after.rebase(&mut before, current);
    match (read(&before, Some(&before)), read(&after, Some(current))) {
        (Ok(before), Ok(after)) => Ok((before, after)),
        _ => Err(outdated(form, current)),
    }
}

fn outdated<I: Input>(form: &I, current: &I) -> Stop {
    Stop::Changed(Box::new(ChangedMeanwhile {
        yours: I::ANY(form.clone()),
        current: I::ANY(current.clone()),
    }))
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
            let record = match live(&data, id) {
                Ok(record) => record,
                Err(error) => return Err(Stop::Refused(Fields::default().refusal(error)?)),
            };
            let (opened, form) = read_both(opened, form, &I::of(&of(record)))?;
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
    Ok(I::of(&of(&find_live(&*state.data()?, id)?)))
}

fn find_live<E: Stored>(data: &Database, id: &str) -> Result<E, CommandError> {
    let missing = |_| CommandError::new(ErrorCode::NotFound, "There is no such record.");
    live(data, parse_id(id)?).cloned().map_err(missing)
}

/// The live record, or why there is none.
fn live<E: Stored>(data: &Database, id: Id<E>) -> Result<&E, EditError> {
    let mut records = E::all(data).iter();
    let record = records.find(|record| record.id() == id);
    let (entity, id) = (E::TYPE, id.uuid());
    match record {
        None => Err(EditError::NotFound { entity, id }),
        Some(record) if record.is_deleted() => Err(EditError::Deleted { entity, id }),
        Some(record) => Ok(record),
    }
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

/// Creates a task that was written in a note, together with its block. `id` is of the editor, whose block names it. The outer
/// error says that the note refused, also when the ID belongs to a task already. The same call again, because its answer
/// got lost, creates nothing and is answered like the first.
pub(super) fn create_task_in_note(
    state: &AppState,
    session: Uuid,
    first: u32,
    operation: (Uuid, Vec<u8>),
    id: Uuid,
    source: &SourceNote,
    form: &TaskInput,
) -> Result<Result<(u32, EditAnswer), CommandError>, BlockError> {
    let form = match read(form, None) {
        Ok(form) => TaskForm {
            source_note: Some(source.clone()),
            ..form
        },
        // Nothing was stored, so the count does not matter.
        Err(stop) => return Ok(answer(Err(stop)).map(|refused| (first, refused))),
    };
    let change = |edit: &mut Editing| save_task(edit, Id::new(id), None, &form);
    let page = source.page_id.uuid();
    let done = state.with_note_block(session, first, page, operation, |block| {
        let data = state.data()?;
        if let Some(task) = data.tasks.iter().find(|task| task.id.uuid() == id) {
            let has_block = task.source_note.as_ref() == Some(source) && state.has_block(block)?;
            return match has_block {
                true => Ok(Saved {
                    id: id.to_string(),
                    changed: Vec::new(),
                    warnings: Vec::new(),
                    history: history_after(state),
                }),
                false => Err(Stop::Note(NoteRefusal::IdReused)),
            };
        }
        let step = Step::EditInNote("task.create", &change, block);
        run_step(state, step, id, Fields::of::<TaskInput>())
    })?;
    match done {
        Ok((stored, saved)) => Ok(Ok((stored, EditAnswer::Saved(saved)))),
        Err(Stop::Note(refusal)) => Err(BlockError::Refused(Refused::Store(refusal))),
        Err(stop) => Ok(answer(Err(stop)).map(|refused| (first, refused))),
    }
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

/// With a grade, both are one edit and one undo. An exam that is finished stays as it is, and one with a grade gets no
/// second one here: a double click changes nothing. `create_grade` adds more.
pub fn complete_exam_command(state: &AppState, id: &str, result: Option<&GradeInput>) -> Answer {
    let id: Id<Exam> = parse_id(id)?;
    let grade: Id<Grade> = Id::new(new_id()?);
    let result = match result.map(|form| read(form, None)).transpose() {
        Ok(form) => form.map(|form| GradeForm {
            exam_id: Some(id),
            ..form
        }),
        Err(stop) => return answer(Err(stop)),
    };
    let complete = |edit: &mut Editing| {
        let was_done = live(edit.database(), id)?.completed_at.is_some();
        complete_exam(edit, id)?;
        let mut grades = edit.database().grades.iter();
        let has_grade = grades.any(|item| item.exam_id == Some(id) && !item.meta.is_deleted);
        match &result {
            Some(form) if !(was_done && has_grade) => save_grade(edit, grade, None, form),
            _ => Ok(()),
        }
    };
    let fields = Fields::of::<GradeInput>();
    answer(run(state, "exam.complete", id.uuid(), fields, &complete))
}

pub fn reopen_exam_command(state: &AppState, id: &str) -> Answer {
    let id: Id<Exam> = parse_id(id)?;
    let reopen = |edit: &mut Editing| reopen_exam(edit, id);
    answer(run(
        state,
        "exam.reopen",
        id.uuid(),
        Fields::default(),
        &reopen,
    ))
}

pub fn grade_form(state: &AppState, id: &str) -> Result<GradeInput, CommandError> {
    open(state, id, GradeForm::of)
}

pub fn create_grade(state: &AppState, form: &GradeInput) -> Answer {
    let create = |edit: &mut Editing, id, _: Option<&GradeForm>, form: &GradeForm| {
        // The core only warns of an exam that is not there.
        if let Some(exam) = form.exam_id {
            let is_live = |item: &Exam| item.id == exam && !item.meta.is_deleted;
            if !edit.database().exams.iter().any(is_live) {
                let (entity, id) = (EntityType::Exam, exam.uuid());
                return Err(EditError::NotFound { entity, id });
            }
        }
        save_grade(edit, id, None, form)
    };
    answer(save(
        state,
        "grade.create",
        None,
        form,
        GradeForm::of,
        create,
    ))
}

pub fn update_grade(state: &AppState, id: &str, opened: &GradeInput, form: &GradeInput) -> Answer {
    let target = Some((id, opened));
    answer(save(
        state,
        "grade.update",
        target,
        form,
        GradeForm::of,
        save_grade,
    ))
}

pub fn delete_grade_command(state: &AppState, id: &str) -> Answer {
    delete(state, "grade.delete", id, delete_grade)
}

pub fn study_sessions(state: &AppState, exam_id: &str) -> Result<StudySessions, CommandError> {
    let exam = parse_id(exam_id)?;
    let (data, calendar, now) = (state.data()?, state.calendar(), state.now());
    let sessions = sessions_of(&data, exam);
    let view = |task: &TaskItem| views::task_view(&data, &calendar, now, task);
    Ok(StudySessions {
        sessions: sessions.iter().map(view).collect(),
    })
}

/// A proposal for the revision before an exam.
pub fn study_plan(
    state: &AppState,
    exam_id: &str,
    options: Option<&StudyOptionsInput>,
) -> Result<StudyPlanAnswer, CommandError> {
    let exam = parse_id(exam_id)?;
    let mut check = Check::default();
    let options = options.map(|options| options.read(&mut check));
    if !check.errors.is_empty() {
        return Err(invalid("A time has the form HH:mm."));
    }
    // shortcut: finds the free time anew for every change of the options; keep the planner if that is felt.
    let planner = StudyPlanner::new(&*state.data()?, &state.calendar(), exam, state.now());
    let missing = || CommandError::new(ErrorCode::NotFound, "There is no such exam.");
    let planner = planner.ok_or_else(missing)?;
    let options = options
        .flatten()
        .unwrap_or_else(|| planner.options().clone());
    let plan = planner.plan(&options);
    Ok(StudyPlanAnswer {
        options: (&options).into(),
        sessions: plan.sessions.iter().map(StudySessionInput::from).collect(),
        unplaced: number(plan.unplaced),
        capacity: number(plan.capacity),
    })
}

pub fn set_study_plan_command(
    state: &AppState,
    exam_id: &str,
    sessions: &[StudySessionInput],
) -> Answer {
    let exam: Id<Exam> = parse_id(exam_id)?;
    let mut check = Check::default();
    let sessions = read_sessions(sessions, &mut check);
    let sessions = match checked(sessions, check) {
        Ok(sessions) => sessions,
        Err(stop) => return answer(Err(stop)),
    };
    let set = |edit: &mut Editing| set_study_plan(edit, exam, &sessions);
    answer(run(
        state,
        "studyPlan.update",
        exam.uuid(),
        Fields::default(),
        &set,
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
        let timetable = live::<Subject>(edit.database(), id)?.timetable_id;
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
        let timetable = live::<Lesson>(edit.database(), id)?.timetable_id;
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

/// The record keeps its ID: notes and reminders name an extra lesson by it, and two devices that change it change one.
pub fn update_day_change(
    state: &AppState,
    id: &str,
    date: &str,
    change: &DayChangeInput,
) -> Answer {
    let id: Id<ScheduleOverride> = parse_id(id)?;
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
    let update = |edit: &mut Editing| {
        let timetable = live(edit.database(), id)?.timetable_id;
        add_day_change(edit, id, timetable, date, &change)
    };
    answer(run(state, "dayChange.update", id.uuid(), fields, &update))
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

pub fn absence_list(state: &AppState) -> Result<AbsenceList, CommandError> {
    let data = state.data()?;
    let Some(timetable) = data.active_timetable() else {
        return Ok(AbsenceList {
            records: Vec::new(),
        });
    };
    let calendar = state.calendar();
    let today = calendar.local(state.now()).0;
    let summary = absence_summary(&data, timetable.id, &calendar, today);
    let mut absences: Vec<_> = data
        .absences
        .iter()
        .filter(|item| {
            !item.meta.is_deleted
                && item.timetable_id == timetable.id
                && summary.period.contains(item.date)
        })
        .collect();
    absences.sort_by_key(|item| (std::cmp::Reverse(item.date), item.id));
    let view = |item: &tabula_core::Absence| {
        // As in the summary: what the lesson is today, or what it was when it is gone.
        let mut lessons = data.lessons.iter();
        let lesson = lessons.find(|other| other.id == item.lesson_id && !other.meta.is_deleted);
        let (subject, kind) = match lesson {
            Some(lesson) => (lesson.subject_id, &lesson.lesson_type),
            None => (item.subject_id, &item.lesson_type),
        };
        AbsenceRecordView {
            id: item.id.to_string(),
            lesson_id: item.lesson_id.to_string(),
            date: item.date.to_string(),
            subject: views::subject_of(&data, Some(subject)),
            lesson_type: kind.as_ref().map(|kind| kind.as_str().to_owned()),
            is_cancelled: summary.cancelled.contains(&item.id),
        }
    };
    Ok(AbsenceList {
        records: absences.into_iter().map(view).collect(),
    })
}

pub fn absence_settings_form(state: &AppState) -> Result<AbsenceSettingsInput, CommandError> {
    let form = AbsenceSettingsForm::of(&state.data()?.settings);
    Ok(AbsenceSettingsInput::of(&form))
}

/// From then on the student's own settings count, not those of the school type.
pub fn update_absence_settings(
    state: &AppState,
    opened: &AbsenceSettingsInput,
    form: &AbsenceSettingsInput,
) -> Answer {
    let current = absence_settings_form(state)?;
    // "Of a newer version" stands for nothing when another choice was opened.
    if form.period == AbsencePeriodInput::Unknown && form.period != opened.period {
        return Err(invalid("The period is not a choice."));
    }
    let (opened, form) = match read_both(opened, form, &current) {
        Ok(forms) => forms,
        Err(stop) => return answer(Err(stop)),
    };
    let id = state.data()?.settings.id.uuid();
    let save = |edit: &mut Editing| save_absence_settings(edit, &opened, &form);
    let fields = Fields::of::<AbsenceSettingsInput>();
    answer(run(state, "absenceSettings.update", id, fields, &save))
}

pub fn subject_allowances(state: &AppState, id: &str) -> Result<SubjectAllowances, CommandError> {
    let subject = find_live::<Subject>(&*state.data()?, id)?;
    Ok(SubjectAllowances {
        allowances: subject.absence_allowances.unwrap_or_default(),
    })
}

/// `None` as the allowance: the settings decide again.
pub fn set_subject_allowance_command(
    state: &AppState,
    id: &str,
    lesson_type: Option<&str>,
    allowance: Option<i64>,
) -> Answer {
    let subject: Id<Subject> = parse_id(id)?;
    let kind = lesson_type.map(LessonType::from);
    // One of a newer version can be changed, if a lesson or the subject has it already.
    if let Some(kind @ LessonType::Unknown(name)) = &kind {
        let data = state.data()?;
        let mut lessons = data.lessons.iter();
        let mut subjects = data.subjects.iter();
        let has_limit = |item: &Subject| {
            let limits = item.absence_allowances.as_ref();
            item.id == subject && limits.is_some_and(|limits| limits.contains_key(name))
        };
        if !lessons.any(|lesson| lesson.lesson_type.as_ref() == Some(kind))
            && !subjects.any(has_limit)
        {
            return Err(invalid("That is not a type of lesson."));
        }
    }
    let set = |edit: &mut Editing| set_subject_allowance(edit, subject, kind.as_ref(), allowance);
    answer(run(
        state,
        "subject.allowance",
        subject.uuid(),
        Fields::default(),
        &set,
    ))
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
    let (opened, form) = match read_both(opened, form, &current) {
        Ok(forms) => forms,
        Err(stop) => return answer(Err(stop)),
    };
    let terms = form.terms.iter().enumerate();
    let breaks = form.breaks.iter().enumerate();
    let terms = terms.map(|(index, item)| (item.id.uuid(), "terms".to_owned(), Some(index)));
    let breaks = breaks.map(|(index, item)| (item.id.uuid(), "breaks".to_owned(), Some(index)));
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

pub fn bells_form(state: &AppState, timetable_id: &str) -> Result<BellsAnswer, CommandError> {
    let data = state.data()?;
    let timetable: Timetable = find_live(&data, timetable_id)?;
    let form = BellsForm::of(&data, &timetable);
    let form = form.as_ref().map(BellsInput::of);
    let usage = period_usage(&data, timetable.id).into_iter();
    let usage = usage.map(|(id, count)| (id.to_string(), number(count)));
    Ok(BellsAnswer {
        form,
        usage: usage.collect(),
    })
}

/// Without `opened`, the timetable had free times and gets bell schedules. If that changed meanwhile, the answer is
/// `changed`, with the timetable as `current` when it has free times now.
pub fn save_bells_command(
    state: &AppState,
    timetable_id: &str,
    opened: Option<&BellsInput>,
    form: &BellsInput,
) -> Answer {
    let timetable = parse_id(timetable_id)?;
    let data = state.data()?;
    let stored = match live(&data, timetable) {
        Ok(stored) => stored,
        Err(error) => {
            let refusal = Fields::default().refusal(error)?;
            return answer(Err(Stop::Refused(refusal)));
        }
    };
    let current = BellsForm::of(&data, stored).map(|form| BellsInput::of(&form));
    let forms = match (opened, &current) {
        (Some(opened), Some(current)) => {
            let forms = read_both(opened, form, current);
            forms.map(|(opened, form)| (Some(opened), form))
        }
        (None, None) => read(form, None).map(|form| (None, form)),
        // It has got schedules meanwhile. Saving would put these beside them.
        (None, Some(current)) => Err(outdated(form, current)),
        // It has got free times meanwhile. Saving would silently take them away.
        (Some(_), None) => Err(Stop::Changed(Box::new(ChangedMeanwhile {
            yours: AnyForm::Bells(form.clone()),
            current: AnyForm::Timetable(TimetableInput::of(&TimetableForm::of(stored))),
        }))),
    };
    let (opened, form) = match forms {
        Ok(forms) => forms,
        Err(stop) => return answer(Err(stop)),
    };
    let mut fields = Fields::of::<BellsInput>();
    let mut add = |bell: &BellForm, field: String| {
        fields.items.push((bell.id.uuid(), field.clone(), None));
        let wrong = bell.periods.iter().enumerate();
        let wrong = wrong.filter(|(_, period)| period.end <= period.start);
        let at = |(index, period): (usize, &tabula_core::Period)| {
            (period.id.uuid(), format!("{field}.periods"), Some(index))
        };
        fields.items.extend(wrong.map(at));
    };
    add(&form.usual, "usual".to_owned());
    for (index, bell) in form.others.iter().enumerate() {
        add(bell, format!("others.{index}"));
    }
    let save = |edit: &mut Editing| {
        for form in opened.iter().chain([&form]) {
            refuse_foreign_bells(edit.database(), timetable, form)?;
        }
        save_bells(edit, timetable, opened.as_ref(), &form)
    };
    answer(run(state, "bells.update", timetable.uuid(), fields, &save))
}

/// Like [`refuse_foreign`].
fn refuse_foreign_bells(
    data: &Database,
    timetable: Id<Timetable>,
    form: &BellsForm,
) -> Result<(), EditError> {
    let is_named = |id| form.usual.id == id || form.others.iter().any(|item| item.id == id);
    let mut bells = data.bell_schedules.iter();
    let is_foreign = |item: &&BellSchedule| item.timetable_id != timetable && is_named(item.id);
    match bells.find(is_foreign) {
        Some(item) => Err(EditError::NotFound {
            entity: EntityType::BellSchedule,
            id: item.id.uuid(),
        }),
        None => Ok(()),
    }
}

/// IDs for the periods and the bell schedule that come with a timetable.
pub(super) fn ids(seed: Uuid) -> impl FnMut() -> Uuid {
    let count = Cell::new(0);
    move || {
        count.set(count.get() + 1);
        // Version 4: a derived ID on a lesson or a day change says that a school made it (SCHOOL_SYNC §7).
        Uuid::from_random(*derived_uuid(&format!("{seed}/{}", count.get())).as_bytes())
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

pub fn set_timetable_archived(state: &AppState, id: &str, is_archived: bool) -> Answer {
    let id: Id<Timetable> = parse_id(id)?;
    let (label, change): (_, fn(&mut Editing, _) -> _) = match is_archived {
        true => ("timetable.archive", archive_timetable),
        false => ("timetable.restore", restore_timetable),
    };
    let change = |edit: &mut Editing| change(edit, id);
    answer(run(state, label, id.uuid(), Fields::default(), &change))
}

/// On all devices of the student: the core has no choice of this computer alone (DATA_MODEL §7).
pub fn choose_timetable(state: &AppState, id: &str) -> Answer {
    let id: Id<Timetable> = parse_id(id)?;
    let choose = |edit: &mut Editing| set_active_timetable(edit, id);
    answer(run(
        state,
        "timetable.activate",
        id.uuid(),
        Fields::default(),
        &choose,
    ))
}

pub fn delete_timetable_command(state: &AppState, id: &str) -> Answer {
    delete(state, "timetable.delete", id, delete_timetable)
}

fn not_saved() -> CommandError {
    CommandError::new(ErrorCode::StorageUnavailable, "The change was not saved.")
}

pub fn take_back(state: &AppState, step: Step<'_>) -> Result<UndoAnswer, CommandError> {
    match state.change(step) {
        Ok(done) => undo_answer(done, history_after(state)),
        Err(ChangeError::Failed(error)) => Err(error),
        // The store keeps a refusal of an undo in the outcome.
        Err(_) => Err(not_saved()),
    }
}

pub fn undo_answer(done: Changed, history: UndoHistory) -> Result<UndoAnswer, CommandError> {
    let mut refusal = None;
    let outcome = match done.outcome {
        Outcome::Done if done.skipped.is_empty() && done.skipped_pages.is_empty() => {
            UndoOutcome::Done
        }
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
    let pages = done.skipped_pages.iter().map(|(kind, id)| SkippedView {
        entity: kind.as_str().to_owned(),
        id: id.to_string(),
        reason: SkippedReason::DeletedSince,
    });
    Ok(UndoAnswer {
        outcome,
        label: done.label,
        changed: counts(&done.changed),
        skipped: skipped.chain(pages).collect(),
        warnings: issue_views(&done.warnings),
        refusal,
        history,
    })
}
