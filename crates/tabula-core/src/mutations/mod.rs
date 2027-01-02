// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every change of the planner data. Nothing else may change a record.
//!
//! An edit starts with [`Editing::new`], goes through one or more functions of the modules here, and ends with
//! [`Editing::finish`]. All of it is one change: it is stored as a whole or, after an error, not at all. The result
//! names the records to store and how to undo it.
//!
//! What holds for all of them:
//!
//! - Only fields that really change get a new clock, so an edit of another field on another device survives a merge.
//!   Forms are compared with what the user saw when the form was opened, not with what is stored by now.
//! - Nothing is removed. A deleted record stays as a tombstone, and restoring it is an edit too.
//! - Records that belong together change together, in the order of the mobile apps.
//! - Unknown keys of newer versions are kept.
//! - New IDs come from the caller, or are derived where two devices could make the same record.
//! - An edit that would break the data is refused, see [`EditError`].

pub mod absences;
pub mod bells;
pub mod day_changes;
pub mod exams;
pub mod import;
pub mod lessons;
pub mod study;
pub mod subjects;
pub mod tasks;
pub mod terms;
pub mod timetables;
mod undo;
pub mod validation;

use std::collections::HashSet;
use std::fmt;

pub use undo::{SkipReason, Skipped, Undo, undo};
use validation::{Issue, Severity, validate};

use crate::calendar::Calendar;
use crate::json::{Json, JsonCodec, Object};
use crate::model::{
    Absence, AppSettings, BellSchedule, CalendarBreak, Database, Entity, EntityMeta, EntityType,
    Exam, Grade, Hlc, Id, Lesson, LocalDate, Record, ReminderRule, ScheduleOverride, Subject,
    TaskItem, Term, Timetable, Uuid, closed_vocabulary,
};
use crate::schedule::is_space;
use crate::sync::{HybridLogicalClock, StampError, stamp};

/// A record type that a database holds in an array: all but the settings.
pub trait Stored: Entity {
    #[doc(hidden)]
    fn all(database: &Database) -> &Vec<Self>;
    #[doc(hidden)]
    fn all_mut(database: &mut Database) -> &mut Vec<Self>;
}

