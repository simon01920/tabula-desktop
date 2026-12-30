// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which tasks and exams belong to which lesson, and what a lesson shows of them.

use std::collections::{HashMap, HashSet};

use crate::absences::AbsenceSettings;
use crate::model::{
    Database, Exam, Id, LocalTime, OccurrenceId, Record, Subject, TaskDue, TaskItem, TaskKind,
    closed_vocabulary,
};
use crate::schedule::{DaySchedule, LessonStatus, ResolvedLesson, Resolver};
use crate::tasks::by_due;

/// What belongs to one lesson.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LessonWork<'a> {
    /// By due time, then priority from high to low, title and ID, like the task list.
    pub open_tasks: Vec<&'a TaskItem>,
    /// In the same order. Shown with the lesson, but not counted in its badge.
    pub completed_tasks: Vec<&'a TaskItem>,
    /// Completed ones too. By start, title and ID; **without a start first**, unlike in the exam list.
    pub exams: Vec<&'a Exam>,
    /// Marked as missed. Always false while absences are not tracked.
    pub is_absent: bool,
}

/// The work of all lessons of one date; a lesson without any is not in the map. `day` is a date of a
/// resolver for `database`; the resolver itself is not asked again, no other date matters.
///
/// Every task and exam belongs to one lesson at most:
///
/// - A task belongs to a lesson on its due date: the one it is linked to, else the first of its subject.
/// - A link counts only if its date is the due date and its lesson is in the timetable then. A cancelled lesson still
///   is; one on a holiday is not. A merge can combine the due date of one edit with the link of another (DATA_MODEL
///   §5.2); the reminders ignore such a link too. So a task without a due date belongs to no lesson.
/// - Revision sessions belong to none: they happen beside the lessons.
/// - An exam belongs to the lesson of its subject during which it starts, else to the first one of that date.
///
/// Where several lessons qualify, one that takes place comes before a cancelled one.
pub fn lesson_work<'a>(
    database: &'a Database,
    _resolver: &Resolver,
    day: &DaySchedule,
) -> HashMap<OccurrenceId, LessonWork<'a>> {
    let date = day.date;
    let mut lessons: Vec<&ResolvedLesson> = day.lessons.iter().collect();
    lessons.sort_by_key(|item| (item.is_cancelled(), item.start_time, item.end_time, item.id));
    let ids: HashSet<OccurrenceId> = lessons.iter().map(|lesson| lesson.id).collect();
    let mut first_of: HashMap<Id<Subject>, OccurrenceId> = HashMap::new();
    for lesson in &lessons {
        first_of.entry(lesson.subject.id).or_insert(lesson.id);
    }
    let mut work: HashMap<OccurrenceId, LessonWork> = HashMap::new();

    let is_of_date = |task: &&TaskItem| {
        !task.is_deleted()
            && task.kind != TaskKind::Study
            && task.due.as_ref().and_then(TaskDue::date) == Some(date)
    };
    let mut tasks = Vec::new();
    for task in database.tasks.iter().filter(is_of_date) {
        let linked = task.linked_lesson.as_ref().map(|link| {
            let (lesson_id, date) = (link.lesson_id, link.date);
            OccurrenceId::Lesson { lesson_id, date }
        });
        // The date is part of the ID, so a link to another date is not among the lessons of this one.
        let lesson = linked
            .filter(|id| ids.contains(id))
            .or_else(|| first_of.get(&task.subject_id?).copied());
        tasks.extend(lesson.map(|lesson| (lesson, task)));
    }
    tasks.sort_by(|(_, a), (_, b)| by_due(a, b));
    for (lesson, task) in tasks {
        let work = work.entry(lesson).or_default();
        match task.completed_at {
            Some(_) => work.completed_tasks.push(task),
            None => work.open_tasks.push(task),
        }
    }

    let of_date = |exam: &&Exam| !exam.is_deleted() && exam.date == date;
    let mut exams: Vec<_> = database.exams.iter().filter(of_date).collect();
    exams.sort_by(|a, b| {
        let start = |exam: &Exam| exam.start.unwrap_or(LocalTime::MIDNIGHT);
        (start(a), &a.title, a.id).cmp(&(start(b), &b.title, b.id))
    });
    for exam in exams {
        let Some(subject) = exam.subject_id else {
            continue;
        };
        let during = exam.start.and_then(|start| {
            let mut lessons = lessons.iter();
            let found = lessons.find(|item| {
                item.subject.id == subject && item.start_time <= start && start < item.end_time
            });
            found.map(|lesson| lesson.id)
        });
        if let Some(lesson) = during.or_else(|| first_of.get(&subject).copied()) {
            work.entry(lesson).or_default().exams.push(exam);
        }
    }

    if AbsenceSettings::of(&database.settings).is_enabled {
        for record in &database.absences {
            let lesson_id = record.lesson_id;
            let id = OccurrenceId::Lesson { lesson_id, date };
            let is_of_day = record.date == date && record.timetable_id == day.timetable_id;
            if is_of_day && !record.is_deleted() && ids.contains(&id) {
                work.entry(id).or_default().is_absent = true;
            }
        }
    }
    work
}

closed_vocabulary! {
    /// What is marked on a lesson, the most important first.
    LessonBadge {
        Cancelled = "cancelled",
        /// Marked as missed.
        Absent = "absent",
        Exam = "exam",
        /// Open tasks.
        Tasks = "tasks",
        /// Added, or not as in the regular timetable.
        Change = "change",
    }
}

/// The badges of a lesson, the most important first. **Where there is room for one, show the first.** `work` is the entry
/// of [`lesson_work`], if any.
pub fn lesson_badges(lesson: &ResolvedLesson, work: Option<&LessonWork>) -> Vec<LessonBadge> {
    let has = |check: fn(&LessonWork) -> bool| work.is_some_and(check);
    let is_changed = matches!(lesson.status, LessonStatus::Modified | LessonStatus::Added);
    [
        (LessonBadge::Cancelled, lesson.is_cancelled()),
        (LessonBadge::Absent, has(|work| work.is_absent)),
        (LessonBadge::Exam, has(|work| !work.exams.is_empty())),
        (LessonBadge::Tasks, has(|work| !work.open_tasks.is_empty())),
        (LessonBadge::Change, is_changed),
    ]
    .into_iter()
    .filter_map(|(badge, is_shown)| is_shown.then_some(badge))
    .collect()
}
