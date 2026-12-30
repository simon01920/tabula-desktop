// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tasks, exams and badges of lessons, and the timetable to show.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use common::{calendar, database};
use tabula_core::calendar::Calendar;
use tabula_core::lesson_work::{LessonBadge, lesson_badges, lesson_work};
use tabula_core::schedule::{DaySchedule, Resolver};
use tabula_core::{
    Absence, Database, Exam, Id, JsonCodec, LessonLink, LocalDate, Millis, OccurrenceId,
    OverrideChange, ScheduleOverride, TaskDue, TaskItem, TaskPriority, Uuid, Weekday,
};

/// Lesson and subject IDs of `secondary.database.json`, all on Thursday.
const PHYSICS: (&str, &str) = ("00000000002F", "000000000013");
const MATHS: (&str, &str) = ("000000000030", "000000000011");
const THURSDAY: &str = "2026-10-22";
/// A Thursday on a holiday.
const HOLIDAY: &str = "2026-10-29";

fn date(text: &str) -> LocalDate {
    text.parse().unwrap()
}

fn known<T>(end: &str) -> Id<T> {
    format!("7AB0DE30-0000-4000-8000-{end}").parse().unwrap()
}

fn id<T>(number: u8) -> Id<T> {
    Id::new(Uuid::from_random([number; 16]))
}

/// The golden timetable without its own tasks, exams, changes and absences.
fn school() -> Database {
    let mut database = database("mobile-golden/secondary.database.json");
    database.tasks.clear();
    database.exams.clear();
    database.overrides.clear();
    database.absences.clear();
    database
}

fn task(number: u8, due: &str, subject: (&str, &str)) -> TaskItem {
    let mut task = common::database("mobile-golden/secondary.database.json")
        .tasks
        .remove(0);
    task.id = id(number);
    task.title = format!("Task {number}");
    task.kind = "homework".into();
    task.priority = TaskPriority::Normal;
    task.subject_id = Some(known(subject.1));
    task.due = Some(TaskDue::Date { date: date(due) });
    task.linked_lesson = None;
    task.completed_at = None;
    task
}

fn linked(mut task: TaskItem, lesson: (&str, &str), to: &str) -> TaskItem {
    let lesson_id = known(lesson.0);
    task.linked_lesson = Some(LessonLink {
        lesson_id,
        date: date(to),
    });
    task
}

fn exam(number: u8, start: Option<&str>) -> Exam {
    let mut exam = common::database("mobile-golden/secondary.database.json")
        .exams
        .remove(0);
    exam.id = id(number);
    exam.title = format!("Exam {number}");
    exam.subject_id = Some(known(PHYSICS.1));
    exam.date = date(THURSDAY);
    exam.start = start.map(|time| time.parse().unwrap());
    exam
}

fn occurrence(lesson: (&str, &str), on: &str) -> OccurrenceId {
    let (lesson_id, date) = (known(lesson.0), date(on));
    OccurrenceId::Lesson { lesson_id, date }
}

fn with_day<T>(
    database: &Database,
    on: &str,
    check: impl FnOnce(&Resolver, DaySchedule) -> T,
) -> T {
    let calendar = calendar("Europe/Bratislava", Weekday::Monday);
    let resolver = Resolver::new(database, database.timetables[0].id, &calendar).unwrap();
    let day = resolver.day(date(on));
    check(&resolver, day)
}

/// The lesson of each task of a date, with the number of the task.
fn tasks_on(database: &Database, on: &str) -> Vec<(OccurrenceId, Vec<Id<TaskItem>>)> {
    with_day(database, on, |resolver, day| {
        let work = lesson_work(database, resolver, &day);
        let ids = |tasks: &[&TaskItem]| tasks.iter().map(|task| task.id).collect();
        let mut found: Vec<_> = work
            .iter()
            .map(|(id, work)| (*id, ids(&work.open_tasks)))
            .collect();
        found.sort();
        found
    })
}

fn change(number: u8, on: &str, change: OverrideChange) -> ScheduleOverride {
    let template = common::database("mobile-golden/secondary.database.json")
        .overrides
        .remove(0);
    let (id, date) = (id(number), date(on));
    ScheduleOverride {
        id,
        date,
        change,
        ..template
    }
}

