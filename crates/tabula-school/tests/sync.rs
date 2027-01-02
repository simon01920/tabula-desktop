// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules of the sync, one by one, with the cases of the mobile apps. What a whole sync makes, field by field, is in
//! `golden.rs`. "edupage" has lessons without dates, "ics" dated runs.

use std::collections::BTreeSet;

use proptest::prelude::*;
use proptest::sample::Index;
use tabula_core::calendar::Calendar;
use tabula_core::mutations::lessons::delete_lesson;
use tabula_core::mutations::validation::{Severity, validate};
use tabula_core::mutations::{EditError, Editing, Stored};
use tabula_core::sync::{HybridLogicalClock, merge_databases};
use tabula_core::{
    Absence, AppSettings, Database, DayKey, Hlc, Id, Json, JsonCodec, Lesson, LessonPatch,
    LessonValidity, LocalDate, LocalDateRange, LocalTime, Millis, OverrideChange, Record,
    ScheduleOverride, Subject, TaskItem, Timetable, Uuid, Weekday,
};
use tabula_school::matching::Matches;
use tabula_school::planner::{Answer, SchoolSyncError, SchoolSyncKind, SchoolSyncPlan, plan};
use tabula_school::sync::{
    SyncError, delete_school_data, previous_for_connecting, replace_impact, sync, sync_into,
    sync_retiring,
};
use tabula_school::{
    SchoolChange, SchoolChangeKind, SchoolExam, SchoolGrade, SchoolLesson, SchoolPart,
    SchoolSnapshot, SchoolSubject, SchoolTask, SchoolTimetable,
};

const SYSTEMS: [&str; 2] = ["edupage", "ics"];
const META: &str = r#"{"createdAt":"000000000000000-0000000000-0000000000000000","fieldClocks":{},"isDeleted":false,"updatedAt":"000000000000000-0000000000-0000000000000000"}"#;

fn date(text: &str) -> LocalDate {
    text.parse().expect("date")
}

/// A Monday.
fn start() -> LocalDate {
    date("2027-01-04")
}

fn today() -> LocalDate {
    date("2027-01-27")
}

fn next_week() -> LocalDate {
    date("2027-02-01")
}

fn range(from: &str, to: &str) -> LocalDateRange {
    LocalDateRange {
        start: date(from),
        end: date(to),
    }
}

fn whole<T>(items: Vec<T>) -> SchoolPart<T> {
    SchoolPart {
        items,
        range: None,
        dates: None,
    }
}

fn lesson(name: &str, weekday: Weekday, period: u16) -> SchoolLesson {
    let time = |minutes| Some(LocalTime::from_minute_of_day(minutes).expect("time"));
    SchoolLesson {
        external_id: format!("{name}|{}", weekday as u8),
        subject_id: name.to_owned(),
        weekday,
        cycle_weeks: None,
        period_id: None,
        span: 1,
        start: time(480 + period * 60),
        end: time(525 + period * 60),
        validity: None,
        room: None,
        building: None,
        teacher: None,
        lesson_type: None,
        groups: None,
    }
}

fn maths() -> SchoolLesson {
    lesson("Maths", Weekday::Monday, 0)
}
fn physics() -> SchoolLesson {
    lesson("Physics", Weekday::Monday, 1)
}
fn art() -> SchoolLesson {
    lesson("Art", Weekday::Tuesday, 0)
}

fn snapshot(source: &str, lessons: &[SchoolLesson]) -> SchoolSnapshot {
    let mut lessons = lessons.to_vec();
    for lesson in &mut lessons {
        if source == "ics" && lesson.validity.is_none() {
            lesson.validity = Some(range("2027-01-04", "2027-06-30"));
        }
    }
    let mut snapshot = SchoolSnapshot {
        version: 1,
        source: source.to_owned(),
        scope: "scope".to_owned(),
        name: "1.A".to_owned(),
        subjects: Vec::new(),
        timetable: None,
        changes: Some(whole(Vec::new())),
        grades: None,
        tasks: None,
        exams: None,
    };
    snapshot.add_subjects(lessons.iter().map(|lesson| SchoolSubject {
        external_id: lesson.subject_id.clone(),
        name: lesson.subject_id.clone(),
        short_name: None,
        credits: None,
    }));
    snapshot.timetable = Some(SchoolTimetable {
        periods: Vec::new(),
        days: Weekday::ALL[..5].iter().copied().collect(),
        week_cycle: None,
        lessons,
        range: None,
    });
    snapshot
}

fn all(source: &str) -> SchoolSnapshot {
    snapshot(source, &[maths(), physics(), art()])
}

/// A cancelled lesson.
fn cancel(external: &str, on: LocalDate, lesson: &SchoolLesson) -> SchoolChange {
    SchoolChange {
        external_id: external.to_owned(),
        date: on,
        kind: SchoolChangeKind::Cancel,
        lesson_id: Some(lesson.external_id.clone()),
        subject_id: None,
        period_id: None,
        span: None,
        start: None,
        end: None,
        room: None,
        building: None,
        teacher: None,
        note: None,
    }
}

/// With so many grades of maths, tasks of physics and exams of art.
fn with_parts(
    mut snapshot: SchoolSnapshot,
    grades: usize,
    tasks: usize,
    exams: usize,
) -> SchoolSnapshot {
    let grade = |number| SchoolGrade {
        external_id: format!("g{number}"),
        subject_id: "Maths".to_owned(),
        title: format!("G{number}"),
        value_hundredths: 100,
        weight_hundredths: 100,
        date: start(),
    };
    let task = |number| SchoolTask {
        external_id: format!("t{number}"),
        subject_id: Some("Physics".to_owned()),
        title: format!("T{number}"),
        kind: tabula_core::TaskKind::Homework,
        due: Some(start()),
        notes: Some("N".to_owned()),
    };
    let exam = |number| SchoolExam {
        external_id: format!("e{number}"),
        subject_id: Some("Art".to_owned()),
        title: format!("E{number}"),
        kind: tabula_core::ExamKind::Test,
        date: start(),
        notes: None,
    };
    snapshot.grades = Some(whole((0..grades).map(grade).collect()));
    snapshot.tasks = Some(whole((0..tasks).map(task).collect()));
    snapshot.exams = Some(whole((0..exams).map(exam).collect()));
    snapshot
}

