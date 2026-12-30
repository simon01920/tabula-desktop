// SPDX-License-Identifier: MIT OR Apache-2.0
//! Dates, now and next, absences and grades against results of the mobile Swift core. The line format is described in
//! `tests/fixtures/README.md`.

mod common;

use common::{SCENARIOS, calendar, calendar_of, database, json, strings};
use proptest::prelude::*;
use tabula_core::absences::{AbsenceState, absence_summary};
use tabula_core::calendar::Calendar;
use tabula_core::exams::exam_list;
use tabula_core::grades::{GradePeriod, grade_summary};
use tabula_core::reminders::{PlanOptions, plan};
use tabula_core::schedule::{
    DaySchedule, NowNext, NowState, ResolvedLesson, Resolver, Warning, lesson_blocks,
};
use tabula_core::tasks::{TaskOrder, group_tasks};
use tabula_core::{
    Database, DayCycle, DayKey, Entity, FollowUp, Id, Json, LessonSlot, LocalDate, LocalDateRange,
    LocalTime, Millis, OverrideChange, ReminderOffset, Rotation, Timetable, WeekCycle,
    WeekCycleAnchor, Weekday,
};

type Column = Option<String>;

fn col(value: impl ToString) -> Column {
    Some(value.to_string())
}

fn opt<T: ToString>(value: &Option<T>) -> Column {
    value.as_ref().map(T::to_string)
}

fn many<T: ToString>(items: &[T]) -> Column {
    let items: Vec<String> = items.iter().map(T::to_string).collect();
    Some(items.join(";"))
}

fn flag(value: bool) -> Column {
    col(u8::from(value))
}

fn day_key(day: &DayKey) -> String {
    match day {
        DayKey::Weekday { weekday } => format!("w{}", weekday.iso()),
        DayKey::CycleDay { index } => format!("c{index}"),
    }
}

fn line(tag: &str, columns: impl IntoIterator<Item = Column>) -> String {
    let columns = columns.into_iter().map(Option::unwrap_or_default);
    let columns: Vec<_> = std::iter::once(tag.to_owned()).chain(columns).collect();
    columns.join("|")
}

