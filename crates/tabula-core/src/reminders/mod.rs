// SPDX-License-Identifier: MIT OR Apache-2.0
//! Plans the reminders of the next days. Only plans: showing them is up to the app.
//!
//! [`plan`] turns rules, tasks, exams and lessons into a list that fits the budget of the system. Plan again after every
//! change of the data or the time zone and at [`ReminderPlan::next_replan`], then apply the [`ReminderDiff`].

mod planner;
mod text;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

pub use planner::plan;
pub use text::{ReminderText, Text, TextArg};

use crate::json::{DecodeError, Json, JsonCodec, Object};
use crate::model::{
    DeliveryTier, Exam, Id, LocalDate, LocalTime, OccurrenceId, ReminderRule, ReminderTarget,
    TaskItem, Uuid, closed_vocabulary,
};

/// What the system and the app allow.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanOptions {
    /// How many days to plan, at least 1.
    pub days: u16,
    /// Most notifications to plan. The default is the limit of iOS, 64, less 4 for snoozed ones.
    pub max_notifications: usize,
    /// Most loud alarms. More of them become time-sensitive notifications.
    pub max_alarms: usize,
    /// Whether loud alarms are possible at all here and now.
    pub can_ring: bool,
    /// The time that `minutesBefore` counts from when a task or exam has only a date.
    pub time_of_dates: LocalTime,
    /// Reminders that were shown at the start of a lesson block, before their own time. They are not planned again in
    /// that block.
    pub shown_early: BTreeSet<ReminderId>,
}

const EIGHT: LocalTime = match LocalTime::from_minute_of_day(8 * 60) {
    Some(time) => time,
    None => LocalTime::MIDNIGHT,
};

impl Default for PlanOptions {
    fn default() -> Self {
        PlanOptions {
            days: 14,
            max_notifications: 60,
            max_alarms: 10,
            can_ring: true,
            time_of_dates: EIGHT,
            shown_early: BTreeSet::new(),
        }
    }
}

/// Identifies a reminder across plans, written `rem.` and 16 hexadecimal digits.
///
/// Made from the item, the rule, the offset and wall-clock times, never from an instant: in another time zone the same
/// reminder keeps its ID and gets a new instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReminderId(u64);

impl fmt::Display for ReminderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rem.{:016x}", self.0)
    }
}

impl FromStr for ReminderId {
    type Err = DecodeError;

    /// Fails for identifiers that are not of the planner, for example those of snoozed reminders.
    fn from_str(text: &str) -> Result<Self, DecodeError> {
        let digits = text.strip_prefix("rem.").filter(|digits| {
            let is_digit = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
            digits.len() == 16 && digits.bytes().all(is_digit)
        });
        digits
            .and_then(|digits| u64::from_str_radix(digits, 16).ok())
            .map(ReminderId)
            .ok_or_else(|| DecodeError::invalid("not a reminder ID"))
    }
}

/// What a reminder is about. The text form leads back to the item when the user opens the reminder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReminderSource {
    Task(Id<TaskItem>),
    Exam(Id<Exam>),
    Lesson(OccurrenceId),
    /// The things to bring on this day.
    PackBag(LocalDate),
}

impl ReminderSource {
    /// Tasks and exams can be completed; only they have follow-ups.
    pub fn is_completable(self) -> bool {
        matches!(self, ReminderSource::Task(_) | ReminderSource::Exam(_))
    }

    /// Reminders with the same thread belong together in the system's list.
    pub fn thread(self) -> String {
        match self {
            ReminderSource::Task(_) | ReminderSource::Exam(_) => self.to_string(),
            ReminderSource::Lesson(_) => "lessons".to_owned(),
            ReminderSource::PackBag(_) => "packTonight".to_owned(),
        }
    }

    /// The name of the set of buttons that the reminder has.
    pub fn category(self) -> &'static str {
        match self {
            ReminderSource::Task(_) => "tabula.reminder.task",
            ReminderSource::Exam(_) => "tabula.reminder.exam",
            ReminderSource::Lesson(_) => "tabula.reminder.lesson",
            ReminderSource::PackBag(_) => "tabula.reminder.packTonight",
        }
    }
}

