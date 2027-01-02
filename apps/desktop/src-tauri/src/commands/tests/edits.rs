// SPDX-License-Identifier: AGPL-3.0-only
//! The commands that change the planner, on a fixture run: what they store, what they refuse, whom they tell.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tabula_core::calendar::Calendar;
use tabula_core::mutations::absences::{clear_absence, mark_absence, set_subject_allowance};
use tabula_core::mutations::day_changes::{add_day_change, delete_day_change};
use tabula_core::mutations::exams::{
    ExamForm, GradeForm, complete_exam, delete_exam, reopen_exam, save_exam, save_grade,
};
use tabula_core::mutations::lessons::{LessonForm, delete_lesson, save_lesson};
use tabula_core::mutations::study::{StudyPlanner, set_study_plan};
use tabula_core::mutations::subjects::{SubjectForm, delete_subject, save_subject};
use tabula_core::mutations::tasks::{
    DueChoice, SubtaskForm, TaskForm, complete_task, delete_task, reopen_task, save_task,
};
use tabula_core::mutations::terms::{BreakForm, TermsForm, save_terms};
use tabula_core::mutations::timetables::{
    NewTimes, NewTimetable, TimetableForm, add_timetable, delete_timetable, save_timetable,
    set_active_timetable,
};
use tabula_core::mutations::{
    EditError, Editing, SkipReason, Skipped, Stored, Undo, undo as undo_edit,
};
use tabula_core::sync::{HybridLogicalClock, merge_databases};
use tabula_core::{
    BreakKind, Database, DayKey, EntityType, Id, JsonCodec, LessonSlot, LocalDateRange,
    OverrideChange, TaskKind, TaskPriority, Uuid, Weekday,
};
use tabula_store::Outcome;

use super::super::edits::*;
use super::super::forms::*;
use super::super::views::{absence_view, library_view, week_view};
use super::{NOW, id};
use crate::commands::{CommandError, ErrorCode};
use crate::state::notes::RecordType;
use crate::state::{AppState, ChangeError, Changed, Dev, Step};

/// Fixture runs of one process share the notice for the next start.
pub fn one_at_a_time() -> MutexGuard<'static, ()> {
    static RUNS: Mutex<()> = Mutex::new(());
    RUNS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Run {
    pub state: AppState,
    _alone: MutexGuard<'static, ()>,
}

impl Deref for Run {
    type Target = AppState;
    fn deref(&self) -> &AppState {
        &self.state
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        self.state.close();
    }
}

impl Run {
    pub fn new() -> Self {
        Run::with_profile(Path::new("unused"))
    }

    fn with_profile(profile: &Path) -> Self {
        let dev = Dev {
            fixture: Some("secondary".to_owned()),
            now: Some(NOW),
            zone: Some("Europe/Bratislava".to_owned()),
            ..Dev::default()
        };
        let alone = one_at_a_time();
        Run {
            state: AppState::open(profile, dev),
            _alone: alone,
        }
    }

    fn told(&self) -> usize {
        self.reminders().told.load(Ordering::Relaxed)
    }

    fn encoded(&self) -> String {
        self.data().expect("data").encode()
    }

    /// The command writes once, tells the reminders once, and the memory is the file.
    #[track_caller]
    fn saved(&self, command: impl FnOnce(&AppState) -> Result<EditAnswer, CommandError>) -> Saved {
        let (told, before) = (self.told(), self.encoded());
        let answer = command(self).expect("no failure");
        let EditAnswer::Saved(saved) = answer else {
            panic!("{answer:?}");
        };
        assert!(!saved.changed.is_empty());
        assert_ne!(self.encoded(), before);
        assert_eq!(self.told(), told + 1);
        assert_eq!(self.encoded(), self.stored().encode());
        saved
    }

    /// The command changes nothing and tells nobody.
    #[track_caller]
    fn refused(
        &self,
        command: impl FnOnce(&AppState) -> Result<EditAnswer, CommandError>,
    ) -> Refusal {
        let (told, before) = (self.told(), self.encoded());
        let answer = command(self).expect("no failure");
        let EditAnswer::Refused(refusal) = answer else {
            panic!("{answer:?}");
        };
        assert_eq!((self.told(), self.encoded()), (told, before.clone()));
        assert_eq!(self.stored().encode(), before);
        refusal
    }

    /// The fields with a problem, `invalid` being the reason.
    #[track_caller]
    fn problems(
        &self,
        command: impl FnOnce(&AppState) -> Result<EditAnswer, CommandError>,
    ) -> Vec<(String, FieldProblem)> {
        let refusal = self.refused(command);
        assert_eq!(refusal.reason, RefusalReason::Invalid);
        let fields = refusal.fields.into_iter();
        fields.map(|error| (error.field, error.problem)).collect()
    }

    fn timetable(&self) -> String {
        let data = self.data().expect("data");
        data.active_timetable().expect("active").id.to_string()
    }

    fn subject(&self) -> String {
        let data = self.data().expect("data");
        let timetable = data.active_timetable().expect("active").id;
        let mut subjects = data.subjects.iter();
        let subject = subjects.find(|item| item.timetable_id == timetable);
        subject.expect("subject").id.to_string()
    }
}

pub fn task(title: &str) -> TaskInput {
    TaskInput {
        title: title.to_owned(),
        kind: "todo".to_owned(),
        subject_id: None,
        timetable_id: None,
        due: DueInput::None,
        priority: "normal".to_owned(),
        notes: None,
        subtasks: Vec::new(),
        repeat: None,
    }
}

fn exam(title: &str) -> ExamInput {
    ExamInput {
        timetable_id: None,
        subject_id: None,
        title: title.to_owned(),
        kind: "written".to_owned(),
        date: "2026-10-20".to_owned(),
        start: None,
        end: None,
        room: None,
        building: None,
        topics: Vec::new(),
        notes: None,
    }
}

fn subject(name: &str) -> SubjectInput {
    SubjectInput {
        name: name.to_owned(),
        short_name: None,
        color: "#336699".to_owned(),
        color_name: None,
        symbol: None,
        default_room: None,
        default_building: None,
        default_teacher: None,
        notes: None,
        credits: String::new(),
        credits_earned: false,
    }
}

fn lesson(subject_id: String) -> LessonInput {
    LessonInput {
        subject_id: Some(subject_id),
        day: DayInput::Weekday { weekday: 5 },
        cycle_weeks: Vec::new(),
        slot: Some(slot("17:00", "17:45")),
        validity: ValidityInput::Always,
        room: None,
        building: None,
        teacher: None,
        lesson_type: None,
        notes: None,
        bring_list: Vec::new(),
    }
}

fn slot(start: &str, end: &str) -> SlotInput {
    SlotInput::Time {
        start: start.to_owned(),
        end: end.to_owned(),
    }
}

fn new_timetable(name: &str, times: NewTimesInput) -> NewTimetableInput {
    NewTimetableInput {
        name: name.to_owned(),
        emoji: None,
        times,
        bell_name: "Regular".to_owned(),
        like: None,
        school_year: None,
        school: None,
    }
}

fn range(start: &str, end: &str) -> RangeInput {
    RangeInput {
        start: start.to_owned(),
        end: end.to_owned(),
    }
}

const LONG: usize = 30_000;

#[test]
fn tasks_are_created_changed_ticked_and_deleted() {
    let run = Run::new();
    let form = TaskInput {
        subject_id: Some(run.subject()),
        due: DueInput::NextLesson,
        subtasks: vec![SubtaskInput {
            id: None,
            title: "Draft".to_owned(),
            is_done: false,
        }],
        ..task("  Essay ")
    };
    let made = run.saved(|state| create_task(state, &form));
    assert_eq!(made.changed.len(), 1);
    assert_eq!(
        (&*made.changed[0].entity, made.changed[0].count),
        ("task", 1)
    );
    assert_eq!(made.history.undo.as_deref(), Some("task.create"));
    let opened = task_form(&run, &made.id).expect("form");
    assert_eq!(opened.title, "Essay");
    assert!(matches!(opened.due, DueInput::Lesson { .. }), "found once");
    assert!(opened.subtasks[0].id.is_some());

    let mut form = opened.clone();
    form.notes = Some("Two pages".to_owned());
    form.subtasks[0].is_done = true;
    run.saved(|state| update_task(state, &made.id, &opened, &form));
    assert_eq!(task_form(&run, &made.id).expect("form"), form);

    let is_done = |run: &Run| {
        let data = run.data().expect("data");
        let mut tasks = data.tasks.iter();
        let task = tasks.find(|task| task.id.to_string() == made.id);
        task.expect("task").completed_at.is_some()
    };
    run.saved(|state| toggle_task(state, &made.id, true));
    assert!(is_done(&run));
    run.saved(|state| toggle_task(state, &made.id, false));
    assert!(!is_done(&run));
    run.saved(|state| delete_task_command(state, &made.id));
    let error = task_form(&run, &made.id).unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);

    // What is so already is not written again: no entry for undo, nobody told.
    let (told, before) = (run.told(), run.encoded());
    let again = delete_task_command(&run, &made.id).expect("done");
    let EditAnswer::Saved(again) = again else {
        panic!("{again:?}")
    };
    assert!(again.changed.is_empty());
    assert_eq!(again.history.undo.as_deref(), Some("task.delete"));
    assert_eq!((run.told(), run.encoded()), (told, before));

    let refusal = run.refused(|state| update_task(state, &made.id, &opened, &form));
    assert_eq!(refusal.reason, RefusalReason::Deleted);
}

#[test]
fn a_wrong_task_names_its_fields() {
    let run = Run::new();
    let create = |form: TaskInput| run.problems(|state| create_task(state, &form));
    let at = |field: &str, problem| vec![(field.to_owned(), problem)];
    assert_eq!(create(task(" ")), at("title", FieldProblem::TitleMissing));
    let next = TaskInput {
        due: DueInput::NextLesson,
        ..task("Essay")
    };
    let missing = FieldProblem::NextLessonNeedsSubject;
    assert_eq!(create(next), at("subjectId", missing));
    let repeat = |until: Option<&str>| {
        Some(RepeatInput {
            frequency: "weekly".to_owned(),
            interval: 1,
            weekdays: vec![1],
            until: until.map(str::to_owned),
        })
    };
    let form = TaskInput {
        repeat: repeat(None),
        ..task("Essay")
    };
    assert_eq!(create(form), at("due", FieldProblem::RepeatNeedsDue));
    let date = "2026-10-20".to_owned();
    let form = TaskInput {
        due: DueInput::Date { date },
        repeat: repeat(Some("2026-10-19")),
        ..task("Essay")
    };
    assert_eq!(create(form), at("repeat", FieldProblem::UntilBeforeDue));

    // What only a broken or hostile interface sends, all at once.
    let form = TaskInput {
        title: "x".repeat(LONG),
        kind: "newer".to_owned(),
        subject_id: Some("../x".to_owned()),
        due: DueInput::Date {
            date: "2026-02-30".to_owned(),
        },
        priority: "huge".to_owned(),
        notes: Some("x".repeat(LONG)),
        ..task("")
    };
    let expected = [
        ("title", FieldProblem::TooLong),
        ("kind", FieldProblem::Invalid),
        ("subjectId", FieldProblem::Invalid),
        ("due", FieldProblem::Invalid),
        ("priority", FieldProblem::Invalid),
        ("notes", FieldProblem::TooLong),
    ];
    let expected = expected.map(|(field, problem)| (field.to_owned(), problem));
    assert_eq!(create(form), expected);
    let part = SubtaskInput {
        id: None,
        title: "x".to_owned(),
        is_done: false,
    };
    let form = TaskInput {
        subtasks: vec![part; 1001],
        ..task("Essay")
    };
    assert_eq!(create(form), at("subtasks", FieldProblem::TooManyParts));
    let error = toggle_task(&run, "../x", true).unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidArgument);
}

