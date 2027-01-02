// SPDX-License-Identifier: AGPL-3.0-only
//! Importing a calendar file (SCHOOL_SYNC §3). The student chooses the file in a dialog of Rust, so the page learns no path.
//! What was read stays here until it is imported or another file is chosen; the page gets a preview and sends choices.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use tabula_core::calendar::Calendar;
use tabula_core::ics::{CalendarFile, Choice, ImportError, ImportedTimetable, Notice, Options};
use tabula_core::mutations::import::{ExamSubject, add_calendar_exams, add_imported_timetable};
use tabula_core::mutations::{EditError, Editing};
use tabula_core::schedule::Resolver;
use tabula_core::sync::HybridLogicalClock;
use tabula_core::text_fold::fold;
use tabula_core::{AppSettings, Database, Hlc, Id, LessonType, Subject, Timetable, Weekday};
use ts_rs::TS;

use super::edits::{Answer, EditAnswer, ids, number, save_import};
use super::forms::new_id;
use super::notes::parse;
use super::{CommandError, ErrorCode};
use crate::state::AppState;
use crate::state::calendar::{PickError, Picked};

/// Why no calendar was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CalendarRefusal {
    TooLarge,
    /// For example the web page of a sign-in form.
    NotACalendar,
    /// Cut off or wrongly nested.
    Damaged,
    NoLessons,
    /// It cannot be opened, or it is a folder.
    Unreadable,
    /// A dialog is open already.
    Busy,
    /// There is no window for a dialog.
    NotAvailable,
}

