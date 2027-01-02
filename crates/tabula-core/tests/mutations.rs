// SPDX-License-Identifier: MIT OR Apache-2.0
//! Edits of the planner: what they write, what they refuse, what a merge makes of them, and undo.
//! `tools/core-compare` compares random sequences of them with the mobile core.

mod common;

use common::{SCENARIOS, calendar, calendar_of, database, json, strings};
use proptest::prelude::*;
use tabula_core::calendar::Calendar;
use tabula_core::mutations::absences::*;
use tabula_core::mutations::bells::*;
use tabula_core::mutations::day_changes::*;
use tabula_core::mutations::exams::*;
use tabula_core::mutations::lessons::*;
use tabula_core::mutations::study::*;
use tabula_core::mutations::subjects::*;
use tabula_core::mutations::tasks::*;
use tabula_core::mutations::terms::*;
use tabula_core::mutations::timetables::*;
use tabula_core::mutations::validation::IssueCode;
use tabula_core::mutations::{
    Applied, EditError, Editing, Problem, SkipReason, Skipped, Undo, undo,
};
use tabula_core::sync::{HybridLogicalClock, merge_databases};
use tabula_core::*;

/// A device with its own clock. Every edit happens a second after the one before.
struct Device {
    database: Database,
    clock: HybridLogicalClock,
    calendar: Calendar,
    now: i64,
}

type Done = Result<(), EditError>;

impl Device {
    fn new(database: &Database, node: u64) -> Self {
        let calendar = calendar("Europe/Bratislava", Weekday::Monday);
        Device {
            database: database.clone(),
            clock: HybridLogicalClock::new(node, database.latest_timestamp()),
            now: calendar.instant(date("2026-10-13"), time("10:20")),
            calendar,
        }
    }

    fn secondary() -> Self {
        Device::new(&database("mobile-golden/secondary.database.json"), 1)
    }

    fn try_edit(
        &mut self,
        change: impl FnOnce(&mut Editing) -> Done,
    ) -> Result<Applied, EditError> {
        self.now += 1000;
        let mut edit = Editing::new(&self.database, &self.clock, &self.calendar, self.now);
        if let Err(error) = change(&mut edit) {
            // A failed function leaves the session as it was, so nothing half done can be stored.
            let rest = edit.finish().unwrap();
            assert!(rest.changes.is_empty());
            assert_eq!(rest.clock, self.clock);
            return Err(error);
        }
        let applied = edit.finish()?;
        self.database = applied.database.clone();
        self.clock = applied.clock.clone();
        Ok(applied)
    }

    #[track_caller]
    fn edit(&mut self, change: impl FnOnce(&mut Editing) -> Done) -> Applied {
        self.try_edit(change).unwrap()
    }

    /// The edit fails and changes nothing, the clock included.
    #[track_caller]
    fn refused(&mut self, change: impl FnOnce(&mut Editing) -> Done) -> EditError {
        let before = (self.database.encode(), self.clock.clone());
        let error = self.try_edit(change).unwrap_err();
        assert_eq!((self.database.encode(), self.clock.clone()), before);
        error
    }

    #[track_caller]
    fn undo(&mut self, applied: &Applied) -> Applied {
        self.undo_with_skipped(applied).0
    }

    #[track_caller]
    fn undo_with_skipped(&mut self, applied: &Applied) -> (Applied, Vec<Skipped>) {
        let mut skipped = Vec::new();
        let undone = self.edit(|edit| {
            skipped = undo(edit, &applied.undo)?;
            Ok(())
        });
        (undone, skipped)
    }

    fn task(&self, id: Id<TaskItem>) -> &TaskItem {
        get(&self.database.tasks, id)
    }

    /// The first lesson with periods and the timetable and subject around it.
    fn lesson(&self) -> &Lesson {
        self.database
            .lessons
            .iter()
            .find(|lesson| !lesson.is_deleted())
            .unwrap()
    }
}

#[track_caller]
fn get<E: Entity>(records: &[E], id: Id<E>) -> &E {
    records.iter().find(|record| record.id() == id).unwrap()
}

fn date(text: &str) -> LocalDate {
    text.parse().unwrap()
}

fn time(text: &str) -> LocalTime {
    text.parse().unwrap()
}

fn id<T>(number: u32) -> Id<T> {
    Id::new(uuid(number))
}

fn uuid(number: u32) -> Uuid {
    format!("EEEEEEEE-0000-4000-8000-{number:012X}")
        .parse()
        .unwrap()
}

/// IDs for records that an edit makes itself.
fn ids(from: u32) -> impl FnMut() -> Uuid {
    let mut next = from;
    move || {
        next += 1;
        uuid(next)
    }
}

fn plain_task(title: &str, due: DueChoice) -> TaskForm {
    TaskForm {
        title: title.to_owned(),
        due,
        ..TaskForm::new(None, false, date("2026-10-13"))
    }
}

fn weekly() -> Option<RepeatRule> {
    Some(RepeatRule {
        frequency: RepeatFrequency::Weekly,
        interval: 1,
        weekdays: Default::default(),
        until: None,
    })
}

fn range(start: &str, end: &str) -> LocalDateRange {
    LocalDateRange {
        start: date(start),
        end: date(end),
    }
}

// Merging

/// The worked example of the plan: the deadline moves on one device while the other completes the task.
#[test]
fn a_new_deadline_and_a_completion_on_two_devices_both_survive() {
    let mut laptop = Device::secondary();
    let task = id(1);
    let form = plain_task("Essay", DueChoice::Date(date("2026-10-16")));
    laptop.edit(|edit| save_task(edit, task, None, &form));
    let mut phone = Device::new(&laptop.database, 2);

    let later = TaskForm {
        due: DueChoice::Date(date("2026-10-20")),
        ..form.clone()
    };
    laptop.edit(|edit| save_task(edit, task, Some(&form), &later));
    phone.edit(|edit| complete_task(edit, task));

    let merged = merge_databases(&laptop.database, &phone.database).unwrap();
    let merged_there = merge_databases(&phone.database, &laptop.database).unwrap();
    assert_eq!(merged.encode(), merged_there.encode());
    let task = get(&merged.tasks, task);
    assert_eq!(task.due.as_ref().unwrap().date(), Some(date("2026-10-20")));
    assert!(task.completed_at.is_some());
    let clocks: Vec<_> = task.meta.field_clocks.keys().map(String::as_str).collect();
    assert_eq!(clocks, ["completedAt", "due"]);
}

/// The form was opened, then the same task was completed and got a note elsewhere.
#[test]
fn a_form_writes_only_what_the_user_changed() {
    let mut device = Device::secondary();
    let task = id(1);
    let mut first = plain_task("Essay", DueChoice::Date(date("2026-10-16")));
    let subtask = |number, title: &str| SubtaskForm {
        id: id(number),
        title: title.to_owned(),
        is_done: false,
    };
    first.subtasks = vec![subtask(10, "Read"), subtask(11, "Write"), subtask(12, " ")];
    device.edit(|edit| save_task(edit, task, None, &first));
    assert_eq!(device.task(task).subtasks.len(), 2);

    let opened = TaskForm::of(device.task(task));
    device.edit(|edit| complete_task(edit, task));
    let noted = TaskForm {
        notes: Some(" two pages ".to_owned()),
        ..opened.clone()
    };
    device.edit(|edit| save_task(edit, task, Some(&opened), &noted));
    device.edit(|edit| set_subtask_done(edit, task, id(11), true));

    let mut form = opened.clone();
    form.title = "Long essay".to_owned();
    form.subtasks.remove(0);
    form.subtasks.push(subtask(13, "Check"));
    device.edit(|edit| save_task(edit, task, Some(&opened), &form));

    let stored = device.task(task);
    assert_eq!(
        (&stored.title[..], stored.notes.as_deref()),
        ("Long essay", Some("two pages"))
    );
    assert!(stored.completed_at.is_some());
    let parts: Vec<_> = stored
        .subtasks
        .iter()
        .map(|item| {
            (
                &item.title[..],
                item.is_deleted(),
                item.completed_at.is_some(),
                item.sort_index,
            )
        })
        .collect();
    assert_eq!(
        parts,
        [
            ("Read", true, false, 0),
            ("Write", false, true, 0),
            ("Check", false, false, 1)
        ]
    );

    // Saving without a change writes nothing and does not move the clock.
    let form = TaskForm::of(device.task(task));
    let clock = device.clock.clone();
    assert!(
        device
            .edit(|edit| save_task(edit, task, Some(&form), &form))
            .changes
            .is_empty()
    );
    assert_eq!(device.clock, clock);
}

/// The same with the due date and subtasks: what came in while the form was open stays.
#[test]
fn a_stale_form_does_not_undo_other_edits() {
    let mut device = Device::secondary();
    let subtask = |number, title: &str| SubtaskForm {
        id: id(number),
        title: title.to_owned(),
        is_done: false,
    };
    let form = TaskForm {
        subtasks: vec![subtask(10, "Read")],
        ..plain_task("Essay", DueChoice::Date(date("2026-10-16")))
    };
    device.edit(|edit| save_task(edit, id(1), None, &form));
    let mut other = TaskForm {
        due: DueChoice::None,
        ..form.clone()
    };
    other.subtasks[0].title = "Read twice".to_owned();
    other.subtasks.push(subtask(11, "Write"));
    device.edit(|edit| save_task(edit, id(1), Some(&form), &other));

    let mut stale = TaskForm {
        title: "Poem".to_owned(),
        ..form.clone()
    };
    stale.subtasks[0].is_done = true;
    device.edit(|edit| save_task(edit, id(1), Some(&form), &stale));
    let task = device.task(id(1));
    assert_eq!((&task.title[..], &task.due), ("Poem", &None));
    let parts: Vec<_> = task
        .subtasks
        .iter()
        .map(|item| {
            (
                &item.title[..],
                item.is_deleted(),
                item.completed_at.is_some(),
            )
        })
        .collect();
    assert_eq!(
        parts,
        [("Read twice", false, true), ("Write", false, false)]
    );

    let settings = AbsenceSettingsForm::of(&device.database.settings);
    let overall = AbsenceSettingsForm {
        mode: AbsenceMode::Overall,
        ..settings.clone()
    };
    let course = AbsenceSettingsForm {
        mode: AbsenceMode::PerCourse,
        ..settings.clone()
    };
    device.edit(|edit| save_absence_settings(edit, &course, &overall));
    let stale = AbsenceSettingsForm {
        default_allowance: Some(7),
        ..course.clone()
    };
    device.edit(|edit| save_absence_settings(edit, &course, &stale));
    let stored = AbsenceSettingsForm::of(&device.database.settings);
    assert_eq!(
        (stored.mode, stored.default_allowance),
        (AbsenceMode::Overall, Some(7))
    );
}

/// After a merge a link can lie on another date than the due date. Readers ignore it, and so does the form.
#[test]
fn a_link_to_another_date_is_not_shown_and_not_followed() {
    let mut device = Device::secondary();
    let link = LessonLink {
        lesson_id: device.lesson().id,
        date: date("2026-10-20"),
    };
    let form = TaskForm {
        subject_id: Some(device.lesson().subject_id),
        due: DueChoice::Lesson(link.clone()),
        ..plain_task("Essay", DueChoice::None)
    };
    let alone = TaskForm {
        subject_id: None,
        ..form.clone()
    };
    let error = device.refused(|edit| save_task(edit, id(1), None, &alone));
    assert_eq!(
        error,
        EditError::Invalid(vec![Problem::NextLessonNeedsSubject])
    );
    device.edit(|edit| save_task(edit, id(1), None, &form));
    let moved = TaskDue::Date {
        date: date("2026-10-27"),
    };
    get_mut(&mut device.database.tasks, id(1)).due = Some(moved.clone());
    let opened = TaskForm::of(device.task(id(1)));
    assert_eq!(opened.due, DueChoice::Date(date("2026-10-27")));
    let often = weekly().map(|rule| RepeatRule {
        interval: 500,
        ..rule
    });
    let renamed = TaskForm {
        title: "Poem".to_owned(),
        repeat: often,
        ..opened.clone()
    };
    device.edit(|edit| save_task(edit, id(1), Some(&opened), &renamed));
    let task = device.task(id(1));
    assert_eq!(
        (&task.due, &task.linked_lesson),
        (&Some(moved), &Some(link))
    );
    assert_eq!(task.repeat_rule.as_ref().unwrap().interval, 99);
}

