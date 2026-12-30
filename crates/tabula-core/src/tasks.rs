// SPDX-License-Identifier: MIT OR Apache-2.0
//! The task list: groups, order, repetition, and "due at the next lesson".

use std::cmp::{Ordering, Reverse};

use crate::calendar::Calendar;
use crate::model::{
    EntityMeta, Hlc, Id, LessonLink, LocalDate, OccurrenceId, Record, RepeatFrequency, RepeatRule,
    Subject, Subtask, TaskDue, TaskItem, Weekday, days_in_month, next_subtask_id, next_task_id,
};
use crate::schedule::{ResolvedLesson, Resolver};

/// The groups of open tasks, in the order in which they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TaskGroup {
    /// Due before today, or today at a time that has passed. Without a time a task is due all day.
    Overdue,
    Today,
    Tomorrow,
    /// Until the end of the user's week.
    ThisWeek,
    Later,
    /// Without a due date, or with one of a newer app version.
    NoDate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskOrder {
    /// By due time, then priority from high to low, title and ID.
    Due,
    /// By priority, then due time, title and ID.
    Priority,
}

/// The group of a task; `None` when it is completed or deleted.
pub fn task_group(task: &TaskItem, calendar: &Calendar, now: i64) -> Option<TaskGroup> {
    if task.is_deleted() || task.completed_at.is_some() {
        return None;
    }
    let (today, time) = calendar.local(now);
    let Some(due) = task.due.as_ref() else {
        return Some(TaskGroup::NoDate);
    };
    let Some(date) = due.date() else {
        return Some(TaskGroup::NoDate);
    };
    let last_of_week = calendar.start_of_week(today).add_days(6);
    Some(match today.days_until(date) {
        ..0 => TaskGroup::Overdue,
        0 if due.time().is_some_and(|due| due < time) => TaskGroup::Overdue,
        0 => TaskGroup::Today,
        1 => TaskGroup::Tomorrow,
        _ if date <= last_of_week => TaskGroup::ThisWeek,
        _ => TaskGroup::Later,
    })
}

/// The open tasks in their groups, without empty groups. To show one subject or kind only, pass only those tasks.
pub fn group_tasks<'t>(
    tasks: impl IntoIterator<Item = &'t TaskItem>,
    calendar: &Calendar,
    now: i64,
    order: TaskOrder,
) -> Vec<(TaskGroup, Vec<&'t TaskItem>)> {
    let grouped = |task: &'t TaskItem| Some((task_group(task, calendar, now)?, task));
    let mut tasks: Vec<_> = tasks.into_iter().filter_map(grouped).collect();
    tasks.sort_by(|(group, a), (other_group, b)| {
        let by_priority = match order {
            TaskOrder::Due => Ordering::Equal,
            TaskOrder::Priority => b.priority.cmp(&a.priority),
        };
        group
            .cmp(other_group)
            .then(by_priority)
            .then_with(|| by_due(a, b))
    });
    tasks
        .chunk_by(|(group, _), (next, _)| group == next)
        .map(|group| (group[0].0, group.iter().map(|(_, task)| *task).collect()))
        .collect()
}

/// The order [`TaskOrder::Due`].
pub(crate) fn by_due(a: &TaskItem, b: &TaskItem) -> Ordering {
    let key = |task: &TaskItem| (due_order(task), Reverse(task.priority));
    let by_name = || (&a.title, a.id).cmp(&(&b.title, b.id));
    key(a).cmp(&key(b)).then_with(by_name)
}

/// Tasks without a time come at the end of their day, those without a date at the end of all.
fn due_order(task: &TaskItem) -> (LocalDate, u16) {
    let due = task.due.as_ref();
    match due.and_then(TaskDue::date) {
        Some(date) => {
            let time = due.and_then(TaskDue::time);
            (date, time.map_or(24 * 60 - 1, |time| time.minute_of_day()))
        }
        None => (LocalDate::MAX, u16::MAX),
    }
}

/// The completed tasks, the last completed first.
pub fn completed_tasks<'t>(tasks: impl IntoIterator<Item = &'t TaskItem>) -> Vec<&'t TaskItem> {
    let is_completed = |task: &&TaskItem| !task.is_deleted() && task.completed_at.is_some();
    let mut tasks: Vec<_> = tasks.into_iter().filter(is_completed).collect();
    tasks.sort_by(|a, b| {
        let key = |task: &TaskItem| Reverse(task.completed_at);
        (key(a), &a.title, a.id).cmp(&(key(b), &b.title, b.id))
    });
    tasks
}