fn lesson_line(lesson: &ResolvedLesson) -> String {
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

fn warning_line(date: LocalDate, warning: &Warning) -> String {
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

fn day_lines(day: &DaySchedule) -> Vec<String> {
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

fn state_name(state: NowState) -> String {
    match state {
        NowState::BeforeFirstLesson => "beforeFirstLesson".into(),
        NowState::InLesson => "inLesson".into(),
        NowState::BetweenLessons => "betweenLessons".into(),
        NowState::AfterLastLesson => "afterLastLesson".into(),
        NowState::NoLessonsToday => "noLessonsToday".into(),
        NowState::InBreak(id) => format!("inBreak({id})"),
    }
}

fn now_line(now: i64, found: &NowNext) -> String {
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

fn absence_lines(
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

fn grade_lines(database: &Database, id: Id<Timetable>, today: LocalDate) -> Vec<String> {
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

/// Computes the sections of a results file that this crate covers and compares them. Returns the number of lines.
fn check(database_path: &str, results_path: &str, sections: &[&str]) -> usize {
    let database = database(database_path);
    let results = json(results_path);
    let section = |name: &str| {
        strings(
            results
                .get(name)
                .unwrap_or_else(|| panic!("{results_path}: no {name}")),
        )
    };

    let scenario = section("scenario");
    let columns: Vec<&str> = scenario[0].split('|').collect();
    let ["S", zone, now, today, first_weekday, timetable] = columns[..] else {
        panic!("{results_path}: scenario")
    };
    let first_weekday = Weekday::from_iso(first_weekday.parse().unwrap()).unwrap();
    let calendar = calendar_of(&database, zone, first_weekday);
    let now: i64 = now.parse().unwrap();
    let today: LocalDate = today.parse().unwrap();
    let id: Id<Timetable> = timetable.parse().unwrap();
    assert_eq!(calendar.local(now).0, today);
    let resolver = Resolver::new(&database, id, &calendar).unwrap();
    let start = calendar.start_of_week(today);
    let week = |number: i64| -> Vec<String> {
        let days = (0..7).map(|day| start.add_days(number * 7 + day));
        days.flat_map(|date| day_lines(&resolver.day(date)))
            .collect()
    };

    let mut lines = 1;
    for name in sections {
        let computed = match *name {
            "weekCurrent" => week(0),
            "weekNext" => week(1),
            "week3" => week(2),
            "week4" => week(3),
            "week5" => week(4),
            "week6" => week(5),
            "templateConflicts" => {
                let conflicts = resolver.template_conflicts();
                let conflicts = conflicts.iter().map(|conflict| {
                    let columns = [
                        Some(day_key(&conflict.day_key)),
                        opt(&conflict.cycle_week),
                        many(&conflict.lessons),
                    ];
                    line("Q", columns)
                });
                conflicts.collect()
            }
            "nowNext" => vec![now_line(now, &resolver.now_and_next(now))],
            "absences" => absence_lines(&database, id, &calendar, today),
            "grades" => grade_lines(&database, id, today),
            "lessonIntervals" => {
                let range = now..calendar.start_of_day(start.add_days(21));
                let resolvers = Resolver::all(&database, &calendar);
                let lessons: Vec<_> = resolvers
                    .iter()
                    .flat_map(|resolver| resolver.lessons_between(range.clone()))
                    .collect();
                let blocks = lesson_blocks(&lessons).into_iter();
                blocks
                    .map(|block| line("L", [col(block.start), col(block.end)]))
                    .collect()
            }
            other => panic!("{other}"),
        };
        let expected = section(name);
        for (index, (computed, expected)) in computed.iter().zip(&expected).enumerate() {
            assert_eq!(computed, expected, "{results_path} {name} line {index}");
        }
        assert_eq!(computed.len(), expected.len(), "{results_path} {name}");
        lines += expected.len();
    }
    lines
}

/// Of the other sections, `grid*` and `blocks*` belong to the views, `studyPlans` to the study planner and `share` to
/// the share codes.
#[test]
fn mobile_results() {
    let covered = [
        "weekCurrent",
        "weekNext",
        "templateConflicts",
        "nowNext",
        "absences",
        "grades",
        "lessonIntervals",
    ];
    let left = [
        "scenario",
        "gridCurrent",
        "gridNextNoBreaks",
        "blocksCurrent",
        "blocksNext",
        "studyPlans",
        "share",
    ];
    let mut lines = Vec::new();
    for name in SCENARIOS {
        let results_path = format!("mobile-golden/{name}.results.json");
        let Json::Object(results) = json(&results_path) else {
            panic!("{results_path}")
        };
        let mut sections: Vec<&str> = results.keys().map(String::as_str).collect();
        let mut known: Vec<&str> = covered.iter().chain(&left).copied().collect();
        sections.sort_unstable();
        known.sort_unstable();
        assert_eq!(sections, known, "{results_path}");
        let database_path = format!("mobile-golden/{name}.database.json");
        lines.push(check(&database_path, &results_path, &covered));
    }
    println!("lines per file: {lines:?}");
    assert_eq!(lines, [137, 166, 221, 221, 113, 113]);
}

#[test]
fn desktop_results() {
    let sections = [
        "weekCurrent",
        "weekNext",
        "week3",
        "week4",
        "week5",
        "week6",
        "templateConflicts",
        "nowNext",
    ];
    let cycle = "desktop/day-cycle.database.json";
    let pausing = check(cycle, "desktop/day-cycle.results.json", &sections);
    let keeping = check(
        cycle,
        "desktop/day-cycle.keeps-breaks.results.json",
        &sections,
    );
    let warnings = check(
        "desktop/warnings.database.json",
        "desktop/warnings.results.json",
        &[
            "weekCurrent",
            "weekNext",
            "week3",
            "templateConflicts",
            "nowNext",
        ],
    );
    println!("lines per file: {:?}", [pausing, keeping, warnings]);
    assert_eq!([pausing, keeping, warnings], [160, 152, 97]);
}

#[test]
fn now_and_next_cases() {
    let file = json("desktop/now-next.json");
    assert_eq!(
        file.get("format").and_then(Json::as_str),
        Some("now-next/1")
    );
    let Some(Json::Array(cases)) = file.get("cases") else {
        panic!("no cases")
    };
    assert_eq!(cases.len(), 46);
    for case in cases {
        let text = |key: &str| case.get(key).and_then(Json::as_str).unwrap();
        let name = text("name");
        let database = database(&format!("desktop/{}", text("database")));
        let calendar = calendar(text("timeZone"), Weekday::Monday);
        let resolver =
            Resolver::new(&database, text("timetableID").parse().unwrap(), &calendar).unwrap();
        let Some(Json::Int(now)) = case.get("epochMillis") else {
            panic!("{name}")
        };
        let found = resolver.now_and_next(*now);

        let expected = case.get("expected").unwrap();
        let string = |key: &str| expected.get(key).and_then(Json::as_str).map(str::to_owned);
        let number = |key: &str| match expected.get(key) {
            Some(Json::Int(number)) => Some(*number),
            _ => None,
        };
        let state = match string("breakID") {
            Some(id) => format!("{}({id})", string("state").unwrap()),
            None => string("state").unwrap(),
        };
        let id =
            |lesson: &Option<ResolvedLesson>| lesson.as_ref().map(|lesson| lesson.id.to_string());
        assert_eq!(state_name(found.state), state, "{name}");
        assert_eq!(id(&found.current), string("current"), "{name}");
        assert_eq!(id(&found.next), string("next"), "{name}");
        assert_eq!(found.remaining, number("remainingMillis"), "{name}");
        assert_eq!(found.until_next, number("untilNextMillis"), "{name}");
    }
}

/// Puts the records of every type into another order, decided by `seed`.
fn shuffled(database: &Database, seed: u64) -> Database {
    use std::hash::{DefaultHasher, Hash, Hasher};
    fn shuffle<E: Entity>(records: &mut [E], seed: u64) {
        records.sort_by_key(|record| {
            let mut hasher = DefaultHasher::new();
            (seed, record.id()).hash(&mut hasher);
            hasher.finish()
        });
    }
    let mut database = database.clone();
    shuffle(&mut database.timetables, seed);
    shuffle(&mut database.subjects, seed);
    shuffle(&mut database.bell_schedules, seed);
    shuffle(&mut database.lessons, seed);
    shuffle(&mut database.terms, seed);
    shuffle(&mut database.breaks, seed);
    shuffle(&mut database.overrides, seed);
    shuffle(&mut database.tasks, seed);
    shuffle(&mut database.exams, seed);
    shuffle(&mut database.reminder_rules, seed);
    shuffle(&mut database.absences, seed);
    shuffle(&mut database.grades, seed);
    database
}

/// Numbers that a damaged file could hold.
fn any_number() -> impl Strategy<Value = i64> {
    prop_oneof![
        -3..12i64,
        Just(i64::MIN),
        Just(i64::MAX),
        any::<i64>(),
        (i64::MAX - 100)..=i64::MAX
    ]
}

fn any_date() -> impl Strategy<Value = LocalDate> {
    let date = |days| LocalDate::from_days_since_epoch(days).unwrap();
    let (first, last) = (
        LocalDate::MIN.days_since_epoch(),
        LocalDate::MAX.days_since_epoch(),
    );
    prop_oneof![20_700..20_800i64, first..first + 9, last - 9..=last].prop_map(date)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn the_order_of_records_does_not_matter(seed in any::<u64>()) {
        for path in ["desktop/warnings.database.json", "mobile-golden/secondary.database.json"] {
            let original = database(path);
            let other = shuffled(&original, seed);
            let calendar = calendar("Europe/Bratislava", Weekday::Monday);
            let now = 1_791_879_600_000;
            let today = calendar.local(now).0;
            for (a, b) in Resolver::all(&original, &calendar).iter().zip(Resolver::all(&other, &calendar)) {
                for days in -8..21 {
                    prop_assert_eq!(a.day(today.add_days(days)), b.day(today.add_days(days)));
                }
                prop_assert_eq!(a.template_conflicts(), b.template_conflicts());
                prop_assert_eq!(a.now_and_next(now), b.now_and_next(now));
                let id = a.timetable().id;
                prop_assert_eq!(
                    absence_summary(&original, id, &calendar, today),
                    absence_summary(&other, id, &calendar, today)
                );
                prop_assert_eq!(
                    grade_summary(&original, id, GradePeriod::All, today),
                    grade_summary(&other, id, GradePeriod::All, today)
                );
            }
            let options = PlanOptions::default();
            prop_assert_eq!(
                plan(&original, &calendar, now, &options),
                plan(&other, &calendar, now, &options)
            );
        }
    }

    /// Values that decode but make no sense must not panic, overflow or run without end.
    #[test]
    fn hostile_numbers_are_harmless(
        numbers in prop::array::uniform6(any_number()),
        dates in prop::array::uniform3(any_date()),
        kind in 0..3,
        now in prop_oneof![any::<i64>(), Just(i64::MIN), Just(i64::MAX), Just(1_791_188_400_000)],
    ) {
        let [length, index, offset, span, minutes, week] = numbers;
        let mut database = database("desktop/warnings.database.json");
        let timetable = &mut database.timetables[0];
        timetable.rotation = match kind {
            0 => Rotation::DayCycle { cycle: DayCycle {
                length, anchor_date: dates[0], anchor_index: index, school_days: Weekday::ALL.into(),
                skips_breaks: true, labels: Some(vec!["A".into()]),
            } },
            1 => Rotation::WeekCycle { cycle: WeekCycle {
                length, labels: None,
                anchor: WeekCycleAnchor::IsoWeekParity { policy: "continuous".into(), offset },
            } },
            _ => Rotation::WeekCycle { cycle: WeekCycle {
                length, labels: Some(Vec::new()),
                anchor: WeekCycleAnchor::ReferenceWeek { date: dates[0], cycle_week: index },
            } },
        };
        for lesson in &mut database.lessons {
            if let LessonSlot::Period { span: own, .. } = &mut lesson.slot {
                *own = span;
            }
        }
        for change in &mut database.overrides {
            change.date = dates[1];
            if let OverrideChange::FollowDay { cycle_week, .. } = &mut change.change {
                *cycle_week = Some(week);
            }
        }
        database.breaks[0].range.start = dates[0].min(dates[2]);
        database.breaks[0].range.end = dates[0].max(dates[2]);
        database.settings.quiet_during_lessons = Some(true);
        database.settings.time_sensitive_policy.max_lead_minutes = minutes;
        database.settings.absence_settings_customized = Some(true);
        database.settings.absence_default_allowance = Some(index);
        let rules = common::database("mobile-golden/secondary.database.json").reminder_rules;
        database.reminder_rules = rules;
        for rule in &mut database.reminder_rules {
            rule.is_enabled = true;
            rule.offsets = vec![
                ReminderOffset::MinutesBefore { minutes },
                ReminderOffset::DaysBefore { days: index, at: LocalTime::MIDNIGHT },
            ];
            rule.follow_up = Some(FollowUp::AfterMinutes { minutes });
        }

        let calendar = calendar("Pacific/Apia", Weekday::Sunday);
        let resolver = Resolver::new(&database, database.timetables[0].id, &calendar).unwrap();
        for date in dates {
            let day = resolver.day(date);
            prop_assert!(day.cycle_week.is_none_or(|week| (1..=length.max(1)).contains(&week)));
            for group in absence_summary(&database, day.timetable_id, &calendar, date).groups {
                group.state();
            }
            let _ = exam_list(&database, &calendar, date);
        }
        resolver.now_and_next(now);
        resolver.template_conflicts();
        plan(&database, &calendar, now, &PlanOptions::default());
        group_tasks(&database.tasks, &calendar, now, TaskOrder::Due);
    }
}

/// An archived timetable is not in use, but can still be looked at.
#[test]
fn archived_timetables_rest() {
    let mut database = database("mobile-golden/university.database.json");
    let calendar = calendar("Europe/Bratislava", Weekday::Monday);
    let today: LocalDate = "2026-10-13".parse().unwrap();
    let now = calendar.instant(today, LocalTime::MIDNIGHT);
    let id = database.timetables[0].id;
    let planned = |database: &Database| {
        let plan = plan(database, &calendar, now, &PlanOptions::default());
        plan.notifications.len()
    };
    for task in &mut database.tasks {
        task.timetable_id = Some(id);
    }
    for exam in &mut database.exams {
        exam.timetable_id = Some(id);
    }
    assert!(planned(&database) > 0);

    database.timetables[0].archived_at = Millis::new(now);
    assert_eq!(planned(&database), 0);
    assert!(Resolver::all(&database, &calendar).is_empty());
    let resolver = Resolver::new(&database, id, &calendar).unwrap();
    assert!(!resolver.day(today).lessons.is_empty());

    // Its absences are counted over its own year, not over the term of today.
    let next_year = today.add_days(400);
    let summary = absence_summary(&database, id, &calendar, next_year);
    assert_eq!(summary.period, LocalDateRange::school_year(today));
    assert_eq!(summary.total, 7);
    let year = LocalDateRange {
        start: today,
        end: today,
    };
    database.timetables[0].school_year = Some(year.clone());
    let summary = absence_summary(&database, id, &calendar, next_year);
    assert_eq!(summary.period, year);
}