#[test]
fn an_edit_does_not_bring_a_deleted_record_back() {
    let mut device = Device::secondary();
    let form = plain_task("Essay", DueChoice::None);
    device.edit(|edit| save_task(edit, id(1), None, &form));
    let applied = device.edit(|edit| delete_task(edit, id(1)));
    assert_eq!(applied.changes.len(), 1);
    assert!(applied.changes[0].is_deleted());

    let deleted = EditError::Deleted {
        entity: EntityType::Task,
        id: uuid(1),
    };
    let new = TaskForm {
        title: "New".to_owned(),
        ..form.clone()
    };
    assert_eq!(
        device.refused(|edit| save_task(edit, id(1), Some(&form), &new)),
        deleted
    );
    assert_eq!(device.refused(|edit| complete_task(edit, id(1))), deleted);
    let missing = EditError::NotFound {
        entity: EntityType::Task,
        id: uuid(2),
    };
    assert_eq!(
        device.refused(|edit| save_task(edit, id(2), Some(&form), &new)),
        missing
    );

    device.edit(|edit| edit.restore::<TaskItem>(id(1)));
    assert!(!device.task(id(1)).is_deleted());
}

#[test]
fn unknown_keys_and_kinds_of_a_newer_app_stay() {
    let mut device = Device::secondary();
    let form = plain_task("Essay", DueChoice::None);
    device.edit(|edit| save_task(edit, id(1), None, &form));
    let position = device
        .database
        .tasks
        .iter()
        .position(|task| task.id == id(1))
        .unwrap();
    let Json::Object(mut record) = device.database.tasks[position].to_json() else {
        panic!()
    };
    record.insert("sticker".to_owned(), Json::from("owl"));
    record.insert(
        "due".to_owned(),
        Json::parse(br#"{"kind":"season","name":"winter"}"#).unwrap(),
    );
    let record = Json::Object(record);
    device.database.tasks[position] = TaskItem::from_json(&record).unwrap();

    let opened = TaskForm::of(device.task(id(1)));
    assert_eq!(opened.due, DueChoice::Unknown);
    let renamed = TaskForm {
        title: "Renamed".to_owned(),
        ..opened.clone()
    };
    let renaming = device.edit(|edit| save_task(edit, id(1), Some(&opened), &renamed));
    device.edit(|edit| complete_task(edit, id(1)));
    device.undo(&renaming);
    let after = device.task(id(1)).to_json();
    assert_eq!(after.get("sticker"), record.get("sticker"));
    assert_eq!(after.get("due"), record.get("due"));
    assert_eq!(after.get("title"), Some(&Json::from("Essay")));
}

// Undo

#[test]
fn undo_of_a_completion_opens_the_task_and_keeps_the_next_one() {
    let mut device = Device::secondary();
    let form = TaskForm {
        repeat: weekly(),
        ..plain_task("Vocabulary", DueChoice::Date(date("2026-10-14")))
    };
    device.edit(|edit| save_task(edit, id(1), None, &form));
    let next = next_task_id(id(1));

    let done = device.edit(|edit| complete_task(edit, id(1)));
    assert_eq!(done.changes.len(), 2);
    assert!(!device.task(next).is_deleted());
    // Twice is once.
    assert!(
        device
            .edit(|edit| complete_task(edit, id(1)))
            .changes
            .is_empty()
    );

    let undone = device.undo(&done);
    assert_eq!(undone.changes.len(), 1);
    assert_eq!(device.task(id(1)).completed_at, None);
    assert!(
        !device.task(next).is_deleted(),
        "a tombstone would end the series"
    );
    // The undo of the undo completes it again, and finds the next task there already.
    device.undo(&undone);
    assert!(device.task(id(1)).completed_at.is_some());

    device.edit(|edit| delete_task(edit, next));
    device.edit(|edit| reopen_task(edit, id(1)));
    device.edit(|edit| complete_task(edit, id(1)));
    assert!(
        device.task(next).is_deleted(),
        "what the user deleted does not come back"
    );
}

#[test]
fn undo_leaves_what_changed_since() {
    let mut device = Device::secondary();
    let form = plain_task("Essay", DueChoice::Date(date("2026-10-16")));
    device.edit(|edit| save_task(edit, id(1), None, &form));
    let changed = TaskForm {
        title: "Poem".to_owned(),
        priority: TaskPriority::High,
        ..form.clone()
    };
    let first = device.edit(|edit| save_task(edit, id(1), Some(&form), &changed));
    let again = TaskForm {
        title: "Song".to_owned(),
        ..changed.clone()
    };
    device.edit(|edit| save_task(edit, id(1), Some(&changed), &again));
    device.undo(&first);
    let task = device.task(id(1));
    assert_eq!(
        (&task.title[..], task.priority),
        ("Song", TaskPriority::Normal)
    );
}

#[test]
fn undo_of_deletions_and_day_changes() {
    let mut device = Device::secondary();
    let lesson = device.lesson().clone();
    let resolved = |device: &Device| {
        let resolver =
            schedule::Resolver::new(&device.database, lesson.timetable_id, &device.calendar)
                .unwrap();
        let days = (0..14).map(|day| resolver.day(date("2026-11-02").add_days(day)));
        days.flat_map(|day| day.lessons)
            .filter(|item| item.is_cancelled())
            .count()
    };
    let DayKey::Weekday { weekday } = lesson.occurrence.day else {
        panic!()
    };
    let day = date("2026-11-02").add_days(Weekday::Monday.days_until(weekday));
    let before = resolved(&device);
    let cancel = OverrideChange::CancelLesson {
        lesson_id: lesson.id,
    };
    let change = device.edit(|edit| add_day_change(edit, id(1), lesson.timetable_id, day, &cancel));
    assert_eq!(resolved(&device), before + 1);
    let undone = device.undo(&change);
    assert_eq!(resolved(&device), before);
    assert!(undone.changes[0].is_deleted());
    device.undo(&undone);
    assert_eq!(resolved(&device), before + 1);
    device.edit(|edit| delete_day_change(edit, id(1)));
    assert_eq!(resolved(&device), before);

    // A subject takes much with it; all of it comes back in one step.
    let live = |database: &Database| {
        let records = database.records().filter(|(_, record)| {
            record.get("meta").and_then(|meta| meta.get("isDeleted")) == Some(&Json::Bool(false))
        });
        records.count()
    };
    let homework = TaskForm {
        subject_id: Some(lesson.subject_id),
        ..plain_task("Essay", DueChoice::None)
    };
    device.edit(|edit| save_task(edit, id(50), None, &homework));
    let count = live(&device.database);
    let deleted = device.edit(|edit| delete_subject(edit, lesson.subject_id));
    assert!(live(&device.database) < count - 2);
    assert_eq!(device.task(id(50)).subject_id, None);
    device.undo(&deleted);
    assert_eq!(live(&device.database), count);
}

// Tasks

#[test]
fn homework_from_a_note_is_due_at_the_next_lesson() {
    let mut device = Device::secondary();
    let subject = get(&device.database.subjects, device.lesson().subject_id).clone();
    let place = SourceNote {
        page_id: id(7),
        block_id: "block".to_owned(),
    };
    let form = TaskForm {
        title: "Exercise 4".to_owned(),
        source_note: Some(place.clone()),
        ..TaskForm::new(Some(&subject), true, date("2026-10-13"))
    };
    device.edit(|edit| save_task(edit, id(1), None, &form));
    let task = device.task(id(1));
    let link = task.linked_lesson.as_ref().unwrap();
    assert_eq!(task.due.as_ref().unwrap().date(), Some(link.date));
    assert_eq!(
        (&task.kind, &task.source_note),
        (&TaskKind::Homework, &Some(place))
    );
    assert_eq!(
        get(&device.database.lessons, link.lesson_id).subject_id,
        subject.id
    );
    assert_eq!(TaskForm::of(task).due, DueChoice::Lesson(link.clone()));

    // A fixed date takes the link away.
    let opened = TaskForm::of(task);
    let form = TaskForm {
        due: DueChoice::DateTime(date("2026-10-30"), time("12:00")),
        ..opened.clone()
    };
    device.edit(|edit| save_task(edit, id(1), Some(&opened), &form));
    assert_eq!(device.task(id(1)).linked_lesson, None);
}

#[test]
fn a_task_form_says_what_is_missing() {
    let mut device = Device::secondary();
    let mut problems =
        |form: TaskForm| match device.refused(|edit| save_task(edit, id(1), None, &form)) {
            EditError::Invalid(problems) => problems,
            error => panic!("{error}"),
        };
    let form = |due, repeat| TaskForm {
        title: "\u{200b}\n ".to_owned(),
        repeat,
        ..plain_task("", due)
    };
    use Problem::*;
    assert_eq!(
        problems(form(DueChoice::NextLesson, None)),
        [TitleMissing, NextLessonNeedsSubject]
    );
    let foreign = TaskForm {
        subject_id: Some(id(99)),
        ..form(DueChoice::NextLesson, None)
    };
    assert_eq!(problems(foreign), [TitleMissing, NextLessonNotFound]);
    assert_eq!(
        problems(form(DueChoice::None, weekly())),
        [TitleMissing, RepeatNeedsDue]
    );
    let until = weekly().map(|rule| RepeatRule {
        until: Some(date("2026-10-15")),
        ..rule
    });
    let due = DueChoice::Date(date("2026-10-16"));
    assert_eq!(problems(form(due, until)), [TitleMissing, UntilBeforeDue]);
}

#[test]
fn errors_can_be_shown_by_an_interface() {
    let text = |error: EditError| error.to_json().to_canonical();
    assert_eq!(
        text(EditError::Invalid(vec![Problem::TitleMissing])),
        r#"{"code":"invalid","problems":["titleMissing"]}"#
    );
    assert_eq!(
        text(EditError::InvalidItems(vec![(
            uuid(1),
            Problem::RangeEmpty
        )])),
        r#"{"code":"invalidItems","items":[{"id":"EEEEEEEE-0000-4000-8000-000000000001","problem":"rangeEmpty"}]}"#
    );
    assert_eq!(
        text(EditError::LastTimetable),
        r#"{"code":"lastTimetable"}"#
    );

    let mut device = Device::secondary();
    let lesson = device.lesson().clone();
    let gone = OverrideChange::CancelLesson { lesson_id: id(99) };
    let day = date("2026-10-14");
    let error = device.refused(|edit| add_day_change(edit, id(1), lesson.timetable_id, day, &gone));
    assert_eq!(
        text(error),
        concat!(
            r#"{"code":"rejected","issues":[{"code":"danglingReference","entityID":"EEEEEEEE-0000-4000-8000-000000000001","#,
            r#""entityType":"scheduleOverride","field":"change","relatedID":"EEEEEEEE-0000-4000-8000-000000000063","severity":"error"}]}"#
        )
    );
}

// Exams, grades, revision, absences

#[test]
fn an_exam_takes_its_revision_sessions_along() {
    let mut device = Device::secondary();
    let subject = get(&device.database.subjects, device.lesson().subject_id).clone();
    let form = ExamForm {
        title: "Algebra".to_owned(),
        date: date("2026-10-30"),
        topics: vec!["Fractions".to_owned(), " ".to_owned(), "Powers ".to_owned()],
        end: Some(time("09:00")),
        ..ExamForm::new(Some(&subject), date("2026-10-13"))
    };
    device.edit(|edit| save_exam(edit, id(1), None, &form));
    let exam = get(&device.database.exams, id(1));
    assert_eq!(
        (exam.end, &exam.topics[..]),
        (None, &["Fractions".to_owned(), "Powers".to_owned()][..])
    );

    let planner = StudyPlanner::new(&device.database, &device.calendar, id(1), device.now).unwrap();
    assert_eq!(planner.options().sessions, 2);
    let options = StudyOptions {
        sessions: 4,
        ..planner.options().clone()
    };
    let plan = planner.plan(&options);
    assert_eq!((plan.sessions.len(), plan.unplaced), (4, 0));
    device.edit(|edit| set_study_plan(edit, id(1), &plan.sessions));
    let sessions = sessions_of(&device.database, id(1));
    let titles: Vec<_> = sessions.iter().map(|task| &task.title[..]).collect();
    assert_eq!(titles, ["Fractions", "Powers", "Fractions", "Powers"]);
    // The same plan again changes nothing.
    assert!(
        device
            .edit(|edit| set_study_plan(edit, id(1), &plan.sessions))
            .changes
            .is_empty()
    );

    // What the student wrote stays when the plan changes; a finished session stays too.
    let (kept, finished) = (sessions[0].id, sessions[1].id);
    let opened = TaskForm::of(&sessions[0]);
    let own = TaskForm {
        title: "With Eva".to_owned(),
        ..opened.clone()
    };
    device.edit(|edit| save_task(edit, kept, Some(&opened), &own));
    device.edit(|edit| complete_task(edit, finished));
    let longer = StudySession {
        end: time("16:00"),
        ..plan.sessions[0].clone()
    };
    device.edit(|edit| set_study_plan(edit, id(1), std::slice::from_ref(&longer)));
    let left = sessions_of(&device.database, id(1));
    assert_eq!(
        left.iter().map(|task| task.id).collect::<Vec<_>>(),
        [kept, finished]
    );
    let minutes = longer.end.minute_of_day() - longer.start.minute_of_day();
    let minutes = i64::from(minutes);
    assert_eq!(
        (&left[0].title[..], left[0].duration_minutes),
        ("With Eva", Some(minutes))
    );
    assert_eq!(
        left[0].reminder_override,
        Some(session_reminder(minutes, true))
    );

    // An earlier date deletes open sessions from then on.
    let opened = ExamForm::of(get(&device.database.exams, id(1)));
    let earlier = ExamForm {
        date: longer.date,
        ..opened.clone()
    };
    device.edit(|edit| save_exam(edit, id(1), Some(&opened), &earlier));
    assert_eq!(sessions_of(&device.database, id(1)).len(), 1);

    device.edit(|edit| delete_exam(edit, id(1)));
    let finished = device.task(finished);
    assert!(!finished.is_deleted() && finished.exam_id.is_none());
}

/// The plans that the mobile core made for the golden databases, with the ID of every session.
#[test]
fn revision_plans_are_those_of_the_mobile_core() {
    let mut lines = 0;
    for name in SCENARIOS {
        let database = database(&format!("mobile-golden/{name}.database.json"));
        let results = json(&format!("mobile-golden/{name}.results.json"));
        let scenario = strings(results.get("scenario").unwrap());
        let columns: Vec<&str> = scenario[0].split('|').collect();
        let (zone, now) = scenario_of(&columns);
        let calendar = calendar_of(&database, zone, Weekday::Monday);
        let mut exam = None;
        let mut expected: Vec<String> = Vec::new();
        for line in strings(results.get("studyPlans").unwrap()) {
            let columns: Vec<&str> = line.split('|').collect();
            match columns[0] {
                "E" => exam = Some(columns[1].parse().unwrap()),
                "O" => {
                    assert_eq!(expected, Vec::<String>::new(), "{name}");
                    let options = StudyOptions {
                        sessions: columns[1].parse().unwrap(),
                        minutes: columns[2].parse().unwrap(),
                        in_free_periods: true,
                        after_school: columns[3] == "1",
                        on_days_off: columns[4] == "1",
                        latest_end: time(columns[5]),
                    };
                    let exam = exam.unwrap();
                    let planner = StudyPlanner::new(&database, &calendar, exam, now).unwrap();
                    let plan = planner.plan(&options);
                    let numbers = [
                        plan.capacity,
                        plan.unplaced,
                        planner.default_sessions(plan.capacity),
                    ];
                    assert_eq!(
                        numbers.map(|number| number.to_string()),
                        columns[6..9],
                        "{name} {line}"
                    );
                    let session = |session: &StudySession| {
                        let id = study_session_id(exam, session.date, session.start, 0);
                        let topic = session.topic.as_deref().unwrap_or_default();
                        format!(
                            "S|{}|{}|{}|{topic}|{id}",
                            session.date, session.start, session.end
                        )
                    };
                    expected = plan.sessions.iter().map(session).rev().collect();
                }
                "S" => assert_eq!(Some(line.clone()), expected.pop(), "{name}"),
                _ => continue,
            }
            lines += 1;
        }
        assert_eq!(expected, Vec::<String>::new(), "{name}");
    }
    println!("{lines} lines");
    assert!(lines > 1000);
}

/// Zone and instant of a golden scenario.
fn scenario_of<'a>(columns: &[&'a str]) -> (&'a str, i64) {
    (columns[1], columns[2].parse().unwrap())
}

