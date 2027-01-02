// SPDX-License-Identifier: AGPL-3.0-only
//! What every command reads: the store of the profile, its records, the clock and the time zone. And the one way to change
//! them, [`AppState::change`].

pub mod calendar;
pub mod files;
pub mod notes;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "connections come with step 4 of SCHOOL_SYNC")
)]
pub mod school;

use std::io::Write;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, TryLockError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jiff::{Timestamp, tz::TimeZone};
use tabula_core::calendar::Calendar;
use tabula_core::mutations::validation::Issue;
use tabula_core::mutations::{EditError, Editing, Skipped};
use tabula_core::{Database, TimeZoneMode, Uuid, Weekday};
use tabula_store::{
    AttachmentError, Device, NewAttachment, NoteBlock, NoteRefusal, Notebook, NotebookEdit,
    Outcome, PageError, Reason, RecordType, Retention, SearchResults, Session, Store, StoreError,
};

use crate::commands::{CommandError, ErrorCode};
use crate::once::Once;
use crate::packs::Site;
use crate::print::Printer;
use crate::quit::Quit;
use crate::reminders::Scheduler;
use crate::spell::{Accepted, SpellStatus, Spelling};
use crate::updates::{UpdateError, Updates};
use notes::LANGUAGES;

/// Whether the development switches are compiled in.
pub const DEV: bool = cfg!(any(debug_assertions, feature = "dev-switches"));
const ZONE_AGE: Duration = Duration::from_secs(5);
const TEMPORARY: &str = "tabula-fixture-";
/// A fixture run's web view data. Beside the store's folder, not inside it: a killed app's web view holds its files a
/// moment longer, and the render check removes the store's folder at once.
const WEBVIEW: &str = "tabula-webview-";
/// What the watchdog leaves behind: a log, and a mark that the next start has not yet told the user.
const LOG: &str = "watchdog.log";
const NOTICE: &str = "watchdog.notice";
/// Marks beside the data, of this computer only: closing the window quits; the student was told about the tray.
const QUITS: &str = "close-quits";
const TOLD: &str = "tray-told";
/// The same for spell-check: it is switched off.
const UNCHECKED: &str = "spelling-off";
const DICTIONARIES: &str = "dictionaries";

/// Development switches. Without [`DEV`] the environment is ignored: always the system clock and the real profile.
#[derive(Default)]
pub struct Dev {
    /// `TABULA_FIXTURE`: a name in `tests/fixtures/mobile-golden`, or `empty`, loaded into a temporary store.
    pub fixture: Option<String>,
    /// `TABULA_NOW`: milliseconds since 1970. The clock stands there unless `TABULA_NOW_RUNS` is set.
    pub now: Option<i64>,
    pub now_runs: bool,
    /// `TABULA_TZ`: an IANA name.
    pub zone: Option<String>,
    /// `TABULA_WEBVIEW_DIR`: where the web view keeps its data, to measure a start with data already there.
    pub webview: Option<PathBuf>,
    /// `TABULA_PERF`: says on stderr when `today` was first answered.
    pub perf: bool,
    /// `TABULA_LAUNCH_SLOW`: milliseconds the first answer of `today` waits, which keeps the launch screen that long.
    pub launch_slow: u64,
    /// `TABULA_LAUNCH_FAIL`: the first answer of `today` is an error.
    pub launch_fail: bool,
    /// `TABULA_WINDOW_AT`: see [`WindowAt`]. Any value also keeps the window from taking the focus.
    pub window_at: Option<String>,
    /// `TABULA_UPDATE_FAKE`: a state of the updater to show, see `updates/fake.rs`.
    pub update_fake: Option<String>,
    /// `TABULA_DICTIONARIES`: a folder with dictionary packs, as `tools/dictionaries` makes it, in place of the app's own.
    pub dictionaries: Option<PathBuf>,
    /// `TABULA_DICTIONARY_SITE`: `http://127.0.0.1:<port>`, from where the packs in `catalogue.json` of that folder can be
    /// fetched. Without both nothing is offered.
    pub dictionary_site: Option<String>,
    /// `TABULA_CALENDAR_FILE`: what the student chooses in the dialog for a calendar file, which then does not open.
    pub calendar_file: Option<PathBuf>,
}

/// Where a test window opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowAt {
    /// `second`: on the first monitor that is not the primary one.
    Second,
    /// `x,y`, in logical pixels.
    Position(i32, i32),
}

impl WindowAt {
    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim();
        if value == "second" {
            return Some(WindowAt::Second);
        }
        let (x, y) = value.split_once(',')?;
        Some(WindowAt::Position(
            x.trim().parse().ok()?,
            y.trim().parse().ok()?,
        ))
    }
}

impl Dev {
    fn dictionary_site(&self) -> Option<(String, String)> {
        let catalogue = self.dictionaries.as_ref()?.join("catalogue.json");
        let base = self.dictionary_site.clone()?;
        Some((base, std::fs::read_to_string(catalogue).ok()?))
    }

    pub fn from_env() -> Self {
        if !DEV {
            return Dev::default();
        }
        let var = |name| std::env::var(name).ok().filter(|value| !value.is_empty());
        Dev {
            fixture: var("TABULA_FIXTURE"),
            now: var("TABULA_NOW").and_then(|now| now.parse().ok()),
            now_runs: var("TABULA_NOW_RUNS").is_some(),
            zone: var("TABULA_TZ"),
            webview: var("TABULA_WEBVIEW_DIR").map(PathBuf::from),
            perf: var("TABULA_PERF").is_some(),
            launch_slow: var("TABULA_LAUNCH_SLOW")
                .and_then(|hold| hold.parse().ok())
                .unwrap_or(0),
            launch_fail: var("TABULA_LAUNCH_FAIL").is_some(),
            window_at: var("TABULA_WINDOW_AT"),
            update_fake: var("TABULA_UPDATE_FAKE"),
            dictionaries: var("TABULA_DICTIONARIES").map(PathBuf::from),
            dictionary_site: var("TABULA_DICTIONARY_SITE"),
            calendar_file: var("TABULA_CALENDAR_FILE").map(PathBuf::from),
        }
    }
}

