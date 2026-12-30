// SPDX-License-Identifier: AGPL-3.0-only
//! The scheduler against the system in memory, on the `secondary` fixture.

use tabula_core::{
    Database, FollowUpOverride, Id, Millis, QuietHours, ReminderOffset, TaskDue, TaskItem, Weekday,
};

use super::*;
use crate::state::{calendar, fixture, zone};

/// Tuesday 2026-10-13 in Bratislava: 07:15 before school, 10:20 in a lesson that ends at 10:45, 15:00 after school.
const BEFORE_SCHOOL: i64 = 1_791_868_500_000;
const IN_LESSON: i64 = 1_791_879_600_000;
const AFTER_SCHOOL: i64 = 1_791_896_400_000;
const MINUTE: i64 = 60_000;

struct Setup {
    data: Database,
    calendar: Calendar,
    fake: Arc<Fake>,
    scheduler: Scheduler,
}

impl Setup {
    fn new(now: i64) -> Self {
        let fake = Arc::new(Fake::new(Kind::System, Some(now), false));
        Setup {
            data: fixture("secondary").expect("fixture"),
            calendar: calendar(zone(Some("Europe/Bratislava")), Weekday::Monday),
            scheduler: Scheduler::with(fake.clone()),
            fake,
        }
    }

    fn at(&self, now: i64) {
        lock(&self.fake.state).now = Some(now);
    }

    fn now(&self) -> i64 {
        lock(&self.fake.state).now.expect("a given clock")
    }

    /// Runs, and returns how many calls changed the system.
    fn run(&self) -> usize {
        let before = lock(&self.fake.state).writes;
        self.scheduler
            .run(&self.data, &self.calendar, &|| self.now());
        lock(&self.fake.state).writes - before
    }

    fn status(&self) -> ReminderStatus {
        self.scheduler
            .status(&self.data, &self.calendar, &|| self.now())
    }

    /// Local date, time and title of what waits, without the last toast.
    fn waiting(&self) -> Vec<String> {
        let mut held = lock(&self.fake.state).held.clone();
        held.retain(|toast| toast.held.group != Group::Last);
        held.sort_by_key(|toast| (toast.held.at, toast.held.tag.clone()));
        let line = |toast: &Toast| {
            let (date, time) = self.calendar.local(toast.held.at);
            format!("{date} {time} {}", toast.lines[0])
        };
        held.iter().map(line).collect()
    }

    fn waits_for(&self, task: Id<TaskItem>) -> Vec<String> {
        let held = lock(&self.fake.state).held.clone();
        let source = format!("task/{task}");
        let held = held.iter().filter(|toast| toast.held.source == source);
        let mut times: Vec<_> = held.map(|toast| toast.held.at).collect();
        times.sort_unstable();
        let clock = |at: &i64| {
            let (date, time) = self.calendar.local(*at);
            format!("{date} {time}")
        };
        times.iter().map(clock).collect()
    }

    /// Only `task` stays, due at `due`, with one reminder of its own `minutes` before.
    fn only_task(&mut self, due: &str, minutes: i64) -> Id<TaskItem> {
        let (date, time) = due.split_once(' ').expect("date and time");
        let mut task = self.data.tasks[0].clone();
        task.completed_at = None;
        task.timetable_id = None;
        task.linked_lesson = None;
        task.due = Some(TaskDue::DateTime {
            date: date.parse().expect("date"),
            time: time.parse().expect("time"),
        });
        task.reminder_override = Some(ReminderOverride {
            is_enabled: true,
            offsets: Some(vec![ReminderOffset::MinutesBefore { minutes }]),
            follow_up: FollowUpOverride::None,
            tier: None,
        });
        let id = task.id;
        self.data.tasks = vec![task];
        self.data.exams.clear();
        self.data.reminder_rules.clear();
        id
    }
}

fn quiet(start: &str, end: &str) -> Option<QuietHours> {
    Some(QuietHours {
        start: start.parse().expect("time"),
        end: end.parse().expect("time"),
    })
}

