mod commands;
mod reminders;
mod state;
mod tray;
mod updates;
mod watch;

use std::thread;

use state::{AppState, Dev, WindowAt};
use tauri::{
    App, AppHandle, LogicalPosition, Manager, PhysicalPosition, PhysicalSize, RunEvent,
    WebviewWindowBuilder,
};

const MAIN: &str = "main";

pub fn run() {
    let dev = Dev::from_env();
    let window_at = dev.window_at.as_ref().map(|value| {
        WindowAt::parse(value)
            .unwrap_or_else(|| refuse(&format!("{value:?} is neither second nor x,y")))
    });
    let result = tauri::Builder::default()
        // Must stay the first plugin: a second start hands over and exits here,
        // instead of competing for the WebView2 data folder.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            focus_main(app)
        }))
        .setup(move |app| {
            // Before the store is opened: a refusal must leave nothing behind.
            let position = window_at.map(|at| {
                place(at, &screens(app))
                    .unwrap_or_else(|| refuse(&format!("no monitor for {at:?}")))
            });
            // Before the window, so that no command can arrive without it.
            let directory = match app.path().app_local_data_dir() {
                Ok(directory) => directory,
                Err(error) => fail_to_start(&error),
            };
            let profile = directory.join("profile");
            let updates = updates::open(app.handle(), &directory, &profile, &dev);
            let state = AppState::open(&profile, dev);
            app.manage(state.with_updates(updates));
            // Before the window: creating a web view whose process dies can hang for good.
            watch::start(app.handle().clone());
            // The window has `"create": false`: created by Tauri itself, a web
            // view failure is a panic that a release build shows to nobody.
            let config = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == MAIN)
                .ok_or("no main window in tauri.conf.json")?;
            let mut window = WebviewWindowBuilder::from_config(app, config)?;
            if let Some(dir) = app.state::<AppState>().webview_dir() {
                window = window.data_directory(dir.to_path_buf());
            }
            if let Some((x, y)) = position {
                // `focused` decides how it is first shown, `focusable` keeps it inactive for good.
                window = window.focused(false).focusable(false).position(x, y);
            }
            match window.build() {
                Ok(window) => {
                    watch::window_is_there();
                    if position.is_some() {
                        // After it is shown, which adds the button. Best effort.
                        let _ = window.set_skip_taskbar(true);
                    }
                    if position.is_none() && app.state::<AppState>().take_notice() {
                        // Its own thread: the main loop must not wait for the reader.
                        thread::spawn(|| {
                            rfd::MessageDialog::new()
                                .set_title("Tabula Desktop")
                                .set_description(
                                    "Tabula Desktop was restarted after its window stopped responding.",
                                )
                                .show();
                        });
                    }
                    if cfg!(feature = "dev-switches") {
                        // Best effort: the mark that this build must not be handed out.
                        let _ = window.set_title("Tabula Desktop [DEV SWITCHES]");
                    }
                }
                Err(error) => {
                    app.state::<AppState>().close();
                    fail_to_start(&error);
                }
            }
            if tray::is_enabled()
                && let Err(error) = tray::create(app, focus_main)
            {
                // The app works without it.
                eprintln!("tray: {error}");
            }
            let handle = app.handle().clone();
            thread::spawn(move || handle.state::<AppState>().maintain());
            let handle = app.handle().clone();
            thread::spawn(move || reminders::keep(&handle.state::<AppState>()));
            Ok(())
        })
        .invoke_handler(commands::handler())
        .build(tauri::generate_context!());
    match result {
        // Closing the only window quits, as does Quit in the tray.
        Ok(app) => app.run(|app, event| {
            if let RunEvent::Exit = event
                && let Some(state) = app.try_state::<AppState>()
            {
                state.reminders().finish(&state);
                state.close();
            }
        }),
        Err(error) => fail_to_start(&error),
    }
}

/// A window of an automated run (`TABULA_WINDOW_AT`): it must never come forward or open a dialog.
fn is_test_window() -> bool {
    Dev::from_env().window_at.is_some()
}

