// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a school system said, in Tabula's terms. Every item has an `external_id`, stable at that system, from which the
//! ID of its record is derived. A part that is `None` was not asked for or not allowed and changes nothing; an empty
//! list means that there are none.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use tabula_core::credits::SubjectCredits;
use tabula_core::json::{put, take};
use tabula_core::{
    DecodeError, ExamKind, Id, Json, JsonCodec, LessonType, LocalDate, LocalDateRange, LocalTime,
    Object, TaskKind, Timetable, WeekCycleAnchor, WeekParityPolicy, Weekday, closed_vocabulary,
    derived_uuid, value_object,
};

value_object! {
    /// One answer of a school system. Also kept on the device as the `previous` of the next refresh.
    SchoolSnapshot {
        /// Format of this value, [`SchoolSnapshot::CURRENT_VERSION`].
        version: i64 = "version",
        /// The system, for example "edupage". Part of every derived ID.
        source: String = "source",
        /// School and class or pupil, for example "school-a|class:-25". Part of every derived ID.
        scope: String = "scope",
        /// Name of a timetable made from it.
        name: String = "name",
        /// Every subject an item below refers to, in display order.
        subjects: Vec<SchoolSubject> = "subjects",
        timetable: Option<SchoolTimetable> = "timetable",
        /// One-day changes; their `range` is required.
        changes: Option<SchoolPart<SchoolChange>> = "changes",
        grades: Option<SchoolPart<SchoolGrade>> = "grades",
        tasks: Option<SchoolPart<SchoolTask>> = "tasks",
        exams: Option<SchoolPart<SchoolExam>> = "exams",
    }
}

value_object! {
    SchoolSubject {
        external_id: String = "externalID",
        name: String = "name",
        short_name: Option<String> = "shortName",
        /// `None` = not read, which changes nothing.
        credits: Option<SubjectCredits> = "credits",
    }
}

value_object! {
    /// Without `periods` the timetable is free-form: lessons at their own times, no bell schedule.
    SchoolTimetable {
        /// Ascending, not overlapping.
        periods: Vec<SchoolPeriod> = "periods",
        days: BTreeSet<Weekday> = "days",
        week_cycle: Option<SchoolWeekCycle> = "weekCycle",
        lessons: Vec<SchoolLesson> = "lessons",
        /// The dates that a feed of a window covers; `None` = the whole timetable. A lesson that left the feed is
        /// deleted only when it lay inside.
        range: Option<LocalDateRange> = "range",
    }
}

value_object! {
    SchoolPeriod {
        external_id: String = "externalID",
        /// What the school calls it ("0", "1."); `None` = numbered by the app.
        label: Option<String> = "label",
        start: LocalTime = "start",
        end: LocalTime = "end",
    }
}

value_object! {
    /// A cycle of 2 to 6 weeks. The week of `anchor_date` is `anchor_week`, and weeks count on from there. With
    /// `iso_week_parity_offset` the cycle follows the printed number of the calendar week instead: cycle week =
    /// (ISO week − 1 + offset) mod length + 1. Week 1 after a week 53 is then the same week again, and the anchor is unused.
    SchoolWeekCycle {
        length: i64 = "length",
        labels: Option<Vec<String>> = "labels",
        anchor_date: LocalDate = "anchorDate",
        anchor_week: i64 = "anchorWeek",
        iso_week_parity_offset: Option<i64> = "isoWeekParityOffset",
    }
}

value_object! {
    /// A weekly lesson in a bell period (`period_id`, `span`) or at its own times (`start`, `end`): exactly one of the two
    /// forms, else the planner leaves it out.
    SchoolLesson {
        external_id: String = "externalID",
        subject_id: String = "subjectID",
        weekday: Weekday = "weekday",
        /// Weeks of the cycle, from 1; `None` = every week.
        cycle_weeks: Option<BTreeSet<i64>> = "cycleWeeks",
        period_id: Option<String> = "periodID",
        /// Consecutive periods, at least 1; for a lesson in a period only.
        span: i64 = "span",
        start: Option<LocalTime> = "start",
        end: Option<LocalTime> = "end",
        /// Only on these dates; `None` = always.
        validity: Option<LocalDateRange> = "validity",
        room: Option<String> = "room",
        building: Option<String> = "building",
        teacher: Option<String> = "teacher",
        lesson_type: Option<LessonType> = "lessonType",
        /// The part of the class it is for. Not stored, only used to find a lesson that merely moved.
        groups: Option<String> = "groups",
    }
}

