// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which lessons take place on a date, and what is on now and next.
//!
//! Everything starts with a [`Resolver`] for one timetable. The same data, calendar and date always give the same
//! result, whatever the order of the records in the database.

mod conflicts;
mod details;
mod placement;
mod resolver;
mod rotation;

use std::collections::BTreeMap;
use std::ops::Range;

pub use conflicts::TemplateConflict;
pub(crate) use details::is_space;
pub use resolver::Resolver;
pub(crate) use rotation::cycle_week;

use crate::model::{
    BellSchedule, CalendarBreak, Color, DayKey, Id, Lesson, LessonType, LocalDate, LocalTime,
    OccurrenceId, Period, ScheduleOverride, Subject, SubjectSymbol, Term, Timetable,
    closed_vocabulary,
};

closed_vocabulary! {
    LessonStatus {
        Scheduled = "scheduled",
        /// Differs from the regular timetable; see [`ResolvedLesson::changes`].
        Modified = "modified",
        /// Exists on this date only.
        Added = "added",
        /// Kept, so that a view can show it struck through.
        Cancelled = "cancelled",
    }
    /// What a change of the day did to a lesson, compared with the same date without changes. Running another day's
    /// timetable is none of these.
    LessonChange {
        Time = "timeChanged", Subject = "subjectChanged", Room = "roomChanged", Building = "buildingChanged",
        Teacher = "teacherChanged", LessonType = "lessonTypeChanged", Notes = "notesChanged",
        BringList = "bringListChanged",
    }
    /// Problems a user can mend. They warn and never block. Listed in the order of [`DaySchedule::conflicts`].
    ConflictKind {
        Overlap = "overlap",
        /// The lesson is left out.
        PeriodNotInSchedule = "periodNotInSchedule",
        /// The lesson is shortened to the periods that exist.
        SpanExceedsSchedule = "spanExceedsSchedule",
        /// The lesson is left out, or keeps its own subject when the substitute is missing.
        MissingSubject = "missingSubject",
        /// The end is not after the start; the lesson is left out.
        InvalidTimeRange = "invalidTimeRange",
    }
    /// Everything unusual met while resolving a date, also what needs no action.
    WarningKind {
        /// There is no such period on this day, or no bell schedule at all.
        PeriodNotInSchedule = "periodNotInSchedule",
        /// The period is not in this bell schedule; the one with the same number stands in for it.
        PeriodMappedByOrdinal = "periodMappedByOrdinal",
        SpanExceedsSchedule = "spanExceedsSchedule",
        /// The day's own bell schedule is used where it exists.
        MissingBellSchedule = "missingBellSchedule",
        MissingSubject = "missingSubject",
        InvalidTimeRange = "invalidTimeRange",
        /// Lost to a later change of the same kind.
        SupersededOverride = "supersededOverride",
        /// Cancels or changes a lesson that is not on this date.
        OverrideTargetNotScheduled = "overrideTargetNotScheduled",
        /// Follows a weekday in a timetable of cycle days, or the reverse: the day is empty.
        FollowDayKindMismatch = "followDayKindMismatch",
        /// A change of a newer app version, ignored.
        UnknownOverride = "unknownOverride",
    }
}

/// What a lesson shows of its subject.
#[derive(Clone, Debug, PartialEq)]
pub struct SubjectSummary {
    pub id: Id<Subject>,
    pub name: String,
    pub short_name: Option<String>,
    pub color: Color,
    pub symbol: Option<SubjectSymbol>,
}

impl From<&Subject> for SubjectSummary {
    fn from(subject: &Subject) -> Self {
        SubjectSummary {
            id: subject.id,
            name: subject.name.clone(),
            short_name: subject.short_name.clone(),
            color: subject.color,
            symbol: subject.symbol.clone(),
        }
    }
}

/// The periods a lesson fills in the bell schedule of its date.
#[derive(Clone, Debug, PartialEq)]
pub struct LessonPeriods {
    /// The first one.
    pub id: Id<Period>,
    pub label: Option<String>,
    /// Counts lesson periods from 1; `None` when the lesson starts in a break period.
    pub number: Option<usize>,
    pub span: usize,
}

/// A lesson on a date, with all changes applied.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedLesson {
    pub id: OccurrenceId,
    pub timetable_id: Id<Timetable>,
    pub date: LocalDate,
    pub subject: SubjectSummary,
    pub start_time: LocalTime,
    /// Later than `start_time`.
    pub end_time: LocalTime,
    /// The instants of both times, in milliseconds.
    pub start: i64,
    pub end: i64,
    /// `None` for a lesson with free times.
    pub periods: Option<LessonPeriods>,
    /// Texts here and below are never blank: the change of the day, else the lesson, else the subject.
    pub room: Option<String>,
    pub building: Option<String>,
    pub teacher: Option<String>,
    pub lesson_type: Option<LessonType>,
    pub notes: Option<String>,
    pub bring_list: Vec<String>,
    pub status: LessonStatus,
    /// In the order of [`LessonChange::ALL`]. A cancelled lesson can have changes too.
    pub changes: Vec<LessonChange>,
    /// The overrides that touch this lesson, by ID.
    pub applied_overrides: Vec<Id<ScheduleOverride>>,
}