#[test]
fn before_school_the_plan_of_the_core_waits_and_a_second_run_changes_nothing() {
    let setup = Setup::new(BEFORE_SCHOOL);
    assert!(setup.run() > 0);
    let waiting = setup.waiting();
    assert_eq!(waiting[0], "2026-10-13 17:00 Slovná zásoba – Unit 4");
    let options = PlanOptions {
        max_notifications: 59,
        can_ring: false,
        ..PlanOptions::default()
    };
    let plan = plan(&setup.data, &setup.calendar, BEFORE_SCHOOL, &options);
    assert_eq!(waiting.len(), plan.notifications.len());
    let ids: BTreeSet<_> = plan
        .notifications
        .iter()
        .map(|r| (r.id.to_string(), r.fire))
        .collect();
    let state = lock(&setup.fake.state).held.clone();
    let held = state.iter().filter(|toast| toast.held.group == Group::Plan);
    assert_eq!(
        held.map(|t| (t.held.tag.clone(), t.held.at))
            .collect::<BTreeSet<_>>(),
        ids
    );

    assert_eq!(setup.run(), 0);
    // What came is not scheduled again, and nothing else moves but the horizon.
    setup.at(AFTER_SCHOOL);
    setup.run();
    assert_eq!(setup.waiting()[..waiting.len()], waiting[..]);
    setup.at(AFTER_SCHOOL + 121 * MINUTE);
    setup.run();
    assert_eq!(setup.waiting()[0], waiting[1]);
    assert_eq!(lock(&setup.fake.state).shown.len(), 1);

    let status = setup.status();
    assert!(status.is_on && status.problem.is_none());
    assert_eq!(status.permission, ReminderPermission::Allowed);
    assert_eq!(status.scheduled as usize, setup.waiting().len());
    let next = status.next.expect("next");
    let title = next.title.expect("title");
    assert_eq!(format!("{} {} {title}", next.date, next.time), waiting[1]);
}

#[test]
fn during_a_lesson_a_reminder_waits_for_its_end_when_the_student_wants_quiet() {
    let mut setup = Setup::new(IN_LESSON);
    let task = setup.only_task("2026-10-13 14:00", 210);
    setup.run();
    assert_eq!(setup.waits_for(task), ["2026-10-13 10:30"]);
    setup.data.settings.quiet_during_lessons = Some(true);
    setup.run();
    assert_eq!(setup.waits_for(task), ["2026-10-13 10:45"]);
}

/// A reminder that cannot wait for the end of the lessons comes at their start. It must not come again in the lesson.
#[test]
fn one_that_came_before_the_lesson_does_not_come_again_in_it() {
    let mut setup = Setup::new(BEFORE_SCHOOL);
    setup.data.settings.quiet_during_lessons = Some(true);
    let first = setup.calendar.instant(
        "2026-10-13".parse().expect("date"),
        "08:00".parse().expect("time"),
    );
    let task = setup.only_task("2026-10-13 08:40", 10);
    setup.run();
    assert_eq!(setup.waits_for(task), ["2026-10-13 08:00"]);
    setup.at(first + MINUTE);
    setup.run();
    assert!(setup.waits_for(task).is_empty());
    // Also when the student has cleared the notification centre.
    let mut other = Setup::new(BEFORE_SCHOOL);
    other.data = setup.data.clone();
    other.run();
    other.at(first + MINUTE);
    assert_eq!(other.fake.shown().expect("shown").len(), 1);
    lock(&other.fake.state).shown.clear();
    other.run();
    assert!(other.waits_for(task).is_empty());
}

#[test]
fn quiet_hours_move_a_reminder_to_their_end_or_drop_it() {
    let mut setup = Setup::new(AFTER_SCHOOL);
    let task = setup.only_task("2026-10-14 08:00", 510);
    setup.run();
    assert_eq!(setup.waits_for(task), ["2026-10-13 23:30"]);
    setup.data.settings.global_quiet_hours = quiet("22:00", "07:00");
    setup.run();
    assert_eq!(setup.waits_for(task), ["2026-10-14 07:00"]);
    setup.data.settings.global_quiet_hours = quiet("22:00", "09:00");
    setup.run();
    assert!(setup.waits_for(task).is_empty());
}

