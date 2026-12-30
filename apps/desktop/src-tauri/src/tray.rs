// SPDX-License-Identifier: AGPL-3.0-only
//! The tray icon: a tooltip that names the next lesson and a native menu. Created from Rust, so the web view needs no
//! permission for it.

use std::thread;
use std::time::Duration;

use tabula_core::LocalDate;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{App, AppHandle, Manager, Wry};

use crate::commands::{LessonView, Today, TodayState, today_view};
use crate::state::AppState;

/// The longest sleep between two looks at the clock. A sleeping computer, a changed clock and a changed time zone are
/// seen at most this late (see `AppState::calendar` for the zone): the desktop event loop reports no resume, so none is waited for.
const TICK: Duration = Duration::from_secs(5);

/// The single place to switch the tray off, when there is a setting for it.
pub fn is_enabled() -> bool {
    true
}

#[derive(Debug, PartialEq, Eq)]
pub struct Text {
    pub tooltip: String,
    pub now: String,
    pub next: String,
}

// shortcut: English only; take these from the text framework once it exists.
pub fn text(today: &Today) -> Text {
    let place = |lesson: &LessonView| {
        let room = lesson.room.as_deref();
        room.map_or_else(String::new, |room| format!(" · {room}"))
    };
    let now = match (&today.current, today.state) {
        (Some(lesson), _) => format!(
            "Now: {} until {}{}",
            lesson.subject.name,
            lesson.end_time,
            place(lesson)
        ),
        (None, TodayState::NoTimetable) => "No timetable".to_owned(),
        (None, TodayState::BeforeSchool) => "School has not started".to_owned(),
        (None, TodayState::Break) => "Break or free period".to_owned(),
        (None, TodayState::AfterSchool) => "School is over for today".to_owned(),
        (None, TodayState::Holiday) => today
            .holiday_name
            .clone()
            .unwrap_or_else(|| "Holiday".to_owned()),
        (None, TodayState::DayOff | TodayState::InLesson) => "No lessons today".to_owned(),
    };
    let next = match &today.next {
        Some(lesson) => {
            let day = if lesson.date == today.date {
                String::new()
            } else {
                format!("{} ", day_name(&lesson.date))
            };
            format!(
                "Next: {}, {day}{}{}",
                lesson.subject.name,
                lesson.start_time,
                place(lesson)
            )
        }
        None => "No next lesson".to_owned(),
    };
    let tooltip = tooltip(&next);
    Text { tooltip, now, next }
}

/// Windows holds 127 UTF-16 units and the end mark; a character is never cut in half.
fn tooltip(text: &str) -> String {
    let mut units = 0;
    text.chars()
        .take_while(|character| {
            units += character.len_utf16();
            units <= 127
        })
        .collect()
}

/// In a menu `&` marks the letter of a shortcut; doubled it is itself.
fn menu_label(text: &str) -> String {
    text.replace('&', "&&")
}

/// "Mon 2 Nov".
fn day_name(date: &str) -> String {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let Ok(date) = date.parse::<LocalDate>() else {
        return date.to_owned();
    };
    let day = DAYS[date.weekday().iso() as usize - 1];
    let month = MONTHS[usize::from(date.month()) - 1];
    format!("{day} {} {month}", date.day())
}

/// How long to sleep: to the next lesson boundary, at most [`TICK`].
fn wait(today: &Today) -> Duration {
    let boundary = [today.remaining_ms, today.until_next_ms]
        .into_iter()
        .flatten()
        .min();
    let millis = boundary.and_then(|millis| u64::try_from(millis).ok());
    millis.map_or(TICK, |millis| {
        Duration::from_millis(millis.max(1)).min(TICK)
    })
}

struct Items {
    icon: TrayIcon,
    now: MenuItem<Wry>,
    next: MenuItem<Wry>,
}

impl Items {
    fn show(&self, text: &Text) -> tauri::Result<()> {
        self.now.set_text(menu_label(&text.now))?;
        self.next.set_text(menu_label(&text.next))?;
        self.icon.set_tooltip(Some(&text.tooltip))?;
        if cfg!(debug_assertions) {
            eprintln!("tray: tooltip={:?} now={:?}", text.tooltip, text.now);
        }
        Ok(())
    }
}

pub fn create(app: &App, open: fn(&AppHandle)) -> tauri::Result<()> {
    let now = MenuItem::new(app, "…", false, None::<&str>)?;
    let next = MenuItem::new(app, "…", false, None::<&str>)?;
    let open_item = MenuItem::with_id(app, "open", "Open Tabula", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &now,
            &next,
            &PredefinedMenuItem::separator(app)?,
            &open_item,
            &quit,
        ],
    )?;
    let mut builder = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .tooltip("Tabula Desktop")
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => open(app),
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let items = Items {
        icon: builder.build(app)?,
        now,
        next,
    };

    let handle = app.handle().clone();
    thread::spawn(move || {
        let mut shown = None;
        loop {
            let state = handle.state::<AppState>();
            let data = match state.data() {
                Ok(data) => data,
                Err(error) => {
                    // It does not change while the app runs.
                    let text = Text {
                        tooltip: tooltip(error.message),
                        now: error.message.to_owned(),
                        next: "No lesson information".to_owned(),
                    };
                    if let Err(error) = items.show(&text) {
                        eprintln!("tray: {error}");
                    }
                    return;
                }
            };
            let today = today_view(&data, &state.calendar(), state.now());
            let text = text(&today);
            if shown.as_ref() != Some(&text) {
                match items.show(&text) {
                    Ok(()) => shown = Some(text),
                    Err(error) => eprintln!("tray: {error}"),
                }
            }
            thread::sleep(wait(&today));
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{calendar, fixture, zone};
    use tabula_core::Weekday;

    #[test]
    fn labels_fit_the_shell() {
        assert_eq!(menu_label("Now: R&D"), "Now: R&&D");
        assert_eq!(tooltip(&"📐".repeat(100)), "📐".repeat(63));
        assert_eq!(tooltip(&"a".repeat(200)).len(), 127);
    }

    #[test]
    fn texts_follow_the_lesson_boundaries() {
        let data = fixture("secondary").expect("fixture");
        let calendar = calendar(zone(Some("Europe/Bratislava")), Weekday::Monday);
        let at = |now| today_view(&data, &calendar, now);
        let in_lesson = at(1_791_879_600_000);
        let end = 1_791_879_600_000 + in_lesson.remaining_ms.expect("in a lesson");
        assert!(text(&in_lesson).now.starts_with("Now: "));
        assert!(text(&in_lesson).tooltip.starts_with("Next: "));
        assert_eq!(text(&at(end)).now, "Break or free period");
        assert_eq!(wait(&at(end - 1_000)), Duration::from_secs(1));
        assert_eq!(wait(&in_lesson), TICK);
        let start = end + at(end).until_next_ms.expect("next");
        assert_eq!(text(&at(start - 1)).now, "Break or free period");
        assert!(text(&at(start)).now.starts_with("Now: "));
        // The holiday instant: the next lesson is on another day.
        assert!(text(&at(1_793_260_800_000)).next.contains("Mon 2 Nov"));
    }
}
