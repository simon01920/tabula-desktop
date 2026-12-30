// SPDX-License-Identifier: AGPL-3.0-only
//! The reminder plan of a fixture as toasts, and the arithmetic of both routes. No Windows here.

use std::collections::{BTreeMap, BTreeSet};

use jiff::{Timestamp, tz::TimeZone};
use tabula_core::calendar::Calendar;
use tabula_core::reminders::{PlanOptions, ReminderSource, TextArg, plan};
use tabula_core::{Database, Weekday};

/// The scripted instant of the `secondary` fixture: 2026-10-13 10:20 in Bratislava.
pub const SCRIPTED: i64 = 1_791_879_600_000;

pub const PLAN: &str = "reminders";
/// Made by "In 1 hour". Not in the plan, so only its item decides whether it stays.
pub const SNOOZE: &str = "snooze";
/// "Open Tabula to keep reminders coming", at the end of the planned days. Part of the wanted list.
pub const LAST: &str = "last";
/// How near a reminder must be to have fired while we were working.
const NEAR: i64 = 30_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    /// Which part of the app made it: [`PLAN`], [`SNOOZE`] or [`LAST`].
    pub group: &'static str,
    /// The tag: one per reminder, stable over re-planning.
    pub tag: String,
    pub at: i64,
    pub xml: String,
}

pub fn escape(text: &str) -> String {
    text.chars()
        // XML 1.0 has no control characters, not even escaped ones.
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .map(|c| match c {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            c => c.to_string(),
        })
        .collect()
}

pub fn xml(title: &str, body: &str, source: &str, buttons: bool) -> String {
    let source = escape(source);
    let actions = if buttons {
        // "Done" and "Tomorrow" need our activator; "snooze" is done by Windows itself.
        format!(
            r#"<actions><input id="s" type="selection" defaultInput="60"><selection id="60" content="In 1 hour"/></input><action content="Done" activationType="background" arguments="done|{source}"/><action content="Tomorrow" activationType="background" arguments="tomorrow|{source}"/><action content="Snooze" activationType="system" arguments="snooze" hint-inputId="s"/></actions>"#
        )
    } else {
        String::new()
    };
    format!(
        r#"<toast launch="open|{source}"><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual>{actions}</toast>"#,
        escape(title),
        escape(body)
    )
}

pub fn calendar(zone: &str) -> Calendar {
    let zone = TimeZone::get(zone).expect("zone");
    Calendar::new(
        move |s| {
            zone.to_offset(Timestamp::from_second(s).expect("instant"))
                .seconds()
        },
        Weekday::Monday,
    )
}

pub fn fixture() -> Database {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/mobile-golden/secondary.database.json"
    );
    Database::open(&std::fs::read(path).expect("fixture")).expect("database")
}

/// The planned toasts, `shift` milliseconds later than planned (the fixture lies in the past).
pub fn toasts(database: &Database, zone: &str, now: i64, shift: i64) -> Vec<Toast> {
    let plan = plan(database, &calendar(zone), now, &PlanOptions::default());
    let toast = |item: &tabula_core::reminders::PlannedReminder| {
        let args = |text: &tabula_core::reminders::Text| {
            let args = text.args.iter().map(|arg| match arg {
                TextArg::String(text) => text.clone(),
                other => format!("{other:?}"),
            });
            args.collect::<Vec<_>>().join(" · ")
        };
        // shortcut: keys instead of sentences, the text framework of the app is not here.
        let body = format!("{} {}", item.text.body.key, args(&item.text.body));
        let title = match args(&item.text.title) {
            title if title.is_empty() => item.text.title.key.to_string(),
            title => title,
        };
        let buttons = matches!(
            item.source,
            ReminderSource::Task(_) | ReminderSource::Exam(_)
        );
        Toast {
            group: PLAN,
            tag: item.id.to_string(),
            at: item.fire + shift,
            xml: xml(
                &title,
                &body,
                &source(&item.source.to_string(), item.fire + shift),
                buttons,
            ),
        }
    };
    plan.notifications
        .iter()
        .chain(&plan.alarms)
        .map(toast)
        .collect()
}

/// What to remove from the system, and what is missing there. The system's own list is the truth, so a lost or half-done
/// update repairs itself. `pending` may hold a tag twice; all but one identical copy are removed. `is_open` says whether
/// the item of a snoozed reminder still needs one.
pub fn reconcile(
    pending: &[Toast],
    wanted: &[Toast],
    is_open: impl Fn(&Toast) -> bool,
) -> (Vec<usize>, Vec<Toast>) {
    let key = |toast: &Toast| (toast.group, toast.tag.clone());
    let mut missing: BTreeMap<_, _> = wanted.iter().map(|toast| (key(toast), toast)).collect();
    let mut remove = Vec::new();
    for (index, toast) in pending.iter().enumerate() {
        if toast.group == SNOOZE && is_open(toast) {
            continue;
        }
        match missing.get(&key(toast)) {
            Some(same) if *same == toast => {
                missing.remove(&key(toast));
            }
            _ => remove.push(index),
        }
    }
    (remove, missing.into_values().cloned().collect())
}

/// Which of the missing to add. One that is due about now may have fired since the plan was made: then it is among the
/// `shown`, which must be read after the removals. Read in that order, nothing can fire unseen. The tag alone is not
/// enough: in another zone, or after the clock was put back, the same reminder comes again at another instant.
pub fn to_add(missing: Vec<Toast>, shown: &BTreeSet<(String, i64)>, now: i64) -> Vec<Toast> {
    let has_fired =
        |toast: &Toast| toast.at <= now + NEAR && shown.contains(&(toast.tag.clone(), toast.at));
    missing
        .into_iter()
        .filter(|toast| !has_fired(toast))
        .collect()
}

