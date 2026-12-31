// SPDX-License-Identifier: AGPL-3.0-only
//! Reminders: the plan of the core, held by the system, so that they also come while Tabula is closed.
//!
//! The system is the only one who shows them, also while Tabula runs. Quiet hours and lessons are therefore applied when
//! a reminder is scheduled: at its time no code of ours runs. Why it is built like this, and the limits:
//! `spikes/reminders/REPORT.md` §7.
//!
//! Only what the real app reads from the real clock goes to the real system. Fixture runs, other development switches,
//! tests and macOS (until it is built) use [`Fake`], which only writes down what it is given.

mod fake;
pub mod texts;
#[cfg(windows)]
mod toasts;

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tabula_core::calendar::Calendar;
use tabula_core::reminders::{DropReason, PlanOptions, ReminderId, plan};
use tabula_core::schedule::{Resolver, lesson_blocks};
use tabula_core::{Database, LocalDate, LocalTime, Record, ReminderOverride};
use ts_rs::TS;

use crate::state::{AppState, Dev};
use fake::Fake;
use texts::Style;

/// How far ahead reminders are given to the system. They stop coming when Tabula is not opened for so long.
const DAYS: u16 = 14;
/// Whether the last planned day but one ends with "Open Tabula to keep reminders coming".
const HAS_LAST: bool = true;
/// Between looks at the clock, the time zone and what the system allows. The system reports none of them to us.
const TICK: Duration = Duration::from_secs(5);
/// After a change, so that one edit of many steps is one run.
const PAUSE: Duration = Duration::from_secs(2);
/// Until the next attempt when the system refused something.
const RETRY: i64 = 60_000;
/// How near a reminder must be to have fired while we were working.
const NEAR: i64 = 30_000;
const DAY: i64 = 86_400_000;

/// Which part of Tabula made a toast.
#[cfg_attr(not(windows), allow(dead_code, reason = "read back from Windows only"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Group {
    /// From the plan.
    Plan,
    /// Made by "In 1 hour" (not built yet). It is in no plan: it stays as long as its item is open.
    Snooze,
    /// The last toast of the planned days.
    Last,
    /// Not known to this version.
    Other,
}

/// A toast as the system knows it. The system's list is the truth; nothing is remembered in a file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Held {
    group: Group,
    /// The ID of the reminder: the same one keeps it through every new plan.
    tag: String,
    /// Milliseconds since 1970.
    at: i64,
    /// Of the text, to notice a changed one.
    digest: u64,
    /// `task/<id>` and so on, as the core writes a [`tabula_core::reminders::ReminderSource`].
    source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Toast {
    held: Held,
    /// The first is the title.
    lines: Vec<String>,
}

impl Toast {
    fn new(group: Group, tag: String, at: i64, source: String, lines: Vec<String>) -> Self {
        let mut hasher = DefaultHasher::new();
        lines.hash(&mut hasher);
        let held = Held {
            group,
            tag,
            at,
            digest: hasher.finish(),
            source,
        };
        Toast { held, lines }
    }
}

/// What the system says about our notifications.
#[cfg_attr(not(windows), allow(dead_code, reason = "said by Windows only"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Allowed {
    Yes,
    /// Switched off by the student, for this app or for all.
    No,
    /// Switched off by whoever manages the computer.
    ByPolicy,
    /// The system does not know this app. It loses what is scheduled now, without an error.
    Unknown,
}

/// What the system answered, for the log of a debug build. Never the text of a reminder.
#[derive(Debug)]
struct Refused(String);

#[cfg_attr(not(windows), allow(dead_code, reason = "no other system yet"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    System,
    /// Fixture runs and tests.
    Simulated,
    /// A platform without delivery.
    Missing,
}