impl From<ImportError> for CalendarRefusal {
    fn from(error: ImportError) -> Self {
        match error {
            ImportError::TooLarge => CalendarRefusal::TooLarge,
            ImportError::NotACalendar => CalendarRefusal::NotACalendar,
            ImportError::Damaged => CalendarRefusal::Damaged,
            ImportError::NoLessons => CalendarRefusal::NoLessons,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PickCalendarAnswer {
    Cancelled {},
    Refused { reason: CalendarRefusal },
    Read(Box<CalendarImport>),
}

macro_rules! views {
    ($($(#[$meta:meta])* struct $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct $name { $($(#[$field_meta])* pub $field: $type),* }
    )*};
}

views! {
    struct CalendarImport {
        /// For `previewCalendar` and `importCalendar`.
        id: String,
        notices: Vec<CalendarNotice>,
        /// Events that take place once and everything that may be an exam, by date.
        singles: Vec<CalendarSingle>,
        /// With the suggestions.
        preview: CalendarPreview,
    }

    /// Something that the student should know; nothing stands in the way.
    struct CalendarNotice {
        /// `onlyPeriod`, `unknownTimeZone`, `convertedTimeZone`, `unsupportedRepeat`, `allDay`, `overMidnight` or `unreadable`.
        kind: String,
        /// Events.
        count: Option<u32>,
        zone: Option<String>,
        start: Option<String>,
        end: Option<String>,
    }

    struct CalendarSingle {
        date: String,
        /// Absent for a day without a time, which can be no lesson.
        start: Option<String>,
        end: Option<String>,
        title: String,
        lesson_type: Option<String>,
        room: Option<String>,
        /// `exam` or `lesson`.
        suggestion: String,
    }

    /// What the choices give.
    struct CalendarPreview {
        /// Of the new timetable, or the one that the exams go into.
        name: String,
        /// Exams without lessons go into the active timetable; else a new one is made.
        is_new: bool,
        /// The active timetable, which a new one takes the place of. It is kept.
        earlier: Option<String>,
        lesson_count: u32,
        exam_count: u32,
        /// Exams that the active timetable has already; they are skipped.
        already_there: u32,
        /// Lessons of the new timetable that overlap others.
        conflicts: u32,
        /// More lessons or exams than one timetable can have.
        is_too_large: bool,
        /// Of the new timetable, with their lessons.
        subjects: Vec<CalendarSubject>,
        /// What an exam can belong to.
        choices: Vec<CalendarSubjectChoice>,
        /// For each single event the key of the subject that its exam gets; empty when it gets none.
        exam_subjects: Vec<String>,
    }

    struct CalendarSubject { name: String, color: String, times: Vec<CalendarTime> }

    struct CalendarTime {
        /// ISO, 1 = Monday.
        weekday: i64,
        start: String,
        end: String,
        /// Of an A/B timetable.
        cycle_week: Option<i64>,
        lesson_type: Option<String>,
        room: Option<String>,
        /// The first and the last date.
        from: String,
        to: String,
    }

    struct CalendarSubjectChoice { key: String, name: String }
}

/// What the student does with one single event.
#[derive(Clone, Debug, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CalendarChoice {
    /// `exam`, `lesson` or `leaveOut`.
    choice: String,
    /// The key of a subject, empty for none. Absent: the one that the title of the exam names.
    subject: Option<String>,
}

fn invalid(message: &'static str) -> CommandError {
    CommandError::new(ErrorCode::InvalidArgument, message)
}

/// `name` and `no_school`: what to call the timetable and a day without lessons when the file does not say.
pub fn pick_calendar(
    state: &AppState,
    name: &str,
    no_school: &str,
    language: &str,
) -> Result<PickCalendarAnswer, CommandError> {
    let calendar = state.calendar();
    let options = Options {
        calendar: &calendar,
        zones: &zone,
        today: calendar.local(state.now()).0,
        languages: &[language],
        name,
        break_name: no_school,
    };
    let refused = |reason| Ok(PickCalendarAnswer::Refused { reason });
    let (id, file) = match state.pick_calendar(&options) {
        Ok(Picked::Cancelled) => return Ok(PickCalendarAnswer::Cancelled {}),
        Ok(Picked::Read(id, file)) => (id, file),
        Err(PickError::Import(error)) => return refused(error.into()),
        Err(PickError::Unreadable) => return refused(CalendarRefusal::Unreadable),
        Err(PickError::Busy) => return refused(CalendarRefusal::Busy),
        Err(PickError::NotAvailable) => return refused(CalendarRefusal::NotAvailable),
        Err(PickError::Failed(error)) => return Err(error),
    };
    let single = |single: &tabula_core::ics::Single| CalendarSingle {
        date: single.date.to_string(),
        start: single.start.map(|time| time.to_string()),
        end: single.end.map(|time| time.to_string()),
        title: single.title.clone(),
        lesson_type: text(&single.lesson_type),
        room: single.room.clone(),
        suggestion: single.suggestion.as_str().to_owned(),
    };
    let suggested = file.suggestions().into_iter();
    let suggested: Vec<_> = suggested.map(|choice| (choice, None)).collect();
    Ok(PickCalendarAnswer::Read(Box::new(CalendarImport {
        id: id.to_string(),
        notices: file.notices.iter().map(notice).collect(),
        singles: file.singles.iter().map(single).collect(),
        preview: Plan::new(&*state.data()?, &file, &suggested).preview(&calendar)?,
    })))
}

/// Only the exact name: "europe/prague" is none, as on mobile.
fn zone(name: &str) -> Option<Calendar> {
    let zone = TimeZone::get(name).ok()?;
    let is_exact = zone.iana_name() == Some(name);
    is_exact.then(|| crate::state::calendar(zone, Weekday::Monday))
}

fn text(kind: &Option<LessonType>) -> Option<String> {
    kind.as_ref().map(|kind| kind.as_str().to_owned())
}

fn notice(notice: &Notice) -> CalendarNotice {
    let mut view = CalendarNotice {
        kind: String::new(),
        count: None,
        zone: None,
        start: None,
        end: None,
    };
    let (kind, count) = match notice {
        Notice::OnlyPeriod(range) => {
            view.start = Some(range.start.to_string());
            view.end = Some(range.end.to_string());
            ("onlyPeriod", None)
        }
        Notice::UnknownTimeZone => ("unknownTimeZone", None),
        Notice::ConvertedTimeZone(zone) => {
            view.zone = Some(zone.clone());
            ("convertedTimeZone", None)
        }
        Notice::UnsupportedRepeat(count) => ("unsupportedRepeat", Some(*count)),
        Notice::AllDay(count) => ("allDay", Some(*count)),
        Notice::OverMidnight(count) => ("overMidnight", Some(*count)),
        Notice::Unreadable(count) => ("unreadable", Some(*count)),
    };
    view.kind = kind.to_owned();
    view.count = count.map(number);
    view
}

type Chosen = (Choice, Option<String>);

/// What is to be imported, and where.
struct Plan<'a> {
    data: &'a Database,
    timetable: ImportedTimetable,
    /// Exams without lessons go here.
    target: Option<&'a Timetable>,
    /// For each exam the single event it is.
    singles: Vec<usize>,
    /// For each exam of a target, what was chosen for it.
    subjects: Vec<ExamSubject>,
    count: usize,
    is_too_large: bool,
}

impl<'a> Plan<'a> {
    fn new(data: &'a Database, file: &CalendarFile, chosen: &[Chosen]) -> Self {
        let choices: Vec<_> = chosen.iter().map(|(choice, _)| *choice).collect();
        let mut timetable = file.draft(&choices);
        let is_too_large = file.choose(&choices) == Err(ImportError::TooLarge);
        let active = data.active_timetable();
        let target = active.filter(|_| timetable.lessons.is_empty() && !timetable.exams.is_empty());
        let is_exam = |index: &usize| {
            let single = &file.singles[*index];
            choices[*index] == Choice::Exam && single.choices().contains(&Choice::Exam)
        };
        let singles: Vec<_> = (0..choices.len()).filter(is_exam).collect();
        let mut subjects = Vec::new();
        for (exam, single) in timetable.exams.iter_mut().zip(&singles) {
            let key = chosen[*single].1.as_deref();
            // A ticked lesson can change where the exams go, and with it the keys: the subject of the same name is meant then.
            let mut own = live(data, active);
            let picked = key.and_then(|key| own.find(|subject| subject.id.to_string() == key));
            if let (None, Some(key)) = (target, key) {
                let name = picked.map_or(key, |subject| &subject.name);
                let mut names = timetable.subjects.iter();
                exam.subject = names.position(|subject| fold(&subject.name) == fold(name));
            }
            subjects.push(match key {
                None => ExamSubject::Named,
                Some(key) => {
                    let same =
                        |subject: &&Subject| !key.is_empty() && fold(&subject.name) == fold(key);
                    let found = picked.or_else(|| live(data, target).find(same));
                    ExamSubject::Chosen(found.map(|subject| subject.id))
                }
            });
        }
        Plan {
            data,
            timetable,
            target,
            singles,
            subjects,
            count: choices.len(),
            is_too_large,
        }
    }

    fn exams(&self) -> Vec<(tabula_core::ics::ImportedExam, ExamSubject)> {
        let exams = self.timetable.exams.iter().cloned();
        exams.zip(self.subjects.iter().copied()).collect()
    }

    fn carry_out(
        &self,
        edit: &mut Editing,
        id: Id<Timetable>,
        seed: tabula_core::Uuid,
    ) -> Result<usize, EditError> {
        match self.target {
            Some(target) => add_calendar_exams(edit, target.id, &self.exams(), ids(seed)),
            None => add_imported_timetable(edit, id, &self.timetable, ids(seed)).map(|()| 0),
        }
    }

    /// Works on a copy; nothing is written.
    fn preview(&self, calendar: &Calendar) -> Result<CalendarPreview, CommandError> {
        let (id, seed) = (Id::new(new_id()?), new_id()?);
        let clock = HybridLogicalClock::new(1, Hlc::ZERO);
        let empty = Database::new(AppSettings::untouched());
        let data = if self.target.is_some() {
            self.data
        } else {
            &empty
        };
        let mut edit = Editing::new(data, &clock, calendar, 0);
        // One that is too large to store is not tried.
        let skipped = match self.is_too_large {
            true => 0,
            false => self.carry_out(&mut edit, id, seed).unwrap_or(0),
        };
        let done = edit.database();
        let keys: Vec<_> = match self.target {
            Some(_) => {
                let new = done.exams.iter().skip(data.exams.len());
                let new: BTreeMap<_, _> = new
                    .map(|exam| {
                        (
                            (exam.title.as_str(), exam.date, exam.start),
                            exam.subject_id,
                        )
                    })
                    .collect();
                let key = |exam: &tabula_core::ics::ImportedExam| {
                    let found = new.get(&(exam.title.as_str(), exam.date, exam.start));
                    found.copied().flatten().map(|id| id.to_string())
                };
                self.timetable.exams.iter().map(key).collect()
            }
            None => {
                let subjects = &self.timetable.subjects;
                let exams = self.timetable.exams.iter();
                exams
                    .map(|exam| exam.subject.map(|subject| subjects[subject].name.clone()))
                    .collect()
            }
        };
        let mut exam_subjects = vec![String::new(); self.count];
        for (single, key) in self.singles.iter().zip(keys) {
            exam_subjects[*single] = key.unwrap_or_default();
        }
        let conflicts = match Resolver::new(done, id, calendar) {
            Some(resolver) => {
                let all = resolver.template_conflicts().into_iter();
                all.flat_map(|conflict| conflict.lessons)
                    .collect::<BTreeSet<_>>()
                    .len()
            }
            None => 0,
        };
        let choice = |key: String, name: &str| CalendarSubjectChoice {
            key,
            name: name.to_owned(),
        };
        let choices = match self.target {
            Some(_) => live(self.data, self.target)
                .map(|subject| choice(subject.id.to_string(), &subject.name))
                .collect(),
            None => {
                let subjects = self.timetable.subjects.iter();
                subjects
                    .map(|subject| choice(subject.name.clone(), &subject.name))
                    .collect()
            }
        };
        let name = self
            .target
            .map_or(&self.timetable.name, |target| &target.name);
        Ok(CalendarPreview {
            name: name.clone(),
            is_new: self.target.is_none(),
            earlier: self
                .data
                .active_timetable()
                .filter(|_| self.target.is_none())
                .map(|active| active.name.clone()),
            lesson_count: number(self.timetable.lessons.len()),
            exam_count: number(self.timetable.exams.len()),
            already_there: number(skipped),
            conflicts: number(conflicts),
            is_too_large: self.is_too_large,
            subjects: subjects(&self.timetable),
            choices,
            exam_subjects,
        })
    }
}

fn live<'a>(data: &'a Database, of: Option<&Timetable>) -> impl Iterator<Item = &'a Subject> {
    let of = of.map(|timetable| timetable.id);
    let subjects = data.subjects.iter();
    subjects.filter(move |item| !item.meta.is_deleted && Some(item.timetable_id) == of)
}

