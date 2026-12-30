// SPDX-License-Identifier: MIT OR Apache-2.0
//! The second half of `tools/core-compare`: computes what the mobile Swift core computed for random databases.

mod common;
#[path = "common/edits.rs"]
mod edits;
#[path = "common/lines.rs"]
mod lines;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use lines::*;
use tabula_core::calendar::Calendar;
use tabula_core::exams::{ExamRow, ExamUrgency, exam_list};
use tabula_core::lesson_work::{lesson_badges, lesson_work};
use tabula_core::reminders::{PlanOptions, ReminderDiff, plan};
use tabula_core::schedule::{Resolver, lesson_blocks};
use tabula_core::tasks::{
    TaskGroup, TaskOrder, completed_tasks, due_next_lesson, group_tasks, next_task,
};
use tabula_core::{Database, Json, LocalDate, LocalTime, Record, TaskDue, TaskItem, Weekday};

/// The changes of the offset from UTC, as `zones.txt` has them.
type Offsets = Vec<(i64, i32)>;

#[test]
#[ignore = "needs the files of tools/core-compare/run.sh"]
fn the_mobile_core_gives_the_same_results() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/core-compare");
    let read = |name: &str| {
        fs::read_to_string(folder.join(name))
            .unwrap_or_else(|error| panic!("{name}: {error}; run tools/core-compare/run.sh first"))
    };
    let zones = read("zones.txt");
    let zones: HashMap<&str, Offsets> = zones.lines().map(zone).collect();
    let (cases, results) = (read("cases.txt"), read("swift.txt"));
    let results: Vec<&str> = results.split("## ").skip(1).collect();
    assert!(!results.is_empty());
    assert_eq!(cases.lines().count(), results.len());

    let (mut lines, mut different) = (0, 0);
    let (mut other_links, mut expected_differences) = (0, 0);
    for (case, expected) in cases.lines().zip(&results) {
        let columns: Vec<&str> = case.split(' ').collect();
        let mut expected = expected.lines();
        assert_eq!(expected.next(), Some(columns[0]));
        let computed = compute(&folder, &columns, &zones[columns[1]]);
        let (links, expected): (Vec<&str>, Vec<&str>) =
            expected.partition(|line| line.starts_with("LX|"));
        lines += expected.len();
        let line = |lines: &[&str], index: usize| lines.get(index).unwrap_or(&"(end)").to_string();
        let computed = computed.iter().map(String::as_str);
        let (own_links, computed): (Vec<&str>, Vec<&str>) =
            computed.partition(|line| line.starts_with("LX|"));
        assert_eq!(own_links.len(), links.len(), "{case}");
        other_links += links.len();
        expected_differences += links.iter().zip(&own_links).filter(|(a, b)| a != b).count();
        let length = expected.len().max(computed.len());
        if let Some(index) = (0..length).find(|index| expected.get(*index) != computed.get(*index))
        {
            different += 1;
            println!("{case}, line {index}");
            println!("  Swift: {}", line(&expected, index));
            println!("  Rust:  {}", line(&computed, index));
        }
    }
    println!(
        "{} cases, {lines} lines, {different} cases differ",
        results.len()
    );
    println!(
        "tasks with a link to another date than the due date: {other_links}, shown elsewhere than on mobile, \
        as expected: {expected_differences}"
    );
    assert_eq!(different, 0);
}