#[test]
fn a_finished_exam_needs_no_more_revision() {
    let mut device = Device::secondary();
    let form = ExamForm {
        title: "Quiz".to_owned(),
        date: date("2026-10-13"),
        ..ExamForm::new(None, date("2026-10-13"))
    };
    device.edit(|edit| save_exam(edit, id(1), None, &form));
    let session = StudySession {
        date: date("2026-10-12"),
        start: time("15:00"),
        end: time("15:45"),
        topic: None,
    };
    device.edit(|edit| set_study_plan(edit, id(1), &[session]));
    let done = device.edit(|edit| complete_exam(edit, id(1)));
    assert!(sessions_of(&device.database, id(1)).is_empty());
    device.undo(&done);
    assert_eq!(sessions_of(&device.database, id(1)).len(), 1);
    assert_eq!(get(&device.database.exams, id(1)).completed_at, None);
}

#[test]
fn an_edit_of_one_exam_leaves_other_sessions() {
    let mut device = Device::secondary();
    let day = date("2026-10-13");
    let session = |date, start, end| StudySession {
        date,
        start: time(start),
        end: time(end),
        topic: None,
    };
    let form = |title: &str| ExamForm {
        title: title.to_owned(),
        date: day,
        ..ExamForm::new(None, day)
    };
    for number in [1, 2] {
        let sessions = [
            session(day.add_days(-1), "15:00", "15:45"),
            session(day.add_days(-1), "17:00", "17:45"),
        ];
        device.edit(|edit| save_exam(edit, id(number), None, &form("Quiz")));
        device.edit(|edit| set_study_plan(edit, id(number), &sessions));
    }
    // A later date deletes nothing. A session with its own title keeps it.
    let own = sessions_of(&device.database, id(1))[0].clone();
    let opened = TaskForm::of(&own);
    let titled = TaskForm {
        title: "Poems".to_owned(),
        ..opened.clone()
    };
    device.edit(|edit| save_task(edit, own.id, Some(&opened), &titled));
    let late = TaskForm {
        due: DueChoice::DateTime(day.add_days(2), time("16:00")),
        ..titled.clone()
    };
    device.edit(|edit| save_task(edit, own.id, Some(&titled), &late));
    let later = ExamForm {
        date: day.add_days(1),
        ..form("Test")
    };
    device.edit(|edit| save_exam(edit, id(1), Some(&form("Quiz")), &later));
    let titles: Vec<_> = sessions_of(&device.database, id(1))
        .into_iter()
        .map(|task| task.title)
        .collect();
    assert_eq!(titles, ["Test", "Poems"]);

    // A finished session holds its ID, so a new one at the same time gets the next.
    let first = sessions_of(&device.database, id(2))[0].id;
    device.edit(|edit| complete_task(edit, first));
    let again = [session(day.add_days(-1), "15:00", "16:00")];
    device.edit(|edit| set_study_plan(edit, id(2), &again));
    let left: Vec<_> = sessions_of(&device.database, id(2))
        .iter()
        .map(|task| task.id)
        .collect();
    let second = study_session_id(id(2), day.add_days(-1), time("15:00"), 1);
    assert_eq!(left, [first, second]);

    // Completing an exam deletes its own sessions only, although the clean-up would take both.
    get_mut(&mut device.database.exams, id(1)).date = day;
    get_mut(&mut device.database.exams, id(1)).completed_at = Millis::new(1);
    device.edit(|edit| complete_exam(edit, id(2)));
    assert_eq!(sessions_of(&device.database, id(1)).len(), 2);
    assert_eq!(sessions_of(&device.database, id(2)).len(), 1);
}

/// The clean-up of a new day must not fail because of an archived timetable.
#[test]
fn sessions_of_finished_exams_go_the_next_day_but_not_from_the_archive() {
    let mut device = Device::secondary();
    let old = device.lesson().timetable_id;
    for (number, timetable_id) in [(1, None), (2, Some(old))] {
        let form = ExamForm {
            title: "Quiz".to_owned(),
            timetable_id,
            date: date("2026-10-14"),
            ..ExamForm::new(None, date("2026-10-13"))
        };
        device.edit(|edit| save_exam(edit, id(number), None, &form));
        let (start, end) = (time("15:00"), time("15:45"));
        let session = StudySession {
            date: date("2026-10-13"),
            start,
            end,
            topic: None,
        };
        device.edit(|edit| set_study_plan(edit, id(number), &[session]));
        device.edit(|edit| complete_exam(edit, id(number)));
    }
    device.edit(|edit| archive_timetable(edit, old));
    assert!(
        device.edit(delete_obsolete_sessions).changes.is_empty(),
        "the exams are tomorrow"
    );
    device.now += 24 * 3_600_000;
    device.edit(delete_obsolete_sessions);
    let left = [1, 2].map(|number| sessions_of(&device.database, id(number)).len());
    assert_eq!(left, [0, 1]);
}

#[test]
fn grades() {
    assert_eq!(parse_hundredths(" 1,25 "), Some(125));
    assert_eq!(parse_hundredths("１.５"), Some(150));
    for wrong in [
        "", ".", "1.", ".5", "1.234", "1 2", "-1", "1.2.3", "1234567", "٣",
    ] {
        assert_eq!(parse_hundredths(wrong), None, "{wrong}");
    }
    let mut device = Device::secondary();
    let subject = device.lesson().subject_id;
    let form = GradeForm {
        value: "2.5".to_owned(),
        ..GradeForm::new(Some(subject), None, date("2026-10-13"))
    };
    device.edit(|edit| save_grade(edit, id(1), None, &form));
    let grade = get(&device.database.grades, id(1));
    assert_eq!(
        (grade.value_hundredths, grade.weight_hundredths),
        (250, 100)
    );
    let opened = GradeForm::of(grade);
    assert_eq!((&opened.value[..], &opened.weight[..]), ("2.5", "1"));
    let wrong = GradeForm {
        value: "1000.01".to_owned(),
        weight: "0".to_owned(),
        ..opened.clone()
    };
    let error = device.refused(|edit| save_grade(edit, id(1), Some(&opened), &wrong));
    assert_eq!(
        error,
        EditError::Invalid(vec![Problem::GradeInvalid, Problem::WeightInvalid])
    );
    let none = GradeForm {
        subject_id: None,
        ..form
    };
    let error = device.refused(|edit| save_grade(edit, id(2), None, &none));
    assert_eq!(error, EditError::Invalid(vec![Problem::SubjectMissing]));
}

#[test]
fn absences() {
    let mut device = Device::secondary();
    let lesson = device.lesson().clone();
    let DayKey::Weekday { weekday } = lesson.occurrence.day else {
        panic!()
    };
    let day = date("2026-10-05").add_days(Weekday::Monday.days_until(weekday));
    let mark = |day| move |edit: &mut Editing| mark_absence(edit, lesson.id, day);
    device.edit(mark(day));
    assert!(device.edit(mark(day)).changes.is_empty());
    let absence = absence_id(lesson.id, day);
    device.edit(|edit| clear_absence(edit, lesson.id, day));
    assert!(get(&device.database.absences, absence).is_deleted());
    device.edit(mark(day));
    let records = device
        .database
        .absences
        .iter()
        .filter(|item| item.lesson_id == lesson.id && item.date == day);
    assert_eq!(records.filter(|item| !item.is_deleted()).count(), 1);

    let refused = |problem| EditError::Invalid(vec![problem]);
    assert_eq!(
        device.refused(mark(day.add_days(28))),
        refused(Problem::NotStarted)
    );
    assert_eq!(
        device.refused(mark(day.add_days(1))),
        refused(Problem::NotScheduled)
    );
    let cancel = OverrideChange::CancelLesson {
        lesson_id: lesson.id,
    };
    let earlier = day.add_days(-7);
    device.edit(|edit| add_day_change(edit, id(1), lesson.timetable_id, earlier, &cancel));
    assert_eq!(
        device.refused(mark(earlier)),
        refused(Problem::LessonCancelled)
    );

    let opened = AbsenceSettingsForm::of(&device.database.settings);
    let form = AbsenceSettingsForm {
        is_enabled: true,
        default_allowance: Some(3),
        ..opened.clone()
    };
    device.edit(|edit| save_absence_settings(edit, &opened, &form));
    assert_eq!(AbsenceSettingsForm::of(&device.database.settings), form);
    device.refused(|edit| set_subject_allowance(edit, lesson.subject_id, None, Some(1000)));
}