/// The seam between planning and a system. `cancel`, `retract` and `add` take effect at once.
trait Platform: Send + Sync {
    fn kind(&self) -> Kind;
    /// How many may wait.
    fn budget(&self) -> usize;
    fn style(&self) -> Style;
    fn allowed(&self) -> Allowed;
    /// Before anything is shown or scheduled: makes a click lead back to this program.
    fn prepare(&self) -> Result<(), Refused> {
        Ok(())
    }
    /// Shows one toast, so that the system knows the app and keeps what is scheduled. `visible` only when the student
    /// has just switched reminders on; otherwise nothing is seen or heard. Returns when the system has noticed, or gives up.
    fn introduce(&self, lines: &[String], visible: bool) -> Result<(), Refused>;
    /// What waits.
    fn held(&self) -> Result<Vec<Held>, Refused>;
    /// Removes each of them once; one that is gone already is no error.
    fn cancel(&self, toasts: &[Held]) -> Result<(), Refused>;
    /// What lies in the notification centre.
    fn shown(&self) -> Result<Vec<Held>, Refused>;
    fn retract(&self, toasts: &[Held]) -> Result<(), Refused>;
    /// Refuses a time that has passed.
    fn add(&self, toast: &Toast) -> Result<(), Refused>;
    fn show(&self, toast: &Toast) -> Result<(), Refused>;
}

/// Development switches change the data or the clock: what they would plan must not reach the student.
fn is_real_life(dev: &Dev) -> bool {
    dev.fixture.is_none() && dev.now.is_none() && dev.zone.is_none()
}

fn wants_system(dev: &Dev) -> bool {
    !cfg!(test) && is_real_life(dev)
}

/// Keep what waits, what to remove and what is missing.
struct Changes {
    kept: Vec<Held>,
    remove: Vec<Held>,
    missing: Vec<Toast>,
}

/// `held` may contain a toast twice; all but one identical copy are removed.
fn reconcile(held: Vec<Held>, wanted: Vec<Toast>, open: &BTreeSet<String>) -> Changes {
    let key = |held: &Held| (held.group, held.tag.clone());
    let mut missing: BTreeMap<_, _> = wanted.into_iter().map(|t| (key(&t.held), t)).collect();
    let (mut kept, mut remove) = (Vec::new(), Vec::new());
    for held in held {
        let is_wanted = match held.group {
            Group::Snooze => open.contains(&held.source),
            _ => missing.get(&key(&held)).is_some_and(|t| t.held == held),
        };
        if is_wanted {
            missing.remove(&key(&held));
            kept.push(held);
        } else {
            remove.push(held);
        }
    }
    Changes {
        kept,
        remove,
        missing: missing.into_values().collect(),
    }
}

/// Whether a missing one is missing because it has just fired. `shown` must be read after the removals: in that order
/// nothing can fire unseen. The instant counts too, because in another time zone the same reminder comes again.
fn has_fired(toast: &Held, shown: &[Held], now: i64) -> bool {
    let is_same = |held: &Held| (&held.tag, held.at) == (&toast.tag, toast.at);
    toast.at <= now + NEAR && shown.iter().any(is_same)
}

/// What can still be reminded of. Lessons are never snoozed.
fn open_sources(data: &Database, today: LocalDate) -> BTreeSet<String> {
    let archived = data.archived_timetables();
    let is_live = |id: &Option<_>| id.as_ref().is_none_or(|id| !archived.contains(id));
    let tasks = data.tasks.iter().filter(|task| {
        !task.is_deleted() && task.completed_at.is_none() && is_live(&task.timetable_id)
    });
    let exams = data.exams.iter().filter(|exam| {
        !exam.is_deleted() && exam.completed_at.is_none() && is_live(&exam.timetable_id)
    });
    let days = (1..=i64::from(DAYS) + 1).map(|days| today.add_days(days));
    let tasks = tasks.map(|task| format!("task/{}", task.id));
    let exams = exams.map(|exam| format!("exam/{}", exam.id));
    let bags = days.map(|date| format!("packTonight/{date}"));
    tasks.chain(exams).chain(bags).collect()
}

/// The data has no single switch: reminders are on when a rule is, or a task or exam has its own.
fn is_on(data: &Database) -> bool {
    let has_own = |choices: &Option<ReminderOverride>| {
        let choices = choices.as_ref();
        choices.is_some_and(|choices| choices.is_enabled && choices.offsets.is_some())
    };
    let mut rules = data.reminder_rules.iter();
    let mut tasks = data.tasks.iter();
    let mut exams = data.exams.iter();
    rules.any(|rule| rule.is_enabled && !rule.is_deleted())
        || tasks.any(|task| has_own(&task.reminder_override) && !task.is_deleted())
        || exams.any(|exam| has_own(&exam.reminder_override) && !exam.is_deleted())
}

