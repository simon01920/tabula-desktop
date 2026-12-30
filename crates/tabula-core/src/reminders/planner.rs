// SPDX-License-Identifier: MIT OR Apache-2.0
//! The steps from rules and items to a plan.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Range;

use super::text::Subject as Words;
use super::*;
use crate::calendar::Calendar;
use crate::model::{
    AppSettings, Database, FollowUp, FollowUpOverride, Millis, QuietHours, Record, ReminderOffset,
    ReminderOverride, RuleOrigin, TaskDue, Timetable,
};
use crate::schedule::{ResolvedLesson, Resolver, is_space, lesson_blocks};

const MINUTE: i64 = 60_000;

/// Plans the reminders after the instant `now`. The same input always gives the same plan.
///
/// **Items** are open tasks with a due date, open exams, lessons that take place, and days with things to bring; those of
/// archived timetables are left out. Offsets count back from the *anchor* of an item: its time, the start of the linked
/// lesson for a task due on that date, else [`PlanOptions::time_of_dates`]. Nothing comes after the *deadline*: the
/// anchor, or the end of the day for an item without a time.
///
/// For each item, each matching rule and each offset:
///
/// 1. The wanted time is `minutesBefore` in real time or `daysBefore` by the clock. The choices of a single task or exam
///    replace those of the rule and also work without a rule.
/// 2. An alarm becomes time-sensitive when it may not ring.
/// 3. Quiet hours, of the settings and of the rule, move the reminder to their end; so does a lesson, when the settings
///    say so. Alarms heed the quiet hours of their rule only. If lessons would move a task or exam past its deadline, it
///    comes when the lessons start, or at its own time when that has passed.
/// 4. After the deadline it is dropped.
/// 5. Tasks and exams get a follow-up after the time found so far, which goes through steps 2 to 4 as well.
///
/// Then, for all together: only the planned days count; one reminder per item and instant stays, the most urgent one;
/// alarms above the limit become time-sensitive; time-sensitive ones that come too early become normal; and the first
/// ones that fit the budget are planned.
pub fn plan(
    database: &Database,
    calendar: &Calendar,
    now: i64,
    options: &PlanOptions,
) -> ReminderPlan {
    let (today, time) = calendar.local(now);
    let days = i64::from(options.days.max(1));
    let horizon_end = calendar.instant(today.add_days(days), time);
    let last_day = calendar.local(horizon_end).0;

    let resolvers = Resolver::all(database, calendar);
    let planned_time = calendar.start_of_day(today)..horizon_end;
    let mut found: Vec<ResolvedLesson> = resolvers
        .iter()
        .flat_map(|resolver| resolver.lessons_between(planned_time.clone()))
        .collect();
    // The evening before the first school day after the planned days can lie within them.
    let days_after = resolvers.iter();
    found.extend(
        days_after
            .filter_map(|resolver| resolver.next_school_day(last_day, 7))
            .flat_map(|day| day.lessons),
    );
    let mut lessons = BTreeMap::new();
    for lesson in found.into_iter().filter(|lesson| !lesson.is_cancelled()) {
        lessons.entry(lesson.id).or_insert(lesson);
    }

    let mut rules: Vec<_> = database
        .reminder_rules
        .iter()
        .filter(|rule| !rule.is_deleted() && rule.is_enabled)
        .collect();
    rules.sort_by_key(|rule| rule.id);
    let is_quiet_in_lessons = database.settings.quiet_during_lessons == Some(true);
    let mut planner = Planner {
        calendar,
        settings: &database.settings,
        options,
        now,
        horizon_end,
        lesson_blocks: if is_quiet_in_lessons {
            lesson_blocks(lessons.values())
        } else {
            Vec::new()
        },
        seen: HashSet::new(),
        candidates: Vec::new(),
        dropped: Vec::new(),
    };
    let items = items(database, calendar, options, &lessons);
    for item in &items {
        if item.deadline > now {
            for rule in AppliedRule::all(item, &rules) {
                planner.add_reminders(item, &rule);
            }
        }
    }

    let mut next_replan = match days {
        1 => horizon_end,
        _ => calendar.instant(today.add_days(days - 1), time),
    };
    let mut plan = planner.finish();
    let all = || plan.notifications.iter().chain(&plan.alarms);
    if let Some(last) = all().map(|reminder| reminder.fire).max() {
        next_replan = next_replan.min(last);
    }
    let mut sources = all()
        .map(|reminder| reminder.source)
        .chain(plan.dropped.iter().map(|reminder| reminder.source));
    // Lessons are known for the planned days only, which move on at midnight.
    if sources.any(|source| !source.is_completable()) {
        next_replan = next_replan.min(calendar.start_of_day(today.add_days(1)));
    }
    plan.next_replan = next_replan;
    plan
}