#[derive(Clone)]
struct Device {
    database: Database,
    clock: HybridLogicalClock,
    now: i64,
}

impl Device {
    fn new(node: u64) -> Self {
        Device {
            database: Database::new(AppSettings::untouched()),
            clock: HybridLogicalClock::new(node, Hlc::ZERO),
            now: 1_800_000_000_000,
        }
    }

    /// With the first answer applied on the first day of school.
    fn connected(answer: &SchoolSnapshot) -> Self {
        let mut device = Device::new(1);
        device.sync_on(None, answer, start());
        device
    }

    fn change<T, E: From<EditError>>(
        &mut self,
        change: impl FnOnce(&mut Editing) -> Result<T, E>,
    ) -> Result<T, E> {
        self.now += 1000;
        let calendar = Calendar::new(|_| 3600, Weekday::Monday);
        let mut edit = Editing::new(&self.database, &self.clock, &calendar, self.now);
        let result = change(&mut edit)?;
        let applied = edit.finish()?;
        (self.database, self.clock) = (applied.database, applied.clock);
        Ok(result)
    }

    fn sync_on(
        &mut self,
        previous: Option<&SchoolSnapshot>,
        current: &SchoolSnapshot,
        today: LocalDate,
    ) {
        let answer = answer(previous, current, Some(today));
        self.change(|edit| sync(edit, &answer, None)).expect("sync");
    }

    fn put<E: Stored>(&mut self, record: &E) {
        self.change(|edit| edit.put(record)).expect("put");
    }

    fn stored(&self, lesson: &SchoolLesson, answer: &SchoolSnapshot) -> Lesson {
        self.find(&answer.id("lesson", &lesson.external_id))
    }

    fn find<E: Stored>(&self, id: &Id<E>) -> E {
        let mut records = E::all(&self.database).iter();
        records
            .find(|record| record.id() == *id)
            .expect("record")
            .clone()
    }

    fn note(&mut self, lesson: &SchoolLesson, answer: &SchoolSnapshot) {
        let mut stored = self.stored(lesson, answer);
        stored.notes = Some("mine".to_owned());
        self.put(&stored);
    }

    /// A change that the student made.
    fn own_change(
        &mut self,
        number: u8,
        change: OverrideChange,
        on: LocalDate,
        answer: &SchoolSnapshot,
    ) {
        self.put(&ScheduleOverride {
            id: Id::new(Uuid::from_random([number; 16])),
            meta: meta(),
            timetable_id: answer.timetable_id(),
            date: on,
            change,
            extra: Default::default(),
        });
    }

    fn delete_by_hand(&mut self, lesson: &SchoolLesson, answer: &SchoolSnapshot) {
        let id = answer.id("lesson", &lesson.external_id);
        self.change(|edit| delete_lesson(edit, id)).expect("delete");
    }

    fn delete_data(&mut self, previous: &SchoolSnapshot) {
        self.change(|edit| delete_school_data(edit, previous, today()))
            .expect("delete");
    }

    fn connect_again(&mut self, known: Option<SchoolSnapshot>, current: &SchoolSnapshot) {
        let previous = previous_for_connecting(known, current, &self.database, today());
        self.sync_on(previous.as_ref(), current, today());
    }

    fn live_lessons(&self) -> Vec<&Lesson> {
        let lessons = self.database.lessons.iter();
        lessons.filter(|lesson| !lesson.is_deleted()).collect()
    }

    /// The subjects of the lessons on one day.
    fn day(&self, day: LocalDate) -> Vec<String> {
        let takes_place = |lesson: &&Lesson| {
            let range = match &lesson.validity {
                LessonValidity::Range { range } => range.contains(day),
                _ => true,
            };
            range
                && lesson.occurrence.day
                    == DayKey::Weekday {
                        weekday: day.weekday(),
                    }
        };
        let lessons = self.live_lessons().into_iter().filter(takes_place);
        let mut names: Vec<_> = lessons
            .map(|lesson| self.find(&lesson.subject_id).name)
            .collect();
        names.sort();
        names
    }

    /// The subjects of the lessons in the week of a Monday.
    fn week(&self, monday: LocalDate) -> Vec<String> {
        let mut names: Vec<_> = (0..7)
            .flat_map(|day| self.day(monday.add_days(day)))
            .collect();
        names.sort();
        names
    }

    fn change_days(&self) -> Vec<LocalDate> {
        let changes = self.database.overrides.iter();
        changes
            .filter(|item| !item.is_deleted())
            .map(|item| item.date)
            .collect()
    }

    fn has_errors(&self) -> bool {
        let mut issues = validate(&self.database).into_iter();
        issues.any(|issue| issue.severity == Severity::Error)
    }
}

fn meta() -> tabula_core::EntityMeta {
    tabula_core::EntityMeta::created(Hlc::ZERO)
}

fn answer<'a>(
    previous: Option<&'a SchoolSnapshot>,
    current: &'a SchoolSnapshot,
    today: Option<LocalDate>,
) -> Answer<'a> {
    Answer {
        previous,
        current,
        is_confirmed: true,
        today,
    }
}

