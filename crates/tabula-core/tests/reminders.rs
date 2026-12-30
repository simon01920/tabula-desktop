// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reminder plans against those of the mobile Swift core.

mod common;

use std::collections::BTreeMap;

use common::{SCENARIOS, calendar, calendar_of, database, fixture, json, strings};
use proptest::prelude::*;
use tabula_core::calendar::Calendar;
use tabula_core::reminders::{
    DropReason, PlanOptions, ReminderDiff, ReminderId, ReminderPlan, TierChange, plan,
};
use tabula_core::schedule::Resolver;
use tabula_core::{
    AppSettings, Database, DeliveryTier, EntityMeta, Hlc, Json, JsonCodec, LocalDate, LocalTime,
    Record, ReminderOffset, ReminderRule, TaskDue, TaskItem, Weekday,
};

/// The database, calendar and reference instant of a golden scenario.
fn scenario(name: &str) -> (Database, Calendar, i64) {
    let database = database(&format!("mobile-golden/{name}.database.json"));
    let results = json(&format!("mobile-golden/{name}.results.json"));
    let line = &strings(results.get("scenario").unwrap())[0];
    let columns: Vec<&str> = line.split('|').collect();
    let first_weekday = Weekday::from_iso(columns[4].parse().unwrap()).unwrap();
    let calendar = calendar_of(&database, columns[1], first_weekday);
    (database, calendar, columns[2].parse().unwrap())
}

/// Compares item by item first, for a readable failure, then the bytes of the whole file.
fn assert_same(plan: &ReminderPlan, path: &str) -> [usize; 2] {
    let (computed, expected) = (plan.to_json(), json(path));
    for key in ["notifications", "alarms", "dropped"] {
        let (Some(Json::Array(computed)), Some(Json::Array(expected))) =
            (computed.get(key), expected.get(key))
        else {
            panic!("{path}: {key}")
        };
        for (index, (computed, expected)) in computed.iter().zip(expected).enumerate() {
            assert_eq!(
                computed.to_canonical(),
                expected.to_canonical(),
                "{path}: {key} {index}"
            );
        }
        assert_eq!(computed.len(), expected.len(), "{path}: {key}");
    }
    assert!(
        computed.to_canonical().as_bytes() == fixture(path),
        "{path}"
    );
    [plan.notifications.len(), plan.dropped.len()]
}

#[test]
fn plans_of_the_mobile_apps() {
    let counts = SCENARIOS.map(|name| {
        let (database, calendar, now) = scenario(name);
        let plan = plan(&database, &calendar, now, &PlanOptions::default());
        assert_same(&plan, &format!("mobile-golden/{name}.plan.json"))
    });
    assert_eq!(counts, [[8, 0], [9, 0], [19, 1], [19, 1], [9, 0], [9, 0]]);
}

/// The changes that the mobile generator makes for these files (`android/tools/golden`): quiet in lessons and from
/// 06:30 to 08:10, two more offsets on every rule, and twelve tasks due ten minutes before a lesson ends.
fn with_quiet_rules(database: &mut Database, calendar: &Calendar, now: i64) {
    let today = calendar.local(now).0;
    let end = calendar.instant(today.add_days(14), calendar.local(now).1);
    let resolvers = Resolver::all(database, calendar);
    let range = calendar.start_of_day(today)..end;
    let lessons = resolvers
        .iter()
        .flat_map(|resolver| resolver.lessons_between(range.clone()));
    let tasks: Vec<TaskItem> = lessons
        .take(12)
        .zip(1..)
        .map(|(lesson, number)| {
            let minute = lesson.end_time.minute_of_day() - 10;
            let meta = EntityMeta::created(Hlc::ZERO).to_json().to_canonical();
            let text = format!(
                r#"{{"id":"00006016-0000-4000-8000-{number:012X}","meta":{meta},"title":"Due in class","kind":"homework",
                "priority":"normal","subtasks":[],"attachments":[],
                "due":{{"kind":"dateTime","date":"{}","time":"{:02}:{:02}"}},
                "reminderOverride":{{"isEnabled":true,"offsets":[{{"kind":"minutesBefore","minutes":15}}],
                "followUp":{{"kind":"custom","followUp":{{"kind":"afterMinutes","minutes":5}}}}}}}}"#,
                lesson.date, minute / 60, minute % 60
            );
            TaskItem::decode(text.as_bytes()).unwrap()
        })
        .collect();
    assert_eq!(tasks.len(), 12);
    database.tasks.extend(tasks);
    database.settings.quiet_during_lessons = Some(true);
    let hours = Json::parse(br#"{"start":"06:30","end":"08:10"}"#).unwrap();
    database.settings.global_quiet_hours = Some(JsonCodec::from_json(&hours).unwrap());
    for rule in &mut database.reminder_rules {
        for minutes in [100, 5] {
            let offset = ReminderOffset::MinutesBefore { minutes };
            rule.offsets.push(offset);
        }
    }
}