/// When to ask the student to open Tabula: in the afternoon of the last full planned day, else at another hour that is
/// neither quiet nor in a lesson. `None` when there is none.
fn last_instant(data: &Database, calendar: &Calendar, now: i64) -> Option<i64> {
    let day = calendar.local(now).0.add_days(i64::from(DAYS) - 1);
    let quiet = data.settings.global_quiet_hours.as_ref();
    let blocks = if data.settings.quiet_during_lessons == Some(true) {
        let range = calendar.start_of_day(day)..calendar.start_of_day(day.add_days(1));
        let resolvers = Resolver::all(data, calendar);
        let lessons: Vec<_> = resolvers
            .iter()
            .flat_map(|resolver| resolver.lessons_between(range.clone()))
            .filter(|lesson| !lesson.is_cancelled())
            .collect();
        lesson_blocks(&lessons)
    } else {
        Vec::new()
    };
    let hours = [17, 18, 19, 20, 16, 15, 14, 13, 12, 11, 10, 9, 8];
    let times = hours
        .into_iter()
        .filter_map(|hour| LocalTime::from_minute_of_day(hour * 60));
    times
        .filter(|time| quiet.is_none_or(|quiet| !quiet.contains(*time)))
        .map(|time| calendar.instant(day, time))
        .find(|at| !blocks.iter().any(|block| block.contains(at)))
}

/// What the last run left behind.
struct Outcome {
    is_on: bool,
    allowed: Allowed,
    /// Without the last toast.
    waiting: Vec<Held>,
    titles: BTreeMap<String, String>,
    left_out: usize,
    has_failed: bool,
    next_run: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ReminderPermission {
    Allowed,
    Blocked,
    /// The system does not know this app yet; that changes with the first reminder.
    Unknown,
}

/// Why no reminder can come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ReminderProblem {
    /// Off in Tabula: no rule and no item has a reminder.
    SwitchedOff,
    /// Off in Windows' settings, for Tabula or for all apps.
    SwitchedOffInWindows,
    /// Off by whoever manages this computer.
    BlockedByPolicy,
    /// The system did not take them. Tabula tries again every minute.
    NotAccepted,
    /// This system is not supported yet.
    NotAvailable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NextReminder {
    pub at: i64,
    pub date: String,
    pub time: String,
    /// Absent for one that a button has put off.
    pub title: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReminderStatus {
    pub is_on: bool,
    pub permission: ReminderPermission,
    /// Reminders that wait in the system.
    pub scheduled: u32,
    pub next: Option<NextReminder>,
    /// More than the system may hold; they follow later, when Tabula runs.
    pub left_out: u32,
    pub problem: Option<ReminderProblem>,
    /// A run with sample data: nothing was given to the system.
    pub is_simulated: bool,
}

pub struct Scheduler {
    platform: Arc<dyn Platform>,
    /// Held during a whole run: two at once would double reminders.
    last: Mutex<Option<Outcome>>,
    changed: Mutex<bool>,
    wake: Condvar,
    announce: AtomicBool,
    /// How often [`Scheduler::data_changed`] was called.
    #[cfg(test)]
    pub told: std::sync::atomic::AtomicUsize,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Scheduler {
    /// The only place that chooses the real system.
    pub fn open(dev: &Dev) -> Self {
        #[cfg(windows)]
        if wants_system(dev) {
            return Scheduler::with(Arc::new(toasts::Toasts::new(toasts::IDENTITY)));
        }
        let kind = if wants_system(dev) {
            Kind::Missing
        } else {
            Kind::Simulated
        };
        Scheduler::with(Arc::new(Fake::new(kind, dev.now, dev.now_runs)))
    }

    fn with(platform: Arc<dyn Platform>) -> Self {
        Scheduler {
            platform,
            last: Mutex::new(None),
            changed: Mutex::new(false),
            wake: Condvar::new(),
            announce: AtomicBool::new(false),
            #[cfg(test)]
            told: Default::default(),
        }
    }

    /// Call it after every change of the data, settings included, also by a sync or a restored backup. Returns at once.
    /// [`AppState::change`] does it for every edit.
    pub fn data_changed(&self) {
        #[cfg(test)]
        self.told.fetch_add(1, Ordering::Relaxed);
        *lock(&self.changed) = true;
        self.wake.notify_all();
    }

    /// Call it instead of [`Scheduler::data_changed`] when the student has switched reminders on: the toast that makes
    /// Tabula known to the system is then a visible "Reminders are on".
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "for the command that switches them on")
    )]
    pub fn switched_on(&self) {
        self.announce.store(true, Ordering::Relaxed);
        self.data_changed();
    }