fn plan_of(
    device: &Device,
    previous: &SchoolSnapshot,
    current: &SchoolSnapshot,
    today: Option<LocalDate>,
) -> SchoolSyncPlan {
    let answer = answer(Some(previous), current, today);
    plan(&answer, &device.database, current.timetable_id()).expect("plan")
}

fn checked(
    previous: Option<&SchoolSnapshot>,
    current: &SchoolSnapshot,
    database: &Database,
) -> Result<SchoolSyncPlan, SchoolSyncError> {
    let answer = Answer {
        is_confirmed: false,
        ..answer(previous, current, None)
    };
    plan(&answer, database, current.timetable_id())
}

fn record<E: JsonCodec>(json: &str) -> E {
    let json = json.replace("META", META);
    E::from_json(&Json::parse(json.as_bytes()).expect("JSON")).expect("record")
}

const OWN: &str = "00000000-0000-4000-8000-00000000000A";

/// The student's own timetable with the subjects " maths " and "History".
fn with_own_timetable(device: &mut Device) -> Id<Timetable> {
    let timetable: Timetable = record(&format!(
        r#"{{"id":"{OWN}","meta":META,"name":"Mine","sortIndex":0,"defaultView":"grid","density":"comfortable",
        "enabledDays":[1,2,3,4,5],"fieldVisibility":[],"rotation":{{"kind":"none"}},"rotationWeekStart":1,
        "timeStructure":{{"kind":"freeForm","defaultDurationMinutes":45}}}}"#
    ));
    device.put(&timetable);
    for (number, name) in [(1, " maths "), (2, "History")] {
        device.put(&record::<Subject>(&format!(
            r##"{{"id":"00000000-0000-4000-9000-00000000000{number}","meta":META,"timetableID":"{OWN}","name":"{name}","color":"#285AA0"}}"##
        )));
    }
    timetable.id
}

#[test]
fn what_the_student_edited_stays_and_what_the_school_changed_comes() {
    let first = all("edupage");
    let mut device = Device::connected(&first);
    let mut stored = device.stored(&maths(), &first);
    stored.room = Some("My room".to_owned());
    device.put(&stored);

    let mut moved = maths();
    moved.teacher = Some("New".to_owned());
    let second = snapshot("edupage", &[moved, physics(), art()]);
    device.sync_on(Some(&first), &second, today());
    let stored = device.stored(&maths(), &first);
    assert_eq!(stored.room.as_deref(), Some("My room"));
    assert_eq!(stored.teacher.as_deref(), Some("New"));
    assert!(plan_of(&device, &second, &second, Some(today())).is_empty());

    // Also a name: the student's stays until the school has another one.
    let id = first.id::<Subject>("subject", "Maths");
    let renamed = Subject {
        name: "M".to_owned(),
        ..device.find(&id)
    };
    device.put(&renamed);
    device.sync_on(Some(&second), &second, today());
    assert_eq!(device.find(&id).name, "M");
    let mut third = second.clone();
    third.subjects[0].name = "Mathematics".to_owned();
    device.sync_on(Some(&second), &third, today());
    assert_eq!(device.find(&id).name, "Mathematics");
}

#[test]
fn a_lesson_that_the_student_deleted_comes_back_only_when_it_is_new_at_the_school() {
    let first = all("edupage");
    let mut device = Device::connected(&first);
    device.delete_by_hand(&physics(), &first);
    let mut other = physics();
    other.room = Some("9".to_owned());
    let changed = snapshot("edupage", &[maths(), other, art()]);
    device.sync_on(Some(&first), &changed, start());
    assert!(device.stored(&physics(), &first).is_deleted());
    let without = snapshot("edupage", &[maths(), art()]);
    device.sync_on(Some(&changed), &without, start());
    device.sync_on(Some(&without), &first, start());
    assert!(!device.stored(&physics(), &first).is_deleted());
}

/// The lesson that the student edited and the school removed.
#[test]
fn a_removed_lesson_ends_yesterday_with_the_notes_on_it() {
    for source in SYSTEMS {
        let first = all(source);
        let mut device = Device::connected(&first);
        device.note(&maths(), &first);
        // Maths moves to Friday, art is dropped.
        let moved = lesson("Maths", Weekday::Friday, 3);
        let second = snapshot(source, &[moved.clone(), physics()]);
        let plan = plan_of(&device, &first, &second, Some(today()));
        assert_eq!(plan.deleted_lessons, []);
        assert_eq!(plan.counts[&SchoolSyncKind::Lessons].removed, 2);
        device.sync_on(Some(&first), &second, today());
        assert_eq!(
            device.week(start()),
            ["Art", "Maths", "Physics"],
            "{source}"
        );
        assert_eq!(device.week(next_week()), ["Maths", "Physics"]);
        assert_eq!(device.day(next_week()), ["Physics"]);
        for lesson in [maths(), moved] {
            let stored = device.stored(&lesson, &first);
            assert_eq!(
                stored.notes.as_deref(),
                Some("mine"),
                "the past and the lesson that moved"
            );
        }
        assert!(plan_of(&device, &second, &second, Some(today())).is_empty());

        // Nothing took place yet: it goes, whatever is on it.
        let mut device = Device::connected(&first);
        device.note(&maths(), &first);
        device.sync_on(
            Some(&first),
            &snapshot(source, &[physics(), art()]),
            start(),
        );
        assert_eq!(
            device.stored(&maths(), &first).is_deleted(),
            source == "ics"
        );
        assert_eq!(device.week(start()), ["Art", "Physics"]);
    }
}

