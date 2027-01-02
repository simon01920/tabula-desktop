mod commands;
mod embed;
mod files;
mod links;
mod once;
mod packs;
mod print;
mod quit;
mod reminders;
mod spell;
mod state;
mod tray;
mod updates;
mod watch;

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use state::{AppState, Dev, WindowAt};
use tauri::webview::{Color, NewWindowResponse, PageLoadEvent};
use tauri::{
    App, AppHandle, LogicalPosition, Manager, PhysicalPosition, PhysicalSize, RunEvent, Theme,
    WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use updates::site;

const MAIN: &str = "main";

/// For WebView2. The first part is what wry gives it when nothing else is said; its second, sound without a press, is left out, because it
/// would hold for the websites in a note too. The addresses of Tauri and of our files are kept before a name is ever looked up. Should
/// WebView2 miss one (`lib/channel.ts`), it must not lead to a program on port 80 of this computer: a command carries the invoke key.
const BROWSER: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
    --host-resolver-rules=\"MAP *.localhost ~NOTFOUND\"";

/// What the updates may do to window and tray.
const HANDS: updates::Hands<tauri::Wry> = updates::Hands {
    show: focus_main,
    tray: |app, is_there| {
        // Never on the main thread while an icon exists: `remove` waits for that thread. The updates call this from their
        // own task; what they do on the main thread comes before there is an `AppState`, and then they do not call it.
        if !is_there {
            tray::remove(app);
        } else if tray::tray_wanted(is_test_window())
            && let Err(error) = tray::create(app, open, leave)
        {
            eprintln!("tray: {error}");
        }
    },
    end: |app| {
        // The window goes first and the app with it, as when it is closed: its web view then lets go of its files.
        let window = app.get_webview_window(MAIN);
        if window.is_none_or(|window| window.destroy().is_err()) {
            app.exit(0);
        }
    },
};

fn context<R: tauri::Runtime>() -> tauri::Context<R> {
    tauri::generate_context!()
}

pub fn run() {
    // Before anything else: the worker has no window, no store, and is not a second start of the app.
    if spell::is_worker() {
        spell::worker::run();
    }
    if updates::guard::is_one() {
        return;
    }
    let context = context();
    // The marks of the last run, before anything that could fail again. It may not return.
    let begun = updates::begin(&context);
    let dev = Dev::from_env();
    let window_at = dev.window_at.as_ref().map(|value| {
        WindowAt::parse(value)
            .unwrap_or_else(|| refuse(&format!("{value:?} is neither second nor x,y")))
    });
    let mut builder = tauri::Builder::default();
    if !is_apart(&dev) {
        // Must stay the first plugin: a second start hands over and exits here,
        // instead of competing for the WebView2 data folder.
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            focus_main(app);
            watch::check_after_second_start(app.clone());
        }));
    }
    let result = builder
        .register_asynchronous_uri_scheme_protocol(files::protocol::SCHEME, files::protocol::handle)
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
            let mut begun = updates::begin_late(begun, app.handle());
            let (is_hidden, old_place) = (begun.is_hidden, begun.place.take());
            // It may install what waits, and then does not return.
            let updates = updates::open(app.handle(), &directory, &profile, &dev, begun, HANDS);
            let version = app.package_info().version.clone();
            site::break_at(site::Point::Migration, &directory, &version);
            let state = AppState::open(&profile, dev);
            app.manage(state.with_updates(updates).with_dictionaries(&directory));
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
            // Hidden until the launch screen is there. Shown at once it would stand empty for most of a second, and white
            // for its first frames: Windows shows it before it can be given a colour.
            let mut config = config.clone();
            let seen = old_place.filter(|place| is_on_a_screen(app, place));
            if let Some(place) = &seen {
                config.url = WebviewUrl::App(place.path.trim_start_matches('/').into());
            }
            if is_hidden {
                // Installed from the tray: nobody sees it. The page is there when the window is opened.
                APPEARED.store(true, Ordering::Relaxed);
                app.state::<AppState>().set_hidden(true);
            }
            let asked = app.handle().clone();
            let mut window = WebviewWindowBuilder::from_config(app, &config)?
                .visible(false)
                .additional_browser_args(BROWSER)
                .on_navigation(|url| embed::may_go(url, cfg!(target_os = "macos"), tauri::is_dev()))
                // Nothing ever opens here. What a framed page asks for, the app's page decides (EDITOR §2.4).
                .on_new_window(move |url, _| {
                    if let (Some(script), Some(window)) =
                        (embed::wanted(&url), asked.get_webview_window(MAIN))
                    {
                        // From another thread it waits its turn behind this handler, and so behind the answer. Until WebView2
                        // has that, it does not keep the page's commands for Tauri: they would go to port 80 of this computer,
                        // with the invoke key.
                        thread::spawn(move || window.eval(script));
                    }
                    NewWindowResponse::Deny
                })
                .on_page_load(move |window, load| {
                    if load.event() == PageLoadEvent::Finished {
                        site::break_at(site::Point::Interface, &directory, &version);
                        appear(&window);
                    }
                });
            if let Some(place) = &seen {
                window = window.maximized(place.is_maximized && !is_hidden);
            }
            if is_hidden {
                window = window.focused(false);
            }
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
                    // A test run reads what was decided, and no menu opens over somebody's work.
                    let told = position.map(|_| (|menu| eprintln!("{menu}")) as fn(&str));
                    let asked = window.with_webview(move |view| {
                        if let Err(why) = tabula_print::filter_menus(&view, told) {
                            eprintln!("web view's own menus: {why}");
                        }
                    });
                    if let Err(error) = asked {
                        eprintln!("web view's own menus: no filter, and NOT off ({error})");
                    }
                    app.state::<AppState>().set_printer(print::Printer {
                        window: window.clone(),
                        may_ask: position.is_none(),
                    });
                    if position.is_none() {
                        // A test run must not open a dialog or another program.
                        let desktop = files::system::System(window.clone());
                        app.state::<AppState>().set_desktop(Box::new(desktop));
                    }
                    // Behind the page, should a frame of it be late. Best effort.
                    let light = window.theme().is_ok_and(|theme| theme == Theme::Light);
                    let _ = window.set_background_color(Some(launch_colour(light)));
                    if let Some(place) = &seen
                        && !place.is_maximized
                    {
                        let _ = window.set_size(PhysicalSize::new(place.width, place.height));
                        let _ = window.set_position(PhysicalPosition::new(place.x, place.y));
                    }
                    let late = window.clone();
                    thread::spawn(move || {
                        thread::sleep(LATEST_WINDOW);
                        if !APPEARED.load(Ordering::Relaxed) {
                            appear(&late);
                        }
                    });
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
            if !tray::tray_wanted(is_test_window()) {
                eprintln!("tray: none in a test run");
            } else if let Err(error) = tray::create(app.handle(), open, leave) {
                // The app works without it.
                eprintln!("tray: {error}");
            }
            if is_hidden && !tray::is_shown(app.handle()) {
                // Without an icon a hidden window would be lost.
                focus_main(app.handle());
            }
            prove(app.handle(), is_hidden);
            let handle = app.handle().clone();
            thread::spawn(move || handle.state::<AppState>().maintain());
            let handle = app.handle().clone();
            thread::spawn(move || handle.state::<AppState>().keep_notes());
            let handle = app.handle().clone();
            thread::spawn(move || reminders::keep(&handle.state::<AppState>()));
            Ok(())
        })
        .invoke_handler(commands::handler())
        .build(context);
    match result {
        Ok(app) => app.run(|app, event| match event {
            RunEvent::WindowEvent {
                event: WindowEvent::CloseRequested { api, .. },
                ..
            } => {
                // Without its data it is of no use in the tray, and only a new process or "Try again" helps.
                let state = app.state::<AppState>();
                let keeps_running = state.keeps_running() && state.data().is_ok();
                // Otherwise the only window goes, and with it the app. Quit in the tray does not come through here.
                if hides(is_test_window(), tray::is_shown(app), keeps_running) {
                    api.prevent_close();
                    hide(app);
                } else if leave(app) {
                    api.prevent_close();
                }
            }
            RunEvent::Exit => {
                if let Some(state) = app.try_state::<AppState>() {
                    state.updates().ended();
                    state.reminders().finish(&state);
                    state.close();
                }
            }
            _ => {}
        }),
        Err(error) => fail_to_start(&error),
    }
}

