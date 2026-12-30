// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tasks: create, edit, complete, delete.

use super::{EditError, Editing, Problem, clean, clean_option, no_meta, take_changes};
use crate::model::{
    AttachmentRef, FollowUpOverride, Id, LessonLink, LocalDate, LocalTime, Millis, Record,
    ReminderOffset, ReminderOverride, RepeatFrequency, RepeatRule, SourceNote, Subject, Subtask,
    TaskDue, TaskItem, TaskKind, TaskPriority, Timetable,
};
use crate::schedule::Resolver;
use crate::tasks::{due_next_lesson, next_task};

/// The most subtasks, and the most attachments, that a form can give a task. Saving is slow with very many.
pub const MAX_PARTS: usize = 1000;

/// When a task is due, as the user chooses it.
#[derive(Clone, Debug, PartialEq)]
pub enum DueChoice {
    None,
    Date(LocalDate),
    DateTime(LocalDate, LocalTime),
    /// At a lesson: due on its date and linked to it.
    Lesson(LessonLink),
    /// At the next lesson of the subject. Found once, when the task is saved; from then on it is a date.
    NextLesson,
    /// A kind of a newer app version. Only [`TaskForm::of`] gives it, and it is kept when it stays.
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SubtaskForm {
    pub id: Id<Subtask>,
    /// One without text is left out.
    pub title: String,
    pub is_done: bool,
}

/// Everything a task form shows. For an existing task, keep the form as it was opened for [`save_task`].
#[derive(Clone, Debug, PartialEq)]
pub struct TaskForm {
    pub title: String,
    pub kind: TaskKind,
    pub subject_id: Option<Id<Subject>>,
    pub timetable_id: Option<Id<Timetable>>,
    pub due: DueChoice,
    pub priority: TaskPriority,
    pub notes: Option<String>,
    /// In the order shown.
    pub subtasks: Vec<SubtaskForm>,
    /// Weekdays count for weekly repetition only.
    pub repeat: Option<RepeatRule>,
    /// The choice for this task alone; `None` = as the rules say. For revision sessions see [`session_reminder`].
    pub reminder: Option<ReminderOverride>,
    /// Their metadata is ignored.
    pub attachments: Vec<AttachmentRef>,
    /// Where in the notes the task was written.
    pub source_note: Option<SourceNote>,
}

impl TaskForm {
    /// The form of a new task as the quick entry opens it: with a subject homework, due at the next lesson if there is
    /// one; without a subject a to-do; else due tomorrow.
    pub fn new(subject: Option<&Subject>, has_next_lesson: bool, today: LocalDate) -> Self {
        TaskForm {
            title: String::new(),
            kind: match subject {
                Some(_) => TaskKind::Homework,
                None => TaskKind::Todo,
            },
            subject_id: subject.map(|subject| subject.id),
            timetable_id: subject.map(|subject| subject.timetable_id),
            due: match subject {
                Some(_) if has_next_lesson => DueChoice::NextLesson,
                _ => DueChoice::Date(today.add_days(1)),
            },
            priority: TaskPriority::Normal,
            notes: None,
            subtasks: Vec::new(),
            repeat: None,
            reminder: None,
            attachments: Vec::new(),
            source_note: None,
        }
    }