#[test]
fn clock_changes_and_another_time_zone_move_the_instants() {
    // Saturday 2026-10-24 noon; the clocks go back in the night.
    let mut setup = Setup::new(1_792_836_000_000);
    let id = setup.only_task("2026-10-25 12:00", 0);
    let task = &mut setup.data.tasks[0];
    let own = task.reminder_override.as_mut().expect("own reminder");
    let at = |time: &str| ReminderOffset::DaysBefore {
        days: 0,
        at: time.parse().expect("time"),
    };
    own.offsets = Some(vec![at("02:30"), at("08:00")]);
    setup.run();
    // The time that comes twice comes once.
    assert_eq!(
        setup.waits_for(id),
        ["2026-10-25 02:30", "2026-10-25 08:00"]
    );
    let held = |setup: &Setup| -> BTreeMap<String, i64> {
        let state = lock(&setup.fake.state);
        state
            .held
            .iter()
            .map(|t| (t.held.tag.clone(), t.held.at))
            .collect()
    };
    let home = held(&setup);
    assert!(
        home.values().any(|at| *at == 1_792_911_600_000),
        "08:00 in winter time"
    );

    setup.calendar = calendar(zone(Some("Asia/Tokyo")), Weekday::Monday);
    setup.run();
    let away = held(&setup);
    assert_eq!(
        home.keys().collect::<Vec<_>>(),
        away.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        setup.waits_for(id),
        ["2026-10-25 02:30", "2026-10-25 08:00"]
    );
    assert_eq!(setup.run(), 0);
}

#[test]
fn a_finished_moved_or_renamed_task_leaves_nothing_stale() {
    let mut setup = Setup::new(BEFORE_SCHOOL);
    let task = setup.only_task("2026-10-13 14:00", 60);
    setup.run();
    setup.data.tasks[0].title = "Renamed".to_owned();
    setup.run();
    assert_eq!(setup.waiting(), ["2026-10-13 13:00 Renamed"]);

    setup.data.tasks[0].due = Some(TaskDue::DateTime {
        date: "2026-10-14".parse().expect("date"),
        time: "14:00".parse().expect("time"),
    });
    setup.run();
    assert_eq!(setup.waits_for(task), ["2026-10-14 13:00"]);

    // Shown, then finished: gone from the notification centre as well.
    setup.at(BEFORE_SCHOOL + 31 * 60 * MINUTE);
    assert_eq!(setup.fake.shown().expect("shown").len(), 1);
    setup.data.tasks[0].completed_at = Millis::new(setup.now());
    setup.run();
    assert!(setup.waiting().is_empty());
    assert!(setup.fake.shown().expect("shown").is_empty());
}

#[test]
fn more_than_the_system_holds_are_left_out_and_counted() {
    let setup = Setup::new(BEFORE_SCHOOL);
    setup.run();
    let all = setup.waiting();
    let few = Setup::new(BEFORE_SCHOOL);
    lock(&few.fake.state).budget = 6;
    few.run();
    assert_eq!(
        few.waiting(),
        all[..5],
        "the soonest, and one place for the last toast"
    );
    assert_eq!(lock(&few.fake.state).held.len(), 6);
    let status = few.status();
    assert_eq!(status.left_out as usize, all.len() - 5);
    assert_eq!(status.problem, None);
}