// Timetables

#[test]
fn day_changes_are_checked_and_cleaned() {
    let mut device = Device::secondary();
    let lesson = device.lesson().clone();
    let (timetable, day) = (lesson.timetable_id, date("2026-10-14"));
    let blank = LessonPatch {
        room: Some("  ".to_owned()),
        ..LessonPatch::default()
    };
    let modify = |patch| OverrideChange::ModifyLesson {
        lesson_id: lesson.id,
        patch,
    };
    let error = device.refused(|edit| add_day_change(edit, id(1), timetable, day, &modify(blank)));
    assert_eq!(error, EditError::Invalid(vec![Problem::NothingChanged]));
    let backwards = LessonSlot::Time {
        start: time("10:00"),
        end: time("10:00"),
    };
    let moved = LessonPatch {
        slot: Some(backwards),
        ..LessonPatch::default()
    };
    let error = device.refused(|edit| add_day_change(edit, id(1), timetable, day, &modify(moved)));
    assert_eq!(error, EditError::Invalid(vec![Problem::EndNotAfterStart]));
    let substitute = LessonPatch {
        teacher: Some(" Mr. New ".to_owned()),
        ..LessonPatch::default()
    };
    device.edit(|edit| add_day_change(edit, id(1), timetable, day, &modify(substitute)));
    let expected = LessonPatch {
        teacher: Some("Mr. New".to_owned()),
        ..LessonPatch::default()
    };
    assert_eq!(
        get(&device.database.overrides, id(1)).change,
        modify(expected)
    );
}

#[test]
fn an_archived_timetable_can_only_be_read() {
    let mut device = Device::secondary();
    let old = device.lesson().timetable_id;
    let (lesson, subject) = (device.lesson().id, device.lesson().subject_id);
    device.edit(|edit| set_active_timetable(edit, old));
    let homework = TaskForm {
        timetable_id: Some(old),
        subject_id: Some(subject),
        ..plain_task("Essay", DueChoice::None)
    };
    device.edit(|edit| save_task(edit, id(5), None, &homework));
    let new = NewTimetable {
        name: " Next year ".to_owned(),
        emoji: None,
        times: NewTimes::CopyOf(old),
        bell_name: "Regular".to_owned(),
        like: Some(old),
        school_year: Some(range("2027-09-01", "2028-08-31")),
        school: None,
    };
    device.edit(|edit| add_timetable(edit, id(1), &new, ids(100)));
    let archived = device.edit(|edit| archive_timetable(edit, old));
    assert_eq!(device.database.settings.active_timetable_id, Some(id(1)));
    assert!(
        device
            .edit(|edit| archive_timetable(edit, old))
            .changes
            .is_empty()
    );

    let read_only = EditError::Archived(old);
    assert_eq!(
        device.refused(|edit| delete_lesson(edit, lesson)),
        read_only
    );
    assert_eq!(device.refused(|edit| complete_task(edit, id(5))), read_only);
    assert_eq!(
        device.refused(|edit| delete_subject(edit, subject)),
        read_only
    );
    assert_eq!(
        device.refused(|edit| set_active_timetable(edit, old)),
        read_only
    );
    let opened = TimetableForm::of(get(&device.database.timetables, old));
    let renamed = TimetableForm {
        name: "Other".to_owned(),
        ..opened.clone()
    };
    let save =
        |form| move |edit: &mut Editing| save_timetable(edit, old, &opened, &form, "", ids(200));
    assert_eq!(device.refused(save.clone()(renamed)), read_only);
    let labelled = TimetableForm {
        school: Some("Old school".to_owned()),
        ..TimetableForm::of(get(&device.database.timetables, old))
    };
    device.edit(save(labelled));
    device.edit(|edit| reorder_timetables(edit, &[id(1), old]));
    let moved = TaskForm {
        timetable_id: Some(id(1)),
        ..homework.clone()
    };
    assert_eq!(
        device.refused(|edit| save_task(edit, id(5), Some(&homework), &moved)),
        read_only
    );

    // The copy of an archived one is in use. With all of them archived, nothing changes in the settings.
    let copied = device.edit(|edit| duplicate_timetable(edit, old, "Copy", ids(300)).map(|_| ()));
    assert_eq!(get(&device.database.timetables, id(301)).archived_at, None);
    device.undo(&copied);
    device.edit(|edit| archive_timetable(edit, id(1)));
    assert_eq!(device.database.settings.active_timetable_id, Some(id(1)));
    device.edit(|edit| restore_timetable(edit, id(1)));

    device.undo(&archived);
    assert_eq!(device.database.settings.active_timetable_id, Some(old));
    device.edit(|edit| complete_task(edit, id(5)));
    device.edit(|edit| archive_timetable(edit, old));
    device.edit(|edit| restore_timetable(edit, old));
    device.edit(|edit| delete_lesson(edit, lesson));

    // Deleting an archived timetable is possible, and frees its tasks.
    device.edit(|edit| archive_timetable(edit, old));
    device.edit(|edit| delete_timetable(edit, old));
    assert_eq!(
        (
            device.task(id(5)).timetable_id,
            device.task(id(5)).subject_id
        ),
        (None, None)
    );
    assert_eq!(
        device.refused(|edit| delete_timetable(edit, id(1))),
        EditError::LastTimetable
    );
}

/// A merge can leave an archived task with the subject of another timetable. Then that one can still be deleted.
#[test]
fn an_archived_task_does_not_block_a_deletion_elsewhere() {
    let mut device = Device::secondary();
    let old = device.lesson().timetable_id;
    let lesson = device.lesson().id;
    let copied = |edit: &mut Editing| duplicate_timetable(edit, old, "Copy", ids(0)).map(|_| ());
    device.edit(copied);
    let form = TaskForm {
        timetable_id: Some(id(1)),
        subject_id: Some(device.lesson().subject_id),
        due: DueChoice::Lesson(LessonLink {
            lesson_id: lesson,
            date: date("2026-10-20"),
        }),
        ..plain_task("Essay", DueChoice::None)
    };
    let exam = ExamForm {
        title: "Test".to_owned(),
        timetable_id: Some(id(1)),
        subject_id: form.subject_id,
        ..ExamForm::new(None, date("2026-10-13"))
    };
    device.edit(|edit| save_task(edit, id(500), None, &form));
    device.edit(|edit| save_exam(edit, id(501), None, &exam));
    device.edit(|edit| archive_timetable(edit, id(1)));
    device.edit(|edit| delete_lesson(edit, lesson));
    assert_eq!(device.task(id(500)).linked_lesson, None);
    let subject = form.subject_id.unwrap();
    let deleted = device.edit(|edit| delete_subject(edit, subject));
    assert_eq!(get(&device.database.exams, id(501)).subject_id, None);
    device.undo(&deleted);
    device.edit(|edit| delete_timetable(edit, old));
    assert_eq!(device.task(id(500)).subject_id, None);
}

#[test]
fn a_copy_is_complete_and_apart() {
    let mut device = Device::secondary();
    let old = device.lesson().timetable_id;
    let mut copied = None;
    let applied = device.edit(|edit| {
        copied = Some(duplicate_timetable(edit, old, "Copy", ids(0))?);
        Ok(())
    });
    let copied = copied.unwrap();
    let new = copied.timetable;
    let lessons = |timetable| {
        let lessons = device.database.lessons.iter();
        lessons
            .filter(move |lesson| lesson.timetable_id == timetable && !lesson.is_deleted())
            .count()
    };
    assert_eq!(lessons(old), lessons(new));
    assert!(applied.changes.iter().all(|change| {
        // Nothing in the copy names something of the old timetable, and the old one is untouched.
        let text = change.to_json().to_canonical();
        !text.contains(&old.to_string())
            && !copied
                .subjects
                .iter()
                .any(|(old, _)| text.contains(&old.to_string()))
    }));

    let (earlier, later) = copied.subjects[0];
    device.edit(|edit| set_continued_subject(edit, later, Some(earlier)));
    let error = device.refused(|edit| set_continued_subject(edit, earlier, Some(later)));
    assert_eq!(error, EditError::Invalid(vec![Problem::ContinuesItself]));
    device.refused(|edit| set_continued_subject(edit, later, Some(later)));
    device.edit(|edit| delete_timetable(edit, new));
}

#[test]
fn what_is_in_use_stays() {
    let mut device = Device::secondary();
    let mut lessons = device.database.lessons.iter();
    let lesson = lessons
        .find(|item| matches!(item.slot, LessonSlot::Period { .. }))
        .unwrap()
        .clone();
    let LessonSlot::Period { period_id, .. } = lesson.slot else {
        panic!()
    };
    let timetable = get(&device.database.timetables, lesson.timetable_id).clone();
    let bells = BellsForm::of(&device.database, &timetable).unwrap();
    let mut form = bells.clone();
    form.usual.periods.retain(|period| period.id != period_id);
    let error = device.refused(|edit| save_bells(edit, timetable.id, Some(&bells), &form));
    assert!(
        matches!(error, EditError::InUse { entity: EntityType::BellSchedule, id, count } if id == period_id.uuid() && count > 0)
    );

    form.usual.periods.clear();
    form.usual.name = " ".to_owned();
    let error = device.refused(|edit| save_bells(edit, timetable.id, Some(&bells), &form));
    let usual = bells.usual.id.uuid();
    let problems = vec![
        (usual, Problem::NameMissing),
        (usual, Problem::LessonPeriodMissing),
    ];
    assert_eq!(error, EditError::InvalidItems(problems));

    // A schedule for shortened days that a day change uses.
    let mut with = bells.clone();
    with.others.push(BellForm {
        id: id(5),
        name: "Short".to_owned(),
        weekdays: Default::default(),
        ..bells.usual.clone()
    });
    device.edit(|edit| save_bells(edit, timetable.id, Some(&bells), &with));
    let short = OverrideChange::UseBellSchedule {
        bell_schedule_id: id(5),
    };
    let day = date("2026-10-14");
    let shortened = device.edit(|edit| add_day_change(edit, id(6), timetable.id, day, &short));
    let error = device.refused(|edit| save_bells(edit, timetable.id, Some(&with), &bells));
    assert_eq!(
        error,
        EditError::InUse {
            entity: EntityType::BellSchedule,
            id: uuid(5),
            count: 1
        }
    );
    device.undo(&shortened);
    device.edit(|edit| save_bells(edit, timetable.id, Some(&with), &bells));

    // Overlapping periods are only a warning.
    let mut form = bells.clone();
    let first = form.usual.periods[0].clone();
    form.usual.periods.push(Period { id: id(1), ..first });
    let applied = device.edit(|edit| save_bells(edit, timetable.id, Some(&bells), &form));
    assert_eq!(applied.warnings.len(), 1);
    assert_eq!(
        applied.changes.len(),
        1,
        "the timetable itself does not change"
    );

    let opened = TermsForm::of(&device.database, timetable.id);
    let mut terms = opened.clone();
    let term = TermForm {
        id: id(2),
        name: "Winter".to_owned(),
        range: range("2026-09-01", "2027-01-31"),
    };
    terms.terms.push(term);
    device.edit(|edit| save_terms(edit, timetable.id, &opened, &terms));
    let opened = LessonForm::of(&lesson);
    let limited = LessonValidity::Terms {
        term_ids: [id(2)].into(),
    };
    let form = LessonForm {
        validity: limited,
        ..opened.clone()
    };
    device.edit(|edit| save_lesson(edit, lesson.id, timetable.id, Some(&opened), &form));
    let with = TermsForm::of(&device.database, timetable.id);
    let mut without = with.clone();
    without.terms.retain(|term| term.id != id(2));
    let error = device.refused(|edit| save_terms(edit, timetable.id, &with, &without));
    assert_eq!(
        error,
        EditError::InUse {
            entity: EntityType::Term,
            id: uuid(2),
            count: 1
        }
    );
}