/// What has to come before the end of the app.
#[derive(Debug, PartialEq, Eq)]
enum Before {
    /// An update waits or is being prepared: it is installed on the way out, and asks the notes itself first.
    Update,
    /// Open notes store what they have, or the student decides.
    Notes,
    Nothing,
}

fn before_leaving(holds_quit: bool, has_open_notes: bool) -> Before {
    match (holds_quit, has_open_notes) {
        (true, _) => Before::Update,
        (false, true) => Before::Notes,
        (false, false) => Before::Nothing,
    }
}

/// The one way out, for the closed window and for Quit in the tray. True: something comes first, and the app then ends by
/// itself, or stays when the student says so.
fn leave(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let updates = state.updates().clone();
    match before_leaving(updates.holds_quit(), state.has_open_notes()) {
        Before::Update => drop(thread::spawn(move || updates.quit())),
        Before::Notes => ask_the_notes(app),
        Before::Nothing => return false,
    }
    true
}

fn ask_the_notes(app: &AppHandle) {
    if app.state::<AppState>().quit().begin() {
        if let Some(window) = app.get_webview_window(MAIN) {
            let _ = window.eval("dispatchEvent(new Event('quit-asked'))");
        }
        let app = app.clone();
        thread::spawn(move || {
            if app
                .state::<AppState>()
                .quit()
                .wait(quit::DEAF, || focus_main(&app))
            {
                (HANDS.end)(&app);
            }
        });
    }
}

