// SPDX-License-Identifier: MIT OR Apache-2.0
//! Resolves the dates of one timetable. The order of the steps in [`Resolver::day`] is part of the data format: all
//! platforms must agree on what a stored change means.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::Hash;

use super::conflicts::overlaps;
use super::details::{Details, merged};
use super::placement::{Bells, Placed, place};
use super::rotation::RotationCalendar;
use super::*;
use crate::calendar::Calendar;
use crate::model::{
    Database, Entity, LessonPatch, LessonSlot, LessonValidity, OneOffLesson, OverrideChange,
    Rotation, TimeStructure, Weekday,
};

/// Answers questions about one timetable of a database. Building it sorts the data once; then every date costs about
/// the lessons and changes it has.
///
/// Deleted records are skipped. Of records with the same ID the first live one counts.
pub struct Resolver<'a> {
    pub(super) timetable: &'a Timetable,
    calendar: Calendar,
    rotation: RotationCalendar<'a>,
    subjects: HashMap<Id<Subject>, &'a Subject>,
    bells: HashMap<Id<BellSchedule>, Bells<'a>>,
    /// By day of the timetable, then ID.
    pub(super) lessons: BTreeMap<DayKey, Vec<&'a Lesson>>,
    /// Of every timetable: a lesson may name a foreign one.
    pub(super) terms: HashMap<Id<Term>, &'a Term>,
    own_terms: Vec<&'a Term>,
    breaks: Vec<&'a CalendarBreak>,
    /// By date, then in the order in which they take effect.
    overrides: HashMap<LocalDate, Vec<&'a ScheduleOverride>>,
}

fn live<E: Entity>(records: &[E]) -> impl Iterator<Item = &E> {
    records.iter().filter(|record| !record.is_deleted())
}

fn first_by_id<K: Hash + Eq, T>(items: impl Iterator<Item = (K, T)>) -> HashMap<K, T> {
    let mut map = HashMap::new();
    for (id, item) in items {
        map.entry(id).or_insert(item);
    }
    map
}

impl<'a> Resolver<'a> {
    /// `None` when there is no live timetable with this ID. An archived one can be resolved.
    pub fn new(
        database: &'a Database,
        timetable_id: Id<Timetable>,
        calendar: &Calendar,
    ) -> Option<Self> {
        let timetable =
            live(&database.timetables).find(|timetable| timetable.id == timetable_id)?;

        let mut lessons: BTreeMap<DayKey, Vec<&Lesson>> = BTreeMap::new();
        for lesson in live(&database.lessons).filter(|item| item.timetable_id == timetable_id) {
            let day = lesson.occurrence.day.clone();
            lessons.entry(day).or_default().push(lesson);
        }
        for lessons in lessons.values_mut() {
            lessons.sort_by_key(|lesson| lesson.id);
        }

        let terms = first_by_id(live(&database.terms).map(|term| (term.id, term)));
        let mut own_terms: Vec<_> = terms
            .values()
            .copied()
            .filter(|term| term.timetable_id == timetable_id && !term.range.is_empty())
            .collect();
        own_terms.sort_by_key(|term| (term.range.start, term.range.end, term.id));

        let mut breaks: Vec<_> = live(&database.breaks)
            .filter(|item| item.timetable_id.is_none_or(|id| id == timetable_id))
            .filter(|item| !item.range.is_empty())
            .collect();
        breaks.sort_by_key(|item| (item.range.start, item.range.end, item.id));

        let mut overrides: HashMap<LocalDate, Vec<&ScheduleOverride>> = HashMap::new();
        for change in live(&database.overrides).filter(|item| item.timetable_id == timetable_id) {
            overrides.entry(change.date).or_default().push(change);
        }
        for changes in overrides.values_mut() {
            changes.sort_by_key(|change| (change.meta.updated_at, change.id));
        }

        let own_bells =
            live(&database.bell_schedules).filter(|bells| bells.timetable_id == timetable_id);
        Some(Resolver {
            timetable,
            calendar: calendar.clone(),
            rotation: RotationCalendar::new(timetable, breaks.iter().map(|item| &item.range)),
            subjects: first_by_id(live(&database.subjects).map(|subject| (subject.id, subject))),
            bells: first_by_id(own_bells.map(|bells| (bells.id, Bells::new(bells)))),
            lessons,
            terms,
            own_terms,
            breaks,
            overrides,
        })
    }