#[test]
fn the_rotation_must_fit_the_lessons() {
    let mut device = Device::secondary();
    let lesson = device.lesson().clone();
    let timetable = lesson.timetable_id;
    let mut save = |rotation: Rotation| {
        let opened = TimetableForm::of(get(&device.database.timetables, timetable));
        let form = TimetableForm {
            rotation,
            ..opened.clone()
        };
        device
            .try_edit(|edit| save_timetable(edit, timetable, &opened, &form, "", ids(0)))
            .map(|applied| {
                get(&applied.database.timetables, timetable)
                    .rotation
                    .clone()
            })
    };
    let weeks = |length, labels| Rotation::WeekCycle {
        cycle: WeekCycle {
            length,
            anchor: WeekCycleAnchor::ReferenceWeek {
                date: date("2026-09-07"),
                cycle_week: 9,
            },
            labels,
        },
    };
    let days = Rotation::DayCycle {
        cycle: DayCycle {
            length: 2,
            anchor_date: date("2026-09-07"),
            anchor_index: 1,
            school_days: Default::default(),
            skips_breaks: true,
            labels: None,
        },
    };
    let invalid = |problems| Err(EditError::Invalid(problems));
    assert_eq!(
        save(days),
        invalid(vec![
            Problem::RotationHasLessons,
            Problem::SchoolDaysMissing
        ])
    );
    assert_eq!(
        save(weeks(i64::MAX, None)),
        invalid(vec![Problem::CycleTooLong])
    );
    assert_eq!(save(weeks(1, None)), invalid(vec![Problem::CycleTooShort]));
    let cleaned = save(weeks(3, Some(vec![" A ".to_owned()]))).unwrap();
    let Rotation::WeekCycle { cycle } = cleaned else {
        panic!()
    };
    assert_eq!(cycle.labels.unwrap(), ["A", "", ""]);
    assert!(matches!(
        cycle.anchor,
        WeekCycleAnchor::ReferenceWeek { cycle_week: 3, .. }
    ));

    let opened = LessonForm::of(&lesson);
    let form = LessonForm {
        cycle_weeks: [3].into(),
        ..opened.clone()
    };
    device.edit(|edit| save_lesson(edit, lesson.id, timetable, Some(&opened), &form));
    // All weeks are every week.
    let all = LessonForm {
        cycle_weeks: [1, 2, 3].into(),
        ..form.clone()
    };
    device.edit(|edit| save_lesson(edit, lesson.id, timetable, Some(&form), &all));
    assert_eq!(
        get(&device.database.lessons, lesson.id)
            .occurrence
            .cycle_weeks,
        None
    );
    device.edit(|edit| save_lesson(edit, lesson.id, timetable, Some(&all), &form));
    let opened = TimetableForm::of(get(&device.database.timetables, timetable));
    let form = TimetableForm {
        rotation: weeks(2, None),
        ..opened.clone()
    };
    let error = device.refused(|edit| save_timetable(edit, timetable, &opened, &form, "", ids(0)));
    assert_eq!(error, EditError::Invalid(vec![Problem::CycleTooShort]));
}

#[test]
fn free_times_and_back() {
    let mut device = Device::secondary();
    let timetable = device.lesson().timetable_id;
    let mut save = |free_minutes| {
        let opened = TimetableForm::of(get(&device.database.timetables, timetable));
        let form = TimetableForm {
            free_minutes,
            ..opened.clone()
        };
        device.edit(|edit| save_timetable(edit, timetable, &opened, &form, "Regular", ids(0)));
        let timetable = get(&device.database.timetables, timetable);
        (
            timetable.time_structure.clone(),
            BellsForm::of(&device.database, timetable),
        )
    };
    let free = |minutes| TimeStructure::FreeForm {
        default_duration_minutes: minutes,
    };
    assert_eq!(save(Some(9999)), (free(1439), None));
    // The schedule from before is found again.
    let (_, bells) = save(None);
    assert!(!bells.clone().unwrap().usual.periods.is_empty());
    assert_eq!(save(None).1, bells);
    // The form still had free times when another device had changed that already.
    let form = TimetableForm::of(get(&device.database.timetables, timetable));
    let opened = TimetableForm {
        free_minutes: Some(45),
        ..form.clone()
    };
    let applied = device.edit(|edit| save_timetable(edit, timetable, &opened, &form, "", ids(0)));
    assert!(applied.changes.is_empty());
}

#[test]
fn subjects_keep_their_order() {
    let mut device = Device::secondary();
    let timetable = device.lesson().timetable_id;
    let color = "#102030".parse().unwrap();
    let form = SubjectForm {
        name: "Art".to_owned(),
        short_name: None,
        color,
        color_name: Some(TextValue::Key {
            value: "color.blue".to_owned(),
        }),
        symbol: None,
        default_room: None,
        default_building: None,
        default_teacher: None,
        notes: None,
        credits: String::new(),
        credits_earned: false,
    };
    let own = |database: &Database| {
        let subjects = database.subjects.iter();
        let own = subjects.filter(|item| item.timetable_id == timetable && !item.is_deleted());
        let mut own: Vec<_> = own.map(|item| (item.sort_index, item.id)).collect();
        own.sort();
        own.into_iter().map(|(_, id)| id).collect::<Vec<_>>()
    };
    let mut shown = own(&device.database);
    shown.reverse();
    for subject in &mut device.database.subjects {
        subject.sort_index = None;
    }
    device.edit(|edit| save_subject(edit, id(1), timetable, &shown, None, &form));
    shown.push(id(1));
    assert_eq!(own(&device.database), shown);
    let applied = device.edit(|edit| save_subject(edit, id(2), timetable, &[], None, &form));
    assert_eq!(applied.changes.len(), 1);

    // The name of a palette colour goes with the colour.
    let red = SubjectForm {
        color: "#FF0000".parse().unwrap(),
        ..form.clone()
    };
    device.edit(|edit| save_subject(edit, id(1), timetable, &[], Some(&form), &red));
    assert_eq!(get(&device.database.subjects, id(1)).color_name, None);

    // A position at the end of the numbers must not overflow.
    get_mut(&mut device.database.subjects, id(2)).sort_index = Some(i64::MAX);
    device.edit(|edit| save_subject(edit, id(3), timetable, &[], None, &form));
    assert_eq!(own(&device.database).last(), Some(&id(3)));
}

fn get_mut<E: Entity>(records: &mut [E], id: Id<E>) -> &mut E {
    records.iter_mut().find(|record| record.id() == id).unwrap()
}

// After the review

/// Takes over what another device did.
fn meet(device: &mut Device, other: &Device) {
    device.database = merge_databases(&device.database, &other.database).unwrap();
}

/// The phone puts a lesson into a period that the desktop removes. After the merge the lesson has an error.
fn lesson_without_its_period() -> (Device, Id<Lesson>) {
    let mut desktop = Device::secondary();
    let lesson = desktop.lesson().clone();
    let timetable = get(&desktop.database.timetables, lesson.timetable_id).clone();
    let bells = BellsForm::of(&desktop.database, &timetable).unwrap();
    let mut with = bells.clone();
    let (start, end) = (time("20:00"), time("20:45"));
    let last = Period {
        id: id(1),
        label: None,
        start,
        end,
        kind: PeriodKind::Lesson,
    };
    with.usual.periods.push(last);
    desktop.edit(|edit| save_bells(edit, timetable.id, Some(&bells), &with));
    let mut phone = Device::new(&desktop.database, 2);
    let slot = LessonSlot::Period {
        period_id: id(1),
        span: 1,
    };
    let form = LessonForm {
        slot: Some(slot),
        ..LessonForm::of(&lesson)
    };
    phone.edit(|edit| save_lesson(edit, id(2), timetable.id, None, &form));
    desktop.edit(|edit| save_bells(edit, timetable.id, Some(&with), &bells));
    meet(&mut desktop, &phone);
    (desktop, id(2))
}

#[test]
fn a_deleted_record_with_an_old_error_comes_back() {
    let (mut device, lesson) = lesson_without_its_period();
    // An old error is no reason to refuse other edits.
    let task = plain_task("Essay", DueChoice::None);
    let created = device.edit(|edit| save_task(edit, id(3), None, &task));
    assert_eq!(created.warnings, [], "it is not new");

    let before = get(&device.database.lessons, lesson).clone();
    let has_error = |applied: &Applied| {
        let missing = mutations::validation::IssueCode::DanglingReference;
        applied
            .warnings
            .iter()
            .any(|issue| issue.id == lesson.uuid() && issue.code == missing)
    };
    let deleted = device.edit(|edit| delete_lesson(edit, lesson));
    assert!(has_error(&device.undo(&deleted)));
    let after = get(&device.database.lessons, lesson);
    assert_eq!((&after.slot, after.is_deleted()), (&before.slot, false));

    device.edit(|edit| edit.delete(lesson));
    assert!(has_error(&device.edit(|edit| edit.restore(lesson))));
    let deleted = device.edit(|edit| delete_subject(edit, before.subject_id));
    device.undo(&deleted);
    assert!(!get(&device.database.lessons, lesson).is_deleted());

    // So does the error that an edit repaired.
    let opened = LessonForm::of(&before);
    let slot = LessonSlot::Time {
        start: time("18:00"),
        end: time("18:45"),
    };
    let form = LessonForm {
        slot: Some(slot),
        ..opened.clone()
    };
    let repaired =
        device.edit(|edit| save_lesson(edit, lesson, before.timetable_id, Some(&opened), &form));
    assert!(has_error(&device.undo(&repaired)));

    // A new error is still refused, also on a record that comes back.
    device.edit(|edit| edit.delete(lesson));
    let mut wrong = before;
    wrong.slot = LessonSlot::Time {
        start: time("10:00"),
        end: time("09:00"),
    };
    let error = device.refused(|edit| edit.put(&wrong));
    assert!(matches!(error, EditError::Rejected(issues) if issues.len() == 1));
}

#[test]
fn an_archived_timetable_does_not_block_an_exam_of_another_one() {
    let mut base = Device::secondary();
    let (old, day) = (base.lesson().timetable_id, date("2026-10-20"));
    base.edit(|edit| duplicate_timetable(edit, old, "Copy", ids(100)).map(|_| ()));
    let new = id(101);
    let form = ExamForm {
        timetable_id: Some(old),
        title: "Quiz".to_owned(),
        date: day,
        ..ExamForm::new(None, date("2026-10-13"))
    };
    let session = |date, start: &str, end: &str| StudySession {
        date,
        start: time(start),
        end: time(end),
        topic: None,
    };
    let first = session(day.add_days(-3), "15:00", "15:45");
    let sessions = [first.clone(), session(day.add_days(-2), "15:00", "15:45")];
    base.edit(|edit| save_exam(edit, id(1), None, &form));
    base.edit(|edit| set_study_plan(edit, id(1), &sessions));
    let [open, finished] = [0, 1].map(|index| sessions_of(&base.database, id(1))[index].id);
    base.edit(|edit| complete_task(edit, finished));
    let grade = GradeForm {
        value: "1".to_owned(),
        exam_id: Some(id(1)),
        ..GradeForm::new(Some(base.lesson().subject_id), None, day)
    };
    base.edit(|edit| save_grade(edit, id(2), None, &grade));
    // The exam moved alone, as after a merge.
    get_mut(&mut base.database.exams, id(1)).timetable_id = Some(new);
    base.edit(|edit| archive_timetable(edit, old));
    let form = ExamForm {
        timetable_id: Some(new),
        ..form
    };
    let copy = || Device::new(&base.database, 1);

    let mut device = copy();
    let earlier = ExamForm {
        date: day.add_days(-4),
        title: "Test".to_owned(),
        ..form.clone()
    };
    device.edit(|edit| save_exam(edit, id(1), Some(&form), &earlier));
    assert_eq!(device.task(open), base.task(open));

    let mut device = copy();
    let plan = [first, session(day.add_days(-1), "15:00", "15:45")];
    device.edit(|edit| set_study_plan(edit, id(1), &plan));
    assert_eq!(device.task(open), base.task(open));
    assert_eq!(sessions_of(&device.database, id(1)).len(), 4);

    let mut device = copy();
    device.now += 10 * 24 * 3_600_000;
    device.edit(|edit| complete_exam(edit, id(1)));
    assert_eq!(device.task(open), base.task(open));

    let mut device = copy();
    let deleted = device.edit(|edit| delete_exam(edit, id(1)));
    assert_eq!(device.task(open), base.task(open));
    assert_eq!(device.task(finished).exam_id, None);
    assert_eq!(get(&device.database.grades, id(2)).exam_id, None);
    device.undo(&deleted);
    assert_eq!(device.task(finished).exam_id, Some(id(1)));
    assert_eq!(get(&device.database.grades, id(2)).exam_id, Some(id(1)));

    // An exam in the archive itself stays read-only.
    get_mut(&mut device.database.exams, id(1)).timetable_id = Some(old);
    assert_eq!(
        device.refused(|edit| set_study_plan(edit, id(1), &[])),
        EditError::Archived(old)
    );
    assert_eq!(
        device.refused(|edit| delete_exam(edit, id(1))),
        EditError::Archived(old)
    );
}

