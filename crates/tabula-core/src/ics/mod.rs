// SPDX-License-Identifier: MIT OR Apache-2.0
//! Calendar files (iCalendar, RFC 5545) as the mobile apps read them: lessons of a new timetable, and apart from them the
//! events that take place once, with a suggestion which of them are exams.
//!
//! The imported timetable has exactly the lessons of the file in the period, nothing more and nothing less. Nothing here is
//! stored: [`mutations::import`](crate::mutations::import) does that.

mod expand;
mod pattern;
mod read;
mod singles;
mod vocabulary;
mod windows;

use std::collections::BTreeSet;
use std::fmt;

use crate::calendar::Calendar;
use crate::model::{
    Color, ExamKind, LessonField, LessonType, LocalDate, LocalDateRange, LocalTime, Rotation,
    TextValue, Weekday, closed_vocabulary,
};

// For feeds that are read again and again: they name their events themselves (`tabula-school`).
pub use expand::{Found, Titles, expand};
pub use read::{Event, File, Value, read as read_file};
pub use singles::{Choice, Single, exam_subject};

/// Largest file, in bytes.
pub const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_LINES: usize = 200_000;
/// Lessons on their dates.
const MAX_OCCURRENCES: usize = 20_000;
/// Dates computed for repetitions, so that thousands of long rules end.
const MAX_STEPS: usize = 1_000_000;
/// Of one timetable, as in a shared one.
const MAX_SUBJECTS: usize = 200;
const MAX_LESSONS: usize = 2_000;
const MAX_BREAKS: usize = 200;
const MAX_EXAMS: usize = 1_000;

closed_vocabulary! {
    /// Why nothing can be imported.
    ImportError {
        /// Over a limit of this module.
        TooLarge = "tooLarge",
        /// For example the web page of a sign-in form.
        NotACalendar = "notACalendar",
        /// Cut off or wrongly nested: part of the lessons would be missing.
        Damaged = "damaged",
        /// No event that could be a lesson or an exam.
        NoLessons = "noLessons",
    }
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::error::Error for ImportError {}

/// What the student should know; it does not stop the import. The numbers count events.
#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    /// Lessons outside these dates, or a repetition without an end, were left out.
    OnlyPeriod(LocalDateRange),
    /// Times in a zone that nobody knows were taken as they are.
    UnknownTimeZone,
    /// Times were converted from this zone to that of the timetable.
    ConvertedTimeZone(String),
    /// The repetition is neither daily nor weekly: only the first date was taken.
    UnsupportedRepeat(usize),
    /// Left out: they last all day.
    AllDay(usize),
    /// Left out: they end on another day.
    OverMidnight(usize),
    /// Left out: no name, start or length.
    Unreadable(usize),
}

/// One lesson of the file on one date, in the time of the timetable. Ordered as listed.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Occurrence {
    pub date: LocalDate,
    pub start: LocalTime,
    pub end: LocalTime,
    pub subject: String,
    pub lesson_type: Option<LessonType>,
    pub room: Option<String>,
}

/// A timetable that is not stored yet. Lessons and exams name subjects by their position.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedTimetable {
    pub name: String,
    pub enabled_days: BTreeSet<Weekday>,
    pub rotation: Rotation,
    /// The usual length of a lesson; the times are free.
    pub default_minutes: i64,
    pub fields: BTreeSet<LessonField>,
    pub subjects: Vec<ImportedSubject>,
    pub lessons: Vec<ImportedLesson>,
    /// Days without school.
    pub breaks: Vec<(String, LocalDateRange)>,
    pub exams: Vec<ImportedExam>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportedSubject {
    pub name: String,
    pub color: Color,
    pub color_name: TextValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportedLesson {
    pub subject: usize,
    pub weekday: Weekday,
    /// Of an A/B timetable; `None` = every week.
    pub cycle_week: Option<i64>,
    pub start: LocalTime,
    pub end: LocalTime,
    pub range: LocalDateRange,
    pub room: Option<String>,
    pub lesson_type: Option<LessonType>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportedExam {
    pub title: String,
    pub kind: ExamKind,
    pub subject: Option<usize>,
    pub date: LocalDate,
    pub start: Option<LocalTime>,
    pub end: Option<LocalTime>,
    pub room: Option<String>,
}

/// What reading needs besides the file.
pub struct Options<'a> {
    /// The zone that the times of the timetable are in.
    pub calendar: &'a Calendar,
    /// The rules of a zone by its exact IANA name, upper and lower case included.
    pub zones: &'a dyn Fn(&str) -> Option<Calendar>,
    pub today: LocalDate,
    /// Of the interface, for one-letter lesson types such as "(P)".
    pub languages: &'a [&'a str],
    /// The name of the timetable when the file has none.
    pub name: &'a str,
    /// The name of a day without lessons, "No school".
    pub break_name: &'a str,
}

/// A calendar file that was read.
#[derive(Clone, Debug)]
pub struct CalendarFile {
    /// Every event with a time as a lesson.
    timetable: ImportedTimetable,
    occurrences: Vec<Occurrence>,
    break_name: String,
    pub notices: Vec<Notice>,
    /// Events that take place once, and everything that may be an exam; by date, those without a time first. Those with a
    /// time are among the lessons too.
    pub singles: Vec<Single>,
}

/// The dates that are imported: three years, from one year before `today`. A rule without an end needs a last date.
pub fn period(today: LocalDate) -> LocalDateRange {
    LocalDateRange {
        start: today.add_days(-365),
        end: today.add_days(730),
    }
}

/// Reads untrusted bytes. Ends in bounded time and never panics.
pub fn read(bytes: &[u8], options: &Options) -> Result<CalendarFile, ImportError> {
    let file = read_file(bytes)?;
    let name = file.name.as_deref().map(crate::text_fold::clean_line);
    let name = name.filter(|name| !name.is_empty());
    let name = name.unwrap_or_else(|| crate::text_fold::clean_line(options.name));
    let found = expand(&file, options, Titles::new(), true)?;
    // A file with nothing but days of exams is a timetable without lessons.
    if found.occurrences.is_empty() && found.exam_days.is_empty() {
        return Err(ImportError::NoLessons);
    }
    let occurrences: Vec<_> = found.occurrences.into_iter().collect();
    let break_name = crate::text_fold::clean_line(options.break_name);
    let timetable = pattern::timetable(&occurrences, &name, &break_name);
    check(&timetable)?;
    Ok(CalendarFile {
        singles: singles::singles(&occurrences, &found.exam_kinds, found.exam_days),
        notices: found.notices,
        timetable,
        occurrences,
        break_name,
    })
}

fn check(timetable: &ImportedTimetable) -> Result<(), ImportError> {
    let fits = timetable.subjects.len() <= MAX_SUBJECTS
        && timetable.lessons.len() <= MAX_LESSONS
        && timetable.exams.len() <= MAX_EXAMS;
    fits.then_some(()).ok_or(ImportError::TooLarge)
}
