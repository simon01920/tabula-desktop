// SPDX-License-Identifier: MIT OR Apache-2.0
//! Rules that the fixtures touch little or not at all. The same rules were compared with the mobile Swift core on random
//! databases (see the crate README); these tests keep them in place.

mod common;

use std::collections::BTreeSet;

use common::{calendar, database};
use tabula_core::absences::{AbsenceSettings, AbsenceState, absence_summary};
use tabula_core::calendar::Calendar;
use tabula_core::exams::{ExamRow, ExamUrgency, exam_list};
use tabula_core::grades::{GradePeriod, grade_summary};
use tabula_core::reminders::{
    DropReason, PlanOptions, ReminderPlan, ReminderSource, TextArg, plan,
};
use tabula_core::schedule::{ConflictKind, LessonChange, LessonStatus, Resolver, WarningKind};
use tabula_core::{
    Absence, AbsenceMode, AbsencePeriod, AppSettings, BreakKind, Database, DayKey, DeliveryTier,
    Exam, FollowUp, FollowUpOverride, Grade, Hlc, Id, Json, JsonCodec, Lesson, LessonPatch,
    LessonSlot, LessonValidity, LocalDate, LocalDateRange, LocalTime, OccurrenceId, OverrideChange,
    Profile, QuietHours, ReminderOffset, ReminderOverride, ReminderTarget, Rotation,
    ScheduleOverride, TaskDue, Term, TimeStructure, Uuid, WeekCycle, WeekCycleAnchor, Weekday,
};

fn date(text: &str) -> LocalDate {
    text.parse().unwrap()
}

fn bratislava() -> Calendar {
    calendar("Europe/Bratislava", Weekday::Monday)
}

fn id<T>(number: u8) -> Id<T> {
    Id::new(Uuid::from_random([number; 16]))
}

#[test]
fn cycle_weeks_over_a_year_with_53_weeks() {
    let mut database = database("mobile-golden/secondary.database.json");
    let mut weeks = |anchor, length, week_start, dates: [&str; 4]| {
        let timetable = &mut database.timetables[0];
        let labels = None;
        let cycle = WeekCycle {
            length,
            anchor,
            labels,
        };
        timetable.rotation = Rotation::WeekCycle { cycle };
        timetable.rotation_week_start = week_start;
        let resolver = Resolver::new(&database, database.timetables[0].id, &bratislava()).unwrap();
        dates.map(|text| resolver.day(date(text)).cycle_week.unwrap())
    };
    let iso = |policy: &str, offset| WeekCycleAnchor::IsoWeekParity {
        policy: policy.into(),
        offset,
    };
    let monday = Weekday::Monday;
    // Weeks 52, 53, 1 and 2.
    let new_year = ["2026-12-21", "2026-12-28", "2027-01-04", "2027-01-11"];
    assert_eq!(weeks(iso("strict", 0), 2, monday, new_year), [2, 1, 1, 2]);
    assert_eq!(
        weeks(iso("continuous", 0), 2, monday, new_year),
        [2, 1, 2, 1]
    );
    assert_eq!(weeks(iso("strict", 1), 2, monday, new_year), [1, 2, 2, 1]);
    assert_eq!(weeks(iso("newer", -1), 2, monday, new_year), [1, 2, 2, 1]);
    // The count starts again in the week with 1 September.
    let september = ["2027-08-23", "2027-08-29", "2027-08-30", "2027-09-06"];
    assert_eq!(weeks(iso("strict", 0), 2, monday, september), [2, 2, 1, 2]);
    assert_eq!(
        weeks(iso("continuous", 0), 2, monday, september),
        [1, 1, 1, 2]
    );
    // A week from Sunday lies in the ISO week of its Wednesday.
    let days = ["2026-10-17", "2026-10-18", "2026-10-19", "2026-10-24"];
    assert_eq!(
        weeks(iso("strict", 0), 2, Weekday::Sunday, days),
        [2, 1, 1, 1]
    );
    // Counted from a chosen week, in both directions.
    let chosen = WeekCycleAnchor::ReferenceWeek {
        date: date("2026-10-14"),
        cycle_week: 3,
    };
    let days = ["2026-10-05", "2026-10-12", "2026-10-18", "2026-10-19"];
    assert_eq!(weeks(chosen, 3, monday, days), [2, 3, 3, 1]);
}