/// A lesson that the file interrupts is several; here it is one line with its first and last date.
fn subjects(timetable: &ImportedTimetable) -> Vec<CalendarSubject> {
    let mut lines: Vec<BTreeMap<_, _>> = vec![BTreeMap::new(); timetable.subjects.len()];
    for lesson in &timetable.lessons {
        let key = (
            lesson.weekday,
            lesson.start,
            lesson.end,
            lesson.cycle_week,
            lesson.lesson_type.clone(),
            lesson.room.clone(),
        );
        let (start, end) = (lesson.range.start, lesson.range.end);
        let dates = lines[lesson.subject].entry(key).or_insert((start, end));
        *dates = (dates.0.min(start), dates.1.max(end));
    }
    let subjects = timetable.subjects.iter().zip(lines);
    subjects
        .map(|(subject, lines)| CalendarSubject {
            name: subject.name.clone(),
            color: subject.color.to_string(),
            times: lines
                .into_iter()
                .map(
                    |((weekday, start, end, cycle_week, kind, room), (from, to))| CalendarTime {
                        weekday: weekday.iso(),
                        start: start.to_string(),
                        end: end.to_string(),
                        cycle_week,
                        lesson_type: text(&kind),
                        room,
                        from: from.to_string(),
                        to: to.to_string(),
                    },
                )
                .collect(),
        })
        .collect()
}

