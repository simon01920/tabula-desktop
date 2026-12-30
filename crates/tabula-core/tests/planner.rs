// SPDX-License-Identifier: MIT OR Apache-2.0
//! Clock changes, tasks and exams.

mod common;

use common::{calendar, database};
use tabula_core::calendar::Calendar;
use tabula_core::exams::{ExamUrgency, exam_list};
use tabula_core::schedule::Resolver;
use tabula_core::sync::{HybridLogicalClock, stamp};
use tabula_core::tasks::{
    TaskGroup, TaskOrder, completed_tasks, due_next_lesson, group_tasks, next_task,
};
use tabula_core::{
    AttachmentRef, BreakKind, Database, Exam, Id, JsonCodec, LocalDate, LocalTime, Millis, Profile,
    Record, RepeatRule, SourceNote, Subtask, TaskDue, TaskItem, TaskPriority, Uuid, Weekday,
    next_task_id,
};

fn date(text: &str) -> LocalDate {
    text.parse().unwrap()
}

fn time(text: &str) -> LocalTime {
    text.parse().unwrap()
}

fn bratislava() -> Calendar {
    calendar("Europe/Bratislava", Weekday::Monday)
}

/// `"2026-10-13 10:20"` in milliseconds.
fn at(calendar: &Calendar, text: &str) -> i64 {
    let (day, clock) = text.split_once(' ').unwrap();
    calendar.instant(date(day), time(clock))
}

const META: &str = r#"{"createdAt":"000000000000000-0000000000-0000000000000000","fieldClocks":{},"isDeleted":false,"updatedAt":"000000000000000-0000000000-0000000000000000"}"#;

fn record<R: Record>(number: u8, members: &str) -> R {
    let text = format!(
        r#"{{"id":"00000000-0000-4000-8000-0000000000{number:02X}","meta":{META},{members}}}"#
    );
    R::decode(text.as_bytes()).unwrap()
}

fn task(number: u8, title: &str, due: Option<&str>) -> TaskItem {
    let members =
        r#""kind":"homework","priority":"normal","subtasks":[],"attachments":[],"title":"""#;
    let mut task: TaskItem = record(number, members);
    task.title = title.to_owned();
    task.due = due.map(|due| match due.split_once(' ') {
        Some((day, clock)) => TaskDue::DateTime {
            date: date(day),
            time: time(clock),
        },
        None => TaskDue::Date { date: date(due) },
    });
    task
}

#[test]
fn clock_changes() {
    let calendar = bratislava();
    // 02:00 to 03:00 does not exist on 29 March 2026: it moves forward by an hour.
    let gap = at(&calendar, "2026-03-29 02:30");
    assert_eq!(gap, 1_774_747_800_000);
    assert_eq!(calendar.local(gap), (date("2026-03-29"), time("03:30")));
    assert_eq!(at(&calendar, "2026-03-29 03:30"), gap);
    // 02:00 to 03:00 comes twice on 25 October 2026: the first one counts, in summer time.
    let first = at(&calendar, "2026-10-25 02:30");
    assert_eq!(first, 1_792_888_200_000);
    assert_eq!(calendar.local(first + 3_600_000).1, time("02:30"));
    assert_eq!(at(&calendar, "2026-10-25 03:00") - first, 5_400_000);
    let length = |day: &str| {
        let day = date(day);
        (calendar.start_of_day(day.add_days(1)) - calendar.start_of_day(day)) / 3_600_000
    };
    assert_eq!(
        ["2026-03-29", "2026-10-25", "2026-10-26"].map(length),
        [23, 25, 24]
    );

    // Midnight itself can be skipped, and changes can be half an hour long.
    let cuba = common::calendar("America/Havana", Weekday::Monday);
    let start = cuba.start_of_day(date("2026-03-08"));
    assert_eq!(cuba.local(start), (date("2026-03-08"), time("01:00")));
    let island = common::calendar("Australia/Lord_Howe", Weekday::Monday);
    let gap = at(&island, "2026-10-04 02:15");
    assert_eq!(island.local(gap).1, time("02:45"));

    // Seconds are cut off, before 1970 too, and the years stop at 1 and 9999.
    assert_eq!(calendar.local(-1), (date("1970-01-01"), time("00:59")));
    assert_eq!(calendar.local(i64::MIN), (LocalDate::MIN, time("00:00")));
    assert_eq!(calendar.local(i64::MAX), (LocalDate::MAX, time("23:59")));
}