/// The records at one moment. A later change makes new ones and leaves these as they are.
#[derive(Clone)]
pub struct Records(Arc<Session>);

impl Records {
    /// Pages and dictionary words.
    pub fn notebook(&self) -> &Notebook {
        self.0.notebook()
    }
}

impl Deref for Records {
    type Target = Database;
    fn deref(&self) -> &Database {
        self.0.database()
    }
}

/// What [`AppState::change`] does.
pub enum Step<'a> {
    /// Functions of `tabula_core::mutations`, as one edit. The label is a code for "Undo …", never text of the user.
    /// Without one the student did not do it and cannot undo it.
    Edit(
        Option<&'static str>,
        &'a dyn Fn(&mut Editing) -> Result<(), EditError>,
    ),
    /// The same, together with the block in a note that refers to the new task.
    EditInNote(
        &'static str,
        &'a dyn Fn(&mut Editing) -> Result<(), EditError>,
        &'a NoteBlock,
    ),
    /// Changes pages or words. Without a label it is nothing that the student could undo.
    Notebook(
        Option<&'static str>,
        &'a dyn Fn(&mut NotebookEdit) -> Result<(), PageError>,
    ),
    /// Deletes a page in "Recently deleted" for good. Only for [`AppState::purge`], which looks after changed files first.
    Purge(Uuid),
    /// Stores a file that is copied already, and its record.
    /// Not a step of undo: the picture would stay in the note, and only the editor can take it out.
    Attach(NewAttachment),
    /// Gives a page its own records for these files of other pages.
    CopyAttachments(Uuid, &'a [Uuid]),
    Undo,
    Redo,
}

/// What a change did, for the interface.
#[derive(Clone, Debug)]
pub struct Changed {
    /// Of the edit that was made, undone or repeated. `None`: there was nothing to undo or repeat.
    pub label: Option<String>,
    pub outcome: Outcome,
    /// The records that differ now. Empty: nothing was written.
    pub changed: Vec<(RecordType, Uuid)>,
    pub skipped: Vec<Skipped>,
    /// Pages and words that an undo left alone, because they have been deleted since.
    pub skipped_pages: Vec<(RecordType, Uuid)>,
    pub warnings: Vec<Issue>,
}

#[derive(Debug)]
pub enum ChangeError {
    /// By the rules of the planner.
    Refused(EditError),
    /// The same for pages and words.
    Page(PageError),
    /// By the note that gets the block of a new task.
    Note(NoteRefusal),
    /// By the file itself.
    File(AttachmentError),
    /// The store or the app is not able to.
    Failed(CommandError),
}

impl From<StoreError> for ChangeError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Edit(error) => ChangeError::Refused(error),
            StoreError::Page(error) => ChangeError::Page(error),
            StoreError::Note(refusal) => ChangeError::Note(refusal),
            StoreError::Attachment(error) => ChangeError::File(error),
            error => ChangeError::Failed(save_error(error)),
        }
    }
}

pub struct AppState {
    /// `None` when it could not be opened, and after exit. Never handed out: whoever could write past
    /// [`AppState::change`] would leave old records in memory and old reminders in the system.
    store: Mutex<Option<Store>>,
    /// As the store has them. Taken after `store` where both are.
    records: Mutex<Result<Records, CommandError>>,
    fixed_now: Option<i64>,
    now_runs: bool,
    started: Instant,
    zone_override: Option<String>,
    zone_read: Mutex<Instant>,
    /// The directories of a fixture run, removed on exit.
    temporary: Vec<PathBuf>,
    /// Where [`LOG`] and [`NOTICE`] lie: the profile, or the temporary directory for a fixture run.
    notes: PathBuf,
    /// Of the store, for [`QUITS`] and [`TOLD`] too.
    folder: PathBuf,
    fixture: Option<String>,
    /// The first close could not be told by the system: the window says it when it is opened again.
    is_untold: AtomicBool,
    /// Since when the window is hidden in the tray.
    hidden: Mutex<Option<Instant>>,
    webview: Option<PathBuf>,
    quit: Quit,
    perf: AtomicBool,
    launch_slow: AtomicU64,
    launch_fail: AtomicBool,
    reminders: Scheduler,
    updates: Updates,
    editors: notes::Editors,
    files: files::Files,
    calendars: calendar::Calendars,
    printer: OnceLock<Printer>,
    spelling: Spelling,
    dictionaries: Option<PathBuf>,
    once: Once,
}

