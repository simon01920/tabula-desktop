// SPDX-License-Identifier: MIT OR Apache-2.0
//! Named values. Open vocabularies keep values of newer app versions in `Unknown`; closed ones reject them.

use std::cmp::Ordering;

use crate::json::{DecodeError, Json, JsonCodec};

macro_rules! open_vocabulary {
    ($($(#[$meta:meta])* $name:ident { $($variant:ident = $text:literal),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug)]
        pub enum $name {
            $($variant,)*
            /// A value of a newer app version, kept unchanged.
            Unknown(String),
        }

        impl $name {
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $text,)*
                    Self::Unknown(text) => text,
                }
            }
        }

        impl From<&str> for $name {
            fn from(text: &str) -> Self {
                match text {
                    $($text => Self::$variant,)*
                    other => Self::Unknown(other.to_owned()),
                }
            }
        }

        // Compared by text: sets of these values are written in that order.
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.as_str() == other.as_str()
            }
        }
        impl Eq for $name {}
        impl PartialOrd for $name {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for $name {
            fn cmp(&self, other: &Self) -> Ordering {
                self.as_str().cmp(other.as_str())
            }
        }

        impl JsonCodec for $name {
            fn to_json(&self) -> Json {
                Json::from(self.as_str())
            }
            fn from_json(json: &Json) -> Result<Self, DecodeError> {
                json.as_str().map(Self::from).ok_or_else(|| DecodeError::expected("a string", json))
            }
        }
    )*};
}

#[doc(hidden)]
#[macro_export]
macro_rules! closed_vocabulary {
    ($($(#[$meta:meta])* $name:ident { $($(#[$variant_meta:meta])* $variant:ident = $text:literal),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($(#[$variant_meta])* $variant),* }

        impl $name {
            pub const ALL: &'static [$name] = &[$(Self::$variant),*];

            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),* }
            }

            pub fn from_name(text: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|value| value.as_str() == text)
            }
        }

        impl $crate::json::JsonCodec for $name {
            fn to_json(&self) -> $crate::json::Json {
                $crate::json::Json::from(self.as_str())
            }
            fn from_json(json: &$crate::json::Json) -> Result<Self, $crate::json::DecodeError> {
                let text = json.as_str().ok_or_else(|| $crate::json::DecodeError::expected("a string", json))?;
                Self::from_name(text).ok_or_else(|| $crate::json::DecodeError::invalid("unknown value"))
            }
        }
    )*};
}
pub(crate) use closed_vocabulary;

open_vocabulary! {
    LessonType { Lecture = "lecture", Seminar = "seminar", Lab = "lab", Tutorial = "tutorial" }
    /// The optional lesson fields a timetable can show.
    LessonField {
        Room = "room", Building = "building", Teacher = "teacher", LessonType = "lessonType", Notes = "notes",
        BringList = "bringList",
    }
    TimetableView { Grid = "grid", TimeBlocks = "timeBlocks", Day = "day", Tiles = "tiles", Agenda = "agenda" }
    PeriodKind { Lesson = "lesson", Break = "break", Lunch = "lunch" }
    BreakKind { Holiday = "holiday", Vacation = "vacation", ExamPeriod = "examPeriod", NoSchool = "noSchool" }
    /// `Study` is a revision session for an exam.
    TaskKind { Homework = "homework", Assignment = "assignment", Todo = "todo", Study = "study" }
    ExamKind {
        Written = "written", Oral = "oral", Test = "test", Quiz = "quiz", Practical = "practical",
        Midterm = "midterm", Final = "final",
    }
    AttachmentKind { Photo = "photo", File = "file", Link = "link", VoiceNote = "voiceNote" }
    ReminderTarget {
        Homework = "homework", Assignment = "assignment", Exam = "exam", Lesson = "lesson",
        PackTonight = "packTonight", Todo = "todo",
    }
    RepeatFrequency { Daily = "daily", Weekly = "weekly", Monthly = "monthly" }
    PalettePack { Classic = "classic", Ocean = "ocean", Sunset = "sunset", Pastel = "pastel" }
    Density { Compact = "compact", Comfortable = "comfortable" }
    /// The school type.
    Profile { Elementary = "elementary", Secondary = "secondary", University = "university", Other = "other" }
    HourCycle { Auto = "auto", H12 = "h12", H24 = "h24" }
    GridLayout { DaysAsRows = "daysAsRows", PeriodsAsRows = "periodsAsRows" }
    Appearance { Auto = "auto", Light = "light", Dark = "dark" }
    DeliveryTier { Standard = "standard", TimeSensitive = "timeSensitive", Alarm = "alarm" }
    /// How A/B weeks cross a year with 53 ISO weeks.
    WeekParityPolicy { Strict = "strict", Continuous = "continuous" }
    AbsenceMode { PerCourse = "perCourse", Overall = "overall" }
}

closed_vocabulary! {
    TaskPriority { Low = "low", Normal = "normal", High = "high", Urgent = "urgent" }
    RuleOrigin { Preset = "preset", User = "user" }
    /// The record types of the mobile apps; the names are used in sync and in backups.
    EntityType {
        Timetable = "timetable", Subject = "subject", BellSchedule = "bellSchedule", Lesson = "lesson", Term = "term",
        CalendarBreak = "calendarBreak", ScheduleOverride = "scheduleOverride", Task = "task", Exam = "exam",
        ReminderRule = "reminderRule", Settings = "settings", Absence = "absence", Grade = "grade",
    }
}

impl EntityType {
    /// The key of these records in the database document.
    pub const fn root_key(self) -> &'static str {
        match self {
            Self::Timetable => "timetables",
            Self::Subject => "subjects",
            Self::BellSchedule => "bellSchedules",
            Self::Lesson => "lessons",
            Self::Term => "terms",
            Self::CalendarBreak => "breaks",
            Self::ScheduleOverride => "overrides",
            Self::Task => "tasks",
            Self::Exam => "exams",
            Self::ReminderRule => "reminderRules",
            Self::Settings => "settings",
            Self::Absence => "absences",
            Self::Grade => "grades",
        }
    }

    pub fn from_root_key(key: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|entity| entity.root_key() == key)
    }

    /// Fields that hold child records, merged one by one instead of as a whole.
    pub const fn child_collections(self) -> &'static [&'static str] {
        match self {
            Self::Task => &["attachments", "subtasks"],
            _ => &[],
        }
    }
}
