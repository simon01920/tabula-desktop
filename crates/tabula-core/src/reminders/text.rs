// SPDX-License-Identifier: MIT OR Apache-2.0
//! The texts of reminders, as keys and arguments for the translations of the app.

use super::{list, object};
use crate::json::{Json, JsonCodec};
use crate::model::{LocalDate, LocalTime};
use crate::schedule::is_space;

/// A translation key with its arguments, in the order the translation expects.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub key: String,
    pub args: Vec<TextArg>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextArg {
    /// The user's own text.
    String(String),
    /// Decides the plural form.
    Integer(i64),
    Date(LocalDate),
    Time(LocalTime),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReminderText {
    pub title: Text,
    /// The room.
    pub subtitle: Option<Text>,
    /// Says "today" or "tomorrow" as seen from the day the reminder is shown.
    pub body: Text,
}

impl Text {
    fn new(key: impl Into<String>, args: Vec<TextArg>) -> Self {
        Text {
            key: key.into(),
            args,
        }
    }

    fn to_json(&self) -> Json {
        let arg = |arg: &TextArg| {
            let (kind, value) = match arg {
                TextArg::String(text) => ("string", text.to_json()),
                TextArg::Integer(number) => ("integer", number.to_json()),
                TextArg::Date(date) => ("date", date.to_json()),
                TextArg::Time(time) => ("time", time.to_json()),
            };
            Json::Object(object([("kind", Json::from(kind)), ("value", value)]))
        };
        let args = list(&self.args, arg);
        Json::Object(object([("key", self.key.to_json()), ("args", args)]))
    }
}

impl ReminderText {
    pub(super) fn to_json(&self) -> Json {
        let mut json = object([
            ("title", self.title.to_json()),
            ("body", self.body.to_json()),
        ]);
        if let Some(subtitle) = &self.subtitle {
            json.insert("subtitle".to_owned(), subtitle.to_json());
        }
        Json::Object(json)
    }
}

/// What a reminder says, before the day it is shown is known.
pub(super) enum Subject {
    Task {
        title: String,
        date: LocalDate,
        /// Only revision sessions have one.
        start: Option<LocalTime>,
        time: Option<LocalTime>,
    },
    Exam {
        title: String,
        date: LocalDate,
        time: Option<LocalTime>,
        room: Option<String>,
    },
    Lesson {
        subject: String,
        date: LocalDate,
        time: LocalTime,
        room: Option<String>,
    },
    /// Names a subject and a number, never the things themselves: others can read a lock screen.
    PackBag {
        date: LocalDate,
        items: i64,
        first_subject: String,
    },
}

impl Subject {
    /// The text on the day `shown`.
    pub fn text(&self, shown: LocalDate, is_follow_up: bool) -> ReminderText {
        let title = |key: &str, title: &String| {
            let key = if is_follow_up {
                "reminder.followUp.title"
            } else {
                key
            };
            Text::new(key, vec![TextArg::String(title.clone())])
        };
        let (title, room, body) = match self {
            Subject::Task {
                title: name,
                date,
                start,
                time,
            } => {
                let body = match (start, time) {
                    (Some(start), Some(end)) => {
                        let day = day_word(shown, *date);
                        let mut args = vec![TextArg::Time(*start), TextArg::Time(*end)];
                        if day == "inDays" {
                            args.insert(0, TextArg::Date(*date));
                        }
                        Text::new(format!("reminder.study.{day}"), args)
                    }
                    _ => dated("reminder.task.", shown, *date, *time),
                };
                (title("reminder.task.title", name), &None, body)
            }
            Subject::Exam {
                title: name,
                date,
                time,
                room,
            } => {
                let body = dated("reminder.exam.", shown, *date, *time);
                (title("reminder.exam.title", name), room, body)
            }
            Subject::Lesson {
                subject,
                date,
                time,
                room,
            } => {
                let body = dated("reminder.lesson.", shown, *date, Some(*time));
                (title("reminder.lesson.title", subject), room, body)
            }
            Subject::PackBag {
                date,
                items,
                first_subject,
            } => {
                let day = day_word(shown, *date);
                let mut args = vec![
                    TextArg::Integer(*items),
                    TextArg::String(first_subject.clone()),
                ];
                if day == "inDays" {
                    args.push(TextArg::Date(*date));
                }
                let title = Text::new("reminder.packTonight.title", Vec::new());
                let body = Text::new(format!("reminder.packTonight.{day}"), args);
                (title, &None, body)
            }
        };
        let room = room.as_deref().map(|room| room.trim_matches(is_space));
        ReminderText {
            title,
            subtitle: room
                .filter(|room| !room.is_empty())
                .map(|room| Text::new("reminder.room", vec![TextArg::String(room.to_owned())])),
            body,
        }
    }
}

fn day_word(shown: LocalDate, date: LocalDate) -> &'static str {
    match shown.days_until(date) {
        ..=0 => "today",
        1 => "tomorrow",
        _ => "inDays",
    }
}

/// `<prefix>today`, `tomorrow` or `inDays` (with days and date), and `At` with the time if there is one. Task keys read
/// `dueToday` and so on.
fn dated(prefix: &str, shown: LocalDate, date: LocalDate, time: Option<LocalTime>) -> Text {
    let day = match (prefix, day_word(shown, date)) {
        ("reminder.task.", "today") => "dueToday",
        ("reminder.task.", "tomorrow") => "dueTomorrow",
        ("reminder.task.", _) => "dueInDays",
        (_, day) => day,
    };
    let mut args = Vec::new();
    if shown.days_until(date) > 1 {
        args.push(TextArg::Integer(shown.days_until(date)));
        args.push(TextArg::Date(date));
    }
    args.extend(time.map(TextArg::Time));
    let at = if time.is_some() { "At" } else { "" };
    Text::new(format!("{prefix}{day}{at}"), args)
}