macro_rules! stored {
    ($($type:ident = $field:ident),* $(,)?) => {
        $(impl Stored for $type {
            fn all(database: &Database) -> &Vec<Self> {
                &database.$field
            }
            fn all_mut(database: &mut Database) -> &mut Vec<Self> {
                &mut database.$field
            }
        })*

        /// A record after an edit, ready to be stored.
        #[derive(Clone, Debug, PartialEq)]
        pub enum ChangedRecord {
            Settings(AppSettings),
            $($type($type),)*
        }

        impl ChangedRecord {
            pub fn entity_type(&self) -> EntityType {
                match self {
                    Self::Settings(_) => EntityType::Settings,
                    $(Self::$type(_) => $type::TYPE,)*
                }
            }

            pub fn id(&self) -> Uuid {
                match self {
                    Self::Settings(record) => record.id.uuid(),
                    $(Self::$type(record) => record.id.uuid(),)*
                }
            }

            /// The record as sync and the store have it.
            pub fn to_json(&self) -> Json {
                Json::Object(self.to_object())
            }

            pub fn is_deleted(&self) -> bool {
                match self {
                    Self::Settings(record) => record.is_deleted(),
                    $(Self::$type(record) => record.is_deleted(),)*
                }
            }

            pub(crate) fn to_object(&self) -> Object {
                match self {
                    Self::Settings(record) => record.to_object(),
                    $(Self::$type(record) => record.to_object(),)*
                }
            }

            fn live(mut self) -> Self {
                match &mut self {
                    Self::Settings(_) => {}
                    $(Self::$type(record) => record.meta.is_deleted = false,)*
                }
                self
            }

            /// The record of this type with this ID, deleted or not.
            fn find(database: &Database, entity: EntityType, id: Uuid) -> Option<Self> {
                $(if entity == $type::TYPE {
                    let mut records = database.$field.iter();
                    return records.find(|record| record.id.uuid() == id).cloned().map(Self::$type);
                })*
                (id == database.settings.id.uuid()).then(|| Self::Settings(database.settings.clone()))
            }

            /// Puts the record into a database as it is, without a clock.
            fn place(self, database: &mut Database) {
                fn among<E: Stored>(records: &mut Vec<E>, record: E) {
                    match records.iter_mut().find(|item| item.id() == record.id()) {
                        Some(item) => *item = record,
                        None => records.push(record),
                    }
                }
                match self {
                    Self::Settings(record) => database.settings = record,
                    $(Self::$type(record) => among(&mut database.$field, record),)*
                }
            }

            fn read(entity: EntityType, record: &Object) -> Result<Self, EditError> {
                let record = Json::Object(record.clone());
                let malformed = |error| EditError::Stamping(StampError::Malformed(error));
                $(if entity == $type::TYPE {
                    return $type::from_json(&record).map(Self::$type).map_err(malformed);
                })*
                AppSettings::from_json(&record).map(Self::Settings).map_err(malformed)
            }

            /// Reads a record back from its JSON form and puts it into the edit.
            fn put(edit: &mut Editing, entity: EntityType, record: &Object) -> Result<(), EditError> {
                match Self::read(entity, record)? {
                    Self::Settings(settings) => edit.settings(|stored| *stored = settings),
                    $(Self::$type(record) => edit.put(&record),)*
                }
            }
        }
    };
}
stored!(
    Timetable = timetables,
    Subject = subjects,
    BellSchedule = bell_schedules,
    Lesson = lessons,
    Term = terms,
    CalendarBreak = breaks,
    ScheduleOverride = overrides,
    TaskItem = tasks,
    Exam = exams,
    ReminderRule = reminder_rules,
    Absence = absences,
    Grade = grades,
);

closed_vocabulary! {
    /// What is missing or wrong in a form. The interface shows it at the field.
    Problem {
        TitleMissing = "titleMissing",
        NameMissing = "nameMissing",
        /// "Due next lesson" needs a subject.
        NextLessonNeedsSubject = "nextLessonNeedsSubject",
        /// The subject has no lesson in the next 120 days.
        NextLessonNotFound = "nextLessonNotFound",
        RepeatNeedsDue = "repeatNeedsDue",
        /// The repetition ends before the task is due.
        UntilBeforeDue = "untilBeforeDue",
        /// More than [`MAX_PARTS`](tasks::MAX_PARTS) subtasks or attachments.
        TooManyParts = "tooManyParts",
        EndNotAfterStart = "endNotAfterStart",
        SubjectMissing = "subjectMissing",
        /// Not a grade from 0 to 1000 with at most two decimals.
        GradeInvalid = "gradeInvalid",
        /// Not a number from 0 to 60 with at most two decimals.
        CreditsInvalid = "creditsInvalid",
        /// Not a weight from 0.01 to 100 with at most two decimals.
        WeightInvalid = "weightInvalid",
        /// No period of the bell schedule is chosen.
        PeriodMissing = "periodMissing",
        TermsMissing = "termsMissing",
        RangeEmpty = "rangeEmpty",
        /// "Change a lesson" without any change.
        NothingChanged = "nothingChanged",
        DaysMissing = "daysMissing",
        SchoolDaysMissing = "schoolDaysMissing",
        /// Weekdays and cycle days cannot be exchanged while there are lessons.
        RotationHasLessons = "rotationHasLessons",
        /// The cycle is shorter than the last week or day that a lesson uses, or not of a possible length.
        CycleTooShort = "cycleTooShort",
        CycleTooLong = "cycleTooLong",
        /// The usual bell schedule needs a lesson period.
        LessonPeriodMissing = "lessonPeriodMissing",
        /// A subject would be its own earlier year.
        ContinuesItself = "continuesItself",
        /// The lesson is not on this date.
        NotScheduled = "notScheduled",
        /// The lesson is cancelled on this date.
        LessonCancelled = "lessonCancelled",
        /// The lesson has not started yet.
        NotStarted = "notStarted",
    }
}

