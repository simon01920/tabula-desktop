// SPDX-License-Identifier: AGPL-3.0-only
//! From records to answers. Pure: the database, the calendar and the instant are passed in.

use std::collections::BTreeSet;
use std::ops::Range;

use tabula_core::absences::{AbsenceSettings, AbsenceState, absence_summary};
use tabula_core::calendar::Calendar;
use tabula_core::credits::{credit_totals, weighted_average};
use tabula_core::exams::{ExamRow, ExamUrgency, exam_list};
use tabula_core::grades::{GradePeriod, grade_summary};
use tabula_core::lesson_work::{LessonBadge, LessonWork, lesson_badges, lesson_work};
use tabula_core::schedule::{DaySchedule, NowState, ResolvedLesson, Resolver};
use tabula_core::tasks::{TaskGroup, TaskOrder, completed_tasks, group_tasks, task_group};
use tabula_core::{
    BellSchedule, Database, DayKey, Id, LocalDate, PeriodKind, Record, Subject, SubjectSymbol,
    TaskItem, Timetable,
};
use tabula_store::SearchResults;

use super::{CommandError, ErrorCode, types::*};

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

fn live<R: Record>(records: &[R]) -> impl Iterator<Item = &R> {
    records.iter().filter(|record| !record.is_deleted())
}

fn invalid(message: &'static str) -> CommandError {
    CommandError::new(ErrorCode::InvalidArgument, message)
}

fn parse_date(text: &str) -> Result<LocalDate, CommandError> {
    text.parse()
        .map_err(|_| invalid("A date has the form yyyy-MM-dd."))
}

fn timetable_or_active<'a>(
    data: &'a Database,
    id: Option<&str>,
) -> Result<Option<&'a Timetable>, CommandError> {
    let Some(id) = id else {
        return Ok(data.active_timetable());
    };
    live(&data.timetables)
        .find(|timetable| timetable.id.to_string() == id)
        .map(Some)
        .ok_or_else(|| CommandError::new(ErrorCode::NotFound, "There is no such timetable."))
}

fn subject_view(subject: &Subject) -> SubjectView {
    let (emoji, symbol) = match &subject.symbol {
        Some(SubjectSymbol::Emoji { value }) => (Some(value.clone()), None),
        Some(SubjectSymbol::SystemImage { value }) => (None, Some(value.clone())),
        None => (None, None),
    };
    SubjectView {
        id: subject.id.to_string(),
        name: subject.name.clone(),
        short_name: subject.short_name.clone(),
        color: subject.color.to_string(),
        emoji,
        symbol,
    }
}

pub fn subject_of(data: &Database, id: Option<Id<Subject>>) -> Option<SubjectView> {
    let id = id?;
    live(&data.subjects)
        .find(|subject| subject.id == id)
        .map(subject_view)
}

pub fn task_view(data: &Database, calendar: &Calendar, now: i64, task: &TaskItem) -> TaskView {
    let subtasks: Vec<_> = live(&task.subtasks).collect();
    let done = subtasks.iter().filter(|item| item.completed_at.is_some());
    let due = task.due.as_ref();
    TaskView {
        id: task.id.to_string(),
        title: task.title.clone(),
        kind: task.kind.as_str().to_owned(),
        priority: task.priority.as_str().to_owned(),
        subject: subject_of(data, task.subject_id),
        due_date: due.and_then(|due| due.date()).map(|date| date.to_string()),
        due_time: due.and_then(|due| due.time()).map(|time| time.to_string()),
        study_start: task.study_start().map(|time| time.to_string()),
        completed_at: task.completed_at.map(|at| at.get()),
        group: task_group(task, calendar, now).map(group),
        subtasks_done: count(done.count()),
        subtasks_total: count(subtasks.len()),
        repeats: task.repeat_rule.is_some(),
        notes: task.notes.clone(),
    }
}

fn group(group: TaskGroup) -> Group {
    match group {
        TaskGroup::Overdue => Group::Overdue,
        TaskGroup::Today => Group::Today,
        TaskGroup::Tomorrow => Group::Tomorrow,
        TaskGroup::ThisWeek => Group::ThisWeek,
        TaskGroup::Later => Group::Later,
        TaskGroup::NoDate => Group::NoDate,
    }
}