    /// One for each timetable in use, in the user's order. Archived timetables are left out, so their lessons cause no
    /// reminders and no quiet times.
    pub fn all(database: &'a Database, calendar: &Calendar) -> Vec<Self> {
        let mut timetables: Vec<_> = live(&database.timetables)
            .filter(|timetable| timetable.archived_at.is_none())
            .collect();
        timetables.sort_by_key(|timetable| (timetable.sort_index, timetable.id));
        let resolver = |timetable: &&Timetable| Resolver::new(database, timetable.id, calendar);
        timetables.iter().filter_map(resolver).collect()
    }

    pub fn timetable(&self) -> &'a Timetable {
        self.timetable
    }

    pub(super) fn default_bells(&self) -> Option<&Bells<'a>> {
        match &self.timetable.time_structure {
            TimeStructure::BellSchedule { default_id, .. } => self.bells.get(default_id),
            TimeStructure::FreeForm { .. } => None,
        }
    }

    pub(super) fn bells_on(&self, weekday: Weekday) -> Option<&Bells<'a>> {
        let id = self.timetable.time_structure.bell_schedule_on(weekday)?;
        self.bells.get(&id)
    }

    /// Without a week cycle, or a week, the restriction to cycle weeks has no meaning and every lesson runs.
    pub(super) fn runs_in_week(&self, lesson: &Lesson, cycle_week: Option<i64>) -> bool {
        match (&lesson.occurrence.cycle_weeks, cycle_week) {
            (Some(weeks), Some(week)) => weeks.contains(&week),
            _ => true,
        }
    }

    fn is_valid_on(&self, validity: &LessonValidity, date: LocalDate) -> bool {
        match validity {
            LessonValidity::Always => true,
            LessonValidity::Unknown(_) => false,
            LessonValidity::Range { range } => range.contains(date),
            LessonValidity::Terms { term_ids } => term_ids
                .iter()
                .filter_map(|id| self.terms.get(id))
                .any(|term| term.range.contains(date)),
        }
    }

    /// The lessons of a date.
    ///
    /// 1. The rotation gives the cycle week or day, whatever changes there are.
    /// 2. The date runs its own day of the timetable if the weekday is enabled and no break covers it.
    /// 3. A `followDay` change replaces that day, and the week if it names one. It also makes a day off a school day.
    /// 4. The bell schedule is that of the real weekday, also in step 3, or the one of a `useBellSchedule` change.
    /// 5. Lessons of that day run if the cycle week matches and they are valid on the real date.
    /// 6. A `cancelDay` change cancels them all. They stay in the result.
    /// 7. Changes of single lessons apply, then added lessons join. Those take place on a cancelled day too.
    ///
    /// Of changes that compete, the later one wins: by `meta.updated_at`, then by ID. Changes of the same lesson add up
    /// field by field, and a later change of a lesson takes back an earlier cancellation.
    pub fn day(&self, date: LocalDate) -> DaySchedule {
        let weekday = date.weekday();
        let mut warnings = Vec::new();
        let changes = self.changes_on(date, &mut warnings);

        let natural_cycle_week = self.rotation.cycle_week(date);
        let natural_day_key = self.timetable.enabled_days.contains(&weekday);
        let natural_day_key = natural_day_key
            .then(|| self.rotation.day_key(date))
            .flatten();
        let active_break = self.breaks.iter().find(|item| item.range.contains(date));
        let mut day_key = natural_day_key.clone().filter(|_| active_break.is_none());
        let mut cycle_week = natural_cycle_week;
        if let Some((id, followed, week)) = changes.follow_day {
            day_key = Some(followed.clone());
            if let (Some(week), Rotation::WeekCycle { cycle }) = (week, &self.timetable.rotation)
                && (1..=cycle.length.max(1)).contains(&week)
            {
                cycle_week = Some(week);
            }
            if !self.rotation.has_kind(followed) {
                warnings.push(Warning {
                    override_id: Some(id),
                    ..Warning::new(WarningKind::FollowDayKindMismatch)
                });
            }
        }

        let own_bells = self.bells_on(weekday);
        let set_bells = changes
            .bell_schedule
            .and_then(|(id, bells)| Some((id, self.bells.get(&bells)?)));
        let mut missing_bells = |override_id, bell_schedule_id| {
            warnings.push(Warning {
                override_id,
                bell_schedule_id: Some(bell_schedule_id),
                ..Warning::new(WarningKind::MissingBellSchedule)
            });
        };
        if let (Some((id, bells)), None) = (changes.bell_schedule, set_bells) {
            missing_bells(Some(id), bells);
        }
        if let Some(id) = self.timetable.time_structure.bell_schedule_on(weekday)
            && own_bells.is_none()
            && set_bells.is_none()
            && (day_key.is_some() || !changes.added.is_empty())
        {
            missing_bells(None, id);
        }
        let followed_bells = match changes.follow_day {
            Some((_, DayKey::Weekday { weekday }, _)) => self.bells_on(*weekday),
            _ => None,
        };

        let mut day = Day {
            resolver: self,
            date,
            own_bells,
            bells: set_bells.map(|(_, bells)| bells).or(own_bells),
            known_bells: [self.default_bells(), own_bells, followed_bells]
                .into_iter()
                .flatten()
                .collect(),
            bells_by: set_bells.map(|(id, _)| id),
            lessons: Vec::new(),
            conflicts: Vec::new(),
            warnings,
        };
        let mut present = BTreeSet::new();
        for lesson in day_key
            .iter()
            .filter_map(|key| self.lessons.get(key))
            .flatten()
        {
            if self.runs_in_week(lesson, cycle_week) && self.is_valid_on(&lesson.validity, date) {
                present.insert(lesson.id);
                day.add_regular(lesson, &changes);
            }
        }
        for (lesson_id, ids) in &changes.of_lessons {
            if !present.contains(lesson_id) {
                let ids: BTreeSet<_> = ids.iter().map(|(id, _)| *id).collect();
                day.warnings.extend(ids.into_iter().map(|id| Warning {
                    lesson_id: Some(*lesson_id),
                    override_id: Some(id),
                    ..Warning::new(WarningKind::OverrideTargetNotScheduled)
                }));
            }
        }
        for (id, lesson) in &changes.added {
            day.add_extra(*id, lesson);
        }

        let Day {
            bells,
            bells_by,
            mut lessons,
            mut conflicts,
            warnings,
            ..
        } = day;
        lessons.sort_by_key(|lesson| (lesson.start_time, lesson.end_time, lesson.id));
        conflicts.extend(overlaps(&lessons));
        conflicts.sort();
        DaySchedule {
            date,
            timetable_id: self.timetable.id,
            cycle_label: self.rotation.label(day_key.as_ref(), cycle_week),
            is_school_day: day_key.is_some() && changes.cancelled_day.is_empty(),
            day_key,
            cycle_week,
            active_break: active_break.map(|item| item.id),
            cancelled_by: changes.cancelled_day.last().copied(),
            bell_schedule_id: bells.map(|bells| bells.id),
            term_id: self
                .own_terms
                .iter()
                .find(|term| term.range.contains(date))
                .map(|term| term.id),
            natural_day_key,
            natural_cycle_week,
            follows_day_by: changes.follow_day.map(|(id, ..)| id),
            bell_schedule_by: bells_by,
            lessons,
            conflicts,
            warnings,
        }
    }

    /// The changes of a date by what they do. Warns about those without effect.
    fn changes_on(&self, date: LocalDate, warnings: &mut Vec<Warning>) -> Changes<'a> {
        let mut changes = Changes::default();
        let (mut follow, mut bells) = (Vec::new(), Vec::new());
        for item in self.overrides.get(&date).into_iter().flatten() {
            let id = item.id;
            match &item.change {
                OverrideChange::FollowDay { day, cycle_week } => {
                    follow.push((id, day, *cycle_week))
                }
                OverrideChange::UseBellSchedule { bell_schedule_id } => {
                    bells.push((id, *bell_schedule_id));
                }
                OverrideChange::CancelDay { .. } => changes.cancelled_day.push(id),
                OverrideChange::CancelLesson { lesson_id } => {
                    let of_lesson = changes.of_lessons.entry(*lesson_id).or_default();
                    of_lesson.push((id, None));
                }
                OverrideChange::ModifyLesson { lesson_id, patch } => {
                    let of_lesson = changes.of_lessons.entry(*lesson_id).or_default();
                    of_lesson.push((id, Some(patch)));
                }
                OverrideChange::AddLesson { lesson } => changes.added.push((id, lesson)),
                OverrideChange::Unknown(_) => warnings.push(Warning {
                    override_id: Some(id),
                    ..Warning::new(WarningKind::UnknownOverride)
                }),
            }
        }
        changes.added.sort_by_key(|(id, _)| *id);
        changes.follow_day = follow.pop();
        changes.bell_schedule = bells.pop();
        let mut superseded = |loser, winner| {
            warnings.push(Warning {
                override_id: Some(loser),
                superseded_by: winner,
                ..Warning::new(WarningKind::SupersededOverride)
            });
        };
        for (loser, ..) in follow {
            superseded(loser, changes.follow_day.map(|(id, ..)| id));
        }
        for (loser, _) in bells {
            superseded(loser, changes.bell_schedule.map(|(id, _)| id));
        }
        changes
    }

    /// Lessons that are not cancelled, by the instants of start and end, then ID.
    fn taking_place(&self, date: LocalDate) -> Vec<ResolvedLesson> {
        let mut lessons = self.day(date).lessons;
        lessons.retain(|lesson| !lesson.is_cancelled());
        lessons.sort_by_key(|lesson| (lesson.start, lesson.end, lesson.id));
        lessons
    }

    /// Lessons that are not cancelled and share time with the half-open range of instants, by start, end and ID.
    pub fn lessons_between(&self, range: Range<i64>) -> Vec<ResolvedLesson> {
        if range.is_empty() {
            return Vec::new();
        }
        let last = self.calendar.local(range.end).0;
        let mut found = Vec::new();
        let mut date = Some(self.calendar.local(range.start).0);
        while let Some(day) = date.filter(|day| *day <= last) {
            let lessons = self.taking_place(day).into_iter();
            found.extend(lessons.filter(|item| {
                // A lesson inside the hour that a clock change skips can have no length.
                let end = if item.start == item.end {
                    item.end + 1
                } else {
                    item.end
                };
                item.start < range.end && end > range.start
            }));
            date = day.checked_add_days(1);
        }
        found.sort_by_key(|lesson| (lesson.start, lesson.end, lesson.id));
        found
    }

    /// The first school day after `date`, at most `days` later.
    pub fn next_school_day(&self, date: LocalDate, days: u16) -> Option<DaySchedule> {
        (1..=i64::from(days))
            .map(|offset| self.day(date.add_days(offset)))
            .find(|day| day.is_school_day)
    }

    /// What is on at the instant `now`. A lesson is on from its start until just before its end. Of lessons that overlap,
    /// the one that started last is the current one, then the one that ends first.
    pub fn now_and_next(&self, now: i64) -> NowNext {
        let today = self.calendar.local(now).0;
        let schedule = self.day(today);
        let mut lessons = schedule.lessons;
        lessons.retain(|lesson| !lesson.is_cancelled());
        lessons.sort_by_key(|lesson| (lesson.start, lesson.end, lesson.id));

        let current = lessons
            .iter()
            .filter(|lesson| lesson.start <= now && now < lesson.end)
            .min_by_key(|lesson| (Reverse(lesson.start), lesson.end, lesson.id))
            .cloned();
        let state = match (&current, schedule.active_break) {
            (Some(_), _) => NowState::InLesson,
            (None, Some(id)) if lessons.is_empty() => NowState::InBreak(id),
            _ if lessons.is_empty() => NowState::NoLessonsToday,
            _ if lessons.iter().all(|lesson| now < lesson.start) => NowState::BeforeFirstLesson,
            _ if lessons.iter().all(|lesson| now >= lesson.end) => NowState::AfterLastLesson,
            _ => NowState::BetweenLessons,
        };
        let later_days = (1..=NEXT_LESSON_DAYS).map(|days| self.taking_place(today.add_days(days)));
        let next = std::iter::once(lessons)
            .chain(later_days)
            .flatten()
            .find(|lesson| lesson.start > now);
        NowNext {
            state,
            remaining: current.as_ref().map(|lesson| lesson.end - now),
            current,
            until_next: next.as_ref().map(|lesson| lesson.start.saturating_sub(now)),
            next,
        }
    }
}