/// Why an edit is refused. Nothing has changed then.
#[derive(Clone, Debug, PartialEq)]
pub enum EditError {
    /// There is no such record.
    NotFound { entity: EntityType, id: Uuid },
    /// It was deleted meanwhile, here or on another device. An edit does not bring it back.
    Deleted { entity: EntityType, id: Uuid },
    /// The form is not complete. In the order of the fields.
    Invalid(Vec<Problem>),
    /// The same for a form with a list: which term, break, bell schedule or period has which problem.
    InvalidItems(Vec<(Uuid, Problem)>),
    /// Something else needs this record: `count` lessons or day changes.
    InUse {
        entity: EntityType,
        /// A period, a bell schedule or a term.
        id: Uuid,
        count: usize,
    },
    /// The only timetable cannot be deleted; it can be reset.
    LastTimetable,
    /// The timetable is archived. Its data can only be read until it is restored.
    Archived(Id<Timetable>),
    /// The result would have new errors.
    Rejected(Vec<Issue>),
    /// Does not happen with records of this crate.
    Stamping(StampError),
}

impl EditError {
    /// The name of the kind of error, for the interface.
    pub const fn code(&self) -> &'static str {
        match self {
            EditError::NotFound { .. } => "notFound",
            EditError::Deleted { .. } => "deleted",
            EditError::Invalid(_) => "invalid",
            EditError::InvalidItems(_) => "invalidItems",
            EditError::InUse { .. } => "inUse",
            EditError::LastTimetable => "lastTimetable",
            EditError::Archived(_) => "archived",
            EditError::Rejected(_) => "rejected",
            EditError::Stamping(_) => "stamping",
        }
    }

    /// The error as an object with `code` and what belongs to it. Holds no text of the user.
    pub fn to_json(&self) -> Json {
        let mut json = Object::from([("code".to_owned(), Json::from(self.code()))]);
        let mut add = |key: &str, value: Json| {
            json.insert(key.to_owned(), value);
        };
        match self {
            EditError::NotFound { entity, id } | EditError::Deleted { entity, id } => {
                add("entity", entity.to_json());
                add("id", Json::String(id.to_string()));
            }
            EditError::InUse { entity, id, count } => {
                add("entity", entity.to_json());
                add("id", Json::String(id.to_string()));
                add(
                    "count",
                    Json::Int(i64::try_from(*count).unwrap_or(i64::MAX)),
                );
            }
            EditError::Invalid(problems) => add("problems", problems.to_json()),
            EditError::InvalidItems(items) => {
                let item = |(id, problem): &(Uuid, Problem)| {
                    let id = ("id".to_owned(), Json::String(id.to_string()));
                    Json::Object(Object::from([
                        id,
                        ("problem".to_owned(), problem.to_json()),
                    ]))
                };
                add("items", Json::Array(items.iter().map(item).collect()));
            }
            EditError::Archived(id) => add("id", id.to_json()),
            EditError::Rejected(issues) => {
                let issues = issues.iter().map(Issue::to_json).collect();
                add("issues", Json::Array(issues));
            }
            EditError::LastTimetable | EditError::Stamping(_) => {}
        }
        Json::Object(json)
    }

    fn invalid(problem: Problem) -> Self {
        EditError::Invalid(vec![problem])
    }

    fn not_found<E: Entity>(id: Id<E>) -> Self {
        let (entity, id) = (E::TYPE, id.uuid());
        EditError::NotFound { entity, id }
    }
}