fn exam_view(data: &Database, row: &ExamRow) -> ExamView {
    let exam = row.exam;
    ExamView {
        id: exam.id.to_string(),
        title: exam.title.clone(),
        kind: exam.kind.as_str().to_owned(),
        subject: subject_of(data, exam.subject_id),
        date: exam.date.to_string(),
        start_time: exam.start.map(|time| time.to_string()),
        end_time: exam.end.map(|time| time.to_string()),
        room: exam.room.clone(),
        building: exam.building.clone(),
        topics: exam.topics.clone(),
        days_until: row.days_until,
        urgency: match row.urgency {
            ExamUrgency::Past => Urgency::Past,
            ExamUrgency::Today => Urgency::Today,
            ExamUrgency::Tomorrow => Urgency::Tomorrow,
            ExamUrgency::Soon => Urgency::Soon,
            ExamUrgency::ThisWeek => Urgency::ThisWeek,
            ExamUrgency::Later => Urgency::Later,
        },
        completed: exam.completed_at.is_some(),
    }
}

fn lesson_item(lesson: &ResolvedLesson, work: Option<&LessonWork>) -> LessonView {
    let open = work.map_or(0, |work| work.open_tasks.len());
    let badges = lesson_badges(lesson, work)
        .into_iter()
        .map(|badge| match badge {
            LessonBadge::Cancelled => Badge::Cancelled,
            LessonBadge::Absent => Badge::Absent,
            LessonBadge::Exam => Badge::Exam,
            LessonBadge::Tasks => Badge::Tasks,
            LessonBadge::Change => Badge::Change,
        })
        .collect();
    let status = lesson.status.as_str();
    let periods = lesson.periods.as_ref();
    let subject = &lesson.subject;
    let (emoji, symbol) = match &subject.symbol {
        Some(SubjectSymbol::Emoji { value }) => (Some(value.clone()), None),
        Some(SubjectSymbol::SystemImage { value }) => (None, Some(value.clone())),
        None => (None, None),
    };
    LessonView {
        id: lesson.id.to_string(),
        timetable_id: lesson.timetable_id.to_string(),
        date: lesson.date.to_string(),
        start_time: lesson.start_time.to_string(),
        end_time: lesson.end_time.to_string(),
        start: lesson.start,
        end: lesson.end,
        subject: SubjectView {
            id: subject.id.to_string(),
            name: subject.name.clone(),
            short_name: subject.short_name.clone(),
            color: subject.color.to_string(),
            emoji,
            symbol,
        },
        room: lesson.room.clone(),
        building: lesson.building.clone(),
        teacher: lesson.teacher.clone(),
        lesson_type: lesson
            .lesson_type
            .as_ref()
            .map(|kind| kind.as_str().to_owned()),
        status: status.to_owned(),
        changes: lesson
            .changes
            .iter()
            .map(|change| change.as_str().to_owned())
            .collect(),
        period_id: periods.map(|periods| periods.id.to_string()),
        period_number: periods.and_then(|periods| periods.number).map(count),
        period_label: periods.and_then(|periods| periods.label.clone()),
        span: periods.map_or(1, |periods| count(periods.span)),
        badges,
        open_tasks: count(open),
    }
}

fn lesson_items(data: &Database, resolver: &Resolver, day: &DaySchedule) -> Vec<LessonView> {
    let work = lesson_work(data, resolver, day);
    day.lessons
        .iter()
        .map(|lesson| lesson_item(lesson, work.get(&lesson.id)))
        .collect()
}

/// The view of one lesson needs the others of its date: a task is shown on only one of them.
fn lesson_in_day(data: &Database, resolver: &Resolver, lesson: &ResolvedLesson) -> LessonView {
    let work = lesson_work(data, resolver, &resolver.day(lesson.date));
    lesson_item(lesson, work.get(&lesson.id))
}

fn holiday_name(data: &Database, day: &DaySchedule) -> Option<String> {
    let id = day.active_break?;
    live(&data.breaks)
        .find(|item| item.id == id)
        .map(|item| item.name.clone())
}

