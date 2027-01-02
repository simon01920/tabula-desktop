// SPDX-License-Identifier: MIT OR Apache-2.0
//! Events that take place once: listed apart from the weekly lessons, each with a suggestion. The student chooses, so nothing
//! becomes an exam unseen.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    CalendarFile, ImportError, ImportedExam, ImportedTimetable, Occurrence, check, pattern,
};
use crate::model::{ExamKind, LessonType, LocalDate, LocalTime, Weekday, closed_vocabulary};
use crate::text_fold::{characters, fold, parts};

closed_vocabulary! {
    /// What the student does with one event.
    Choice {
        Exam = "exam",
        /// A lesson on that date alone.
        Lesson = "lesson",
        LeaveOut = "leaveOut",
    }
}

/// An event that is no weekly lesson, or whose name or category says exam.
#[derive(Clone, Debug, PartialEq)]
pub struct Single {
    pub date: LocalDate,
    /// `None` for a day without a time.
    pub start: Option<LocalTime>,
    pub end: Option<LocalTime>,
    /// Without the words for the kind of lesson.
    pub title: String,
    pub lesson_type: Option<LessonType>,
    pub room: Option<String>,
    /// The kind that the event names.
    pub exam_kind: Option<ExamKind>,
    /// An exam when it names one and its event has at most two dates: a weekly "Test Driven Development" stays a lesson.
    pub suggestion: Choice,
}

impl Single {
    /// A day without a time can be no lesson.
    pub fn choices(&self) -> &'static [Choice] {
        match self.start {
            Some(_) => Choice::ALL,
            None => &[Choice::Exam, Choice::LeaveOut],
        }
    }

    fn occurrence(&self) -> Option<Occurrence> {
        Some(Occurrence {
            date: self.date,
            start: self.start?,
            end: self.end?,
            subject: self.title.clone(),
            lesson_type: self.lesson_type.clone(),
            room: self.room.clone(),
        })
    }
}

/// The same weekday at the same times, whatever the date.
fn slot(item: &Occurrence) -> (Weekday, Occurrence) {
    let any_date = Occurrence {
        date: LocalDate::MIN,
        ..item.clone()
    };
    (item.date.weekday(), any_date)
}

pub(super) fn singles(
    occurrences: &[Occurrence],
    exam_kinds: &BTreeMap<Occurrence, (ExamKind, usize)>,
    exam_days: Vec<Single>,
) -> Vec<Single> {
    let mut counts: BTreeMap<_, usize> = BTreeMap::new();
    for item in occurrences {
        *counts.entry(slot(item)).or_default() += 1;
    }
    let mut seen = BTreeSet::new();
    let mut singles = exam_days;
    singles.retain(|day| {
        let (title, room) = (day.title.clone(), day.room.clone());
        seen.insert((day.date, title, day.lesson_type.clone(), room))
    });
    for item in occurrences {
        let exam = exam_kinds.get(item);
        if exam.is_none() && counts[&slot(item)] != 1 {
            continue;
        }
        let is_exam = exam.is_some_and(|(_, dates)| *dates <= 2);
        singles.push(Single {
            date: item.date,
            start: Some(item.start),
            end: Some(item.end),
            title: item.subject.clone(),
            lesson_type: item.lesson_type.clone(),
            room: item.room.clone(),
            exam_kind: exam.map(|(kind, _)| kind.clone()),
            suggestion: if is_exam {
                Choice::Exam
            } else {
                Choice::Lesson
            },
        });
    }
    singles.sort_by(|a, b| {
        let key = |item: &Single| (item.date, item.start, item.end);
        let text = |item: &Single| {
            let kind = item.lesson_type.clone();
            (item.title.clone(), kind, item.room.clone())
        };
        key(a).cmp(&key(b)).then_with(|| text(a).cmp(&text(b)))
    });
    singles
}

impl CalendarFile {
    /// Every event with a time as a lesson.
    pub fn timetable(&self) -> &ImportedTimetable {
        &self.timetable
    }

    /// The suggestions, one for each of [`CalendarFile::singles`].
    pub fn suggestions(&self) -> Vec<Choice> {
        self.singles
            .iter()
            .map(|single| single.suggestion)
            .collect()
    }

    /// The timetable with a choice for each event of [`CalendarFile::singles`]. A missing one is the suggestion; one that the
    /// event does not offer leaves it out.
    pub fn choose(&self, choices: &[Choice]) -> Result<ImportedTimetable, ImportError> {
        let chosen = self.draft(choices);
        if chosen.lessons.is_empty() && chosen.exams.is_empty() {
            return Err(ImportError::NoLessons);
        }
        check(&chosen)?;
        Ok(chosen)
    }

