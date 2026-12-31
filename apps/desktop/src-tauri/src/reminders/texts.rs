// SPDX-License-Identifier: AGPL-3.0-only
//! What a reminder says, in the words of the mobile app.
//!
//! `texts.json` holds its texts unchanged, in the form of `src/lib/i18n/mobile.json`, and our own under
//! `desktop.`, those of the tray included. The interface has its own copy of the catalogue without the reminder texts.

use std::sync::LazyLock;

use tabula_core::reminders::{ReminderText, Text, TextArg};
use tabula_core::{HourCycle, Json, LocalDate, LocalTime};

#[cfg_attr(not(windows), allow(dead_code, reason = "read from Windows only"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    English,
    Slovak,
}

/// How this computer writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    // shortcut: the language of the system. The interface keeps its own choice in the web view, where Rust cannot read
    // it; use that one when it is stored on this side.
    pub language: Language,
    pub is_24_hours: bool,
}

impl Style {
    pub const ENGLISH: Style = Style {
        language: Language::English,
        is_24_hours: true,
    };

    /// The choice in the settings goes before that of the system.
    pub fn with(self, hour_cycle: &HourCycle) -> Self {
        let is_24_hours = match hour_cycle {
            HourCycle::H12 => false,
            HourCycle::H24 => true,
            _ => self.is_24_hours,
        };
        Style {
            is_24_hours,
            ..self
        }
    }
}

/// Longer lines are cut: the system refuses a toast of more than about 5 kB, and shows two lines of a title.
const LONGEST: usize = 200;

static TEXTS: LazyLock<Json> = LazyLock::new(|| {
    Json::parse(include_bytes!("texts.json")).expect("the tests read the built-in texts")
});

fn plural(language: Language, number: i64) -> &'static str {
    match (language, number) {
        (_, 1) => "one",
        (Language::Slovak, 2..=4) => "few",
        _ => "other",
    }
}

/// "17:00", "5:00 PM".
fn time(style: Style, time: LocalTime) -> String {
    let (hour, minute) = (time.minute_of_day() / 60, time.minute_of_day() % 60);
    if style.is_24_hours {
        return format!("{hour:02}:{minute:02}");
    }
    let half = if hour < 12 { "AM" } else { "PM" };
    format!("{}:{minute:02} {half}", (hour + 11) % 12 + 1)
}

/// "Thu, 15 Oct", "št 15. 10.", as the interface writes them.
fn date(language: Language, date: LocalDate) -> String {
    const DAYS: [[&str; 7]; 2] = [
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        ["po", "ut", "st", "št", "pi", "so", "ne"],
    ];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let weekday = date.weekday().iso() as usize - 1;
    let month = date.month();
    match language {
        Language::English => {
            let month = MONTHS[usize::from(month) - 1];
            format!("{}, {} {month}", DAYS[0][weekday], date.day())
        }
        Language::Slovak => format!("{} {}. {month}.", DAYS[1][weekday], date.day()),
    }
}

/// `None` for a key that is not in the catalogue.
fn translate(style: Style, text: &Text) -> Option<String> {
    let entry = match TEXTS.get(&text.key)? {
        Json::Object(entry) => entry,
        _ => return None,
    };
    let language = match style.language {
        Language::English => "en",
        Language::Slovak => "sk",
    };
    let form = match entry.get(language)? {
        Json::String(form) => form,
        forms => {
            let number = match text.args.first() {
                Some(TextArg::Integer(number)) => *number,
                _ => 0,
            };
            let form = forms.get(plural(style.language, number));
            match form.or_else(|| forms.get("other"))? {
                Json::String(form) => form,
                _ => return None,
            }
        }
    };
    let args = text.args.iter().map(|arg| match arg {
        TextArg::String(text) => text.clone(),
        TextArg::Integer(number) => number.to_string(),
        TextArg::Date(day) => date(style.language, *day),
        TextArg::Time(at) => time(style, *at),
    });
    Some(fill(form, &args.collect::<Vec<_>>()))
}

/// Puts the arguments in: `%@` and `%lld` take the next one, `%2$@` the second. The student's text is never searched
/// for placeholders.
fn fill(form: &str, args: &[String]) -> String {
    let (mut out, mut rest, mut next) = (String::new(), form, 0);
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let (place, kind) = match after[digits..].strip_prefix('$') {
            Some(kind) => (after[..digits].parse::<usize>().ok(), kind),
            None => (None, after),
        };
        let Some(tail) = kind.strip_prefix('@').or(kind.strip_prefix("lld")) else {
            out.push('%');
            rest = after;
            continue;
        };
        let index = place.map_or(next, |place| place.saturating_sub(1));
        next += 1;
        out.push_str(args.get(index).map_or("", String::as_str));
        rest = tail;
    }
    out + rest
}

