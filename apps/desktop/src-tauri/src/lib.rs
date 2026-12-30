mod commands;
mod reminders;
mod state;
mod tray;
mod watch;

use std::thread;

use state::{AppState, Dev};
use tauri::{AppHandle, Manager, RunEvent, WebviewWindowBuilder};

const MAIN: &str = "main";

pub fn run() {
    let result = tauri::Builder::default()
        // Must stay the first plugin: a second start hands over and exits here,
        // instead of competing for the WebView2 data folder.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            focus_main(app)
        }))
        .setup(|app| {
            // Before the window, so that no command can arrive without it.
            let profile = match app.path().app_local_data_dir() {
                Ok(directory) => directory.join("profile"),
                Err(error) => fail_to_start(&error),
            };
            app.manage(AppState::open(&profile, Dev::from_env()));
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
            match window.build() {
                Ok(window) => {
                    watch::window_is_there();
                    if app.state::<AppState>().take_notice() {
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

fn focus_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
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
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Tabula Desktop")
        .set_description(format!(
            "Tabula Desktop could not start its web view. Please try again in a moment.\n\n{error}"
        ))
        .show();
    std::process::exit(1);
}