impl From<StampError> for EditError {
    fn from(error: StampError) -> Self {
        EditError::Stamping(error)
    }
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditError::NotFound { entity, .. } => write!(f, "no such {}", entity.as_str()),
            EditError::Deleted { entity, .. } => write!(f, "the {} is deleted", entity.as_str()),
            EditError::Invalid(problems) => {
                let names: Vec<_> = problems.iter().map(|problem| problem.as_str()).collect();
                write!(f, "the form is not valid: {}", names.join(", "))
            }
            EditError::InvalidItems(items) => {
                write!(f, "the form has {} problems in its lists", items.len())
            }
            EditError::InUse { entity, count, .. } => {
                write!(f, "part of a {} is used {count} times", entity.as_str())
            }
            EditError::LastTimetable => f.write_str("the only timetable cannot be deleted"),
            EditError::Archived(_) => f.write_str("the timetable is archived"),
            EditError::Rejected(issues) => {
                write!(f, "the result would have {} new errors", issues.len())
            }
            EditError::Stamping(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for EditError {}

/// An edit in progress. Works on a copy; the caller's database and clock stay as they are. A function that fails leaves it
/// as it was before that function.
#[derive(Clone)]
pub struct Editing<'a> {
    before: &'a Database,
    database: Database,
    clock: HybridLogicalClock,
    calendar: &'a Calendar,
    now: i64,
    /// Every record that was put, in the order of the first time.
    touched: Vec<(EntityType, Uuid)>,
    /// Records that an undo leaves alone.
    lasting: HashSet<Uuid>,
    /// Records of archived timetables that may lose a link to something deleted.
    unlinked: HashSet<Uuid>,
    /// Records as they were before the edit that is undone. An undo may bring their errors back.
    earlier: Vec<ChangedRecord>,
}

/// A finished edit. Store `changes` and `clock` in one transaction, then use `database`.
#[derive(Clone, Debug)]
pub struct Applied {
    pub database: Database,
    pub clock: HybridLogicalClock,
    /// What differs from before; empty when nothing changed.
    pub changes: Vec<ChangedRecord>,
    /// Takes this edit back.
    pub undo: Undo,
    /// New problems that do not stand in the way, for example periods that overlap. With an error among them only when a
    /// deleted record came back, or by an undo.
    pub warnings: Vec<Issue>,
}

impl<'a> Editing<'a> {
    /// `clock` is the one of this device, `now` the instant in milliseconds.
    pub fn new(
        database: &'a Database,
        clock: &HybridLogicalClock,
        calendar: &'a Calendar,
        now: i64,
    ) -> Self {
        Editing {
            before: database,
            database: database.clone(),
            clock: clock.clone(),
            calendar,
            now,
            touched: Vec::new(),
            lasting: HashSet::new(),
            unlinked: HashSet::new(),
            earlier: Vec::new(),
        }
    }

    /// The data as it is after the edits so far.
    pub fn database(&self) -> &Database {
        &self.database
    }

    pub fn calendar(&self) -> &'a Calendar {
        self.calendar
    }

    pub fn today(&self) -> LocalDate {
        self.calendar.local(self.now).0
    }

    /// Runs a change of several steps, all of them or none. Every function with more than one step needs it.
    fn whole<T>(
        &mut self,
        change: impl FnOnce(&mut Self) -> Result<T, EditError>,
    ) -> Result<T, EditError> {
        let saved = self.clone();
        let result = change(self);
        if result.is_err() {
            *self = saved;
        }
        result
    }

    /// Creates a record, or replaces the one with the same ID. Changed fields get the clock of this moment, unknown keys
    /// stay, and a tombstone comes back if `record` is not deleted. For records without a function of their own, like
    /// reminder rules.
    pub fn put<E: Stored>(&mut self, record: &E) -> Result<(), EditError> {
        let records = E::all_mut(&mut self.database);
        let position = records.iter().position(|item| item.id() == record.id());
        let old = position.map(|position| &records[position]);
        let stamped = stamp(old, record, &mut self.clock, self.now)?;
        match position {
            Some(position) => records[position] = stamped,
            None => records.push(stamped),
        }
        self.touch(E::TYPE, record.id().uuid());
        Ok(())
    }