impl AppState {
    /// `profile` is used unless `dev` names a fixture. A store that cannot be opened is not fatal: every command then
    /// answers with the reason.
    pub fn open(profile: &Path, dev: Dev) -> Self {
        if DEV {
            remove_stale(&std::env::temp_dir(), Duration::from_secs(24 * 60 * 60));
        }
        let run = run_id();
        let temporary = dev
            .fixture
            .as_ref()
            .map(|_| std::env::temp_dir().join(format!("{TEMPORARY}{run}")));
        let dir = temporary.as_deref().unwrap_or(profile);
        // A fixture run must not read or clear the real profile's interface settings.
        let own_webview = (temporary.is_some() && dev.webview.is_none())
            .then(|| std::env::temp_dir().join(format!("{WEBVIEW}{run}")));
        remove_left(temporary.iter().chain(&own_webview));
        // A fixture run's own folder is gone before the next start could read it.
        let notes = if temporary.is_some() {
            std::env::temp_dir()
        } else {
            profile.to_path_buf()
        };
        let (store, records) = match open_session(dir, dev.fixture.as_deref()) {
            Ok((store, records)) => (Some(store), Ok(records)),
            Err(error) => (None, Err(error)),
        };
        let reminders = Scheduler::open(&dev);
        let folder = dir.to_path_buf();
        // Until `with_dictionaries`, and always in a fixture run: a folder that goes with it.
        let dictionaries = dev.dictionaries.clone();
        let packs = dictionaries.clone().unwrap_or(folder.join(DICTIONARIES));
        let spelling = Spelling::open(
            packs,
            !folder.join(UNCHECKED).exists(),
            Site::of_this_build(dev.dictionary_site()),
        );
        AppState {
            spelling,
            dictionaries,
            folder,
            fixture: dev.fixture,
            is_untold: AtomicBool::new(false),
            hidden: Mutex::new(None),
            reminders,
            updates: Updates::off(),
            editors: notes::Editors::default(),
            files: files::Files::default(),
            calendars: calendar::Calendars {
                chosen: dev.calendar_file,
                ..calendar::Calendars::default()
            },
            printer: OnceLock::new(),
            store: Mutex::new(store),
            records: Mutex::new(records),
            fixed_now: dev.now,
            now_runs: dev.now_runs,
            started: Instant::now(),
            zone_override: dev.zone,
            zone_read: Mutex::new(Instant::now()),
            webview: dev.webview.or_else(|| own_webview.clone()),
            quit: Quit::default(),
            once: Once::default(),
            perf: AtomicBool::new(dev.perf),
            launch_slow: AtomicU64::new(dev.launch_slow),
            launch_fail: AtomicBool::new(dev.launch_fail),
            temporary: temporary.into_iter().chain(own_webview).collect(),
            notes,
        }
    }

    pub fn set_printer(&self, printer: Printer) {
        let _ = self.printer.set(printer);
    }

    pub fn printer(&self) -> Option<&Printer> {
        self.printer.get()
    }

    /// Without this, updates are off.
    pub fn with_updates(self, updates: Updates) -> Self {
        AppState { updates, ..self }
    }

    /// `directory`: the app's local data. The packs lie beside the profile, so they are in no backup of it.
    pub fn with_dictionaries(self, directory: &Path) -> Self {
        if !self.temporary.is_empty() || self.dictionaries.is_some() {
            return self;
        }
        let is_on = self.spelling.status().is_on;
        let spelling = Spelling::open(
            directory.join(DICTIONARIES),
            is_on,
            Site::of_this_build(None),
        );
        AppState { spelling, ..self }
    }

    pub fn spelling(&self) -> &Spelling {
        &self.spelling
    }

    #[cfg(test)]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    #[cfg(test)]
    pub fn with_spelling(self, spelling: Spelling) -> Self {
        AppState { spelling, ..self }
    }

    /// The student's own words of these languages (DATA_MODEL §3.5a). None while the data is not open.
    pub fn own_words(&self, languages: &[String]) -> Accepted {
        let Ok(data) = self.data() else {
            return Accepted::default();
        };
        let words = data.notebook().words().into_iter();
        words
            .filter(|word| LANGUAGES.contains(&word.language.as_str()))
            .filter(|word| languages.contains(&word.language))
            .map(|word| word.word.as_str())
            .collect()
    }

    /// Of this computer, not of the planner.
    pub fn turn_spelling(&self, is_on: bool) -> std::io::Result<SpellStatus> {
        if is_on {
            self.unmark(UNCHECKED)?;
        } else {
            self.mark(UNCHECKED)?;
        }
        self.spelling.turn(is_on);
        Ok(self.spelling.status())
    }

    pub fn updates(&self) -> &Updates {
        &self.updates
    }

    /// The web view's data folder, when it is not the normal one.
    pub fn webview_dir(&self) -> Option<&Path> {
        self.webview.as_deref()
    }

    /// The first call of a `TABULA_PERF` run prints the wall clock, for the measuring script; with `TABULA_LAUNCH_SLOW`
    /// it waits before, and with `TABULA_LAUNCH_FAIL` it fails.
    pub fn mark_first_answer(&self) -> Result<(), CommandError> {
        let hold = self.launch_slow.swap(0, Ordering::Relaxed);
        if hold > 0 {
            thread::sleep(Duration::from_millis(hold));
        }
        if self.perf.swap(false, Ordering::Relaxed) {
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            eprintln!(
                "perf: first-today {}",
                now.map_or(0, |time| time.as_millis())
            );
        }
        if self.launch_fail.swap(false, Ordering::Relaxed) {
            let message = "TABULA_LAUNCH_FAIL is set.";
            return Err(CommandError::new(ErrorCode::StorageUnavailable, message));
        }
        Ok(())
    }

    pub fn reminders(&self) -> &Scheduler {
        &self.reminders
    }

    /// Once more, after the store could not be opened: the student may have put right what was wrong.
    pub fn reopen(&self) -> Result<(), CommandError> {
        // Held to the end, so that two attempts cannot open it twice.
        let mut store = self.store();
        if self.data().is_ok() {
            return Ok(());
        }
        match open_session(&self.folder, self.fixture.as_deref()) {
            Ok((opened, records)) => {
                *store = Some(opened);
                self.spelling.resume();
                *lock(&self.records) = Ok(records);
                self.reminders.data_changed();
                Ok(())
            }
            Err(error) => {
                *lock(&self.records) = Err(error.clone());
                Err(error)
            }
        }
    }

    pub fn data(&self) -> Result<Records, CommandError> {
        lock(&self.records).clone()
    }