#[test]
fn plans_with_quiet_hours_and_lessons() {
    let counts = SCENARIOS.map(|name| {
        let (mut database, calendar, now) = scenario(name);
        with_quiet_rules(&mut database, &calendar, now);
        let plan = plan(&database, &calendar, now, &PlanOptions::default());
        assert_same(&plan, &format!("mobile-golden/{name}.plan-quiet.json"))
    });
    let expected = [[28, 15], [23, 17], [38, 24], [38, 24], [23, 12], [23, 12]];
    assert_eq!(counts, expected);
}

/// A task due at 12:00 with one rule for each tier; the preset rule may not ring.
fn tiers() -> (Database, Calendar, i64) {
    let mut database = Database::new(AppSettings::untouched());
    database.settings.alarm_policy.is_enabled = true;
    let id = |number: u8| format!("00000000-0000-4000-8000-0000000000{number:02X}");
    let meta = EntityMeta::created(Hlc::ZERO).to_json().to_canonical();
    let rules = [
        (1, 10, "alarm", "user"),
        (2, 20, "alarm", "preset"),
        (3, 30, "alarm", "user"),
        (4, 90, "timeSensitive", "user"),
        (5, 40, "louder", "user"),
    ];
    for (number, minutes, tier, origin) in rules {
        let rule = format!(
            r#"{{"id":"{}","meta":{meta},"target":"homework","tier":"{tier}","origin":"{origin}","isEnabled":true,
            "offsets":[{{"kind":"minutesBefore","minutes":{minutes}}}]}}"#,
            id(number)
        );
        let rule = ReminderRule::decode(rule.as_bytes()).unwrap();
        database.reminder_rules.push(rule);
    }
    let task = format!(
        r#"{{"id":"{}","meta":{meta},"title":"Essay","kind":"homework","priority":"normal","subtasks":[],
        "attachments":[],"due":{{"kind":"dateTime","date":"2026-10-13","time":"12:00"}}}}"#,
        id(9)
    );
    database
        .tasks
        .push(TaskItem::decode(task.as_bytes()).unwrap());
    let calendar = calendar("Europe/Bratislava", Weekday::Monday);
    let now = calendar.start_of_day("2026-10-13".parse().unwrap());
    (database, calendar, now)
}

#[test]
fn tiers_are_lowered_with_a_reason() {
    let (database, calendar, now) = tiers();
    let seen = |options: &PlanOptions| -> Vec<(String, DeliveryTier, Vec<TierChange>)> {
        let plan = plan(&database, &calendar, now, options);
        assert!(plan.alarms.iter().all(|alarm| alarm.alarm_id.is_some()));
        assert!(plan.dropped.is_empty());
        let all = plan.notifications.into_iter().chain(plan.alarms);
        all.map(|item| (item.local_fire.1.to_string(), item.tier, item.tier_changes))
            .collect()
    };
    let (alarm, urgent, normal) = (
        DeliveryTier::Alarm,
        DeliveryTier::TimeSensitive,
        DeliveryTier::Standard,
    );
    let early = (
        "10:30".into(),
        normal.clone(),
        vec![TierChange::LeadTimeTooLong],
    );
    let unknown = ("11:20".into(), normal, vec![TierChange::UnknownTier]);
    let preset = (
        "11:40".into(),
        urgent.clone(),
        vec![TierChange::PresetRuleAlarm],
    );
    assert_eq!(
        seen(&PlanOptions {
            max_alarms: 1,
            ..PlanOptions::default()
        }),
        [
            early.clone(),
            unknown.clone(),
            preset.clone(),
            (
                "11:50".into(),
                urgent.clone(),
                vec![TierChange::AlarmLimitReached]
            ),
            ("11:30".into(), alarm, Vec::new()),
        ]
    );
    let silent = vec![TierChange::AlarmsUnavailable];
    assert_eq!(
        seen(&PlanOptions {
            can_ring: false,
            ..PlanOptions::default()
        }),
        [
            early,
            unknown,
            ("11:30".into(), urgent.clone(), silent.clone()),
            preset,
            ("11:50".into(), urgent, silent),
        ]
    );
}

#[test]
fn a_full_budget_drops_the_last_ones_and_says_so() {
    let (mut database, calendar, now) = tiers();
    database.settings.alarm_policy.is_enabled = false;
    let options = PlanOptions {
        max_notifications: 2,
        ..PlanOptions::default()
    };
    let plan = plan(&database, &calendar, now, &options);
    assert_eq!(plan.notifications.len(), 2);
    assert!(plan.is_saturated);
    let last = plan.notifications.last().unwrap().fire;
    assert_eq!(plan.dropped.len(), 3);
    for dropped in &plan.dropped {
        assert_eq!(dropped.reason, DropReason::Budget);
        assert!(dropped.fire.unwrap() > last);
    }
    assert_eq!(plan.next_replan, last);
}