/// Records of another profile are records that are not there.
#[test]
fn ids_that_are_not_in_this_profile_are_refused() {
    let run = Run::new();
    let foreign = "7AB0DE30-0000-4000-8000-00000000FFFF".to_owned();
    let form = TaskInput {
        subject_id: Some(foreign.clone()),
        ..task("Essay")
    };
    let refusal = run.refused(|state| create_task(state, &form));
    assert_eq!(refusal.reason, RefusalReason::Rejected);
    assert_eq!(refusal.fields[0].field, "subjectId");
    assert_eq!(refusal.fields[0].problem, FieldProblem::NotFound);
    assert_eq!(refusal.issues[0].related.as_ref(), Some(&foreign));

    let opened = task("Essay");
    let form = task("Poem");
    type Command<'a> = &'a dyn Fn(&AppState) -> Result<EditAnswer, CommandError>;
    let commands: [Command; 8] = [
        &|state| update_task(state, &foreign, &opened, &form),
        &|state| delete_task_command(state, &foreign),
        &|state| toggle_task(state, &foreign, true),
        &|state| delete_exam_command(state, &foreign),
        &|state| create_subject(state, &foreign, &subject("Art")),
        &|state| delete_lesson_command(state, &foreign),
        &|state| set_absence(state, &foreign, "2026-10-13", true),
        &|state| delete_timetable_command(state, &foreign),
    ];
    for command in commands {
        assert_eq!(run.refused(command).reason, RefusalReason::NotFound);
    }
}

#[test]
fn exams_are_created_changed_and_deleted() {
    let run = Run::new();
    let form = ExamInput {
        subject_id: Some(run.subject()),
        start: Some("10:00".to_owned()),
        end: Some("11:00".to_owned()),
        topics: vec!["Vectors".to_owned(), " ".to_owned()],
        ..exam("Midterm")
    };
    let made = run.saved(|state| create_exam(state, &form));
    let opened = exam_form(&run, &made.id).expect("form");
    assert_eq!(opened.topics, ["Vectors"]);
    let mut form = opened.clone();
    form.end = Some("09:00".to_owned());
    form.title = String::new();
    let problems = run.problems(|state| update_exam(state, &made.id, &opened, &form));
    let expected = [
        ("title".to_owned(), FieldProblem::TitleMissing),
        ("end".to_owned(), FieldProblem::EndNotAfterStart),
    ];
    assert_eq!(problems, expected);
    form.end = None;
    form.title = "Final".to_owned();
    run.saved(|state| update_exam(state, &made.id, &opened, &form));
    assert_eq!(exam_form(&run, &made.id).expect("form"), form);
    run.saved(|state| delete_exam_command(state, &made.id));
    assert!(exam_form(&run, &made.id).is_err());
}

#[test]
fn subjects_and_lessons_are_created_changed_and_deleted() {
    let run = Run::new();
    let timetable = run.timetable();
    let made = run.saved(|state| create_subject(state, &timetable, &subject("Art")));
    let opened = subject_form(&run, &made.id).expect("form");
    let form = SubjectInput {
        symbol: Some(SymbolInput::Emoji {
            value: "🎨".to_owned(),
        }),
        default_room: Some("12".to_owned()),
        ..opened.clone()
    };
    run.saved(|state| update_subject(state, &made.id, &opened, &form));
    assert_eq!(subject_form(&run, &made.id).expect("form"), form);
    let wrong = SubjectInput {
        name: String::new(),
        ..form.clone()
    };
    let problems = run.problems(|state| update_subject(state, &made.id, &form, &wrong));
    assert_eq!(problems, [("name".to_owned(), FieldProblem::NameMissing)]);

    let form = lesson(made.id.clone());
    let one = run.saved(|state| create_lesson(state, &timetable, &form));
    let opened = lesson_form(&run, &one.id).expect("form");
    assert_eq!(opened, form);
    let form = LessonInput {
        room: Some("Atelier".to_owned()),
        ..opened.clone()
    };
    run.saved(|state| update_lesson(state, &one.id, &opened, &form));
    let wrong = LessonInput {
        subject_id: None,
        slot: Some(slot("10:00", "09:00")),
        validity: ValidityInput::Range {
            start: "2026-10-02".to_owned(),
            end: "2026-10-01".to_owned(),
        },
        ..form.clone()
    };
    let problems = run.problems(|state| update_lesson(state, &one.id, &form, &wrong));
    let expected = [
        ("subjectId", FieldProblem::SubjectMissing),
        ("validity", FieldProblem::RangeEmpty),
        ("slot", FieldProblem::EndNotAfterStart),
    ];
    let expected = expected.map(|(field, problem)| (field.to_owned(), problem));
    assert_eq!(problems, expected);
    // "Of a newer version" stands for nothing here.
    let wrong = LessonInput {
        validity: ValidityInput::Unknown,
        ..form.clone()
    };
    let problems = run.problems(|state| update_lesson(state, &one.id, &form, &wrong));
    assert_eq!(problems[0].0, "validity");

    run.saved(|state| delete_lesson_command(state, &one.id));
    run.saved(|state| create_lesson(state, &timetable, &form));
    let gone = run.saved(|state| delete_subject_command(state, &made.id));
    let entities: Vec<_> = gone.changed.iter().map(|item| &*item.entity).collect();
    assert_eq!(entities, ["subject", "lesson"]);
}

#[test]
fn day_changes_and_absences() {
    let run = Run::new();
    let timetable = run.timetable();
    let count = || day_changes(&run, &timetable).expect("list").changes.len();
    let before = count();
    let change = DayChangeInput::ModifyLesson {
        lesson_id: id("22"),
        patch: LessonPatchInput {
            subject_id: None,
            slot: None,
            room: Some("Gym".to_owned()),
            building: None,
            teacher: None,
            lesson_type: None,
            notes: None,
            bring_list: None,
        },
    };
    let made = run.saved(|state| create_day_change(state, &timetable, "2026-10-20", &change));
    let list = day_changes(&run, &timetable).expect("list").changes;
    let own = list.iter().find(|item| item.id == made.id).expect("listed");
    assert_eq!(own.change.as_ref(), Some(&change));
    assert_eq!(list.len(), before + 1);
    run.saved(|state| delete_day_change_command(state, &made.id));
    assert_eq!(count(), before);

    let DayChangeInput::ModifyLesson { patch, .. } = change else {
        unreachable!()
    };
    let problem = |date: &str, room: Option<&str>, times: Option<SlotInput>| {
        let patch = LessonPatchInput {
            room: room.map(str::to_owned),
            slot: times,
            ..patch.clone()
        };
        let change = DayChangeInput::ModifyLesson {
            lesson_id: id("22"),
            patch,
        };
        run.problems(|state| create_day_change(state, &timetable, date, &change))
    };
    let at = |field: &str, problem| vec![(field.to_owned(), problem)];
    let nothing = at("change", FieldProblem::NothingChanged);
    assert_eq!(problem("2026-10-20", Some(" "), None), nothing);
    let wrong = at("slot", FieldProblem::EndNotAfterStart);
    let times = Some(slot("10:00", "09:00"));
    assert_eq!(problem("2026-10-20", None, times), wrong);
    let wrong = at("date", FieldProblem::Invalid);
    assert_eq!(problem("tomorrow", Some("Gym"), None), wrong);

    run.saved(|state| set_absence(state, &id("22"), "2026-10-13", true));
    run.saved(|state| set_absence(state, &id("22"), "2026-10-13", false));
    let mark = |date| run.problems(|state| set_absence(state, &id("22"), date, true));
    assert_eq!(mark("2026-10-20"), at("date", FieldProblem::NotStarted));
    assert_eq!(mark("2026-10-12"), at("date", FieldProblem::NotScheduled));
}

#[test]
fn terms_and_timetables() {
    let run = Run::new();
    let timetable = run.timetable();
    let opened = terms_form(&run, &timetable).expect("form");
    let mut form = opened.clone();
    form.breaks.push(BreakInput {
        id: None,
        name: "Spring".to_owned(),
        range: range("2027-03-01", "2027-03-05"),
        kind: "vacation".to_owned(),
    });
    run.saved(|state| save_terms_command(state, &timetable, &opened, &form));
    let opened = terms_form(&run, &timetable).expect("form");
    assert_eq!(opened.breaks.len(), form.breaks.len());
    let mut form = opened.clone();
    let last = form.breaks.len() - 1;
    form.breaks[last].range = range("2027-03-05", "2027-03-01");
    let refusal = run.refused(|state| save_terms_command(state, &timetable, &opened, &form));
    let error = FieldError {
        field: "breaks".to_owned(),
        index: u32::try_from(last).ok(),
        problem: FieldProblem::RangeEmpty,
    };
    assert_eq!(refusal.fields, [error]);

    let opened = timetable_form(&run, &timetable).expect("form");
    let mut form = opened.clone();
    form.name = "Year 2".to_owned();
    run.saved(|state| update_timetable(state, &timetable, &opened, &form, "Regular"));
    assert_eq!(timetable_form(&run, &timetable).expect("form"), form);
    let mut wrong = form.clone();
    wrong.name = String::new();
    wrong.enabled_days.clear();
    let problems =
        run.problems(|state| update_timetable(state, &timetable, &form, &wrong, "Regular"));
    let fields: Vec<_> = problems.iter().map(|problem| &*problem.0).collect();
    assert_eq!(fields, ["name", "enabledDays"]);

    let bells = |lesson_minutes| NewTimesInput::Bells {
        first_start: "08:00".to_owned(),
        lesson_minutes,
        break_minutes: vec![10],
        lessons: 6,
    };
    let made = run.saved(|state| create_timetable(state, &new_timetable("Next", bells(45))));
    assert_eq!(run.timetable(), made.id, "active from the start");
    let week = week_view(&run.data().expect("data"), &run.calendar(), NOW, None, None);
    assert_eq!(week.expect("answer").week.expect("week").periods.len(), 6);
    let form = new_timetable("Next", bells(0));
    let problems = run.problems(|state| create_timetable(state, &form));
    assert_eq!(problems, [("times".to_owned(), FieldProblem::Invalid)]);
    run.saved(|state| delete_timetable_command(state, &timetable));
    let refusal = run.refused(|state| delete_timetable_command(state, &made.id));
    assert_eq!(refusal.reason, RefusalReason::LastTimetable);
}

/// An imported file can hold what a form would refuse. It stays, but cannot come in or grow.
#[test]
fn what_is_stored_already_does_not_block_a_form() {
    let run = Run::new();
    let made = run.saved(|state| create_task(state, &task("Essay")));
    let id: Id<tabula_core::TaskItem> = made.id.parse().expect("id");
    let put = |edit: &mut Editing| {
        let mut tasks = edit.database().tasks.iter();
        let mut stored = tasks.find(|task| task.id == id).expect("task").clone();
        stored.notes = Some("x".repeat(LONG));
        stored.kind = TaskKind::Unknown("newer".to_owned());
        edit.put(&stored)
    };
    run.change(Step::Edit(Some("test"), &put)).expect("stored");
    let opened = task_form(&run, &made.id).expect("form");
    let mut form = opened.clone();
    form.title = "Poem".to_owned();
    run.saved(|state| update_task(state, &made.id, &opened, &form));
    let mut longer = form.clone();
    longer.notes = Some("x".repeat(LONG + 1));
    longer.kind = "other".to_owned();
    let problems = run.problems(|state| update_task(state, &made.id, &form, &longer));
    let expected = [
        ("kind".to_owned(), FieldProblem::Invalid),
        ("notes".to_owned(), FieldProblem::TooLong),
    ];
    assert_eq!(problems, expected);
}

