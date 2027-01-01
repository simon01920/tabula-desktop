// SPDX-License-Identifier: AGPL-3.0-only
//! The tray icon: a tooltip that names the next lesson and a native menu. Created from Rust, so the web view needs no
//! permission for it.

use std::sync::Once;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use tabula_core::reminders::TextArg;
use tauri::menu::{IsMenuItem, Menu, MenuItem, MenuItemKind, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::commands::{LessonView, Today, TodayState, today_view};
use crate::reminders::texts::{self, Style};
use crate::state::AppState;

const ID: &str = "main";

/// The longest sleep between two looks at the clock. A sleeping computer, a changed clock and a changed time zone are
/// seen at most this late (see `AppState::calendar` for the zone): the desktop event loop reports no resume, so none is waited for.
const TICK: Duration = Duration::from_secs(5);

/// Whether it is there: without it, a hidden window would be lost. Should Windows not show an icon that was made, a second
/// start brings the window back.
pub fn is_shown(app: &AppHandle) -> bool {
    app.tray_by_id(ID).is_some()
}

/// The single place to switch the tray off, when there is a setting for it. None in a test run: a test copy that is
/// killed leaves its icon behind, and hundreds of them crashed the taskbar of Windows.
pub fn tray_wanted(is_test: bool) -> bool {
    !is_test
}

/// What changes in the menu. The rest of it are fixed words.
#[derive(Debug, PartialEq, Eq)]
struct Labels {
    tooltip: String,
    /// Only in a lesson and in a break.
    now: Option<String>,
    next: Option<String>,
    tasks: String,
    /// A verified update waits.
    update: bool,
}

fn word(style: Style, key: &str, args: Vec<TextArg>) -> String {
    texts::own(style, &format!("desktop.tray.{key}"), args).concat()
}

fn labels(style: Style, today: &Today, update: bool) -> Labels {
    let name = |lesson: &LessonView| TextArg::String(lesson.subject.name.clone());
    let time = |time: &str| match time.parse() {
        Ok(time) => TextArg::Time(time),
        Err(_) => TextArg::String(time.to_owned()),
    };
    // As the countdown in the window: the last minute is 1.
    let minutes =
        |millis: Option<i64>| TextArg::Integer((millis.unwrap_or(0).max(0) + 59_999) / 60_000);
    let now = match (&today.current, today.state) {
        (Some(lesson), _) => {
            let args = vec![
                name(lesson),
                time(&lesson.end_time),
                minutes(today.remaining_ms),
            ];
            Some(word(style, "now", args))
        }
        (None, TodayState::Break) => Some(word(style, "break", vec![minutes(today.until_next_ms)])),
        _ => None,
    };
    let next = today.next.as_ref().map(|lesson| {
        let mut args = vec![name(lesson), time(&lesson.start_time)];
        let mut key = "next";
        if lesson.date != today.date
            && let Ok(date) = lesson.date.parse()
        {
            key = "nextOn";
            args.insert(1, TextArg::Date(date));
        }
        let room = lesson.room.as_ref().map_or_else(String::new, |room| {
            word(style, "room", vec![TextArg::String(room.clone())])
        });
        word(style, key, args) + &room
    });
    let tasks = match today.tasks_due_today.len() {
        0 => word(style, "tasks", vec![]),
        count => {
            let count = i64::try_from(count).unwrap_or(i64::MAX);
            word(style, "tasksCount", vec![TextArg::Integer(count)])
        }
    };
    Labels {
        tooltip: tooltip(next.as_deref().unwrap_or("Tabula Desktop")),
        now,
        next,
        tasks,
        update,
    }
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
    /// Not the icon itself: Windows drops it only with its last holder, and a thread that never ends must not be one.
    app: AppHandle,
    now: MenuItem<Wry>,
    next: MenuItem<Wry>,
    tasks: MenuItem<Wry>,
    /// From "Open Tabula" to the end; `None` is the place of `tasks`.
    fixed: Vec<Option<MenuItemKind<Wry>>>,
    /// Instead of "Check for updates".
    update: MenuItemKind<Wry>,
}

impl Items {
    fn show(&self, labels: &Labels, before: Option<&Labels>) -> tauri::Result<()> {
        for (item, label) in [(&self.now, &labels.now), (&self.next, &labels.next)] {
            if let Some(label) = label {
                item.set_text(menu_label(label))?;
            }
        }
        self.tasks.set_text(menu_label(&labels.tasks))?;
        let Some(icon) = self.app.tray_by_id(ID) else {
            return Ok(()); // removed
        };
        icon.set_tooltip(Some(&labels.tooltip))?;
        let lines = |labels: &Labels| (labels.now.is_some(), labels.next.is_some(), labels.update);
        // A new menu closes an open one, so only when a line comes or goes.
        if before.map(lines) != Some(lines(labels)) {
            icon.set_menu(Some(self.menu(lines(labels))?))?;
        }
        if cfg!(debug_assertions) {
            eprintln!("tray: {labels:?}");
        }
        Ok(())
    }

    fn menu(&self, (now, next, update): (bool, bool, bool)) -> tauri::Result<Menu<Wry>> {
        let menu = Menu::new(&self.app)?;
        if now {
            menu.append(&self.now)?;
        }
        if next {
            menu.append(&self.next)?;
        }
        if now || next {
            menu.append(&PredefinedMenuItem::separator(&self.app)?)?;
        }
        for item in &self.fixed {
            match item {
                Some(item) if update && item.id().as_ref() == "check" => {
                    menu.append(&self.update)?
                }
                Some(item) => menu.append(item)?,
                None => menu.append(&self.tasks)?,
            }
        }
        Ok(menu)
    }
}

/// `open` shows the window, on a view if one is named (see `Frame.svelte`). Nothing else here takes the focus.
/// `leave` says whether something comes before the end; the app then ends by itself.
pub fn create(
    app: &AppHandle,
    open: fn(&AppHandle, Option<&str>),
    leave: fn(&AppHandle) -> bool,
) -> tauri::Result<()> {
    let style = app.state::<AppState>().reminders().style();
    let item = |id: &str| -> tauri::Result<Option<MenuItemKind<Wry>>> {
        let label = word(style, id, vec![]);
        Ok(Some(
            MenuItem::with_id(app, id, label, true, None::<&str>)?.kind(),
        ))
    };
    let line = || -> tauri::Result<_> { Ok(Some(PredefinedMenuItem::separator(app)?.kind())) };
    let fixed = vec![
        item("open")?,
        item("today")?,
        item("timetable")?,
        None,
        item("homework")?,
        line()?,
        item("check")?,
        line()?,
        item("quit")?,
    ];

    // Tauri keeps a menu handler for ever, also without its icon: a second one would do everything twice.
    static HANDLER: Once = Once::new();
    HANDLER.call_once(|| {
        app.on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => open(app, None),
            "check" => {
                open(app, Some("updates"));
                let app = app.clone();
                thread::spawn(move || app.state::<AppState>().updates().check());
            }
            // Their own threads: both can wait for the state of the updates.
            "restart" => {
                let app = app.clone();
                thread::spawn(move || app.state::<AppState>().updates().restart());
            }
            "quit" => {
                let app = app.clone();
                thread::spawn(move || {
                    if !leave(&app) {
                        app.exit(0);
                    }
                });
            }
            view @ ("today" | "timetable" | "tasks" | "homework") => open(app, Some(view)),
            _ => {}
        });
    });

    // Looks at the data again when the mouse reaches the icon, before a click opens the menu.
    let (wake, woken) = mpsc::channel();
    let mut builder = TrayIconBuilder::with_id(ID)
        .tooltip("Tabula Desktop")
        .show_menu_on_left_click(true)
        .on_tray_icon_event(move |icon, event| match event {
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => {
                // Its second release would open the menu over the window.
                let _ = icon.set_show_menu_on_left_click(false);
                open(icon.app_handle(), None);
            }
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => {
                let _ = icon.set_show_menu_on_left_click(true);
            }
            TrayIconEvent::Enter { .. } | TrayIconEvent::Click { .. } => {
                let _ = wake.send(());
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let items = Items {
        app: app.clone(),
        now: MenuItem::new(app, "", false, None::<&str>)?,
        next: MenuItem::new(app, "", false, None::<&str>)?,
        tasks: MenuItem::with_id(app, "tasks", "", true, None::<&str>)?,
        fixed,
        update: MenuItem::with_id(
            app,
            "restart",
            word(style, "restart", vec![]),
            true,
            None::<&str>,
        )?
        .kind(),
    };

    builder.build(app)?;

    let handle = app.clone();
    thread::spawn(move || {
        let mut shown: Option<Labels> = None;
        loop {
            let state = handle.state::<AppState>();
            let data = match state.data() {
                Ok(data) => data,
                Err(error) => {
                    // Until the student has it opened again.
                    let labels = Labels {
                        tooltip: tooltip(error.message),
                        now: Some(error.message.to_owned()),
                        next: None,
                        tasks: word(style, "tasks", vec![]),
                        update: state.updates().is_waiting(),
                    };
                    if shown.as_ref() != Some(&labels) {
                        match items.show(&labels, shown.as_ref()) {
                            Ok(()) => shown = Some(labels),
                            Err(error) => eprintln!("tray: {error}"),
                        }
                    }
                    if let Err(RecvTimeoutError::Disconnected) = woken.recv_timeout(TICK) {
                        return;
                    }
                    continue;
                }
            };
            let today = today_view(&data, &state.calendar(), state.now());
            let labels = labels(
                style.with(&data.settings.hour_cycle),
                &today,
                state.updates().is_waiting(),
            );
            if shown.as_ref() != Some(&labels) {
                match items.show(&labels, shown.as_ref()) {
                    Ok(()) => shown = Some(labels),
                    Err(error) => eprintln!("tray: {error}"),
                }
            }
            if let Err(RecvTimeoutError::Disconnected) = woken.recv_timeout(wait(&today)) {
                return;
            }
        }
    });
    Ok(())
}

/// Takes the icon away for good, before the process ends in a way that Tauri does not see: Windows would keep it. Waits
/// at most two seconds, for the main loop may hang. [`create`] brings it back.
pub fn remove(app: &AppHandle) {
    let (done, is_done) = mpsc::channel();
    let app = app.clone();
    thread::spawn(move || {
        drop(app.remove_tray_by_id(ID));
        // The icon goes in the main loop, before this.
        let _ = app.run_on_main_thread(move || {
            let _ = done.send(());
        });
    });
    let _ = is_done.recv_timeout(Duration::from_secs(2));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{calendar, fixture, zone};
    use tabula_core::Weekday;

    /// Windows gives an icon back only with its last holder. The thread that keeps the menu right never ends by itself, so
    /// it once kept the icon past the end of the app, and one was left behind for every run.
    #[test]
    fn nothing_here_holds_on_to_the_icon() {
        let (code, _) = include_str!("tray.rs")
            .split_once("mod tests")
            .expect("tests");
        // A second icon after a failed installation must not bring a second handler.
        assert_eq!(code.matches("on_menu_event(").count(), 1);
        assert!(code.contains("HANDLER.call_once"));
        // Quit goes the way of the closed window, which knows of open notes and of an update that waits.
        assert_eq!(code.matches("exit(").count(), 1);
        assert!(code.contains("if !leave(&app)") && !code.contains("updates().quit()"));
        for holder in ["TrayIcon,", "TrayIcon<", "TrayIcon>", "= builder.build("] {
            assert!(!code.contains(holder), "{holder}");
        }
    }

    #[test]
    fn only_a_test_run_has_no_tray() {
        assert!(tray_wanted(false));
        assert!(!tray_wanted(true));
    }

    #[test]
    fn labels_fit_the_shell() {
        assert_eq!(menu_label("Now: R&D"), "Now: R&&D");
        assert_eq!(tooltip(&"📐".repeat(100)), "📐".repeat(63));
        assert_eq!(tooltip(&"a".repeat(200)).len(), 127);
    }

    #[test]
    fn the_menu_follows_the_day() {
        let data = fixture("secondary").expect("fixture");
        let calendar = calendar(zone(Some("Europe/Bratislava")), Weekday::Monday);
        let at = |now| today_view(&data, &calendar, now);
        let lines = |today: &Today| {
            let labels = labels(Style::ENGLISH, today, false);
            (labels.now, labels.next.expect("a next lesson"))
        };
        // Tuesday 2026-10-13, 10:20.
        const IN_LESSON: i64 = 1_791_879_600_000;
        let in_lesson = at(IN_LESSON);
        let (now, next) = lines(&in_lesson);
        assert_eq!(
            now.as_deref(),
            Some("Slovenský jazyk a literatúra · until 10:45 · 25 min")
        );
        assert!(
            next.starts_with("Next: ") && next.contains(" · room "),
            "{next}"
        );
        let end = IN_LESSON + in_lesson.remaining_ms.expect("in a lesson");
        assert!(lines(&at(end - 1)).0.expect("now").ends_with(" · 1 min"));
        let start = end + at(end).until_next_ms.expect("next");
        let minutes = (start - end) / 60_000;
        assert_eq!(lines(&at(end)).0, Some(format!("Break · {minutes} min")));
        assert!(lines(&at(start)).0.expect("now").contains(" · until "));
        // Before school, after school (the next lesson is on another day) and in the holidays.
        assert_eq!(lines(&at(1_791_868_500_000)).0, None);
        let (now, next) = lines(&at(1_791_896_400_000));
        assert!(now.is_none() && next.contains(" · Wed, 14 Oct "), "{next}");
        let (now, next) = lines(&at(1_793_260_800_000));
        assert!(now.is_none() && next.contains(" · Mon, 2 Nov "), "{next}");

        assert_eq!(wait(&at(end - 1_000)), Duration::from_secs(1));
        assert_eq!(wait(&in_lesson), TICK);
    }

    #[test]
    fn the_menu_counts_tasks_and_does_without_a_timetable() {
        let data = fixture("secondary").expect("fixture");
        let calendar = calendar(zone(Some("Europe/Bratislava")), Weekday::Monday);
        let mut today = today_view(&data, &calendar, 1_791_879_600_000);
        let count = today.tasks_due_today.len();
        assert!(count > 0);
        let tasks = labels(Style::ENGLISH, &today, false).tasks;
        assert_eq!(tasks, format!("Tasks due today ({count})"));
        today.tasks_due_today.clear();
        (today.current, today.next, today.state) = (None, None, TodayState::NoTimetable);
        let expected = Labels {
            tooltip: "Tabula Desktop".to_owned(),
            now: None,
            next: None,
            tasks: "Tasks due today".to_owned(),
            update: true,
        };
        assert_eq!(labels(Style::ENGLISH, &today, true), expected);
    }
}