/// Every half hour around both changes of the year: back and forth gives the same clock, except in the gap.
#[test]
fn instants_and_clocks_agree() {
    for (zone, skipped) in [
        ("Europe/Bratislava", 2),
        ("America/New_York", 2),
        ("Australia/Lord_Howe", 1),
        ("Asia/Kolkata", 0),
    ] {
        let calendar = calendar(zone, Weekday::Monday);
        let mut moved = 0;
        for day in 0..365 {
            let day = date("2026-01-01").add_days(day);
            for minute in (0..1440).step_by(30) {
                let clock = LocalTime::from_minute_of_day(minute).unwrap();
                let instant = calendar.instant(day, clock);
                if calendar.local(instant) != (day, clock) {
                    moved += 1;
                }
                // Never the second of two.
                assert_ne!(
                    calendar.local(instant - 3_600_000),
                    (day, clock),
                    "{zone} {day} {clock}"
                );
            }
        }
        assert_eq!(moved, skipped, "{zone}");
    }
}

#[test]
fn tasks_are_grouped_and_ordered() {
    let calendar = bratislava();
    let now = at(&calendar, "2026-10-13 10:20"); // Tuesday
    let mut tasks = vec![
        task(1, "next week", Some("2026-10-19")),
        task(2, "sunday", Some("2026-10-18")),
        task(3, "passed", Some("2026-10-13 10:19")),
        task(4, "this minute", Some("2026-10-13 10:20")),
        task(5, "all day", Some("2026-10-13")),
        task(6, "yesterday", Some("2026-10-12")),
        task(7, "tomorrow", Some("2026-10-14 08:00")),
        task(8, "someday", None),
        task(9, "newer", None),
        task(10, "done", Some("2026-10-12")),
        task(11, "done later", None),
        task(12, "deleted", Some("2026-10-13")),
        task(13, "evening", Some("2026-10-13 18:00")),
    ];
    tasks[8].due = Some(TaskDue::Unknown("later".into()));
    tasks[9].completed_at = Millis::new(1);
    tasks[10].completed_at = Millis::new(2);
    tasks[11].meta.is_deleted = true;
    tasks[4].priority = TaskPriority::Low;
    tasks[12].priority = TaskPriority::Urgent;
    let titles = |order| {
        let groups = group_tasks(&tasks, &calendar, now, order).into_iter();
        let titles = |tasks: Vec<&TaskItem>| {
            let titles: Vec<_> = tasks.iter().map(|task| task.title.as_str()).collect();
            titles.join(", ")
        };
        let named = groups.map(|(group, tasks)| (group, titles(tasks)));
        named.collect::<Vec<_>>()
    };
    let by_due = [
        (TaskGroup::Overdue, "yesterday, passed"),
        (TaskGroup::Today, "this minute, evening, all day"),
        (TaskGroup::Tomorrow, "tomorrow"),
        (TaskGroup::ThisWeek, "sunday"),
        (TaskGroup::Later, "next week"),
        (TaskGroup::NoDate, "newer, someday"),
    ];
    assert_eq!(
        titles(TaskOrder::Due),
        by_due.map(|(group, titles)| (group, titles.to_owned()))
    );
    let by_priority = titles(TaskOrder::Priority);
    assert_eq!(by_priority[1].1, "evening, this minute, all day");
    let done = completed_tasks(&tasks);
    assert_eq!(
        done.iter().map(|task| &task.title).collect::<Vec<_>>(),
        ["done later", "done"]
    );

    // With weeks from Sunday the 18th belongs to the next one.
    let calendar = common::calendar("Europe/Bratislava", Weekday::Sunday);
    let groups = group_tasks(&tasks, &calendar, now, TaskOrder::Due);
    assert!(
        groups
            .iter()
            .all(|(group, _)| *group != TaskGroup::ThisWeek)
    );
}