    /// Takes everything back from the system, also what was shown: for signing out, another profile and deleting the
    /// data. The next run would schedule again, so the data must be gone before it.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "for signing out and deleting the data")
    )]
    pub fn cancel_all(&self) -> bool {
        let mut last = lock(&self.last);
        *last = None;
        let platform = &self.platform;
        let waiting = platform.held().and_then(|held| platform.cancel(&held));
        let shown = platform.shown().and_then(|shown| platform.retract(&shown));
        [waiting, shown]
            .into_iter()
            .all(|done| report(done).is_some())
    }

    /// How the system writes.
    pub fn style(&self) -> Style {
        self.platform.style()
    }

    pub fn words_for_staying(&self) -> Vec<String> {
        ["stays", "staysHow"]
            .map(|key| texts::own(self.style(), &format!("desktop.tray.{key}"), vec![]))
            .concat()
    }

    /// Says once that closing the window has left Tabula in the tray. Whether the system took it.
    pub fn tell_it_stays(&self) -> bool {
        let platform = &self.platform;
        if platform.kind() == Kind::Missing
            || matches!(platform.allowed(), Allowed::No | Allowed::ByPolicy)
        {
            return false;
        }
        report(platform.prepare());
        report(platform.introduce(&self.words_for_staying(), true)).is_some()
            && platform.allowed() == Allowed::Yes
    }

    /// Makes what waits in the system equal to the plan. Running it again changes nothing.
    fn run(&self, data: &Database, calendar: &Calendar, now: &dyn Fn() -> i64) {
        let mut last = lock(&self.last);
        let previous = last.take();
        *last = Some(self.run_locked(data, calendar, now, previous.as_ref()));
    }

    fn run_locked(
        &self,
        data: &Database,
        calendar: &Calendar,
        now: &dyn Fn() -> i64,
        previous: Option<&Outcome>,
    ) -> Outcome {
        let platform = &self.platform;
        let start = now();
        let is_on = is_on(data);
        let style = self.style().with(&data.settings.hour_cycle);
        let mut allowed = platform.allowed();
        let mut has_failed = false;
        let announce = self.announce.swap(false, Ordering::Relaxed);
        if is_on {
            // Without it reminders still come, only a click does nothing.
            report(platform.prepare());
        }
        if is_on && allowed == Allowed::Unknown {
            let lines = texts::own(style, "desktop.reminder.on", vec![]);
            report(platform.introduce(&lines, announce));
            allowed = platform.allowed();
            has_failed = allowed == Allowed::Unknown;
        }

        let mut outcome = Outcome {
            is_on,
            allowed,
            waiting: Vec::new(),
            titles: BTreeMap::new(),
            left_out: 0,
            has_failed,
            next_run: start + RETRY,
        };
        let Some(held) = report(platform.held()) else {
            outcome.has_failed = true;
            return outcome;
        };
        let open = open_sources(data, calendar.local(start).0);
        let mut wanted = Vec::new();
        let mut next_run = i64::MAX;
        if is_on {
            let shown = report(platform.shown()).unwrap_or_default();
            let snoozed = held.iter().filter(|held| held.group == Group::Snooze);
            let others = snoozed.count() + usize::from(HAS_LAST);
            let options = PlanOptions {
                days: DAYS,
                max_notifications: platform.budget().saturating_sub(others),
                can_ring: false,
                shown_early: given(&shown, previous, start),
                ..PlanOptions::default()
            };
            let plan = plan(data, calendar, start, &options);
            next_run = plan.next_replan;
            let too_many = plan.dropped.iter();
            outcome.left_out = too_many.filter(|d| d.reason == DropReason::Budget).count();
            wanted.extend(plan.notifications.iter().chain(&plan.alarms).map(|item| {
                let lines = texts::lines(style, &item.text);
                let source = item.source.to_string();
                Toast::new(Group::Plan, item.id.to_string(), item.fire, source, lines)
            }));
            let last = last_instant(data, calendar, start).filter(|_| HAS_LAST);
            wanted.extend(last.map(|at| {
                let lines = texts::own(style, "desktop.reminder.last", vec![]);
                Toast::new(Group::Last, "last".to_owned(), at, String::new(), lines)
            }));
        }
        for toast in &wanted {
            let title = toast.lines.first().cloned().unwrap_or_default();
            outcome.titles.insert(toast.held.tag.clone(), title);
        }

        let nothing = BTreeSet::new();
        let changes = reconcile(held, wanted, if is_on { &open } else { &nothing });
        outcome.waiting = changes.kept;
        if !changes.remove.is_empty() && report(platform.cancel(&changes.remove)).is_none() {
            // Adding now could double them.
            outcome.has_failed = true;
            return outcome;
        }
        let Some(shown) = report(platform.shown()) else {
            outcome.has_failed = true;
            return outcome;
        };
        for toast in changes.missing {
            if has_fired(&toast.held, &shown, now()) {
                continue;
            }
            if let Err(refused) = platform.add(&toast) {
                // Due while we were working: too late to schedule, not too late to show.
                if toast.held.at > now() {
                    outcome.has_failed |= allowed == Allowed::Yes;
                    report::<()>(Err(refused));
                    continue;
                }
                report(platform.show(&toast));
                continue;
            }
            outcome.waiting.push(toast.held);
        }
        // What is done, deleted or put away needs no reminder in the notification centre either.
        let is_done = |held: &&Held| {
            let source = &held.source;
            (source.starts_with("task/") || source.starts_with("exam/")) && !open.contains(source)
        };
        let done: Vec<_> = shown.iter().filter(is_done).cloned().collect();
        if !done.is_empty() {
            report(platform.retract(&done));
        }
        outcome.waiting.retain(|held| held.group != Group::Last);
        outcome.waiting.sort_by_key(|held| held.at);
        if !outcome.has_failed {
            outcome.next_run = next_run;
        }
        outcome
    }

    /// Whether to run without a change: it is time, the system refused, or its switch was turned.
    fn is_due(&self, now: i64) -> bool {
        match &*lock(&self.last) {
            None => true,
            Some(last) => {
                now >= last.next_run
                    || (last.is_on
                        && last.allowed != Allowed::Yes
                        && self.platform.allowed() != last.allowed)
            }
        }
    }

    /// Asks the system anew each time, so that a switch turned there is seen at once.
    pub fn status(
        &self,
        data: &Database,
        calendar: &Calendar,
        now: &dyn Fn() -> i64,
    ) -> ReminderStatus {
        let allowed = self.platform.allowed();
        let is_stale = match &*lock(&self.last) {
            None => true,
            Some(last) => last.is_on && last.allowed != allowed,
        };
        if is_stale {
            self.run(data, calendar, now);
        }
        let last = lock(&self.last);
        let kind = self.platform.kind();
        let now = now();
        let waiting: Vec<_> = last
            .iter()
            .flat_map(|last| &last.waiting)
            .filter(|held| held.at > now)
            .collect();
        let next = waiting.first().map(|held| {
            let (date, time) = calendar.local(held.at);
            let titles = last.as_ref().map(|last| &last.titles);
            NextReminder {
                at: held.at,
                date: date.to_string(),
                time: time.to_string(),
                title: titles.and_then(|titles| titles.get(&held.tag).cloned()),
            }
        });
        let is_on = last.as_ref().is_some_and(|last| last.is_on);
        let allowed = last.as_ref().map_or(allowed, |last| last.allowed);
        let has_failed = last.as_ref().is_none_or(|last| last.has_failed);
        let problem = match (is_on, kind, allowed) {
            (false, ..) => Some(ReminderProblem::SwitchedOff),
            (_, Kind::Missing, _) => Some(ReminderProblem::NotAvailable),
            (.., Allowed::No) => Some(ReminderProblem::SwitchedOffInWindows),
            (.., Allowed::ByPolicy) => Some(ReminderProblem::BlockedByPolicy),
            _ if has_failed => Some(ReminderProblem::NotAccepted),
            _ => None,
        };
        // What is given to a system that does not know us is lost.
        let is_lost = kind == Kind::Missing || allowed == Allowed::Unknown;
        let number = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
        ReminderStatus {
            is_on,
            permission: match allowed {
                _ if is_lost => ReminderPermission::Unknown,
                Allowed::Yes => ReminderPermission::Allowed,
                Allowed::No | Allowed::ByPolicy => ReminderPermission::Blocked,
                Allowed::Unknown => ReminderPermission::Unknown,
            },
            scheduled: if is_lost { 0 } else { number(waiting.len()) },
            next: next.filter(|_| !is_lost),
            left_out: number(last.as_ref().map_or(0, |last| last.left_out)),
            problem,
            is_simulated: kind == Kind::Simulated,
        }
    }

    /// Before leaving: a change of the last two seconds.
    pub fn finish(&self, state: &AppState) {
        if std::mem::take(&mut *lock(&self.changed))
            && let Ok(data) = state.data()
        {
            self.run(&data, &state.calendar(), &|| state.now());
        }
    }

    /// Waits for a change, at most [`TICK`].
    fn wait(&self) -> bool {
        let changed = lock(&self.changed);
        let waited = self
            .wake
            .wait_timeout_while(changed, TICK, |changed| !*changed);
        let changed = *waited.unwrap_or_else(PoisonError::into_inner).0;
        if changed {
            thread::sleep(PAUSE);
            // One that comes from here on is seen by the next round.
            *lock(&self.changed) = false;
        }
        changed
    }
}