#[test]
#[ignore = "needs the files of tools/core-compare/run.sh"]
fn the_same_edits_give_the_same_databases() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/core-compare");
    let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap();
    let zones = read("zones.txt");
    let zones: HashMap<&str, Offsets> = zones.lines().map(zone).collect();
    let (cases, results) = (read("edits.txt"), read("swift-edits.txt"));
    let results: Vec<&str> = results.split("## ").skip(1).collect();
    assert!(!results.is_empty());
    assert_eq!(cases.lines().count(), results.len());

    let (mut lines, mut different) = (0, 0);
    let mut counts = edits::Counts::new();
    for (case, expected) in cases.lines().zip(&results) {
        let columns: Vec<&str> = case.split(' ').collect();
        let expected: Vec<&str> = expected.lines().collect();
        assert_eq!(expected[0], columns[0]);
        let (database, calendar, _) = open(&folder, &columns, &zones[columns[1]]);
        let script = read(&format!("{}.edits.json", columns[0]));
        let script = Json::parse(script.as_bytes()).unwrap();
        let computed = edits::run(expected[1], database, &script, &calendar, &mut counts);
        lines += computed.len();
        let expected = &expected[2..];
        let length = expected.len().max(computed.len());
        let line = |index: usize| {
            (
                expected.get(index).copied(),
                computed.get(index).map(|line| &line[..]),
            )
        };
        if let Some(index) = (0..length).find(|index| line(*index).0 != line(*index).1) {
            different += 1;
            println!("{case}, line {index}");
            // Records are long: from the first difference on.
            let (swift, rust) = line(index);
            let (swift, rust) = (swift.unwrap_or("(end)"), rust.unwrap_or("(end)"));
            let pairs = swift.chars().zip(rust.chars());
            let same = pairs.take_while(|(a, b)| a == b).count().saturating_sub(80);
            for (name, text) in [("Swift", swift), ("Rust", rust)] {
                let part: String = text.chars().skip(same).take(400).collect();
                println!("  {name}: {part}");
            }
        }
    }
    for (name, (tried, changed)) in &counts {
        println!("{name}: {tried} tried, {changed} changed something");
    }
    let total = counts
        .values()
        .fold((0, 0), |sum, count| (sum.0 + count.0, sum.1 + count.1));
    println!(
        "{} sequences, {} edits, {} changed something, {lines} lines, {different} sequences differ",
        results.len(),
        total.0,
        total.1
    );
    assert_eq!(different, 0);
}

fn zone(line: &str) -> (&str, Offsets) {
    let mut parts = line.split(' ');
    let name = parts.next().unwrap();
    let change = |part: &str| match part.split_once(':') {
        Some((instant, offset)) => (instant.parse().unwrap(), offset.parse().unwrap()),
        None => (i64::MIN, part.parse().unwrap()),
    };
    (name, parts.map(change).collect())
}

/// The database and the calendar of a case, and its numbers after the zone.
fn open(folder: &Path, columns: &[&str], offsets: &Offsets) -> (Database, Calendar, Vec<i64>) {
    let bytes = fs::read(folder.join(format!("{}.json", columns[0]))).unwrap();
    let database = Database::open(&bytes).unwrap();
    let numbers = columns[2..].iter().map(|text| text.parse().unwrap());
    let numbers: Vec<i64> = numbers.collect();
    let first_weekday = database.settings.week_start_override;
    let first_weekday = first_weekday.unwrap_or(Weekday::from_iso(numbers[0]).unwrap());
    let offsets = offsets.clone();
    let offset =
        move |seconds| offsets[offsets.partition_point(|(from, _)| *from <= seconds) - 1].1;
    (database, Calendar::new(offset, first_weekday), numbers)
}