    /// Changes the settings.
    pub fn settings(&mut self, change: impl FnOnce(&mut AppSettings)) -> Result<(), EditError> {
        let mut settings = self.database.settings.clone();
        change(&mut settings);
        let old = Some(&self.database.settings);
        self.database.settings = stamp(old, &settings, &mut self.clock, self.now)?;
        self.touch(EntityType::Settings, settings.id.uuid());
        Ok(())
    }

    /// Deletes one record and nothing else. Prefer the functions of the modules, which know what goes with it.
    pub fn delete<E: Stored>(&mut self, id: Id<E>) -> Result<(), EditError> {
        self.set_deleted(id, true)
    }

    /// Brings a deleted record back as it was. Not needed for an undo.
    pub fn restore<E: Stored>(&mut self, id: Id<E>) -> Result<(), EditError> {
        self.set_deleted(id, false)
    }

    fn set_deleted<E: Stored>(&mut self, id: Id<E>, is_deleted: bool) -> Result<(), EditError> {
        let mut records = E::all(&self.database).iter();
        let record = records.find(|item| item.id() == id);
        let mut record = record.cloned().ok_or(EditError::not_found(id))?;
        record.meta_mut().is_deleted = is_deleted;
        self.put(&record)
    }

    fn touch(&mut self, entity: EntityType, id: Uuid) {
        if !self.touched.contains(&(entity, id)) {
            self.touched.push((entity, id));
        }
    }

    /// The live record, or why there is none.
    fn get<E: Stored>(&self, id: Id<E>) -> Result<E, EditError> {
        match E::all(&self.database).iter().find(|item| item.id() == id) {
            None => Err(EditError::not_found(id)),
            Some(record) if record.is_deleted() => Err(EditError::Deleted {
                entity: E::TYPE,
                id: id.uuid(),
            }),
            Some(record) => Ok(record.clone()),
        }
    }

    /// The record a form is saved to: the stored one, or `new` when the form creates it and nothing is stored yet.
    fn target<E: Stored>(&self, id: Id<E>, is_new: bool, new: E) -> Result<E, EditError> {
        match self.get(id) {
            Err(EditError::NotFound { .. }) if is_new => Ok(new),
            found => found,
        }
    }

    fn is_archived(&self, timetable: Option<Id<Timetable>>) -> bool {
        timetable.is_some_and(|id| {
            let timetables = self.database.timetables.iter();
            let mut own = timetables.filter(|item| item.id == id && !item.is_deleted());
            own.any(|item| item.archived_at.is_some())
        })
    }

    /// The live records that pass, in the order of the database.
    fn live<E: Stored>(&self, keep: impl Fn(&E) -> bool) -> Vec<E> {
        let records = E::all(&self.database).iter();
        records
            .filter(|record| !record.is_deleted() && keep(record))
            .cloned()
            .collect()
    }