impl RepeatRule {
    /// The date after `date`, or `None` when the series ends there or the rule makes no sense.
    ///
    /// It depends on nothing else, least of all on when the task was completed: every device must find the same date.
    ///
    /// - Weekly: the next of `weekdays` in the week from Monday to Sunday, else the first one `interval` weeks later.
    ///   Without `weekdays` the weekday of `date` repeats.
    /// - Monthly: the same day of the month. Months without that day are skipped, so 31 January is followed by 31
    ///   March.
    pub fn next_date(&self, date: LocalDate) -> Option<LocalDate> {
        if self.interval < 1 {
            return None;
        }
        let next = match self.frequency {
            RepeatFrequency::Daily => date.checked_add_days(self.interval),
            RepeatFrequency::Weekly => self.next_in_weeks(date),
            RepeatFrequency::Monthly => self.next_in_months(date),
            RepeatFrequency::Unknown(_) => None,
        };
        next.filter(|next| self.until.is_none_or(|until| *next <= until))
    }

    fn next_in_weeks(&self, date: LocalDate) -> Option<LocalDate> {
        let today = date.weekday();
        let mut days = self.weekdays.iter().copied();
        let (day, weeks) = match days.clone().find(|day| *day > today) {
            Some(day) => (day, 0),
            None => (days.next().unwrap_or(today), self.interval),
        };
        let from_monday = weeks.checked_mul(7)?.checked_add(day.iso() - 1)?;
        date.start_of_week(Weekday::Monday)
            .checked_add_days(from_monday)
    }

    fn next_in_months(&self, date: LocalDate) -> Option<LocalDate> {
        let months = i64::from(date.year()) * 12 + i64::from(date.month()) - 1;
        // Enough for 29 February with any interval; mobile gives up at the same point.
        (1..=400)
            .map_while(|step| {
                let months = months.checked_add(self.interval.checked_mul(step)?)?;
                let year = u16::try_from(months / 12)
                    .ok()
                    .filter(|year| *year <= 9999)?;
                Some((year, (months % 12) as u8 + 1))
            })
            .find(|(year, month)| date.day() <= days_in_month(*year, *month))
            .and_then(|(year, month)| LocalDate::new(year, month, date.day()))
    }
}

/// The task that follows a completed repeating task; `None` when there is none.
///
/// Insert it with [`stamp`](crate::sync::stamp) as a new record (its `meta` is empty), and **only if no task has its ID,
/// live or deleted**: a deleted one means that the user did not want it. ID and content depend on `task` alone, so two
/// devices that complete the same task create the same successor.
///
/// Attachments, the linked lesson and the place in the notes belong to the completed task and are not copied. Subtasks
/// are, all open again.
pub fn next_task(task: &TaskItem) -> Option<TaskItem> {
    let due = task.due.as_ref()?;
    let date = task.repeat_rule.as_ref()?.next_date(due.date()?)?;
    let id = next_task_id(task.id);
    let meta = EntityMeta::created(Hlc::ZERO);
    let subtasks = task.subtasks.iter().filter(|subtask| !subtask.is_deleted());
    Some(TaskItem {
        id,
        meta: meta.clone(),
        due: Some(match due.time() {
            Some(time) => TaskDue::DateTime { date, time },
            None => TaskDue::Date { date },
        }),
        linked_lesson: None,
        completed_at: None,
        subtasks: subtasks
            .map(|subtask| Subtask {
                id: next_subtask_id(id, subtask.id),
                meta: meta.clone(),
                title: subtask.title.clone(),
                completed_at: None,
                sort_index: subtask.sort_index,
                extra: Default::default(),
            })
            .collect(),
        attachments: Vec::new(),
        source_note: None,
        extra: Default::default(),
        ..task.clone()
    })
}

/// What "due at the next lesson" means when the user chooses it. It is a fixed date from then on: later changes of the
/// timetable do not move it.
#[derive(Clone, Debug, PartialEq)]
pub struct NextLessonDue {
    pub lesson: ResolvedLesson,
    /// The date of the lesson, without a time, so that reminders come the day before.
    pub due: TaskDue,
    /// For [`TaskItem::linked_lesson`]. `None` for a lesson that was added to a single day.
    pub link: Option<LessonLink>,
}

/// The first lesson of `subject` that starts after `now` and is not cancelled, at most 120 days ahead. Lessons in which
/// it is taught as a substitute count.
pub fn due_next_lesson(
    resolver: &Resolver,
    calendar: &Calendar,
    subject: Id<Subject>,
    now: i64,
) -> Option<NextLessonDue> {
    let today = calendar.local(now).0;
    let lesson = (0..=120)
        .flat_map(|days| resolver.day(today.add_days(days)).lessons)
        .find(|item| !item.is_cancelled() && item.subject.id == subject && item.start > now)?;
    Some(NextLessonDue {
        due: TaskDue::Date { date: lesson.date },
        link: match lesson.id {
            OccurrenceId::Lesson { lesson_id, date } => Some(LessonLink { lesson_id, date }),
            OccurrenceId::Added { .. } => None,
        },
        lesson,
    })
}