#[test]
fn repetition_dates() {
    let next = |rule: &str, from: &str| {
        let rule = tabula_core::Json::parse(rule.as_bytes()).unwrap();
        let rule = RepeatRule::from_json(&rule).unwrap();
        rule.next_date(date(from)).map(|date| date.to_string())
    };
    let some = |text: &str| Some(text.to_owned());
    let daily = r#"{"frequency":"daily","interval":3,"weekdays":[1]}"#;
    assert_eq!(next(daily, "2026-12-30"), some("2027-01-02"));

    // 2026-10-14 is a Wednesday; weeks run from Monday to Sunday.
    let weekly = r#"{"frequency":"weekly","interval":2,"weekdays":[1,3,7]}"#;
    assert_eq!(next(weekly, "2026-10-14"), some("2026-10-18"));
    assert_eq!(next(weekly, "2026-10-18"), some("2026-10-26"));
    let same_day = r#"{"frequency":"weekly","interval":1,"weekdays":[]}"#;
    assert_eq!(next(same_day, "2026-10-14"), some("2026-10-21"));

    let monthly = r#"{"frequency":"monthly","interval":1,"weekdays":[]}"#;
    assert_eq!(next(monthly, "2026-01-31"), some("2026-03-31"));
    assert_eq!(next(monthly, "2026-12-05"), some("2027-01-05"));
    let yearly = r#"{"frequency":"monthly","interval":12,"weekdays":[]}"#;
    assert_eq!(next(yearly, "2028-02-29"), some("2032-02-29"));

    let until = r#"{"frequency":"daily","interval":1,"weekdays":[],"until":"2026-10-15"}"#;
    assert_eq!(next(until, "2026-10-14"), some("2026-10-15"));
    assert_eq!(next(until, "2026-10-15"), None);
    for never in [
        r#"{"frequency":"yearly","interval":1,"weekdays":[]}"#,
        r#"{"frequency":"daily","interval":0,"weekdays":[]}"#,
        r#"{"frequency":"daily","interval":9223372036854775807,"weekdays":[]}"#,
        r#"{"frequency":"weekly","interval":9223372036854775807,"weekdays":[]}"#,
        r#"{"frequency":"monthly","interval":9223372036854775807,"weekdays":[]}"#,
    ] {
        assert_eq!(next(never, "2026-10-14"), None, "{never}");
    }
    assert_eq!(next(monthly, "9999-12-31"), None);
}