/// Reminders that the student already has. One that came at the start of a lesson, before its own time, must not come
/// again in that lesson; `previous` knows those that were cleared away since.
fn given(shown: &[Held], previous: Option<&Outcome>, now: i64) -> BTreeSet<ReminderId> {
    let earlier = previous.into_iter().flat_map(|last| &last.waiting);
    shown
        .iter()
        .chain(earlier)
        .filter(|held| (now - DAY..=now).contains(&held.at))
        .filter_map(|held| held.tag.parse().ok())
        .collect()
}

fn report<T>(result: Result<T, Refused>) -> Option<T> {
    result
        .map_err(|Refused(why)| {
            if cfg!(debug_assertions) {
                eprintln!("reminders: {why}");
            }
        })
        .ok()
}

/// Notices what the system does not tell: another time zone or its rules, a new day, a clock that was set, a sleep.
#[derive(Default)]
struct Watch {
    days: Vec<i64>,
    /// Wall clock and steady clock at the last look.
    clocks: Option<(i64, Duration)>,
}

impl Watch {
    fn has_changed(&mut self, days: Vec<i64>, wall: i64, steady: Duration) -> bool {
        let millis = |duration: Duration| i64::try_from(duration.as_millis()).unwrap_or(i64::MAX);
        let jumped = self.clocks.is_some_and(|(old_wall, old_steady)| {
            let drift = (wall - old_wall) - millis(steady.saturating_sub(old_steady));
            drift.abs() > millis(TICK)
        });
        self.clocks = Some((wall, steady));
        let turned = self.days != days;
        self.days = days;
        jumped || turned
    }
}