/// An app that the system does not know loses what it schedules.
#[test]
fn the_first_toast_comes_before_anything_is_scheduled() {
    // At a start: silent.
    let setup = Setup::new(BEFORE_SCHOOL);
    assert_eq!(setup.fake.allowed(), Allowed::Unknown);
    setup.run();
    setup.run();
    assert_eq!(lock(&setup.fake.state).introduced, [false]);
    // The system forgets us: again, silent.
    lock(&setup.fake.state).allowed = Allowed::Unknown;
    assert_eq!(setup.status().problem, None);
    assert_eq!(lock(&setup.fake.state).introduced, [false, false]);

    // The student switches them on: visible, once.
    let setup = Setup::new(BEFORE_SCHOOL);
    setup.scheduler.switched_on();
    setup.run();
    setup.run();
    assert_eq!(lock(&setup.fake.state).introduced, [true]);

    // It does not help: say so and try again, but promise nothing.
    let setup = Setup::new(BEFORE_SCHOOL);
    lock(&setup.fake.state).learns = false;
    let status = setup.status();
    assert_eq!(status.problem, Some(ReminderProblem::NotAccepted));
    assert_eq!((status.scheduled, status.next), (0, None));
    assert!(setup.scheduler.is_due(BEFORE_SCHOOL + RETRY));
}

#[test]
fn switched_off_here_or_in_windows() {
    let mut setup = Setup::new(BEFORE_SCHOOL);
    let on = setup.data.clone();
    setup.data.reminder_rules.clear();
    // A task or exam can have a reminder without any rule.
    assert!(is_on(&setup.data));
    setup.data.tasks.clear();
    setup.data.exams.clear();
    let status = setup.status();
    assert_eq!(status.problem, Some(ReminderProblem::SwitchedOff));
    assert!(!status.is_on && status.scheduled == 0);
    let state = lock(&setup.fake.state);
    assert!(
        state.introduced.is_empty() && state.writes == 0,
        "nobody asked for it"
    );
    drop(state);

    setup.data = on;
    setup.run();
    assert!(!setup.waiting().is_empty());
    lock(&setup.fake.state).allowed = Allowed::No;
    let status = setup.status();
    assert_eq!(status.problem, Some(ReminderProblem::SwitchedOffInWindows));
    assert_eq!(status.permission, ReminderPermission::Blocked);
    lock(&setup.fake.state).allowed = Allowed::Yes;
    assert!(
        setup.scheduler.is_due(BEFORE_SCHOOL),
        "noticed without a click"
    );
    assert_eq!(setup.status().problem, None);

    for rule in &mut setup.data.reminder_rules {
        rule.is_enabled = false;
    }
    setup.data.tasks.clear();
    setup.data.exams.clear();
    setup.run();
    assert!(
        lock(&setup.fake.state).held.is_empty(),
        "the last toast too"
    );

    let setup = Setup::new(BEFORE_SCHOOL);
    setup.run();
    setup.at(AFTER_SCHOOL + 121 * MINUTE);
    assert!(setup.scheduler.cancel_all());
    let state = lock(&setup.fake.state);
    assert!(state.held.is_empty() && state.shown.is_empty());
}

#[test]
fn a_snoozed_one_stays_while_its_task_is_open_and_the_last_toast_moves_with_the_days() {
    let mut setup = Setup::new(BEFORE_SCHOOL);
    let task = setup.only_task("2026-10-13 14:00", 60);
    setup.run();
    let at = BEFORE_SCHOOL + 60 * MINUTE;
    let snooze = Toast::new(
        Group::Snooze,
        "rem.0000000000000001".into(),
        at,
        format!("task/{task}"),
        vec!["Later".into()],
    );
    setup.fake.add(&snooze).expect("add");
    setup.run();
    let last = |setup: &Setup| {
        let state = lock(&setup.fake.state);
        let last: Vec<_> = state
            .held
            .iter()
            .filter(|t| t.held.group == Group::Last)
            .collect();
        assert_eq!(last.len(), 1);
        let (date, time) = setup.calendar.local(last[0].held.at);
        format!("{date} {time} {}", last[0].lines[0])
    };
    assert_eq!(
        last(&setup),
        "2026-10-26 17:00 Open Tabula to keep reminders coming"
    );
    assert_eq!(setup.waits_for(task).len(), 2);
    assert_eq!(setup.status().scheduled, 2);

    setup.data.settings.global_quiet_hours = quiet("16:30", "18:30");
    setup.at(BEFORE_SCHOOL + DAY - 20 * 60 * MINUTE);
    setup.run();
    assert_eq!(
        last(&setup),
        "2026-10-26 19:00 Open Tabula to keep reminders coming"
    );

    let mut setup = Setup::new(BEFORE_SCHOOL);
    setup.run();
    setup.fake.add(&snooze).expect("add");
    setup.data.tasks.retain(|other| other.id != task);
    setup.run();
    assert!(!setup.waiting().iter().any(|line| line.ends_with("Later")));
}