#[test]
fn a_form_with_a_list_is_saved_as_a_whole_or_not() {
    let mut device = Device::secondary();
    let lesson = device.lesson().clone();
    let timetable = lesson.timetable_id;
    let opened = TermsForm::of(&device.database, timetable);
    let mut form = opened.clone();
    for number in [1, 2, 3] {
        let range = range("2027-02-01", "2027-06-30");
        form.terms.push(TermForm {
            id: id(number),
            name: format!("Term {number}"),
            range,
        });
    }
    let (name, kind) = ("Holidays".to_owned(), BreakKind::Holiday);
    let days = range("2026-12-23", "2027-01-07");
    form.breaks.push(BreakForm {
        id: id(4),
        name,
        range: days,
        kind,
    });
    device.edit(|edit| save_terms(edit, timetable, &opened, &form));
    let opened_lesson = LessonForm::of(&lesson);
    let validity = LessonValidity::Terms {
        term_ids: [id(3)].into(),
    };
    let limited = LessonForm {
        validity,
        ..opened_lesson.clone()
    };
    device.edit(|edit| save_lesson(edit, lesson.id, timetable, Some(&opened_lesson), &limited));

    // Two new names and a term in use removed: nothing of it, see `Device::try_edit`.
    let opened = TermsForm::of(&device.database, timetable);
    let mut form = opened.clone();
    form.terms.retain(|term| term.id != id(3));
    for term in &mut form.terms {
        term.name.push('!');
    }
    let error = device.refused(|edit| save_terms(edit, timetable, &opened, &form));
    assert_eq!(
        error,
        EditError::InUse {
            entity: EntityType::Term,
            id: uuid(3),
            count: 1
        }
    );

    // Another device deletes term 2 and a break meanwhile. The rest is saved.
    let mut form = opened.clone();
    let renamed = form.terms.iter_mut().find(|term| term.id == id(1)).unwrap();
    renamed.name = "Spring".to_owned();
    device.edit(|edit| edit.delete::<Term>(id(2)));
    let gone = id::<CalendarBreak>(4);
    device.edit(|edit| edit.delete(gone));
    let applied = device.edit(|edit| save_terms(edit, timetable, &opened, &form));
    assert_eq!(applied.changes.len(), 1);
    assert_eq!(get(&device.database.terms, id(1)).name, "Spring");
    assert!(get(&device.database.terms, id(2)).is_deleted());

    // The same with a removed term that is gone already, although a lesson still names it.
    device.edit(|edit| edit.delete::<Term>(id(3)));
    form.terms.retain(|term| term.id != id(3));
    device.edit(|edit| save_terms(edit, timetable, &opened, &form));
}

#[test]
fn a_bell_schedule_deleted_elsewhere_does_not_block_the_form() {
    let mut device = Device::secondary();
    let timetable = device.lesson().timetable_id;
    let form_of = |device: &Device| {
        BellsForm::of(
            &device.database,
            get(&device.database.timetables, timetable),
        )
        .unwrap()
    };
    let first = form_of(&device);
    let mut opened = first.clone();
    let other = |number, name: &str, day| BellForm {
        id: id(number),
        name: name.to_owned(),
        weekdays: [day].into(),
        ..first.usual.clone()
    };
    opened.others.push(other(1, "Short", Weekday::Monday));
    opened.others.push(other(2, "Long", Weekday::Friday));
    device.edit(|edit| save_bells(edit, timetable, Some(&first), &opened));

    // The weekdays change elsewhere while a stale form renames: they stay.
    let mut moved = opened.clone();
    moved.others.last_mut().unwrap().weekdays = [Weekday::Thursday].into();
    device.edit(|edit| save_bells(edit, timetable, Some(&opened), &moved));
    let mut renamed = opened.clone();
    renamed.others.last_mut().unwrap().name = "Longer".to_owned();
    device.edit(|edit| save_bells(edit, timetable, Some(&opened), &renamed));
    let now = form_of(&device);
    let long = now.others.iter().find(|item| item.id == id(2)).unwrap();
    assert_eq!(
        (&long.name[..], &long.weekdays),
        ("Longer", &[Weekday::Thursday].into())
    );

    // A deleted schedule is neither looked for nor named again.
    device.edit(|edit| edit.delete::<BellSchedule>(id(1)));
    let mut form = now.clone();
    form.others
        .iter_mut()
        .find(|item| item.id == id(2))
        .unwrap()
        .weekdays = [Weekday::Tuesday].into();
    device.edit(|edit| save_bells(edit, timetable, Some(&now), &form));
    let structure = &get(&device.database.timetables, timetable).time_structure;
    let TimeStructure::BellSchedule { per_weekday, .. } = structure else {
        panic!()
    };
    assert_eq!(per_weekday.get(&Weekday::Tuesday), Some(&id(2)));
    assert!(!per_weekday.values().any(|other| *other == id(1)));

    // Taking it out of a stale form is no edit, whatever still names it.
    let short = OverrideChange::UseBellSchedule {
        bell_schedule_id: id(1),
    };
    device.edit(|edit| add_day_change(edit, id(3), timetable, date("2026-10-14"), &short));
    let now = form_of(&device);
    let mut stale = now.clone();
    stale.others.push(
        opened
            .others
            .iter()
            .find(|item| item.id == id(1))
            .unwrap()
            .clone(),
    );
    device.edit(|edit| save_bells(edit, timetable, Some(&stale), &now));
}

#[test]
fn undo_takes_times_back_together_or_not_at_all() {
    let mut device = Device::secondary();
    let form = |start: &str, end: &str| ExamForm {
        title: "Quiz".to_owned(),
        start: Some(time(start)),
        end: Some(time(end)),
        ..ExamForm::new(None, date("2026-10-13"))
    };
    let (late, early) = (form("11:00", "12:00"), form("09:00", "10:00"));
    device.edit(|edit| save_exam(edit, id(1), None, &late));
    let named = ExamForm {
        title: "Test".to_owned(),
        ..early.clone()
    };
    let moved = device.edit(|edit| save_exam(edit, id(1), Some(&late), &named));
    let longer = ExamForm {
        end: Some(time("10:30")),
        ..named.clone()
    };
    device.edit(|edit| save_exam(edit, id(1), Some(&named), &longer));
    device.undo(&moved);
    let exam = get(&device.database.exams, id(1));
    assert_eq!(
        (exam.start, exam.end),
        (Some(time("09:00")), Some(time("10:30")))
    );
    assert_eq!(exam.title, "Quiz");

    // A task gets no link back without the date of it.
    let link = LessonLink {
        lesson_id: device.lesson().id,
        date: date("2026-10-20"),
    };
    let linked = TaskForm {
        subject_id: Some(device.lesson().subject_id),
        ..plain_task("Essay", DueChoice::Lesson(link))
    };
    let dated = TaskForm {
        due: DueChoice::Date(date("2026-10-22")),
        ..linked.clone()
    };
    let undated = TaskForm {
        due: DueChoice::None,
        ..linked.clone()
    };
    device.edit(|edit| save_task(edit, id(2), None, &linked));
    let change = device.edit(|edit| save_task(edit, id(2), Some(&linked), &dated));
    device.edit(|edit| save_task(edit, id(2), Some(&dated), &undated));
    device.undo(&change);
    let task = device.task(id(2));
    assert_eq!((&task.due, &task.linked_lesson), (&None, &None));
}

#[test]
fn undo_does_not_touch_what_was_deleted_since() {
    let mut device = Device::secondary();
    let form = plain_task("Essay", DueChoice::None);
    let created = device.edit(|edit| save_task(edit, id(1), None, &form));
    let renamed = TaskForm {
        title: "Poem".to_owned(),
        ..form.clone()
    };
    let change = device.edit(|edit| save_task(edit, id(1), Some(&form), &renamed));
    device.edit(|edit| delete_task(edit, id(1)));
    // Not even a newer clock: the deletion must not win against a later revival elsewhere.
    assert!(device.undo(&change).changes.is_empty());
    assert!(device.undo(&created).changes.is_empty());
}

fn skipped<E: Entity>(id: Id<E>, reason: SkipReason) -> Skipped {
    let (entity, id) = (E::TYPE, id.uuid());
    Skipped { entity, id, reason }
}

/// KI-32, first case: the settings go back to a timetable that is gone, and the caller can say so.
#[test]
fn undoing_an_archive_after_a_deletion_elsewhere_names_the_timetable() {
    let mut device = Device::secondary();
    let own = device.database.active_timetable().unwrap().id;
    device.edit(|edit| set_active_timetable(edit, own));
    let new = NewTimetable {
        name: "Next".to_owned(),
        emoji: None,
        times: NewTimes::Free(45),
        bell_name: String::new(),
        like: None,
        school_year: None,
        school: None,
    };
    device.edit(|edit| add_timetable(edit, id(1), &new, || unreachable!()));
    let archived = device.edit(|edit| archive_timetable(edit, own));
    device.edit(|edit| delete_timetable(edit, own));

    let (undone, left) = device.undo_with_skipped(&archived);
    assert_eq!(left, [skipped(own, SkipReason::DeletedSince)]);
    assert!(get(&device.database.timetables, own).is_deleted());
    let warnings = undone
        .warnings
        .iter()
        .map(|issue| (issue.code, issue.field));
    let dangling = (IssueCode::ReferencesDeletedEntity, "activeTimetableID");
    assert_eq!(warnings.collect::<Vec<_>>(), [dangling]);
}

/// KI-32, second case: the sessions come back, the exam does not.
#[test]
fn undoing_a_completion_after_the_exam_was_deleted_names_the_exam() {
    let mut device = Device::secondary();
    let today = device.calendar.local(device.now).0;
    let form = ExamForm {
        title: "Midterm".to_owned(),
        date: today,
        ..ExamForm::new(None, today)
    };
    let exam: Id<Exam> = id(1);
    device.edit(|edit| save_exam(edit, exam, None, &form));
    device.edit(|edit| {
        save_task(edit, id(2), None, &plain_task("Revise", DueChoice::None))?;
        let mut session = get(&edit.database().tasks, id(2)).clone();
        session.kind = TaskKind::Study;
        session.exam_id = Some(exam);
        session.due = Some(TaskDue::Date { date: today });
        edit.put(&session)
    });
    let done = device.edit(|edit| complete_exam(edit, exam));
    assert!(device.task(id(2)).is_deleted());
    device.edit(|edit| delete_exam(edit, exam));

    let (undone, left) = device.undo_with_skipped(&done);
    assert_eq!(left, [skipped(exam, SkipReason::DeletedSince)]);
    assert!(get(&device.database.exams, exam).is_deleted());
    let mut codes = undone.warnings.iter().map(|issue| issue.code);
    assert!(codes.any(|code| code == IssueCode::ReferencesDeletedEntity));
}

#[test]
fn an_undo_says_when_a_newer_value_stays() {
    let mut device = Device::secondary();
    let form = plain_task("Essay", DueChoice::None);
    let poem = TaskForm {
        title: "Poem".to_owned(),
        notes: Some("Ten lines".to_owned()),
        ..form.clone()
    };
    let novel = TaskForm {
        title: "Novel".to_owned(),
        ..poem.clone()
    };
    device.edit(|edit| save_task(edit, id(1), None, &form));
    let first = device.edit(|edit| save_task(edit, id(1), Some(&form), &poem));
    let second = device.edit(|edit| save_task(edit, id(1), Some(&poem), &novel));
    assert_eq!(device.undo_with_skipped(&second).1, [], "in order");
    device.edit(|edit| save_task(edit, id(1), Some(&poem), &novel));

    let task: Id<TaskItem> = id(1);
    let (_, left) = device.undo_with_skipped(&first);
    assert_eq!(left, [skipped(task, SkipReason::ChangedSince)]);
    let stored = device.task(task);
    assert_eq!((&*stored.title, &stored.notes), ("Novel", &None));
    // The old value is there already: nothing newer stays.
    device.edit(|edit| save_task(edit, task, Some(&novel), &form));
    assert_eq!(device.undo_with_skipped(&first).1, []);
}