/// The start of each planned day: they move with the zone, its summer time and the date.
fn day_starts(calendar: &Calendar, now: i64) -> Vec<i64> {
    let today = calendar.local(now).0;
    let days = 0..=i64::from(DAYS) + 1;
    days.map(|days| calendar.start_of_day(today.add_days(days)))
        .collect()
}

/// One visible message, for a start that opens nothing else. Best effort.
pub fn say(lines: &[String]) {
    #[cfg(windows)]
    if !cfg!(test) {
        let toasts = toasts::Toasts::new(toasts::IDENTITY);
        report(toasts.prepare());
        report(toasts.introduce(lines, true));
    }
    let _ = lines;
}

/// Keeps the system's list right for as long as the app runs. For a thread of its own.
pub fn keep(state: &AppState) {
    let scheduler = state.reminders();
    let (mut watch, started) = (Watch::default(), Instant::now());
    loop {
        if let Ok(data) = state.data() {
            let (calendar, now) = (state.calendar(), state.now());
            let wall = SystemTime::now().duration_since(UNIX_EPOCH);
            let wall = wall.map_or(0, |time| {
                i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
            });
            let has_changed =
                watch.has_changed(day_starts(&calendar, now), wall, started.elapsed());
            if has_changed || scheduler.is_due(now) {
                scheduler.run(&data, &calendar, &|| state.now());
            }
        }
        if scheduler.wait()
            && let Ok(data) = state.data()
        {
            scheduler.run(&data, &state.calendar(), &|| state.now());
        }
    }
}

#[cfg(test)]
mod tests;