/// The lines of one case, in the order of `CoreCompare.swift`.
fn compute(folder: &Path, columns: &[&str], offsets: &Offsets) -> Vec<String> {
    let (database, calendar, numbers) = open(folder, columns, offsets);
    let [_, now, max_notifications, max_alarms, can_ring, days] = numbers[..] else {
        panic!("{columns:?}")
    };
    let today = calendar.local(now).0;
    let start = calendar.start_of_week(today);

    let mut lines = Vec::new();
    let mut regular = database.clone();
    regular.tasks.retain(|task| !has_other_link(task));
    let resolvers = Resolver::all(&database, &calendar);
    for resolver in &resolvers {
        let id = resolver.timetable().id;
        lines.push(line("T", [col(id)]));
        for offset in 0..21 {
            lines.extend(day_lines(&resolver.day(start.add_days(offset))));
        }
        lines.extend(resolver.template_conflicts().iter().map(conflict_line));
        let lessons = (0..3).flat_map(|days| resolver.day(today.add_days(days)).lessons);
        let edges = lessons.flat_map(|lesson| [lesson.start, lesson.end]);
        let instants = std::iter::once(now).chain(edges.flat_map(|edge| [edge - 1, edge]));
        lines.extend(instants.map(|now| now_line(now, &resolver.now_and_next(now))));
        lines.extend(absence_lines(&database, id, &calendar, today));
        lines.extend(grade_lines(&database, id, today));
        let mut subjects: Vec<_> = database.subjects.iter().map(|subject| subject.id).collect();
        subjects.sort();
        for subject in subjects.into_iter().take(6) {
            let next = due_next_lesson(resolver, &calendar, subject, now);
            let lesson = next.as_ref().map(|next| &next.lesson);
            let link = next.as_ref().and_then(|next| next.link.as_ref());
            let columns = [
                col(subject),
                lesson.and_then(|lesson| col(lesson.date)),
                lesson.and_then(|lesson| col(lesson.start_time)),
                link.and_then(|link| col(link.lesson_id)),
            ];
            lines.push(line("DN", columns));
        }
        let days: Vec<_> = (0..21).map(|offset| start.add_days(offset)).collect();
        lines.extend(work_lines(&regular, resolver, &days));
        lines.extend(other_link_lines(&database, resolver, &days));
    }
    let active = database.active_timetable();
    lines.push(line("AT", [active.and_then(|timetable| col(timetable.id))]));
    let window = now..calendar.start_of_day(start.add_days(21));
    let lessons = resolvers
        .iter()
        .flat_map(|resolver| resolver.lessons_between(window.clone()));
    let blocks = lesson_blocks(&lessons.collect::<Vec<_>>()).into_iter();
    lines.extend(blocks.map(|block| line("I", [col(block.start), col(block.end)])));
    for offset in 0..3 {
        for minute in (0..1440).step_by(15) {
            let time = LocalTime::from_minute_of_day(minute).unwrap();
            let instant = calendar.instant(today.add_days(offset), time);
            lines.push(line("C", [col(instant)]));
        }
    }

    lines.extend(task_lines(&database, &calendar, now));
    lines.extend(exam_lines(&database, &calendar, now));
    let mut options = PlanOptions {
        days: days as u16,
        max_notifications: max_notifications as usize,
        max_alarms: max_alarms as usize,
        can_ring: can_ring == 1,
        ..PlanOptions::default()
    };
    let first = plan(&database, &calendar, now, &options);
    let moved = first
        .notifications
        .iter()
        .find(|reminder| reminder.is_moved);
    let later = moved.map_or(now, |reminder| reminder.fire);
    let shown = first
        .notifications
        .iter()
        .filter(|reminder| reminder.fire <= later);
    options.shown_early = shown.map(|reminder| reminder.id).collect();
    let second = plan(&database, &calendar, later, &options);
    lines.push(first.to_json().to_canonical());
    lines.push(second.to_json().to_canonical());
    let diff = ReminderDiff::between(&first.notifications, &second.notifications);
    let added: Vec<_> = diff.add.iter().map(|reminder| reminder.id).collect();
    lines.push(line(
        "RD",
        [many(&added), many(&diff.remove), many(&diff.unchanged)],
    ));
    lines
}

/// Whether the task is linked to a lesson on another date than its due date. There the crate follows DATA_MODEL §5.2 and
/// not mobile, so these tasks are compared apart.
fn has_other_link(task: &TaskItem) -> bool {
    let due = task.due.as_ref().and_then(TaskDue::date);
    let link = task.linked_lesson.as_ref();
    link.is_some_and(|link| Some(link.date) != due)
}