fn grade(run: &Run, value: &str) -> GradeInput {
    GradeInput {
        subject_id: Some(run.subject()),
        title: "Test".to_owned(),
        value: value.to_owned(),
        weight: "1".to_owned(),
        date: "2026-10-12".to_owned(),
        exam_id: None,
    }
}

fn at(field: &str, problem: FieldProblem) -> Vec<(String, FieldProblem)> {
    vec![(field.to_owned(), problem)]
}

#[test]
fn an_exam_is_finished_with_its_result_and_opened_again() {
    let run = Run::new();
    let made = run.saved(|state| create_exam(state, &exam("Midterm"))).id;
    let is_done = || {
        let data = run.data().expect("data");
        let mut exams = data.exams.iter();
        let exam = exams.find(|item| item.id.to_string() == made);
        exam.expect("exam").completed_at.is_some()
    };
    let grades = || {
        let data = run.data().expect("data");
        let live = data.grades.iter().filter(|item| !item.meta.is_deleted);
        live.filter(|item| item.exam_id.is_some_and(|id| id.to_string() == made))
            .count()
    };
    let wrong = grade(&run, "good");
    let problems = run.problems(|state| complete_exam_command(state, &made, Some(&wrong)));
    assert_eq!(problems, at("value", FieldProblem::GradeInvalid));
    assert!(!is_done(), "both or none");

    let result = grade(&run, "1,5");
    let saved = run.saved(|state| complete_exam_command(state, &made, Some(&result)));
    let entities: Vec<_> = saved.changed.iter().map(|item| &*item.entity).collect();
    assert_eq!(entities, ["exam", "grade"]);
    assert_eq!((is_done(), grades()), (true, 1));
    take_back(&run, Step::Undo).expect("undone");
    assert_eq!((is_done(), grades()), (false, 0), "one step");
    run.saved(|state| complete_exam_command(state, &made, None));
    run.saved(|state| reopen_exam_command(state, &made));
    assert!(!is_done());
}

#[test]
fn a_subject_keeps_its_credits() {
    let run = Run::new();
    let id = library_view(&run.data().expect("data")).subjects[0]
        .subject
        .id
        .clone();
    let opened = subject_form(&run, &id).expect("form");
    assert_eq!((&*opened.credits, opened.credits_earned), ("", false));
    let with = |credits: &str| SubjectInput {
        credits: credits.to_owned(),
        credits_earned: true,
        ..opened.clone()
    };
    for wrong in ["60,5", "six"] {
        let problems = run.problems(|state| update_subject(state, &id, &opened, &with(wrong)));
        assert_eq!(problems, at("credits", FieldProblem::CreditsInvalid));
    }
    run.saved(|state| update_subject(state, &id, &opened, &with("7,5")));
    assert_eq!(subject_form(&run, &id).expect("form"), with("7.5"));
    take_back(&run, Step::Undo).expect("undone");
    assert_eq!(subject_form(&run, &id).expect("form"), opened);
}

#[test]
fn grades_are_created_changed_and_deleted() {
    let run = Run::new();
    let made = run
        .saved(|state| create_grade(state, &grade(&run, "1,25")))
        .id;
    let opened = grade_form(&run, &made).expect("form");
    assert_eq!(opened.value, "1.25");
    let form = GradeInput {
        weight: "2.5".to_owned(),
        ..opened.clone()
    };
    run.saved(|state| update_grade(state, &made, &opened, &form));
    assert_eq!(grade_form(&run, &made).expect("form"), form);
    let wrong = GradeInput {
        subject_id: None,
        value: "1001".to_owned(),
        weight: "0".to_owned(),
        ..form.clone()
    };
    let problems = run.problems(|state| update_grade(state, &made, &form, &wrong));
    let expected = [
        at("subjectId", FieldProblem::SubjectMissing),
        at("value", FieldProblem::GradeInvalid),
        at("weight", FieldProblem::WeightInvalid),
    ];
    assert_eq!(problems, expected.concat());
    let foreign = GradeInput {
        exam_id: Some("7AB0DE30-0000-4000-8000-00000000FFFF".to_owned()),
        ..grade(&run, "1")
    };
    let refusal = run.refused(|state| create_grade(state, &foreign));
    assert_eq!(refusal.reason, RefusalReason::NotFound);
    run.saved(|state| delete_grade_command(state, &made));
    assert!(grade_form(&run, &made).is_err());
}