closed_vocabulary! {
    SchoolChangeKind { Cancel = "cancel", Modify = "modify", Add = "add", CancelDay = "cancelDay" }
}

value_object! {
    /// A change on one date. `Cancel` and `Modify` name the weekly lesson. For `Modify` a field that is there is the new
    /// value: an empty room, building or teacher clears it, a period or both times move the lesson. `Add` needs a subject
    /// and a slot in one of the two forms of [`SchoolLesson`]. `CancelDay` may carry a note.
    SchoolChange {
        external_id: String = "externalID",
        date: LocalDate = "date",
        kind: SchoolChangeKind = "kind",
        lesson_id: Option<String> = "lessonID",
        subject_id: Option<String> = "subjectID",
        period_id: Option<String> = "periodID",
        span: Option<i64> = "span",
        start: Option<LocalTime> = "start",
        end: Option<LocalTime> = "end",
        room: Option<String> = "room",
        building: Option<String> = "building",
        teacher: Option<String> = "teacher",
        note: Option<String> = "note",
    }
}

value_object! {
    /// Hundredths, by the rules of [`Grade`](tabula_core::Grade).
    SchoolGrade {
        external_id: String = "externalID",
        subject_id: String = "subjectID",
        title: String = "title",
        value_hundredths: i64 = "valueHundredths",
        weight_hundredths: i64 = "weightHundredths",
        date: LocalDate = "date",
    }
}

value_object! {
    /// Homework or an assignment.
    SchoolTask {
        external_id: String = "externalID",
        subject_id: Option<String> = "subjectID",
        title: String = "title",
        kind: TaskKind = "kind",
        due: Option<LocalDate> = "due",
        notes: Option<String> = "notes",
    }
}

value_object! {
    SchoolExam {
        external_id: String = "externalID",
        subject_id: Option<String> = "subjectID",
        title: String = "title",
        kind: ExamKind = "kind",
        date: LocalDate = "date",
        notes: Option<String> = "notes",
    }
}

/// A list that was read, and the dates it covers. Items outside them that are missing from a later answer were not asked
/// for, so they are never deleted.
#[derive(Clone, Debug, PartialEq)]
pub struct SchoolPart<T> {
    pub items: Vec<T>,
    /// `None` = everything the system has.
    pub range: Option<LocalDateRange>,
    /// The days inside `range` that were really read; `None` = all. A day the school did not publish keeps its items.
    pub dates: Option<BTreeSet<LocalDate>>,
}

impl<T: JsonCodec> JsonCodec for SchoolPart<T> {
    fn to_json(&self) -> Json {
        let mut object = Object::new();
        put(&mut object, "items", &self.items);
        put(&mut object, "range", &self.range);
        put(&mut object, "dates", &self.dates);
        Json::Object(object)
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        Ok(SchoolPart {
            items: take(json, "items")?,
            range: take(json, "range")?,
            dates: take(json, "dates")?,
        })
    }
}

impl<T> SchoolPart<T> {
    /// Whether the items of this day were read.
    pub fn covers(&self, day: LocalDate) -> bool {
        self.range.as_ref().is_none_or(|range| range.contains(day))
            && self.dates.as_ref().is_none_or(|dates| dates.contains(&day))
    }
}

impl SchoolWeekCycle {
    /// The anchor of the data model.
    pub fn anchor(&self) -> WeekCycleAnchor {
        match self.iso_week_parity_offset {
            Some(offset) => WeekCycleAnchor::IsoWeekParity {
                policy: WeekParityPolicy::Strict,
                offset,
            },
            None => WeekCycleAnchor::ReferenceWeek {
                date: self.anchor_date,
                cycle_week: self.anchor_week,
            },
        }
    }
}

/// An item that can be missing from an answer because its day was not read.
pub(crate) trait Dated: Clone {
    fn external_id(&self) -> &str;
    fn day(&self) -> Option<LocalDate>;
    fn subject(&self) -> Option<&str>;
}