#[test]
fn a_lesson_that_comes_back_after_a_gap_is_a_new_one() {
    let run = |from, to| SchoolLesson {
        validity: Some(range(from, to)),
        ..maths()
    };
    let first = snapshot("ics", &[run("2027-01-04", "2027-01-25"), physics()]);
    let second = snapshot("ics", &[run("2027-02-15", "2027-03-29"), physics()]);
    let mut device = Device::connected(&first);
    device.sync_on(Some(&first), &second, date("2027-02-10"));
    for (day, is_there) in [
        ("2027-01-04", true),
        ("2027-01-25", true),
        ("2027-02-01", false),
        ("2027-02-08", false),
        ("2027-02-15", true),
    ] {
        assert_eq!(
            device.day(date(day)).contains(&"Maths".to_owned()),
            is_there,
            "{day}"
        );
    }
    assert!(plan_of(&device, &second, &second, Some(date("2027-02-10"))).is_empty());
}

#[test]
fn a_feed_of_a_window_says_nothing_about_the_days_outside_it() {
    let feed = |lessons: &[SchoolLesson], from, to| {
        let mut feed = snapshot("ics", lessons);
        feed.timetable.as_mut().expect("timetable").range = Some(range(from, to));
        feed
    };
    let old = SchoolLesson {
        validity: Some(range("2027-01-04", "2027-01-11")),
        ..art()
    };
    let first = feed(&[maths(), physics(), old], "2027-01-04", "2027-01-31");
    let mut device = Device::connected(&first);
    let second = feed(&[maths(), physics()], "2027-01-18", "2027-02-14");
    let plan = plan_of(&device, &first, &second, None);
    assert!(plan.is_empty() && plan.counts[&SchoolSyncKind::Lessons].removed == 0);
    device.sync_on(Some(&first), &second, date("2027-01-18"));
    assert_eq!(device.week(start()), ["Art", "Maths", "Physics"]);
}

#[test]
fn an_answer_that_lost_much_has_to_be_confirmed() {
    let suspicious =
        |result: Result<SchoolSyncPlan, _>| result.err() == Some(SchoolSyncError::SuspiciousAnswer);
    let first = with_parts(all("edupage"), 4, 6, 6);
    let mut device = Device::connected(&first);
    // Numbered anew: as many lessons, but other ones.
    let mut renumbered = first.clone();
    for lesson in &mut renumbered.timetable.as_mut().expect("timetable").lessons {
        lesson.external_id.push('x');
    }
    assert!(suspicious(checked(
        Some(&first),
        &renumbered,
        &device.database
    )));
    for (grades, tasks, exams) in [(0, 6, 6), (4, 2, 6), (4, 6, 0)] {
        let fewer = with_parts(all("edupage"), grades, tasks, exams);
        assert!(suspicious(checked(Some(&first), &fewer, &device.database)));
    }
    let half = with_parts(all("edupage"), 2, 3, 3);
    assert!(checked(Some(&first), &half, &device.database).is_ok());
    // A short list changes a lot by itself.
    let small = with_parts(all("edupage"), 2, 4, 4);
    let none = with_parts(all("edupage"), 0, 0, 0);
    assert!(checked(Some(&small), &none, &device.database).is_ok());
    // What was not read is not gone.
    let mut later = first.clone();
    let tasks = later.tasks.as_mut().expect("tasks");
    (tasks.items, tasks.range) = (Vec::new(), Some(range("2027-03-01", "2027-03-31")));
    assert!(checked(Some(&first), &later, &device.database).is_ok());
    let empty = snapshot("edupage", &[]);
    assert!(suspicious(checked(Some(&first), &empty, &device.database)));
    let nothing = checked(None, &empty, &Database::new(AppSettings::untouched()));
    assert_eq!(nothing.err(), Some(SchoolSyncError::NoLessons));

    // Refused, it changes nothing.
    let before = device.database.clone();
    let refused = Answer {
        is_confirmed: false,
        ..answer(Some(&first), &empty, Some(today()))
    };
    let refused = device.change(|edit| sync(edit, &refused, None));
    assert_eq!(
        refused,
        Err(SyncError::School(SchoolSyncError::SuspiciousAnswer))
    );
    assert_eq!(device.database, before);
}

#[test]
fn a_deleted_timetable_comes_back_by_connecting_and_not_by_a_refresh() {
    let first = all("edupage");
    let mut device = Device::connected(&first);
    with_own_timetable(&mut device);
    let id = first.timetable_id();
    assert_eq!(device.database.settings.active_timetable_id, Some(id));
    let delete =
        |edit: &mut Editing| tabula_core::mutations::timetables::delete_timetable(edit, id);
    device.change(delete).expect("delete");
    let refresh = plan(&answer(Some(&first), &first, None), &device.database, id);
    assert_eq!(refresh.err(), Some(SchoolSyncError::TimetableDeleted));
    device.connect_again(None, &first);
    assert_eq!(device.week(next_week()), ["Art", "Maths", "Physics"]);
    assert_eq!(device.database.settings.active_timetable_id, Some(id));
}

#[test]
fn a_second_device_only_gets_what_is_missing() {
    let first = all("edupage");
    let mut device = Device::connected(&first);
    device.delete_by_hand(&physics(), &first);
    device.note(&maths(), &first);
    let extra = lesson("Music", Weekday::Friday, 0);
    let more = snapshot("edupage", &[maths(), physics(), art(), extra.clone()]);
    let plan = plan(
        &answer(None, &more, Some(today())),
        &device.database,
        more.timetable_id(),
    );
    let plan = plan.expect("plan");
    let ids: Vec<_> = plan.lessons.iter().map(|lesson| lesson.id).collect();
    assert_eq!(ids, [more.id("lesson", &extra.external_id)]);
    assert!(plan.timetables.is_empty() && plan.deleted_lessons.is_empty());
}