#[test]
fn a_revision_plan_is_proposed_saved_and_replaced() {
    let run = Run::new();
    let form = ExamInput {
        topics: vec!["Vectors".to_owned(), "Matrices".to_owned()],
        ..exam("Midterm")
    };
    let made = run.saved(|state| create_exam(state, &form)).id;
    let before = run.encoded();
    let proposal = study_plan(&run, &made, None).expect("plan");
    assert_eq!((proposal.options.sessions, proposal.unplaced), (2, 0));
    assert_eq!(run.encoded(), before, "only a proposal");
    let topics: Vec<_> = proposal
        .sessions
        .iter()
        .map(|item| item.topic.clone())
        .collect();
    assert_eq!(
        topics,
        [Some("Vectors".to_owned()), Some("Matrices".to_owned())]
    );
    let options = StudyOptionsInput {
        sessions: 1,
        minutes: 25,
        ..proposal.options.clone()
    };
    let shorter = study_plan(&run, &made, Some(&options)).expect("plan");
    assert_eq!((shorter.sessions.len(), &shorter.options), (1, &options));
    let options = StudyOptionsInput {
        sessions: u32::MAX,
        minutes: u16::MAX,
        ..options
    };
    study_plan(&run, &made, Some(&options)).expect("within bounds");

    run.saved(|state| set_study_plan_command(state, &made, &proposal.sessions));
    let sessions = study_sessions(&run, &made).expect("sessions").sessions;
    let titles: Vec<_> = sessions.iter().map(|task| &*task.title).collect();
    assert_eq!(titles, ["Vectors", "Matrices"]);
    assert_eq!(
        sessions[0].study_start.as_ref(),
        Some(&proposal.sessions[0].start)
    );
    run.saved(|state| set_study_plan_command(state, &made, &shorter.sessions));
    assert_eq!(
        study_sessions(&run, &made)
            .expect("sessions")
            .sessions
            .len(),
        1
    );

    let one = &proposal.sessions[0];
    let set = |sessions: Vec<StudySessionInput>| {
        let refusal = run.refused(|state| set_study_plan_command(state, &made, &sessions));
        let error = &refusal.fields[0];
        assert_eq!(error.field, "sessions");
        (error.index, error.problem)
    };
    let with = |start: &str, end: &str| StudySessionInput {
        start: start.to_owned(),
        end: end.to_owned(),
        ..one.clone()
    };
    let invalid = (Some(1), FieldProblem::Invalid);
    assert_eq!(set(vec![one.clone(), one.clone()]), invalid, "twice");
    assert_eq!(set(vec![one.clone(), with("06:00", "06:04")]), invalid);
    let turned = (Some(1), FieldProblem::EndNotAfterStart);
    assert_eq!(set(vec![one.clone(), with("06:00", "05:00")]), turned);
    let many = (None, FieldProblem::TooManyParts);
    assert_eq!(set(vec![one.clone(); 21]), many);
    let error = study_plan(&run, &id("22"), None).unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[test]
fn a_day_change_is_replaced_in_one_step() {
    let run = Run::new();
    let timetable = run.timetable();
    let cancel = DayChangeInput::CancelLesson {
        lesson_id: id("22"),
    };
    let made = run
        .saved(|state| create_day_change(state, &timetable, "2026-10-20", &cancel))
        .id;
    let list = || day_changes(&run, &timetable).expect("list");
    let before = list();
    let day_off = DayChangeInput::CancelDay {
        note: Some("Trip".to_owned()),
    };
    let new = run
        .saved(|state| update_day_change(state, &made, "2026-10-21", &day_off))
        .id;
    assert_eq!(new, made);
    let after = list();
    assert_eq!(after.changes.len(), before.changes.len());
    let own = after.changes.iter().find(|item| item.id == new);
    let own = own.expect("the new one");
    assert_eq!(
        (&*own.date, own.change.as_ref()),
        ("2026-10-21", Some(&day_off))
    );
    take_back(&run, Step::Undo).expect("undone");
    assert_eq!(list(), before, "one undo");
    // A wrong new one leaves the old one.
    let wrong = DayChangeInput::ModifyLesson {
        lesson_id: "7AB0DE30-0000-4000-8000-00000000FFFF".to_owned(),
        patch: LessonPatchInput {
            subject_id: None,
            slot: None,
            room: Some("Gym".to_owned()),
            building: None,
            teacher: None,
            lesson_type: None,
            notes: None,
            bring_list: None,
        },
    };
    let refusal = run.refused(|state| update_day_change(state, &made, "2026-10-20", &wrong));
    assert_eq!(refusal.reason, RefusalReason::Rejected);
    // The same again is no edit.
    let told = run.told();
    let same = update_day_change(&run, &made, "2026-10-20", &cancel).expect("answer");
    let EditAnswer::Saved(same) = same else {
        panic!("{same:?}")
    };
    assert_eq!(
        (same.id, same.changed.len(), run.told()),
        (made.clone(), 0, told)
    );
    run.saved(|state| delete_day_change_command(state, &made));
    let refusal = run.refused(|state| update_day_change(state, &made, "2026-10-21", &day_off));
    assert_eq!(refusal.reason, RefusalReason::Deleted);
}

/// The same extra lesson is changed on two devices that are offline.
#[test]
fn an_extra_lesson_changed_on_two_devices_stays_one() {
    let run = Run::new();
    let (timetable, subject) = (run.timetable(), run.subject());
    let extra = |room: &str| DayChangeInput::AddLesson {
        lesson: OneOffLessonInput {
            subject_id: subject.clone(),
            slot: slot("17:00", "17:45"),
            room: Some(room.to_owned()),
            building: None,
            teacher: None,
            lesson_type: None,
            notes: None,
            bring_list: Vec::new(),
        },
    };
    let made = run
        .saved(|state| create_day_change(state, &timetable, "2026-10-20", &extra("1")))
        .id;
    let base = Database::clone(&run.data().expect("data"));
    let id: Id<tabula_core::ScheduleOverride> = made.parse().expect("id");
    let answer = run.saved(|state| update_day_change(state, &made, "2026-10-20", &extra("2")));
    assert_eq!(answer.changed[0].count, 1, "one record, in place");

    let clock = HybridLogicalClock::new(99, base.latest_timestamp());
    let calendar = run.calendar();
    let mut edit = Editing::new(&base, &clock, &calendar, NOW + 1000);
    let change = extra("3").read(&mut Check::default()).expect("a change");
    let date = "2026-10-20".parse().expect("date");
    let timetable = timetable.parse().expect("id");
    add_day_change(&mut edit, id, timetable, date, &change).expect("allowed");
    let other = edit.finish().expect("allowed").database;
    let merged = merge_databases(&run.data().expect("data"), &other).expect("merged");
    let week = week_view(&merged, &calendar, NOW, Some("2026-10-20"), None).expect("answer");
    let days = week.week.expect("week").days;
    let lessons = days.iter().flat_map(|day| &day.lessons);
    let own = lessons.filter(|item| item.status == "added" && item.start_time == "17:00");
    let own: Vec<_> = own
        .map(|item| (item.id.clone(), item.room.clone()))
        .collect();
    assert_eq!(own, [(format!("override:{made}"), Some("3".to_owned()))]);
}

#[test]
fn finishing_an_exam_twice_makes_one_grade() {
    let run = Run::new();
    let made = run.saved(|state| create_exam(state, &exam("Midterm"))).id;
    run.saved(|state| complete_exam_command(state, &made, None));
    // Finished without a result: it can still get one.
    let result = grade(&run, "1,5");
    run.saved(|state| complete_exam_command(state, &made, Some(&result)));
    let (told, before) = (run.told(), run.encoded());
    for again in [&result, &grade(&run, "2")] {
        let answer = complete_exam_command(&run, &made, Some(again)).expect("answer");
        let EditAnswer::Saved(answer) = answer else {
            panic!("{answer:?}")
        };
        assert!(answer.changed.is_empty());
    }
    assert_eq!((run.told(), run.encoded()), (told, before));
    // Opened again, it can have its next result.
    run.saved(|state| reopen_exam_command(state, &made));
    let saved = run.saved(|state| complete_exam_command(state, &made, Some(&result)));
    assert_eq!(saved.changed.len(), 2);
}

#[test]
fn absences_outside_the_period_are_not_listed() {
    let run = Run::new();
    run.saved(|state| set_absence(state, &id("22"), "2026-10-13", true));
    let is_listed = || {
        let records = absence_list(&run).expect("list").records;
        let mut own = records.iter().filter(|item| item.lesson_id == id("22"));
        own.any(|item| item.date == "2026-10-13")
    };
    let period = |start: &str, end: &str| {
        let opened = absence_settings_form(&run).expect("form");
        let form = AbsenceSettingsInput {
            period: AbsencePeriodInput::Range {
                start: start.to_owned(),
                end: end.to_owned(),
            },
            ..opened.clone()
        };
        run.saved(|state| update_absence_settings(state, &opened, &form));
    };
    period("2026-10-13", "2026-10-13");
    assert!(is_listed());
    period("2026-10-14", "2026-10-31");
    assert!(!is_listed());
}

fn bell(name: &str, count: usize, weekdays: Vec<i64>) -> BellInput {
    let period = |index: usize| PeriodInput {
        id: None,
        label: None,
        // The first 14 overlap, the others follow one another.
        start: format!("{}:{index:02}", if index < 14 { "08" } else { "13" }),
        end: match index < 14 {
            true => "12:00".to_owned(),
            false => format!("13:{:02}", index + 1),
        },
        kind: "lesson".to_owned(),
    };
    BellInput {
        id: None,
        name: name.to_owned(),
        periods: (0..count).map(period).collect(),
        weekdays,
    }
}

fn free_timetable(run: &Run) -> String {
    let form = new_timetable("Free", NewTimesInput::Free { minutes: 45 });
    run.saved(|state| create_timetable(state, &form)).id
}

/// One more of everything than is allowed, then the greatest form, with as many overlaps as it may have.
#[test]
fn bell_schedules_are_bounded_and_so_is_the_answer() {
    let run = Run::new();
    let free = free_timetable(&run);
    let bells = |schedules: usize, periods| BellsInput {
        usual: bell("Usual", periods, Vec::new()),
        others: vec![bell("Other", periods, Vec::new()); schedules - 1],
    };
    let save =
        |form: &BellsInput| run.problems(|state| save_bells_command(state, &free, None, form));
    let many = FieldProblem::TooManyParts;
    assert_eq!(save(&bells(21, 1)), at("others", many));
    assert_eq!(save(&bells(1, 41)), at("usual", many));
    let mut wrong = bells(1, 1);
    wrong.usual.weekdays = vec![1];
    assert_eq!(save(&wrong), at("usual", FieldProblem::Invalid));
    let mut wrong = bells(1, 15);
    wrong.usual.periods[14] = wrong.usual.periods[0].clone();
    assert_eq!(save(&wrong), at("usual.periods", FieldProblem::Invalid));
    let mut wrong = bells(1, 1);
    let period = PeriodInput {
        start: "x".to_owned(),
        ..wrong.usual.periods[0].clone()
    };
    wrong.usual.periods = vec![period; 5000];
    assert_eq!(save(&wrong).len(), 100, "errors are bounded too");
    let times = NewTimesInput::Bells {
        first_start: "08:00".to_owned(),
        lesson_minutes: 1,
        break_minutes: Vec::new(),
        lessons: 41,
    };
    let form = new_timetable("Long", times);
    let problems = run.problems(|state| create_timetable(state, &form));
    assert_eq!(problems, at("times", many));

    // Generous for a debug build on a busy machine; without the limits it took more than a minute.
    let started = std::time::Instant::now();
    let form = bells(20, 40);
    let saved = run.saved(|state| save_bells_command(state, &free, None, &form));
    assert_eq!(saved.warnings.len(), 100);
    assert!(serde_json::to_string(&saved).expect("JSON").len() < 50_000);
    run.saved(|state| create_task(state, &task("Next")));
    for _ in 0..2 {
        let undone = take_back(&run, Step::Undo).expect("undone");
        assert_eq!(undone.outcome, UndoOutcome::Done);
    }
    let took = started.elapsed();
    println!("greatest bell form, one more edit and two undos: {took:?}");
    assert!(took.as_secs() < 20, "{took:?}");
}

/// What the web view says it opened is no excuse for going beyond a limit.
#[test]
fn an_invented_opened_form_does_not_lift_the_limits() {
    let run = Run::new();
    let own = run.timetable();
    let free = free_timetable(&run);
    let long = "x".repeat(LONG);
    let mut form = BellsInput {
        usual: bell(&long, 1, Vec::new()),
        others: Vec::new(),
    };
    form.usual.id = Some("7AB0DE30-0000-4000-8000-00000000AAAA".to_owned());
    let before = run.encoded();
    // Free times by now: both are shown, nothing is saved.
    let answer = save_bells_command(&run, &free, Some(&form), &form).expect("answer");
    let both = ChangedMeanwhile {
        yours: AnyForm::Bells(form.clone()),
        current: AnyForm::Timetable(timetable_form(&run, &free).expect("form")),
    };
    assert_eq!(answer, EditAnswer::Changed(Box::new(both)));
    assert_eq!(run.encoded(), before);

    // A list with a long part that the invented opened form has too.
    let not_stored = |answer: Result<EditAnswer, CommandError>| {
        let answer = answer.expect("no failure");
        assert!(!matches!(answer, EditAnswer::Saved(_)), "{answer:?}");
        assert!(!run.encoded().contains(&long));
    };
    let mut opened = bells_form(&run, &own).expect("answer").form.expect("form");
    opened.usual.name.clone_from(&long);
    let mut form = opened.clone();
    form.usual.periods[0].label = Some("First".to_owned());
    not_stored(save_bells_command(&run, &own, Some(&opened), &form));
    let made = run.saved(|state| create_task(state, &task("Essay"))).id;
    let opened = TaskInput {
        subtasks: vec![SubtaskInput {
            id: Some(made.clone()),
            title: long.clone(),
            is_done: false,
        }],
        ..task("Essay")
    };
    let mut form = opened.clone();
    form.subtasks[0].is_done = true;
    not_stored(update_task(&run, &made, &opened, &form));
    run.saved(|state| delete_task_command(state, &made));
    not_stored(update_task(&run, &made, &opened, &form));
}

#[test]
fn absence_settings_limits_and_marks() {
    let run = Run::new();
    let opened = absence_settings_form(&run).expect("form");
    let form = AbsenceSettingsInput {
        is_enabled: true,
        mode: "perCourse".to_owned(),
        default_allowance: Some(3),
        period: AbsencePeriodInput::SchoolYear,
        type_allowances: BTreeMap::from([("lecture".to_owned(), 5)]),
        untracked_types: vec!["lab".to_owned()],
    };
    run.saved(|state| update_absence_settings(state, &opened, &form));
    assert_eq!(absence_settings_form(&run).expect("form"), form);
    let save = |change: &dyn Fn(&mut AbsenceSettingsInput)| {
        let mut wrong = form.clone();
        change(&mut wrong);
        let refusal = run.refused(|state| update_absence_settings(state, &form, &wrong));
        let fields = refusal.fields.into_iter();
        fields
            .map(|error| (error.field, error.problem))
            .collect::<Vec<_>>()
    };
    let wrong = FieldProblem::Invalid;
    assert_eq!(
        save(&|form| form.mode = "newer".to_owned()),
        at("mode", wrong)
    );
    let found = save(&|form| form.default_allowance = Some(1000));
    assert_eq!(found, at("defaultAllowance", wrong));
    let found = save(&|form| form.untracked_types.push("x".to_owned()));
    assert_eq!(found, at("untrackedTypes", wrong));
    let found = save(&|form| form.type_allowances.extend([("x".to_owned(), 1)]));
    assert_eq!(found, at("typeAllowances", wrong));
    let term = |term_id: &str| AbsencePeriodInput::Term {
        term_id: term_id.to_owned(),
    };
    let missing = term("7AB0DE30-0000-4000-8000-00000000FFFF");
    let found = save(&|form| form.period = missing.clone());
    assert_eq!(found, at("period", FieldProblem::NotFound));
    let empty = AbsencePeriodInput::Range {
        start: "2026-10-02".to_owned(),
        end: "2026-10-01".to_owned(),
    };
    let found = save(&|form| form.period = empty.clone());
    assert_eq!(found, at("period", wrong));
    let mut newer = form.clone();
    newer.period = AbsencePeriodInput::Unknown;
    let error = update_absence_settings(&run, &form, &newer).unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidArgument);

    let subject = run.subject();
    let own = || {
        subject_allowances(&run, &subject)
            .expect("limits")
            .allowances
    };
    let before = own();
    let set = |kind, limit| {
        move |state: &AppState| {
            set_subject_allowance_command(state, &run_subject(state), kind, limit)
        }
    };
    run.saved(set(Some("lecture"), Some(7)));
    run.saved(set(None, Some(4)));
    assert_eq!((own().get("lecture"), own().get("")), (Some(&7), Some(&4)));
    let refusal = run.refused(set(None, Some(-1)));
    assert_eq!(refusal.fields[0].field, "allowance");
    let error = set(Some("newer"), Some(1))(&run).unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidArgument);
    run.saved(set(Some("lecture"), None));
    run.saved(set(None, None));
    assert_eq!(own(), before);

    let marks = || absence_list(&run).expect("list").records;
    let count = marks().len();
    run.saved(|state| set_absence(state, &id("22"), "2026-10-13", true));
    let list = marks();
    assert_eq!(list.len(), count + 1);
    let mark = list.iter().find(|item| item.lesson_id == id("22"));
    let mark = mark.expect("listed");
    assert_eq!((&*mark.date, mark.is_cancelled), ("2026-10-13", false));
    assert!(mark.subject.is_some());
    let summary = absence_view(&run.data().expect("data"), &run.calendar(), NOW);
    let total = summary.summary.expect("summary").total;
    assert_eq!(usize::try_from(total), Ok(list.len()), "the same marks");
    let timetable = run.timetable();
    let cancel = DayChangeInput::CancelLesson {
        lesson_id: id("22"),
    };
    run.saved(|state| create_day_change(state, &timetable, "2026-10-13", &cancel));
    assert!(
        marks()
            .iter()
            .any(|item| item.lesson_id == id("22") && item.is_cancelled)
    );
}

fn run_subject(state: &AppState) -> String {
    let data = state.data().expect("data");
    let timetable = data.active_timetable().expect("active").id;
    let mut subjects = data.subjects.iter();
    let subject = subjects.find(|item| item.timetable_id == timetable);
    subject.expect("subject").id.to_string()
}