/// Something to be reminded of.
struct Item<'a> {
    source: ReminderSource,
    target: ReminderTarget,
    date: LocalDate,
    time: LocalTime,
    /// The instant of `date` and `time`.
    anchor: i64,
    deadline: i64,
    choices: Option<&'a ReminderOverride>,
    words: Words,
}

fn items<'a>(
    database: &'a Database,
    calendar: &Calendar,
    options: &PlanOptions,
    lessons: &BTreeMap<OccurrenceId, ResolvedLesson>,
) -> Vec<Item<'a>> {
    let archived: BTreeSet<Id<Timetable>> = database
        .timetables
        .iter()
        .filter(|timetable| timetable.archived_at.is_some())
        .map(|timetable| timetable.id)
        .collect();
    let is_archived = |id: Option<Id<Timetable>>| id.is_some_and(|id| archived.contains(&id));
    let item = |source, target, date, time: Option<LocalTime>, choices, words| {
        let anchor_time = time.unwrap_or(options.time_of_dates);
        let anchor = calendar.instant(date, anchor_time);
        Item {
            source,
            target,
            date,
            time: anchor_time,
            anchor,
            deadline: match time {
                Some(_) => anchor,
                None => calendar.start_of_day(date.add_days(1)),
            },
            choices,
            words,
        }
    };

    let mut items = Vec::new();
    for task in &database.tasks {
        let is_open = !task.is_deleted() && task.completed_at.is_none();
        let Some(due) = task.due.as_ref().filter(|_| is_open) else {
            continue;
        };
        let Some(date) = due.date().filter(|_| !is_archived(task.timetable_id)) else {
            continue;
        };
        let linked = task.linked_lesson.as_ref().filter(|link| link.date == date);
        let linked = linked.and_then(|link| {
            let lesson_id = link.lesson_id;
            lessons.get(&OccurrenceId::Lesson { lesson_id, date })
        });
        let time = match due {
            TaskDue::DateTime { time, .. } => Some(*time),
            _ => linked.map(|lesson| lesson.start_time),
        };
        let words = Words::Task {
            title: task.title.clone(),
            date,
            start: task.study_start(),
            time: due.time(),
        };
        let target = ReminderTarget::from(task.kind.as_str());
        let choices = task.reminder_override.as_ref();
        let source = ReminderSource::Task(task.id);
        items.push(item(source, target, date, time, choices, words));
    }
    for exam in &database.exams {
        if exam.is_deleted() || exam.completed_at.is_some() || is_archived(exam.timetable_id) {
            continue;
        }
        let words = Words::Exam {
            title: exam.title.clone(),
            date: exam.date,
            time: exam.start,
            room: exam.room.clone(),
        };
        let choices = exam.reminder_override.as_ref();
        let (source, target) = (ReminderSource::Exam(exam.id), ReminderTarget::Exam);
        items.push(item(source, target, exam.date, exam.start, choices, words));
    }
    for lesson in lessons.values() {
        let words = Words::Lesson {
            subject: lesson.subject.name.clone(),
            date: lesson.date,
            time: lesson.start_time,
            room: lesson.room.clone(),
        };
        let (source, target) = (ReminderSource::Lesson(lesson.id), ReminderTarget::Lesson);
        let time = Some(lesson.start_time);
        items.push(item(source, target, lesson.date, time, None, words));
    }
    for (date, first_start, words) in days_with_things_to_bring(lessons) {
        let (source, target) = (ReminderSource::PackBag(date), ReminderTarget::PackTonight);
        items.push(item(source, target, date, Some(first_start), None, words));
    }
    items
}