#[test]
fn a_link_to_a_lesson_that_does_not_take_place() {
    let mut database = school();
    let on = |database: &Database, date| tasks_on(database, date);
    let physics = (occurrence(PHYSICS, THURSDAY), vec![id(1)]);

    // On the holiday there is no lesson, so the task shows on its due date.
    database.tasks = vec![linked(task(1, THURSDAY, PHYSICS), PHYSICS, HOLIDAY)];
    assert_eq!(on(&database, THURSDAY), std::slice::from_ref(&physics));
    assert_eq!(on(&database, HOLIDAY), []);

    // Due on the holiday itself: no lesson shows it, neither there nor elsewhere.
    database.tasks = vec![linked(task(1, HOLIDAY, PHYSICS), PHYSICS, HOLIDAY)];
    assert_eq!(on(&database, HOLIDAY), []);
    assert_eq!(on(&database, THURSDAY), []);

    // Without the holiday the linked lesson has it, even one of another subject, and also when it is cancelled.
    let breaks = std::mem::take(&mut database.breaks);
    database.tasks = vec![linked(task(1, HOLIDAY, PHYSICS), MATHS, HOLIDAY)];
    let maths = [(occurrence(MATHS, HOLIDAY), vec![id(1)])];
    assert_eq!(on(&database, HOLIDAY), maths);
    database.overrides = vec![change(1, HOLIDAY, OverrideChange::CancelDay { note: None })];
    assert_eq!(on(&database, HOLIDAY), maths);

    // Gone: on another weekday, or deleted.
    (database.overrides, database.breaks) = (Vec::new(), breaks);
    database.tasks = vec![linked(task(1, THURSDAY, PHYSICS), PHYSICS, "2026-10-21")];
    assert_eq!(on(&database, THURSDAY), [physics]);
    let lesson = database
        .lessons
        .iter_mut()
        .find(|item| item.id == known(MATHS.0))
        .unwrap();
    lesson.meta.is_deleted = true;
    database.tasks = vec![linked(task(1, THURSDAY, PHYSICS), MATHS, THURSDAY)];
    assert_eq!(
        on(&database, THURSDAY),
        [(occurrence(PHYSICS, THURSDAY), vec![id(1)])]
    );
}

/// After a merge the due date can come from one device and the link from another. The due date counts, in every view.
#[test]
fn a_link_to_another_date_is_ignored() {
    let mut database = school();
    database.breaks.clear();
    let on = |database: &Database, date| tasks_on(database, date);
    database.tasks = vec![linked(task(1, THURSDAY, PHYSICS), MATHS, HOLIDAY)];
    let physics = [(occurrence(PHYSICS, THURSDAY), vec![id(1)])];
    assert_eq!(on(&database, THURSDAY), physics);
    assert_eq!(on(&database, HOLIDAY), []);
    // The same date: the link decides between the lessons of the day.
    database.tasks = vec![linked(task(1, THURSDAY, PHYSICS), MATHS, THURSDAY)];
    assert_eq!(
        on(&database, THURSDAY),
        [(occurrence(MATHS, THURSDAY), vec![id(1)])]
    );
    // No due date, no lesson.
    database.tasks[0].due = None;
    assert_eq!(on(&database, THURSDAY), []);
}

/// Links to 20,000 dates: none of them is resolved. Resolving a date asks the calendar for the times of its lessons.
#[test]
fn links_to_other_dates_cost_nothing() {
    let mut database = school();
    let template = task(1, THURSDAY, PHYSICS);
    database.tasks = (0..20_000)
        .map(|days| {
            let to = date(THURSDAY).add_days(days + 1).to_string();
            linked(template.clone(), PHYSICS, &to)
        })
        .collect();
    let asked = Arc::new(AtomicUsize::new(0));
    let counter = asked.clone();
    let offset = move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
        7200
    };
    let calendar = Calendar::new(offset, Weekday::Monday);
    let resolver = Resolver::new(&database, database.timetables[0].id, &calendar).unwrap();
    let day = resolver.day(date(THURSDAY));
    assert!(asked.swap(0, Ordering::Relaxed) > 0);
    let work = lesson_work(&database, &resolver, &day);
    assert_eq!(
        work[&occurrence(PHYSICS, THURSDAY)].open_tasks.len(),
        20_000
    );
    assert_eq!(asked.load(Ordering::Relaxed), 0);
}