#[test]
fn bell_schedules_are_one_form() {
    let run = Run::new();
    let timetable = run.timetable();
    let answer = bells_form(&run, &timetable).expect("answer");
    let opened = answer.form.expect("bell schedules");
    assert!(!answer.usage.is_empty());
    let mut short = opened.usual.clone();
    short.id = None;
    short.name = "Short day".to_owned();
    short.weekdays = vec![5];
    let mut form = opened.clone();
    for other in &mut form.others {
        other.weekdays.retain(|day| *day != 5);
    }
    form.others.push(short);
    run.saved(|state| save_bells_command(state, &timetable, Some(&opened), &form));
    let read = || bells_form(&run, &timetable).expect("answer").form;
    let opened = read().expect("form");
    let found = opened.others.iter().find(|item| item.name == "Short day");
    assert_eq!(found.expect("saved").weekdays, [5]);

    // The same period is wrong in the second schedule only, and named there.
    let mut wrong = opened.clone();
    let last = wrong
        .others
        .iter()
        .position(|item| item.name == "Short day");
    let last = last.expect("position");
    wrong.others[last].periods[1].end = wrong.others[last].periods[1].start.clone();
    wrong.others[last].name = " ".to_owned();
    let save = |form: &BellsInput| {
        run.refused(|state| save_bells_command(state, &timetable, Some(&opened), form))
    };
    let error = |field: &str, index, problem| FieldError {
        field: field.to_owned(),
        index,
        problem,
    };
    let path = format!("others.{last}");
    let expected = [
        error(&path, None, FieldProblem::NameMissing),
        error(
            &format!("{path}.periods"),
            Some(1),
            FieldProblem::EndNotAfterStart,
        ),
    ];
    assert_eq!(save(&wrong).fields, expected);
    let mut wrong = opened.clone();
    wrong.usual.periods.clear();
    wrong.usual.name.clear();
    let expected = [
        error("usual", None, FieldProblem::NameMissing),
        error("usual", None, FieldProblem::LessonPeriodMissing),
    ];
    assert_eq!(save(&wrong).fields, expected);
    // A period that lessons need.
    let mut wrong = opened.clone();
    let used = answer.usage.keys().next().expect("used");
    let has = |id: &Option<String>| id.as_ref() == Some(used);
    wrong.usual.periods.retain(|period| !has(&period.id));
    assert_eq!(save(&wrong).reason, RefusalReason::InUse);
    // A day with two schedules.
    let mut wrong = opened.clone();
    let mut twice = wrong.others[last].clone();
    twice.id = None;
    wrong.others.push(twice);
    let path = format!("others.{}", wrong.others.len() - 1);
    assert_eq!(
        save(&wrong).fields,
        [error(&path, None, FieldProblem::Invalid)]
    );

    // Another timetable's schedules are not there for this form, and free times have none.
    let new = new_timetable("Free", NewTimesInput::Free { minutes: 45 });
    let free = run.saved(|state| create_timetable(state, &new)).id;
    assert_eq!(bells_form(&run, &free).expect("answer").form, None);
    let refusal = run.refused(|state| save_bells_command(state, &free, None, &opened));
    assert_eq!(refusal.reason, RefusalReason::NotFound);
    let mut first = opened.clone();
    first.others.clear();
    first.usual.id = None;
    run.saved(|state| save_bells_command(state, &free, None, &first));
    let current = bells_form(&run, &free).expect("answer").form.expect("now");
    // Opened with free times, and there are schedules by now.
    let answer = save_bells_command(&run, &free, None, &first).expect("answer");
    let both = ChangedMeanwhile {
        yours: AnyForm::Bells(first),
        current: AnyForm::Bells(current),
    };
    assert_eq!(answer, EditAnswer::Changed(Box::new(both)));
}

#[test]
fn a_timetable_is_put_away_taken_back_and_chosen() {
    let run = Run::new();
    let first = run.timetable();
    let new = new_timetable("Next", NewTimesInput::Free { minutes: 45 });
    let second = run.saved(|state| create_timetable(state, &new)).id;
    run.saved(|state| choose_timetable(state, &first));
    assert_eq!(run.timetable(), first);
    run.saved(|state| set_timetable_archived(state, &first, true));
    assert_eq!(run.timetable(), second);
    let refusal = run.refused(|state| choose_timetable(state, &first));
    assert_eq!(refusal.reason, RefusalReason::Archived);
    let refusal = run.refused(|state| create_subject(state, &first, &subject("Art")));
    assert_eq!(refusal.reason, RefusalReason::Archived);
    run.saved(|state| set_timetable_archived(state, &first, false));
    run.saved(|state| choose_timetable(state, &first));
    take_back(&run, Step::Undo).expect("undone");
    assert_eq!(run.timetable(), second);
}

#[test]
fn undo_and_redo_go_back_and_forth() {
    let run = Run::new();
    let labels = |undo: Option<&str>, redo: Option<&str>| UndoHistory {
        undo: undo.map(str::to_owned),
        redo: redo.map(str::to_owned),
    };
    assert_eq!(history(&run).expect("labels"), labels(None, None));
    let told = run.told();
    let nothing = take_back(&run, Step::Undo).expect("answer");
    assert_eq!(
        (nothing.outcome, nothing.label),
        (UndoOutcome::Nothing, None)
    );
    assert_eq!(run.told(), told, "nothing written");

    let subject = run.subject();
    let opened = subject_form(&run, &subject).expect("form");
    let lessons = |run: &Run| {
        let data = run.data().expect("data");
        let live = data.lessons.iter().filter(|item| !item.meta.is_deleted);
        live.count()
    };
    let before = lessons(&run);
    run.saved(|state| delete_subject_command(state, &subject));
    assert!(lessons(&run) < before);

    let told = run.told();
    let undone = take_back(&run, Step::Undo).expect("answer");
    assert_eq!(undone.outcome, UndoOutcome::Done);
    assert_eq!(undone.label.as_deref(), Some("subject.delete"));
    assert!(undone.skipped.is_empty() && !undone.changed.is_empty());
    assert_eq!(undone.history, labels(None, Some("subject.delete")));
    assert_eq!(lessons(&run), before);
    assert_eq!(subject_form(&run, &subject).expect("form"), opened);
    assert_eq!(run.told(), told + 1);
    assert_eq!(run.encoded(), run.stored().encode());

    let repeated = take_back(&run, Step::Redo).expect("answer");
    assert_eq!(repeated.history, labels(Some("subject.delete"), None));
    assert!(subject_form(&run, &subject).is_err());
    assert_eq!(run.told(), told + 2);
}

/// KI-32: the interface can say "partly undone", and why.
#[test]
fn a_half_undo_is_not_called_done() {
    let exam = Uuid::from_bytes([1; 16]);
    let done = |outcome, skipped| Changed {
        label: Some("exam.complete".to_owned()),
        outcome,
        changed: vec![(RecordType::Planner(EntityType::Task), exam)],
        skipped_pages: Vec::new(),
        skipped,
        warnings: Vec::new(),
    };
    let none = || UndoHistory {
        undo: None,
        redo: None,
    };
    let left = Skipped {
        entity: EntityType::Exam,
        id: exam,
        reason: SkipReason::DeletedSince,
    };
    let answer = undo_answer(done(Outcome::Done, vec![left]), none()).expect("answer");
    assert_eq!(answer.outcome, UndoOutcome::Partly);
    let view = SkippedView {
        entity: "exam".to_owned(),
        id: exam.to_string(),
        reason: SkippedReason::DeletedSince,
    };
    assert_eq!(answer.skipped, [view]);
    let refused = Outcome::Refused(EditError::LastTimetable);
    let answer = undo_answer(done(refused, Vec::new()), none()).expect("answer");
    assert_eq!(answer.outcome, UndoOutcome::Refused);
    let reason = answer.refusal.expect("a reason").reason;
    assert_eq!(reason, RefusalReason::LastTimetable);
}

/// Name and content of every file below a directory.
fn files(directory: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(directory).expect("directory") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            found.insert(path.clone(), std::fs::read(path).expect("file"));
        }
    }
    found
}

#[test]
fn a_fixture_run_never_writes_to_the_real_profile() {
    let own = tempfile::tempdir().expect("folder");
    let profile = own.path().join("profile");
    let real = AppState::open(&profile, Dev::default());
    assert!(matches!(
        create_task(&real, &task("Mine")),
        Ok(EditAnswer::Saved(_))
    ));
    real.close();
    let before = files(&profile);
    assert!(!before.is_empty());

    let run = Run::with_profile(&profile);
    assert!(!run.encoded().contains("Mine"));
    run.saved(|state| create_task(state, &task("Sample")));
    take_back(&run, Step::Undo).expect("undone");
    drop(run);
    assert_eq!(files(&profile), before);

    // A development clock without a fixture would put false times into the student's records.
    let dev = Dev {
        now: Some(NOW),
        ..Dev::default()
    };
    let real = AppState::open(&profile, dev);
    let error = create_task(&real, &task("Later")).unwrap_err();
    assert_eq!(error.code, ErrorCode::StorageUnavailable);
    assert_eq!(real.data().expect("data").tasks.len(), 1);
    assert_eq!(real.reminders().told.load(Ordering::Relaxed), 0);
    real.close();
    let error = create_task(&real, &task("Later")).unwrap_err();
    assert_eq!(error.code, ErrorCode::StorageUnavailable);
}

#[derive(Clone, Copy, PartialEq)]
enum Source {
    State,
    Notes,
    Files,
    Other,
}

/// How a source file could write past [`AppState::change`]. The compiler guarantees KI-26 for the store that the app holds:
/// it is a private field of `AppState`, and outside `state.rs` nothing can name it. Two things the compiler allows are
/// looked for here: another use of `tabula_store` elsewhere, and a second way to write inside `state.rs`.
///
/// The notes have the second and last way: `AppState::write_note` in `state/notes.rs`, which `state/files.rs` uses for two
/// things that are no edit, and the store's own test
/// `only_these_places_write_notes` behind it.
fn bypasses(file: Source, text: &str) -> Vec<String> {
    let code = text.split("#[cfg(test)]\nmod tests").next().expect("code");
    let mut found = Vec::new();
    if file == Source::Other {
        for (position, _) in code.match_indices("tabula_store") {
            let line = code[position..].lines().next().expect("a line");
            if !["tabula_store::Outcome;", "tabula_store::SearchResults;"].contains(&line) {
                found.push(line.to_owned());
            }
        }
        return found;
    }
    // Whole words, so that it does not matter how the function is called.
    let words: Vec<_> = code
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .collect();
    let calls: &[(&str, usize)] = match file {
        Source::Notes => &[
            ("tabula_store::", 5),
            // One definition, and what is told to it.
            (".write_note(|store|", 6),
            ("fn write_note<", 1),
            ("self.store()", 3),
            ("&mut Store", 1),
            ("append_note(page", 2),
            ("put_note_snapshot(", 1),
            ("quarantine_operation(", 1),
            ("offer_recovered(", 1),
            ("settle_recovered(page, number", 1),
            ("put_note_text(", 1),
            ("expired_pages(", 1),
        ],
        Source::Files => &[
            ("tabula_store::", 1),
            // "It may be run", and the clean-up. The records go through `change`.
            (".write_note(|store|", 2),
            ("allow_run(", 1),
            ("clean_attachments(", 1),
            ("self.store()", 0),
            ("&mut Store", 0),
            ("self.change(", 3),
            ("Step::Purge(", 1),
        ],
        _ => &[
            ("undo(", 1),
            ("redo(", 1),
            ("write(store,", 1),
            ("&mut Store", 1),
        ],
    };
    // A page goes for good only through `AppState::purge`, which looks after changed files.
    if file != Source::Files && code.contains("change(Step::Purge(") {
        found.push("a purge past the question".to_owned());
    }
    let in_state = usize::from(file == Source::State);
    for (word, times) in [
        ("save_edit", in_state),
        ("save_notebook", in_state),
        ("purge_page", in_state),
        ("create_linked_task", in_state),
        ("add_attachment", in_state),
        ("copy_attachments", in_state),
        // A fixture's records, into its own store.
        ("import", in_state),
        ("apply", 0),
        ("restore", 0),
        // At the start, before anybody has the store.
        ("retry_quarantined", in_state),
        ("restore_overwritten", 0),
        ("clear_undo", 0),
        ("clear_overwritten_values", 0),
    ] {
        let count = words.iter().filter(|other| **other == word).count();
        if count != times {
            found.push(format!("{word}: {count}"));
        }
    }
    for &(call, times) in calls {
        let count = code.matches(call).count();
        if count != times {
            found.push(format!("{call}: {count}"));
        }
    }
    found
}