#[test]
fn the_successor_of_a_repeating_task() {
    let mut done = task(1, "Vocabulary", Some("2026-10-14 08:00"));
    assert_eq!(next_task(&done), None);
    let rule = tabula_core::Json::parse(br#"{"frequency":"weekly","interval":1,"weekdays":[]}"#);
    done.repeat_rule = Some(RepeatRule::from_json(&rule.unwrap()).unwrap());
    done.notes = Some("Unit 4".into());
    done.completed_at = Millis::new(5);
    done.source_note = Some(SourceNote {
        page_id: Id::new(Uuid::from_random([1; 16])),
        block_id: "b".into(),
    });
    done.extra.insert("future".into(), "x".into());
    let subtask = |number, is_deleted| {
        let members = r#""title":"part","sortIndex":3,"completedAt":4"#;
        let mut subtask: Subtask = record(number, members);
        subtask.meta.is_deleted = is_deleted;
        subtask
    };
    done.subtasks = vec![subtask(2, false), subtask(3, true)];
    done.attachments = vec![record::<AttachmentRef>(
        4,
        r#""kind":"photo","sortIndex":0"#,
    )];

    let next = next_task(&done).unwrap();
    assert_eq!(next.id, next_task_id(done.id));
    let due = (date("2026-10-21"), time("08:00"));
    assert_eq!(
        next.due,
        Some(TaskDue::DateTime {
            date: due.0,
            time: due.1
        })
    );
    assert_eq!(
        (next.title.as_str(), next.notes.as_deref()),
        ("Vocabulary", Some("Unit 4"))
    );
    assert_eq!(next.completed_at, None);
    assert_eq!(next.source_note, None);
    assert!(next.attachments.is_empty() && next.extra.is_empty());
    assert_eq!(next.subtasks.len(), 1);
    assert_eq!(
        (next.subtasks[0].sort_index, next.subtasks[0].completed_at),
        (3, None)
    );

    // Two devices make the same record, apart from the clocks they stamp it with.
    let stamped = |node| {
        let mut clock = HybridLogicalClock::new(node, tabula_core::Hlc::ZERO);
        let mut stamped = stamp(None, &next, &mut clock, 1_791_273_600_000).unwrap();
        assert!(stamped.meta.created_at > tabula_core::Hlc::ZERO);
        stamped.meta = next.meta.clone();
        stamped.subtasks[0].meta = next.subtasks[0].meta.clone();
        stamped
    };
    assert_eq!(stamped(1), stamped(2));
}

/// The lesson is taken from the timetable once and then stays a date.
#[test]
fn due_at_the_next_lesson() {
    let database = database("mobile-golden/secondary.database.json");
    let calendar = bratislava();
    let resolver = Resolver::all(&database, &calendar).remove(0);
    let now = at(&calendar, "2026-10-13 10:20");
    for subject in &database.subjects {
        let Some(found) = due_next_lesson(&resolver, &calendar, subject.id, now) else {
            continue;
        };
        assert!(found.lesson.start > now && !found.lesson.is_cancelled());
        assert_eq!(
            found.due,
            TaskDue::Date {
                date: found.lesson.date
            }
        );
        // Nothing of the subject between now and then.
        let between = resolver.lessons_between(now + 1..found.lesson.start);
        let missed = |lesson: &&tabula_core::schedule::ResolvedLesson| {
            lesson.subject.id == subject.id && lesson.start > now
        };
        assert!(between.iter().find(missed).is_none());
    }

    // The added lesson of 15 October has no recurring lesson to link to.
    let day = resolver.day(date("2026-10-15"));
    let added = day
        .lessons
        .iter()
        .find(|item| item.id.to_string().starts_with("override:"))
        .unwrap();
    let found = due_next_lesson(&resolver, &calendar, added.subject.id, added.start - 1).unwrap();
    assert_eq!((found.lesson.id, found.link), (added.id, None));
    let nobody = Id::new(Uuid::from_random([7; 16]));
    assert_eq!(due_next_lesson(&resolver, &calendar, nobody, now), None);
}

fn exam(number: u8, day: &str, start: Option<&str>) -> Exam {
    let mut exam: Exam = record(
        number,
        &format!(r#""title":"Exam {number}","kind":"written","date":"{day}","topics":[]"#),
    );
    exam.start = start.map(time);
    exam
}

#[test]
fn exams_count_down() {
    let calendar = bratislava();
    let today = date("2026-10-13");
    let mut database = Database::new(tabula_core::AppSettings::untouched());
    let days = [
        (1, "2026-10-12", ExamUrgency::Past),
        (2, "2026-10-13", ExamUrgency::Today),
        (3, "2026-10-14", ExamUrgency::Tomorrow),
        (4, "2026-10-16", ExamUrgency::Soon),
        (5, "2026-10-20", ExamUrgency::ThisWeek),
        (6, "2026-10-21", ExamUrgency::Later),
    ];
    database.exams = days
        .iter()
        .map(|(number, day, _)| exam(*number, day, None))
        .collect();
    let mut completed = exam(7, "2026-10-13", None);
    completed.completed_at = Millis::new(1);
    database.exams.push(completed);

    let list = exam_list(&database, &calendar, today);
    let next = list.next.as_ref().unwrap();
    assert_eq!(
        (next.exam.id, next.days_until, next.urgency),
        (database.exams[1].id, 0, ExamUrgency::Today)
    );
    let weeks: Vec<_> = list
        .weeks
        .iter()
        .map(|week| {
            (
                week.start.to_string(),
                week.exams
                    .iter()
                    .map(|row| (row.days_until, row.urgency))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    assert_eq!(
        weeks,
        [
            (
                "2026-10-12".to_owned(),
                vec![(1, ExamUrgency::Tomorrow), (3, ExamUrgency::Soon)]
            ),
            (
                "2026-10-19".to_owned(),
                vec![(7, ExamUrgency::ThisWeek), (8, ExamUrgency::Later)]
            ),
        ]
    );
    let history: Vec<_> = list
        .history
        .iter()
        .map(|row| (row.days_until, row.urgency))
        .collect();
    assert_eq!(history, [(0, ExamUrgency::Past), (-1, ExamUrgency::Past)]);
    assert!(list.periods.is_empty());
}

#[test]
fn exam_periods() {
    let calendar = bratislava();
    let today = date("2026-10-13");
    let mut database = Database::new(tabula_core::AppSettings::untouched());
    database.settings.profile = Profile::University;
    database.exams = vec![exam(1, "2026-11-20", None)];
    // One exam is no period.
    assert!(exam_list(&database, &calendar, today).periods.is_empty());

    // An exam with a time comes before one without on the same day.
    database.exams.push(exam(2, "2026-10-20", None));
    database.exams.push(exam(3, "2026-10-20", Some("14:00")));
    let list = exam_list(&database, &calendar, today);
    assert_eq!(list.next.as_ref().unwrap().exam.title, "Exam 3");
    assert!(list.weeks.is_empty());
    let [period] = &list.periods[..] else {
        panic!("{:?}", list.periods)
    };
    assert_eq!(
        (period.source, period.has_next, period.exams.len()),
        (None, true, 2)
    );
    assert_eq!(
        (period.range.start, period.range.end),
        (date("2026-10-20"), date("2026-11-20"))
    );

    // Other school types get none, and a stored period replaces the derived one.
    database.settings.profile = Profile::Secondary;
    assert!(exam_list(&database, &calendar, today).periods.is_empty());
    database.settings.profile = Profile::University;
    let stored =
        r#""name":"Finals","kind":"examPeriod","range":{"start":"2026-11-01","end":"2026-11-30"}"#;
    database.breaks = vec![record(9, stored)];
    let list = exam_list(&database, &calendar, today);
    let [period] = &list.periods[..] else {
        panic!("{:?}", list.periods)
    };
    assert_eq!(period.source.unwrap().name, "Finals");
    assert_eq!(
        (period.has_next, period.exams.len(), list.weeks.len()),
        (false, 1, 1)
    );
    database.breaks[0].kind = BreakKind::Holiday;
    assert_eq!(
        exam_list(&database, &calendar, today).periods[0].source,
        None
    );
}