/// The launch text carries the instant, because Windows does not keep the planned time of a shown toast.
pub fn source(item: &str, at: i64) -> String {
    format!("{item}@{at}")
}

pub fn instant(xml: &str) -> Option<i64> {
    let launch = xml.split("launch=\"").nth(1)?.split('"').next()?;
    launch.rsplit('@').next()?.parse().ok()
}

/// The route inside a running app: looks at the wall clock every few seconds, never sleeps "until the reminder".
#[derive(Default)]
pub struct Ticker {
    shown: BTreeSet<(String, i64)>,
    last: Option<i64>,
}

impl Ticker {
    /// Reminders to show now, and those that came due too long ago (sleep, clock put forward): for the list in the app.
    pub fn tick(&mut self, plan: &[Toast], now: i64, grace: i64) -> (Vec<Toast>, Vec<Toast>) {
        let last = self.last.unwrap_or(now);
        // A clock put back does not move the mark back: nothing is shown twice, and nothing before the mark is new.
        self.last = Some(last.max(now));
        let due = plan.iter().filter(|t| t.at > last && t.at <= now);
        let new = due.filter(|t| self.shown.insert((t.tag.clone(), t.at)));
        new.cloned().partition(|t| now - t.at <= grace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: i64 = 60_000;

    fn toast(tag: &str, at: i64) -> Toast {
        Toast {
            group: PLAN,
            tag: tag.into(),
            at,
            xml: String::new(),
        }
    }

    #[test]
    fn reconciling_twice_changes_nothing_and_leaves_nothing_stale() {
        let mut database = fixture();
        let first = toasts(&database, "Europe/Bratislava", SCRIPTED, 0);
        assert!(first.len() > 5);
        assert_eq!(reconcile(&first, &first, |_| true), (vec![], vec![]));
        // A lost update: the same reminder twice in the system.
        let twice = [first.clone(), first.clone()].concat();
        assert_eq!(reconcile(&twice, &first, |_| true).0.len(), first.len());

        database.tasks.clear();
        let second = toasts(&database, "Europe/Bratislava", SCRIPTED, 0);
        let (remove, add) = reconcile(&first, &second, |_| true);
        assert!(!remove.is_empty() && add.is_empty());
        let mut system: Vec<_> = first.clone();
        for index in remove.into_iter().rev() {
            system.remove(index);
        }
        assert_eq!(system, second);
    }

    #[test]
    fn a_snooze_lives_as_long_as_its_item_and_the_last_toast_is_wanted() {
        let snooze = Toast {
            group: SNOOZE,
            ..toast("a", 5)
        };
        let last = Toast {
            group: LAST,
            ..toast("last", 9)
        };
        let pending = [toast("a", 1), snooze, last.clone()];
        let wanted = [toast("a", 1), last];
        assert_eq!(reconcile(&pending, &wanted, |_| true), (vec![], vec![]));
        assert_eq!(reconcile(&pending, &wanted, |_| false), (vec![1], vec![]));
    }

    #[test]
    fn what_fired_during_the_run_is_not_added_again() {
        let shown = BTreeSet::from([("a".to_owned(), 1_000), ("zone".to_owned(), -60 * MINUTE)]);
        let missing = vec![toast("a", 1_000), toast("new", 1_000), toast("zone", 1_000)];
        let add = to_add(missing, &shown, 2_000);
        let tags: Vec<_> = add.iter().map(|t| t.tag.as_str()).collect();
        // "zone" was shown for another instant and must not be lost.
        assert_eq!(tags, ["new", "zone"]);
    }

    #[test]
    fn another_zone_moves_the_instants_and_keeps_the_tags() {
        let database = fixture();
        let home = toasts(&database, "Europe/Bratislava", SCRIPTED, 0);
        let away = toasts(&database, "Europe/London", SCRIPTED, 0);
        let moved = home
            .iter()
            .filter_map(|h| away.iter().find(|a| a.tag == h.tag).map(|a| a.at - h.at));
        let moved: Vec<_> = moved.collect();
        assert!(
            moved.len() > 5 && moved.iter().all(|by| *by == 60 * MINUTE),
            "{moved:?}"
        );
    }

    #[test]
    fn the_running_app_survives_jumps_of_the_clock() {
        let plan = [
            toast("a", 10 * MINUTE),
            toast("b", 60 * MINUTE),
            toast("c", 600 * MINUTE),
        ];
        let tags = |list: &[Toast]| {
            list.iter()
                .map(|t| t.tag.clone())
                .collect::<Vec<_>>()
                .join(",")
        };
        let mut ticker = Ticker::default();
        let mut tick = |now| {
            let (show, missed) = ticker.tick(&plan, now * MINUTE, 5 * MINUTE);
            (tags(&show), tags(&missed))
        };
        let nothing = (String::new(), String::new());
        assert_eq!(tick(9), nothing);
        assert_eq!(tick(10), ("a".into(), String::new()));
        // Put back by an hour, and past it again.
        assert_eq!(tick(-50), nothing);
        assert_eq!(tick(11), nothing);
        // Asleep over "b", awake 2 minutes later; then over "c", awake an hour later.
        assert_eq!(tick(62), ("b".into(), String::new()));
        assert_eq!(tick(660), (String::new(), "c".into()));
    }
}