#[test]
fn identifiers_are_strict() {
    let id: ReminderId = "rem.9da6ceef688b1ce3".parse().unwrap();
    assert_eq!(id.to_string(), "rem.9da6ceef688b1ce3");
    for other in [
        "",
        "rem.",
        "rem.9DA6CEEF688B1CE3",
        "rem.9da6ceef688b1ce",
        "snooze.9da6ceef688b1ce3",
        "rem.+da6ceef688b1ce3",
    ] {
        assert!(other.parse::<ReminderId>().is_err(), "{other}");
    }
}

#[test]
fn a_diff_touches_only_what_changed() {
    let (mut database, calendar, now) = tiers();
    let old = plan(&database, &calendar, now, &PlanOptions::default());
    let same = ReminderDiff::between(&old.notifications, &old.notifications);
    assert!(same.add.is_empty() && same.remove.is_empty());

    // The new title changes the task's reminders, one rule goes.
    database.tasks[0].title = "Long essay".into();
    let gone = database.reminder_rules.remove(3).id;
    let new = plan(&database, &calendar, now, &PlanOptions::default());
    let diff = ReminderDiff::between(&old.notifications, &new.notifications);
    assert_eq!(diff.add.len(), 2);
    assert_eq!(diff.remove.len(), 3);
    assert!(diff.unchanged.is_empty());
    let gone = old
        .notifications
        .iter()
        .find(|item| item.rule_id == Some(gone))
        .unwrap()
        .id;
    assert!(diff.remove.contains(&gone));

    // Without the old plan the texts cannot be compared, and foreign reminders stay out of it.
    let pending: Vec<String> = old
        .notifications
        .iter()
        .map(|item| item.id.to_string())
        .collect();
    let pending = pending.iter().map(String::as_str).chain(["snooze-1"]);
    let diff = ReminderDiff::from_pending(pending, &new.notifications);
    assert_eq!((diff.add.len(), diff.unchanged.len()), (0, 2));
    assert_eq!(diff.remove, [gone]);
}

/// Quiet hours over midnight, on the night the clocks go back: the end is 07:00 on the clock, not nine hours later.
#[test]
fn quiet_hours_end_by_the_clock() {
    let (mut database, calendar, _) = tiers();
    let hours = Json::parse(br#"{"start":"22:00","end":"07:00"}"#).unwrap();
    database.settings.global_quiet_hours = Some(JsonCodec::from_json(&hours).unwrap());
    database.reminder_rules.truncate(1);
    database.reminder_rules[0].tier = DeliveryTier::Standard;
    let date: LocalDate = "2026-10-25".parse().unwrap();
    let night = |due: &str, minutes: i64| {
        let mut database = database.clone();
        let time = due.parse().unwrap();
        database.tasks[0].due = Some(TaskDue::DateTime { date, time });
        database.reminder_rules[0].offsets = vec![ReminderOffset::MinutesBefore { minutes }];
        let now = calendar.start_of_day(date.add_days(-1));
        plan(&database, &calendar, now, &PlanOptions::default())
    };
    // 12:00 less 13 hours, one of them repeated, is 00:00.
    let plan = night("12:00", 13 * 60);
    let reminder = &plan.notifications[0];
    assert!(reminder.is_moved);
    assert_eq!(reminder.local_fire, (date, "07:00".parse().unwrap()));
    assert_eq!(reminder.fire, 1_792_908_000_000);
    // Due before the quiet hours end: too late then.
    let plan = night("06:30", 60);
    assert!(plan.notifications.is_empty());
    assert_eq!(plan.dropped[0].reason, DropReason::QuietHoursAfterDue);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// In another time zone the reminders of tasks and exams are the same ones, at the same time by the clock.
    #[test]
    fn identifiers_survive_a_change_of_the_time_zone(
        name in prop::sample::select(SCENARIOS.to_vec()),
        zone in prop::sample::select(vec!["America/New_York", "Asia/Kolkata", "Pacific/Auckland", "UTC"]),
        time in 0..1440u16,
    ) {
        let (database, home, now) = scenario(name);
        let away = calendar(zone, Weekday::Monday);
        let today = home.local(now).0;
        let time = LocalTime::from_minute_of_day(time).unwrap();
        // The same wall-clock moment in both places, so that the same reminders lie ahead.
        let ahead = |calendar: &Calendar| {
            let plan = plan(&database, calendar, calendar.instant(today, time), &PlanOptions::default());
            let all = plan.notifications.iter();
            let clocks: BTreeMap<_, _> = all.map(|item| (item.id, item.local_fire)).collect();
            (clocks, plan)
        };
        let ((at_home, _), (elsewhere, moved)) = (ahead(&home), ahead(&away));
        prop_assert!(!at_home.is_empty());
        prop_assert_eq!(at_home, elsewhere);
        for reminder in &moved.notifications {
            prop_assert_eq!(away.local(reminder.fire), reminder.local_fire);
        }
    }
}