impl ResolvedLesson {
    pub fn is_cancelled(&self) -> bool {
        self.status == LessonStatus::Cancelled
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Conflict {
    pub kind: ConflictKind,
    /// Ascending. A lesson that is left out is named here only.
    pub lessons: Vec<OccurrenceId>,
}

/// A [`WarningKind`] and what it is about, as far as it applies.
#[derive(Clone, Debug, PartialEq)]
pub struct Warning {
    pub kind: WarningKind,
    pub occurrence: Option<OccurrenceId>,
    pub lesson_id: Option<Id<Lesson>>,
    pub override_id: Option<Id<ScheduleOverride>>,
    /// The change that won over `override_id`.
    pub superseded_by: Option<Id<ScheduleOverride>>,
    pub period_id: Option<Id<Period>>,
    pub bell_schedule_id: Option<Id<BellSchedule>>,
    pub subject_id: Option<Id<Subject>>,
}

impl Warning {
    fn new(kind: WarningKind) -> Self {
        Warning {
            kind,
            occurrence: None,
            lesson_id: None,
            override_id: None,
            superseded_by: None,
            period_id: None,
            bell_schedule_id: None,
            subject_id: None,
        }
    }
}

/// One date of a timetable.
#[derive(Clone, Debug, PartialEq)]
pub struct DaySchedule {
    pub date: LocalDate,
    pub timetable_id: Id<Timetable>,
    /// The day of the timetable that runs; `None` on days without school.
    pub day_key: Option<DayKey>,
    /// From 1, in a timetable with a week cycle.
    pub cycle_week: Option<i64>,
    /// The user's name for the cycle week or day.
    pub cycle_label: Option<String>,
    /// Whether regular lessons can take place.
    pub is_school_day: bool,
    pub active_break: Option<Id<CalendarBreak>>,
    /// The change that cancels the whole day.
    pub cancelled_by: Option<Id<ScheduleOverride>>,
    pub bell_schedule_id: Option<Id<BellSchedule>>,
    pub term_id: Option<Id<Term>>,
    /// Day and week by the rotation alone, without breaks and changes.
    pub natural_day_key: Option<DayKey>,
    pub natural_cycle_week: Option<i64>,
    /// The change that runs another day's timetable.
    pub follows_day_by: Option<Id<ScheduleOverride>>,
    /// The change that sets the bell schedule.
    pub bell_schedule_by: Option<Id<ScheduleOverride>>,
    /// By start time, end time and ID; cancelled ones included.
    pub lessons: Vec<ResolvedLesson>,
    pub conflicts: Vec<Conflict>,
    pub warnings: Vec<Warning>,
}

/// Where an instant lies in the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NowState {
    BeforeFirstLesson,
    InLesson,
    /// A break or a free period; the two are not told apart.
    BetweenLessons,
    AfterLastLesson,
    /// No lessons on this date, for no known reason or because the day is cancelled.
    NoLessonsToday,
    InBreak(Id<CalendarBreak>),
}

/// What is on at an instant. Cancelled lessons do not count.
#[derive(Clone, Debug, PartialEq)]
pub struct NowNext {
    pub state: NowState,
    /// Present exactly in the state [`NowState::InLesson`].
    pub current: Option<ResolvedLesson>,
    /// Milliseconds until `current` ends, at least 1.
    pub remaining: Option<i64>,
    /// The first lesson that starts later, up to 31 days ahead.
    pub next: Option<ResolvedLesson>,
    /// Milliseconds until `next` starts, at least 1.
    pub until_next: Option<i64>,
}

/// The time filled by lessons that are not cancelled, ascending, as half-open ranges of instants. Lessons that overlap or
/// follow without a gap form one range.
pub fn lesson_blocks<'l>(lessons: impl IntoIterator<Item = &'l ResolvedLesson>) -> Vec<Range<i64>> {
    // A map sorts by start; of lessons with the same start the longest counts.
    let mut ends = BTreeMap::new();
    for lesson in lessons {
        if !lesson.is_cancelled() && lesson.end > lesson.start {
            let end = ends.entry(lesson.start).or_insert(lesson.end);
            *end = lesson.end.max(*end);
        }
    }
    let mut blocks: Vec<Range<i64>> = Vec::new();
    for (start, end) in ends {
        match blocks.last_mut() {
            Some(last) if start <= last.end => last.end = last.end.max(end),
            _ => blocks.push(start..end),
        }
    }
    blocks
}
