// SPDX-License-Identifier: MIT OR Apache-2.0
//! Counts missed lessons and compares them with what is allowed. A record means "missed"; no record means nothing.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::calendar::Calendar;
use crate::model::{
    Absence, AbsenceMode, AbsencePeriod, AppSettings, Database, Id, Lesson, LessonType,
    LessonValidity, LocalDate, LocalDateRange, OccurrenceId, Profile, Record, Subject, Term,
    Timetable,
};
use crate::schedule::Resolver;

/// The settings that apply: the user's own, or those of the school type until there are any.
#[derive(Clone, Debug, PartialEq)]
pub struct AbsenceSettings {
    pub is_enabled: bool,
    /// Never `Unknown`.
    pub mode: AbsenceMode,
    /// For lessons without a more precise allowance; `None` = no limit is set.
    pub default_allowance: Option<i64>,
    pub period: AbsencePeriod,
}

impl AbsenceSettings {
    pub fn of(settings: &AppSettings) -> Self {
        let (is_enabled, mode, default_allowance, period) = match settings.profile {
            Profile::University => (
                true,
                AbsenceMode::PerCourse,
                Some(2),
                AbsencePeriod::CurrentTerm,
            ),
            Profile::Elementary | Profile::Secondary => {
                (false, AbsenceMode::Overall, None, AbsencePeriod::SchoolYear)
            }
            _ => (
                false,
                AbsenceMode::PerCourse,
                None,
                AbsencePeriod::CurrentTerm,
            ),
        };
        let defaults = AbsenceSettings {
            is_enabled,
            mode,
            default_allowance,
            period,
        };
        if settings.absence_settings_customized != Some(true) {
            return defaults;
        }
        AbsenceSettings {
            is_enabled: settings
                .absence_tracking_enabled
                .unwrap_or(defaults.is_enabled),
            mode: match &settings.absence_mode {
                Some(AbsenceMode::Unknown(_)) => AbsenceMode::PerCourse,
                Some(mode) => mode.clone(),
                None => defaults.mode,
            },
            // Absent here means that the user wants no limit.
            default_allowance: settings.absence_default_allowance,
            period: settings.absence_period.clone().unwrap_or(defaults.period),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbsenceState {
    NoAllowance,
    /// So many more reach the limit, at least 1.
    Under(i64),
    Reached,
    /// So many too many, at least 1.
    Exceeded(i64),
}

/// The missed lessons of one subject and lesson type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbsenceGroup {
    pub subject_id: Id<Subject>,
    pub lesson_type: Option<LessonType>,
    pub count: usize,
    pub allowance: Option<i64>,
}

impl AbsenceGroup {
    pub fn state(&self) -> AbsenceState {
        let count = i64::try_from(self.count).unwrap_or(i64::MAX);
        match self.allowance {
            None => AbsenceState::NoAllowance,
            Some(allowance) if count < allowance => AbsenceState::Under(allowance - count),
            Some(allowance) if count == allowance => AbsenceState::Reached,
            Some(allowance) => AbsenceState::Exceeded(count.saturating_sub(allowance)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AbsenceSummary {
    /// The dates that count.
    pub period: LocalDateRange,
    /// Every missed lesson once, also of types that are not tracked.
    pub total: usize,
    pub untracked: usize,
    /// By subject and type: the tracked groups with a missed lesson, and those of lessons that can still take place in
    /// the period.
    pub groups: Vec<AbsenceGroup>,
    /// Counted records whose lesson was cancelled afterwards, by ID. The user decides whether to remove them.
    pub cancelled: Vec<Id<Absence>>,
}

/// The missed lessons of a timetable in the period of the settings. An archived timetable counts its own school year.
pub fn absence_summary(
    database: &Database,
    timetable_id: Id<Timetable>,
    calendar: &Calendar,
    today: LocalDate,
) -> AbsenceSummary {
    let settings = &database.settings;
    let period = absence_period(database, timetable_id, calendar, today);
    let mut lessons: HashMap<Id<Lesson>, &Lesson> = HashMap::new();
    for lesson in database.lessons.iter().filter(|item| !item.is_deleted()) {
        lessons.entry(lesson.id).or_insert(lesson);
    }

    // A second record of the same lesson and date can only come from damaged data.
    let mut records: BTreeMap<(LocalDate, Id<Lesson>), &Absence> = BTreeMap::new();
    for record in &database.absences {
        let counts = !record.is_deleted()
            && record.timetable_id == timetable_id
            && period.contains(record.date);
        if counts {
            let first = records
                .entry((record.date, record.lesson_id))
                .or_insert(record);
            if record.id < first.id {
                *first = record;
            }
        }
    }

    let key = |subject_id, lesson_type: &Option<LessonType>| {
        let named = lesson_type.clone().filter(|name| !name.as_str().is_empty());
        (subject_id, named)
    };
    let mut counts = BTreeMap::new();
    for lesson in lessons.values() {
        if lesson.timetable_id == timetable_id
            && can_take_place(database, timetable_id, &lesson.validity, &period)
        {
            counts.insert(key(lesson.subject_id, &lesson.lesson_type), 0);
        }
    }
    for record in records.values() {
        // What the lesson is today; what it was when marked only once it is gone.
        let group = match lessons.get(&record.lesson_id) {
            Some(lesson) => key(lesson.subject_id, &lesson.lesson_type),
            None => key(record.subject_id, &record.lesson_type),
        };
        *counts.entry(group).or_insert(0) += 1;
    }

    let mut untracked = 0;
    let mut groups = Vec::new();
    let default_allowance = AbsenceSettings::of(settings).default_allowance;
    for ((subject_id, lesson_type), count) in counts {
        let name = lesson_type.as_ref().map_or("", LessonType::as_str);
        let of_type = |allowances: &Option<BTreeMap<String, i64>>| {
            allowances.as_ref().and_then(|map| map.get(name)).copied()
        };
        let mut subjects = database
            .subjects
            .iter()
            .filter(|item| item.id == subject_id);
        let deleted_or_live = subjects.clone().next_back();
        let subject = subjects.find(|item| !item.is_deleted()).or(deleted_or_live);
        let of_subject = subject.and_then(|subject| of_type(&subject.absence_allowances));
        let is_untracked = settings
            .absence_untracked_types
            .as_ref()
            .is_some_and(|types| types.iter().any(|untracked| untracked == name));
        // A limit of the subject itself makes an untracked type count again.
        if is_untracked && of_subject.is_none() {
            untracked += count;
            continue;
        }
        let allowance = of_subject
            .or_else(|| of_type(&settings.absence_type_allowances))
            .or(default_allowance);
        groups.push(AbsenceGroup {
            subject_id,
            lesson_type,
            count,
            allowance,
        });
    }

    let mut cancelled = Vec::new();
    if let Some(resolver) = Resolver::new(database, timetable_id, calendar) {
        let dates: BTreeSet<_> = records.keys().map(|(date, _)| *date).collect();
        for date in dates {
            for lesson in resolver.day(date).lessons {
                if let OccurrenceId::Lesson { lesson_id, date } = lesson.id
                    && lesson.is_cancelled()
                    && let Some(record) = records.get(&(date, lesson_id))
                {
                    cancelled.push(record.id);
                }
            }
        }
    }
    cancelled.sort();

    AbsenceSummary {
        period,
        total: records.len(),
        untracked,
        groups,
        cancelled,
    }
}

fn live_terms(database: &Database, timetable_id: Id<Timetable>) -> impl Iterator<Item = &Term> {
    let terms = database.terms.iter();
    terms.filter(move |term| !term.is_deleted() && term.timetable_id == timetable_id)
}

/// The term with `today`, the one that starts first when there are several; else the school year.
pub(crate) fn current_term(
    database: &Database,
    timetable_id: Id<Timetable>,
    today: LocalDate,
) -> LocalDateRange {
    live_terms(database, timetable_id)
        .filter(|term| term.range.contains(today))
        .min_by_key(|term| (term.range.start, term.id))
        .map_or_else(
            || LocalDateRange::school_year(today),
            |term| term.range.clone(),
        )
}

fn absence_period(
    database: &Database,
    timetable_id: Id<Timetable>,
    calendar: &Calendar,
    today: LocalDate,
) -> LocalDateRange {
    let mut timetables = database.timetables.iter();
    let timetable = timetables.find(|item| item.id == timetable_id && !item.is_deleted());
    if let Some(archived) = timetable.filter(|item| item.archived_at.is_some()) {
        let created = || {
            let created_at = archived.meta.created_at.millis() as i64;
            LocalDateRange::school_year(calendar.local(created_at).0)
        };
        return archived.school_year.clone().unwrap_or_else(created);
    }
    match AbsenceSettings::of(&database.settings).period {
        AbsencePeriod::SchoolYear | AbsencePeriod::Unknown(_) => LocalDateRange::school_year(today),
        AbsencePeriod::Range(range) => range,
        AbsencePeriod::CurrentTerm => current_term(database, timetable_id, today),
        AbsencePeriod::Term(id) => live_terms(database, timetable_id)
            .find(|term| term.id == id)
            .map_or_else(
                || current_term(database, timetable_id, today),
                |term| term.range.clone(),
            ),
    }
}

fn can_take_place(
    database: &Database,
    timetable_id: Id<Timetable>,
    validity: &LessonValidity,
    period: &LocalDateRange,
) -> bool {
    match validity {
        LessonValidity::Always => true,
        LessonValidity::Unknown(_) => false,
        LessonValidity::Range { range } => range.overlaps(period),
        LessonValidity::Terms { term_ids } => live_terms(database, timetable_id)
            .any(|term| term_ids.contains(&term.id) && term.range.overlaps(period)),
    }
}