/// The file with this ID and the choices, one for each of its single events.
fn chosen(
    state: &AppState,
    id: &str,
    choices: &[CalendarChoice],
) -> Result<(Arc<CalendarFile>, Vec<Chosen>), CommandError> {
    let file = state.picked_calendar(parse(id)?);
    let missing = || CommandError::new(ErrorCode::NotFound, "That calendar is not open any more.");
    let file = file.ok_or_else(missing)?;
    if choices.len() != file.singles.len() {
        return Err(invalid("One choice for each event."));
    }
    let read = |item: &CalendarChoice| {
        let choice = Choice::from_name(&item.choice).ok_or(invalid("Not a choice."))?;
        Ok((choice, item.subject.clone()))
    };
    let choices = choices
        .iter()
        .map(read)
        .collect::<Result<_, CommandError>>()?;
    Ok((file, choices))
}

/// Writes nothing.
pub fn preview_calendar(
    state: &AppState,
    id: &str,
    choices: &[CalendarChoice],
) -> Result<CalendarPreview, CommandError> {
    let (file, choices) = chosen(state, id, choices)?;
    Plan::new(&*state.data()?, &file, &choices).preview(&state.calendar())
}

/// One edit and one undo, whatever it holds, after a backup.
pub fn import_calendar(state: &AppState, id: &str, choices: &[CalendarChoice]) -> Answer {
    let (file, choices) = chosen(state, id, choices)?;
    let data = state.data()?;
    let plan = Plan::new(&data, &file, &choices);
    if plan.is_too_large || plan.timetable.lessons.is_empty() && plan.timetable.exams.is_empty() {
        return Err(invalid("The preview says that this cannot be imported."));
    }
    state.back_up_before_import()?;
    let (new, seed) = (Id::new(new_id()?), new_id()?);
    let change = |edit: &mut Editing| plan.carry_out(edit, new, seed).map(drop);
    let target = plan.target.map_or(new, |target| target.id);
    let answer = save_import(state, "calendar.import", target.uuid(), &change);
    if matches!(answer, Ok(EditAnswer::Saved(_))) {
        state.forget_calendar();
    }
    answer
}