/// Days of all timetables together, with the start of their first lesson. A thing counts once per subject.
fn days_with_things_to_bring(
    lessons: &BTreeMap<OccurrenceId, ResolvedLesson>,
) -> Vec<(LocalDate, LocalTime, Words)> {
    let mut lessons: Vec<_> = lessons.values().collect();
    lessons.sort_by_key(|lesson| (lesson.date, lesson.start_time, lesson.end_time, lesson.id));
    let mut days = Vec::new();
    for day in lessons.chunk_by(|a, b| a.date == b.date) {
        let mut things = BTreeSet::new();
        let mut first_subject = None;
        for lesson in day {
            for thing in &lesson.bring_list {
                let thing = thing.trim_matches(is_space);
                if !thing.is_empty() {
                    things.insert((lesson.subject.id, thing));
                    first_subject.get_or_insert(&lesson.subject.name);
                }
            }
        }
        if let Some(first_subject) = first_subject {
            let date = day[0].date;
            let words = Words::PackBag {
                date,
                items: things.len() as i64,
                first_subject: first_subject.clone(),
            };
            days.push((date, day[0].start_time, words));
        }
    }
    days
}

/// A rule with the choices of one item applied.
struct AppliedRule<'a> {
    id: Option<Id<ReminderRule>>,
    offsets: &'a [ReminderOffset],
    requested_tier: DeliveryTier,
    follow_up: Option<&'a FollowUp>,
    quiet_hours: Option<&'a QuietHours>,
    is_preset: bool,
}

impl<'a> AppliedRule<'a> {
    /// The rules for `item`, by ID.
    fn all(item: &Item<'a>, rules: &[&'a ReminderRule]) -> Vec<Self> {
        let choices = item.choices;
        if choices.is_some_and(|choices| !choices.is_enabled) {
            return Vec::new();
        }
        let own_offsets = choices.and_then(|choices| choices.offsets.as_deref());
        let own_tier = choices.and_then(|choices| choices.tier.clone());
        let follow_up = |of_rule: Option<&'a FollowUp>| match choices.map(|item| &item.follow_up) {
            None | Some(FollowUpOverride::Inherit) => of_rule,
            Some(FollowUpOverride::None) => None,
            Some(FollowUpOverride::Custom { follow_up }) => Some(follow_up),
        };
        let applied: Vec<_> = rules
            .iter()
            .filter(|rule| rule.target == item.target)
            .map(|rule| AppliedRule {
                id: Some(rule.id),
                offsets: own_offsets.unwrap_or(&rule.offsets),
                requested_tier: own_tier.clone().unwrap_or_else(|| rule.tier.clone()),
                follow_up: follow_up(rule.follow_up.as_ref()),
                quiet_hours: rule.quiet_hours.as_ref(),
                // A tier chosen for the item is the user's choice.
                is_preset: own_tier.is_none() && rule.origin == RuleOrigin::Preset,
            })
            .collect();
        match own_offsets {
            Some(offsets) if applied.is_empty() => vec![AppliedRule {
                id: None,
                offsets,
                requested_tier: own_tier.unwrap_or(DeliveryTier::Standard),
                follow_up: follow_up(None),
                quiet_hours: None,
                is_preset: false,
            }],
            _ => applied,
        }
    }
}

/// [`DeliveryTier`] in the order of urgency.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tier {
    Standard,
    TimeSensitive,
    Alarm,
}

struct Candidate<'i, 'a> {
    id: ReminderId,
    key: String,
    item: &'i Item<'a>,
    rule_id: Option<Id<ReminderRule>>,
    requested_tier: DeliveryTier,
    tier: Tier,
    tier_changes: Vec<TierChange>,
    fire: i64,
    is_moved: bool,
    is_follow_up: bool,
}

impl Candidate<'_, '_> {
    fn order(&self) -> (i64, Reverse<Tier>, ReminderId) {
        (self.fire, Reverse(self.tier), self.id)
    }

    fn dropped(&self, reason: DropReason) -> DroppedReminder {
        DroppedReminder {
            id: self.id,
            source: self.item.source,
            rule_id: self.rule_id,
            fire: Some(self.fire),
            is_follow_up: self.is_follow_up,
            reason,
        }
    }
}