fn rotation(day: &DaySchedule) -> Option<RotationView> {
    let (kind, index) = match (day.cycle_week, &day.day_key) {
        (Some(week), _) => (RotationKind::Week, week),
        (None, Some(DayKey::CycleDay { index })) => (RotationKind::Day, *index),
        _ => return None,
    };
    Some(RotationView {
        kind,
        index,
        label: day.cycle_label.clone(),
    })
}

/// The tasks without those of archived timetables, which belong to earlier years.
fn tasks_in_use(data: &Database) -> impl Iterator<Item = &TaskItem> {
    let archived = data.archived_timetables();
    data.tasks
        .iter()
        .filter(move |task| task.timetable_id.is_none_or(|id| !archived.contains(&id)))
}

pub fn today_view(data: &Database, calendar: &Calendar, now: i64) -> Today {
    let date = calendar.local(now).0;
    let due = group_tasks(tasks_in_use(data), calendar, now, TaskOrder::Due);
    let in_group = |wanted| {
        due.iter()
            .find(|(group, _)| *group == wanted)
            .map_or(&[][..], |(_, tasks)| tasks)
    };
    let next_exam = exam_list(data, calendar, date).next;
    let mut today = Today {
        now,
        date: date.to_string(),
        is_evening: calendar.local(now).1.minute_of_day() >= 20 * 60,
        state: TodayState::NoTimetable,
        holiday_name: None,
        rotation: None,
        current: None,
        remaining_ms: None,
        progress: None,
        next: None,
        until_next_ms: None,
        rest_of_today: Vec::new(),
        tasks_due_today: in_group(TaskGroup::Today)
            .iter()
            .map(|task| task_view(data, calendar, now, task))
            .collect(),
        overdue_count: count(in_group(TaskGroup::Overdue).len()),
        next_exam: next_exam.as_ref().map(|row| exam_view(data, row)),
    };
    let resolver = data
        .active_timetable()
        .and_then(|timetable| Resolver::new(data, timetable.id, calendar));
    let Some(resolver) = resolver else {
        return today;
    };

    let day = resolver.day(date);
    let found = resolver.now_and_next(now);
    today.state = match found.state {
        NowState::BeforeFirstLesson => TodayState::BeforeSchool,
        NowState::InLesson => TodayState::InLesson,
        NowState::BetweenLessons => TodayState::Break,
        NowState::AfterLastLesson => TodayState::AfterSchool,
        NowState::NoLessonsToday => TodayState::DayOff,
        NowState::InBreak(_) => TodayState::Holiday,
    };
    today.holiday_name = holiday_name(data, &day);
    today.rotation = rotation(&day);
    today.progress = found.current.as_ref().map(|lesson| {
        ((now - lesson.start) as f64 / (lesson.end - lesson.start).max(1) as f64).clamp(0.0, 1.0)
    });
    today.remaining_ms = found.remaining;
    today.until_next_ms = found.until_next;
    let current_id = found.current.as_ref().map(|lesson| lesson.id);
    today.current = found
        .current
        .map(|lesson| lesson_in_day(data, &resolver, &lesson));
    today.next = found
        .next
        .map(|lesson| lesson_in_day(data, &resolver, &lesson));
    let work = lesson_work(data, &resolver, &day);
    today.rest_of_today = day
        .lessons
        .iter()
        .filter(|lesson| lesson.end > now && Some(lesson.id) != current_id)
        .map(|lesson| lesson_item(lesson, work.get(&lesson.id)))
        .collect();
    today
}

/// The periods of a bell schedule in the order of the day.
fn periods(data: &Database, id: Option<Id<BellSchedule>>) -> Vec<PeriodView> {
    let Some(schedule) = live(&data.bell_schedules).find(|item| Some(item.id) == id) else {
        return Vec::new();
    };
    let mut sorted: Vec<_> = schedule.periods.iter().collect();
    sorted.sort_by_key(|period| (period.start, period.end, period.id));
    let mut lessons = 0;
    sorted
        .into_iter()
        .map(|period| {
            let is_lesson = period.kind == PeriodKind::Lesson;
            lessons += u32::from(is_lesson);
            PeriodView {
                id: period.id.to_string(),
                number: is_lesson.then_some(lessons),
                label: period.label.clone(),
                start_time: period.start.to_string(),
                end_time: period.end.to_string(),
                kind: period.kind.as_str().to_owned(),
            }
        })
        .collect()
}