#[test]
fn what_the_student_touched_stays_when_the_school_removes_it() {
    let first = with_parts(all("edupage"), 3, 4, 3);
    let mut device = Device::connected(&first);
    let task = |number: usize| first.id::<TaskItem>("task", &format!("t{number}"));
    let mut ticked = device.find(&task(0));
    ticked.completed_at = Millis::new(0);
    device.put(&ticked);
    let mut noted = device.find(&task(1));
    noted.notes = Some("mine".to_owned());
    device.put(&noted);
    let mut exam = device.find(&first.id::<tabula_core::Exam>("exam", "e0"));
    exam.topics = vec!["algebra".to_owned()];
    device.put(&exam);
    let mut grade = device.find(&first.id::<tabula_core::Grade>("grade", "g0"));
    grade.weight_hundredths = 300;
    device.put(&grade);

    let none = with_parts(all("edupage"), 0, 0, 0);
    device.sync_on(Some(&first), &none, today());
    fn left<E: Record>(records: &[E], title: impl Fn(&E) -> &str) -> Vec<String> {
        let live = records.iter().filter(|record| !record.is_deleted());
        let mut titles: Vec<_> = live.map(|record| title(record).to_owned()).collect();
        titles.sort();
        titles
    }
    assert_eq!(
        left(&device.database.tasks, |task| &task.title),
        ["T0", "T1"]
    );
    assert_eq!(left(&device.database.exams, |exam| &exam.title), ["E0"]);
    assert_eq!(left(&device.database.grades, |grade| &grade.title), ["G0"]);
    // What went keeps no text.
    let gone = device
        .database
        .tasks
        .iter()
        .filter(|task| task.is_deleted());
    assert!(
        gone.clone().count() == 2
            && gone
                .clone()
                .all(|task| task.title.is_empty() && task.notes.is_none())
    );
    assert!(
        device
            .database
            .grades
            .iter()
            .all(|grade| grade.is_deleted() == grade.title.is_empty())
    );
    assert!(
        device
            .database
            .exams
            .iter()
            .all(|exam| exam.is_deleted() == exam.title.is_empty())
    );
}

#[test]
fn a_day_that_was_not_read_keeps_its_changes() {
    let mut first = all("edupage");
    first.changes = Some(whole(vec![cancel("x", start(), &maths())]));
    let device = Device::connected(&first);
    let read = |day| {
        let mut next = first.clone();
        next.changes = Some(SchoolPart {
            dates: Some(BTreeSet::from([day])),
            ..whole(Vec::new())
        });
        plan_of(&device, &first, &next, None)
            .deleted_overrides
            .len()
    };
    assert_eq!((read(start().add_days(1)), read(start())), (0, 1));
}

#[test]
fn a_subject_that_something_uses_stays() {
    let first = all("edupage");
    let mut device = Device::connected(&first);
    let absence: Absence = record(&format!(
        r#"{{"id":"{}","meta":META,"timetableID":"{}","lessonID":"{}","date":"2027-01-05","subjectID":"{}","status":"unexcused"}}"#,
        tabula_core::absence_id(first.id("lesson", &art().external_id), date("2027-01-05")),
        first.timetable_id(),
        first.id::<Lesson>("lesson", &art().external_id),
        first.id::<Subject>("subject", "Art"),
    ));
    device.put(&absence);
    let second = snapshot("edupage", &[maths()]);
    let plan = plan_of(&device, &first, &second, None);
    assert_eq!(plan.deleted_subjects, [first.id("subject", "Physics")]);
}

#[test]
fn a_change_of_the_student_wins_while_it_exists() {
    let mut first = all("edupage");
    let day = date("2027-02-01");
    first.changes = Some(whole(vec![cancel("x", day, &maths())]));
    let school: Id<ScheduleOverride> = first.id("change", "x");
    let own: Id<ScheduleOverride> = Id::new(Uuid::from_random([7; 16]));
    let change = || OverrideChange::ModifyLesson {
        lesson_id: first.id("lesson", &maths().external_id),
        patch: LessonPatch {
            room: Some("Lab".to_owned()),
            ..LessonPatch::default()
        },
    };
    for deletes_the_schools_first in [false, true] {
        let mut device = Device::connected(&first);
        assert!(!device.find(&school).is_deleted());
        if deletes_the_schools_first {
            device.change(|edit| edit.delete(school)).expect("delete");
        }
        device.own_change(7, change(), day, &first);
        device.sync_on(Some(&first), &first, start());
        assert!(device.find(&school).is_deleted());
        device.change(|edit| edit.delete(own)).expect("delete");
        device.sync_on(Some(&first), &first, start());
        // It comes back when it only gave way, not when the student had deleted it.
        assert_eq!(device.find(&school).is_deleted(), deletes_the_schools_first);
        assert!(plan_of(&device, &first, &first, Some(start())).is_empty());
    }
}

#[test]
fn a_synced_timetable_takes_the_place_of_another_and_its_records() {
    let first = all("edupage");
    let id = first.timetable_id();
    let mut device = Device::new(1);
    let old = with_own_timetable(&mut device);
    let grade = |number, title, subject| {
        record::<tabula_core::Grade>(&format!(
            r#"{{"id":"00000000-0000-4000-A000-00000000000{number}","meta":META,"timetableID":"{OWN}","title":"{title}","date":"2027-01-05",
            "subjectID":"00000000-0000-4000-9000-00000000000{subject}","valueHundredths":100,"weightHundredths":100}}"#
        ))
    };
    let (typed, gone) = (grade(1, "Typed", 1), grade(2, "Gone", 2));
    device.put(&typed);
    device.put(&gone);
    assert_eq!(replace_impact(&first, old, &device.database), (1, 0));
    let connect = answer(None, &first, Some(today()));
    device
        .change(|edit| sync(edit, &connect, Some(old)))
        .expect("replace");
    assert!(device.find(&old).is_deleted() && device.find(&gone.id).is_deleted());
    let moved = device.find(&typed.id);
    assert_eq!(
        (moved.timetable_id, moved.subject_id),
        (id, first.id("subject", "Maths"))
    );
    assert_eq!(device.database.settings.active_timetable_id, Some(id));
    assert!(!device.has_errors());

    // In the place of itself it is a refresh, and one that is gone cannot be replaced.
    let before = device.database.clone();
    let again = answer(Some(&first), &first, Some(today()));
    device
        .change(|edit| sync(edit, &again, Some(id)))
        .expect("refresh");
    assert_eq!(device.database, before);
    let refused = device.change(|edit| sync(edit, &again, Some(old)));
    assert!(matches!(
        refused,
        Err(SyncError::Edit(EditError::NotFound { .. }))
    ));
}