    fn store(&self) -> MutexGuard<'_, Option<Store>> {
        lock(&self.store)
    }

    /// The only way to change the records. Runs one step on the newest ones, stores it, and then makes the result what
    /// [`AppState::data`] gives and tells the reminders. After an error this step has changed nothing.
    pub fn change(&self, step: Step<'_>) -> Result<Changed, ChangeError> {
        let mut store = self.store();
        let before = self.data().map_err(ChangeError::Failed)?;
        let store = self.writable(&mut store).map_err(ChangeError::Failed)?;
        let done = write(store, &before.0, &self.calendar(), self.now(), step);
        let (session, changed) = match done {
            Ok(done) => done,
            Err(error) => {
                // Does not happen while this is the only writer. Without new records every later change would fail too.
                if matches!(error, StoreError::Changed)
                    && let Ok(session) = store.session()
                {
                    self.replace(session);
                }
                return Err(error.into());
            }
        };
        if !changed.changed.is_empty() {
            self.replace(session);
        }
        Ok(changed)
    }

    /// Before the data of a file goes in (SECURITY §7). Without it nothing is imported.
    pub fn back_up_before_import(&self) -> Result<(), CommandError> {
        let store = self.store();
        let closed = || CommandError::new(ErrorCode::StorageUnavailable, "The data is closed.");
        let store = store.as_ref().ok_or_else(closed)?;
        let backup = store.backup(Reason::Import, self.now());
        backup.map(drop).map_err(store_error)
    }

    /// The store, if anything may be written now.
    fn writable<'a>(&self, store: &'a mut Option<Store>) -> Result<&'a mut Store, CommandError> {
        let refuse = |message| CommandError::new(ErrorCode::StorageUnavailable, message);
        if self.fixed_now.is_some() && self.temporary.is_empty() {
            // Its clock would stay in the student's records and win against later edits.
            return Err(refuse(
                "Nothing is saved while TABULA_NOW is set without a fixture.",
            ));
        }
        store.as_mut().ok_or_else(|| refuse("The data is closed."))
    }

    /// Newer records for everybody who reads them, and the only place that tells the reminders.
    fn replace(&self, session: Session) {
        *lock(&self.records) = Ok(Records(Arc::new(session)));
        self.reminders.data_changed();
        self.editors.tend_soon();
    }

    /// The labels of the edits that an undo and a redo would take next.
    pub fn undo_labels(&self) -> Result<(Option<String>, Option<String>), CommandError> {
        self.data()?;
        let labels = self.store().as_ref().map(Store::undo_labels);
        labels.unwrap_or(Ok((None, None))).map_err(store_error)
    }

    pub fn search(&self, query: &str, limit: usize) -> Result<SearchResults, CommandError> {
        self.data()?;
        let unavailable =
            || CommandError::new(ErrorCode::SearchUnavailable, "Search is not available.");
        let store = self.store();
        let store = store.as_ref().ok_or_else(unavailable)?;
        store.search(query, limit).map_err(|error| {
            store_error(error);
            unavailable()
        })
    }

    pub fn page_texts(&self) -> Result<Vec<(String, String)>, CommandError> {
        self.data()?;
        let store = self.store();
        let texts = store.as_ref().map(Store::page_texts);
        texts.unwrap_or_else(|| Ok(Vec::new())).map_err(store_error)
    }

    /// See [`Store::links_to`].
    pub fn links_to(&self, page: Uuid) -> Result<Vec<(String, u32, String)>, CommandError> {
        self.data()?;
        let store = self.store();
        let links = store.as_ref().map(|store| store.links_to(page));
        links.unwrap_or_else(|| Ok(Vec::new())).map_err(store_error)
    }

    /// As they are in the file.
    #[cfg(test)]
    pub fn stored(&self) -> Database {
        let store = self.store();
        store.as_ref().expect("open").load().expect("records")
    }

    #[cfg(test)]
    pub fn clock(&self) -> tabula_core::sync::HybridLogicalClock {
        self.data().expect("records").0.clock().clone()
    }

    /// Milliseconds since 1970.
    pub fn now(&self) -> i64 {
        let millis = |duration: Duration| i64::try_from(duration.as_millis()).unwrap_or(i64::MAX);
        match self.fixed_now {
            Some(now) if self.now_runs => now.saturating_add(millis(self.started.elapsed())),
            Some(now) => now,
            None => SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, millis),
        }
    }

    /// Made anew for every question, so that a change of the system's zone counts.
    pub fn calendar(&self) -> Calendar {
        let data = self.data().ok();
        let settings = data.as_ref().map(|data| &data.settings);
        let fixed = settings.and_then(|settings| match &settings.time_zone_mode {
            TimeZoneMode::Fixed { identifier } => Some(identifier.as_str()),
            _ => None,
        });
        let name = self.zone_override.as_deref().or(fixed);
        self.forget_system_zone();
        // shortcut: the locale's first weekday is taken to be Monday; read it from the OS when the settings screen comes.
        let first = settings.and_then(|settings| settings.week_start_override);
        calendar(zone(name), first.unwrap_or(Weekday::Monday))
    }

    /// `jiff` keeps the system's zone for five minutes; here a change counts after [`ZONE_AGE`].
    fn forget_system_zone(&self) {
        let mut read = lock(&self.zone_read);
        if read.elapsed() >= ZONE_AGE {
            jiff::tz::reset_system_time_zone_cache();
            *read = Instant::now();
        }
    }

    /// Indexes what waits for the search, then does the idle work of the store README.
    pub fn maintain(&self) {
        loop {
            // A statement of its own: the store must not stay locked while this waits.
            let done = self.store().as_mut().map(Store::catch_up_search);
            let Some(done) = done else {
                if self.data().is_ok() {
                    return; // closed
                }
                thread::sleep(ZONE_AGE); // not opened yet, see `reopen`
                continue;
            };
            match done {
                Ok(true) => {
                    self.editors.tend_soon();
                    break;
                }
                Ok(false) => thread::yield_now(),
                Err(error) => return log(&error),
            }
        }
        drop(self.tidied_copies());
        if !self.temporary.is_empty() {
            return;
        }
        // shortcut: "idle" is one minute after the start; watch for input when the app can write.
        thread::sleep(Duration::from_secs(60));
        self.check_if_due();
        // The app can stay in the tray for weeks.
        while self.keep_a_day_or_wait() {
            thread::sleep(Duration::from_secs(60 * 60));
        }
    }

    /// False: closed for good. Closed for an update that may not take place is not.
    fn keep_a_day_or_wait(&self) -> bool {
        self.keep_a_day() || self.data().is_err()
    }

    /// The backup of the day, and what is thrown away after it. False: the store is closed.
    fn keep_a_day(&self) -> bool {
        let Some(reader) = self.store().as_ref().map(Store::reader) else {
            return false;
        };
        // Not through the store: a note is written to meanwhile.
        let backup =
            reader.and_then(|reader| reader.daily_backup(&Retention::default(), self.now()));
        let is_new = matches!(backup, Ok(Some(_)));
        if let Some(store) = self.store().as_mut() {
            let kept = match backup {
                Ok(Some((_, true))) => store.repair_at_next_start(),
                Ok(_) => Ok(()),
                Err(error) => Err(error),
            };
            let expired = kept.and_then(|()| match is_new {
                true => store.expire_journals(self.now()).map(|_| ()),
                false => Ok(()),
            });
            if let Err(error) = expired {
                log(&error);
            }
        }
        if is_new {
            match self.empty_trash() {
                Ok(kept) if !kept.is_empty() => {
                    eprintln!("trash: {} pages kept, they have changed files", kept.len());
                }
                Ok(_) => {}
                Err(error) => log(&error),
            }
            self.clean_files();
        }
        self.files.drop_abandoned();
        true
    }

    /// The check of the whole file after a crash.
    fn check_if_due(&self) {
        let reader = match self.store().as_ref() {
            Some(store) if store.check_is_due() => store.reader().ok(),
            _ => None,
        };
        let checked = reader.map(|reader| reader.check());
        let Some(Err(error)) = checked else {
            return;
        };
        log(&error);
        if matches!(error, StoreError::SearchIndex(_))
            && let Some(store) = self.store().as_ref()
            && let Err(error) = store.repair_at_next_start()
        {
            log(&error);
        }
    }

    /// Writes why the app is leaving, for the log and for the next start. Best effort.
    pub fn leave_note(&self, why: &str) {
        eprintln!("watch: {why}");
        let _ = std::fs::create_dir_all(&self.notes);
        let log = std::fs::File::options()
            .create(true)
            .append(true)
            .open(self.notes.join(LOG));
        if let Ok(mut log) = log {
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            let _ = writeln!(log, "{} {why}", now.map_or(0, |time| time.as_secs()));
        }
        let _ = std::fs::write(self.notes.join(NOTICE), "");
    }

    /// Whether the last run left a notice. It is true once.
    pub fn take_notice(&self) -> bool {
        std::fs::remove_file(self.notes.join(NOTICE)).is_ok()
    }

    /// Whether closing the window leaves Tabula in the tray: the choice of the student, at first yes.
    pub fn keeps_running(&self) -> bool {
        !self.folder.join(QUITS).exists()
    }

    pub fn set_keeps_running(&self, keeps_running: bool) -> std::io::Result<()> {
        self.unmark(QUITS)?;
        if keeps_running {
            return Ok(());
        }
        self.mark(QUITS)
    }

    fn unmark(&self, name: &str) -> std::io::Result<()> {
        match std::fs::remove_file(self.folder.join(name)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn mark(&self, name: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        std::fs::write(self.folder.join(name), "")
    }

    /// The first close into the tray says so, once. May wait for the system: not for the main thread.
    pub fn tell_it_stays(&self) {
        if self.folder.join(TOLD).exists() {
            return;
        }
        if self.reminders.tell_it_stays() {
            // Best effort: at worst it is said again.
            let _ = self.mark(TOLD);
        } else {
            self.is_untold.store(true, Ordering::Relaxed);
        }
    }

    /// The same, for the window that is opened again, when the system did not say it. Once.
    pub fn take_untold(&self) -> Option<String> {
        if !self.is_untold.swap(false, Ordering::Relaxed) {
            return None;
        }
        let _ = self.mark(TOLD);
        Some(self.reminders.words_for_staying().join(". "))
    }

    pub fn once(&self) -> &Once {
        &self.once
    }

    pub fn quit(&self) -> &Quit {
        &self.quit
    }

    pub fn set_hidden(&self, is_hidden: bool) {
        *lock(&self.hidden) = is_hidden.then(Instant::now);
    }

    /// How long no window has been visible. `None`: one is, or the first is still being made.
    pub fn hidden_for(&self) -> Option<Duration> {
        lock(&self.hidden).map(|since| since.elapsed())
    }

    /// Before an update, once no save is under way: the verified backup. `false`: no data is open.
    pub fn back_up(&self, patience: Duration) -> Result<bool, UpdateError> {
        let start = Instant::now();
        let store = loop {
            match self.store.try_lock() {
                Ok(store) => break store,
                Err(TryLockError::Poisoned(store)) => break store.into_inner(),
                Err(TryLockError::WouldBlock) if start.elapsed() >= patience => {
                    return Err(UpdateError::Busy);
                }
                Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(20)),
            }
        };
        let Some(store) = store.as_ref() else {
            return Ok(false);
        };
        store.backup(Reason::Update, self.now()).map_err(|error| {
            log(&error);
            UpdateError::Backup
        })?;
        Ok(true)
    }

    /// Closes everything as at the end, while the app still runs. [`AppState::reopen`] takes it back.
    pub fn pause(&self) {
        self.files.stop_uploads();
        self.spelling.stop();
        self.reminders.finish(self);
        let mut store = self.store();
        let closed = CommandError::new(ErrorCode::StorageUnavailable, "Tabula is being updated.");
        *lock(&self.records) = Err(closed);
        drop(store.take());
    }

    /// Closes the store, so that the next start does not count as one after a crash.
    pub fn close(&self) {
        self.files.stop_uploads();
        self.spelling.stop();
        drop(self.store().take());
        // The web view's processes let go of its files a moment after the window is gone. Best effort: what stays
        // lies in the temporary directory and goes with [`remove_stale`].
        for dir in &self.temporary {
            for _ in 0..20 {
                if std::fs::remove_dir_all(dir).is_ok() || !dir.exists() {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One step, stored. The session is `before` when nothing was written.
fn write(
    store: &mut Store,
    before: &Session,
    calendar: &Calendar,
    now: i64,
    step: Step<'_>,
) -> Result<(Session, Changed), StoreError> {
    let done = |label: Option<&str>, changed, warnings| Changed {
        label: label.map(str::to_owned),
        outcome: Outcome::Done,
        changed,
        skipped: Vec::new(),
        skipped_pages: Vec::new(),
        warnings,
    };
    let undone = match step {
        Step::Edit(label, change) => {
            let edit = before.edit(calendar, now, change)?;
            let changed = done(label, edit.changed(), edit.warnings.clone());
            return Ok((store.save_edit(edit, label, now)?, changed));
        }
        Step::EditInNote(label, change, block) => {
            let edit = before.edit(calendar, now, change)?;
            let changed = done(Some(label), edit.changed(), edit.warnings.clone());
            let session = store.create_linked_task(edit, Some(block.clone()), label, now)?;
            return Ok((session, changed));
        }
        Step::Notebook(label, change) => {
            let edit = before.edit_notebook(now, change)?;
            let changed = done(label, edit.changed(), Vec::new());
            return Ok((store.save_notebook(edit, label, now)?, changed));
        }
        Step::Purge(page) => {
            let (session, gone) = store.purge_page(before, page, now)?;
            return Ok((session, done(None, gone, Vec::new())));
        }
        Step::Attach(new) => {
            let added = vec![(RecordType::Attachment, new.id)];
            let session = store.add_attachment(before, new, now)?;
            return Ok((session, done(None, added, Vec::new())));
        }
        Step::CopyAttachments(page, ids) => {
            let (session, added) = store.copy_attachments(before, page, ids, now)?;
            let added = added.into_iter().map(|id| (RecordType::Attachment, id));
            return Ok((session, done(None, added.collect(), Vec::new())));
        }
        Step::Undo => store.undo(before, now)?,
        Step::Redo => store.redo(before, now)?,
    };
    let Some(undone) = undone else {
        let nothing = Changed {
            label: None,
            outcome: Outcome::NothingLeft,
            changed: Vec::new(),
            skipped: Vec::new(),
            skipped_pages: Vec::new(),
            warnings: Vec::new(),
        };
        return Ok((before.clone(), nothing));
    };
    let changed = Changed {
        label: Some(undone.label),
        outcome: undone.outcome,
        changed: undone.changed,
        skipped: undone.skipped,
        skipped_pages: undone.skipped_pages,
        warnings: undone.warnings,
    };
    Ok((undone.session, changed))
}

pub fn zone(name: Option<&str>) -> TimeZone {
    name.and_then(|name| TimeZone::get(name).ok())
        .unwrap_or_else(TimeZone::system)
}

pub fn calendar(zone: TimeZone, first_weekday: Weekday) -> Calendar {
    let offset = move |seconds| match Timestamp::from_second(seconds) {
        Ok(instant) => zone.to_offset(instant).seconds(),
        Err(_) => 0,
    };
    Calendar::new(offset, first_weekday)
}

/// Only builds with the switches hold the path of the repository.
#[cfg(not(any(debug_assertions, feature = "dev-switches")))]
pub fn fixture(_name: &str) -> Result<Database, CommandError> {
    Err(CommandError::new(
        ErrorCode::InvalidArgument,
        "Unknown fixture.",
    ))
}

#[cfg(any(debug_assertions, feature = "dev-switches"))]
pub fn fixture(name: &str) -> Result<Database, CommandError> {
    let invalid = || CommandError::new(ErrorCode::InvalidArgument, "Unknown fixture.");
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(invalid());
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/mobile-golden")
        .join(format!("{name}.database.json"));
    let bytes = std::fs::read(path).map_err(|_| invalid())?;
    Database::open(&bytes).map_err(|_| invalid())
}

/// Names the folders of a fixture run: by the process, so that `scripts/test-copy.mjs` finds them. The tests are many runs in
/// one process, and a test that keeps its folder must not stand in the way of the others.
fn run_id() -> String {
    if cfg!(test) {
        return getrandom::u64().expect("a number").to_string();
    }
    std::process::id().to_string()
}

/// The system gives a process ID again. What lies under ours before we begin is of a run that was killed: its lock went with
/// it, its data did not, and would be taken for this run's. For fixture runs only.
fn remove_left<'a>(folders: impl Iterator<Item = &'a PathBuf>) {
    for folder in folders {
        // Best effort, as at the end.
        let _ = std::fs::remove_dir_all(folder);
    }
}

/// The exact form of a fixture run's folders: a prefix and digits.
fn is_fixture_folder(name: &str) -> bool {
    [TEMPORARY, WEBVIEW].iter().any(|prefix| {
        name.strip_prefix(prefix)
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))
    })
}

/// Removes what killed fixture runs left in `directory`: stores older than `age` that no instance holds.
fn remove_stale(directory: &Path, age: Duration) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        // Before anything is opened: the lock of another program's store must never be taken, even briefly.
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !is_fixture_folder(&name) {
            continue;
        }
        let modified = entry.metadata().and_then(|data| data.modified());
        let is_old = modified.is_ok_and(|time| time.elapsed().is_ok_and(|elapsed| elapsed >= age));
        // The lock of `tabula-store`: taken while a store is open. Web view data is held by its run's store.
        let store = match name.strip_prefix(WEBVIEW) {
            Some(id) => directory.join(format!("{TEMPORARY}{id}")),
            None => entry.path(),
        };
        let lock = std::fs::File::options()
            .read(true)
            .write(true)
            .open(store.join("tabula.lock"));
        let is_held = lock.is_ok_and(|file| file.try_lock().is_err());
        if is_old && !is_held {
            // Best effort: it lies in the temporary directory.
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

fn open_session(dir: &Path, fixture: Option<&str>) -> Result<(Store, Records), CommandError> {
    let mut store = open_store(dir, fixture)?;
    if let Err(error) = store.retry_quarantined(notes::UNREADABLE) {
        log(&error); // those notes stay read-only
    }
    let session = store.session().map_err(store_error)?;
    Ok((store, Records(Arc::new(session))))
}

fn open_store(dir: &Path, name: Option<&str>) -> Result<Store, CommandError> {
    let unavailable = || {
        CommandError::new(
            ErrorCode::StorageUnavailable,
            "The data could not be opened.",
        )
    };
    let records = name
        .filter(|name| *name != "empty")
        .map(fixture)
        .transpose()?;
    std::fs::create_dir_all(dir).map_err(|_| unavailable())?;
    let mut random = [0; 24];
    getrandom::fill(&mut random).map_err(|_| unavailable())?;
    let (id, node) = random.split_at(16);
    let device = Device {
        id: Uuid::from_random(id.try_into().map_err(|_| unavailable())?),
        hlc_node: u64::from_le_bytes(node.try_into().map_err(|_| unavailable())?),
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
    let mut store = Store::open(dir, device, now).map_err(store_error)?;
    if let Some(records) = records {
        store.import(&records, now).map_err(store_error)?;
    }
    Ok(store)
}

/// The store's own texts can name files, so the interface gets its own.
pub fn store_error(error: StoreError) -> CommandError {
    log(&error);
    let (code, message) = match error {
        StoreError::Damaged(_) => (ErrorCode::StorageDamaged, "The data file is damaged."),
        StoreError::Missing => (ErrorCode::StorageMissing, "The data file is missing."),
        StoreError::InUse => (ErrorCode::StorageInUse, "The data is already open."),
        StoreError::NewerSchema { .. } => (
            ErrorCode::StorageNewer,
            "The data was written by a newer version of the app.",
        ),
        StoreError::OlderFile { .. } => (
            ErrorCode::StorageOlderFile,
            "The data file is older than the last one saved.",
        ),
        _ => (ErrorCode::StorageUnavailable, "The data could not be read."),
    };
    CommandError::new(code, message)
}

/// Like [`store_error`], for a change that was not stored.
fn save_error(error: StoreError) -> CommandError {
    let is_full = matches!(error, StoreError::DiskFull);
    let error = store_error(error);
    let message = match error.code {
        ErrorCode::StorageUnavailable if is_full => "The disk is full. The change was not saved.",
        ErrorCode::StorageUnavailable => "The change was not saved.",
        _ => error.message,
    };
    CommandError::new(error.code, message)
}

/// Debug builds only: the text can hold a path.
fn log(error: &StoreError) {
    if cfg!(debug_assertions) {
        eprintln!("store: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_that_were_read_again_are_told_too() {
        let own = tempfile::tempdir().expect("folder");
        let dir = own.path().join("profile");
        let state = AppState::open(&dir, Dev::default());
        let told = || state.reminders.told.load(Ordering::Relaxed);
        let week_start = |day| {
            move |edit: &mut Editing| edit.settings(|all| all.week_start_override = Some(day))
        };
        // A write that the state does not know of.
        let old = state.data().expect("records");
        let edit = old
            .0
            .edit(&state.calendar(), 1, week_start(Weekday::Sunday));
        let edit = edit.expect("allowed");
        let saved = state
            .store()
            .as_mut()
            .map(|store| store.save_edit(edit, "test", 1));
        assert!(saved.is_some_and(|saved| saved.is_ok()));

        let next = week_start(Weekday::Saturday);
        let error = state.change(Step::Edit(Some("test"), &next));
        assert!(matches!(error, Err(ChangeError::Failed(_))));
        let start = || state.data().expect("records").settings.week_start_override;
        assert_eq!((start(), told()), (Some(Weekday::Sunday), 1));
        state
            .change(Step::Edit(Some("test"), &next))
            .expect("saved");
        assert_eq!((start(), told()), (Some(Weekday::Saturday), 2));
        state.close();
    }

    #[test]
    fn a_store_that_could_not_be_opened_is_opened_when_it_can_be() {
        let own = tempfile::tempdir().expect("folder");
        let dir = own.path().join("profile");
        // A file where the folder should be.
        std::fs::write(&dir, "").expect("file");
        let state = Arc::new(AppState::open(&dir, Dev::default()));
        assert!(state.data().is_err());
        // It waits for the store, and must let others at it meanwhile.
        let waiting = state.clone();
        thread::spawn(move || waiting.maintain());
        thread::sleep(Duration::from_millis(100));
        let begun = Instant::now();
        assert_eq!(
            state.reopen().expect_err("still in the way").code,
            ErrorCode::StorageUnavailable
        );
        std::fs::remove_file(&dir).expect("clear");
        state.reopen().expect("opened");
        assert!(state.data().is_ok());
        state.reopen().expect("nothing to do");
        assert!(begun.elapsed() < ZONE_AGE);
        // In use by another copy, with that reason.
        let other = AppState::open(&dir, Dev::default());
        assert_eq!(
            other.reopen().expect_err("in use").code,
            ErrorCode::StorageInUse
        );
        state.close();
        other.reopen().expect("free again");
        other.close();
    }

    #[test]
    fn the_backup_of_the_day_goes_on_after_an_installation_that_failed() {
        const DAY: i64 = 24 * 60 * 60 * 1000;
        let own = tempfile::tempdir().expect("folder");
        let dir = own.path().join("profile");
        let mut state = AppState::open(&dir, Dev::default());
        let count = |state: &AppState| state.backup_times().len();
        let start = 1_800_000_000_000;
        state.fixed_now = Some(start);
        assert!(state.keep_a_day_or_wait());
        assert_eq!(state.back_up(Duration::ZERO), Ok(true));
        let before = state.backup_times();
        assert_eq!(before.len(), 2, "of the day and before the update");
        state.pause();
        // The hourly look falls into the installation, on the next day.
        state.fixed_now = Some(start + DAY);
        assert!(state.keep_a_day_or_wait(), "it must look again later");
        assert_eq!(count(&state), 2);
        state.reopen().expect("the installer did not start");
        assert!(state.keep_a_day_or_wait());
        let after = state.backup_times();
        assert_eq!(after.len(), 3);
        assert!(before.iter().all(|time| after.contains(time)));
        state.close();
        assert!(!state.keep_a_day_or_wait(), "closed for good");
    }

    #[test]
    fn closing_keeps_running_until_the_student_chooses_and_is_told_once() {
        let own = tempfile::tempdir().expect("folder");
        let dir = own.path().join("profile");
        let state = AppState::open(&dir, Dev::default());
        assert!(state.keeps_running());
        for choice in [false, false, true, true] {
            state.set_keeps_running(choice).expect("saved");
            assert_eq!(state.keeps_running(), choice);
        }
        state.tell_it_stays();
        assert!(state.folder.join(TOLD).exists() && state.take_untold().is_none());
        state.is_untold.store(true, Ordering::Relaxed);
        let words = state.take_untold().expect("said in the window instead");
        assert!(words.starts_with("Tabula keeps running. ") && state.take_untold().is_none());

        assert!(state.hidden_for().is_none());
        state.set_hidden(true);
        assert!(state.hidden_for().is_some());
        state.set_hidden(false);
        assert!(state.hidden_for().is_none());
        state.close();
    }

    #[test]
    fn only_old_fixture_stores_that_nobody_holds_are_removed() {
        let own = tempfile::tempdir().expect("folder");
        let root = own.path();
        let make = |name: &str| {
            let directory = root.join(name);
            std::fs::create_dir_all(&directory).expect("directory");
            std::fs::write(directory.join("tabula.lock"), "").expect("lock file");
            directory
        };
        let (left, held) = (make("tabula-fixture-1"), make("tabula-fixture-2"));
        // Not the app's own: the name is checked before a lock file is touched.
        let others = [
            "x",
            "tabula-fixture-",
            "tabula-fixture-abc",
            "tabula-fixture-123x",
        ]
        .map(make);
        // Web view data has no lock file of its own: its run's store speaks for it.
        let web = |id: &str| {
            let directory = root.join(format!("tabula-webview-{id}"));
            std::fs::create_dir_all(&directory).expect("directory");
            directory
        };
        let (left_web, held_web) = (web("1"), web("2"));
        let lock = std::fs::File::options()
            .write(true)
            .open(held.join("tabula.lock"))
            .expect("open");
        lock.try_lock().expect("lock");

        remove_stale(root, Duration::from_secs(3600));
        assert!(left.exists(), "too young");
        remove_stale(root, Duration::ZERO);
        assert!(!left.exists() && held.exists());
        assert!(!left_web.exists() && held_web.exists(), "held by its run");
        assert!(others.iter().all(|directory| directory.exists()));
        drop(lock);
    }

    /// A run that was killed had the process ID that we have now.
    #[test]
    fn what_an_earlier_run_with_our_id_left_is_not_ours() {
        let own = tempfile::tempdir().expect("folder");
        let left = own
            .path()
            .join(format!("{TEMPORARY}{}", std::process::id()));
        let (store, records) = open_session(&left, Some("secondary")).expect("opened");
        assert!(!records.tasks.is_empty());
        let begun = || open_session(&left, Some("empty")).map(|(_, records)| records.tasks.len());
        // While its owner lives the lock holds; the file alone, without an owner, holds nobody up.
        assert_eq!(begun().expect_err("held").code, ErrorCode::StorageInUse);
        store.search("x", 1).expect("still whole");
        drop(store);
        assert!(left.join("tabula.lock").exists());
        assert!(begun().expect("free") > 0, "but the data is still there");

        remove_left([&left].into_iter());
        assert_eq!(begun().expect("new"), 0);
    }

    #[test]
    fn a_window_position_is_second_or_two_whole_numbers() {
        for value in ["second", "second ", " second\t"] {
            assert_eq!(WindowAt::parse(value), Some(WindowAt::Second));
        }
        for (value, x, y) in [
            ("60,40", 60, 40),
            ("100,-1100", 100, -1100),
            (" -5, 7 ", -5, 7),
        ] {
            assert_eq!(WindowAt::parse(value), Some(WindowAt::Position(x, y)));
        }
        for value in [
            "",
            " ",
            "nonsense",
            "100",
            "1,2,3",
            "1.5,2",
            "x,y",
            ",",
            "99999999999,0",
        ] {
            assert_eq!(WindowAt::parse(value), None, "{value}");
        }
    }

    #[test]
    fn only_the_prefix_and_digits_name_a_fixture_folder() {
        assert!(is_fixture_folder("tabula-fixture-123"));
        assert!(is_fixture_folder("tabula-webview-123"));
        for name in [
            "x",
            "tabula-stale-1",
            "tabula-fixture-",
            "tabula-fixture-abc",
            "tabula-fixture-123x",
            "a-tabula-fixture-1",
        ] {
            assert!(!is_fixture_folder(name), "{name}");
        }
    }
}