/// Two copies, a stranger, one that fires between reading and adding, and one that is due by then.
#[test]
fn a_run_repairs_the_list_and_never_doubles() {
    let setup = Setup::new(BEFORE_SCHOOL);
    setup.run();
    let expected = setup.waiting();
    {
        let mut state = lock(&setup.fake.state);
        let copies = state.held.clone();
        state.held.extend(copies);
        let stranger = Toast::new(
            Group::Other,
            "x".into(),
            i64::MAX,
            String::new(),
            vec!["x".into()],
        );
        state.held.push(stranger);
    }
    setup.run();
    assert_eq!(setup.waiting(), expected);

    // Fired after the plan was made: it lies in the notification centre with its instant.
    let toast = |tag: &str, at| Toast::new(Group::Plan, tag.into(), at, String::new(), vec![]).held;
    let shown = [toast("a", 1_000), toast("b", 1_000 - DAY)];
    assert!(has_fired(&toast("a", 1_000), &shown, 1_005));
    assert!(
        !has_fired(&toast("b", 1_000), &shown, 1_005),
        "another instant"
    );
    assert!(!has_fired(&toast("c", 1_000), &shown, 1_005));

    // Never scheduled and due while the run worked: shown at once, once.
    let mut setup = Setup::new(BEFORE_SCHOOL);
    let task = setup.only_task("2026-10-13 14:00", 60);
    lock(&setup.fake.state).allowed = Allowed::Yes;
    let due = setup.calendar.instant(
        "2026-10-13".parse().expect("date"),
        "13:00".parse().expect("time"),
    );
    let calls = std::cell::Cell::new(0);
    let clock = || {
        calls.set(calls.get() + 1);
        if calls.get() == 1 { due - 1 } else { due + 5 }
    };
    setup.at(due + 5);
    setup.scheduler.run(&setup.data, &setup.calendar, &clock);
    let shown = setup.fake.shown().expect("shown");
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].source, format!("task/{task}"));
    setup.run();
    assert_eq!(setup.fake.shown().expect("shown").len(), 1);
}

#[test]
fn jumps_of_the_clock_new_days_and_zones_are_noticed() {
    let seconds = Duration::from_secs;
    let mut watch = Watch::default();
    let days =
        |zone_name: &str, now| day_starts(&calendar(zone(Some(zone_name)), Weekday::Monday), now);
    let home = |now| days("Europe/Bratislava", now);
    assert!(
        watch.has_changed(home(IN_LESSON), 0, seconds(0)),
        "the first look"
    );
    assert!(!watch.has_changed(home(IN_LESSON), 5_000, seconds(5)));
    assert!(
        watch.has_changed(home(IN_LESSON), 3_610_000, seconds(10)),
        "put forward"
    );
    assert!(
        watch.has_changed(home(IN_LESSON), 15_000, seconds(15)),
        "put back"
    );
    assert!(!watch.has_changed(home(IN_LESSON), 20_000, seconds(20)));
    assert!(watch.has_changed(days("Europe/London", IN_LESSON), 25_000, seconds(25)));
    // The same offset today, but not in winter.
    assert!(watch.has_changed(days("Africa/Lagos", IN_LESSON), 30_000, seconds(30)));
    assert!(watch.has_changed(days("Africa/Lagos", IN_LESSON + DAY), 35_000, seconds(35)));
}