fn cut(text: String) -> String {
    match text.char_indices().nth(LONGEST) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text,
    }
}

/// The lines of a reminder: title, room if there is one, and what is due when.
pub fn lines(style: Style, text: &ReminderText) -> Vec<String> {
    let all = [Some(&text.title), text.subtitle.as_ref(), Some(&text.body)];
    let all = all.into_iter().flatten();
    all.filter_map(|text| translate(style, text))
        .map(cut)
        .collect()
}

/// One of our own texts.
pub fn own(style: Style, key: &str, args: Vec<TextArg>) -> Vec<String> {
    let text = Text {
        key: key.to_owned(),
        args,
    };
    translate(style, &text).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOVAK: Style = Style {
        language: Language::Slovak,
        is_24_hours: true,
    };

    fn text(key: &str, args: Vec<TextArg>) -> Text {
        Text {
            key: key.to_owned(),
            args,
        }
    }

    #[test]
    fn plural_date_and_time() {
        let day: LocalDate = "2026-10-15".parse().expect("date");
        let at: LocalTime = "17:05".parse().expect("time");
        let due = |days| {
            let args = vec![
                TextArg::Integer(days),
                TextArg::Date(day),
                TextArg::Time(at),
            ];
            text("reminder.task.dueInDaysAt", args)
        };
        let twelve = Style {
            is_24_hours: false,
            ..Style::ENGLISH
        };
        let cases = [
            (Style::ENGLISH, 1, "Due in 1 day, on Thu, 15 Oct at 17:05"),
            (twelve, 5, "Due in 5 days, on Thu, 15 Oct at 5:05 PM"),
            (SLOVAK, 1, "Termín o 1 deň (št 15. 10. o 17:05)"),
            (SLOVAK, 3, "Termín o 3 dni (št 15. 10. o 17:05)"),
            (SLOVAK, 5, "Termín o 5 dní (št 15. 10. o 17:05)"),
        ];
        for (style, days, expected) in cases {
            assert_eq!(translate(style, &due(days)).as_deref(), Some(expected));
        }
        let clock = |text: &str| time(twelve, text.parse().expect("time"));
        assert_eq!([clock("00:00"), clock("12:30")], ["12:00 AM", "12:30 PM"]);
    }

    #[test]
    fn the_students_text_is_left_alone_and_long_ones_are_cut() {
        let title = |title: &str| {
            let args = vec![TextArg::String(title.to_owned())];
            translate(Style::ENGLISH, &text("reminder.exam.title", args)).expect("text")
        };
        assert_eq!(title("100 %@ %1$lld 5%"), "Exam: 100 %@ %1$lld 5%");
        assert_eq!(cut("č".repeat(500)).chars().count(), LONGEST + 1);
    }

    #[test]
    fn every_text_is_there_in_both_languages() {
        let days = ["inDays", "today", "tomorrow"];
        let mut keys: Vec<String> = ["exam", "lesson"]
            .iter()
            .flat_map(|kind| days.map(|day| format!("reminder.{kind}.{day}At")))
            .collect();
        keys.extend(days.map(|day| format!("reminder.exam.{day}")));
        keys.extend(days.map(|day| format!("reminder.study.{day}")));
        keys.extend(days.map(|day| format!("reminder.packTonight.{day}")));
        for day in ["dueInDays", "dueToday", "dueTomorrow"] {
            keys.extend(["", "At"].map(|at| format!("reminder.task.{day}{at}")));
        }
        let titles = ["task", "exam", "lesson", "followUp", "packTonight"];
        keys.extend(titles.map(|kind| format!("reminder.{kind}.title")));
        keys.extend(
            [
                "reminder.room",
                "desktop.reminder.on",
                "desktop.reminder.last",
            ]
            .map(str::to_owned),
        );
        let tray = [
            "now",
            "break",
            "next",
            "nextOn",
            "room",
            "open",
            "today",
            "timetable",
            "tasks",
            "tasksCount",
            "homework",
            "check",
            "restart",
            "quit",
            "stays",
            "staysHow",
        ];
        keys.extend(tray.map(|key| format!("desktop.tray.{key}")));
        for key in &keys {
            for style in [Style::ENGLISH, SLOVAK] {
                assert!(translate(style, &text(key, vec![])).is_some(), "{key}");
            }
        }
        let Json::Object(texts) = &*TEXTS else {
            panic!("an object")
        };
        assert_eq!(texts.len(), keys.len(), "no unused text");
    }
}