    /// [`CalendarFile::choose`] before its checks, to count what cannot be imported. The exams stand in the order of the
    /// events that were chosen as one.
    pub fn draft(&self, choices: &[Choice]) -> ImportedTimetable {
        let (mut removed, mut exams) = (BTreeSet::new(), Vec::new());
        for (index, single) in self.singles.iter().enumerate() {
            let wanted = *choices.get(index).unwrap_or(&single.suggestion);
            let is_offered = single.choices().contains(&wanted);
            let choice = if is_offered { wanted } else { Choice::LeaveOut };
            if choice != Choice::Lesson {
                removed.extend(single.occurrence());
            }
            if choice == Choice::Exam {
                exams.push(single);
            }
        }
        let mut result = if removed.is_empty() {
            self.timetable.clone()
        } else {
            let kept = self
                .occurrences
                .iter()
                .filter(|item| !removed.contains(item));
            let kept: Vec<_> = kept.cloned().collect();
            let timetable = pattern::timetable(&kept, &self.timetable.name, &self.break_name);
            ImportedTimetable {
                default_minutes: if kept.is_empty() {
                    self.timetable.default_minutes
                } else {
                    timetable.default_minutes
                },
                ..timetable
            }
        };
        let names: Vec<_> = result
            .subjects
            .iter()
            .map(|subject| words(&subject.name))
            .collect();
        let exam = |single: &Single| ImportedExam {
            title: single.title.clone(),
            kind: single.exam_kind.clone().unwrap_or(ExamKind::Written),
            subject: subject_of(&single.title, &names),
            date: single.date,
            start: single.start,
            end: single.end,
            room: single.room.clone(),
        };
        result.exams = exams.into_iter().map(exam).collect();
        result
    }
}

fn words(text: &str) -> Vec<String> {
    let is_separator = |character: char| !character.is_alphabetic() && !character.is_numeric();
    let folded = fold(text);
    parts(&folded, is_separator)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// The position of the subject that the title of an exam names: its words follow each other in the title. A name of at most
/// two letters must be the whole title. Of several the one with the most words; of two alike none, because an exam never
/// guesses. Without any, the words may differ in their endings ("Zápočet z fyziky" names "Fyzika"), when one subject alone fits.
///
/// shortcut: Japanese and Chinese titles have no spaces, so only a title that is exactly the name fits; upgrade with a word
/// segmenter if such calendars turn up.
pub fn exam_subject<'n>(title: &str, names: impl IntoIterator<Item = &'n str>) -> Option<usize> {
    let names: Vec<_> = names.into_iter().map(words).collect();
    subject_of(title, &names)
}

fn subject_of(title: &str, names: &[Vec<String>]) -> Option<usize> {
    let title = words(title);
    let length = |name: &[String]| characters(&name.concat()).len();
    let fits = |name: &[String], is_same: fn(&str, &str) -> bool| {
        let mut places = title.windows(name.len().max(1));
        places.any(|place| place.iter().zip(name).all(|(a, b)| is_same(a, b)))
    };
    let named = names
        .iter()
        .enumerate()
        .filter(|(_, name)| !name.is_empty());
    let found: Vec<_> = named
        .clone()
        .filter(|(_, name)| match length(name) {
            ..=2 => **name == title,
            _ => fits(name, |a, b| a == b),
        })
        .collect();
    let only = |mut list: Box<dyn Iterator<Item = usize> + '_>| {
        let first = list.next()?;
        list.next().is_none().then_some(first)
    };
    if let Some(most) = found.iter().map(|(_, name)| name.len()).max() {
        let longest = found.iter().filter(|(_, name)| name.len() == most);
        return only(Box::new(longest.map(|(index, _)| *index)));
    }
    let alike = named.filter(|(_, name)| length(name) > 2 && fits(name, is_stem));
    only(Box::new(alike.map(|(index, _)| index)))
}

/// Equal, or after at least four equal letters the subject ends as a name does and the title as another case does, in Slovak
/// and Czech.
fn is_stem(title: &str, subject: &str) -> bool {
    const SUBJECT: [&str; 7] = ["", "a", "o", "e", "y", "ia", "ie"];
    const TITLE: [&str; 15] = [
        "a", "e", "i", "o", "u", "y", "ou", "om", "ej", "ov", "ie", "ii", "iu", "ami", "ach",
    ];
    if title == subject {
        return true;
    }
    let (a, b) = (characters(title), characters(subject));
    let common = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    common >= 4
        && SUBJECT.contains(&&*b[common..].concat())
        && TITLE.contains(&&*a[common..].concat())
}