#[test]
fn nothing_but_change_writes() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let is_test = |path: &Path| path.components().any(|part| part.as_os_str() == "tests");
    for (path, text) in files(&sources) {
        if is_test(&path) || path.ends_with("tests.rs") {
            continue;
        }
        let text = String::from_utf8(text).expect("text");
        let file = if path.ends_with("src/state.rs") {
            Source::State
        } else if path.ends_with("src/state/notes.rs") {
            Source::Notes
        } else if path.ends_with("src/state/files.rs") {
            Source::Files
        } else {
            Source::Other
        };
        assert_eq!(bypasses(file, &text), [""; 0], "{}", path.display());
        // The four of the review, each in this file.
        let added: &[&str] = match file {
            Source::State => &[
                "s.apply(&c, &k)",
                "Store::apply(s, &c, &k)",
                "s.save_notebook(e, l, 0)",
            ],
            Source::Notes => &[
                "s.append_note(page, p, e, &o, 0)",
                "self.write_note(|store| store.put_note_text(&n, t))",
                "s.save_edit(e, l, 0)",
                "s.purge_page(&b, p, 0)",
            ],
            Source::Files => &[
                "self.write_note(|store| store.settle_recovered(p, 1, true))",
                "s.add_attachment(&b, n, l, 0)",
                "tabula_store::restore(d, b, e, 0)",
            ],
            Source::Other => &[
                "tabula_store::Store::open(d, e, 0)",
                "tabula_store::restore(d, b, e, 0)",
            ],
        };
        // Nothing takes notes from outside before the helper process exists (KI-9, KI-23).
        for call in ["receive(", "merge_snapshot(", "lost_content("] {
            assert!(!text.contains(call), "{}: {call}", path.display());
        }
        let reads_notes = text.contains("tabula_notes::");
        assert!(
            !reads_notes || path.ends_with("state/notes.rs") || path.ends_with("commands/notes.rs"),
            "{}",
            path.display()
        );
        for code in added {
            let text = format!("fn bypass() {{ {code}; }}\n{text}");
            assert!(!bypasses(file, &text).is_empty(), "{code}");
        }
    }
}

/// A second timetable with one term, which a lesson is limited to, and one break.
fn other_timetable(run: &Run) -> (String, TermsInput) {
    let own = run.timetable();
    let form = new_timetable("Other", NewTimesInput::Free { minutes: 45 });
    let made = run.saved(|state| create_timetable(state, &form)).id;
    let form = TermsInput {
        terms: vec![TermInput {
            id: None,
            name: "Autumn".to_owned(),
            range: range("2026-09-01", "2027-01-31"),
        }],
        breaks: vec![BreakInput {
            id: None,
            name: "Snow".to_owned(),
            range: range("2026-12-01", "2026-12-02"),
            kind: "holiday".to_owned(),
        }],
    };
    let opened = terms_form(run, &made).expect("form");
    run.saved(|state| save_terms_command(state, &made, &opened, &form));
    let terms = terms_form(run, &made).expect("form");
    let subject = run.saved(|state| create_subject(state, &made, &subject("Art")));
    let form = LessonInput {
        validity: ValidityInput::Terms {
            term_ids: terms.terms[0].id.iter().cloned().collect(),
        },
        ..lesson(subject.id)
    };
    run.saved(|state| create_lesson(state, &made, &form));
    (own, terms)
}

#[test]
fn a_terms_form_cannot_touch_another_timetable() {
    let run = Run::new();
    let (own, foreign) = other_timetable(&run);
    let opened = terms_form(&run, &own).expect("form");
    let mut with_term = opened.clone();
    with_term.terms.push(foreign.terms[0].clone());
    let mut with_break = opened.clone();
    with_break.breaks.push(foreign.breaks[0].clone());
    for with in [&with_term, &with_break] {
        let mut renamed = with.clone();
        for item in &mut renamed.terms[opened.terms.len()..] {
            item.name = "Mine".to_owned();
        }
        for item in &mut renamed.breaks[opened.breaks.len()..] {
            item.name = "Mine".to_owned();
        }
        // Renamed as if new, renamed, and deleted.
        for (before, after) in [(&opened, &renamed), (with, &renamed), (with, &opened)] {
            let refusal = run.refused(|state| save_terms_command(state, &own, before, after));
            assert_eq!(refusal.reason, RefusalReason::NotFound);
        }
    }
    // Its own form is refused for the lesson.
    let other = run.timetable();
    let none = TermsInput {
        terms: Vec::new(),
        ..foreign.clone()
    };
    let refusal = run.refused(|state| save_terms_command(state, &other, &foreign, &none));
    assert_eq!(
        (refusal.reason, refusal.count),
        (RefusalReason::InUse, Some(1))
    );
}

/// A form that was opened with a value that is too long or of a newer kind, which is gone meanwhile.
#[test]
fn a_form_that_became_outdated_comes_back_with_both_versions() {
    let run = Run::new();
    let made = run.saved(|state| create_task(state, &task("Essay")));
    let id: Id<tabula_core::TaskItem> = made.id.parse().expect("id");
    let put = |title: &str, kind: TaskKind| {
        let change = |edit: &mut Editing| {
            let mut tasks = edit.database().tasks.iter();
            let mut stored = tasks.find(|task| task.id == id).expect("task").clone();
            title.clone_into(&mut stored.title);
            stored.kind = kind.clone();
            edit.put(&stored)
        };
        run.change(Step::Edit(Some("test"), &change))
            .expect("stored");
    };
    let long = "x".repeat(600);
    let newer = || TaskKind::Unknown("newer".to_owned());
    for (title, kind) in [(&*long, TaskKind::Todo), ("Essay", newer())] {
        put(title, kind);
        let opened = task_form(&run, &made.id).expect("form");
        put("Short", TaskKind::Todo);
        // The student did not touch the outdated value: it is not written, so it is not in the way.
        let mut form = opened.clone();
        form.notes = Some(format!("A page, {}", opened.kind));
        run.saved(|state| update_task(state, &made.id, &opened, &form));
        let mut merged = task_form(&run, &made.id).expect("form");
        assert_eq!((&*merged.title, &*merged.kind), ("Short", "todo"));
        assert_eq!(merged.notes, form.notes);
        // What the student does wrong stays a refusal.
        form.notes = Some("x".repeat(LONG));
        let problems = run.problems(|state| update_task(state, &made.id, &opened, &form));
        assert!(problems.contains(&("notes".to_owned(), FieldProblem::TooLong)));

        // A list with an outdated value in it, which the student did change.
        let part = |title: &str| SubtaskInput {
            id: Some(id.to_string()),
            title: title.to_owned(),
            is_done: false,
        };
        let parts = |title: &str| {
            let change = |edit: &mut Editing| {
                let mut tasks = edit.database().tasks.iter();
                let stored = tasks.find(|task| task.id == id).expect("task");
                let opened = TaskForm::of(stored);
                let mut form = opened.clone();
                form.subtasks = vec![SubtaskForm {
                    id: id.to_string().parse().expect("id"),
                    title: title.to_owned(),
                    is_done: false,
                }];
                save_task(edit, id, Some(&opened), &form)
            };
            run.change(Step::Edit(Some("test"), &change))
                .expect("stored");
        };
        parts(&long);
        let opened = task_form(&run, &made.id).expect("form");
        parts("Short");
        let current = task_form(&run, &made.id).expect("form");
        assert_eq!(current.subtasks, [part("Short")]);
        let mut form = opened.clone();
        form.subtasks[0].is_done = true;
        let (told, before) = (run.told(), run.encoded());
        let answer = update_task(&run, &made.id, &opened, &form).expect("no failure");
        let both = ChangedMeanwhile {
            yours: AnyForm::Task(form.clone()),
            current: AnyForm::Task(current.clone()),
        };
        assert_eq!(answer, EditAnswer::Changed(Box::new(both)));
        assert_eq!((run.told(), run.encoded()), (told, before));
        // The way out.
        merged.clone_from(&current);
        merged.subtasks[0].is_done = true;
        run.saved(|state| update_task(state, &made.id, &current, &merged));
    }
    // Other newer values stay, and the form is saved.
    let opened = task_form(&run, &made.id).expect("form");
    put("Newer title", TaskKind::Todo);
    let mut form = opened.clone();
    form.notes = Some("More".to_owned());
    run.saved(|state| update_task(state, &made.id, &opened, &form));
    assert_eq!(
        task_form(&run, &made.id).expect("form").title,
        "Newer title"
    );
    // Deleted meanwhile is said as such, whatever the form holds.
    put(&long, newer());
    let opened = task_form(&run, &made.id).expect("form");
    run.saved(|state| delete_task_command(state, &made.id));
    let refusal = run.refused(|state| update_task(state, &made.id, &opened, &opened));
    assert_eq!(refusal.reason, RefusalReason::Deleted);
}

#[test]
fn lists_the_week_offset_and_the_bell_name_have_limits() {
    let run = Run::new();
    let topics = |topics| ExamInput {
        topics,
        ..exam("Midterm")
    };
    let topic = "Vectors".to_owned();
    run.saved(|state| create_exam(state, &topics(vec![topic.clone(); 200])));
    let create = |list| run.problems(|state| create_exam(state, &topics(list)));
    let at = |field: &str, problem| vec![(field.to_owned(), problem)];
    let many = at("topics", FieldProblem::TooManyParts);
    assert_eq!(create(vec![topic; 201]), many);
    let long = at("topics", FieldProblem::TooLong);
    assert_eq!(create(vec!["x".repeat(501)]), long);

    let timetable = run.timetable();
    let opened = timetable_form(&run, &timetable).expect("form");
    let form = |offset| TimetableInput {
        rotation: RotationInput::WeekCycle {
            length: 2,
            anchor: AnchorInput::IsoWeekParity {
                policy: "strict".to_owned(),
                offset,
            },
            labels: None,
        },
        ..opened.clone()
    };
    let wrong = at("rotation", FieldProblem::Invalid);
    for offset in [11, -11, i64::MAX] {
        let problems = run
            .problems(|state| update_timetable(state, &timetable, &opened, &form(offset), "Bells"));
        assert_eq!(problems, wrong, "{offset}");
    }
    let (told, before) = (run.told(), run.encoded());
    let save = |name: &str| update_timetable(&run, &timetable, &opened, &form(10), name);
    let error = save(&"x".repeat(101)).unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidArgument);
    assert_eq!((run.told(), run.encoded()), (told, before));
    run.saved(|_| save(&"x".repeat(100)));
}

