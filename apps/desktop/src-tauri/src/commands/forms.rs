// SPDX-License-Identifier: AGPL-3.0-only
//! The forms as the interface sends and gets them, and their way into the forms of the core. Dates, times, colours and
//! kinds are written as in the answers (`types.rs`); IDs too.
//!
//! The web view is not trusted (SECURITY §1), so every text and list has a limit here. What is stored already may be
//! longer or of a newer kind, for example from an imported file: it may stay as it is, but nothing like it can come in.
//! What the core has and these forms leave out (attachments, reminders, the place in the notes) an edit does not touch.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use tabula_core::mutations::absences::AbsenceSettingsForm;
use tabula_core::mutations::bells::{BellForm, BellTemplate, BellsForm};
use tabula_core::mutations::exams::{ExamForm, GradeForm};
use tabula_core::mutations::lessons::LessonForm;
use tabula_core::mutations::study::{StudyOptions, StudySession};
use tabula_core::mutations::subjects::SubjectForm;
use tabula_core::mutations::tasks::{DueChoice, MAX_PARTS, SubtaskForm, TaskForm};
use tabula_core::mutations::terms::{BreakForm, TermForm, TermsForm};
use tabula_core::mutations::timetables::{NewTimes, NewTimetable, TimetableForm};
use tabula_core::mutations::{EditError, Problem};
use tabula_core::{
    AbsenceMode, AbsencePeriod, BreakKind, DayCycle, DayKey, Density, ExamKind, Id, Json,
    LessonField, LessonLink, LessonPatch, LessonSlot, LessonType, LessonValidity, LocalDate,
    LocalDateRange, LocalTime, OneOffLesson, OverrideChange, PalettePack, Period, PeriodKind,
    RepeatFrequency, RepeatRule, Rotation, SubjectSymbol, TaskKind, TaskPriority, TextValue,
    TimetableView, Uuid, WeekCycle, WeekCycleAnchor, WeekParityPolicy, Weekday,
};
use ts_rs::TS;

use super::{CommandError, ErrorCode};

/// Characters in a name, a title, a room.
const LINE: usize = 500;
/// Characters in notes.
const NOTES: usize = 20_000;
/// Characters in an emoji, which the interface cuts to one that the student sees.
const EMOJI: usize = 32;
/// Topics, things to bring, terms, breaks, labels.
const LIST: usize = 200;
/// Bell schedules of a timetable, and periods of a schedule: as many as the mobile apps accept in a shared timetable.
/// Every pair of overlapping periods is a warning, so their number must stay small.
const BELLS: usize = 20;
const PERIODS: usize = 40;
/// Overlapping pairs in a schedule. Enough for 14 periods, the most lessons a day in the mobile editor, all at once.
const OVERLAPS: usize = 100;

