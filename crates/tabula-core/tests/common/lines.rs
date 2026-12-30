// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes results in the line format of `tests/fixtures/README.md`.
#![allow(dead_code)] // Every test file uses a part.

use tabula_core::absences::{AbsenceState, absence_summary};
use tabula_core::calendar::Calendar;
use tabula_core::grades::{GradePeriod, grade_summary};
use tabula_core::schedule::{
    DaySchedule, NowNext, NowState, ResolvedLesson, TemplateConflict, Warning,
};
use tabula_core::{Database, DayKey, Id, LocalDate, Timetable};

pub type Column = Option<String>;

pub fn col(value: impl ToString) -> Column {
    Some(value.to_string())
}

pub fn opt<T: ToString>(value: &Option<T>) -> Column {
    value.as_ref().map(T::to_string)
}

pub fn many<T: ToString>(items: &[T]) -> Column {
    let items: Vec<String> = items.iter().map(T::to_string).collect();
    Some(items.join(";"))
}

pub fn flag(value: bool) -> Column {
    col(u8::from(value))
}

pub fn day_key(day: &DayKey) -> String {
    match day {
        DayKey::Weekday { weekday } => format!("w{}", weekday.iso()),
        DayKey::CycleDay { index } => format!("c{index}"),
    }
}

pub fn line(tag: &str, columns: impl IntoIterator<Item = Column>) -> String {
    let columns = columns.into_iter().map(Option::unwrap_or_default);
    let columns: Vec<_> = std::iter::once(tag.to_owned()).chain(columns).collect();
    columns.join("|")
}

pub fn lesson_line(lesson: &ResolvedLesson) -> String {
    let periods = lesson.periods.as_ref();
    let columns = [
        col(lesson.id),
        col(lesson.start_time),
        col(lesson.end_time),
        col(lesson.start),
        col(lesson.end),
        col(&lesson.subject.name),
        lesson.subject.short_name.clone(),
        periods.map(|periods| periods.id.to_string()),
        periods.and_then(|periods| periods.label.clone()),
        periods.and_then(|periods| opt(&periods.number)),
        periods.map(|periods| periods.span.to_string()),
        lesson.room.clone(),
        lesson.building.clone(),
        lesson.teacher.clone(),
        lesson
            .lesson_type
            .as_ref()
            .map(|name| name.as_str().to_owned()),
        lesson.notes.clone(),
        many(&lesson.bring_list),
        col(lesson.status.as_str()),
        many(&lesson.applied_overrides),
    ];
    line("L", columns)
}

pub fn warning_line(date: LocalDate, warning: &Warning) -> String {
    let columns = [
        col(warning.kind.as_str()),
        col(date),
        opt(&warning.occurrence),
        opt(&warning.lesson_id),
        opt(&warning.override_id),
        opt(&warning.superseded_by),
        opt(&warning.period_id),
        opt(&warning.bell_schedule_id),
        opt(&warning.subject_id),
    ];
    line("W", columns)
}

pub fn day_lines(day: &DaySchedule) -> Vec<String> {
    let columns = [
        col(day.date),
        day.day_key.as_ref().map(day_key),
        opt(&day.cycle_week),
        day.cycle_label.clone(),
        flag(day.is_school_day),
        opt(&day.active_break),
        opt(&day.cancelled_by),
        opt(&day.bell_schedule_id),
        opt(&day.term_id),
        day.natural_day_key.as_ref().map(day_key),
        opt(&day.natural_cycle_week),
        opt(&day.follows_day_by),
        opt(&day.bell_schedule_by),
    ];
    let mut lines = vec![line("D", columns)];
    lines.extend(day.lessons.iter().map(lesson_line));
    lines.extend(day.conflicts.iter().map(|conflict| {
        let columns = [
            col(conflict.kind.as_str()),
            col(day.date),
            many(&conflict.lessons),
        ];
        line("K", columns)
    }));
    let mut changed: Vec<_> = day.lessons.iter().collect();
    changed.retain(|lesson| !lesson.changes.is_empty());
    changed.sort_by_key(|lesson| lesson.id);
    lines.extend(changed.into_iter().map(|lesson| {
        let changes: Vec<_> = lesson
            .changes
            .iter()
            .map(|change| change.as_str())
            .collect();
        line("M", [col(lesson.id), many(&changes)])
    }));
    let warnings = day.warnings.iter();
    lines.extend(warnings.map(|warning| warning_line(day.date, warning)));
    lines
}

pub fn conflict_line(conflict: &TemplateConflict) -> String {
    let columns = [
        Some(day_key(&conflict.day_key)),
        opt(&conflict.cycle_week),
        many(&conflict.lessons),
    ];
    line("Q", columns)
}

pub fn state_name(state: NowState) -> String {
    match state {
        NowState::BeforeFirstLesson => "beforeFirstLesson".into(),
        NowState::InLesson => "inLesson".into(),
        NowState::BetweenLessons => "betweenLessons".into(),
        NowState::AfterLastLesson => "afterLastLesson".into(),
        NowState::NoLessonsToday => "noLessonsToday".into(),
        NowState::InBreak(id) => format!("inBreak({id})"),
    }
}

pub fn now_line(now: i64, found: &NowNext) -> String {
    let lesson =
        |lesson: &Option<ResolvedLesson>| lesson.as_ref().and_then(|lesson| col(lesson.id));
    // Written as seconds × 10⁹.
    let duration = |millis: Option<i64>| opt(&millis.map(|millis| millis * 1_000_000));
    let columns = [
        col(now),
        col(state_name(found.state)),
        lesson(&found.current),
        duration(found.remaining),
        lesson(&found.next),
        duration(found.until_next),
    ];
    line("N", columns)
}

pub fn absence_lines(
    database: &Database,
    id: Id<Timetable>,
    calendar: &Calendar,
    today: LocalDate,
) -> Vec<String> {
    let summary = absence_summary(database, id, calendar, today);
    let head = [
        col(summary.period.start),
        col(summary.period.end),
        col(summary.total),
        col(summary.untracked),
        many(&summary.cancelled),
    ];
    let mut lines = vec![line("A", head)];
    lines.extend(summary.groups.iter().map(|group| {
        let state = match group.state() {
            AbsenceState::NoAllowance => "noAllowance".to_owned(),
            AbsenceState::Under(remaining) => format!("under {remaining}"),
            AbsenceState::Reached => "reached".to_owned(),
            AbsenceState::Exceeded(by) => format!("exceeded {by}"),
        };
        let lesson_type = group.lesson_type.as_ref();
        let columns = [
            col(group.subject_id),
            lesson_type.map(|name| name.as_str().to_owned()),
            col(group.count),
            opt(&group.allowance),
            Some(state),
        ];
        line("G", columns)
    }));
    lines
}

pub fn grade_lines(database: &Database, id: Id<Timetable>, today: LocalDate) -> Vec<String> {
    let periods = [
        ("term", GradePeriod::Term),
        ("schoolYear", GradePeriod::SchoolYear),
        ("all", GradePeriod::All),
    ];
    let mut lines = Vec::new();
    for (name, period) in periods {
        let summary = grade_summary(database, id, period, today);
        lines.push(line("P", [col(name), opt(&summary.overall)]));
        lines.extend(summary.subjects.iter().map(|subject| {
            let columns = [
                col(subject.subject_id),
                col(subject.average),
                col(subject.count),
            ];
            line("S", columns)
        }));
        lines.extend(
            summary
                .grades
                .iter()
                .map(|grade| line("G", [col(grade.id)])),
        );
    }
    lines
}