/// How far ahead [`Resolver::now_and_next`] looks: over any holidays but the summer.
const NEXT_LESSON_DAYS: i64 = 31;

/// A change of one lesson; `None` cancels it.
type LessonOverride<'a> = (Id<ScheduleOverride>, Option<&'a LessonPatch>);

/// The changes of one date.
#[derive(Default)]
struct Changes<'a> {
    follow_day: Option<(Id<ScheduleOverride>, &'a DayKey, Option<i64>)>,
    bell_schedule: Option<(Id<ScheduleOverride>, Id<BellSchedule>)>,
    cancelled_day: Vec<Id<ScheduleOverride>>,
    /// In the order in which they take effect.
    of_lessons: BTreeMap<Id<Lesson>, Vec<LessonOverride<'a>>>,
    /// By ID.
    added: Vec<(Id<ScheduleOverride>, &'a OneOffLesson)>,
}

/// A date while its lessons are put together.
struct Day<'r, 'a> {
    resolver: &'r Resolver<'a>,
    date: LocalDate,
    /// The bell schedule of the weekday, and the one in use.
    own_bells: Option<&'r Bells<'a>>,
    bells: Option<&'r Bells<'a>>,
    /// Where to look up periods that are not in `bells`.
    known_bells: Vec<&'r Bells<'a>>,
    bells_by: Option<Id<ScheduleOverride>>,
    lessons: Vec<ResolvedLesson>,
    conflicts: Vec<Conflict>,
    warnings: Vec<Warning>,
}

/// What a warning says about its lesson.
#[derive(Clone, Copy)]
struct Origin {
    occurrence: OccurrenceId,
    lesson_id: Option<Id<Lesson>>,
    override_id: Option<Id<ScheduleOverride>>,
    is_cancelled: bool,
}

impl Origin {
    fn warning(&self, kind: WarningKind) -> Warning {
        Warning {
            occurrence: Some(self.occurrence),
            lesson_id: self.lesson_id,
            override_id: self.override_id,
            ..Warning::new(kind)
        }
    }
}

impl<'a> Day<'_, 'a> {
    /// A problem that the user can mend. Not worth a conflict when the lesson is cancelled anyway.
    fn report(&mut self, origin: Origin, kind: ConflictKind, warning: Warning) {
        self.warnings.push(warning);
        if !origin.is_cancelled {
            let lessons = vec![origin.occurrence];
            self.conflicts.push(Conflict { kind, lessons });
        }
    }

    fn subject(&mut self, origin: Origin, id: Id<Subject>) -> Option<&'a Subject> {
        let subject = self.resolver.subjects.get(&id).copied();
        if subject.is_none() {
            let warning = Warning {
                subject_id: Some(id),
                ..origin.warning(WarningKind::MissingSubject)
            };
            self.report(origin, ConflictKind::MissingSubject, warning);
        }
        subject
    }

    fn place(&mut self, origin: Origin, slot: &LessonSlot) -> Option<Placed> {
        let warning = |kind| Warning {
            period_id: match slot {
                LessonSlot::Period { period_id, .. } => Some(*period_id),
                LessonSlot::Time { .. } => None,
            },
            ..origin.warning(kind)
        };
        match place(slot, self.bells, &self.known_bells) {
            Ok(placed) => {
                if placed.is_mapped {
                    self.warnings
                        .push(warning(WarningKind::PeriodMappedByOrdinal));
                }
                if placed.is_shortened {
                    let warning = warning(WarningKind::SpanExceedsSchedule);
                    self.report(origin, ConflictKind::SpanExceedsSchedule, warning);
                }
                Some(placed)
            }
            Err(kind) => {
                let warning = warning(match kind {
                    ConflictKind::InvalidTimeRange => WarningKind::InvalidTimeRange,
                    _ => WarningKind::PeriodNotInSchedule,
                });
                self.report(origin, kind, warning);
                None
            }
        }
    }

    fn add_regular(&mut self, lesson: &'a Lesson, changes: &Changes) {
        let mut is_cancelled = false;
        let mut patch = LessonPatch::default();
        let mut applied: BTreeSet<_> = changes.cancelled_day.iter().copied().collect();
        applied.extend(changes.follow_day.map(|(id, ..)| id));
        for (id, change) in changes.of_lessons.get(&lesson.id).into_iter().flatten() {
            applied.insert(*id);
            is_cancelled = change.is_none();
            if let Some(change) = change {
                patch = merged(patch, change);
            }
        }
        let origin = Origin {
            occurrence: OccurrenceId::Lesson {
                lesson_id: lesson.id,
                date: self.date,
            },
            lesson_id: Some(lesson.id),
            override_id: None,
            is_cancelled: is_cancelled || !changes.cancelled_day.is_empty(),
        };

        let Some(own_subject) = self.subject(origin, lesson.subject_id) else {
            return;
        };
        let substitute = patch.subject_id.filter(|id| *id != own_subject.id);
        let substitute = substitute.and_then(|id| self.subject(origin, id));
        let subject = substitute.unwrap_or(own_subject);
        let slot = patch.slot.as_ref().unwrap_or(&lesson.slot);
        let Some(placed) = self.place(origin, slot) else {
            return;
        };

        let unchanged = Details::from(lesson).complete(own_subject, &LessonPatch::default());
        let details = Details::from(lesson).complete(subject, &patch);
        let usual = place(&lesson.slot, self.own_bells, &self.known_bells);
        let is_usual_time =
            usual.is_ok_and(|usual| (usual.start, usual.end) == (placed.start, placed.end));
        let changes: Vec<_> = [
            (LessonChange::Time, !is_usual_time),
            (LessonChange::Subject, subject.id != own_subject.id),
            (LessonChange::Room, details.room != unchanged.room),
            (
                LessonChange::Building,
                details.building != unchanged.building,
            ),
            (LessonChange::Teacher, details.teacher != unchanged.teacher),
            (
                LessonChange::LessonType,
                details.lesson_type != unchanged.lesson_type,
            ),
            (LessonChange::Notes, details.notes != unchanged.notes),
            (
                LessonChange::BringList,
                details.bring_list != unchanged.bring_list,
            ),
        ]
        .into_iter()
        .filter_map(|(change, is_changed)| is_changed.then_some(change))
        .collect();
        let status = match (origin.is_cancelled, changes.is_empty()) {
            (true, _) => LessonStatus::Cancelled,
            (false, true) => LessonStatus::Scheduled,
            (false, false) => LessonStatus::Modified,
        };
        self.push(origin, subject, placed, details, (status, changes), applied);
    }

    fn add_extra(&mut self, override_id: Id<ScheduleOverride>, lesson: &OneOffLesson) {
        let origin = Origin {
            occurrence: OccurrenceId::Added { override_id },
            lesson_id: None,
            override_id: Some(override_id),
            is_cancelled: false,
        };
        let Some(subject) = self.subject(origin, lesson.subject_id) else {
            return;
        };
        let Some(placed) = self.place(origin, &lesson.slot) else {
            return;
        };
        let details = Details::from(lesson).complete(subject, &LessonPatch::default());
        let outcome = (LessonStatus::Added, Vec::new());
        let applied = BTreeSet::from([override_id]);
        self.push(origin, subject, placed, details, outcome, applied);
    }

    fn push(
        &mut self,
        origin: Origin,
        subject: &Subject,
        placed: Placed,
        details: Details,
        (status, changes): (LessonStatus, Vec<LessonChange>),
        mut applied: BTreeSet<Id<ScheduleOverride>>,
    ) {
        // Another bell schedule does nothing to a lesson with free times.
        if placed.periods.is_some() {
            applied.extend(self.bells_by);
        }
        let calendar = &self.resolver.calendar;
        self.lessons.push(ResolvedLesson {
            id: origin.occurrence,
            timetable_id: self.resolver.timetable.id,
            date: self.date,
            subject: subject.into(),
            start_time: placed.start,
            end_time: placed.end,
            start: calendar.instant(self.date, placed.start),
            end: calendar.instant(self.date, placed.end),
            periods: placed.periods,
            room: details.room,
            building: details.building,
            teacher: details.teacher,
            lesson_type: details.lesson_type,
            notes: details.notes,
            bring_list: details.bring_list,
            status,
            changes,
            applied_overrides: applied.into_iter().collect(),
        });
    }
}