fn timetable_ref(data: &Database, timetable: &Timetable) -> TimetableRef {
    TimetableRef {
        id: timetable.id.to_string(),
        name: timetable.name.clone(),
        emoji: timetable.emoji.clone(),
        is_active: data
            .active_timetable()
            .is_some_and(|active| active.id == timetable.id),
        is_archived: timetable.archived_at.is_some(),
        school: timetable.school.clone(),
        is_from_school: tabula_school::sync::is_derived(timetable.id.uuid()),
        lesson_count: count(
            live(&data.lessons)
                .filter(|lesson| lesson.timetable_id == timetable.id)
                .count(),
        ),
    }
}

pub fn week_view(
    data: &Database,
    calendar: &Calendar,
    now: i64,
    date: Option<&str>,
    timetable_id: Option<&str>,
) -> Result<WeekAnswer, CommandError> {
    let today = calendar.local(now).0;
    let date = date.map(parse_date).transpose()?.unwrap_or(today);
    let found = timetable_or_active(data, timetable_id)?;
    let Some((timetable, resolver)) =
        found.and_then(|timetable| Some((timetable, Resolver::new(data, timetable.id, calendar)?)))
    else {
        return Ok(WeekAnswer { week: None });
    };

    let start = calendar.start_of_week(date);
    let schedules: Vec<_> = (0..7)
        .filter_map(|offset| start.checked_add_days(offset))
        .map(|date| resolver.day(date))
        .collect();
    let week_rotation = schedules
        .iter()
        .filter_map(rotation)
        .find(|rotation| rotation.kind == RotationKind::Week);
    let days = schedules
        .iter()
        .filter(|day| {
            timetable.enabled_days.contains(&day.date.weekday()) || !day.lessons.is_empty()
        })
        .map(|day| DayView {
            date: day.date.to_string(),
            weekday: day.date.weekday().iso() as u32,
            is_today: day.date == today,
            is_school_day: day.is_school_day,
            is_cancelled: day.cancelled_by.is_some(),
            holiday_name: holiday_name(data, day),
            rotation: rotation(day),
            periods: periods(data, day.bell_schedule_id),
            lessons: lesson_items(data, &resolver, day),
        })
        .collect();
    let current = resolver.now_and_next(now).current;
    let current_lesson_id = current
        .filter(|lesson| start <= lesson.date && lesson.date <= start.add_days(6))
        .map(|lesson| lesson.id.to_string());
    let default_bells = match &timetable.time_structure {
        tabula_core::TimeStructure::BellSchedule { default_id, .. } => Some(*default_id),
        tabula_core::TimeStructure::FreeForm { .. } => None,
    };
    Ok(WeekAnswer {
        week: Some(WeekView {
            timetable: timetable_ref(data, timetable),
            week_start: start.to_string(),
            rotation: week_rotation,
            periods: periods(data, default_bells),
            days,
            current_lesson_id,
        }),
    })
}

pub fn lesson_view(
    data: &Database,
    calendar: &Calendar,
    now: i64,
    occurrence_id: &str,
    date: &str,
    timetable_id: Option<&str>,
) -> Result<LessonDetail, CommandError> {
    let date = parse_date(date)?;
    let missing = || CommandError::new(ErrorCode::NotFound, "There is no such lesson.");
    let resolver = timetable_or_active(data, timetable_id)?
        .and_then(|timetable| Resolver::new(data, timetable.id, calendar))
        .ok_or_else(missing)?;
    let day = resolver.day(date);
    let lesson = day
        .lessons
        .iter()
        .find(|lesson| lesson.id.to_string() == occurrence_id)
        .ok_or_else(missing)?;
    let mut work = lesson_work(data, &resolver, &day);
    let item = lesson_item(lesson, work.get(&lesson.id));
    let work = work.remove(&lesson.id).unwrap_or_default();
    let today = calendar.local(now).0;
    Ok(LessonDetail {
        lesson: item,
        notes: lesson.notes.clone(),
        bring_list: lesson.bring_list.clone(),
        tasks: work
            .open_tasks
            .iter()
            .chain(&work.completed_tasks)
            .map(|task| task_view(data, calendar, now, task))
            .collect(),
        exams: work
            .exams
            .iter()
            .map(|exam| exam_view(data, &ExamRow::new(exam, today)))
            .collect(),
        is_absent: work.is_absent,
    })
}

