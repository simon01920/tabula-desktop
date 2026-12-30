mod commands;
mod state;
mod tray;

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
            // The window has `"create": false`: created by Tauri itself, a web
            // view failure is a panic that a release build shows to nobody.
            let config = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == MAIN)
                .ok_or("no main window in tauri.conf.json")?;
            if let Err(error) = WebviewWindowBuilder::from_config(app, config)?.build() {
                app.state::<AppState>().close();
                fail_to_start(&error);
            }
            if tray::is_enabled()
                && let Err(error) = tray::create(app, focus_main)
            {
                // The app works without it.
                eprintln!("tray: {error}");
            }
            let handle = app.handle().clone();
            thread::spawn(move || handle.state::<AppState>().maintain());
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
}

/// Says why nothing opened, on stderr and in a native dialog, then exits with 1.
fn fail_to_start(error: &tauri::Error) -> ! {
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