#[test]
fn an_undo_says_when_a_subtask_was_deleted_since() {
    let mut device = Device::secondary();
    let part = |number, title: &str| SubtaskForm {
        id: id(number),
        title: title.to_owned(),
        is_done: false,
    };
    let form = |subtasks| TaskForm {
        subtasks,
        ..plain_task("Essay", DueChoice::None)
    };
    let task: Id<TaskItem> = id(1);
    let old = form(vec![part(2, "Draft"), part(3, "Print")]);
    let new = form(vec![part(2, "Outline"), part(3, "Print")]);
    device.edit(|edit| save_task(edit, task, None, &old));
    let renamed = device.edit(|edit| save_task(edit, task, Some(&old), &new));
    let without = form(vec![part(3, "Print")]);
    device.edit(|edit| save_task(edit, task, Some(&new), &without));
    let (_, left) = device.undo_with_skipped(&renamed);
    assert_eq!(left, [skipped(task, SkipReason::ChangedSince)]);
    assert!(get_part(device.task(task), id(2)).is_deleted());

    // One that the edit did not change is no part of it.
    let titled = TaskForm {
        title: "Poem".to_owned(),
        ..without.clone()
    };
    let change = device.edit(|edit| save_task(edit, task, Some(&without), &titled));
    let empty = TaskForm {
        subtasks: Vec::new(),
        ..titled.clone()
    };
    device.edit(|edit| save_task(edit, task, Some(&titled), &empty));
    assert_eq!(device.undo_with_skipped(&change).1, []);
}

fn get_part(task: &TaskItem, id: Id<Subtask>) -> &Subtask {
    task.subtasks.iter().find(|item| item.id == id).unwrap()
}