pub fn task_list(
    data: &Database,
    calendar: &Calendar,
    now: i64,
    subject_id: Option<&str>,
    kind: Option<&str>,
) -> Result<TaskList, CommandError> {
    let wanted: Vec<_> = tasks_in_use(data)
        .filter(|task| {
            subject_id
                .is_none_or(|wanted| task.subject_id.is_some_and(|id| id.to_string() == wanted))
                && kind.is_none_or(|wanted| task.kind.as_str() == wanted)
        })
        .collect();
    let view = |task: &&TaskItem| task_view(data, calendar, now, task);
    let groups = group_tasks(wanted.iter().copied(), calendar, now, TaskOrder::Due)
        .into_iter()
        .map(|(name, tasks)| TaskGroupView {
            group: group(name),
            count: count(tasks.len()),
            tasks: tasks.iter().map(view).collect(),
        })
        .collect();
    let completed = completed_tasks(wanted.iter().copied())
        .iter()
        .map(view)
        .collect();
    Ok(TaskList { groups, completed })
}

fn credits_of(data: &Database, id: Id<Subject>) -> Option<CreditsView> {
    let subject = data.subjects.iter().find(|subject| subject.id == id)?;
    let credits = subject.credits()?;
    Some(CreditsView {
        hundredths: credits.hundredths,
        earned: credits.earned,
    })
}

pub fn exam_view_all(
    data: &Database,
    calendar: &Calendar,
    now: i64,
    grade_period: Option<&str>,
) -> Result<Exams, CommandError> {
    let period = match grade_period {
        None | Some("term") => GradePeriod::Term,
        Some("schoolYear") => GradePeriod::SchoolYear,
        Some("all") => GradePeriod::All,
        Some(_) => return Err(invalid("The grade period is term, schoolYear or all.")),
    };
    let today = calendar.local(now).0;
    let list = exam_list(data, calendar, today);
    let view = |row: &ExamRow| exam_view(data, row);
    let mut grades = Grades {
        overall_hundredths: None,
        subjects: Vec::new(),
        grades: Vec::new(),
        credits: None,
    };
    if let Some(timetable) = data.active_timetable() {
        let summary = grade_summary(data, timetable.id, period, today);
        grades.overall_hundredths = summary.overall;
        grades.subjects = summary
            .subjects
            .iter()
            .filter_map(|average| {
                Some(SubjectAverageView {
                    subject: subject_of(data, Some(average.subject_id))?,
                    average_hundredths: average.average,
                    count: count(average.count),
                    credits: credits_of(data, average.subject_id),
                })
            })
            .collect();
        grades.credits = credit_totals(data, timetable.id).map(|totals| {
            let weighted = weighted_average(summary.grades.iter().copied(), &data.subjects);
            CreditTotalsView {
                earned_hundredths: totals.earned_hundredths,
                total_hundredths: totals.total_hundredths,
                average_hundredths: weighted.average,
                leaves_out: weighted.left_out > 0,
            }
        });
        grades.grades = summary
            .grades
            .iter()
            .filter_map(|grade| {
                Some(GradeView {
                    id: grade.id.to_string(),
                    subject: subject_of(data, Some(grade.subject_id))?,
                    title: grade.title.clone(),
                    value_hundredths: grade.value_hundredths,
                    weight_hundredths: grade.weight_hundredths,
                    date: grade.date.to_string(),
                })
            })
            .collect();
    }
    Ok(Exams {
        next: list.next.as_ref().map(view),
        periods: list
            .periods
            .iter()
            .map(|period| ExamPeriodView {
                name: period.source.map(|source| source.name.clone()),
                start: period.range.start.to_string(),
                end: period.range.end.to_string(),
                has_next: period.has_next,
                exams: period.exams.iter().map(view).collect(),
            })
            .collect(),
        weeks: list
            .weeks
            .iter()
            .map(|week| ExamWeekView {
                week_start: week.start.to_string(),
                exams: week.exams.iter().map(view).collect(),
            })
            .collect(),
        history: list.history.iter().map(view).collect(),
        grades,
    })
}