macro_rules! form {
    ($($(#[$meta:meta])* struct $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        pub struct $name { $($(#[$field_meta])* pub $field: $type),* }

        impl Rebase for $name {
            fn rebase(&mut self, opened: &mut Self, current: &Self) {
                $(if self.$field == opened.$field {
                    self.$field.clone_from(&current.$field);
                    opened.$field.clone_from(&current.$field);
                })*
            }
        }
    )*};
}

/// Gives every field that the student left alone the present value, in the form and in the opened one. Fields that are
/// equal in both are not written, so this changes nothing but what the limits see.
pub trait Rebase {
    fn rebase(&mut self, opened: &mut Self, current: &Self);
}

macro_rules! union {
    ($($(#[$meta:meta])* enum $name:ident { $($body:tt)* })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
        #[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
        pub enum $name { $($body)* }
    )*};
}

form! {
    /// A task to create, or an existing one as `task_form` gave it and as the student left it.
    struct TaskInput {
        title: String,
        /// `homework`, `assignment`, `todo` or `study`.
        kind: String,
        subject_id: Option<String>,
        timetable_id: Option<String>,
        due: DueInput,
        /// `low`, `normal`, `high` or `urgent`.
        priority: String,
        notes: Option<String>,
        /// In the order shown.
        subtasks: Vec<SubtaskInput>,
        repeat: Option<RepeatInput>,
    }

    struct SubtaskInput {
        /// Absent for a new one.
        id: Option<String>,
        /// One without text is left out.
        title: String,
        is_done: bool,
    }

    struct RepeatInput {
        /// `daily`, `weekly` or `monthly`.
        frequency: String,
        interval: i64,
        /// ISO, 1 = Monday; for weekly repetition only. None = the weekday of the due date.
        weekdays: Vec<i64>,
        until: Option<String>,
    }

    struct ExamInput {
        timetable_id: Option<String>,
        subject_id: Option<String>,
        title: String,
        /// `written`, `oral`, `test`, `quiz`, `practical`, `midterm` or `final`.
        kind: String,
        date: String,
        start: Option<String>,
        /// Ignored without a start.
        end: Option<String>,
        room: Option<String>,
        building: Option<String>,
        topics: Vec<String>,
        notes: Option<String>,
    }

    struct SubjectInput {
        name: String,
        short_name: Option<String>,
        color: String,
        color_name: Option<ColorNameInput>,
        symbol: Option<SymbolInput>,
        default_room: Option<String>,
        default_building: Option<String>,
        default_teacher: Option<String>,
        notes: Option<String>,
        /// As typed; empty = none.
        credits: String,
        credits_earned: bool,
    }

    struct LessonInput {
        subject_id: Option<String>,
        day: DayInput,
        /// From 1. None or all of them = every week.
        cycle_weeks: Vec<i64>,
        slot: Option<SlotInput>,
        validity: ValidityInput,
        room: Option<String>,
        building: Option<String>,
        teacher: Option<String>,
        /// `lecture`, `seminar`, `lab` or `tutorial`.
        lesson_type: Option<String>,
        notes: Option<String>,
        bring_list: Vec<String>,
    }

    /// What is different on one date; what is absent stays as usual.
    struct LessonPatchInput {
        subject_id: Option<String>,
        slot: Option<SlotInput>,
        room: Option<String>,
        building: Option<String>,
        teacher: Option<String>,
        lesson_type: Option<String>,
        notes: Option<String>,
        /// An empty list: nothing to bring.
        bring_list: Option<Vec<String>>,
    }

    struct OneOffLessonInput {
        subject_id: String,
        slot: SlotInput,
        room: Option<String>,
        building: Option<String>,
        teacher: Option<String>,
        lesson_type: Option<String>,
        notes: Option<String>,
        bring_list: Vec<String>,
    }

    /// First and last date, both included.
    struct RangeInput { start: String, end: String }

    /// All terms and breaks of a timetable: what is missing in the saved form is deleted.
    struct TermsInput { terms: Vec<TermInput>, breaks: Vec<BreakInput> }

    struct TermInput {
        /// Absent for a new one.
        id: Option<String>,
        name: String,
        range: RangeInput,
    }

    struct BreakInput {
        /// Absent for a new one.
        id: Option<String>,
        name: String,
        range: RangeInput,
        /// `holiday`, `vacation`, `examPeriod` or `noSchool`.
        kind: String,
    }

    struct TimetableInput {
        name: String,
        emoji: Option<String>,
        /// ISO, 1 = Monday.
        enabled_days: Vec<i64>,
        rotation: RotationInput,
        rotation_week_start: i64,
        /// The usual length of a lesson with free times; absent = bell schedules.
        free_minutes: Option<i64>,
        /// `room`, `building`, `teacher`, `lessonType`, `notes`, `bringList`.
        field_visibility: Vec<String>,
        /// `grid`, `timeBlocks`, `day`, `tiles` or `agenda`.
        default_view: String,
        /// `compact` or `comfortable`.
        density: String,
        /// `classic`, `ocean`, `sunset` or `pastel`.
        palette_pack_id: Option<String>,
        school_year: Option<RangeInput>,
        school: Option<String>,
    }

    struct NewTimetableInput {
        name: String,
        emoji: Option<String>,
        times: NewTimesInput,
        /// The name of its bell schedule in the language of the interface, for example "Regular".
        bell_name: String,
        /// Shows its lessons like this timetable.
        like: Option<String>,
        school_year: Option<RangeInput>,
        school: Option<String>,
    }

    struct GradeInput {
        /// Its timetable becomes the one of the grade.
        subject_id: Option<String>,
        /// May be empty.
        title: String,
        /// As typed, with a comma or a point: 0 to 1000, at most two decimals.
        value: String,
        /// 0.01 to 100, at most two decimals; usually "1".
        weight: String,
        date: String,
        /// The exam that the grade is for. Counts for a new grade only.
        exam_id: Option<String>,
    }

    struct StudyOptionsInput {
        /// 1 to 20.
        sessions: u32,
        /// 25, 45, 60 or 90 in the apps.
        minutes: u16,
        in_free_periods: bool,
        /// From 15:00, and at least an hour after the last lesson.
        after_school: bool,
        /// Days without lessons, from 10:00.
        on_days_off: bool,
        latest_end: String,
    }

    struct StudySessionInput {
        date: String,
        start: String,
        end: String,
        /// Absent: the whole exam.
        topic: Option<String>,
    }

    struct AbsenceSettingsInput {
        /// Off keeps the records.
        is_enabled: bool,
        /// `perCourse` or `overall`.
        mode: String,
        /// Absent: no limit.
        default_allowance: Option<i64>,
        period: AbsencePeriodInput,
        /// Limits by lesson type; the empty key is "no type".
        type_allowances: BTreeMap<String, i64>,
        /// Lesson types that do not count; the empty one is "no type".
        untracked_types: Vec<String>,
    }

    /// All bell schedules of a timetable: what is missing in the saved form is deleted. In a field error, `usual.periods`
    /// and `others.0.periods` name the periods of a schedule.
    struct BellsInput {
        /// Of every day that no other one has.
        usual: BellInput,
        others: Vec<BellInput>,
    }

    struct BellInput {
        /// Absent for a new one.
        id: Option<String>,
        name: String,
        periods: Vec<PeriodInput>,
        /// ISO, 1 = Monday: the days that use this schedule. None for the usual one, and for one that only day changes use.
        weekdays: Vec<i64>,
    }

    struct PeriodInput {
        /// Absent for a new one. The same period in two schedules has one ID, so that lessons find it in both.
        id: Option<String>,
        label: Option<String>,
        start: String,
        end: String,
        /// `lesson`, `break` or `lunch`.
        kind: String,
    }
}

union! {
    enum DueInput {
        None,
        Date { date: String },
        DateTime { date: String, time: String },
        /// At a lesson: due on its date and linked to it.
        Lesson { lesson_id: String, date: String },
        /// Found when the task is saved; from then on it is a date.
        NextLesson,
        /// Of a newer app version. It stays unless another choice is made.
        Unknown,
    }

    enum ColorNameInput {
        /// A colour of a palette.
        Key { value: String },
        Literal { value: String },
    }

    enum SymbolInput {
        Emoji { value: String },
        /// A name from Apple's symbol set.
        SystemImage { value: String },
    }

    enum DayInput {
        /// ISO, 1 = Monday.
        Weekday { weekday: i64 },
        /// From 1.
        CycleDay { index: i64 },
    }

    enum SlotInput {
        /// `span` lesson periods from this one on.
        Period { period_id: String, span: i64 },
        Time { start: String, end: String },
    }

    enum ValidityInput {
        Always,
        Terms { term_ids: Vec<String> },
        Range { start: String, end: String },
        /// Of a newer app version. It stays unless another choice is made.
        Unknown,
    }

    /// The dates over which absences are counted.
    enum AbsencePeriodInput {
        CurrentTerm,
        SchoolYear,
        Range { start: String, end: String },
        Term { term_id: String },
        /// Of a newer app version. It stays unless another choice is made.
        Unknown,
    }

    /// A change to one date.
    enum DayChangeInput {
        CancelLesson { lesson_id: String },
        /// Also a substitution, or another time on the same date.
        ModifyLesson { lesson_id: String, patch: LessonPatchInput },
        AddLesson { lesson: OneOffLessonInput },
        CancelDay { note: Option<String> },
        UseBellSchedule { bell_schedule_id: String },
        FollowDay { day: DayInput, cycle_week: Option<i64> },
    }

    enum RotationInput {
        None,
        /// 2 to 6 weeks.
        WeekCycle { length: i64, anchor: AnchorInput, labels: Option<Vec<String>> },
        /// 2 to 10 days.
        DayCycle {
            length: i64,
            anchor_date: String,
            anchor_index: i64,
            school_days: Vec<i64>,
            skips_breaks: bool,
            labels: Option<Vec<String>>,
        },
    }

    enum AnchorInput {
        /// `policy` is `strict` or `continuous`.
        IsoWeekParity { policy: String, offset: i64 },
        ReferenceWeek { date: String, cycle_week: i64 },
    }

    enum NewTimesInput {
        Free { minutes: i64 },
        Bells { first_start: String, lesson_minutes: u16, break_minutes: Vec<u16>, lessons: u16 },
        CopyOf { timetable_id: String },
    }
}

macro_rules! problems {
    ($($core:ident)*; $($(#[$meta:meta])* $own:ident)*) => {
        /// What is missing or wrong at a field.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub enum FieldProblem { $($core,)* $($(#[$meta])* $own),* }

        impl From<Problem> for FieldProblem {
            fn from(problem: Problem) -> Self {
                match problem { $(Problem::$core => FieldProblem::$core),* }
            }
        }
    };
}
problems! {
    TitleMissing NameMissing NextLessonNeedsSubject NextLessonNotFound RepeatNeedsDue UntilBeforeDue TooManyParts
    EndNotAfterStart SubjectMissing GradeInvalid CreditsInvalid WeightInvalid PeriodMissing TermsMissing RangeEmpty NothingChanged
    DaysMissing SchoolDaysMissing RotationHasLessons CycleTooShort CycleTooLong LessonPeriodMissing ContinuesItself
    NotScheduled LessonCancelled NotStarted;
    /// The text has too many characters.
    TooLong
    /// Not a date, a time, a colour, an ID or a kind; or a value that is not allowed.
    Invalid
    /// It names something that is not there.
    NotFound
}

/// The form of any command that saves one.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "type", content = "form", rename_all = "camelCase")]
pub enum AnyForm {
    Task(TaskInput),
    Exam(ExamInput),
    Subject(SubjectInput),
    Lesson(LessonInput),
    Terms(TermsInput),
    Timetable(TimetableInput),
    Grade(GradeInput),
    AbsenceSettings(AbsenceSettingsInput),
    Bells(BellsInput),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FieldError {
    /// The key in the form.
    pub field: String,
    /// The position in it, when the field is a list of terms or breaks.
    pub index: Option<u32>,
    pub problem: FieldProblem,
}

/// A kind by its name. An unknown one is only accepted when it is stored already.
macro_rules! open {
    ($check:expr, $field:expr, $type:ident, $name:expr, $is_stored:expr) => {{
        let value = $type::from(&**$name);
        $check.need($field, $is_stored || !matches!(value, $type::Unknown(_)));
        value
    }};
}
/// Collects what is wrong with a form, so that the student sees all of it at once.
#[derive(Default)]
pub struct Check {
    pub errors: Vec<FieldError>,
    index: Option<u32>,
}

impl Check {
    fn fail<T>(&mut self, field: &str, problem: FieldProblem) -> Option<T> {
        self.errors.push(FieldError {
            field: field.to_owned(),
            index: self.index,
            problem,
        });
        None
    }

    fn need(&mut self, field: &str, is_right: bool) {
        if !is_right {
            self.fail::<()>(field, FieldProblem::Invalid);
        }
    }

    pub fn parse<T: FromStr>(&mut self, field: &str, text: &str) -> Option<T> {
        match text.parse() {
            Ok(value) => Some(value),
            Err(_) => self.fail(field, FieldProblem::Invalid),
        }
    }

    fn parse_option<T: FromStr>(
        &mut self,
        field: &str,
        text: &Option<String>,
    ) -> Option<Option<T>> {
        match text {
            Some(text) => self.parse(field, text).map(Some),
            None => Some(None),
        }
    }

    /// The ID, or a new one for something new.
    fn id_or_new<T>(&mut self, field: &str, id: &Option<String>) -> Option<Id<T>> {
        match id {
            Some(id) => self.parse(field, id),
            None => match new_id() {
                Ok(id) => Some(Id::new(id)),
                Err(_) => self.fail(field, FieldProblem::Invalid),
            },
        }
    }

    /// `stored` may be longer than `limit`.
    fn text(&mut self, field: &str, text: &str, stored: Option<&str>, limit: usize) -> String {
        if stored != Some(text) && text.chars().nth(limit).is_some() {
            self.fail::<()>(field, FieldProblem::TooLong);
        }
        text.to_owned()
    }

    fn line(
        &mut self,
        field: &str,
        text: &Option<String>,
        stored: Option<&Option<String>>,
    ) -> Option<String> {
        self.option(field, text, stored, LINE)
    }

    fn option(
        &mut self,
        field: &str,
        text: &Option<String>,
        stored: Option<&Option<String>>,
        limit: usize,
    ) -> Option<String> {
        let stored = stored.and_then(Option::as_deref);
        let text = text.as_deref()?;
        Some(self.text(field, text, stored, limit))
    }

    fn count(&mut self, field: &str, count: usize, stored: usize, limit: usize) {
        if count > stored.max(limit) {
            self.fail::<()>(field, FieldProblem::TooManyParts);
        }
    }

    fn lines(&mut self, field: &str, lines: &[String], stored: &[String]) -> Vec<String> {
        self.count(field, lines.len(), stored.len(), LIST);
        let is_long = |line: &&String| line.chars().nth(LINE).is_some() && !stored.contains(line);
        if lines.iter().any(|line| is_long(&line)) {
            self.fail::<()>(field, FieldProblem::TooLong);
        }
        lines.to_vec()
    }

    fn weekday(&mut self, field: &str, day: i64) -> Option<Weekday> {
        match Weekday::from_iso(day) {
            Some(day) => Some(day),
            None => self.fail(field, FieldProblem::Invalid),
        }
    }

    fn weekdays(&mut self, field: &str, days: &[i64]) -> Option<BTreeSet<Weekday>> {
        let days = days.iter().map(|day| Weekday::from_iso(*day)).collect();
        match days {
            Some(days) => Some(days),
            None => self.fail(field, FieldProblem::Invalid),
        }
    }

    fn range(&mut self, field: &str, start: &str, end: &str) -> Option<LocalDateRange> {
        let (start, end) = (self.parse(field, start), self.parse(field, end));
        Some(LocalDateRange {
            start: start?,
            end: end?,
        })
    }

    fn range_option(
        &mut self,
        field: &str,
        range: &Option<RangeInput>,
    ) -> Option<Option<LocalDateRange>> {
        match range {
            Some(range) => self.range(field, &range.start, &range.end).map(Some),
            None => Some(None),
        }
    }

    fn day(&mut self, field: &str, day: &DayInput) -> Option<DayKey> {
        match day {
            DayInput::Weekday { weekday } => {
                let weekday = self.weekday(field, *weekday)?;
                Some(DayKey::Weekday { weekday })
            }
            DayInput::CycleDay { index } => Some(DayKey::CycleDay { index: *index }),
        }
    }

    fn slot(&mut self, field: &str, slot: &SlotInput) -> Option<LessonSlot> {
        match slot {
            SlotInput::Period { period_id, span } => {
                let period_id = self.parse(field, period_id)?;
                Some(LessonSlot::Period {
                    period_id,
                    span: *span,
                })
            }
            SlotInput::Time { start, end } => {
                let (start, end) = (self.parse(field, start), self.parse(field, end));
                Some(LessonSlot::Time {
                    start: start?,
                    end: end?,
                })
            }
        }
    }

    fn slot_option(&mut self, field: &str, slot: &Option<SlotInput>) -> Option<Option<LessonSlot>> {
        match slot {
            Some(slot) => self.slot(field, slot).map(Some),
            None => Some(None),
        }
    }

    fn lesson_type(
        &mut self,
        field: &str,
        name: &Option<String>,
        stored: Option<&Option<String>>,
    ) -> Option<LessonType> {
        let name = name.as_ref()?;
        let is_stored = stored.and_then(Option::as_ref) == Some(name);
        Some(open!(self, field, LessonType, name, is_stored))
    }
}

pub fn new_id() -> Result<Uuid, CommandError> {
    let mut random = [0; 16];
    getrandom::fill(&mut random).map_err(|_| {
        CommandError::new(
            ErrorCode::StorageUnavailable,
            "The system gives no random numbers.",
        )
    })?;
    Ok(Uuid::from_random(random))
}

/// A form of the interface with the one of the core behind it.
pub trait Input: Clone + Rebase {
    type Form;
    const ANY: fn(Self) -> AnyForm;
    /// The field that shows an end before its start, and an empty range of dates.
    const END: &'static str;
    const RANGE: &'static str;

    fn of(form: &Self::Form) -> Self;

    /// The form for the core; `None` when a value cannot be read. It is good only when `check` has no errors after it.
    /// `stored` is the record as it is now.
    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<Self::Form>;
}

fn text<T: ToString>(value: &Option<T>) -> Option<String> {
    value.as_ref().map(T::to_string)
}

fn iso(days: &BTreeSet<Weekday>) -> Vec<i64> {
    days.iter().map(|day| day.iso()).collect()
}

impl From<&LocalDateRange> for RangeInput {
    fn from(range: &LocalDateRange) -> Self {
        RangeInput {
            start: range.start.to_string(),
            end: range.end.to_string(),
        }
    }
}

impl From<&DayKey> for DayInput {
    fn from(day: &DayKey) -> Self {
        match day {
            DayKey::Weekday { weekday } => DayInput::Weekday {
                weekday: weekday.iso(),
            },
            DayKey::CycleDay { index } => DayInput::CycleDay { index: *index },
        }
    }
}

impl From<&LessonSlot> for SlotInput {
    fn from(slot: &LessonSlot) -> Self {
        match slot {
            LessonSlot::Period { period_id, span } => SlotInput::Period {
                period_id: period_id.to_string(),
                span: *span,
            },
            LessonSlot::Time { start, end } => SlotInput::Time {
                start: start.to_string(),
                end: end.to_string(),
            },
        }
    }
}

impl Input for TaskInput {
    type Form = TaskForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::Task;
    const END: &'static str = "due";
    const RANGE: &'static str = "due";

    fn of(form: &TaskForm) -> Self {
        TaskInput {
            title: form.title.clone(),
            kind: form.kind.as_str().to_owned(),
            subject_id: text(&form.subject_id),
            timetable_id: text(&form.timetable_id),
            due: match &form.due {
                DueChoice::None => DueInput::None,
                DueChoice::Date(date) => DueInput::Date {
                    date: date.to_string(),
                },
                DueChoice::DateTime(date, time) => DueInput::DateTime {
                    date: date.to_string(),
                    time: time.to_string(),
                },
                DueChoice::Lesson(link) => DueInput::Lesson {
                    lesson_id: link.lesson_id.to_string(),
                    date: link.date.to_string(),
                },
                DueChoice::NextLesson => DueInput::NextLesson,
                DueChoice::Unknown => DueInput::Unknown,
            },
            priority: form.priority.as_str().to_owned(),
            notes: form.notes.clone(),
            subtasks: form
                .subtasks
                .iter()
                .map(|item| SubtaskInput {
                    id: Some(item.id.to_string()),
                    title: item.title.clone(),
                    is_done: item.is_done,
                })
                .collect(),
            repeat: form.repeat.as_ref().map(|rule| RepeatInput {
                frequency: rule.frequency.as_str().to_owned(),
                interval: rule.interval,
                weekdays: iso(&rule.weekdays),
                until: text(&rule.until),
            }),
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<TaskForm> {
        let title = check.text("title", &self.title, stored.map(|old| &*old.title), LINE);
        let is_stored = stored.is_some_and(|old| old.kind == self.kind);
        let kind = open!(check, "kind", TaskKind, &self.kind, is_stored);
        let subject_id = check.parse_option("subjectId", &self.subject_id);
        let timetable_id = check.parse_option("timetableId", &self.timetable_id);
        let due = match &self.due {
            DueInput::None => Some(DueChoice::None),
            DueInput::Date { date } => check.parse("due", date).map(DueChoice::Date),
            DueInput::DateTime { date, time } => {
                let (date, time) = (check.parse("due", date), check.parse("due", time));
                date.zip(time)
                    .map(|(date, time)| DueChoice::DateTime(date, time))
            }
            DueInput::Lesson { lesson_id, date } => {
                let (id, date) = (check.parse("due", lesson_id), check.parse("due", date));
                let link = id
                    .zip(date)
                    .map(|(lesson_id, date)| LessonLink { lesson_id, date });
                link.map(DueChoice::Lesson)
            }
            DueInput::NextLesson => Some(DueChoice::NextLesson),
            DueInput::Unknown => Some(DueChoice::Unknown),
        };
        let priority = match TaskPriority::from_name(&self.priority) {
            Some(priority) => Some(priority),
            None => check.fail("priority", FieldProblem::Invalid),
        };
        let notes = check.option("notes", &self.notes, stored.map(|old| &old.notes), NOTES);
        let old = stored.map_or(&[][..], |old| &old.subtasks);
        check.count("subtasks", self.subtasks.len(), old.len(), MAX_PARTS);
        let is_old = |item: &SubtaskInput| old.iter().any(|old| old.title == item.title);
        let mut titles = self.subtasks.iter();
        if titles.any(|item| item.title.chars().nth(LINE).is_some() && !is_old(item)) {
            check.fail::<()>("subtasks", FieldProblem::TooLong);
        }
        let subtasks: Option<Vec<_>> = self
            .subtasks
            .iter()
            .map(|item| {
                Some(SubtaskForm {
                    id: check.id_or_new("subtasks", &item.id)?,
                    title: item.title.clone(),
                    is_done: item.is_done,
                })
            })
            .collect();
        let repeat = match &self.repeat {
            None => Some(None),
            Some(rule) => {
                let old = stored.and_then(|old| old.repeat.as_ref());
                let is_stored = old.is_some_and(|old| old.frequency == rule.frequency);
                let frequency = open!(check, "repeat", RepeatFrequency, &rule.frequency, is_stored);
                let weekdays = check.weekdays("repeat", &rule.weekdays);
                let until = check.parse_option("repeat", &rule.until);
                weekdays.zip(until).map(|(weekdays, until)| {
                    Some(RepeatRule {
                        frequency,
                        interval: rule.interval,
                        weekdays,
                        until,
                    })
                })
            }
        };
        Some(TaskForm {
            title,
            kind,
            subject_id: subject_id?,
            timetable_id: timetable_id?,
            due: due?,
            priority: priority?,
            notes,
            subtasks: subtasks?,
            repeat: repeat?,
            // Not in this form: the same in the opened and the saved one, so the core leaves them alone.
            reminder: None,
            attachments: Vec::new(),
            source_note: None,
        })
    }
}

impl Input for ExamInput {
    type Form = ExamForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::Exam;
    const END: &'static str = "end";
    const RANGE: &'static str = "date";

    fn of(form: &ExamForm) -> Self {
        ExamInput {
            timetable_id: text(&form.timetable_id),
            subject_id: text(&form.subject_id),
            title: form.title.clone(),
            kind: form.kind.as_str().to_owned(),
            date: form.date.to_string(),
            start: text(&form.start),
            end: text(&form.end),
            room: form.room.clone(),
            building: form.building.clone(),
            topics: form.topics.clone(),
            notes: form.notes.clone(),
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<ExamForm> {
        let timetable_id = check.parse_option("timetableId", &self.timetable_id);
        let subject_id = check.parse_option("subjectId", &self.subject_id);
        let title = check.text("title", &self.title, stored.map(|old| &*old.title), LINE);
        let is_stored = stored.is_some_and(|old| old.kind == self.kind);
        let kind = open!(check, "kind", ExamKind, &self.kind, is_stored);
        let date = check.parse("date", &self.date);
        let start = check.parse_option("start", &self.start);
        let end = check.parse_option("end", &self.end);
        let room = check.line("room", &self.room, stored.map(|old| &old.room));
        let building = check.line("building", &self.building, stored.map(|old| &old.building));
        let topics = stored.map_or(&[][..], |old| &old.topics);
        let topics = check.lines("topics", &self.topics, topics);
        let notes = check.option("notes", &self.notes, stored.map(|old| &old.notes), NOTES);
        Some(ExamForm {
            timetable_id: timetable_id?,
            subject_id: subject_id?,
            title,
            kind,
            date: date?,
            start: start?,
            end: end?,
            room,
            building,
            topics,
            notes,
            // As in the task.
            reminder: None,
        })
    }
}

impl Input for SubjectInput {
    type Form = SubjectForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::Subject;
    const END: &'static str = "name";
    const RANGE: &'static str = "name";

    fn of(form: &SubjectForm) -> Self {
        SubjectInput {
            name: form.name.clone(),
            short_name: form.short_name.clone(),
            color: form.color.to_string(),
            color_name: form.color_name.as_ref().map(|name| match name {
                TextValue::Key { value } => ColorNameInput::Key {
                    value: value.clone(),
                },
                TextValue::Literal { value } => ColorNameInput::Literal {
                    value: value.clone(),
                },
            }),
            symbol: form.symbol.as_ref().map(|symbol| match symbol {
                SubjectSymbol::Emoji { value } => SymbolInput::Emoji {
                    value: value.clone(),
                },
                SubjectSymbol::SystemImage { value } => SymbolInput::SystemImage {
                    value: value.clone(),
                },
            }),
            default_room: form.default_room.clone(),
            default_building: form.default_building.clone(),
            default_teacher: form.default_teacher.clone(),
            notes: form.notes.clone(),
            credits: form.credits.clone(),
            credits_earned: form.credits_earned,
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<SubjectForm> {
        let name = check.text("name", &self.name, stored.map(|old| &*old.name), LINE);
        let short = stored.map(|old| &old.short_name);
        let short_name = check.line("shortName", &self.short_name, short);
        let color = check.parse("color", &self.color);
        let color_name = self.color_name.as_ref().map(|name| match name {
            ColorNameInput::Key { value } | ColorNameInput::Literal { value } => {
                let is_stored = stored.is_some_and(|old| old.color_name == self.color_name);
                let old = is_stored.then_some(&**value);
                let value = check.text("colorName", value, old, LINE);
                match name {
                    ColorNameInput::Key { .. } => TextValue::Key { value },
                    ColorNameInput::Literal { .. } => TextValue::Literal { value },
                }
            }
        });
        let is_stored = stored.is_some_and(|old| old.symbol == self.symbol);
        let symbol = self.symbol.as_ref().map(|symbol| match symbol {
            SymbolInput::Emoji { value } => {
                let old = is_stored.then_some(&**value);
                let value = check.text("symbol", value, old, EMOJI);
                SubjectSymbol::Emoji { value }
            }
            SymbolInput::SystemImage { value } => {
                let old = is_stored.then_some(&**value);
                let value = check.text("symbol", value, old, LINE);
                SubjectSymbol::SystemImage { value }
            }
        });
        let room = stored.map(|old| &old.default_room);
        let default_room = check.line("defaultRoom", &self.default_room, room);
        let building = stored.map(|old| &old.default_building);
        let default_building = check.line("defaultBuilding", &self.default_building, building);
        let teacher = stored.map(|old| &old.default_teacher);
        let default_teacher = check.line("defaultTeacher", &self.default_teacher, teacher);
        let notes = check.option("notes", &self.notes, stored.map(|old| &old.notes), NOTES);
        Some(SubjectForm {
            name,
            short_name,
            color: color?,
            color_name,
            symbol,
            default_room,
            default_building,
            default_teacher,
            notes,
            // The core reads the number.
            credits: check.text("credits", &self.credits, None, LINE),
            credits_earned: self.credits_earned,
        })
    }
}

impl Input for LessonInput {
    type Form = LessonForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::Lesson;
    const END: &'static str = "slot";
    const RANGE: &'static str = "validity";

    fn of(form: &LessonForm) -> Self {
        LessonInput {
            subject_id: text(&form.subject_id),
            day: (&form.day).into(),
            cycle_weeks: form.cycle_weeks.iter().copied().collect(),
            slot: form.slot.as_ref().map(SlotInput::from),
            validity: match &form.validity {
                LessonValidity::Always => ValidityInput::Always,
                LessonValidity::Terms { term_ids } => ValidityInput::Terms {
                    term_ids: term_ids.iter().map(Id::to_string).collect(),
                },
                LessonValidity::Range { range } => ValidityInput::Range {
                    start: range.start.to_string(),
                    end: range.end.to_string(),
                },
                LessonValidity::Unknown(_) => ValidityInput::Unknown,
            },
            room: form.room.clone(),
            building: form.building.clone(),
            teacher: form.teacher.clone(),
            lesson_type: form
                .lesson_type
                .as_ref()
                .map(|kind| kind.as_str().to_owned()),
            notes: form.notes.clone(),
            bring_list: form.bring_list.clone(),
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<LessonForm> {
        let subject_id = check.parse_option("subjectId", &self.subject_id);
        let day = check.day("day", &self.day);
        let weeks = stored.map_or(0, |old| old.cycle_weeks.len());
        check.count("cycleWeeks", self.cycle_weeks.len(), weeks, LIST);
        let slot = check.slot_option("slot", &self.slot);
        let validity = match &self.validity {
            ValidityInput::Always => Some(LessonValidity::Always),
            ValidityInput::Terms { term_ids } => {
                let old = match stored.map(|old| &old.validity) {
                    Some(ValidityInput::Terms { term_ids }) => term_ids.len(),
                    _ => 0,
                };
                check.count("validity", term_ids.len(), old, LIST);
                let ids = term_ids.iter().map(|id| id.parse().ok());
                match ids.collect() {
                    Some(term_ids) => Some(LessonValidity::Terms { term_ids }),
                    None => check.fail("validity", FieldProblem::Invalid),
                }
            }
            ValidityInput::Range { start, end } => {
                let range = check.range("validity", start, end);
                range.map(|range| LessonValidity::Range { range })
            }
            // Only stands for the stored one; `keeps_validity` sees to it that it is never written.
            ValidityInput::Unknown => Some(LessonValidity::Unknown(Json::Null)),
        };
        let room = check.line("room", &self.room, stored.map(|old| &old.room));
        let building = check.line("building", &self.building, stored.map(|old| &old.building));
        let teacher = check.line("teacher", &self.teacher, stored.map(|old| &old.teacher));
        let kind = stored.map(|old| &old.lesson_type);
        let lesson_type = check.lesson_type("lessonType", &self.lesson_type, kind);
        let notes = check.option("notes", &self.notes, stored.map(|old| &old.notes), NOTES);
        let bring = stored.map_or(&[][..], |old| &old.bring_list);
        let bring_list = check.lines("bringList", &self.bring_list, bring);
        Some(LessonForm {
            subject_id: subject_id?,
            day: day?,
            cycle_weeks: self.cycle_weeks.iter().copied().collect(),
            slot: slot?,
            validity: validity?,
            room,
            building,
            teacher,
            lesson_type,
            notes,
            bring_list,
        })
    }
}

/// Refuses "of a newer app version" where another choice was opened: there is nothing it could stand for.
pub fn keeps_validity(opened: Option<&LessonForm>, form: &LessonForm) -> Result<(), EditError> {
    let is_unknown = matches!(form.validity, LessonValidity::Unknown(_));
    if is_unknown && opened.is_none_or(|opened| opened.validity != form.validity) {
        return Err(EditError::Invalid(vec![Problem::TermsMissing]));
    }
    Ok(())
}

impl DayChangeInput {
    /// `None` for a change of a newer app version.
    pub fn of(change: &OverrideChange) -> Option<Self> {
        let name = |kind: &Option<LessonType>| kind.as_ref().map(|kind| kind.as_str().to_owned());
        Some(match change {
            OverrideChange::CancelLesson { lesson_id } => DayChangeInput::CancelLesson {
                lesson_id: lesson_id.to_string(),
            },
            OverrideChange::ModifyLesson { lesson_id, patch } => DayChangeInput::ModifyLesson {
                lesson_id: lesson_id.to_string(),
                patch: LessonPatchInput {
                    subject_id: text(&patch.subject_id),
                    slot: patch.slot.as_ref().map(SlotInput::from),
                    room: patch.room.clone(),
                    building: patch.building.clone(),
                    teacher: patch.teacher.clone(),
                    lesson_type: name(&patch.lesson_type),
                    notes: patch.notes.clone(),
                    bring_list: patch.bring_list.clone(),
                },
            },
            OverrideChange::AddLesson { lesson } => DayChangeInput::AddLesson {
                lesson: OneOffLessonInput {
                    subject_id: lesson.subject_id.to_string(),
                    slot: (&lesson.slot).into(),
                    room: lesson.room.clone(),
                    building: lesson.building.clone(),
                    teacher: lesson.teacher.clone(),
                    lesson_type: name(&lesson.lesson_type),
                    notes: lesson.notes.clone(),
                    bring_list: lesson.bring_list.clone(),
                },
            },
            OverrideChange::CancelDay { note } => DayChangeInput::CancelDay { note: note.clone() },
            OverrideChange::UseBellSchedule { bell_schedule_id } => {
                DayChangeInput::UseBellSchedule {
                    bell_schedule_id: bell_schedule_id.to_string(),
                }
            }
            OverrideChange::FollowDay { day, cycle_week } => DayChangeInput::FollowDay {
                day: day.into(),
                cycle_week: *cycle_week,
            },
            OverrideChange::Unknown(_) => return None,
        })
    }

    pub fn read(&self, check: &mut Check) -> Option<OverrideChange> {
        const FIELD: &str = "change";
        Some(match self {
            DayChangeInput::CancelLesson { lesson_id } => OverrideChange::CancelLesson {
                lesson_id: check.parse(FIELD, lesson_id)?,
            },
            DayChangeInput::ModifyLesson { lesson_id, patch } => OverrideChange::ModifyLesson {
                lesson_id: check.parse(FIELD, lesson_id)?,
                patch: LessonPatch {
                    subject_id: check.parse_option("subjectId", &patch.subject_id)?,
                    slot: check.slot_option("slot", &patch.slot)?,
                    room: check.line("room", &patch.room, None),
                    building: check.line("building", &patch.building, None),
                    teacher: check.line("teacher", &patch.teacher, None),
                    lesson_type: check.lesson_type("lessonType", &patch.lesson_type, None),
                    notes: check.option("notes", &patch.notes, None, NOTES),
                    bring_list: patch
                        .bring_list
                        .as_ref()
                        .map(|list| check.lines("bringList", list, &[])),
                },
            },
            DayChangeInput::AddLesson { lesson } => OverrideChange::AddLesson {
                lesson: OneOffLesson {
                    subject_id: check.parse("subjectId", &lesson.subject_id)?,
                    slot: check.slot("slot", &lesson.slot)?,
                    room: check.line("room", &lesson.room, None),
                    building: check.line("building", &lesson.building, None),
                    teacher: check.line("teacher", &lesson.teacher, None),
                    lesson_type: check.lesson_type("lessonType", &lesson.lesson_type, None),
                    notes: check.option("notes", &lesson.notes, None, NOTES),
                    bring_list: check.lines("bringList", &lesson.bring_list, &[]),
                },
            },
            DayChangeInput::CancelDay { note } => OverrideChange::CancelDay {
                note: check.option("note", note, None, NOTES),
            },
            DayChangeInput::UseBellSchedule { bell_schedule_id } => {
                OverrideChange::UseBellSchedule {
                    bell_schedule_id: check.parse(FIELD, bell_schedule_id)?,
                }
            }
            DayChangeInput::FollowDay { day, cycle_week } => OverrideChange::FollowDay {
                day: check.day(FIELD, day)?,
                cycle_week: *cycle_week,
            },
        })
    }
}

impl Input for TermsInput {
    type Form = TermsForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::Terms;
    const END: &'static str = "range";
    const RANGE: &'static str = "range";

    fn of(form: &TermsForm) -> Self {
        TermsInput {
            terms: form
                .terms
                .iter()
                .map(|item| TermInput {
                    id: Some(item.id.to_string()),
                    name: item.name.clone(),
                    range: (&item.range).into(),
                })
                .collect(),
            breaks: form
                .breaks
                .iter()
                .map(|item| BreakInput {
                    id: Some(item.id.to_string()),
                    name: item.name.clone(),
                    range: (&item.range).into(),
                    kind: item.kind.as_str().to_owned(),
                })
                .collect(),
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<TermsForm> {
        let old_terms = stored.map_or(&[][..], |old| &old.terms);
        let old_breaks = stored.map_or(&[][..], |old| &old.breaks);
        check.count("terms", self.terms.len(), old_terms.len(), LIST);
        check.count("breaks", self.breaks.len(), old_breaks.len(), LIST);
        let position = |index| u32::try_from(index).ok();
        let mut terms = Vec::new();
        for (index, item) in self.terms.iter().enumerate() {
            check.index = position(index);
            let old = old_terms.iter().find(|old| old.name == item.name);
            let name = check.text("terms", &item.name, old.map(|old| &*old.name), LINE);
            let id = check.id_or_new("terms", &item.id);
            let range = check.range("terms", &item.range.start, &item.range.end);
            terms.extend(
                id.zip(range)
                    .map(|(id, range)| TermForm { id, name, range }),
            );
        }
        let mut breaks = Vec::new();
        for (index, item) in self.breaks.iter().enumerate() {
            check.index = position(index);
            let old = old_breaks.iter().find(|old| old.name == item.name);
            let name = check.text("breaks", &item.name, old.map(|old| &*old.name), LINE);
            let id = check.id_or_new("breaks", &item.id);
            let range = check.range("breaks", &item.range.start, &item.range.end);
            let is_stored = old_breaks.iter().any(|old| old.kind == item.kind);
            let kind = open!(check, "breaks", BreakKind, &item.kind, is_stored);
            breaks.extend(id.zip(range).map(|(id, range)| BreakForm {
                id,
                name,
                range,
                kind,
            }));
        }
        check.index = None;
        Some(TermsForm { terms, breaks })
    }
}

impl RotationInput {
    fn of(rotation: &Rotation) -> Self {
        match rotation {
            Rotation::None => RotationInput::None,
            Rotation::WeekCycle { cycle } => RotationInput::WeekCycle {
                length: cycle.length,
                anchor: match &cycle.anchor {
                    WeekCycleAnchor::IsoWeekParity { policy, offset } => {
                        AnchorInput::IsoWeekParity {
                            policy: policy.as_str().to_owned(),
                            offset: *offset,
                        }
                    }
                    WeekCycleAnchor::ReferenceWeek { date, cycle_week } => {
                        AnchorInput::ReferenceWeek {
                            date: date.to_string(),
                            cycle_week: *cycle_week,
                        }
                    }
                },
                labels: cycle.labels.clone(),
            },
            Rotation::DayCycle { cycle } => RotationInput::DayCycle {
                length: cycle.length,
                anchor_date: cycle.anchor_date.to_string(),
                anchor_index: cycle.anchor_index,
                school_days: iso(&cycle.school_days),
                skips_breaks: cycle.skips_breaks,
                labels: cycle.labels.clone(),
            },
        }
    }

    fn read(&self, is_stored: bool, check: &mut Check) -> Option<Rotation> {
        const FIELD: &str = "rotation";
        let mut read_labels = |labels: &Option<Vec<String>>| {
            let labels = labels.as_ref()?;
            let old = if is_stored { &labels[..] } else { &[] };
            Some(check.lines(FIELD, labels, old))
        };
        Some(match self {
            RotationInput::None => Rotation::None,
            RotationInput::WeekCycle {
                length,
                anchor,
                labels,
            } => {
                let labels = read_labels(labels);
                let anchor = match anchor {
                    AnchorInput::IsoWeekParity { policy, offset } => {
                        // More than a cycle has no meaning, and a huge one could overflow.
                        check.need(FIELD, is_stored || (-10..=10).contains(offset));
                        WeekCycleAnchor::IsoWeekParity {
                            policy: open!(check, FIELD, WeekParityPolicy, policy, is_stored),
                            offset: *offset,
                        }
                    }
                    AnchorInput::ReferenceWeek { date, cycle_week } => {
                        WeekCycleAnchor::ReferenceWeek {
                            date: check.parse(FIELD, date)?,
                            cycle_week: *cycle_week,
                        }
                    }
                };
                Rotation::WeekCycle {
                    cycle: WeekCycle {
                        length: *length,
                        anchor,
                        labels,
                    },
                }
            }
            RotationInput::DayCycle {
                length,
                anchor_date,
                anchor_index,
                school_days,
                skips_breaks,
                labels,
            } => Rotation::DayCycle {
                cycle: DayCycle {
                    length: *length,
                    labels: read_labels(labels),
                    anchor_date: check.parse::<LocalDate>(FIELD, anchor_date)?,
                    anchor_index: *anchor_index,
                    school_days: check.weekdays(FIELD, school_days)?,
                    skips_breaks: *skips_breaks,
                },
            },
        })
    }
}

impl Input for TimetableInput {
    type Form = TimetableForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::Timetable;
    const END: &'static str = "freeMinutes";
    const RANGE: &'static str = "schoolYear";

    fn of(form: &TimetableForm) -> Self {
        TimetableInput {
            name: form.name.clone(),
            emoji: form.emoji.clone(),
            enabled_days: iso(&form.enabled_days),
            rotation: RotationInput::of(&form.rotation),
            rotation_week_start: form.rotation_week_start.iso(),
            free_minutes: form.free_minutes,
            field_visibility: form
                .field_visibility
                .iter()
                .map(|field| field.as_str().to_owned())
                .collect(),
            default_view: form.default_view.as_str().to_owned(),
            density: form.density.as_str().to_owned(),
            palette_pack_id: form
                .palette_pack_id
                .as_ref()
                .map(|pack| pack.as_str().to_owned()),
            school_year: form.school_year.as_ref().map(RangeInput::from),
            school: form.school.clone(),
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<TimetableForm> {
        let name = check.text("name", &self.name, stored.map(|old| &*old.name), LINE);
        let emoji = check.option("emoji", &self.emoji, stored.map(|old| &old.emoji), EMOJI);
        let enabled_days = check.weekdays("enabledDays", &self.enabled_days);
        let is_stored = stored.is_some_and(|old| old.rotation == self.rotation);
        let rotation = self.rotation.read(is_stored, check);
        let rotation_week_start = check.weekday("rotationWeekStart", self.rotation_week_start);
        let old = stored.map_or(&[][..], |old| &old.field_visibility);
        check.count(
            "fieldVisibility",
            self.field_visibility.len(),
            old.len(),
            LIST,
        );
        let field_visibility = self
            .field_visibility
            .iter()
            .map(|name| {
                open!(
                    check,
                    "fieldVisibility",
                    LessonField,
                    name,
                    old.contains(name)
                )
            })
            .collect();
        let is_stored = stored.is_some_and(|old| old.default_view == self.default_view);
        let default_view = open!(
            check,
            "defaultView",
            TimetableView,
            &self.default_view,
            is_stored
        );
        let is_stored = stored.is_some_and(|old| old.density == self.density);
        let density = open!(check, "density", Density, &self.density, is_stored);
        let is_stored = stored.is_some_and(|old| old.palette_pack_id == self.palette_pack_id);
        let pack = self.palette_pack_id.as_ref();
        let palette_pack_id =
            pack.map(|name| open!(check, "palettePackId", PalettePack, name, is_stored));
        let school_year = check.range_option("schoolYear", &self.school_year);
        let school = check.line("school", &self.school, stored.map(|old| &old.school));
        Some(TimetableForm {
            name,
            emoji,
            enabled_days: enabled_days?,
            rotation: rotation?,
            rotation_week_start: rotation_week_start?,
            free_minutes: self.free_minutes,
            field_visibility,
            default_view,
            density,
            palette_pack_id,
            school_year: school_year?,
            school,
        })
    }
}

impl NewTimetableInput {
    pub fn read(&self, check: &mut Check) -> Option<NewTimetable> {
        let name = check.text("name", &self.name, None, LINE);
        let emoji = check.option("emoji", &self.emoji, None, EMOJI);
        let times = match &self.times {
            NewTimesInput::Free { minutes } => Some(NewTimes::Free(*minutes)),
            NewTimesInput::Bells {
                first_start,
                lesson_minutes,
                break_minutes,
                lessons,
            } => {
                check.count("times", break_minutes.len(), 0, PERIODS);
                check.count("times", usize::from(*lessons), 0, PERIODS);
                let first_start = check.parse("times", first_start);
                first_start.map(|first_start| {
                    let template = BellTemplate {
                        first_start,
                        lesson_minutes: *lesson_minutes,
                        break_minutes: break_minutes.clone(),
                        lessons: usize::from(*lessons),
                    };
                    // No lesson fits before midnight.
                    check.need("times", !template.times().is_empty());
                    NewTimes::Template(template)
                })
            }
            NewTimesInput::CopyOf { timetable_id } => {
                check.parse("times", timetable_id).map(NewTimes::CopyOf)
            }
        };
        let bell_name = check.text("bellName", &self.bell_name, None, LINE);
        let like = check.parse_option("like", &self.like);
        let school_year = check.range_option("schoolYear", &self.school_year);
        let school = check.line("school", &self.school, None);
        Some(NewTimetable {
            name,
            emoji,
            times: times?,
            bell_name,
            like: like?,
            school_year: school_year?,
            school,
        })
    }
}

impl Input for GradeInput {
    type Form = GradeForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::Grade;
    const END: &'static str = "date";
    const RANGE: &'static str = "date";

    fn of(form: &GradeForm) -> Self {
        GradeInput {
            subject_id: text(&form.subject_id),
            title: form.title.clone(),
            value: form.value.clone(),
            weight: form.weight.clone(),
            date: form.date.to_string(),
            exam_id: text(&form.exam_id),
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<GradeForm> {
        let subject_id = check.parse_option("subjectId", &self.subject_id);
        let title = check.text("title", &self.title, stored.map(|old| &*old.title), LINE);
        // The core reads the numbers and refuses long ones.
        let value = check.text("value", &self.value, None, LINE);
        let weight = check.text("weight", &self.weight, None, LINE);
        let date = check.parse("date", &self.date);
        let exam_id = check.parse_option("examId", &self.exam_id);
        Some(GradeForm {
            subject_id: subject_id?,
            title,
            value,
            weight,
            date: date?,
            exam_id: exam_id?,
        })
    }
}

impl From<&StudyOptions> for StudyOptionsInput {
    fn from(options: &StudyOptions) -> Self {
        StudyOptionsInput {
            sessions: u32::try_from(options.sessions).unwrap_or(u32::MAX),
            minutes: options.minutes,
            in_free_periods: options.in_free_periods,
            after_school: options.after_school,
            on_days_off: options.on_days_off,
            latest_end: options.latest_end.to_string(),
        }
    }
}

impl StudyOptionsInput {
    /// The planner itself keeps the numbers in bounds.
    pub fn read(&self, check: &mut Check) -> Option<StudyOptions> {
        Some(StudyOptions {
            sessions: usize::try_from(self.sessions).ok()?,
            minutes: self.minutes,
            in_free_periods: self.in_free_periods,
            after_school: self.after_school,
            on_days_off: self.on_days_off,
            latest_end: check.parse("latestEnd", &self.latest_end)?,
        })
    }
}

impl From<&StudySession> for StudySessionInput {
    fn from(session: &StudySession) -> Self {
        StudySessionInput {
            date: session.date.to_string(),
            start: session.start.to_string(),
            end: session.end.to_string(),
            topic: session.topic.clone(),
        }
    }
}

/// The sessions of a plan. Their errors have the position.
pub fn read_sessions(
    sessions: &[StudySessionInput],
    check: &mut Check,
) -> Option<Vec<StudySession>> {
    const FIELD: &str = "sessions";
    /// As many as the planner makes.
    const SESSIONS: usize = 20;
    check.count(FIELD, sessions.len(), 0, SESSIONS);
    let mut read: Vec<StudySession> = Vec::new();
    for (index, session) in sessions.iter().enumerate() {
        check.index = u32::try_from(index).ok();
        let date = check.parse(FIELD, &session.date);
        let start = check.parse::<LocalTime>(FIELD, &session.start);
        let range = start.zip(check.parse::<LocalTime>(FIELD, &session.end));
        let topic = check.line(FIELD, &session.topic, None);
        let Some((date, (start, end))) = date.zip(range) else {
            continue;
        };
        if end <= start {
            check.fail::<()>(FIELD, FieldProblem::EndNotAfterStart);
        } else {
            let minutes = end.minute_of_day() - start.minute_of_day();
            check.need(FIELD, (5..=600).contains(&minutes));
        }
        // Date and start make the ID: a second one would silently replace the first.
        let is_new = |other: &StudySession| (other.date, other.start) != (date, start);
        check.need(FIELD, read.iter().all(is_new));
        read.push(StudySession {
            date,
            start,
            end,
            topic,
        });
    }
    check.index = None;
    Some(read)
}

impl Input for AbsenceSettingsInput {
    type Form = AbsenceSettingsForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::AbsenceSettings;
    const END: &'static str = "period";
    const RANGE: &'static str = "period";

    fn of(form: &AbsenceSettingsForm) -> Self {
        AbsenceSettingsInput {
            is_enabled: form.is_enabled,
            mode: form.mode.as_str().to_owned(),
            default_allowance: form.default_allowance,
            period: match &form.period {
                AbsencePeriod::CurrentTerm => AbsencePeriodInput::CurrentTerm,
                AbsencePeriod::SchoolYear => AbsencePeriodInput::SchoolYear,
                AbsencePeriod::Range(range) => AbsencePeriodInput::Range {
                    start: range.start.to_string(),
                    end: range.end.to_string(),
                },
                AbsencePeriod::Term(id) => AbsencePeriodInput::Term {
                    term_id: id.to_string(),
                },
                AbsencePeriod::Unknown(_) => AbsencePeriodInput::Unknown,
            },
            type_allowances: form.type_allowances.clone(),
            untracked_types: form.untracked_types.iter().cloned().collect(),
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<AbsenceSettingsForm> {
        let is_stored = stored.is_some_and(|old| old.mode == self.mode);
        let mode = open!(check, "mode", AbsenceMode, &self.mode, is_stored);
        let period = match &self.period {
            AbsencePeriodInput::CurrentTerm => Some(AbsencePeriod::CurrentTerm),
            AbsencePeriodInput::SchoolYear => Some(AbsencePeriod::SchoolYear),
            AbsencePeriodInput::Range { start, end } => {
                check.range("period", start, end).map(AbsencePeriod::Range)
            }
            AbsencePeriodInput::Term { term_id } => {
                check.parse("period", term_id).map(AbsencePeriod::Term)
            }
            // Only stands for the stored one; the command sees to it that it is never written.
            AbsencePeriodInput::Unknown => {
                let is_stored = stored.is_some_and(|old| old.period == self.period);
                check.need("period", is_stored);
                Some(AbsencePeriod::Unknown(Json::Null))
            }
        };
        let is_known = |name: &String| {
            name.is_empty() || !matches!(LessonType::from(&**name), LessonType::Unknown(_))
        };
        let is_old =
            |name: &String| stored.is_some_and(|old| old.type_allowances.contains_key(name));
        let mut types = self.type_allowances.keys();
        check.need(
            "typeAllowances",
            types.all(|name| is_known(name) || is_old(name)),
        );
        let is_old = |name: &String| stored.is_some_and(|old| old.untracked_types.contains(name));
        let mut types = self.untracked_types.iter();
        check.need(
            "untrackedTypes",
            types.all(|name| is_known(name) || is_old(name)),
        );
        Some(AbsenceSettingsForm {
            is_enabled: self.is_enabled,
            mode,
            default_allowance: self.default_allowance,
            period: period?,
            type_allowances: self.type_allowances.clone(),
            untracked_types: self.untracked_types.iter().cloned().collect(),
        })
    }
}

impl BellInput {
    fn of(form: &BellForm) -> Self {
        BellInput {
            id: Some(form.id.to_string()),
            name: form.name.clone(),
            periods: form
                .periods
                .iter()
                .map(|period| PeriodInput {
                    id: Some(period.id.to_string()),
                    label: period.label.clone(),
                    start: period.start.to_string(),
                    end: period.end.to_string(),
                    kind: period.kind.as_str().to_owned(),
                })
                .collect(),
            weekdays: iso(&form.weekdays),
        }
    }

    /// `field` is the path of this schedule in the form.
    fn read(&self, field: &str, stored: &[&BellInput], check: &mut Check) -> Option<BellForm> {
        let old = stored.iter().find(|old| old.name == self.name);
        let name = check.text(field, &self.name, old.map(|old| &*old.name), LINE);
        let id = check.id_or_new(field, &self.id);
        let weekdays = check.weekdays(field, &self.weekdays);
        let old: Vec<_> = stored.iter().flat_map(|old| &old.periods).collect();
        let most = stored.iter().map(|old| old.periods.len()).max();
        check.count(field, self.periods.len(), most.unwrap_or(0), PERIODS);
        let list = check.index.take();
        let field = format!("{field}.periods");
        let mut periods = Vec::new();
        for (index, period) in self.periods.iter().enumerate() {
            check.index = u32::try_from(index).ok();
            let same = old.iter().find(|old| old.label == period.label);
            let label = check.line(&field, &period.label, same.map(|old| &old.label));
            let id = check.id_or_new(&field, &period.id);
            let start = check.parse(&field, &period.start);
            let end = check.parse(&field, &period.end);
            let is_stored = old.iter().any(|old| old.kind == period.kind);
            let kind = open!(check, &field, PeriodKind, &period.kind, is_stored);
            let times = start.zip(end);
            periods.extend(id.zip(times).map(|(id, (start, end))| Period {
                id,
                label,
                start,
                end,
                kind,
            }));
        }
        check.index = list;
        let is_stored = stored.iter().any(|old| old.periods == self.periods);
        if !is_stored && periods.len() <= PERIODS {
            let overlaps = |a: &Period, b: &Period| a.start < b.end && b.start < a.end;
            let after = |(index, a)| {
                let others = periods.iter().skip(index + 1);
                others.filter(move |b| overlaps(a, b)).count()
            };
            let pairs: usize = periods.iter().enumerate().map(after).sum();
            check.need(&field, pairs <= OVERLAPS);
        }
        Some(BellForm {
            id: id?,
            name,
            periods,
            weekdays: weekdays?,
        })
    }
}

impl Input for BellsInput {
    type Form = BellsForm;
    const ANY: fn(Self) -> AnyForm = AnyForm::Bells;
    const END: &'static str = "usual";
    const RANGE: &'static str = "usual";

    fn of(form: &BellsForm) -> Self {
        BellsInput {
            usual: BellInput::of(&form.usual),
            others: form.others.iter().map(BellInput::of).collect(),
        }
    }

    fn read(&self, stored: Option<&Self>, check: &mut Check) -> Option<BellsForm> {
        let old = stored.into_iter();
        let old: Vec<_> = old
            .flat_map(|old| std::iter::once(&old.usual).chain(&old.others))
            .collect();
        // It has the days that are left; the core would ignore any that are named.
        check.need("usual", self.usual.weekdays.is_empty());
        let usual = self.usual.read("usual", &old, check);
        check.count("others", self.others.len() + 1, old.len(), BELLS);
        let mut taken = BTreeSet::new();
        let mut others = Vec::new();
        for (index, item) in self.others.iter().enumerate() {
            // A day can have only one schedule; the last one would silently win.
            let mut days = item.weekdays.iter();
            let is_free = days.all(|day| taken.insert(*day));
            check.need(&format!("others.{index}"), is_free);
            others.push(item.read(&format!("others.{index}"), &old, check));
        }
        Some(BellsForm {
            usual: usual?,
            others: others.into_iter().collect::<Option<_>>()?,
        })
    }
}