#[test]
fn a_fixture_run_never_reaches_the_system() {
    let dev = |fixture: bool, now: bool, zone: bool| Dev {
        fixture: fixture.then(|| "secondary".to_owned()),
        now: now.then_some(IN_LESSON),
        zone: zone.then(|| "Europe/Bratislava".to_owned()),
        ..Dev::default()
    };
    // Also without `cfg!(test)`, which alone keeps every test away from it.
    assert!(is_real_life(&Dev::default()));
    for changed in [
        dev(true, false, false),
        dev(false, true, false),
        dev(false, false, true),
    ] {
        assert!(!is_real_life(&changed) && !wants_system(&changed));
    }
    let opened = Scheduler::open(&dev(true, true, true));
    assert_eq!(opened.platform.kind(), Kind::Simulated);
}

#[test]
fn a_platform_without_delivery_says_so() {
    let mut setup = Setup::new(BEFORE_SCHOOL);
    let fake = Arc::new(Fake::new(Kind::Missing, Some(BEFORE_SCHOOL), false));
    setup.scheduler = Scheduler::with(fake);
    let status = setup.status();
    assert_eq!(status.problem, Some(ReminderProblem::NotAvailable));
    assert_eq!(
        (status.scheduled, status.permission),
        (0, ReminderPermission::Unknown)
    );
}

/// Shows and schedules real toasts under an identity of its own and takes everything back. Run by hand, on Windows:
/// `cargo test -p tabula-desktop real_windows -- --ignored --nocapture`
#[cfg(windows)]
#[test]
#[ignore = "talks to Windows"]
fn real_windows() {
    const TEST: &str = "sk.simondev.tabula.desktop.test";
    let toasts = Arc::new(toasts::Toasts::new(TEST));
    let clock = || {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock");
        i64::try_from(now.as_millis()).expect("clock")
    };
    println!("before: {:?}", toasts.allowed());
    let mut setup = Setup::new(clock());
    setup.scheduler = Scheduler::with(toasts.clone());
    // A task due in the minute after next, with a reminder at the next full minute.
    let due = clock() / MINUTE * MINUTE + 2 * MINUTE;
    let (date, time) = setup.calendar.local(due);
    setup.only_task(&format!("{date} {time}"), 1);
    setup.data.tasks[0].title = "Synthetic R&D".to_owned();
    let run = |setup: &Setup| setup.scheduler.run(&setup.data, &setup.calendar, &clock);
    run(&setup);
    let status = setup.scheduler.status(&setup.data, &setup.calendar, &clock);
    println!("status: {status:?}");
    assert_eq!((status.scheduled, status.problem), (1, None));
    let held = toasts.held().expect("held");
    assert_eq!(held.len(), 2, "the reminder and the last toast");
    run(&setup);
    assert_eq!(
        toasts.held().expect("held"),
        held,
        "a second run changes nothing"
    );
    setup.data.tasks[0].title = "Synthetic, renamed".to_owned();
    run(&setup);
    assert_eq!(toasts.held().expect("held").len(), 2);
    thread::sleep(Duration::from_millis(
        u64::try_from(due - MINUTE - clock()).unwrap_or(0) + 3_000,
    ));
    let shown = toasts.shown().expect("shown");
    println!("shown: {shown:?}");
    assert_eq!(shown.len(), 1);
    setup.data.tasks[0].completed_at = Millis::new(clock());
    run(&setup);
    assert!(
        toasts.shown().expect("shown").is_empty(),
        "taken back when done"
    );
    assert!(setup.scheduler.cancel_all());
    assert!(toasts.held().expect("held").is_empty());
}

#[test]
fn the_first_close_is_told_unless_notifications_are_off() {
    let setup = Setup::new(IN_LESSON);
    lock(&setup.fake.state).allowed = Allowed::No;
    assert!(!setup.scheduler.tell_it_stays());
    lock(&setup.fake.state).allowed = Allowed::Unknown;
    assert!(setup.scheduler.tell_it_stays());
    assert_eq!(lock(&setup.fake.state).introduced, [true], "visible, once");
}