/// The lessons on which each task with such a link is shown.
fn other_link_lines(database: &Database, resolver: &Resolver, days: &[LocalDate]) -> Vec<String> {
    let work: Vec<_> = days
        .iter()
        .map(|date| lesson_work(database, resolver, &resolver.day(*date)))
        .collect();
    let shown = |task: &TaskItem| {
        let lessons = work.iter().flatten().filter(|(_, work)| {
            let mut tasks = work.open_tasks.iter().chain(&work.completed_tasks);
            tasks.any(|shown| shown.id == task.id)
        });
        let ids: Vec<_> = lessons.map(|(id, _)| *id).collect();
        line("LX", [col(task.id), many(&ids)])
    };
    let tasks = database.tasks.iter().filter(|task| has_other_link(task));
    tasks.map(shown).collect()
}

/// Each lesson with its work and the badge for a place that has room for one.
fn work_lines(database: &Database, resolver: &Resolver, days: &[LocalDate]) -> Vec<String> {
    let mut lines = Vec::new();
    for date in days {
        let day = resolver.day(*date);
        let work = lesson_work(database, resolver, &day);
        lines.extend(day.lessons.iter().map(|lesson| {
            let own = work.get(&lesson.id).cloned().unwrap_or_default();
            let badge = lesson_badges(lesson, work.get(&lesson.id)).first().copied();
            let columns = [
                col(lesson.id),
                task_ids(&own.open_tasks),
                task_ids(&own.completed_tasks),
                many(&own.exams.iter().map(|exam| exam.id).collect::<Vec<_>>()),
                flag(own.is_absent),
                badge.map(|badge| badge.as_str().to_owned()),
            ];
            line("LW", columns)
        }));
    }
    lines
}

fn task_ids(tasks: &[&TaskItem]) -> Column {
    many(&tasks.iter().map(|task| task.id).collect::<Vec<_>>())
}

fn task_lines(database: &Database, calendar: &Calendar, now: i64) -> Vec<String> {
    let mut lines = Vec::new();
    for (name, order) in [("due", TaskOrder::Due), ("priority", TaskOrder::Priority)] {
        for (group, tasks) in group_tasks(&database.tasks, calendar, now, order) {
            let group = match group {
                TaskGroup::Overdue => "overdue",
                TaskGroup::Today => "today",
                TaskGroup::Tomorrow => "tomorrow",
                TaskGroup::ThisWeek => "thisWeek",
                TaskGroup::Later => "later",
                TaskGroup::NoDate => "noDate",
            };
            lines.push(line("TG", [col(name), col(group), task_ids(&tasks)]));
        }
    }
    lines.push(line("TC", [task_ids(&completed_tasks(&database.tasks))]));
    let next = database.tasks.iter().filter_map(next_task);
    lines.extend(next.map(|task| task.encode()));
    lines
}

fn exam_lines(database: &Database, calendar: &Calendar, now: i64) -> Vec<String> {
    let list = exam_list(database, calendar, calendar.local(now).0);
    let text = |row: &ExamRow| {
        let urgency = match row.urgency {
            ExamUrgency::Past => "past",
            ExamUrgency::Today => "today",
            ExamUrgency::Tomorrow => "tomorrow",
            ExamUrgency::Soon => "soon",
            ExamUrgency::ThisWeek => "thisWeek",
            ExamUrgency::Later => "later",
        };
        format!("{},{},{urgency}", row.exam.id, row.days_until)
    };
    let rows = |rows: &[ExamRow]| many(&rows.iter().map(text).collect::<Vec<_>>());
    let mut lines = vec![line("EN", [list.next.as_ref().map(text)])];
    lines.extend(list.periods.iter().map(|period| {
        let id = period
            .source
            .map_or("derived".to_owned(), |source| source.id.to_string());
        let count = period.exams.len() + usize::from(period.has_next);
        let columns = [
            Some(id),
            col(period.range.start),
            col(period.range.end),
            col(count),
            rows(&period.exams),
        ];
        line("EP", columns)
    }));
    lines.extend(
        list.weeks
            .iter()
            .map(|week| line("EW", [col(week.start), rows(&week.exams)])),
    );
    lines.push(line("EH", [rows(&list.history)]));
    lines
}