impl fmt::Display for ReminderSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReminderSource::Task(id) => write!(f, "task/{id}"),
            ReminderSource::Exam(id) => write!(f, "exam/{id}"),
            ReminderSource::Lesson(id) => write!(f, "lesson/{id}"),
            ReminderSource::PackBag(date) => write!(f, "packTonight/{date}"),
        }
    }
}

closed_vocabulary! {
    /// Why a reminder is less urgent than its rule asks for.
    TierChange {
        /// Alarms ring for rules of the user only, not for those the app came with.
        PresetRuleAlarm = "presetRuleAlarm",
        AlarmsDisabled = "alarmsDisabled",
        AlarmsUnavailable = "alarmsUnavailable",
        FollowUpNeverAlarm = "followUpNeverAlarm",
        AlarmLimitReached = "alarmLimitReached",
        TimeSensitiveDisabled = "timeSensitiveDisabled",
        LeadTimeTooLong = "leadTimeTooLong",
        /// The rule asks for something that only a newer app version has.
        UnknownTier = "unknownTier",
    }
    /// Why a reminder of the planned days does not come.
    DropReason {
        Budget = "budget",
        /// Quiet hours or lessons moved it past the time of the item.
        QuietHoursAfterDue = "quietHoursAfterDue",
        AfterDue = "afterDue",
        /// Another reminder of the same item comes at the same instant.
        Duplicate = "duplicate",
        InvalidOffset = "invalidOffset",
        /// An offset or follow-up of a newer app version.
        UnsupportedOffset = "unsupportedOffset",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlannedReminder {
    pub id: ReminderId,
    /// The instant to show it, in milliseconds, and the same as wall-clock time.
    pub fire: i64,
    pub local_fire: (LocalDate, LocalTime),
    /// As the rule says, also when unknown.
    pub requested_tier: DeliveryTier,
    /// As planned; never unknown.
    pub tier: DeliveryTier,
    /// Why they differ, in the order in which it happened.
    pub tier_changes: Vec<TierChange>,
    pub text: ReminderText,
    pub source: ReminderSource,
    pub target: ReminderTarget,
    /// `None` when the item has its own offsets and no rule matches it.
    pub rule_id: Option<Id<ReminderRule>>,
    pub is_follow_up: bool,
    /// Quiet hours or lessons moved it.
    pub is_moved: bool,
    /// For alarms only: iOS wants a UUID.
    pub alarm_id: Option<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedReminder {
    pub id: ReminderId,
    pub source: ReminderSource,
    pub rule_id: Option<Id<ReminderRule>>,
    /// When it would have come, if that can be said.
    pub fire: Option<i64>,
    pub is_follow_up: bool,
    pub reason: DropReason,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReminderPlan {
    /// The planned time: later than `generated_at`, up to and including `horizon_end`.
    pub generated_at: i64,
    pub horizon_end: i64,
    /// By time, urgency and ID; not more than the budget. None is an alarm.
    pub notifications: Vec<PlannedReminder>,
    /// Loud alarms, in the same order.
    pub alarms: Vec<PlannedReminder>,
    /// By time, ID and reason. Nothing is dropped without an entry here.
    pub dropped: Vec<DroppedReminder>,
    /// Some were dropped because of the budget; tell the user.
    pub is_saturated: bool,
    /// Notifications that would be alarms without the limit, by ID.
    pub alarm_overflow: Vec<ReminderId>,
    /// Plan again at this instant at the latest.
    pub next_replan: i64,
}

fn object<const N: usize>(members: [(&str, Json); N]) -> Object {
    let members = members.into_iter();
    members
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}

fn list<T>(items: &[T], json: impl Fn(&T) -> Json) -> Json {
    Json::Array(items.iter().map(json).collect())
}

impl ReminderPlan {
    /// The form in which the mobile apps store a plan.
    pub fn to_json(&self) -> Json {
        Json::Object(object([
            ("generatedAt", Json::Int(self.generated_at)),
            ("horizonEnd", Json::Int(self.horizon_end)),
            (
                "notifications",
                list(&self.notifications, PlannedReminder::to_json),
            ),
            ("alarms", list(&self.alarms, PlannedReminder::to_json)),
            ("dropped", list(&self.dropped, DroppedReminder::to_json)),
            ("isSaturated", Json::Bool(self.is_saturated)),
            (
                "alarmOverflow",
                list(&self.alarm_overflow, |id| Json::String(id.to_string())),
            ),
            ("nextReplanDate", Json::Int(self.next_replan)),
        ]))
    }
}

impl PlannedReminder {
    fn to_json(&self) -> Json {
        let (date, time) = &self.local_fire;
        let local_fire = object([("date", date.to_json()), ("time", time.to_json())]);
        let mut json = object([
            ("id", Json::String(self.id.to_string())),
            ("fireDate", Json::Int(self.fire)),
            ("localFireTime", Json::Object(local_fire)),
            ("content", self.text.to_json()),
            ("source", Json::String(self.source.to_string())),
            ("movedByQuietHours", Json::Bool(self.is_moved)),
        ]);
        if let Some(id) = self.rule_id {
            json.insert("ruleID".to_owned(), id.to_json());
        }
        let rest = match self.alarm_id {
            Some(id) => vec![("alarmID", Json::String(id.to_string()))],
            None => vec![
                ("requestedTier", self.requested_tier.to_json()),
                ("effectiveTier", self.tier.to_json()),
                ("tierChanges", self.tier_changes.to_json()),
                ("threadID", Json::String(self.source.thread())),
                ("categoryID", Json::from(self.source.category())),
                ("isFollowUp", Json::Bool(self.is_follow_up)),
                ("target", self.target.to_json()),
            ],
        };
        for (key, value) in rest {
            json.insert(key.to_owned(), value);
        }
        Json::Object(json)
    }
}

impl DroppedReminder {
    fn to_json(&self) -> Json {
        let mut json = object([
            ("id", Json::String(self.id.to_string())),
            ("source", Json::String(self.source.to_string())),
            ("isFollowUp", Json::Bool(self.is_follow_up)),
            ("reason", self.reason.to_json()),
        ]);
        if let Some(id) = self.rule_id {
            json.insert("ruleID".to_owned(), id.to_json());
        }
        if let Some(fire) = self.fire {
            json.insert("fireDate".to_owned(), Json::Int(fire));
        }
        Json::Object(json)
    }
}

/// What to change in the system to get from one list of reminders to another. Remove first, then add: a changed reminder
/// is in both lists. Everything is in the order of the IDs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReminderDiff<'p> {
    pub add: Vec<&'p PlannedReminder>,
    pub remove: Vec<ReminderId>,
    pub unchanged: Vec<ReminderId>,
}

impl<'p> ReminderDiff<'p> {
    /// Use it for the notifications of two plans, and once more for the alarms.
    pub fn between(old: &[PlannedReminder], new: &'p [PlannedReminder]) -> Self {
        let old: BTreeMap<_, _> = old.iter().map(|item| (item.id, Some(item))).collect();
        Self::from_known(&old, new)
    }

    /// When the old plan is lost: `pending` are all identifiers the system has waiting. Those of other origin are left
    /// alone. A reminder that is waiting counts as unchanged, although it may differ.
    pub fn from_pending<'i>(
        pending: impl IntoIterator<Item = &'i str>,
        new: &'p [PlannedReminder],
    ) -> Self {
        let ids = pending.into_iter().filter_map(|id| id.parse().ok());
        Self::from_known(&ids.map(|id| (id, None)).collect(), new)
    }

    fn from_known(
        old: &BTreeMap<ReminderId, Option<&PlannedReminder>>,
        new: &'p [PlannedReminder],
    ) -> Self {
        let new: BTreeMap<_, _> = new.iter().map(|item| (item.id, item)).collect();
        let mut diff = ReminderDiff::default();
        for (id, item) in &new {
            match old.get(id) {
                Some(known) if known.is_none_or(|known| known == *item) => diff.unchanged.push(*id),
                _ => diff.add.push(item),
            }
        }
        let is_kept = |id: &&ReminderId| diff.unchanged.binary_search(id).is_err();
        diff.remove = old.keys().filter(is_kept).copied().collect();
        diff
    }
}