/// Changes of the first lesson on Tuesday, 13 October 2026, given as (seconds of the clock, change).
fn changed_lesson(
    changes: Vec<(u64, OverrideChange)>,
) -> (LessonStatus, Option<String>, Vec<LessonChange>) {
    let mut database = database("mobile-golden/secondary.database.json");
    let day = date("2026-10-13");
    database.overrides.retain(|change| change.date != day);
    for (number, (seconds, change)) in (1..).zip(changes) {
        let mut item: ScheduleOverride = database.overrides[0].clone();
        item.id = id(number);
        item.date = day;
        item.meta.updated_at = Hlc::new(seconds * 1000, 0, 1).unwrap();
        item.change = change;
        database.overrides.push(item);
    }
    let resolver = Resolver::new(&database, database.timetables[0].id, &bratislava()).unwrap();
    let lesson = resolver.day(day).lessons.remove(0);
    (lesson.status, lesson.room, lesson.changes)
}

#[test]
fn the_later_change_wins() {
    let lesson_id = "7AB0DE30-0000-4000-8000-000000000022".parse().unwrap();
    let cancel = OverrideChange::CancelLesson { lesson_id };
    let modify = |room: Option<&str>, teacher: Option<&str>| OverrideChange::ModifyLesson {
        lesson_id,
        patch: LessonPatch {
            room: room.map(str::to_owned),
            teacher: teacher.map(str::to_owned),
            ..LessonPatch::default()
        },
    };
    let whole_day = OverrideChange::CancelDay { note: None };
    let room = |room: &str| Some(room.to_owned());
    use LessonChange::{Room, Teacher};
    use LessonStatus::{Cancelled, Modified, Scheduled};

    assert_eq!(changed_lesson(Vec::new()), (Scheduled, room("214"), vec![]));
    // The clock decides, not the order in the file or of the IDs.
    let revived = changed_lesson(vec![(9, modify(Some("B2"), None)), (5, cancel.clone())]);
    assert_eq!(revived, (Modified, room("B2"), vec![Room]));
    let cancelled = changed_lesson(vec![(5, modify(Some("B2"), None)), (9, cancel)]);
    assert_eq!(cancelled, (Cancelled, room("B2"), vec![Room]));
    // With equal clocks the greater ID.
    let tie = changed_lesson(vec![
        (5, modify(Some("B2"), None)),
        (5, modify(Some("C3"), None)),
    ]);
    assert_eq!(tie, (Modified, room("C3"), vec![Room]));
    // Fields add up, and a blank text clears one.
    let both = changed_lesson(vec![
        (5, modify(Some("B2"), None)),
        (9, modify(None, Some(" "))),
    ]);
    assert_eq!(both, (Modified, room("B2"), vec![Room, Teacher]));
    // Nothing brings a lesson back on a cancelled day.
    let day_off = changed_lesson(vec![(5, whole_day), (9, modify(Some("B2"), None))]);
    assert_eq!(day_off, (Cancelled, room("B2"), vec![Room]));
    // Nor is a zero-width space a room.
    let blank = changed_lesson(vec![(5, modify(Some("\u{200B}"), None))]);
    assert_eq!(blank, (Modified, None, vec![Room]));
    // The same room again is no change.
    let same = changed_lesson(vec![(5, modify(Some("214"), None))]);
    assert_eq!(same, (Scheduled, room("214"), vec![]));
}

