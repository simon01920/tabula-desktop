// SPDX-License-Identifier: AGPL-3.0-only
//! The commands that change the planner, on a fixture run: what they store, what they refuse, whom they tell.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tabula_core::calendar::Calendar;
use tabula_core::mutations::absences::{clear_absence, mark_absence};
use tabula_core::mutations::day_changes::{add_day_change, delete_day_change};
use tabula_core::mutations::exams::{ExamForm, delete_exam, save_exam};
use tabula_core::mutations::lessons::{LessonForm, delete_lesson, save_lesson};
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
use tabula_core::sync::HybridLogicalClock;
use tabula_core::{
    BreakKind, Database, DayKey, EntityType, Id, JsonCodec, LessonSlot, LocalDateRange,
    OverrideChange, TaskKind, TaskPriority, Uuid, Weekday,
};
use tabula_store::Outcome;

use super::super::edits::*;
use super::super::forms::*;
use super::super::views::{library_view, week_view};
use super::{NOW, id};
use crate::commands::{CommandError, ErrorCode};
use crate::state::{AppState, ChangeError, Changed, Dev, Step};

/// Fixture runs of one process share a folder.
pub fn one_at_a_time() -> MutexGuard<'static, ()> {
    static RUNS: Mutex<()> = Mutex::new(());
    RUNS.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Run {
    state: AppState,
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
    fn new() -> Self {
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

fn task(title: &str) -> TaskInput {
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
    run.change(Step::Edit("test", &put)).expect("stored");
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
        changed: vec![(EntityType::Task, exam)],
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
    let profile = std::env::temp_dir().join(format!("tabula-real-{}", std::process::id()));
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
    std::fs::remove_dir_all(&profile).expect("clear");
}

/// How a source file could write past [`AppState::change`]. The compiler guarantees KI-26 for the store that the app holds:
/// it is a private field of `AppState`, and outside `state.rs` nothing can name it. Two things the compiler allows are
/// looked for here: another use of `tabula_store` elsewhere, and a second way to write inside `state.rs`.
fn bypasses(is_state: bool, text: &str) -> Vec<String> {
    let code = text.split("#[cfg(test)]\nmod tests").next().expect("code");
    let mut found = Vec::new();
    if !is_state {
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
    for (word, times) in [
        ("tabula_store", 1),
        ("save_edit", 1),
        // A fixture's records, into its own store.
        ("import", 1),
        ("apply", 0),
        ("restore", 0),
        ("restore_overwritten", 0),
        ("create_linked_task", 0),
    ] {
        let count = words.iter().filter(|other| **other == word).count();
        if count != times {
            found.push(format!("{word}: {count}"));
        }
    }
    for (call, times) in [
        ("undo(", 1),
        ("redo(", 1),
        ("write(store,", 1),
        ("&mut Store", 1),
    ] {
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
        let is_state = path.ends_with("src/state.rs");
        assert_eq!(bypasses(is_state, &text), [""; 0], "{}", path.display());
        // The four of the review, each in this file.
        let added: &[&str] = match is_state {
            true => &["s.apply(&c, &k)", "Store::apply(s, &c, &k)"],
            false => &[
                "tabula_store::Store::open(d, e, 0)",
                "tabula_store::restore(d, b, e, 0)",
            ],
        };
        for code in added {
            let text = format!("fn bypass() {{ {code}; }}\n{text}");
            assert!(!bypasses(is_state, &text).is_empty(), "{code}");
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
        run.change(Step::Edit("test", &change)).expect("stored");
    };
    let long = "x".repeat(600);
    let newer = || TaskKind::Unknown("newer".to_owned());
    for (title, kind) in [(&*long, TaskKind::Todo), ("Essay", newer())] {
        put(title, kind);
        let opened = task_form(&run, &made.id).expect("form");
        put("Short", TaskKind::Todo);
        let current = task_form(&run, &made.id).expect("form");
        let mut form = opened.clone();
        form.notes = Some(format!("A page, {}", opened.kind));
        let (told, before) = (run.told(), run.encoded());
        let answer = update_task(&run, &made.id, &opened, &form).expect("no failure");
        let both = ChangedMeanwhile {
            yours: AnyForm::Task(form.clone()),
            current: AnyForm::Task(current.clone()),
        };
        assert_eq!(answer, EditAnswer::Changed(Box::new(both)));
        assert_eq!((run.told(), run.encoded()), (told, before));
        // The way out, and what the student does wrong stays a refusal.
        let mut merged = current.clone();
        merged.notes.clone_from(&form.notes);
        run.saved(|state| update_task(state, &made.id, &current, &merged));
        form.notes = Some("x".repeat(LONG));
        let problems = run.problems(|state| update_task(state, &made.id, &opened, &form));
        assert!(problems.contains(&("notes".to_owned(), FieldProblem::TooLong)));
        // With the outdated value replaced by the student, there is nothing in the way.
        form = opened.clone();
        (form.title, form.kind) = ("Poem".to_owned(), "homework".to_owned());
        run.saved(|state| update_task(state, &made.id, &opened, &form));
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
    run.change(Step::Edit("test", &only_lesson)).expect("saved");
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
    run.change(Step::Edit("test", &unordered)).expect("saved");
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
    let error = run.change(Step::Edit("test", &half)).unwrap_err();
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
    let (name, (accepted, _), expected) = match dice.roll(20) {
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
    for seed in 0..12 {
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
    // 20 commands, undo and redo, and the empty name of a step without a record to pick.
    done.remove("");
    assert_eq!(done.len(), 22, "{done:?}");
}