struct Planner<'i, 'a> {
    calendar: &'i Calendar,
    settings: &'i AppSettings,
    options: &'i PlanOptions,
    now: i64,
    horizon_end: i64,
    /// Empty unless reminders wait for the end of lessons.
    lesson_blocks: Vec<Range<i64>>,
    /// Keys of all reminders so far; the same one twice, from an offset listed twice, is one reminder.
    seen: HashSet<String>,
    candidates: Vec<Candidate<'i, 'a>>,
    dropped: Vec<DroppedReminder>,
}

impl<'i, 'a> Planner<'i, 'a> {
    fn is_planned(&self, instant: i64) -> bool {
        self.now < instant && instant <= self.horizon_end
    }

    /// The reminders of one item by one rule. The key texts are frozen: they decide the IDs.
    fn add_reminders(&mut self, item: &'i Item<'a>, rule: &AppliedRule) {
        let rule_name = rule
            .id
            .map_or_else(|| "override".to_owned(), |id| id.to_string());
        for offset in rule.offsets {
            let mut clock = (item.date, item.time);
            let (name, wanted) = match offset {
                ReminderOffset::MinutesBefore { minutes } => {
                    (format!("m{minutes}"), moved_by(item.anchor, *minutes, -1))
                }
                ReminderOffset::DaysBefore { days, at } => {
                    let name = format!("d{days}@{at}");
                    let days = Some(*days).filter(|days| *days >= 0);
                    let date = days.and_then(|days| item.date.checked_add_days(-days));
                    clock = date.map_or(clock, |date| (date, *at));
                    let wanted = date.map(|date| self.calendar.instant(date, *at));
                    (name, wanted)
                }
                ReminderOffset::Unknown(json) => (format!("u:{}", json.to_canonical()), None),
            };
            let (date, time) = clock;
            let key = format!("r1|{}|{rule_name}|{name}|{date}T{time}", item.source);
            if !self.seen.insert(key.clone()) {
                continue;
            }
            let Some(wanted) = wanted else {
                if item.anchor <= self.horizon_end {
                    let is_unknown = matches!(offset, ReminderOffset::Unknown(_));
                    self.drop_without_time(item, rule, &key, false, is_unknown);
                }
                continue;
            };
            let Some(fire) = self.add(item, rule, &key, wanted, false) else {
                continue;
            };
            if let Some(follow_up) = rule.follow_up.filter(|_| item.source.is_completable()) {
                self.add_follow_up(item, rule, &key, fire, follow_up);
            }
        }
    }

    fn add_follow_up(
        &mut self,
        item: &'i Item<'a>,
        rule: &AppliedRule,
        first_key: &str,
        first_fire: i64,
        follow_up: &FollowUp,
    ) {
        let (name, wanted) = match follow_up {
            FollowUp::AfterMinutes { minutes } => (
                format!("a{minutes}"),
                moved_by(first_fire, *minutes, 1).filter(|_| *minutes > 0),
            ),
            FollowUp::NextMorning { at } => {
                let next_day = self.calendar.local(first_fire).0.checked_add_days(1);
                let wanted = next_day.map(|date| self.calendar.instant(date, *at));
                (format!("n{at}"), wanted)
            }
            FollowUp::Unknown(json) => (format!("u:{}", json.to_canonical()), None),
        };
        let key = format!("{first_key}|f|{name}");
        if !self.seen.insert(key.clone()) {
            return;
        }
        if let Some(wanted) = wanted {
            self.add(item, rule, &key, wanted, true);
        } else if self.is_planned(first_fire) {
            let is_unknown = matches!(follow_up, FollowUp::Unknown(_));
            self.drop_without_time(item, rule, &key, true, is_unknown);
        }
    }

    fn drop_without_time(
        &mut self,
        item: &Item,
        rule: &AppliedRule,
        key: &str,
        is_follow_up: bool,
        is_unknown: bool,
    ) {
        self.dropped.push(DroppedReminder {
            id: ReminderId(fnv1a(key)),
            source: item.source,
            rule_id: rule.id,
            fire: None,
            is_follow_up,
            reason: if is_unknown {
                DropReason::UnsupportedOffset
            } else {
                DropReason::InvalidOffset
            },
        });
    }