macro_rules! dated {
    ($($name:ident: $item:ident => $day:expr, $subject:expr;)*) => {$(
        impl Dated for $name {
            fn external_id(&self) -> &str {
                &self.external_id
            }
            fn day(&self) -> Option<LocalDate> {
                let $item = self;
                let _ = $item; // not every item has a day
                $day
            }
            fn subject(&self) -> Option<&str> {
                let $item = self;
                let _ = $item;
                $subject
            }
        }
    )*};
}
dated! {
    SchoolSubject: item => None, None;
    SchoolLesson: item => None, Some(&item.subject_id);
    SchoolChange: item => Some(item.date), item.subject_id.as_deref();
    SchoolGrade: item => Some(item.date), Some(&item.subject_id);
    SchoolTask: item => item.due, item.subject_id.as_deref();
    SchoolExam: item => Some(item.date), item.subject_id.as_deref();
}

fn keeping<T: Dated>(
    new: Option<SchoolPart<T>>,
    old: &Option<SchoolPart<T>>,
) -> Option<SchoolPart<T>> {
    let Some(mut new) = new else {
        return old.clone();
    };
    let was_not_read = |day: LocalDate| !new.covers(day);
    let known: HashSet<_> = new.items.iter().map(T::external_id).collect();
    let is_kept =
        |item: &&T| !known.contains(item.external_id()) && item.day().is_some_and(was_not_read);
    let old = old.iter().flat_map(|part| &part.items);
    let kept: Vec<_> = old.filter(is_kept).cloned().collect();
    new.items.extend(kept);
    Some(new)
}

fn subjects_of<T: Dated>(part: &Option<SchoolPart<T>>) -> impl Iterator<Item = &str> {
    part.iter()
        .flat_map(|part| &part.items)
        .filter_map(T::subject)
}

impl SchoolSnapshot {
    pub const CURRENT_VERSION: i64 = 1;

    /// **Store this as the next `previous`, never the bare answer.** It is this answer with what it did not read taken from
    /// `previous` of the same source and scope: parts that are `None`, items on days outside what was read, the subjects of
    /// these, and credits. So an item that the student deleted stays deleted, and one that the school withdrew is removed
    /// at the next read that covers it. A timetable that was read is taken as it is.
    pub fn keeping_unread(&self, previous: Option<&SchoolSnapshot>) -> SchoolSnapshot {
        let mut result = self.clone();
        let is_same = |old: &&SchoolSnapshot| old.source == self.source && old.scope == self.scope;
        let Some(old) = previous.filter(is_same) else {
            return result;
        };
        result.timetable = result.timetable.or_else(|| old.timetable.clone());
        result.changes = keeping(result.changes, &old.changes);
        result.grades = keeping(result.grades, &old.grades);
        result.tasks = keeping(result.tasks, &old.tasks);
        result.exams = keeping(result.exams, &old.exams);

        let lessons = result.timetable.iter().flat_map(|table| &table.lessons);
        let used: HashSet<_> = lessons
            .map(|lesson| &*lesson.subject_id)
            .chain(subjects_of(&result.changes))
            .chain(subjects_of(&result.grades))
            .chain(subjects_of(&result.tasks))
            .chain(subjects_of(&result.exams))
            .collect();
        let old_subjects = old.subjects.iter();
        let more = old_subjects.filter(|subject| used.contains(&*subject.external_id));
        let more: Vec<_> = more.cloned().collect();
        result.add_subjects(more);

        let mut credits = BTreeMap::new();
        for subject in &old.subjects {
            if let Some(own) = subject.credits {
                credits.entry(&*subject.external_id).or_insert(own);
            }
        }
        for subject in &mut result.subjects {
            subject.credits = subject
                .credits
                .or_else(|| credits.get(&*subject.external_id).copied());
        }
        result
    }

    /// Adds the subjects that are not in the list yet, for example those of grades read after the timetable.
    pub fn add_subjects(&mut self, more: impl IntoIterator<Item = SchoolSubject>) {
        let ids = self.subjects.iter().map(|item| item.external_id.clone());
        let mut known: HashSet<_> = ids.collect();
        let more = more.into_iter();
        self.subjects
            .extend(more.filter(|subject| known.insert(subject.external_id.clone())));
    }

    /// The ID of the record of an item: the same on every device and at every refresh. `kind` is a name such as `subject`,
    /// `lesson` or `grade`.
    pub fn id<E>(&self, kind: &str, external_id: &str) -> Id<E> {
        let (source, scope) = (&self.source, &self.scope);
        let name = format!("tabula.school.v1|{source}|{scope}|{kind}|{external_id}");
        Id::new(derived_uuid(&name))
    }

    /// The timetable that a connection syncs into when it is added as a new one.
    pub fn timetable_id(&self) -> Id<Timetable> {
        self.id("timetable", "main")
    }
}