#[test]
fn an_undo_passes_its_warnings_on() {
    let run = Run::new();
    // The day change stays when its lesson is gone, as after a deletion elsewhere; its undo brings it back like that.
    let timetable = run.timetable();
    let change = DayChangeInput::CancelLesson {
        lesson_id: id("22"),
    };
    let made = run.saved(|state| create_day_change(state, &timetable, "2026-10-20", &change));
    let lesson: Id<tabula_core::Lesson> = id("22").parse().expect("id");
    let only_lesson = |edit: &mut Editing| edit.delete(lesson);
    run.change(Step::Edit(Some("test"), &only_lesson))
        .expect("saved");
    run.saved(|state| delete_day_change_command(state, &made.id));
    let undone = take_back(&run, Step::Undo).expect("answer");
    assert_eq!(undone.outcome, UndoOutcome::Done);
    let warning = undone.warnings.iter().find(|item| item.id == made.id);
    let warning = warning.expect("a warning");
    assert_eq!(warning.code, "referencesDeletedEntity");
    assert_eq!(warning.related, Some(id("22")));
    assert!(!warning.is_error);
}

/// The first new subject writes down the order that the student sees, not the stand-in of the core ("a" before "B").
#[test]
fn a_new_subject_keeps_the_order_on_the_screen() {
    let run = Run::new();
    let timetable = run.timetable();
    let unordered = |edit: &mut Editing| {
        let subjects = edit.database().subjects.clone();
        let own = subjects
            .into_iter()
            .filter(|item| !item.meta.is_deleted && item.timetable_id.to_string() == timetable);
        for (index, mut subject) in own.enumerate() {
            subject.sort_index = None;
            match index {
                0 => subject.name = "a".to_owned(),
                1 => subject.name = "B".to_owned(),
                _ => {}
            }
            edit.put(&subject)?;
        }
        Ok(())
    };
    run.change(Step::Edit(Some("test"), &unordered))
        .expect("saved");
    let shown = || -> Vec<String> {
        let library = library_view(&run.data().expect("data"));
        let own = library.subjects.into_iter();
        let own = own.filter(|item| item.timetable_id == timetable);
        own.map(|item| item.subject.id).collect()
    };
    let before = shown();
    let made = run.saved(|state| create_subject(state, &timetable, &subject("0")));
    assert_eq!(shown(), [before, vec![made.id]].concat());
}

/// A change that fails on the way tells nobody and leaves the records.
#[test]
fn an_edit_that_ends_with_an_error_leaves_no_trace() {
    let run = Run::new();
    let (told, before) = (run.told(), run.encoded());
    let half = |edit: &mut Editing| {
        let form = TaskForm {
            title: "Half".to_owned(),
            ..TaskForm::new(None, false, edit.today())
        };
        save_task(edit, Id::new(Uuid::from_bytes([1; 16])), None, &form)?;
        Err(EditError::LastTimetable)
    };
    let error = run.change(Step::Edit(Some("test"), &half)).unwrap_err();
    assert!(matches!(
        error,
        ChangeError::Refused(EditError::LastTimetable)
    ));
    assert_eq!((run.told(), run.encoded()), (told, before));
    assert_eq!(run.stored().encode(), run.encoded());
}

#[test]
fn a_request_with_an_unknown_key_is_not_read() {
    let mut json = serde_json::to_value(task("Essay")).expect("JSON");
    assert!(serde_json::from_value::<TaskInput>(json.clone()).is_ok());
    json["path"] = "C:/x".into();
    assert!(serde_json::from_value::<TaskInput>(json).is_err());
}

/// The same edits through the core alone, with its own forms.
struct Mirror {
    data: Database,
    clock: HybridLogicalClock,
    calendar: Calendar,
    undos: Vec<Undo>,
    redos: Vec<Undo>,
}

impl Mirror {
    /// Whether the edit was accepted.
    fn edit(&mut self, change: impl FnOnce(&mut Editing) -> Result<(), EditError>) -> bool {
        let mut edit = Editing::new(&self.data, &self.clock, &self.calendar, NOW);
        let done = change(&mut edit).and_then(|()| edit.finish());
        let Ok(done) = done else { return false };
        if !done.changes.is_empty() {
            self.undos.push(done.undo);
            self.redos.clear();
            (self.data, self.clock) = (done.database, done.clock);
        }
        true
    }

    fn take_back(&mut self, is_redo: bool) {
        let (from, to) = match is_redo {
            false => (&mut self.undos, &mut self.redos),
            true => (&mut self.redos, &mut self.undos),
        };
        let Some(step) = from.pop() else { return };
        let mut edit = Editing::new(&self.data, &self.clock, &self.calendar, NOW);
        let done = undo_edit(&mut edit, &step).and_then(|_| edit.finish());
        if let Ok(done) = done
            && !done.changes.is_empty()
        {
            if !done.undo.is_empty() {
                to.push(done.undo);
            }
            (self.data, self.clock) = (done.database, done.clock);
        }
    }
}

/// Numbers that look random and are the same in every run (SplitMix64).
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((mixed ^ (mixed >> 31)) % sides as u64).expect("small")
    }

    fn pick<'a, E: Stored>(&mut self, data: &'a Database) -> Option<&'a E> {
        let live: Vec<_> = E::all(data)
            .iter()
            .filter(|item| !item.is_deleted())
            .collect();
        (!live.is_empty()).then(|| live[self.roll(live.len())])
    }

    fn uuid(&mut self) -> Uuid {
        let mut bytes = [0; 16];
        bytes.fill_with(|| u8::try_from(self.roll(256)).expect("a byte"));
        Uuid::from_random(bytes)
    }
}