#[test]
fn another_class_does_not_bring_the_same_grades_twice() {
    let first = with_parts(all("edupage"), 3, 0, 0);
    let mut device = Device::connected(&first);
    let mut second = with_parts(all("edupage"), 3, 0, 0);
    second.scope = "other".to_owned();
    let connect = answer(None, &second, Some(today()));
    device
        .change(|edit| sync_retiring(edit, &connect, &first, None))
        .expect("change class");
    let grades = device
        .database
        .grades
        .iter()
        .filter(|grade| !grade.is_deleted());
    let places: Vec<_> = grades.map(|grade| grade.timetable_id).collect();
    assert_eq!(places, [second.timetable_id(); 3]);
}

#[test]
fn grades_go_into_the_students_own_timetable_and_out_again() {
    let mut first = with_parts(all("mais"), 2, 1, 1);
    let mut device = Device::new(1);
    let own = with_own_timetable(&mut device);
    let before = device.database.clone();
    let into = |device: &mut Device, answer: &Answer, matches: &Matches| {
        device.change(|edit| sync_into(edit, answer, own, matches, &BTreeSet::new(), true))
    };
    let refused = into(&mut device, &answer(None, &first, None), &Matches::new());
    assert_eq!(
        refused,
        Err(SyncError::School(SchoolSyncError::OwnTimetable))
    );
    (first.timetable, first.changes) = (None, None);
    let plan = into(&mut device, &answer(None, &first, None), &Matches::new()).expect("sync");
    let maths = before.subjects[0].id;
    assert!(
        device
            .database
            .grades
            .iter()
            .all(|grade| grade.subject_id == maths)
    );
    assert_eq!(plan.subject_matches["Maths"], maths);
    let unmatched: Vec<_> = plan
        .unmatched_subjects
        .iter()
        .map(|subject| &*subject.name)
        .collect();
    assert_eq!(unmatched, ["Physics", "Art"]);

    // Out: what the student had is as it was, and connecting again brings everything back.
    let emptied = first.emptied();
    let out = answer(Some(&first), &emptied, None);
    into(&mut device, &out, &plan.subject_matches).expect("out");
    let live = device
        .database
        .subjects
        .iter()
        .filter(|subject| !subject.is_deleted());
    assert_eq!(live.cloned().collect::<Vec<_>>(), before.subjects);
    assert_eq!(device.database.timetables, before.timetables);
    let grades = |device: &Device| {
        device
            .database
            .grades
            .iter()
            .filter(|grade| !grade.is_deleted())
            .count()
    };
    assert_eq!(grades(&device), 0);
    into(&mut device, &answer(None, &first, None), &Matches::new()).expect("again");
    assert_eq!(grades(&device), 2);
}

// Delete, and connect again.

#[test]
fn untouched_lessons_go_completely() {
    for source in SYSTEMS {
        let first = all(source);
        let mut device = Device::connected(&first);
        // An answer in between dropped physics: it only ended, and the last answer does not know it.
        let mut fewer = snapshot(source, &[maths(), art()]);
        fewer.changes = Some(whole(vec![cancel("x", date("2027-01-11"), &maths())]));
        device.sync_on(Some(&first), &fewer, date("2027-01-20"));
        assert_eq!(device.week(start()), ["Art", "Maths", "Physics"]);
        let own = Lesson {
            id: Id::new(Uuid::from_random([9; 16])),
            ..device.stored(&maths(), &first)
        };
        device.put(&own);
        device.delete_data(&fewer);
        let left: Vec<_> = device
            .live_lessons()
            .iter()
            .map(|lesson| lesson.id)
            .collect();
        assert_eq!(left, [own.id], "{source}");
        assert_eq!(device.change_days(), []);
    }
}

#[test]
fn a_lesson_with_a_note_keeps_its_past() {
    for source in SYSTEMS {
        let first = all(source);
        let mut device = Device::connected(&first);
        device.note(&maths(), &first);
        device.delete_data(&first);
        assert_eq!(device.week(start()), ["Maths"]);
        assert!(device.week(next_week()).is_empty());
        let stored = device.stored(&maths(), &first);
        assert_eq!(stored.notes.as_deref(), Some("mine"));
        let live = device
            .database
            .subjects
            .iter()
            .filter(|subject| !subject.is_deleted());
        assert_eq!(
            live.map(|subject| &*subject.name).collect::<Vec<_>>(),
            ["Maths"]
        );

        // Things to bring count too; an empty note does not.
        for (notes, bring, left) in [("", vec!["brush".to_owned()], 1), (" ", Vec::new(), 0)] {
            let mut device = Device::connected(&first);
            let mut stored = device.stored(&art(), &first);
            (stored.notes, stored.bring_list) = (Some(notes.to_owned()), bring);
            device.put(&stored);
            device.delete_data(&first);
            assert_eq!(device.live_lessons().len(), left);
        }
    }
}