/// Tuesday, 13 October 2026, in a timetable without rotation and with only these lessons (start and end).
fn tuesday(times: &[(&str, &str)]) -> Database {
    let mut database = database("mobile-golden/secondary.database.json");
    database.timetables[0].rotation = Rotation::None;
    database.overrides.clear();
    let mut template = database.lessons[0].clone();
    template.occurrence = read(r#"{"day":{"kind":"weekday","weekday":2}}"#);
    let lessons = (1..).zip(times).map(|(number, (start, end))| Lesson {
        id: id(number),
        slot: LessonSlot::Time {
            start: start.parse().unwrap(),
            end: end.parse().unwrap(),
        },
        ..template.clone()
    });
    database.lessons = lessons.collect();
    database
}

fn read<T: JsonCodec>(text: &str) -> T {
    T::from_json(&Json::parse(text.as_bytes()).unwrap()).unwrap()
}

#[test]
fn lessons_that_overlap_and_lessons_that_touch() {
    let calendar = bratislava();
    let day = date("2026-10-13");
    let mut database = tuesday(&[
        ("08:00", "10:00"),
        ("09:00", "10:00"),
        ("09:00", "09:30"),
        ("10:00", "11:00"),
    ]);
    let timetable_id = database.timetables[0].id;
    let resolver = Resolver::new(&database, timetable_id, &calendar).unwrap();
    let schedule = resolver.day(day);
    let [conflict] = &schedule.conflicts[..] else {
        panic!("{:?}", schedule.conflicts)
    };
    assert_eq!(conflict.kind, ConflictKind::Overlap);
    assert_eq!(conflict.lessons.len(), 3);
    let template = resolver.template_conflicts();
    assert_eq!(template.len(), 1);
    assert_eq!(template[0].lessons, [id(1), id(2), id(3)]);

    // The one that started last is on, and of two the one that ends first.
    let at = |clock: &str| {
        let now = resolver.now_and_next(calendar.instant(day, clock.parse().unwrap()));
        now.current.map(|lesson| lesson.id)
    };
    let on = |number| {
        let lesson_id = id(number);
        Some(OccurrenceId::Lesson {
            lesson_id,
            date: day,
        })
    };
    let clocks = ["08:59", "09:15", "09:45", "10:00"];
    assert_eq!(clocks.map(at), [on(1), on(3), on(2), on(4)]);

    // Lessons that are never valid on the same day do not disturb each other in the regular timetable.
    let range = |start: &str, end: &str| LessonValidity::Range {
        range: LocalDateRange {
            start: date(start),
            end: date(end),
        },
    };
    database.lessons.truncate(2);
    database.lessons[0].validity = range("2026-09-01", "2026-10-13");
    let mut conflicts = |validity| {
        database.lessons[1].validity = validity;
        let resolver = Resolver::new(&database, timetable_id, &calendar).unwrap();
        resolver.template_conflicts().len()
    };
    assert_eq!(conflicts(range("2026-10-14", "2027-06-30")), 0);
    assert_eq!(conflicts(range("2026-10-13", "2027-06-30")), 1);
    assert_eq!(conflicts(LessonValidity::Always), 1);
    assert_eq!(conflicts(LessonValidity::Unknown(Json::Null)), 0);
}

#[test]
fn another_day_with_its_own_week_and_bells() {
    let calendar = bratislava();
    let day = date("2026-10-13"); // Week B, which is 2.
    let mut database = database("mobile-golden/secondary.database.json");
    let timetable_id = database.timetables[0].id;
    let mut change = database.overrides[0].clone();
    database.overrides.clear();
    change.date = day;
    let mut resolved = |changes: &[OverrideChange]| {
        let changes = (1..).zip(changes).map(|(number, item)| ScheduleOverride {
            id: id(number),
            change: item.clone(),
            ..change.clone()
        });
        database.overrides = changes.collect();
        let resolver = Resolver::new(&database, timetable_id, &calendar).unwrap();
        resolver.day(day)
    };
    let follow = |cycle_week| OverrideChange::FollowDay {
        day: DayKey::Weekday {
            weekday: Weekday::Tuesday,
        },
        cycle_week,
    };
    // Tuesday has another seventh period in each week.
    let own = resolved(&[follow(None)]);
    let other = resolved(&[follow(Some(1))]);
    assert_eq!((own.cycle_week, other.cycle_week), (Some(2), Some(1)));
    assert_eq!(other.cycle_label.as_deref(), Some("A"));
    assert_ne!(
        own.lessons.last().unwrap().id,
        other.lessons.last().unwrap().id
    );
    assert_eq!(other.natural_cycle_week, Some(2));
    assert_eq!(resolved(&[follow(Some(3))]).cycle_week, Some(2));

    // The day's own bell schedule is missing. That matters only as long as no change names another one.
    let bells = database.bell_schedules[0].id;
    let TimeStructure::BellSchedule { per_weekday, .. } =
        &mut database.timetables[0].time_structure
    else {
        panic!()
    };
    per_weekday.insert(Weekday::Tuesday, id(9));
    let mut warnings = |changes: &[OverrideChange]| {
        let changes = (1..).zip(changes).map(|(number, item)| ScheduleOverride {
            id: id(number),
            change: item.clone(),
            ..change.clone()
        });
        database.overrides = changes.collect();
        let resolver = Resolver::new(&database, timetable_id, &calendar).unwrap();
        let mut warnings = resolver.day(day).warnings;
        warnings.retain(|warning| warning.kind == WarningKind::MissingBellSchedule);
        warnings.len()
    };
    let named = OverrideChange::UseBellSchedule {
        bell_schedule_id: bells,
    };
    assert_eq!((warnings(&[]), warnings(&[named])), (1, 0));
}

#[test]
fn a_period_counts_exams_of_its_timetable() {
    let calendar = bratislava();
    let today = date("2026-10-13");
    let mut database = database("mobile-golden/secondary.database.json");
    let own = database.timetables[0].id;
    let mut item = database.breaks[0].clone();
    item.kind = BreakKind::ExamPeriod;
    item.timetable_id = Some(own);
    item.range = LocalDateRange {
        start: today,
        end: date("2026-11-30"),
    };
    database.breaks = vec![item];
    let template = database.exams[0].clone();
    let exams = [Some(own), Some(own), Some(id(5)), None];
    database.exams = (1..)
        .zip(exams)
        .map(|(number, timetable_id)| Exam {
            id: id(number),
            timetable_id,
            completed_at: None,
            // 1, 2, 3 and 4 days away.
            date: today.add_days(i64::from(number)),
            ..template.clone()
        })
        .collect();
    let list = exam_list(&database, &calendar, today);
    let ids = |rows: &[ExamRow]| rows.iter().map(|row| row.exam.id).collect::<Vec<_>>();
    assert!(list.periods[0].has_next);
    assert_eq!(ids(&list.periods[0].exams), [id(2), id(4)]);
    assert_eq!(ids(&list.weeks[0].exams), [id(3)]);
    let urgencies: Vec<_> = list.periods[0]
        .exams
        .iter()
        .map(|row| row.urgency)
        .collect();
    assert_eq!(urgencies, [ExamUrgency::Soon, ExamUrgency::ThisWeek]);
}

#[test]
fn allowances_from_the_most_precise_to_the_default() {
    let calendar = bratislava();
    let mut database = database("mobile-golden/university.database.json");
    let timetable_id = database.timetables[0].id;
    let today = date("2026-10-13");
    let absence = database.absences[0].clone();
    let lesson = database
        .lessons
        .iter()
        .find(|item| item.id == absence.lesson_id)
        .unwrap();
    let (subject_id, lesson_type) = (lesson.subject_id, lesson.lesson_type.clone().unwrap());
    let name = lesson_type.as_str().to_owned();
    let group = |database: &Database| {
        let summary = absence_summary(database, timetable_id, &calendar, today);
        let mut groups = summary.groups.into_iter();
        let group = groups.find(|group| {
            group.subject_id == subject_id && group.lesson_type.as_ref() == Some(&lesson_type)
        });
        (
            group.map(|group| (group.allowance, group.state())),
            summary.untracked,
        )
    };
    let count = 1;

    database.settings.absence_settings_customized = Some(true);
    database.settings.absence_default_allowance = None;
    for subject in &mut database.subjects {
        subject.absence_allowances = None;
    }
    database.settings.absence_type_allowances = None;
    database.settings.absence_untracked_types = None;
    assert_eq!(group(&database).0, Some((None, AbsenceState::NoAllowance)));
    database.settings.absence_default_allowance = Some(count + 2);
    assert_eq!(
        group(&database).0,
        Some((Some(count + 2), AbsenceState::Under(2)))
    );
    database.settings.absence_type_allowances = Some([(name.clone(), count)].into());
    assert_eq!(
        group(&database).0,
        Some((Some(count), AbsenceState::Reached))
    );
    // A type that is not tracked is not listed, but its lessons are still counted.
    database.settings.absence_untracked_types = Some(vec![name.clone()]);
    let (listed, untracked) = group(&database);
    assert_eq!(listed, None);
    assert!(untracked as i64 >= count);
    // An allowance of the subject itself comes first.
    let subject = database
        .subjects
        .iter_mut()
        .find(|item| item.id == subject_id)
        .unwrap();
    subject.absence_allowances = Some([(name, count - 1)].into());
    assert_eq!(
        group(&database).0,
        Some((Some(count - 1), AbsenceState::Exceeded(1)))
    );
}

#[test]
fn absences_are_counted_once_and_by_the_lesson_of_today() {
    let calendar = bratislava();
    let mut database = database("mobile-golden/university.database.json");
    let timetable_id = database.timetables[0].id;
    let today = date("2026-10-13");
    let total =
        |database: &Database| absence_summary(database, timetable_id, &calendar, today).total;
    assert_eq!(total(&database), 7);
    let mut copy: Absence = database.absences[0].clone();
    copy.id = id(1);
    database.absences.push(copy.clone());
    assert_eq!(total(&database), 7);

    // The first of the two is the record that counts.
    let first = copy.id.min(database.absences[0].id);
    let mut cancelled = database.overrides[0].clone();
    cancelled.date = copy.date;
    let lesson_id = copy.lesson_id;
    cancelled.change = OverrideChange::CancelLesson { lesson_id };
    let overrides = std::mem::replace(&mut database.overrides, vec![cancelled]);
    let summary = absence_summary(&database, timetable_id, &calendar, today);
    assert_eq!((summary.total, summary.cancelled), (7, vec![first]));
    database.overrides = overrides;

    // The snapshot counts only when the lesson is gone.
    let old = copy.subject_id;
    let other = database
        .subjects
        .iter()
        .map(|subject| subject.id)
        .find(|id| *id != old)
        .unwrap();
    database
        .absences
        .retain(|item| item.lesson_id == copy.lesson_id && item.id != copy.id);
    let count = database.absences.len();
    let subjects = |database: &Database| -> BTreeSet<_> {
        let summary = absence_summary(database, timetable_id, &calendar, today);
        let missed = summary
            .groups
            .into_iter()
            .filter(|group| group.count == count);
        missed.map(|group| group.subject_id).collect()
    };
    let lesson = database
        .lessons
        .iter_mut()
        .find(|item| item.id == copy.lesson_id)
        .unwrap();
    lesson.subject_id = other;
    assert_eq!(subjects(&database), [other].into());
    let lesson = database
        .lessons
        .iter_mut()
        .find(|item| item.id == copy.lesson_id)
        .unwrap();
    lesson.meta.is_deleted = true;
    assert_eq!(subjects(&database), [old].into());
}

/// Of terms that overlap, the one that began first is the current one.
#[test]
fn the_current_term() {
    let calendar = bratislava();
    let mut database = database("mobile-golden/university.database.json");
    let timetable_id = database.timetables[0].id;
    let template = database.terms[0].clone();
    let terms = [
        ("2026-10-01", "2026-10-31"),
        ("2026-09-21", "2026-12-18"),
        ("2027-02-01", "2027-05-31"),
    ];
    database.terms = (1..)
        .zip(terms)
        .map(|(number, (start, end))| Term {
            id: id(number),
            range: LocalDateRange {
                start: date(start),
                end: date(end),
            },
            ..template.clone()
        })
        .collect();
    let mut period = |today: &str, period: Option<AbsencePeriod>| {
        database.settings.absence_settings_customized = Some(true);
        database.settings.absence_period = period;
        let summary = absence_summary(&database, timetable_id, &calendar, date(today));
        summary.period.start.to_string()
    };
    assert_eq!(period("2026-10-13", None), "2026-09-21");
    assert_eq!(period("2027-01-10", None), "2026-09-01");
    assert_eq!(
        period("2026-10-13", Some(AbsencePeriod::Term(id(3)))),
        "2027-02-01"
    );
    assert_eq!(
        period("2026-10-13", Some(AbsencePeriod::Term(id(4)))),
        "2026-09-21"
    );
    assert_eq!(
        period("2026-10-13", Some(AbsencePeriod::SchoolYear)),
        "2026-09-01"
    );
}

#[test]
fn absence_settings_come_from_the_school_type_until_the_user_chooses() {
    let mut settings = AppSettings::untouched();
    settings.absence_tracking_enabled = Some(true);
    settings.absence_default_allowance = Some(9);
    let of = |settings: &AppSettings| {
        let found = AbsenceSettings::of(settings);
        (
            found.is_enabled,
            found.mode,
            found.default_allowance,
            found.period,
        )
    };
    use AbsenceMode::{Overall, PerCourse};
    use AbsencePeriod::{CurrentTerm, SchoolYear};
    for (profile, expected) in [
        (Profile::University, (true, PerCourse, Some(2), CurrentTerm)),
        (Profile::Secondary, (false, Overall, None, SchoolYear)),
        (Profile::Elementary, (false, Overall, None, SchoolYear)),
        (Profile::Other, (false, PerCourse, None, CurrentTerm)),
        (
            Profile::Unknown("x".into()),
            (false, PerCourse, None, CurrentTerm),
        ),
    ] {
        settings.profile = profile;
        assert_eq!(of(&settings), expected);
    }
    settings.profile = Profile::Secondary;
    settings.absence_settings_customized = Some(true);
    assert_eq!(of(&settings), (true, Overall, Some(9), SchoolYear));
    settings.absence_mode = Some(AbsenceMode::Unknown("x".into()));
    assert_eq!(of(&settings).1, PerCourse);
}

#[test]
fn averages_round_half_up_once() {
    let mut database = database("mobile-golden/secondary.database.json");
    let timetable_id = database.timetables[0].id;
    let mut subjects: Vec<_> = database.subjects.iter().map(|subject| subject.id).collect();
    subjects.sort();
    let template = database.grades[0].clone();
    let mut summary = |grades: &[(usize, i64, i64)]| {
        database.grades = (1..)
            .zip(grades)
            .map(|(number, (subject, value, weight))| Grade {
                id: id(number),
                subject_id: subjects[*subject],
                value_hundredths: *value,
                weight_hundredths: *weight,
                ..template.clone()
            })
            .collect();
        let summary = grade_summary(
            &database,
            timetable_id,
            GradePeriod::All,
            date("2026-10-13"),
        );
        let averages = summary
            .subjects
            .iter()
            .map(|subject| (subject.average, subject.count));
        (summary.overall, averages.collect::<Vec<_>>())
    };
    assert_eq!(summary(&[]), (None, vec![]));
    assert_eq!(
        summary(&[(0, 100, 100), (0, 201, 100)]),
        (Some(151), vec![(151, 2)])
    );
    assert_eq!(
        summary(&[(0, 100, 300), (0, 201, 100)]),
        (Some(125), vec![(125, 2)])
    );
    // The mean of 1/3 and 2/3 of a hundredth is exactly a half.
    assert_eq!(
        summary(&[(0, 1, 100), (0, 0, 200), (1, 1, 200), (1, 0, 100)]).0,
        Some(1)
    );
    // The mean of the subjects before rounding: (100.5 + 200) / 2, not (101 + 200) / 2.
    assert_eq!(
        summary(&[(0, 100, 1), (0, 101, 1), (1, 200, 1)]).0,
        Some(150)
    );
    // 281, 103 1/2, 299 1/3 and 154 1/6 make exactly 209 1/2, but a little less when added as binary fractions.
    let half = [
        (0, 281, 3),
        (1, 103, 3),
        (1, 104, 3),
        (2, 299, 2),
        (2, 300, 1),
        (3, 154, 5),
        (3, 155, 1),
    ];
    assert_eq!(summary(&half).0, Some(210));
    // Damaged grades are left out.
    let damaged = [
        (0, 300, 100),
        (0, -1, 100),
        (0, 100_001, 100),
        (0, 100, 0),
        (0, 100, 10_001),
    ];
    assert_eq!(summary(&damaged), (Some(300), vec![(300, 1)]));
}

/// One task due on Tuesday, 13 October 2026, at 12:00, and one rule for homework, an hour before.
fn one_task() -> (Database, Calendar, i64) {
    let mut database = database("mobile-golden/secondary.database.json");
    let mut task = database.tasks[0].clone();
    task.kind = "homework".into();
    task.completed_at = None;
    task.linked_lesson = None;
    task.reminder_override = None;
    let due = Json::parse(br#"{"kind":"dateTime","date":"2026-10-13","time":"12:00"}"#).unwrap();
    task.due = Some(JsonCodec::from_json(&due).unwrap());
    database.tasks = vec![task];
    database.exams.clear();
    database.lessons.clear();
    database.overrides.clear();
    database.settings.global_quiet_hours = None;
    let mut rule = database.reminder_rules[0].clone();
    rule.target = "homework".into();
    rule.offsets = vec![ReminderOffset::MinutesBefore { minutes: 60 }];
    rule.follow_up = Some(FollowUp::AfterMinutes { minutes: 30 });
    rule.quiet_hours = None;
    rule.tier = DeliveryTier::Standard;
    rule.is_enabled = true;
    rule.meta.is_deleted = false;
    database.reminder_rules = vec![rule];
    let calendar = bratislava();
    let now = calendar.start_of_day(date("2026-10-13"));
    (database, calendar, now)
}

fn clocks(plan: &ReminderPlan) -> Vec<(String, bool)> {
    let all = plan.notifications.iter();
    all.map(|item| (item.local_fire.1.to_string(), item.is_follow_up))
        .collect()
}

#[test]
fn choices_of_one_task() {
    let (mut database, calendar, now) = one_task();
    let mut seen = |choices: Option<ReminderOverride>| {
        database.tasks[0].reminder_override = choices;
        clocks(&plan(&database, &calendar, now, &PlanOptions::default()))
    };
    let clock = |text: &str, is_follow_up| (text.to_owned(), is_follow_up);
    let choices = ReminderOverride {
        is_enabled: true,
        offsets: None,
        tier: None,
        follow_up: FollowUpOverride::Inherit,
    };
    let own_offsets = Some(vec![ReminderOffset::MinutesBefore { minutes: 120 }]);
    let of_rule = [clock("11:00", false), clock("11:30", true)];
    assert_eq!(seen(None), of_rule);
    assert_eq!(seen(Some(choices.clone())), of_rule);
    let silent = ReminderOverride {
        is_enabled: false,
        ..choices.clone()
    };
    assert_eq!(seen(Some(silent)), []);
    let once = ReminderOverride {
        follow_up: FollowUpOverride::None,
        ..choices.clone()
    };
    assert_eq!(seen(Some(once)), [clock("11:00", false)]);
    let own = ReminderOverride {
        offsets: own_offsets.clone(),
        follow_up: FollowUpOverride::Custom {
            follow_up: FollowUp::AfterMinutes { minutes: 15 },
        },
        ..choices.clone()
    };
    assert_eq!(
        seen(Some(own.clone())),
        [clock("10:00", false), clock("10:15", true)]
    );

    // Own offsets work without any rule too; everything else needs one.
    database.reminder_rules.clear();
    let mut seen = |choices: ReminderOverride| {
        database.tasks[0].reminder_override = Some(choices);
        let plan = plan(&database, &calendar, now, &PlanOptions::default());
        assert!(plan.notifications.iter().all(|item| item.rule_id.is_none()));
        clocks(&plan)
    };
    assert_eq!(seen(own), [clock("10:00", false), clock("10:15", true)]);
    let inherits = ReminderOverride {
        offsets: own_offsets,
        ..choices.clone()
    };
    assert_eq!(seen(inherits), [clock("10:00", false)]);
    assert_eq!(seen(choices), []);
}

/// Planned is what comes after now, up to and including the end.
#[test]
fn the_edges_of_the_planned_time() {
    let (mut database, calendar, now) = one_task();
    database.reminder_rules[0].follow_up = None;
    let day = date("2026-10-14");
    let at = |minutes| ReminderOffset::MinutesBefore { minutes };
    // From noon of the 14th back to midnight, a minute more, and midnight a day earlier, which is now.
    database.reminder_rules[0].offsets = vec![at(719), at(720), at(721), at(720 + 1440)];
    let time = "12:00".parse().unwrap();
    database.tasks[0].due = Some(TaskDue::DateTime { date: day, time });
    let options = PlanOptions {
        days: 1,
        ..PlanOptions::default()
    };
    let plan = plan(&database, &calendar, now, &options);
    assert_eq!(plan.horizon_end, calendar.start_of_day(day));
    assert_eq!(
        clocks(&plan),
        [("23:59".to_owned(), false), ("00:00".to_owned(), false)]
    );
    assert_eq!(plan.next_replan, plan.horizon_end);
    assert!(plan.dropped.is_empty());
}

/// Quiet until 02:30 on the night when 02:30 comes twice. A reminder between the two waits for the second one.
#[test]
fn quiet_hours_that_end_in_the_repeated_hour() {
    let (mut database, calendar, _) = one_task();
    let day = date("2026-10-25");
    database.settings.global_quiet_hours = Some(read(r#"{"start":"23:00","end":"02:30"}"#));
    let first_end = calendar.instant(day, "02:30".parse().unwrap());
    let time = "12:00".parse().unwrap();
    database.tasks[0].due = Some(TaskDue::DateTime { date: day, time });
    database.reminder_rules[0].follow_up = None;
    let wanted = first_end + 40 * 60_000;
    let minutes = (calendar.instant(day, time) - wanted) / 60_000;
    database.reminder_rules[0].offsets = vec![ReminderOffset::MinutesBefore { minutes }];
    let plan = plan(
        &database,
        &calendar,
        calendar.start_of_day(day),
        &PlanOptions::default(),
    );
    assert_eq!(plan.notifications[0].fire, first_end + 60 * 60_000);
}

#[test]
fn quiet_hours_include_their_start_only() {
    let contains = |hours: &str, clocks: [&str; 4]| {
        let hours: QuietHours = read(hours);
        clocks.map(|clock| hours.contains(clock.parse().unwrap()))
    };
    let night = contains(
        r#"{"start":"22:00","end":"07:00"}"#,
        ["21:59", "22:00", "06:59", "07:00"],
    );
    assert_eq!(night, [false, true, true, false]);
    let noon = contains(
        r#"{"start":"12:00","end":"13:00"}"#,
        ["11:59", "12:00", "12:59", "13:00"],
    );
    assert_eq!(noon, [false, true, true, false]);
    let never = contains(
        r#"{"start":"12:00","end":"12:00"}"#,
        ["00:00", "11:59", "12:00", "12:01"],
    );
    assert_eq!(never, [false; 4]);
}

/// The things for the first school day after the planned time can be due to be packed within it.
#[test]
fn bags_for_the_day_after() {
    let calendar = bratislava();
    let mut database = tuesday(&[("08:00", "08:45"), ("09:00", "09:45")]);
    database.lessons[0].bring_list = vec!["Atlas".into(), " Atlas ".into(), " ".into()];
    database.lessons[1].bring_list = vec!["Atlas".into(), "Compass".into()];
    let (other, _, _) = one_task();
    let mut rule = other.reminder_rules[0].clone();
    rule.target = ReminderTarget::PackTonight;
    let at = "19:00".parse().unwrap();
    rule.offsets = vec![ReminderOffset::DaysBefore { days: 2, at }];
    database.reminder_rules = vec![rule];
    database.tasks.clear();
    database.exams.clear();
    database.settings.global_quiet_hours = None;
    let now = calendar.instant(date("2026-10-11"), "10:00".parse().unwrap());
    let options = PlanOptions {
        days: 1,
        ..PlanOptions::default()
    };
    let plan = plan(&database, &calendar, now, &options);
    let [reminder] = &plan.notifications[..] else {
        panic!("{:?}", plan.notifications)
    };
    let day = date("2026-10-13");
    assert_eq!(reminder.source, ReminderSource::PackBag(day));
    assert_eq!(reminder.text.body.key, "reminder.packTonight.inDays");
    // The same thing for the same subject counts once.
    let subject = &database
        .subjects
        .iter()
        .find(|item| item.id == database.lessons[0].subject_id);
    let name = subject.unwrap().name.clone();
    let expected = [
        TextArg::Integer(2),
        TextArg::String(name),
        TextArg::Date(day),
    ];
    assert_eq!(reminder.text.body.args, expected);
}

#[test]
fn a_revision_session_says_from_when_to_when() {
    let (mut database, calendar, now) = one_task();
    database.tasks[0].kind = "study".into();
    database.tasks[0].duration_minutes = Some(45);
    database.reminder_rules[0].target = "study".into();
    database.reminder_rules[0].follow_up = None;
    let at = "18:00".parse().unwrap();
    let days = |days| ReminderOffset::DaysBefore { days, at };
    database.reminder_rules[0].offsets = vec![days(2), days(1)];
    let earlier = now - 3 * 86_400_000;
    let mut texts = |minutes| {
        database.tasks[0].duration_minutes = minutes;
        let plan = plan(&database, &calendar, earlier, &PlanOptions::default());
        let texts = plan.notifications.into_iter().map(|item| item.text.body);
        texts.map(|text| (text.key, text.args)).collect::<Vec<_>>()
    };
    let time = |text: &str| TextArg::Time(text.parse().unwrap());
    let day = || TextArg::Date(date("2026-10-13"));
    let from_to = [time("11:15"), time("12:00")];
    assert_eq!(
        texts(Some(45)),
        [
            (
                "reminder.study.inDays".to_owned(),
                [vec![day()], from_to.to_vec()].concat()
            ),
            ("reminder.study.tomorrow".to_owned(), from_to.to_vec()),
        ]
    );
    // A length that cannot be: only the end is known.
    for minutes in [None, Some(4), Some(601)] {
        assert_eq!(
            texts(minutes)[1],
            (
                "reminder.task.dueTomorrowAt".to_owned(),
                vec![time("12:00")]
            )
        );
    }
}

#[test]
fn impossible_offsets_are_reported() {
    let (mut database, calendar, now) = one_task();
    let unknown = Json::parse(br#"{"kind":"moonrise"}"#).unwrap();
    for (offset, reason) in [
        (
            ReminderOffset::MinutesBefore { minutes: -1 },
            DropReason::InvalidOffset,
        ),
        (
            ReminderOffset::MinutesBefore { minutes: i64::MAX },
            DropReason::InvalidOffset,
        ),
        (
            ReminderOffset::DaysBefore {
                days: -1,
                at: LocalTime::MIDNIGHT,
            },
            DropReason::InvalidOffset,
        ),
        (
            ReminderOffset::Unknown(unknown),
            DropReason::UnsupportedOffset,
        ),
    ] {
        database.reminder_rules[0].offsets = vec![offset];
        let plan = plan(&database, &calendar, now, &PlanOptions::default());
        assert!(plan.notifications.is_empty());
        let [dropped] = &plan.dropped[..] else {
            panic!("{:?}", plan.dropped)
        };
        assert_eq!((dropped.reason, dropped.fire), (reason, None));
    }
}

/// Lessons from 11:00 on would hold the reminder back until after 12:00. It comes when they start, and planning again
/// during the lessons must not bring it a second time.
#[test]
fn a_reminder_shown_before_the_lessons_does_not_come_back() {
    let (mut database, calendar, now) = one_task();
    let original = common::database("mobile-golden/secondary.database.json");
    let mut lesson = original.lessons[0].clone();
    let slot = Json::parse(br#"{"kind":"time","start":"10:30","end":"13:00"}"#).unwrap();
    lesson.slot = JsonCodec::from_json(&slot).unwrap();
    let day = Json::parse(br#"{"day":{"kind":"weekday","weekday":2}}"#).unwrap();
    lesson.occurrence = JsonCodec::from_json(&day).unwrap();
    database.lessons = vec![lesson];
    database.settings.quiet_during_lessons = Some(true);
    database.reminder_rules[0].follow_up = None;

    let clock = |text: &str| vec![(text.to_owned(), false)];
    let mut options = PlanOptions::default();
    let first = plan(&database, &calendar, now, &options);
    assert_eq!(clocks(&first), clock("10:30"));
    let start = first.notifications[0].fire;
    // Without the note that it was shown it comes at its own time.
    let again = plan(&database, &calendar, start, &options);
    assert_eq!(clocks(&again), clock("11:00"));
    options.shown_early.insert(first.notifications[0].id);
    let again = plan(&database, &calendar, start, &options);
    assert_eq!(clocks(&again), []);
}