/// Whether today's page is drawn and the launch screen has left (`lib/shell/launch.ts`).
const USABLE: &str = "(() => { const launch = document.getElementById('launch'); \
    return !!document.querySelector('.app') && (!launch || launch.classList.contains('leaving')); })()";

/// Its page was usable at least once.
static PROVED: AtomicBool = AtomicBool::new(false);

/// Tells the updates when this start has worked, so that it does not count as a crash (UPDATES §5.7).
fn prove(app: &AppHandle, is_hidden: bool) {
    if !app.state::<AppState>().updates().has_marks() {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        if is_hidden {
            // No window is needed: the data, the icon, the reminders, and one minute.
            thread::sleep(Duration::from_secs(60));
            let state = app.state::<AppState>();
            if state.data().is_ok() && tray::is_shown(&app) {
                state.updates().healthy();
            }
            return;
        }
        while !PROVED.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_secs(1));
            if watch::says(&app, USABLE) {
                PROVED.store(true, Ordering::Relaxed);
                app.state::<AppState>().updates().healthy();
            }
        }
    });
}

/// A window of an automated run (`TABULA_WINDOW_AT`): it must never come forward or open a dialog.
fn is_test_window() -> bool {
    Dev::from_env().window_at.is_some()
}

/// A test run with sample data has a store and web view data of its own. It must neither be handed to the app that
/// somebody is using, which would come forward, nor take that app's place.
fn is_apart(dev: &Dev) -> bool {
    dev.window_at.is_some() && dev.fixture.is_some()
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

/// Whether the window can be opened again where it was: a screen may be gone.
fn is_on_a_screen(app: &App, place: &updates::Place) -> bool {
    let is_inside = |at: i32, from: i32, length: u32| {
        (0..i64::from(length)).contains(&(i64::from(at) - i64::from(from)))
    };
    // The middle of the title bar.
    let x = place.x.saturating_add_unsigned(place.width / 2);
    let y = place.y.saturating_add(20);
    screens(app).iter().any(|screen| {
        is_inside(x, screen.position.x, screen.size.width)
            && is_inside(y, screen.position.y, screen.size.height)
    })
}

/// Whether closing the window only hides it. Never in a test run: a hidden copy would stay behind.
fn hides(is_test: bool, has_tray: bool, keeps_running: bool) -> bool {
    !is_test && has_tray && keeps_running
}

/// The window and its page stay as they are, so that opening again is immediate and starts nothing anew.
fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN)
        && window.hide().is_ok()
    {
        // It stops asking for the day (`Frame.svelte`); the tray has a clock of its own.
        let _ = window.eval("dispatchEvent(new Event('app-hidden'))");
        let handle = app.clone();
        handle.state::<AppState>().set_hidden(true);
        thread::spawn(move || handle.state::<AppState>().tell_it_stays());
    }
}