    /// Finds the time for a reminder wanted at `wanted` and returns it, or drops the reminder.
    fn add(
        &mut self,
        item: &'i Item<'a>,
        rule: &AppliedRule,
        key: &str,
        wanted: i64,
        is_follow_up: bool,
    ) -> Option<i64> {
        let id = ReminderId(fnv1a(key));
        let mut tier_changes = Vec::new();
        let mut tier = match rule.requested_tier {
            DeliveryTier::Standard => Tier::Standard,
            DeliveryTier::TimeSensitive => Tier::TimeSensitive,
            DeliveryTier::Alarm => Tier::Alarm,
            DeliveryTier::Unknown(_) => {
                tier_changes.push(TierChange::UnknownTier);
                Tier::Standard
            }
        };
        if tier == Tier::Alarm
            && let Some(reason) = self.why_silent(is_follow_up, rule.is_preset)
        {
            tier_changes.push(reason);
            tier = Tier::TimeSensitive;
        }

        let (global, blocks) = match tier {
            Tier::Alarm => (None, &[][..]),
            _ => (
                self.settings.global_quiet_hours.as_ref(),
                &self.lesson_blocks[..],
            ),
        };
        let windows: Vec<_> = global.into_iter().chain(rule.quiet_hours).collect();
        let mut fire = self.after_quiet(wanted, &windows, blocks);
        if fire > item.deadline && item.source.is_completable() && !blocks.is_empty() {
            let without_lessons = self.after_quiet(wanted, &windows, &[]);
            let block = blocks.iter().find(|block| block.contains(&without_lessons));
            if let Some(start) = block.map(|block| block.start)
                && without_lessons <= item.deadline
            {
                let is_free = self.after_quiet(start, &windows, &[]) == start;
                let is_possible = start > self.now || self.options.shown_early.contains(&id);
                fire = if is_free && is_possible {
                    start
                } else {
                    without_lessons
                };
            }
        }

        let candidate = Candidate {
            id,
            key: key.to_owned(),
            item,
            rule_id: rule.id,
            requested_tier: rule.requested_tier.clone(),
            tier,
            tier_changes,
            fire,
            is_moved: fire != wanted,
            is_follow_up,
        };
        if fire <= item.deadline {
            self.candidates.push(candidate);
            return Some(fire);
        }
        if self.is_planned(wanted) {
            let reason = if wanted <= item.deadline {
                DropReason::QuietHoursAfterDue
            } else {
                DropReason::AfterDue
            };
            self.dropped.push(candidate.dropped(reason));
        }
        None
    }

    fn why_silent(&self, is_follow_up: bool, is_preset: bool) -> Option<TierChange> {
        let policy = &self.settings.alarm_policy;
        let reasons = [
            (is_follow_up, TierChange::FollowUpNeverAlarm),
            (
                is_preset && !policy.allows_preset_rules,
                TierChange::PresetRuleAlarm,
            ),
            (!policy.is_enabled, TierChange::AlarmsDisabled),
            (!self.options.can_ring, TierChange::AlarmsUnavailable),
        ];
        let first = reasons.into_iter().find(|(applies, _)| *applies);
        first.map(|(_, reason)| reason)
    }

    /// Moves an instant to the end of every quiet time it falls into. Quiet hours that together cover the whole day have
    /// no end, so it gives up after some rounds and leaves the rest to the deadline.
    fn after_quiet(&self, instant: i64, windows: &[&QuietHours], blocks: &[Range<i64>]) -> i64 {
        let mut current = instant;
        for _ in 0..8 {
            let before = current;
            if let Some(block) = blocks.iter().find(|block| block.contains(&current)) {
                current = block.end;
            }
            for window in windows {
                let (date, time) = self.calendar.local(current);
                if window.contains(time) {
                    let ends_tomorrow = window.crosses_midnight() && time >= window.start;
                    let end_date = date.add_days(i64::from(ends_tomorrow));
                    // Within a repeated hour the first end can be over already.
                    let (first, last) = self.calendar.instants(end_date, window.end);
                    current = current.max(if first > current { first } else { last });
                }
            }
            if current == before {
                break;
            }
        }
        current
    }