#[test]
fn tasks_without_a_lesson_and_tasks_of_a_subject() {
    let mut database = school();
    let mut revision = task(2, THURSDAY, PHYSICS);
    revision.kind = "study".into();
    let mut general = task(3, THURSDAY, PHYSICS);
    general.subject_id = None;
    let mut undated = task(4, THURSDAY, PHYSICS);
    undated.due = None;
    let mut deleted = task(5, THURSDAY, PHYSICS);
    deleted.meta.is_deleted = true;
    let other_day = task(6, "2026-10-23", PHYSICS);
    // The link counts more than the subject.
    let to_maths = linked(task(7, THURSDAY, PHYSICS), MATHS, THURSDAY);
    database.tasks = vec![
        task(1, THURSDAY, PHYSICS),
        revision,
        general,
        undated,
        deleted,
        other_day,
        to_maths,
    ];
    let expected = [
        (occurrence(PHYSICS, THURSDAY), vec![id(1)]),
        (occurrence(MATHS, THURSDAY), vec![id(7)]),
    ];
    assert_eq!(tasks_on(&database, THURSDAY), expected);

    // Of two lessons of a subject the first, but not a cancelled one while the other takes place.
    let second = database
        .lessons
        .iter_mut()
        .find(|item| item.id == known(MATHS.0))
        .unwrap();
    second.subject_id = known(PHYSICS.1);
    database.tasks.truncate(1);
    assert_eq!(
        tasks_on(&database, THURSDAY),
        [(occurrence(PHYSICS, THURSDAY), vec![id(1)])]
    );
    let cancel = |lesson: (&str, &str)| OverrideChange::CancelLesson {
        lesson_id: known(lesson.0),
    };
    database.overrides = vec![change(1, THURSDAY, cancel(PHYSICS))];
    assert_eq!(
        tasks_on(&database, THURSDAY),
        [(occurrence(MATHS, THURSDAY), vec![id(1)])]
    );
    database.overrides.push(change(2, THURSDAY, cancel(MATHS)));
    assert_eq!(
        tasks_on(&database, THURSDAY),
        [(occurrence(PHYSICS, THURSDAY), vec![id(1)])]
    );
}

#[test]
fn the_order_of_tasks_and_exams() {
    let mut database = school();
    let mut early = task(4, THURSDAY, PHYSICS);
    let (day, time) = (date(THURSDAY), "07:30".parse().unwrap());
    early.due = Some(TaskDue::DateTime { date: day, time });
    let mut urgent = task(3, THURSDAY, PHYSICS);
    urgent.priority = TaskPriority::Urgent;
    let mut done = task(5, THURSDAY, PHYSICS);
    done.completed_at = Millis::new(1);
    database.tasks = vec![
        task(2, THURSDAY, PHYSICS),
        done,
        task(1, THURSDAY, PHYSICS),
        urgent,
        early,
    ];
    // Physics is from 08:00 to 08:45. Without a start comes first; outside of the lesson still belongs to it.
    database.exams = vec![
        exam(1, Some("12:00")),
        exam(3, Some("08:10")),
        exam(4, None),
        exam(2, Some("08:10")),
    ];
    with_day(&database, THURSDAY, |resolver, day| {
        let work = lesson_work(&database, resolver, &day);
        assert_eq!(work.len(), 1);
        let work = &work[&occurrence(PHYSICS, THURSDAY)];
        let open: Vec<_> = work.open_tasks.iter().map(|task| task.id).collect();
        assert_eq!(open, [id(4), id(3), id(1), id(2)]);
        let done: Vec<_> = work.completed_tasks.iter().map(|task| task.id).collect();
        assert_eq!(done, [id(5)]);
        let exams: Vec<_> = work.exams.iter().map(|exam| exam.id).collect();
        assert_eq!(exams, [id(4), id(2), id(3), id(1)]);
    });
}

#[test]
fn an_exam_belongs_to_the_lesson_in_which_it_starts() {
    let mut database = school();
    let second = database
        .lessons
        .iter_mut()
        .find(|item| item.id == known(MATHS.0))
        .unwrap();
    second.subject_id = known(PHYSICS.1);
    let lesson_of = |database: &Database| {
        with_day(database, THURSDAY, |resolver, day| {
            let work = lesson_work(database, resolver, &day);
            assert_eq!(work.len(), 1);
            *work.keys().next().unwrap()
        })
    };
    let (first, second) = (occurrence(PHYSICS, THURSDAY), occurrence(MATHS, THURSDAY));
    // The second lesson is from 08:55 to 09:40; its end does not belong to it.
    let starts = [
        (None, first),
        (Some("08:55"), second),
        (Some("09:39"), second),
        (Some("09:40"), first),
    ];
    for (start, lesson) in starts {
        database.exams = vec![exam(1, start)];
        assert_eq!(lesson_of(&database), lesson, "{start:?}");
    }
    // Even a cancelled one, when no other lesson holds the start.
    let lesson_id = known(MATHS.0);
    database.overrides = vec![change(
        1,
        THURSDAY,
        OverrideChange::CancelLesson { lesson_id },
    )];
    database.exams = vec![exam(1, Some("09:00"))];
    assert_eq!(lesson_of(&database), second);
}