#[test]
fn an_undo_can_be_kept_as_json() {
    let mut device = Device::secondary();
    let subject = device.lesson().subject_id;
    let created = device.edit(|edit| {
        save_task(edit, id(1), None, &plain_task("Essay", DueChoice::None))?;
        delete_subject(edit, subject)
    });
    let text = created.undo.to_json().to_canonical();
    let read = Undo::from_json(&Json::parse(text.as_bytes()).unwrap()).unwrap();
    assert_eq!(read, created.undo);
    assert_eq!(read.to_json().to_canonical(), text);
    device.edit(|edit| undo(edit, &read).map(drop));
    assert!(!get(&device.database.subjects, subject).is_deleted());

    // The form is stable: this text was written once and must stay readable.
    let meta = r#"{"createdAt":"000000000000001-0000000000-0000000000000001","fieldClocks":{},"isDeleted":false,"updatedAt":"000000000000001-0000000000-0000000000000001"}"#;
    let term = |name| {
        format!(
            r#"{{"id":"EEEEEEEE-0000-4000-8000-000000000001","meta":{meta},"name":"{name}","range":{{"end":"2027-01-31","start":"2026-09-01"}},"timetableID":"EEEEEEEE-0000-4000-8000-000000000002"}}"#
        )
    };
    let step = format!(
        r#""after":{},"before":{},"type":"term","unlinked":true"#,
        term("B"),
        term("A")
    );
    let text = format!(r#"{{"steps":[{{{step}}}],"version":1}}"#);
    let parse = |text: &str| Undo::from_json(&Json::parse(text.as_bytes()).unwrap());
    assert_eq!(parse(&text).unwrap().to_json().to_canonical(), text);
    for wrong in [
        text.replace(r#""version":1"#, r#""version":2"#),
        text.replace(r#""type":"term""#, r#""type":"page""#),
        text.replace(r#""after""#, r#""later""#),
        text.replace(r#""name":"A""#, r#""name":7"#),
        "{}".to_owned(),
        r#"{"version":1}"#.to_owned(),
    ] {
        assert!(parse(&wrong).is_err(), "{wrong}");
    }
}

#[test]
fn a_form_has_at_most_a_thousand_parts() {
    let mut device = Device::secondary();
    let part = |number| SubtaskForm {
        id: id(number),
        title: "Part".to_owned(),
        is_done: false,
    };
    let mut form = plain_task("Essay", DueChoice::None);
    form.subtasks = (0..1001).map(part).collect();
    let error = device.refused(|edit| save_task(edit, id(5000), None, &form));
    assert_eq!(error, EditError::Invalid(vec![Problem::TooManyParts]));
    form.subtasks.pop();
    device.edit(|edit| save_task(edit, id(5000), None, &form));

    // A task from a file with more can still be edited, but not get even more.
    let task = get_mut(&mut device.database.tasks, id(5000));
    let copy = task.subtasks[0].clone();
    task.subtasks.push(Subtask {
        id: id(1001),
        ..copy
    });
    let opened = TaskForm::of(device.task(id(5000)));
    let mut form = TaskForm {
        title: "Poem".to_owned(),
        ..opened.clone()
    };
    device.edit(|edit| save_task(edit, id(5000), Some(&opened), &form));
    form.subtasks.push(part(1002));
    device.refused(|edit| save_task(edit, id(5000), Some(&opened), &form));
}

#[test]
fn an_empty_field_of_an_archived_timetable_stays_empty() {
    let mut device = Device::secondary();
    let timetable = device.lesson().timetable_id;
    get_mut(&mut device.database.timetables, timetable).emoji = None;
    device.edit(|edit| archive_timetable(edit, timetable));
    let opened = TimetableForm::of(get(&device.database.timetables, timetable));
    let form = TimetableForm {
        emoji: Some("🎓".to_owned()),
        ..opened.clone()
    };
    let error = device.refused(|edit| save_timetable(edit, timetable, &opened, &form, "", ids(0)));
    assert_eq!(error, EditError::Archived(timetable));
}

#[test]
fn parts_of_a_task() {
    let mut device = Device::secondary();
    let attachment = |number| AttachmentRef {
        id: id(number),
        meta: EntityMeta::created(Hlc::ZERO),
        kind: AttachmentKind::from_json(&Json::from("link")).unwrap(),
        title: None,
        file_name: None,
        url: Some("https://example.org".to_owned()),
        content_type: None,
        byte_count: None,
        sort_index: 0,
        extra: Default::default(),
    };
    let part = SubtaskForm {
        id: id(10),
        title: "Read".to_owned(),
        is_done: false,
    };
    // The last possible day of the repetition is the due date itself.
    let day = date("2026-10-16");
    let daily = RepeatRule {
        frequency: RepeatFrequency::Daily,
        interval: 1,
        weekdays: [Weekday::Monday].into(),
        until: Some(day),
    };
    let opened = TaskForm {
        subtasks: vec![part],
        repeat: Some(daily),
        ..plain_task("Essay", DueChoice::Date(day))
    };
    device.edit(|edit| save_task(edit, id(1), None, &opened));
    assert!(
        device
            .task(id(1))
            .repeat_rule
            .as_ref()
            .unwrap()
            .weekdays
            .is_empty()
    );

    // Two forms that were opened at the same time add one attachment each.
    let with = |number| TaskForm {
        attachments: vec![attachment(number)],
        ..opened.clone()
    };
    device.edit(|edit| save_task(edit, id(1), Some(&opened), &with(20)));
    device.edit(|edit| save_task(edit, id(1), Some(&opened), &with(21)));
    let live = |device: &Device| {
        let task = device.task(id(1));
        let live = task.attachments.iter().filter(|item| !item.is_deleted());
        live.map(|item| item.id).collect::<Vec<_>>()
    };
    assert_eq!(live(&device), [id(20), id(21)]);
    let shown = TaskForm::of(device.task(id(1)));
    let without = TaskForm {
        attachments: vec![shown.attachments[1].clone()],
        ..shown.clone()
    };
    device.edit(|edit| save_task(edit, id(1), Some(&shown), &without));
    assert_eq!(live(&device), [id(21)]);

    device.edit(|edit| set_subtask_done(edit, id(1), id(10), true));
    let done = device.task(id(1)).subtasks[0].completed_at;
    assert!(done.is_some());
    let again = device.edit(|edit| set_subtask_done(edit, id(1), id(10), true));
    assert!(again.changes.is_empty());
    assert_eq!(device.task(id(1)).subtasks[0].completed_at, done);
}

#[test]
fn an_absence_keeps_the_type_of_its_lesson() {
    let mut device = Device::secondary();
    let mut lesson = device.lesson().clone();
    lesson.lesson_type = Some(LessonType::from_json(&Json::from("lab")).unwrap());
    device.edit(|edit| edit.put(&lesson));
    let DayKey::Weekday { weekday } = lesson.occurrence.day else {
        panic!()
    };
    let day = date("2026-10-19").add_days(Weekday::Monday.days_until(weekday));
    let resolver =
        schedule::Resolver::new(&device.database, lesson.timetable_id, &device.calendar).unwrap();
    let occurrence = OccurrenceId::Lesson {
        lesson_id: lesson.id,
        date: day,
    };
    let lessons = resolver.day(day).lessons;
    let start = lessons
        .iter()
        .find(|item| item.id == occurrence)
        .unwrap()
        .start;
    // `edit` adds a second: a millisecond before the start is too early, the start is not.
    device.now = start - 1001;
    device.refused(|edit| mark_absence(edit, lesson.id, day));
    device.now = start - 1000;
    device.edit(|edit| mark_absence(edit, lesson.id, day));
    let absence = get(&device.database.absences, absence_id(lesson.id, day));
    assert_eq!(absence.lesson_type, lesson.lesson_type);

    let opened = AbsenceSettingsForm::of(&device.database.settings);
    let form = |period, is_enabled| AbsenceSettingsForm {
        period,
        is_enabled,
        ..opened.clone()
    };
    let (now, stale) = (opened.is_enabled, opened.period.clone());
    let chosen = AbsencePeriod::Range(range("2026-09-01", "2026-12-31"));
    device.edit(|edit| save_absence_settings(edit, &opened, &form(chosen.clone(), now)));
    device.edit(|edit| save_absence_settings(edit, &opened, &form(stale, !now)));
    let stored = AbsenceSettingsForm::of(&device.database.settings);
    assert_eq!((&stored.period, stored.is_enabled), (&chosen, !now));
    let limited = AbsenceSettingsForm {
        default_allowance: Some(9),
        ..opened.clone()
    };
    device.edit(|edit| save_absence_settings(edit, &opened, &limited));
    let stored = AbsenceSettingsForm::of(&device.database.settings);
    assert_eq!((stored.period, stored.is_enabled), (chosen, !now));
}

#[test]
fn planning_again_keeps_the_choices_of_the_student() {
    let mut device = Device::secondary();
    let day = date("2026-10-13");
    let form = ExamForm {
        title: "Quiz".to_owned(),
        topics: vec!["Atoms".to_owned(), "Bonds".to_owned()],
        date: day.add_days(5),
        ..ExamForm::new(None, day)
    };
    device.edit(|edit| save_exam(edit, id(1), None, &form));
    let session = |end: &str, topic: &str| StudySession {
        date: day.add_days(1),
        start: time("15:00"),
        end: time(end),
        topic: Some(topic.to_owned()),
    };
    device.edit(|edit| set_study_plan(edit, id(1), &[session("15:45", "Atoms")]));
    let task = sessions_of(&device.database, id(1))[0].clone();
    let opened = TaskForm::of(&task);
    let silent = TaskForm {
        reminder: Some(session_reminder(45, false)),
        ..opened.clone()
    };
    device.edit(|edit| save_task(edit, task.id, Some(&opened), &silent));
    device.edit(|edit| set_study_plan(edit, id(1), &[session("16:00", "Bonds")]));
    let task = device.task(task.id);
    assert_eq!(
        (&task.title[..], task.duration_minutes),
        ("Bonds", Some(60))
    );
    assert_eq!(task.reminder_override, silent.reminder);

    // Today only what is still to come, in steps of five minutes.
    for clock in ["09:00", "15:32", "18:59", "19:30"] {
        let now = device.calendar.instant(day, time(clock));
        let planner = StudyPlanner::new(&device.database, &device.calendar, id(1), now).unwrap();
        let options = StudyOptions {
            sessions: 20,
            on_days_off: true,
            ..StudyOptions::default()
        };
        let plan = planner.plan(&options);
        let today: Vec<_> = plan
            .sessions
            .iter()
            .filter(|item| item.date == day)
            .collect();
        assert!(
            today.iter().all(|item| item.start >= time(clock)),
            "{clock}"
        );
        assert_eq!(today.is_empty(), clock == "19:30", "{clock}");
        assert!(today.iter().all(|item| item.start.minute_of_day() % 5 == 0));
    }
}

#[test]
fn deletions_take_along_what_belongs_to_them() {
    let mut device = Device::secondary();
    let lesson = device.lesson().clone();
    let timetable = lesson.timetable_id;
    let copy =
        |edit: &mut Editing| duplicate_timetable(edit, timetable, "Copy", ids(100)).map(|_| ());
    device.edit(copy);
    let DayKey::Weekday { weekday } = lesson.occurrence.day else {
        panic!()
    };
    let missed = date("2026-10-05").add_days(Weekday::Monday.days_until(weekday));
    device.edit(|edit| mark_absence(edit, lesson.id, missed));
    let day = date("2026-10-14");
    let cancel = OverrideChange::CancelLesson {
        lesson_id: lesson.id,
    };
    let free = OverrideChange::CancelDay { note: None };
    device.edit(|edit| add_day_change(edit, id(1), timetable, day, &cancel));
    device.edit(|edit| add_day_change(edit, id(2), timetable, day, &free));
    device.edit(|edit| delete_lesson(edit, lesson.id));
    let is_deleted =
        |device: &Device, number| get(&device.database.overrides, id(number)).is_deleted();
    assert_eq!(
        (is_deleted(&device, 1), is_deleted(&device, 2)),
        (true, false)
    );

    let grade = GradeForm {
        value: "1".to_owned(),
        ..GradeForm::new(Some(lesson.subject_id), None, day)
    };
    device.edit(|edit| save_grade(edit, id(3), None, &grade));
    let absences = |device: &Device| {
        let own = device
            .database
            .absences
            .iter()
            .filter(|item| item.timetable_id == timetable);
        own.filter(|item| !item.is_deleted()).count()
    };
    let count = absences(&device);
    assert!(count > 0);
    device.edit(|edit| delete_subject(edit, lesson.subject_id));
    assert!(get(&device.database.grades, id(3)).is_deleted());
    assert_eq!(absences(&device), count, "they keep counting");
    device.edit(|edit| delete_timetable(edit, timetable));
    assert_eq!(absences(&device), 0);
}

#[test]
fn a_period_of_two_schedules_stays_one_in_a_copy() {
    let mut device = Device::secondary();
    let timetable = device.lesson().timetable_id;
    let stored = |device: &Device, id| get(&device.database.timetables, id).clone();
    let bells = BellsForm::of(&device.database, &stored(&device, timetable)).unwrap();
    let mut form = bells.clone();
    form.others.push(BellForm {
        id: id(1),
        name: "Short".to_owned(),
        weekdays: [Weekday::Friday].into(),
        ..bells.usual.clone()
    });
    device.edit(|edit| save_bells(edit, timetable, Some(&bells), &form));
    device.edit(|edit| duplicate_timetable(edit, timetable, "Copy", ids(100)).map(|_| ()));
    let copy = BellsForm::of(&device.database, &stored(&device, id(101))).unwrap();
    let other = copy
        .others
        .iter()
        .find(|item| item.weekdays.contains(&Weekday::Friday))
        .unwrap();
    let ids = |form: &BellForm| form.periods.iter().map(|item| item.id).collect::<Vec<_>>();
    assert_eq!(ids(&copy.usual), ids(other));
    assert_ne!(ids(&copy.usual), ids(&bells.usual));
}

#[test]
fn a_stale_lesson_form_does_not_write_its_weeks() {
    let mut device = Device::secondary();
    let lesson = device.lesson().clone();
    let anchor = WeekCycleAnchor::ReferenceWeek {
        date: date("2026-09-07"),
        cycle_week: 1,
    };
    let cycle = WeekCycle {
        length: 2,
        anchor,
        labels: None,
    };
    get_mut(&mut device.database.timetables, lesson.timetable_id).rotation =
        Rotation::WeekCycle { cycle };
    let opened = LessonForm::of(&lesson);
    let second = LessonForm {
        cycle_weeks: [2].into(),
        ..opened.clone()
    };
    let noted = LessonForm {
        notes: Some("Bring paper".to_owned()),
        ..opened.clone()
    };
    for form in [&second, &noted] {
        device.edit(|edit| save_lesson(edit, lesson.id, lesson.timetable_id, Some(&opened), form));
    }
    let lesson = get(&device.database.lessons, lesson.id);
    assert_eq!(lesson.occurrence.cycle_weeks, Some([2].into()));
    assert_eq!(lesson.notes.as_deref(), Some("Bring paper"));
}

#[test]
fn borders_of_the_warnings() {
    use mutations::validation::{IssueCode, validate};
    let mut database = Device::secondary().database;
    let lesson = database
        .lessons
        .iter()
        .find(|item| matches!(item.slot, LessonSlot::Period { .. }) && !item.is_deleted());
    let lesson = lesson.unwrap().clone();
    let timetable = get(&database.timetables, lesson.timetable_id);
    let bells = BellsForm::of(&database, timetable).unwrap();
    let mut periods = bells.usual.periods;
    periods.retain(|period| period.kind == PeriodKind::Lesson);
    periods.sort_by_key(|period| period.start);
    let warnings = |database: &Database, id: Uuid, code| {
        let found = validate(database).into_iter();
        found
            .filter(|issue| issue.id == id && issue.code == code)
            .count()
    };
    // The span may reach the last period, not further.
    for (span, expected) in [(periods.len(), 0), (periods.len() + 1, 1)] {
        get_mut(&mut database.lessons, lesson.id).slot = LessonSlot::Period {
            period_id: periods[0].id,
            span: span as i64,
        };
        assert_eq!(
            warnings(&database, lesson.id.uuid(), IssueCode::InvalidValue),
            expected
        );
    }
    // Periods may touch.
    let usual = bells.usual.id;
    for (minutes, expected) in [(0, 0), (1, 1)] {
        let end = periods[1].start.minute_of_day() + minutes;
        let mut touching = periods.clone();
        touching[0].end = LocalTime::from_minute_of_day(end).unwrap();
        get_mut(&mut database.bell_schedules, usual).periods = touching;
        assert_eq!(
            warnings(&database, usual.uuid(), IssueCode::OverlappingPeriods),
            expected
        );
    }
    // A clock from before the creation is odd, one from the same moment is not.
    let meta = &mut get_mut(&mut database.lessons, lesson.id).meta;
    let created = meta.created_at;
    meta.field_clocks.insert("room".to_owned(), created);
    let before = warnings(&database, lesson.id.uuid(), IssueCode::InvalidValue);
    let earlier = Hlc::new(created.millis() - 1, 0, created.node()).unwrap();
    let meta = &mut get_mut(&mut database.lessons, lesson.id).meta;
    meta.field_clocks.insert("room".to_owned(), earlier);
    let after = warnings(&database, lesson.id.uuid(), IssueCode::InvalidValue);
    assert_eq!(after, before + 1);
}

#[test]
fn bell_templates() {
    let usual = BellTemplate::secondary_school();
    let times: Vec<_> = usual
        .times()
        .iter()
        .map(|(start, end)| format!("{start}-{end}"))
        .collect();
    assert_eq!(
        times[..4],
        ["08:00-08:45", "08:55-09:40", "10:00-10:45", "10:55-11:40"]
    );
    assert_eq!(times.len(), 8);

    let mut old = usual.periods(ids(0));
    old[0].label = Some("First".to_owned());
    let shorter = BellTemplate {
        lesson_minutes: 30,
        lessons: 3,
        ..usual
    };
    let in_use = [old[6].id].into();
    let new = shorter.regenerate(&old, &in_use, ids(50));
    let kept: Vec<_> = [0, 1, 2, 6].iter().map(|index| old[*index].id).collect();
    assert_eq!(new.iter().map(|period| period.id).collect::<Vec<_>>(), kept);
    assert_eq!(
        (new[0].label.as_deref(), new[0].end),
        (Some("First"), time("08:30"))
    );
}

proptest! {
    /// Numbers from outside: no overflow, and nothing after midnight.
    #[test]
    fn hostile_numbers_do_not_panic(
        start in 0u16..1440, minutes: u16, breaks: Vec<u16>, lessons: usize, sessions: usize, end in 0u16..1440,
    ) {
        let first_start = LocalTime::from_minute_of_day(start).unwrap();
        let template = BellTemplate { first_start, lesson_minutes: minutes, break_minutes: breaks, lessons };
        prop_assert!(template.times().iter().all(|(start, end)| start < end));
        let device = Device::secondary();
        for exam in &device.database.exams {
            let options = StudyOptions {
                sessions,
                minutes,
                on_days_off: true,
                latest_end: LocalTime::from_minute_of_day(end).unwrap(),
                ..StudyOptions::default()
            };
            if let Some(planner) = StudyPlanner::new(&device.database, &device.calendar, exam.id, device.now) {
                let plan = planner.plan(&options);
                prop_assert!(plan.sessions.iter().all(|session| session.start < session.end));
            }
        }
    }
}

#[test]
fn a_subject_form_saves_credits() {
    let mut device = Device::secondary();
    let id = device.database.subjects[0].id;
    let timetable = device.database.subjects[0].timetable_id;
    let form_of = |device: &Device| SubjectForm::of(get(&device.database.subjects, id));
    let save = |device: &mut Device, opened: &SubjectForm, credits: &str, earned: bool| {
        let form = SubjectForm {
            credits: credits.to_owned(),
            credits_earned: earned,
            ..opened.clone()
        };
        device.try_edit(|edit| save_subject(edit, id, timetable, &[], Some(opened), &form))
    };
    let stored = |device: &Device| {
        let subject = get(&device.database.subjects, id);
        (subject.credits_hundredths, subject.credits_earned)
    };
    let empty = form_of(&device);
    assert_eq!((&*empty.credits, empty.credits_earned), ("", false));
    for wrong in ["60.01", "61", "-1", "6.005", "x"] {
        let error = save(&mut device, &empty, wrong, true).unwrap_err();
        assert_eq!(
            error,
            EditError::Invalid(vec![Problem::CreditsInvalid]),
            "{wrong}"
        );
    }
    // "Earned" without a number is nothing.
    assert!(
        save(&mut device, &empty, " ", true)
            .unwrap()
            .changes
            .is_empty()
    );
    save(&mut device, &empty, "7,5", true).unwrap();
    assert_eq!(stored(&device), (Some(750), Some(true)));

    // Two forms opened at the same time, each with another change: both stay.
    let opened = form_of(&device);
    assert_eq!((&*opened.credits, opened.credits_earned), ("7.5", true));
    save(&mut device, &opened, "60", true).unwrap();
    save(&mut device, &opened, "7.5", false).unwrap();
    assert_eq!(stored(&device), (Some(6000), None));

    // The copy for another year has them too.
    device.edit(|edit| duplicate_timetable(edit, timetable, "Copy", ids(500)).map(|_| ()));
    let same = device.database.subjects.iter();
    assert_eq!(
        same.filter(|item| item.credits_hundredths == Some(6000))
            .count(),
        2
    );

    // Emptying the number takes the mark with it.
    let opened = form_of(&device);
    save(&mut device, &opened, "60", true).unwrap();
    let opened = form_of(&device);
    save(&mut device, &opened, "", true).unwrap();
    assert_eq!(stored(&device), (None, None));

    // Damaged foreign credits look like none and do not stand in the way of another edit.
    get_mut(&mut device.database.subjects, id).credits_hundredths = Some(7000);
    let opened = form_of(&device);
    assert_eq!(opened.credits, "");
    let form = SubjectForm {
        name: "Renamed".to_owned(),
        ..opened.clone()
    };
    device.edit(|edit| save_subject(edit, id, timetable, &[], Some(&opened), &form));
    assert_eq!(stored(&device), (Some(7000), None));
}