#[test]
fn a_change_of_the_student_keeps_only_the_past_of_a_lesson() {
    for source in SYSTEMS {
        let first = all(source);
        let lesson_id = first.id("lesson", &maths().external_id);
        let patch = LessonPatch {
            room: Some("9".to_owned()),
            ..LessonPatch::default()
        };
        for change in [
            OverrideChange::CancelLesson { lesson_id },
            OverrideChange::ModifyLesson { lesson_id, patch },
        ] {
            for (on, left) in [
                (next_week(), vec![]),
                (date("2027-01-11"), vec![date("2027-01-11")]),
            ] {
                let mut device = Device::connected(&first);
                device.own_change(3, change.clone(), on, &first);
                device.delete_data(&first);
                assert_eq!(device.week(start()), ["Maths"]);
                assert!(device.week(next_week()).is_empty());
                assert_eq!(device.change_days(), left);
            }
        }
        // A whole day that the student cancelled is their own.
        let mut device = Device::connected(&first);
        device.own_change(
            3,
            OverrideChange::CancelDay { note: None },
            next_week(),
            &first,
        );
        device.delete_data(&first);
        assert!(device.live_lessons().is_empty() && device.change_days().len() == 1);
    }
}

#[test]
fn a_past_that_stays_keeps_the_changes_of_the_school() {
    for source in SYSTEMS {
        let first = all(source);
        let mut changed = first.clone();
        let days = [date("2027-01-11"), next_week()];
        let changes = days.iter().enumerate().flat_map(|(number, day)| {
            [
                cancel(&format!("m{number}"), *day, &maths()),
                cancel(&format!("p{number}"), *day, &physics()),
            ]
        });
        changed.changes = Some(whole(changes.collect()));
        let mut device = Device::connected(&first);
        device.note(&maths(), &first);
        device.sync_on(Some(&first), &changed, start());
        assert_eq!(device.change_days().len(), 4);
        device.delete_data(&changed);
        assert_eq!(device.change_days(), [days[0]]);
    }
}

#[test]
fn a_touched_lesson_that_has_not_started_goes() {
    let later = SchoolLesson {
        validity: Some(range("2027-02-01", "2027-06-30")),
        ..lesson("Later", Weekday::Monday, 2)
    };
    let current = snapshot("ics", &[maths(), later.clone()]);
    let mut device = Device::connected(&current);
    device.note(&later, &current);
    device.delete_data(&current);
    assert!(device.live_lessons().is_empty());
}

#[test]
fn connecting_again_brings_everything_back_once() {
    for source in SYSTEMS {
        let first = all(source);
        for known in [None, Some(snapshot(source, &[maths()]))] {
            let mut device = Device::connected(&first);
            device.delete_by_hand(&physics(), &first);
            device.sync_on(Some(&first), &first, today());
            assert_eq!(device.week(next_week()), ["Art", "Maths"]);
            device.note(&maths(), &first);
            device.delete_data(&first);
            device.connect_again(known, &first);
            assert_eq!(
                device.week(next_week()),
                ["Art", "Maths", "Physics"],
                "{source}"
            );
            assert_eq!(device.week(start()), ["Maths"]);
            device.delete_data(&first);
            device.connect_again(None, &first);
            assert_eq!(device.week(next_week()), ["Art", "Maths", "Physics"]);
            let again =
                previous_for_connecting(Some(first.clone()), &first, &device.database, today());
            assert_eq!(again, Some(first.clone()), "the usual refresh");
        }
    }
}

#[test]
fn connecting_again_keeps_the_grades_that_the_student_changed() {
    let first = with_parts(all("edupage"), 2, 0, 0);
    let mut device = Device::connected(&first);
    let mut grade = device.find(&first.id::<tabula_core::Grade>("grade", "g0"));
    grade.weight_hundredths = 300;
    device.put(&grade);
    let weights = |device: &Device| {
        let live = device
            .database
            .grades
            .iter()
            .filter(|grade| !grade.is_deleted());
        let mut weights: Vec<_> = live
            .map(|grade| (grade.title.clone(), grade.weight_hundredths))
            .collect();
        weights.sort();
        weights
    };
    device.delete_data(&first);
    assert_eq!(weights(&device), [("G0".to_owned(), 300)]);
    device.connect_again(None, &first);
    assert_eq!(
        weights(&device),
        [("G0".to_owned(), 300), ("G1".to_owned(), 100)]
    );
}

/// Another device keeps the connection, or it was removed without its data.
#[test]
fn one_lesson_deleted_by_hand_stays_deleted_when_connecting_again() {
    for source in SYSTEMS {
        let first = all(source);
        for known in [None, Some(first.clone())] {
            let mut device = Device::connected(&first);
            device.delete_by_hand(&physics(), &first);
            device.note(&maths(), &first);
            device.connect_again(known, &first);
            assert_eq!(device.week(next_week()), ["Art", "Maths"], "{source}");
            device.sync_on(Some(&first), &first, today());
            assert_eq!(device.week(next_week()), ["Art", "Maths"]);
        }
    }
}

// Random answers.

/// Which of the lessons an answer has, when they are, and the numbers of its grades, tasks and exams.
#[derive(Clone, Debug)]
struct Random {
    lessons: Vec<(bool, u8, u8)>,
    parts: (usize, usize, usize),
    cancels: bool,
}

fn random() -> impl Strategy<Value = Random> {
    let lessons = prop::collection::vec((prop::bool::weighted(0.75), 0..20u8, 0..20u8), 6);
    (lessons, (0..5usize, 0..5usize, 0..5usize), any::<bool>()).prop_map(
        |(lessons, parts, cancels)| Random {
            lessons,
            parts,
            cancels,
        },
    )
}

const NAMES: [&str; 6] = ["Maths", "Physics", "Art", "Music", "Sport", "History"];