    /// The steps for all reminders together. Leaves `next_replan` to the caller.
    fn finish(mut self) -> ReminderPlan {
        let mut candidates = std::mem::take(&mut self.candidates);
        candidates.retain(|candidate| self.is_planned(candidate.fire));

        candidates.sort_by_key(|item| {
            let rank = (Reverse(item.tier), item.is_follow_up, item.id);
            (item.item.source, item.fire, rank)
        });
        candidates.dedup_by(|later, first| {
            let is_duplicate = (later.item.source, later.fire) == (first.item.source, first.fire);
            if is_duplicate {
                self.dropped.push(later.dropped(DropReason::Duplicate));
            }
            is_duplicate
        });

        candidates.sort_by_key(Candidate::order);
        let mut alarm_overflow = Vec::new();
        let alarms = candidates
            .iter_mut()
            .filter(|item| item.tier == Tier::Alarm);
        for candidate in alarms.skip(self.options.max_alarms) {
            candidate.tier = Tier::TimeSensitive;
            candidate.tier_changes.push(TierChange::AlarmLimitReached);
            alarm_overflow.push(candidate.id);
        }
        alarm_overflow.sort();

        let policy = &self.settings.time_sensitive_policy;
        let max_lead = policy.max_lead_minutes.max(0).saturating_mul(MINUTE);
        for candidate in &mut candidates {
            let reason = if !policy.is_enabled {
                TierChange::TimeSensitiveDisabled
            } else if candidate.item.anchor - candidate.fire > max_lead {
                TierChange::LeadTimeTooLong
            } else {
                continue;
            };
            if candidate.tier == Tier::TimeSensitive {
                candidate.tier = Tier::Standard;
                candidate.tier_changes.push(reason);
            }
        }

        candidates.sort_by_key(Candidate::order);
        let (alarms, mut notifications): (Vec<_>, Vec<_>) = candidates
            .into_iter()
            .partition(|candidate| candidate.tier == Tier::Alarm);
        let budget = self.options.max_notifications.min(notifications.len());
        let over_budget = notifications.split_off(budget);
        let too_many = over_budget
            .iter()
            .map(|item| item.dropped(DropReason::Budget));
        self.dropped.extend(too_many);
        self.dropped.sort_by_key(|item| {
            let fire = item.fire.unwrap_or(i64::MAX);
            (fire, item.id, item.reason.as_str())
        });

        let planned = |items: Vec<Candidate>| {
            let items = items.into_iter();
            items.map(|item| self.planned(item)).collect()
        };
        ReminderPlan {
            generated_at: self.now,
            horizon_end: self.horizon_end,
            notifications: planned(notifications),
            alarms: planned(alarms),
            is_saturated: !over_budget.is_empty(),
            alarm_overflow,
            next_replan: self.horizon_end,
            dropped: self.dropped,
        }
    }

    fn planned(&self, candidate: Candidate) -> PlannedReminder {
        let local_fire = self.calendar.local(candidate.fire);
        let item = candidate.item;
        PlannedReminder {
            id: candidate.id,
            fire: candidate.fire,
            local_fire,
            requested_tier: candidate.requested_tier,
            tier: match candidate.tier {
                Tier::Standard => DeliveryTier::Standard,
                Tier::TimeSensitive => DeliveryTier::TimeSensitive,
                Tier::Alarm => DeliveryTier::Alarm,
            },
            tier_changes: candidate.tier_changes,
            text: item.words.text(local_fire.0, candidate.is_follow_up),
            source: item.source,
            target: item.target.clone(),
            rule_id: candidate.rule_id,
            is_follow_up: candidate.is_follow_up,
            is_moved: candidate.is_moved,
            alarm_id: (candidate.tier == Tier::Alarm).then(|| alarm_id(&candidate.key)),
        }
    }
}

/// `minutes` after (`sign` 1) or before (-1) an instant. `None` for negative minutes and outside the years that can be
/// stored.
fn moved_by(instant: i64, minutes: i64, sign: i64) -> Option<i64> {
    let distance = minutes.checked_mul(MINUTE).filter(|ms| *ms >= 0)?;
    let moved = instant.checked_add(sign * distance)?;
    Millis::new(moved).map(Millis::get)
}

/// FNV-1a with 64 bits: short, and the same on every platform and in every version.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// The UUID of an alarm, from two hashes of its key.
fn alarm_id(key: &str) -> Uuid {
    let high = u128::from(fnv1a(key));
    let low = u128::from(fnv1a(&format!("{key}\u{1F}uuid")));
    Uuid::custom((high << 64 | low).to_be_bytes())
}