pub fn absence_view(data: &Database, calendar: &Calendar, now: i64) -> AbsenceAnswer {
    let Some(timetable) = data.active_timetable() else {
        return AbsenceAnswer { summary: None };
    };
    let summary = absence_summary(data, timetable.id, calendar, calendar.local(now).0);
    let groups = summary
        .groups
        .iter()
        .map(|group| {
            let (level, difference) = match group.state() {
                AbsenceState::NoAllowance => (AbsenceLevel::NoAllowance, None),
                AbsenceState::Under(left) => (AbsenceLevel::Under, Some(left)),
                AbsenceState::Reached => (AbsenceLevel::Reached, None),
                AbsenceState::Exceeded(more) => (AbsenceLevel::Exceeded, Some(more)),
            };
            AbsenceGroupView {
                subject: subject_of(data, Some(group.subject_id)),
                lesson_type: group
                    .lesson_type
                    .as_ref()
                    .map(|kind| kind.as_str().to_owned()),
                count: count(group.count),
                allowance: group.allowance,
                level,
                difference,
            }
        })
        .collect();
    AbsenceAnswer {
        summary: Some(AbsenceSummaryView {
            tracking_enabled: AbsenceSettings::of(&data.settings).is_enabled,
            period_start: summary.period.start.to_string(),
            period_end: summary.period.end.to_string(),
            total: count(summary.total),
            untracked: count(summary.untracked),
            groups,
            cancelled_count: count(summary.cancelled.len()),
        }),
    }
}

pub fn library_view(data: &Database) -> Library {
    let mut timetables: Vec<_> = live(&data.timetables).collect();
    timetables.sort_by_key(|timetable| (timetable.sort_index, timetable.id));
    let known: BTreeSet<_> = timetables.iter().map(|timetable| timetable.id).collect();
    let mut subjects: Vec<_> = live(&data.subjects)
        .filter(|subject| known.contains(&subject.timetable_id))
        .collect();
    subjects.sort_by_key(|subject| {
        (
            subject.sort_index.is_none(),
            subject.sort_index,
            &subject.name,
            subject.id,
        )
    });
    Library {
        timetables: timetables
            .iter()
            .map(|timetable| timetable_ref(data, timetable))
            .collect(),
        active_timetable_id: data
            .active_timetable()
            .map(|timetable| timetable.id.to_string()),
        subjects: subjects
            .into_iter()
            .map(|subject| LibrarySubject {
                subject: subject_view(subject),
                timetable_id: subject.timetable_id.to_string(),
                teacher: subject.default_teacher.clone(),
                room: subject.default_room.clone(),
            })
            .collect(),
    }
}

/// Cuts a text at the byte ranges of the matches: JavaScript counts differently.
fn segments(text: &str, matches: &[Range<usize>]) -> Vec<Segment> {
    let mut parts = Vec::new();
    let mut add = |range: Range<usize>, is_match| {
        if let Some(part) = text.get(range).filter(|part| !part.is_empty()) {
            parts.push(Segment {
                text: part.to_owned(),
                is_match,
            });
        }
    };
    let mut done = 0;
    for range in matches {
        if range.start >= done && text.get(range.clone()).is_some() {
            add(done..range.start, false);
            add(range.clone(), true);
            done = range.end;
        }
    }
    add(done..text.len(), false);
    parts
}

impl From<SearchResults> for SearchAnswer {
    fn from(found: SearchResults) -> Self {
        SearchAnswer {
            hits: found
                .hits
                .into_iter()
                .map(|hit| SearchHit {
                    title: segments(&hit.title, &hit.title_matches),
                    excerpt: segments(&hit.excerpt, &hit.excerpt_matches),
                    kind: hit.kind,
                    id: hit.id,
                })
                .collect(),
            is_complete: found.is_complete,
        }
    }
}