impl Random {
    /// `is_dated`: each lesson runs for some weeks of its own.
    fn answer(&self, is_dated: bool) -> SchoolSnapshot {
        let weekdays = [Weekday::Monday, Weekday::Tuesday, Weekday::Wednesday];
        let lessons = self
            .lessons
            .iter()
            .enumerate()
            .filter(|(_, (is_there, ..))| *is_there);
        let lessons = lessons.map(|(number, (_, from, weeks))| {
            let from = start().add_days(7 * i64::from(*from));
            SchoolLesson {
                validity: is_dated.then(|| LocalDateRange {
                    start: from,
                    end: from.add_days(7 * i64::from(*weeks) + 6),
                }),
                room: (!is_dated).then(|| from.to_string()),
                ..lesson(NAMES[number], weekdays[number % 3], number as u16)
            }
        });
        let lessons: Vec<_> = lessons.collect();
        let mut answer = snapshot("edupage", &lessons);
        if self.cancels
            && let Some(first) = lessons.first()
        {
            answer.changes = Some(whole(vec![cancel(&first.external_id, next_week(), first)]));
        }
        with_parts(answer, self.parts.0, self.parts.1, self.parts.2)
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// The same answer twice changes nothing, the data stays valid, and what is the student's stays as it is.
    #[test]
    fn refreshes_are_idempotent_and_leave_what_is_the_students(
        answers in prop::collection::vec((random(), any::<Index>(), 0..4u8), 1..6),
        is_dated in any::<bool>(),
    ) {
        let mut device = Device::new(1);
        with_own_timetable(&mut device);
        let own = |device: &Device| {
            let own = device.database.subjects.iter().filter(|item| item.timetable_id.to_string() == OWN);
            own.cloned().collect::<Vec<_>>()
        };
        let before = own(&device);
        let mut previous: Option<SchoolSnapshot> = None;
        let mut today = start();
        for (random, pick, edit) in answers {
            let current = random.answer(is_dated);
            device.sync_on(previous.as_ref(), &current, today);
            let kept = current.keeping_unread(previous.as_ref());
            // The plan may name a dated lesson that has ended, like the mobile core; storing that changes nothing.
            let is_empty = plan_of(&device, &kept, &current, Some(today)).is_empty();
            prop_assert!(is_dated || is_empty);
            let twice = device.clone();
            device.sync_on(Some(&kept), &current, today);
            prop_assert_eq!(&twice.database, &device.database);
            prop_assert!(!device.has_errors());
            prop_assert_eq!(own(&device), before.clone());

            let live: Vec<_> = device.live_lessons().into_iter().cloned().collect();
            if !live.is_empty() {
                let mut lesson = pick.get(&live).clone();
                match edit {
                    0 => lesson.notes = Some("mine".to_owned()),
                    1 => lesson.room = Some("My room".to_owned()),
                    2 => lesson.meta.is_deleted = true,
                    _ => {}
                }
                device.put(&lesson);
                // None of it is undone by the same answer.
                device.sync_on(Some(&kept), &current, today);
                let after = device.find(&lesson.id);
                prop_assert_eq!(&after.room, &lesson.room);
                prop_assert_eq!(&after.notes, &lesson.notes);
                prop_assert_eq!(after.is_deleted(), lesson.is_deleted());
            }
            previous = Some(kept);
            today = today.add_days(7);
        }
    }

    /// Whatever the school sends, the days before today show what they showed.
    #[test]
    fn a_refresh_never_changes_a_day_before_today(
        answers in prop::collection::vec((random(), 1..15i64), 2..8),
    ) {
        let mut device = Device::new(1);
        let mut previous: Option<SchoolSnapshot> = None;
        let mut today = start();
        for (random, days) in answers {
            let current = random.answer(true);
            let past = |device: &Device| {
                let days = (0..start().days_until(today)).map(|day| start().add_days(day));
                days.map(|day| device.day(day)).collect::<Vec<_>>()
            };
            let before = past(&device);
            device.sync_on(previous.as_ref(), &current, today);
            prop_assert_eq!(past(&device), before);
            previous = Some(current.keeping_unread(previous.as_ref()));
            today = today.add_days(days);
        }
    }

    /// Two devices with the same answers, edits on one of them, a merge after each step: both end with the same data.
    #[test]
    fn two_devices_agree_after_merging(
        answers in prop::collection::vec((random(), any::<bool>(), any::<Option<Index>>()), 1..6),
    ) {
        let (mut a, mut b) = (Device::new(1), Device::new(2));
        let (mut last_a, mut last_b): (Option<SchoolSnapshot>, Option<SchoolSnapshot>) = (None, None);
        for (step, (random, b_refreshes, deletes)) in answers.into_iter().enumerate() {
            let current = random.answer(false);
            a.sync_on(last_a.as_ref(), &current, start());
            last_a = Some(current.keeping_unread(last_a.as_ref()));
            let live: Vec<_> = a.live_lessons().into_iter().map(|lesson| lesson.id).collect();
            if let Some(pick) = deletes && !live.is_empty() {
                let id = *pick.get(&live);
                a.change(|edit| delete_lesson(edit, id)).expect("delete");
            }
            b.database = merge_databases(&b.database, &a.database).expect("merge");
            b.clock.receive(a.database.latest_timestamp(), b.now);
            if step == 0 || b_refreshes {
                b.sync_on(last_b.as_ref(), &current, start());
                last_b = Some(current.keeping_unread(last_b.as_ref()));
            }
            a.database = merge_databases(&a.database, &b.database).expect("merge");
            a.clock.receive(b.database.latest_timestamp(), a.now);
            b.database = merge_databases(&b.database, &a.database).expect("merge");
            prop_assert_eq!(a.database.to_json(), b.database.to_json());
            prop_assert!(!a.has_errors());
            let kept = last_a.clone().expect("answer");
            prop_assert!(plan_of(&a, &kept, &current, Some(start())).is_empty());
        }
    }
}