/// Ends a test start that cannot open where it was told to: the default place is the screen somebody is working on.
fn refuse(reason: &str) -> ! {
    eprintln!("TABULA_WINDOW_AT: {reason}; not started");
    std::process::exit(1);
}

struct Screen {
    is_primary: bool,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    /// The corner of the part without the taskbar.
    corner: PhysicalPosition<i32>,
    scale: f64,
}

fn screens(app: &App) -> Vec<Screen> {
    let primary = app.primary_monitor().ok().flatten();
    let monitors = app.available_monitors().unwrap_or_default().into_iter();
    monitors
        .map(|monitor| Screen {
            is_primary: primary.as_ref().map(|p| p.position()) == Some(monitor.position()),
            position: *monitor.position(),
            size: *monitor.size(),
            corner: monitor.work_area().position,
            scale: monitor.scale_factor(),
        })
        .collect()
}

/// Where the window goes, in logical pixels. `None`: there is no such place.
fn place(at: WindowAt, screens: &[Screen]) -> Option<(f64, f64)> {
    match at {
        WindowAt::Second => {
            // Not known which one is primary: any of them could be.
            screens.iter().find(|screen| screen.is_primary)?;
            let second = screens.iter().find(|screen| !screen.is_primary)?;
            let corner = second.corner.to_logical::<f64>(second.scale);
            Some((corner.x + 60.0, corner.y + 60.0))
        }
        WindowAt::Position(x, y) => {
            let is_on = |screen: &Screen| {
                let at = LogicalPosition::new(x, y).to_physical::<i32>(screen.scale);
                let inside = |at: i32, from: i32, length: u32| {
                    (0..i64::from(length)).contains(&(i64::from(at) - i64::from(from)))
                };
                inside(at.x, screen.position.x, screen.size.width)
                    && inside(at.y, screen.position.y, screen.size.height)
            };
            screens.iter().any(is_on).then(|| (x.into(), y.into()))
        }
    }
}

fn focus_main(app: &AppHandle) {
    if !is_test_window()
        && let Some(window) = app.get_webview_window(MAIN)
    {
        // Best effort: there is nobody to report to if the OS refuses.
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
    watch::check_after_second_start(app.clone());
}

/// Says why nothing opened, on stderr and in a native dialog, then exits with 1.
fn fail_to_start(error: &tauri::Error) -> ! {
    // The dialog waits for the user; the watchdog must not take it away.
    watch::stop();
    eprintln!("Tabula Desktop could not start its web view: {error}");
    if is_test_window() {
        std::process::exit(1);
    }
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Tabula Desktop")
        .set_description(format!(
            "Tabula Desktop could not start its web view. Please try again in a moment.\n\n{error}"
        ))
        .show();
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(is_primary: bool, x: i32, y: i32, scale: f64) -> Screen {
        Screen {
            is_primary,
            position: PhysicalPosition::new(x, y),
            size: PhysicalSize::new(2560, 1440),
            corner: PhysicalPosition::new(x, y),
            scale,
        }
    }

    #[test]
    fn a_test_window_opens_where_it_was_told_to_or_not_at_all() {
        let primary = || screen(true, 0, 0, 1.25);
        let above = || screen(false, 0, -1440, 1.25);
        let both = [primary(), above()];
        assert_eq!(place(WindowAt::Second, &both), Some((60.0, -1092.0)));
        assert_eq!(place(WindowAt::Second, &[primary()]), None);
        assert_eq!(place(WindowAt::Second, &[]), None);
        let unknown = [screen(false, 0, 0, 1.25), above()];
        assert_eq!(place(WindowAt::Second, &unknown), None, "which is primary?");

        let at = WindowAt::Position(100, -1100);
        assert_eq!(place(at, &both), Some((100.0, -1100.0)));
        assert_eq!(place(at, &[primary()]), None);
        // The last logical pixel of a screen and the first one beyond it.
        assert!(place(WindowAt::Position(2047, 1151), &both).is_some());
        assert_eq!(place(WindowAt::Position(2048, 0), &both), None);
        assert_eq!(place(WindowAt::Position(i32::MIN, i32::MAX), &both), None);
    }
}