/// A page that does not come must not leave the student without a window.
const LATEST_WINDOW: Duration = Duration::from_secs(3);

/// The first page has shown the window. A page that is loaded again must not bring back a hidden one.
static APPEARED: AtomicBool = AtomicBool::new(false);

/// Shows the window and tells the launch screen (`static/launch.js`) that its swipe is seen from now on.
fn appear(window: &WebviewWindow) {
    // Best effort: there is nobody to report to if the OS refuses.
    if !APPEARED.swap(true, Ordering::Relaxed) {
        let _ = window.show();
    }
    if is_test_window() {
        // After it is shown, which adds the button.
        let _ = window.set_skip_taskbar(true);
    }
    let _ = window.eval("dispatchEvent(new Event('launch-shown'))");
}

/// The middle of the launch screen's backdrop (`static/launch.css`).
fn launch_colour(light: bool) -> Color {
    if light {
        Color(231, 234, 252, 255)
    } else {
        Color(24, 25, 34, 255)
    }
}

/// From the tray. The view is one of those that `Frame.svelte` knows.
fn open(app: &AppHandle, view: Option<&str>) {
    if !is_test_window()
        && let (Some(window), Some(view)) = (app.get_webview_window(MAIN), view)
    {
        let _ = window.eval(format!(
            "dispatchEvent(new CustomEvent('open-view', {{ detail: '{view}' }}))"
        ));
    }
    focus_main(app);
}

fn focus_main(app: &AppHandle) {
    let updates = app
        .try_state::<AppState>()
        .map(|state| state.updates().clone());
    if let Some(updates) = updates {
        updates.window_opened();
        let was_closed = app.state::<AppState>().hidden_for().is_some();
        if updates.has_marks() && was_closed && !PROVED.load(Ordering::Relaxed) {
            // After a start without a window its page proves itself only now.
            updates.opening();
            prove(app, false);
        }
    }
    if !is_test_window()
        && let Some(window) = app.get_webview_window(MAIN)
    {
        // Best effort: there is nobody to report to if the OS refuses.
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        let state = app.state::<AppState>();
        state.set_hidden(false);
        // The page forgets what it kept and asks anew. What the first close should have said comes along.
        let notice = state.take_untold();
        let notice = notice.map_or_else(|| "null".to_owned(), |text| format!("{text:?}"));
        let _ = window.eval(format!(
            "dispatchEvent(new CustomEvent('app-shown', {{ detail: {notice} }}))"
        ));
    }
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

    #[test]
    fn only_a_test_run_with_sample_data_starts_beside_another_app() {
        let dev = |window_at: Option<&str>, fixture: Option<&str>| Dev {
            window_at: window_at.map(str::to_owned),
            fixture: fixture.map(str::to_owned),
            ..Dev::default()
        };
        assert!(is_apart(&dev(Some("second"), Some("secondary"))));
        assert!(!is_apart(&dev(Some("second"), None)), "the real profile");
        assert!(!is_apart(&dev(None, Some("secondary"))));
        assert!(!is_apart(&Dev::default()));
    }

    #[test]
    fn nothing_ends_the_app_past_an_update_or_an_open_note() {
        assert_eq!(before_leaving(false, false), Before::Nothing);
        assert_eq!(before_leaving(false, true), Before::Notes);
        // Its preparation asks the notes too.
        assert_eq!(before_leaving(true, true), Before::Update);
        assert_eq!(before_leaving(true, false), Before::Update);
    }

    #[test]
    fn closing_hides_only_where_the_window_can_come_back() {
        assert!(hides(false, true, true));
        assert!(!hides(false, true, false), "the student chose to quit");
        assert!(!hides(false, false, true), "no tray");
        assert!(!hides(true, true, true), "a test run");
    }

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