/// One random command, and the same through the core. Both must be accepted or both refused.
fn step(run: &Run, mirror: &mut Mirror, dice: &mut Dice) -> &'static str {
    let data = mirror.data.clone();
    let title = ["Essay", " Poem ", "", "Čítanie"][dice.roll(4)].to_owned();
    let day = format!("2026-10-{:02}", 10 + dice.roll(20));
    let date = day.parse().expect("date");
    let active = data.active_timetable().expect("active").id;
    // The ID of a new record, or any when it was refused.
    let made = |answer: Result<EditAnswer, CommandError>| match answer.expect("no failure") {
        EditAnswer::Saved(saved) => (true, saved.id.parse().expect("ID")),
        EditAnswer::Refused(_) | EditAnswer::Changed(_) => (false, Uuid::from_bytes([9; 16])),
    };
    let (name, (accepted, _), expected) = match dice.roll(26) {
        0 | 1 => {
            let part = dice.uuid();
            let subject = dice.pick::<tabula_core::Subject>(&data).map(|item| item.id);
            let is_next = dice.roll(2) == 0;
            let answer = made(create_task(
                run,
                &TaskInput {
                    kind: "homework".to_owned(),
                    subject_id: subject.map(|id| id.to_string()),
                    due: match is_next {
                        true => DueInput::NextLesson,
                        false => DueInput::Date { date: day.clone() },
                    },
                    subtasks: vec![SubtaskInput {
                        id: Some(part.to_string()),
                        title: "Part".to_owned(),
                        is_done: is_next,
                    }],
                    repeat: Some(RepeatInput {
                        frequency: "weekly".to_owned(),
                        interval: 2,
                        weekdays: vec![5, 1],
                        until: Some("2026-10-25".to_owned()),
                    }),
                    ..task(&title)
                },
            ));
            let form = TaskForm {
                title,
                kind: TaskKind::Homework,
                subject_id: subject,
                timetable_id: None,
                due: match is_next {
                    true => DueChoice::NextLesson,
                    false => DueChoice::Date(date),
                },
                subtasks: vec![SubtaskForm {
                    id: Id::new(part),
                    title: "Part".to_owned(),
                    is_done: is_next,
                }],
                repeat: Some(tabula_core::RepeatRule {
                    frequency: tabula_core::RepeatFrequency::Weekly,
                    interval: 2,
                    weekdays: BTreeSet::from([Weekday::Monday, Weekday::Friday]),
                    until: Some("2026-10-25".parse().expect("date")),
                }),
                ..TaskForm::new(None, false, date)
            };
            let same = mirror.edit(|edit| save_task(edit, Id::new(answer.1), None, &form));
            ("create_task", answer, same)
        }
        2 | 3 => {
            let Some(stored) = dice.pick::<tabula_core::TaskItem>(&data) else {
                return "";
            };
            let id = stored.id;
            let opened = task_form(run, &id.to_string()).expect("form");
            let mut form = opened.clone();
            form.title.clone_from(&title);
            form.priority = "urgent".to_owned();
            form.due = DueInput::DateTime {
                date: day.clone(),
                time: "18:30".to_owned(),
            };
            form.subtasks.reverse();
            let answer = made(update_task(run, &id.to_string(), &opened, &form));
            let opened = TaskForm::of(stored);
            let mut form = opened.clone();
            form.title = title;
            form.priority = TaskPriority::Urgent;
            form.due = DueChoice::DateTime(date, "18:30".parse().expect("time"));
            form.subtasks.reverse();
            let same = mirror.edit(|edit| save_task(edit, id, Some(&opened), &form));
            ("update_task", answer, same)
        }
        4 | 5 => {
            let Some(stored) = dice.pick::<tabula_core::TaskItem>(&data) else {
                return "";
            };
            let (id, is_done) = (stored.id, stored.completed_at.is_none());
            let answer = made(toggle_task(run, &id.to_string(), is_done));
            let same = mirror.edit(|edit| match is_done {
                true => complete_task(edit, id),
                false => reopen_task(edit, id),
            });
            ("toggle_task_done", answer, same)
        }
        6 => {
            let Some(stored) = dice.pick::<tabula_core::TaskItem>(&data) else {
                return "";
            };
            let answer = made(delete_task_command(run, &stored.id.to_string()));
            let same = mirror.edit(|edit| delete_task(edit, stored.id));
            ("delete_task", answer, same)
        }
        7 => {
            let answer = made(create_exam(
                run,
                &ExamInput {
                    date: day,
                    timetable_id: Some(active.to_string()),
                    topics: vec!["Vectors".to_owned()],
                    ..exam(&title)
                },
            ));
            let form = ExamForm {
                timetable_id: Some(active),
                title,
                date,
                topics: vec!["Vectors".to_owned()],
                ..ExamForm::new(None, date)
            };
            let same = mirror.edit(|edit| save_exam(edit, Id::new(answer.1), None, &form));
            ("create_exam", answer, same)
        }
        8 => {
            let Some(stored) = dice.pick::<tabula_core::Exam>(&data) else {
                return "";
            };
            let id = stored.id;
            let opened = exam_form(run, &id.to_string()).expect("form");
            let form = ExamInput {
                date: day,
                start: Some("09:00".to_owned()),
                end: Some("10:30".to_owned()),
                ..opened.clone()
            };
            let answer = made(update_exam(run, &id.to_string(), &opened, &form));
            let opened = ExamForm::of(stored);
            let form = ExamForm {
                date,
                start: Some("09:00".parse().expect("time")),
                end: Some("10:30".parse().expect("time")),
                ..opened.clone()
            };
            let same = mirror.edit(|edit| save_exam(edit, id, Some(&opened), &form));
            ("update_exam", answer, same)
        }
        9 => {
            let Some(stored) = dice.pick::<tabula_core::Exam>(&data) else {
                return "";
            };
            let answer = made(delete_exam_command(run, &stored.id.to_string()));
            let same = mirror.edit(|edit| delete_exam(edit, stored.id));
            ("delete_exam", answer, same)
        }
        10 => {
            let shown = library_view(&data).subjects.into_iter();
            let shown: Vec<_> = shown
                .map(|item| item.subject.id.parse().expect("ID"))
                .collect();
            let timetable = active.to_string();
            let answer = made(create_subject(run, &timetable, &subject(&title)));
            let form = SubjectForm {
                name: title,
                short_name: None,
                color: "#336699".parse().expect("colour"),
                color_name: None,
                symbol: None,
                default_room: None,
                default_building: None,
                default_teacher: None,
                notes: None,
                credits: String::new(),
                credits_earned: false,
            };
            let id = Id::new(answer.1);
            let same = mirror.edit(|edit| save_subject(edit, id, active, &shown, None, &form));
            ("create_subject", answer, same)
        }
        11 => {
            let Some(stored) = dice.pick::<tabula_core::Subject>(&data) else {
                return "";
            };
            let (id, timetable) = (stored.id, stored.timetable_id);
            let opened = subject_form(run, &id.to_string()).expect("form");
            let form = SubjectInput {
                name: title.clone(),
                color: "#AA0000".to_owned(),
                ..opened.clone()
            };
            let answer = made(update_subject(run, &id.to_string(), &opened, &form));
            let opened = SubjectForm::of(stored);
            let form = SubjectForm {
                name: title,
                color: "#AA0000".parse().expect("colour"),
                ..opened.clone()
            };
            let same =
                mirror.edit(|edit| save_subject(edit, id, timetable, &[], Some(&opened), &form));
            ("update_subject", answer, same)
        }
        12 => {
            let Some(stored) = dice.pick::<tabula_core::Subject>(&data) else {
                return "";
            };
            let answer = made(delete_subject_command(run, &stored.id.to_string()));
            let same = mirror.edit(|edit| delete_subject(edit, stored.id));
            ("delete_subject", answer, same)
        }
        13 => {
            let Some(subject) = dice.pick::<tabula_core::Subject>(&data) else {
                return "";
            };
            let timetable = subject.timetable_id;
            let form = lesson(subject.id.to_string());
            let answer = made(create_lesson(run, &timetable.to_string(), &form));
            let day = DayKey::Weekday {
                weekday: Weekday::Friday,
            };
            let times = LessonSlot::Time {
                start: "17:00".parse().expect("time"),
                end: "17:45".parse().expect("time"),
            };
            let form = LessonForm {
                subject_id: Some(subject.id),
                ..LessonForm::new(None, day, Some(times))
            };
            let id = Id::new(answer.1);
            let same = mirror.edit(|edit| save_lesson(edit, id, timetable, None, &form));
            ("create_lesson", answer, same)
        }
        14 => {
            let Some(stored) = dice.pick::<tabula_core::Lesson>(&data) else {
                return "";
            };
            let (id, timetable) = (stored.id, stored.timetable_id);
            if dice.roll(3) == 0 {
                let answer = made(delete_lesson_command(run, &id.to_string()));
                let same = mirror.edit(|edit| delete_lesson(edit, id));
                ("delete_lesson", answer, same)
            } else {
                let opened = lesson_form(run, &id.to_string()).expect("form");
                let form = LessonInput {
                    teacher: Some(title.clone()),
                    cycle_weeks: vec![1],
                    ..opened.clone()
                };
                let answer = made(update_lesson(run, &id.to_string(), &opened, &form));
                let opened = LessonForm::of(stored);
                let form = LessonForm {
                    teacher: Some(title),
                    cycle_weeks: BTreeSet::from([1]),
                    ..opened.clone()
                };
                let same =
                    mirror.edit(|edit| save_lesson(edit, id, timetable, Some(&opened), &form));
                ("update_lesson", answer, same)
            }
        }
        15 => {
            let Some(stored) = dice.pick::<tabula_core::Lesson>(&data) else {
                return "";
            };
            let (lesson_id, timetable) = (stored.id, stored.timetable_id);
            match dice.roll(3) {
                0 => {
                    let change = DayChangeInput::CancelLesson {
                        lesson_id: lesson_id.to_string(),
                    };
                    let timetable_id = timetable.to_string();
                    let answer = made(create_day_change(run, &timetable_id, &day, &change));
                    let change = OverrideChange::CancelLesson { lesson_id };
                    let id = Id::new(answer.1);
                    let same =
                        mirror.edit(|edit| add_day_change(edit, id, timetable, date, &change));
                    ("create_day_change", answer, same)
                }
                1 => {
                    let Some(stored) = dice.pick::<tabula_core::ScheduleOverride>(&data) else {
                        return "";
                    };
                    let answer = made(delete_day_change_command(run, &stored.id.to_string()));
                    let same = mirror.edit(|edit| delete_day_change(edit, stored.id));
                    ("delete_day_change", answer, same)
                }
                _ => {
                    let is_absent = dice.roll(3) > 0;
                    let answer = made(set_absence(run, &lesson_id.to_string(), &day, is_absent));
                    let same = mirror.edit(|edit| match is_absent {
                        true => mark_absence(edit, lesson_id, date),
                        false => clear_absence(edit, lesson_id, date),
                    });
                    ("set_absence", answer, same)
                }
            }
        }
        16 => {
            let new = dice.uuid();
            let opened = terms_form(run, &active.to_string()).expect("form");
            let mut form = opened.clone();
            form.breaks.push(BreakInput {
                id: Some(new.to_string()),
                name: title.clone(),
                range: range(&day, "2026-10-29"),
                kind: "holiday".to_owned(),
            });
            let answer = made(save_terms_command(run, &active.to_string(), &opened, &form));
            let opened = TermsForm::of(&data, active);
            let mut form = opened.clone();
            form.breaks.push(BreakForm {
                id: Id::new(new),
                name: title,
                range: LocalDateRange {
                    start: date,
                    end: "2026-10-29".parse().expect("date"),
                },
                kind: BreakKind::Holiday,
            });
            let same = mirror.edit(|edit| save_terms(edit, active, &opened, &form));
            ("save_terms", answer, same)
        }
        17 => {
            let Some(stored) = dice.pick::<tabula_core::Timetable>(&data) else {
                return "";
            };
            let id = stored.id;
            match dice.roll(3) {
                0 => {
                    let form = new_timetable(&title, NewTimesInput::Free { minutes: 50 });
                    let answer = made(create_timetable(run, &form));
                    let new = NewTimetable {
                        name: title,
                        emoji: None,
                        times: NewTimes::Free(50),
                        bell_name: String::new(),
                        like: None,
                        school_year: None,
                        school: None,
                    };
                    let id = Id::new(answer.1);
                    let same = mirror.edit(|edit| {
                        add_timetable(edit, id, &new, || unreachable!())?;
                        set_active_timetable(edit, id)
                    });
                    ("create_timetable", answer, same)
                }
                1 => {
                    let answer = made(delete_timetable_command(run, &id.to_string()));
                    let same = mirror.edit(|edit| delete_timetable(edit, id));
                    ("delete_timetable", answer, same)
                }
                _ => {
                    let opened = timetable_form(run, &id.to_string()).expect("form");
                    let form = TimetableInput {
                        name: title.clone(),
                        density: "compact".to_owned(),
                        rotation_week_start: 7,
                        ..opened.clone()
                    };
                    let id_text = id.to_string();
                    let answer = made(update_timetable(run, &id_text, &opened, &form, "x"));
                    let opened = TimetableForm::of(stored);
                    let form = TimetableForm {
                        name: title,
                        density: tabula_core::Density::Compact,
                        rotation_week_start: Weekday::Sunday,
                        ..opened.clone()
                    };
                    let same = mirror.edit(|edit| {
                        save_timetable(edit, id, &opened, &form, "x", || unreachable!())
                    });
                    ("update_timetable", answer, same)
                }
            }
        }
        20 | 21 => {
            let Some(stored) = dice.pick::<tabula_core::Exam>(&data) else {
                return "";
            };
            let id = stored.id;
            if stored.completed_at.is_some() {
                let answer = made(reopen_exam_command(run, &id.to_string()));
                let same = mirror.edit(|edit| reopen_exam(edit, id));
                ("reopen_exam", answer, same)
            } else {
                // Without a result: the ID of its grade is not in the answer.
                let answer = made(complete_exam_command(run, &id.to_string(), None));
                let same = mirror.edit(|edit| complete_exam(edit, id));
                ("complete_exam", answer, same)
            }
        }
        22 => {
            let Some(subject) = dice.pick::<tabula_core::Subject>(&data) else {
                return "";
            };
            let value = ["1,5", "2", "x"][dice.roll(3)].to_owned();
            let form = GradeInput {
                subject_id: Some(subject.id.to_string()),
                date: day,
                ..grade(run, &value)
            };
            let answer = made(create_grade(run, &form));
            let form = GradeForm {
                title: "Test".to_owned(),
                value,
                ..GradeForm::new(Some(subject.id), None, date)
            };
            let same = mirror.edit(|edit| save_grade(edit, Id::new(answer.1), None, &form));
            ("create_grade", answer, same)
        }
        23 => {
            let Some(stored) = dice.pick::<tabula_core::Exam>(&data) else {
                return "";
            };
            let id = stored.id;
            let plan = study_plan(run, &id.to_string(), None).expect("plan");
            let answer = made(set_study_plan_command(run, &id.to_string(), &plan.sessions));
            let planner = StudyPlanner::new(&data, &mirror.calendar, id, NOW).expect("planner");
            let plan = planner.plan(planner.options());
            let same = mirror.edit(|edit| set_study_plan(edit, id, &plan.sessions));
            ("set_study_plan", answer, same)
        }
        24 => {
            let Some(stored) = dice.pick::<tabula_core::ScheduleOverride>(&data) else {
                return "";
            };
            let (id, timetable) = (stored.id, stored.timetable_id);
            let change = DayChangeInput::CancelDay { note: None };
            let answer = made(update_day_change(run, &id.to_string(), &day, &change));
            let change = OverrideChange::CancelDay { note: None };
            let same = mirror.edit(|edit| add_day_change(edit, id, timetable, date, &change));
            ("update_day_change", answer, same)
        }
        25 => {
            let Some(stored) = dice.pick::<tabula_core::Subject>(&data) else {
                return "";
            };
            let (id, limit) = (stored.id, i64::try_from(dice.roll(3)).expect("small") - 1);
            let id_text = id.to_string();
            let answer = made(set_subject_allowance_command(
                run,
                &id_text,
                None,
                Some(limit),
            ));
            let same = mirror.edit(|edit| set_subject_allowance(edit, id, None, Some(limit)));
            ("set_subject_allowance", answer, same)
        }
        18 => {
            take_back(run, Step::Undo).expect("undone");
            mirror.take_back(false);
            return "undo";
        }
        _ => {
            take_back(run, Step::Redo).expect("repeated");
            mirror.take_back(true);
            return "redo";
        }
    };
    assert_eq!(accepted, expected, "{name}");
    name
}

#[test]
fn random_commands_store_what_the_core_alone_makes() {
    let mut done = BTreeSet::new();
    for seed in 0..16 {
        let run = Run::new();
        let mut mirror = Mirror {
            data: Database::clone(&run.data().expect("data")),
            clock: run.clock(),
            calendar: run.calendar(),
            undos: Vec::new(),
            redos: Vec::new(),
        };
        let mut dice = Dice(seed);
        // Fewer than the journal holds.
        for number in 0..40 {
            let (told, before) = (run.told(), run.encoded());
            let name = step(&run, &mut mirror, &mut dice);
            let after = run.encoded();
            assert!(after == mirror.data.encode(), "{seed}, {number}: {name}");
            assert_eq!(run.told() - told, usize::from(after != before), "{name}");
            done.insert(name);
        }
        assert_eq!(run.stored().encode(), mirror.data.encode());
        assert_eq!(run.clock(), mirror.clock);
        let undo = mirror.undos.last().map(|undo| undo.to_json());
        assert_eq!(
            history(&run).expect("labels").undo.is_some(),
            undo.is_some()
        );
    }
    // 26 commands, undo and redo, and the empty name of a step without a record to pick.
    done.remove("");
    assert_eq!(done.len(), 28, "{done:?}");
}