#[test]
fn badges_in_the_order_of_importance() {
    use LessonBadge::{Absent, Cancelled, Change, Exam, Tasks};
    let mut database = school();
    let badges = |database: &Database| {
        with_day(database, THURSDAY, |resolver, day| {
            let work = lesson_work(database, resolver, &day);
            let lesson = day
                .lessons
                .iter()
                .find(|item| item.id == occurrence(PHYSICS, THURSDAY))
                .unwrap();
            lesson_badges(lesson, work.get(&lesson.id))
        })
    };
    assert_eq!(badges(&database), []);
    let room = tabula_core::Json::parse(br#"{"room":"Z9"}"#).unwrap();
    let (lesson_id, patch) = (known(PHYSICS.0), JsonCodec::from_json(&room).unwrap());
    database.overrides = vec![change(
        1,
        THURSDAY,
        OverrideChange::ModifyLesson { lesson_id, patch },
    )];
    assert_eq!(badges(&database), [Change]);
    let mut done = task(1, THURSDAY, PHYSICS);
    done.completed_at = Millis::new(1);
    database.tasks = vec![done];
    assert_eq!(badges(&database), [Change]);
    database.tasks.push(task(2, THURSDAY, PHYSICS));
    assert_eq!(badges(&database), [Tasks, Change]);
    database.exams = vec![exam(1, None)];
    assert_eq!(badges(&database), [Exam, Tasks, Change]);

    // A mark shows only while absences are tracked, and only in its own timetable.
    let mut absence: Absence = common::database("mobile-golden/university.database.json")
        .absences
        .remove(0);
    absence.lesson_id = known(PHYSICS.0);
    absence.date = date(THURSDAY);
    absence.timetable_id = database.timetables[0].id;
    database.absences = vec![absence];
    database.settings.absence_settings_customized = Some(true);
    database.settings.absence_tracking_enabled = Some(false);
    assert_eq!(badges(&database), [Exam, Tasks, Change]);
    database.settings.absence_tracking_enabled = Some(true);
    assert_eq!(badges(&database), [Absent, Exam, Tasks, Change]);
    let own = std::mem::replace(&mut database.absences[0].timetable_id, id(9));
    assert_eq!(badges(&database), [Exam, Tasks, Change]);
    database.absences[0].timetable_id = own;

    database.overrides = vec![change(
        1,
        THURSDAY,
        OverrideChange::CancelLesson { lesson_id },
    )];
    assert_eq!(badges(&database), [Cancelled, Absent, Exam, Tasks]);
}

#[test]
fn the_timetable_to_show() {
    let mut database = school();
    let template = database.timetables.remove(0);
    let tables = [(1, 1, "A"), (2, 0, "C"), (4, 0, "B"), (3, 0, "B")];
    for (number, sort_index, name) in tables {
        let (id, name) = (id(number), name.to_owned());
        database.timetables.push(tabula_core::Timetable {
            id,
            sort_index,
            name,
            ..template.clone()
        });
    }
    let shown = |database: &Database| database.active_timetable().map(|timetable| timetable.id);
    // By place, name and ID when nothing is chosen, or something that does not exist.
    database.settings.active_timetable_id = None;
    assert_eq!(shown(&database), Some(id(3)));
    database.settings.active_timetable_id = Some(id(8));
    assert_eq!(shown(&database), Some(id(3)));
    database.settings.active_timetable_id = Some(id(1));
    assert_eq!(shown(&database), Some(id(1)));
    // An archived one is not shown, chosen or not; nor is a deleted one.
    database.timetables[0].archived_at = Millis::new(1);
    database.timetables[3].meta.is_deleted = true;
    assert_eq!(shown(&database), Some(id(4)));
    for timetable in &mut database.timetables {
        timetable.archived_at = Millis::new(1);
    }
    assert_eq!(shown(&database), None);
}