    /// Ends the edit. Refuses it when the data would have errors that they did not have before, or when it changes an
    /// archived timetable. What comes back from a deletion or by an undo may have the errors that it had; they are in
    /// `warnings` then.
    pub fn finish(self) -> Result<Applied, EditError> {
        let mut changes = Vec::new();
        let mut undo = Undo::default();
        let mut earlier = Vec::new();
        for (entity, id) in &self.touched {
            let before = ChangedRecord::find(self.before, *entity, *id);
            let after = ChangedRecord::find(&self.database, *entity, *id);
            let Some(after) = after.filter(|after| before.as_ref() != Some(after)) else {
                continue;
            };
            if before.as_ref().is_some_and(ChangedRecord::is_deleted) && !after.is_deleted() {
                earlier.extend(before.clone().map(ChangedRecord::live));
            }
            let before = before.map(|before| before.to_object());
            let is_unlinked = self.unlinked.contains(id);
            if !is_unlinked {
                self.refuse_archived(*entity, before.as_ref(), &after)?;
            }
            if !self.lasting.contains(id) {
                undo.add(*entity, before, after.to_object(), is_unlinked);
            }
            changes.push(after);
        }
        let keys = |database: &Database| -> HashSet<Issue> {
            validate(database).into_iter().map(Issue::key).collect()
        };
        let known = keys(self.before);
        let mut warnings = validate(&self.database);
        warnings.retain(|issue| !known.contains(&issue.clone().key()));
        let is_error = |issue: &Issue| issue.severity == Severity::Error;
        if warnings.iter().any(is_error) {
            let mut returned = self.before.clone();
            for record in earlier.into_iter().chain(self.earlier) {
                record.place(&mut returned);
            }
            let returned = keys(&returned);
            let is_new =
                |issue: &Issue| is_error(issue) && !returned.contains(&issue.clone().key());
            let errors: Vec<_> = warnings
                .iter()
                .filter(|issue| is_new(issue))
                .cloned()
                .collect();
            if !errors.is_empty() {
                return Err(EditError::Rejected(errors));
            }
        }
        Ok(Applied {
            database: self.database,
            clock: self.clock,
            changes,
            undo,
            warnings,
        })
    }

    /// An archived timetable can be ordered, labelled, restored and deleted, but its data does not change (DATA_MODEL §4).
    fn refuse_archived(
        &self,
        entity: EntityType,
        before: Option<&Object>,
        after: &ChangedRecord,
    ) -> Result<(), EditError> {
        let after_object = after.to_object();
        let is_archived = |id: Id<Timetable>| {
            let find = |database: &Database| {
                let mut timetables = database.timetables.iter();
                timetables.any(|item| {
                    item.id == id && !item.meta.is_deleted && item.archived_at.is_some()
                })
            };
            find(self.before) && find(&self.database)
        };
        if let ChangedRecord::Timetable(timetable) = after {
            let free = ["meta", "sortIndex", "schoolYear", "school"];
            let is_changed = |key: &&String| {
                let old = before.and_then(|before| before.get(key));
                !free.contains(&key.as_str()) && old != after_object.get(key)
            };
            let keys = before.into_iter().flat_map(Object::keys);
            if keys.chain(after_object.keys()).any(|key| is_changed(&key))
                && is_archived(timetable.id)
            {
                return Err(EditError::Archived(timetable.id));
            }
            return Ok(());
        }
        if entity == EntityType::Settings {
            return Ok(());
        }
        for record in before.into_iter().chain([&after_object]) {
            let id = record.get("timetableID").map(Id::from_json);
            if let Some(Ok(id)) = id
                && is_archived(id)
            {
                return Err(EditError::Archived(id));
            }
        }
        Ok(())
    }
}

/// Metadata of a record that is not stored yet; the stamper replaces it.
fn no_meta() -> EntityMeta {
    EntityMeta::created(Hlc::ZERO)
}

/// Trimmed; `None` when nothing is left.
fn clean(text: &str) -> Option<String> {
    let text = text.trim_matches(is_space);
    (!text.is_empty()).then(|| text.to_owned())
}

fn clean_option(text: &Option<String>) -> Option<String> {
    text.as_deref().and_then(clean)
}

fn clean_list(items: &[String]) -> Vec<String> {
    items.iter().filter_map(|item| clean(item)).collect()
}

/// Sets a field when the form differs from the form as it was opened. Without an opened form every field is set.
macro_rules! take_changes {
    ($form:ident, $opened:ident => $record:ident { $($field:ident: $value:expr),* $(,)? }) => {
        $(if $opened.is_none_or(|opened| opened.$field != $form.$field) {
            $record.$field = $value;
        })*
    };
}
use take_changes;
