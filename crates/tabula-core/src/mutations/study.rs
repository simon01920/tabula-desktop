// SPDX-License-Identifier: MIT OR Apache-2.0
//! The revision planner: finds free time before an exam and makes sessions of it.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::tasks::session_reminder;
use super::{EditError, Editing, clean, clean_list, no_meta};
use crate::calendar::Calendar;
use crate::model::{
    Database, Exam, Id, LocalDate, LocalTime, Record, TaskDue, TaskItem, TaskKind, TaskPriority,
    study_session_id,
};
use crate::schedule::Resolver;

/// Only so many days before an exam are planned.
const MAX_DAYS: i64 = 366;
const MAX_SESSIONS: usize = 20;

/// What the student chooses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyOptions {
    /// 1 to 20.
    pub sessions: usize,
    /// The apps offer 25, 45, 60 and 90.
    pub minutes: u16,
    pub in_free_periods: bool,
    /// From 15:00, and at least an hour after the last lesson.
    pub after_school: bool,
    /// Days without lessons, from 10:00.
    pub on_days_off: bool,
    pub latest_end: LocalTime,
}

impl Default for StudyOptions {
    fn default() -> Self {
        StudyOptions {
            sessions: 5,
            minutes: 45,
            in_free_periods: true,
            after_school: true,
            on_days_off: false,
            latest_end: LocalTime::from_minute_of_day(20 * 60).unwrap_or(LocalTime::MIDNIGHT),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudySession {
    pub date: LocalDate,
    pub start: LocalTime,
    pub end: LocalTime,
    /// `None` = the whole exam.
    pub topic: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StudyPlan {
    /// By date and time.
    pub sessions: Vec<StudySession>,
    /// Sessions that were asked for and found no place.
    pub unplaced: usize,
    /// How many sessions there is room for, at most two a day.
    pub capacity: usize,
}

/// A day before the exam, in minutes of the day.
#[derive(Clone, Debug, PartialEq, Eq)]
struct StudyDay {
    date: LocalDate,
    /// Of all timetables in use; overlapping and touching ones joined.
    lessons: Vec<Range<u16>>,
    /// Other exams, and sessions that stay.
    busy: Vec<Range<u16>>,
}

/// The free time before one exam. Finding it is the slow part, so it is done once; [`StudyPlanner::plan`] can then be
/// called for every change of the options.
#[derive(Clone, Debug, PartialEq)]
pub struct StudyPlanner {
    topics: Vec<String>,
    days: Vec<StudyDay>,
    now: (LocalDate, LocalTime),
    options: StudyOptions,
}

impl StudyPlanner {
    /// `None` when there is no such exam.
    pub fn new(
        database: &Database,
        calendar: &Calendar,
        exam_id: Id<Exam>,
        now: i64,
    ) -> Option<Self> {
        let mut exams = database.exams.iter();
        let exam = exams.find(|exam| exam.id == exam_id && !exam.is_deleted())?;
        let now = calendar.local(now);
        let topics = clean_list(&exam.topics);
        let days = study_days(database, calendar, exam, now.0);
        let mut planner = StudyPlanner {
            topics,
            days,
            now,
            options: StudyOptions::default(),
        };

        // An existing plan keeps its number and length of sessions.
        let mut open = sessions_of(database, exam_id);
        open.retain(|task| task.completed_at.is_none());
        let minutes = open.first().and_then(|task| task.duration_minutes);
        if let Some(minutes) = minutes.filter(|minutes| [25, 45, 60, 90].contains(minutes)) {
            planner.options.minutes = minutes as u16;
        }
        let capacity = planner.plan(&planner.options).capacity;
        planner.options.sessions = match open.len() {
            0 => planner.default_sessions(capacity),
            count => count.min(MAX_SESSIONS),
        };
        Some(planner)
    }

    /// What the dialog opens with.
    pub fn options(&self) -> &StudyOptions {
        &self.options
    }

    /// One session for each topic, else five, but not more than fit.
    pub fn default_sessions(&self, capacity: usize) -> usize {
        let wanted = match self.topics.len() {
            0 => StudyOptions::default().sessions,
            topics => topics,
        };
        wanted.min(capacity).clamp(1, MAX_SESSIONS)
    }

    /// Spreads the sessions over the days that have room and deals out the topics in turn. The last day with room always
    /// gets one. A day gets a second session only when every such day has one.
    pub fn plan(&self, options: &StudyOptions) -> StudyPlan {
        let minutes = options.minutes.clamp(5, 600);
        let starts = |day: &StudyDay| (day.date, self.starts(day, options, minutes));
        let days = self.days.iter().map(starts);
        let days: Vec<_> = days.filter(|(_, starts)| !starts.is_empty()).collect();
        let wanted = options.sessions.min(MAX_SESSIONS);
        let first = wanted.min(days.len());
        let twice: Vec<_> = days.iter().filter(|(_, starts)| starts.len() > 1).collect();
        let second = (wanted - first).min(twice.len());

        let mut placed: Vec<(LocalDate, u16)> = Vec::new();
        placed.extend(spread(first, days.len()).map(|index| (days[index].0, days[index].1[0])));
        placed.extend(spread(second, twice.len()).map(|index| (twice[index].0, twice[index].1[1])));
        placed.sort_unstable();
        let topics = self.topics.iter().cloned().map(Some).cycle();
        let topics = topics.chain(std::iter::repeat(None));
        let sessions: Vec<_> = placed
            .into_iter()
            .zip(topics)
            .filter_map(|((date, start), topic)| {
                Some(StudySession {
                    date,
                    start: LocalTime::from_minute_of_day(start)?,
                    end: LocalTime::from_minute_of_day(start.checked_add(minutes)?)?,
                    topic,
                })
            })
            .collect();
        StudyPlan {
            unplaced: wanted - sessions.len(),
            sessions,
            capacity: days.len() + twice.len(),
        }
    }

    /// Where a day has room, at most twice: in free periods first, then after school; or on a day off.
    fn starts(&self, day: &StudyDay, options: &StudyOptions, minutes: u16) -> Vec<u16> {
        let (today, time) = self.now;
        if day.date < today {
            return Vec::new();
        }
        // Today from now on, in steps of five minutes.
        let earliest = match day.date == today {
            true => time.minute_of_day().div_ceil(5) * 5,
            false => 0,
        };
        let latest = options.latest_end.minute_of_day();
        let mut windows = Vec::new();
        if let Some(last) = day.lessons.last() {
            if options.in_free_periods {
                let gaps = day.lessons.windows(2);
                windows.extend(gaps.map(|pair| pair[0].end..pair[1].start));
            }
            if options.after_school {
                windows.push((last.end + 60).max(15 * 60)..latest);
            }
        } else if options.on_days_off {
            windows.push(10 * 60..latest);
        }
        let start_in = |window: Range<u16>| {
            let mut start = window.start.max(earliest);
            for busy in &day.busy {
                if busy.start < start + minutes && busy.end > start {
                    start = busy.end;
                }
            }
            (start + minutes <= window.end.min(latest)).then_some(start)
        };
        windows.into_iter().filter_map(start_in).take(2).collect()
    }
}

/// `count` positions out of `length`, evenly spaced, the last one included.
fn spread(count: usize, length: usize) -> impl Iterator<Item = usize> {
    (1..=count).map(move |number| number * length / count - 1)
}

/// The days from `today` to the day before the exam.
fn study_days(
    database: &Database,
    calendar: &Calendar,
    exam: &Exam,
    today: LocalDate,
) -> Vec<StudyDay> {
    let mut busy: HashMap<LocalDate, Vec<Range<u16>>> = HashMap::new();
    for other in &database.exams {
        if other.is_deleted() || other.id == exam.id {
            continue;
        }
        if let Some(start) = other.start.map(LocalTime::minute_of_day) {
            let end = other.end.map_or(0, LocalTime::minute_of_day);
            // Without an end an exam is taken for an hour.
            let end = if end > start { end } else { start + 60 };
            busy.entry(other.date).or_default().push(start..end);
        }
    }
    for task in &database.tasks {
        let stays = task.exam_id != Some(exam.id) || task.completed_at.is_some();
        if let Some(TaskDue::DateTime { date, time }) = &task.due
            && let Some(start) = task.study_start().filter(|_| stays && !task.is_deleted())
        {
            let session = start.minute_of_day()..time.minute_of_day();
            busy.entry(*date).or_default().push(session);
        }
    }
    let resolvers = Resolver::all(database, calendar);
    let count = today.days_until(exam.date).min(MAX_DAYS);
    (1..=count)
        .rev()
        .map(|days_before| {
            let date = exam.date.add_days(-days_before);
            let lessons = resolvers
                .iter()
                .flat_map(|resolver| resolver.day(date).lessons);
            let mut times: Vec<_> = lessons
                .filter(|lesson| !lesson.is_cancelled())
                .map(|lesson| (lesson.start_time, lesson.end_time))
                .collect();
            times.sort_unstable();
            let mut lessons: Vec<Range<u16>> = Vec::new();
            for (start, end) in times {
                let (start, end) = (start.minute_of_day(), end.minute_of_day());
                match lessons.last_mut() {
                    Some(last) if start <= last.end => last.end = last.end.max(end),
                    _ => lessons.push(start..end),
                }
            }
            let mut busy = busy.remove(&date).unwrap_or_default();
            busy.sort_by_key(|busy| (busy.start, busy.end));
            StudyDay {
                date,
                lessons,
                busy,
            }
        })
        .collect()
}

/// The live revision sessions of an exam, by time; those without one last.
pub fn sessions_of(database: &Database, exam: Id<Exam>) -> Vec<TaskItem> {
    let is_session = |task: &&TaskItem| {
        !task.is_deleted() && task.kind == TaskKind::Study && task.exam_id == Some(exam)
    };
    let mut sessions: Vec<_> = database.tasks.iter().filter(is_session).cloned().collect();
    sessions.sort_by_key(|task| {
        let due = task.due.as_ref();
        let date = due.and_then(TaskDue::date);
        let time = due.and_then(TaskDue::time).unwrap_or(LocalTime::MIDNIGHT);
        (date.is_none(), date.map(|date| (date, time)), task.id)
    });
    sessions
}

/// Makes `sessions` the plan of an exam. Open sessions that are not in it are deleted, finished ones stay.
///
/// The ID of a session comes from its date and start, so the same plan made on two devices is one plan. A session that is
/// planned again keeps what the student added to it: notes, subtasks, a title written by hand, the reminder choice.
pub fn set_study_plan(
    edit: &mut Editing,
    exam_id: Id<Exam>,
    sessions: &[StudySession],
) -> Result<(), EditError> {
    edit.whole(|edit| {
        let exam = edit.get(exam_id)?;
        if let Some(timetable) = exam.timetable_id.filter(|id| edit.is_archived(Some(*id))) {
            return Err(EditError::Archived(timetable));
        }
        // Sessions in an archived timetable, which the exam once belonged to, are as fixed as finished ones.
        let is_fixed =
            |task: &TaskItem| task.completed_at.is_some() || edit.is_archived(task.timetable_id);
        let is_finished = |task: &&TaskItem| !task.is_deleted() && is_fixed(task);
        let finished: HashSet<_> = edit
            .database
            .tasks
            .iter()
            .filter(is_finished)
            .map(|task| task.id)
            .collect();
        let mut planned = Vec::new();
        for session in sessions {
            // A finished session holds its ID, even when it was moved to another time.
            let id = |attempt| study_session_id(exam_id, session.date, session.start, attempt);
            let id = (0..).map(id).find(|id| !finished.contains(id));
            planned.extend(id.map(|id| session_task(id, session, &exam)));
        }
        for task in sessions_of(&edit.database, exam_id) {
            if !finished.contains(&task.id) && !planned.iter().any(|new| new.id == task.id) {
                edit.delete(task.id)?;
            }
        }
        let topics = clean_list(&exam.topics);
        for new in planned {
            let task = match edit.get(new.id) {
                Ok(stored) => replanned(stored, new, &exam, &topics),
                Err(_) => new,
            };
            edit.put(&task)?;
        }
        Ok(())
    })
}

fn session_task(id: Id<TaskItem>, session: &StudySession, exam: &Exam) -> TaskItem {
    let minutes = i64::from(session.end.minute_of_day()) - i64::from(session.start.minute_of_day());
    TaskItem {
        id,
        meta: no_meta(),
        title: match &session.topic {
            Some(topic) => clean(topic).unwrap_or_else(|| exam.title.clone()),
            None => exam.title.clone(),
        },
        kind: TaskKind::Study,
        subject_id: exam.subject_id,
        timetable_id: exam.timetable_id,
        due: Some(TaskDue::DateTime {
            date: session.date,
            time: session.end,
        }),
        linked_lesson: None,
        priority: TaskPriority::Normal,
        notes: None,
        repeat_rule: None,
        completed_at: None,
        subtasks: Vec::new(),
        attachments: Vec::new(),
        reminder_override: Some(session_reminder(minutes, true)),
        exam_id: Some(exam.id),
        duration_minutes: Some(minutes),
        source_note: None,
        extra: Default::default(),
    }
}

fn replanned(stored: TaskItem, new: TaskItem, exam: &Exam, topics: &[String]) -> TaskItem {
    let mut task = stored.clone();
    task.due = new.due;
    task.duration_minutes = new.duration_minutes;
    if stored.title == exam.title || topics.contains(&stored.title) {
        task.title = new.title;
    }
    // The reminder at the start follows the new length.
    let usual = stored
        .duration_minutes
        .map(|minutes| session_reminder(minutes, true));
    if stored.reminder_override == usual {
        task.reminder_override = new.reminder_override;
    }
    task
}