    /// The form of an existing task.
    ///
    /// A link to another date than the due date is not shown, because every reader ignores it (DATA_MODEL §5.2).
    pub fn of(task: &TaskItem) -> Self {
        let mut subtasks: Vec<_> = task
            .subtasks
            .iter()
            .filter(|item| !item.is_deleted())
            .collect();
        subtasks.sort_by_key(|item| (item.sort_index, item.id));
        let live = task.attachments.iter().filter(|item| !item.is_deleted());
        let mut attachments: Vec<_> = live.cloned().collect();
        attachments.sort_by_key(|item| (item.sort_index, item.id));
        TaskForm {
            title: task.title.clone(),
            kind: task.kind.clone(),
            subject_id: task.subject_id,
            timetable_id: task.timetable_id,
            due: match (&task.due, &task.linked_lesson) {
                (None, _) => DueChoice::None,
                (Some(TaskDue::Date { date }), Some(link)) if link.date == *date => {
                    DueChoice::Lesson(link.clone())
                }
                (Some(TaskDue::Date { date }), _) => DueChoice::Date(*date),
                (Some(TaskDue::DateTime { date, time }), _) => DueChoice::DateTime(*date, *time),
                (Some(TaskDue::Unknown(_)), _) => DueChoice::Unknown,
            },
            priority: task.priority,
            notes: task.notes.clone(),
            subtasks: subtasks
                .into_iter()
                .map(|item| SubtaskForm {
                    id: item.id,
                    title: item.title.clone(),
                    is_done: item.completed_at.is_some(),
                })
                .collect(),
            repeat: task.repeat_rule.clone(),
            reminder: task.reminder_override.clone(),
            attachments,
            source_note: task.source_note.clone(),
        }
    }
}

/// The reminder of a revision session: when it starts, or none.
pub fn session_reminder(minutes: i64, is_on: bool) -> ReminderOverride {
    if is_on {
        ReminderOverride {
            is_enabled: true,
            offsets: Some(vec![ReminderOffset::MinutesBefore { minutes }]),
            tier: Some(crate::model::DeliveryTier::Standard),
            follow_up: FollowUpOverride::None,
        }
    } else {
        ReminderOverride {
            is_enabled: false,
            offsets: None,
            tier: None,
            follow_up: FollowUpOverride::Inherit,
        }
    }
}

/// Creates a task (`opened` is `None`) or saves the form of an existing one.
///
/// Of an existing task only what differs between `opened` and `form` is written. So a completion or another change that
/// came in while the form was open stays. The form never completes a task: use [`complete_task`].
pub fn save_task(
    edit: &mut Editing,
    id: Id<TaskItem>,
    opened: Option<&TaskForm>,
    form: &TaskForm,
) -> Result<(), EditError> {
    let mut problems = Vec::new();
    let title = clean(&form.title);
    if title.is_none() {
        problems.push(Problem::TitleMissing);
    }
    // What stays as it was is not looked up again.
    let is_due_new = opened.is_none_or(|opened| opened.due != form.due);
    let (due, linked_lesson) = match &form.due {
        DueChoice::None => (None, None),
        DueChoice::Date(date) => (Some(TaskDue::Date { date: *date }), None),
        DueChoice::DateTime(date, time) => {
            let (date, time) = (*date, *time);
            (Some(TaskDue::DateTime { date, time }), None)
        }
        DueChoice::Lesson(link) => {
            if form.subject_id.is_none() {
                problems.push(Problem::NextLessonNeedsSubject);
            }
            let due = TaskDue::Date { date: link.date };
            (Some(due), Some(link.clone()))
        }
        DueChoice::NextLesson => match next_lesson(edit, form.subject_id) {
            Ok((due, link)) => (Some(due), link),
            Err(problem) => {
                problems.push(problem);
                (None, None)
            }
        },
        DueChoice::Unknown => (None, None),
    };
    let repeats = form.repeat.as_ref();
    let repeats = repeats.filter(|rule| !matches!(rule.frequency, RepeatFrequency::Unknown(_)));
    if let Some(rule) = repeats {
        let due_date = due.as_ref().and_then(TaskDue::date);
        if matches!(form.due, DueChoice::None | DueChoice::Unknown) {
            problems.push(Problem::RepeatNeedsDue);
        } else if let (Some(until), Some(due)) = (rule.until, due_date)
            && until < due
        {
            problems.push(Problem::UntilBeforeDue);
        }
    }
    // A task that has more already, from a file, can still be edited.
    let is_too_many =
        |form: usize, opened: Option<usize>| form > opened.unwrap_or(0).max(MAX_PARTS);
    if is_too_many(
        form.subtasks.len(),
        opened.map(|opened| opened.subtasks.len()),
    ) || is_too_many(
        form.attachments.len(),
        opened.map(|opened| opened.attachments.len()),
    ) {
        problems.push(Problem::TooManyParts);
    }
    let Some(title) = title.filter(|_| problems.is_empty()) else {
        return Err(EditError::Invalid(problems));
    };

    let new = TaskItem {
        id,
        meta: no_meta(),
        title: String::new(),
        kind: TaskKind::Todo,
        subject_id: None,
        timetable_id: None,
        due: None,
        linked_lesson: None,
        priority: TaskPriority::Normal,
        notes: None,
        repeat_rule: None,
        completed_at: None,
        subtasks: Vec::new(),
        attachments: Vec::new(),
        reminder_override: None,
        exam_id: None,
        duration_minutes: None,
        source_note: None,
        extra: Default::default(),
    };
    let mut task = edit.target(id, opened.is_none(), new)?;
    take_changes!(form, opened => task {
        title: title,
        kind: form.kind.clone(),
        subject_id: form.subject_id,
        timetable_id: form.timetable_id,
        priority: form.priority,
        notes: clean_option(&form.notes),
        source_note: form.source_note.clone(),
    });
    if is_due_new && form.due != DueChoice::Unknown {
        (task.due, task.linked_lesson) = (due, linked_lesson);
    }
    if opened.is_none_or(|opened| opened.repeat != form.repeat) {
        task.repeat_rule = form.repeat.clone().map(|rule| RepeatRule {
            interval: rule.interval.clamp(1, 99),
            weekdays: match rule.frequency {
                RepeatFrequency::Weekly => rule.weekdays,
                _ => Default::default(),
            },
            ..rule
        });
    }
    if opened.is_none_or(|opened| opened.reminder != form.reminder) {
        task.reminder_override = form.reminder.clone();
    }
    let now = Millis::new(edit.now);
    save_subtasks(
        &mut task,
        opened.map(|opened| &opened.subtasks[..]),
        &form.subtasks,
        now,
    );
    save_attachments(
        &mut task,
        opened.map(|opened| &opened.attachments[..]),
        &form.attachments,
    );
    edit.put(&task)
}

fn next_lesson(
    edit: &Editing,
    subject: Option<Id<Subject>>,
) -> Result<(TaskDue, Option<LessonLink>), Problem> {
    let subject = subject.ok_or(Problem::NextLessonNeedsSubject)?;
    let missing = Problem::NextLessonNotFound;
    let timetable = edit.get(subject).map_err(|_| missing)?.timetable_id;
    let resolver = Resolver::new(&edit.database, timetable, edit.calendar).ok_or(missing)?;
    let found = due_next_lesson(&resolver, edit.calendar, subject, edit.now).ok_or(missing)?;
    Ok((found.due, found.link))
}

/// Writes the subtasks that the user changed. Those that came in while the form was open stay.
fn save_subtasks(
    task: &mut TaskItem,
    opened: Option<&[SubtaskForm]>,
    form: &[SubtaskForm],
    now: Option<Millis>,
) {
    let opened = opened.unwrap_or_default();
    if opened == form {
        return;
    }
    let find = |items: &[SubtaskForm], id| items.iter().find(|item| item.id == id).cloned();
    let form: Vec<_> = form
        .iter()
        .filter_map(|item| Some((item, clean(&item.title)?)))
        .collect();
    for subtask in &mut task.subtasks {
        let was_shown = find(opened, subtask.id).is_some();
        if was_shown && !form.iter().any(|(item, _)| item.id == subtask.id) {
            subtask.meta.is_deleted = true;
        }
    }
    let ids = |items: &mut dyn Iterator<Item = Id<Subtask>>| items.collect::<Vec<_>>();
    let is_reordered = ids(&mut opened.iter().map(|item| item.id))
        != ids(&mut form.iter().map(|(item, _)| item.id));
    for (position, (item, title)) in form.into_iter().enumerate() {
        let before = find(opened, item.id);
        let stored = task.subtasks.iter_mut().find(|other| other.id == item.id);
        let sort_index = position as i64;
        let Some(stored) = stored else {
            task.subtasks.push(Subtask {
                id: item.id,
                meta: no_meta(),
                title,
                completed_at: now.filter(|_| item.is_done),
                sort_index,
                extra: Default::default(),
            });
            continue;
        };
        if before
            .as_ref()
            .is_none_or(|before| before.title != item.title)
        {
            stored.title = title;
        }
        if before.is_none_or(|before| before.is_done != item.is_done) {
            stored.completed_at = now.filter(|_| item.is_done);
        }
        if is_reordered {
            stored.sort_index = sort_index;
        }
    }
}

fn save_attachments(task: &mut TaskItem, opened: Option<&[AttachmentRef]>, form: &[AttachmentRef]) {
    let opened = opened.unwrap_or_default();
    for stored in &mut task.attachments {
        let is_in = |items: &[AttachmentRef]| items.iter().any(|item| item.id == stored.id);
        if is_in(opened) && !is_in(form) {
            stored.meta.is_deleted = true;
        }
    }
    for item in form {
        if opened.contains(item) {
            continue;
        }
        match task
            .attachments
            .iter_mut()
            .find(|other| other.id == item.id)
        {
            Some(stored) => {
                *stored = AttachmentRef {
                    meta: stored.meta.clone(),
                    extra: stored.extra.clone(),
                    ..item.clone()
                };
            }
            None => task.attachments.push(AttachmentRef {
                meta: no_meta(),
                ..item.clone()
            }),
        }
    }
}

/// Marks a task as done now. A repeating one gets its next task in the same change, unless there is or was one already. An
/// undo opens the task again and leaves the next one: a deleted next task would end the series.
pub fn complete_task(edit: &mut Editing, id: Id<TaskItem>) -> Result<(), EditError> {
    edit.whole(|edit| {
        let task = edit.get(id)?;
        if task.completed_at.is_some() {
            return Ok(());
        }
        edit.put(&TaskItem {
            completed_at: Millis::new(edit.now),
            ..task.clone()
        })?;
        if let Some(next) = next_task(&task)
            && !edit.database.tasks.iter().any(|other| other.id == next.id)
        {
            edit.lasting.insert(next.id.uuid());
            edit.put(&next)?;
        }
        Ok(())
    })
}

/// Opens a completed task again. The next task of a repeating one stays.
pub fn reopen_task(edit: &mut Editing, id: Id<TaskItem>) -> Result<(), EditError> {
    let mut task = edit.get(id)?;
    task.completed_at = None;
    edit.put(&task)
}

/// Ticks a subtask or opens it again.
pub fn set_subtask_done(
    edit: &mut Editing,
    id: Id<TaskItem>,
    subtask: Id<Subtask>,
    is_done: bool,
) -> Result<(), EditError> {
    let now = Millis::new(edit.now);
    let mut task = edit.get(id)?;
    let mut subtasks = task.subtasks.iter_mut();
    let found = subtasks.find(|item| item.id == subtask && !item.is_deleted());
    let Some(found) = found else {
        // Named by its task: subtasks are no records of their own.
        return Err(EditError::not_found(id));
    };
    if found.completed_at.is_some() != is_done {
        found.completed_at = now.filter(|_| is_done);
    }
    edit.put(&task)
}

/// Deletes a task. [`Editing::restore`] brings it back with its subtasks and links.
pub fn delete_task(edit: &mut Editing, id: Id<TaskItem>) -> Result<(), EditError> {
    edit.get(id)?;
    edit.delete(id)
}
