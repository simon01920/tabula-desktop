// SPDX-License-Identifier: AGPL-3.0-only
//! Automatic updates, `docs/specs/UPDATES.md`: looking for a version, downloading and checking it, installing it when
//! nobody uses the app, and finding a repaired version when this one does not start.
//!
//! `core` decides, this file does the work, `system` holds what touches the computer. `start` comes before everything
//! else in the process, `guard` runs beside an installation. A build without the three public keys, and every
//! development build, does nothing at all: [`UpdateState::Disabled`].

mod core;
mod fake;
pub mod guard;
mod manifest;
pub(crate) mod net;
pub(crate) mod record;
mod recovery;
pub mod site;
mod start;
mod status;
mod system;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use reqwest::Url;
use semver::Version;
use serde::Deserialize;
use tauri::async_runtime::{self, JoinHandle};
use tauri::{AppHandle, Emitter, Runtime};
use tauri_plugin_updater::Update;

use crate::state::{DEV, Dev};
use core::{ASKING, Candidate, Core, Facts, HOUR, PREPARE, REPEAT, Stop, Work};
use manifest::{Keys, Manifest, Notes, Refusal, TARGET, notes_in};
use net::{Limits, Transport};
use record::{Record, write_whole};
use site::{RELEASES, Site};
pub use start::Place;
use start::{Arguments, Lock, Occasion};
pub use status::*;
use system::{Computer, System};

/// At most four times a second.
const PROGRESS: Duration = Duration::from_millis(250);
/// Of one download, before it is left to the student.
const ATTEMPTS: usize = 3;
/// Besides three times the file: the copy in memory, the installer's and the new program.
const SPARE_SPACE: u64 = 200 * 1024 * 1024;

/// What leaves this module.
enum Out<'a> {
    Changed(&'a UpdateStatus),
    Prepare(&'a UpdatePrepare),
    Open(&'a str),
    /// The student is asked something: the window must be there.
    Show,
    /// The app ends.
    End,
}

type Tell = Box<dyn Fn(Out<'_>) + Send + Sync>;

/// All that a real updater needs.
struct Setup {
    system: Box<dyn System>,
    keys: Option<Keys>,
    /// Of the manifests, per channel, in the order they are asked.
    stable: Vec<String>,
    beta: Vec<String>,
    /// `updates/`, for `state.json` and the file that waits.
    directory: PathBuf,
    current: Version,
    /// The database version this build writes.
    schema: u32,
    /// The folder of the student's database.
    profile: PathBuf,
    /// In seconds.
    built_at: i64,
    transport: Transport,
    tick: Duration,
    resting: Duration,
}

enum Kind {
    Off,
    Fake(Duration),
    Real(Box<Setup>, Box<Keys>),
}

struct Shared {
    kind: Kind,
    core: Mutex<Core>,
    tell: Tell,
    /// The present check, download or preparation, with its number.
    task: Mutex<Option<(u64, JoinHandle<()>)>>,
    is_started: AtomicBool,
    /// Of the interface, once it has said so.
    language: Mutex<Option<String>>,
    /// Held as long as the program runs.
    _lock: Option<Lock>,
}

#[derive(Clone)]
pub struct Updates(Arc<Shared>);

/// A version of the past, from `notes.json`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Past {
    version: String,
    published_at: i64,
    notes: Notes,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn running() -> Version {
    env!("CARGO_PKG_VERSION").parse().expect("Cargo checks it")
}

/// What the marks said about this start, and what it needs from them.
#[derive(Default)]
pub struct Begun {
    site: Option<Site>,
    lock: Option<Lock>,
    /// Without a window: the update was installed from the tray.
    pub is_hidden: bool,
    failed: Option<Version>,
    installs: bool,
    pub place: Option<Place>,
}

/// The app's local data folder, as Tauri names it. Needed before there is a Tauri.
fn data_folder(config: &tauri::Config) -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join(&config.identifier))
}

/// The first thing the program does. Does not return when this start is none: while an update is being installed, or when
/// the student leaves the recovery mode.
pub fn begin(context: &tauri::Context) -> Begun {
    let (config, version) = (context.config(), &context.package_info().version);
    let Some(directory) = data_folder(config) else {
        return Begun::default();
    };
    let Some(site) = Site::of(config, &directory) else {
        return Begun::default();
    };
    match Lock::take(&directory.join("updates")) {
        Ok(Some(lock)) => decide(site, lock, &directory, version, true),
        // Another copy runs: this start is handed to it. If not, `begin_late` decides.
        _ => Begun {
            site: Some(site),
            ..Begun::default()
        },
    }
}

/// For a start that no running copy took over although the lock was held: it was just being given back.
pub fn begin_late(mut begun: Begun, app: &AppHandle) -> Begun {
    if begun.lock.is_some() {
        return begun;
    }
    let (Some(site), Some(directory)) = (begun.site.take(), data_folder(app.config())) else {
        return begun;
    };
    match Lock::wait(&directory.join("updates"), Duration::from_secs(5)) {
        Ok(Some(lock)) => decide(site, lock, &directory, &app.package_info().version, false),
        // Somebody works on this installation: the recovery mode, whose dialog is on the screen. No second Tabula beside it.
        Ok(None) => std::process::exit(0),
        // The folder cannot be used. That must not keep the app from starting.
        Err(_) => Begun {
            site: Some(site),
            ..begun
        },
    }
}

fn decide(site: Site, lock: Lock, directory: &Path, version: &Version, may_recover: bool) -> Begun {
    let folder = directory.join("updates");
    let mut record = Record::load(&folder);
    let arguments = Arguments::read(std::env::args());
    let kind = start::begin(&mut record, version, now(), arguments);
    let place = record.place.take();
    let saved = |record: &Record| {
        if let Err(error) = record.save(&folder) {
            eprintln!("updates: state not saved: {}", error.kind());
        }
    };
    let begun = match kind {
        start::Kind::Updating => {
            drop(lock);
            crate::reminders::say(&["Tabula Desktop".to_owned(), recovery::updating()]);
            std::process::exit(0);
        }
        start::Kind::Recovery if may_recover => {
            saved(&record);
            recover(site, &folder, directory);
            // One ordinary start, in a process that has not opened anything yet. Should it fail, this dialog comes again.
            let mut record = Record::load(&folder);
            if let Some(crashes) = &mut record.crashes {
                crashes.count = 1;
            }
            saved(&record);
            drop(lock);
            let program = std::env::current_exe();
            let _ = program.and_then(|program| std::process::Command::new(program).spawn());
            std::process::exit(0);
        }
        start::Kind::Recovery => {
            start::mark_start(&mut record, version, now(), false);
            Begun::default()
        }
        start::Kind::Ordinary {
            is_hidden,
            failed,
            installs,
        } => Begun {
            is_hidden,
            failed,
            installs,
            ..Begun::default()
        },
    };
    saved(&record);
    site::break_at(site::Point::Start, directory, version);
    Begun {
        site: Some(site),
        lock: Some(lock),
        place,
        ..begun
    }
}

/// The recovery mode. Returns when the student wants to start anyway.
fn recover(site: Site, folder: &Path, directory: &Path) {
    // Without a window. If not even that works, the dialog offers the download page and the data.
    let app = tauri::Builder::default().build(crate::context());
    let updates = app.as_ref().ok().and_then(|app| {
        let begun = Begun {
            site: Some(site),
            ..Begun::default()
        };
        let handle = app.handle();
        let profile = directory.join("profile");
        // There is neither a window nor an icon.
        let hands = Hands {
            show: |_| {},
            tray: |_, _| {},
            end: |app| app.exit(0),
        };
        let updates = open(handle, directory, &profile, &Dev::default(), begun, hands);
        matches!(updates.0.kind, Kind::Real(..)).then_some(updates)
    });
    let repair = updates.map(|updates| Repairing {
        updates,
        found: Mutex::new(None),
    });
    let repair = repair
        .as_ref()
        .map(|repair| repair as &dyn recovery::Repair);
    recovery::run(repair, folder.parent().unwrap_or(folder));
}

struct Repairing {
    updates: Updates,
    found: Mutex<Option<Candidate>>,
}

impl recovery::Repair for Repairing {
    fn look(&self) -> Result<Option<(Version, i64)>, ()> {
        let Kind::Real(setup, keys) = &self.updates.0.kind else {
            return Err(());
        };
        let limit = setup.transport.limits.manifest;
        let manifest = async_runtime::block_on(self.updates.look(setup, keys, limit));
        let Some(manifest) = manifest.map_err(|_| ())? else {
            return Ok(None);
        };
        let facts = setup.facts(self.updates.languages());
        let mut found = None;
        self.updates.step(|core, now| {
            found = core.repair(&manifest, &facts, now);
            None
        });
        let answer = found
            .as_ref()
            .map(|found| (found.version.clone(), found.offer.bytes));
        *lock(&self.found) = found;
        Ok(answer)
    }

    fn may_install(&self) -> bool {
        match &self.updates.0.kind {
            Kind::Real(setup, _) => !setup.system.is_administrator(),
            _ => false,
        }
    }

    fn install(&self) -> Result<(), ()> {
        if !self.may_install() {
            return Err(());
        }
        let (Kind::Real(setup, keys), Some(candidate)) =
            (&self.updates.0.kind, lock(&self.found).clone())
        else {
            return Err(());
        };
        let run = lock(&self.updates.0.core).run;
        let fetched = async_runtime::block_on(self.updates.fetch(setup, keys, &candidate, run));
        fetched.map_err(|_| ())?;
        self.updates.step(|core, now| {
            core.repaired(candidate, now);
            None
        });
        self.updates.install_at_once(Occasion::Repair);
        Err(())
    }
}

/// What the app lends: it owns window and tray.
pub struct Hands<R: Runtime> {
    /// Brings the window to the student.
    pub show: fn(&AppHandle<R>),
    /// Takes the tray icon away for good, or brings it back.
    pub tray: fn(&AppHandle<R>, bool),
    /// Ends the app.
    pub end: fn(&AppHandle<R>),
}

/// For the app. `directory`: its local data folder. `profile`: that of the database, which may not be open yet.
pub fn open<R: Runtime>(
    app: &AppHandle<R>,
    directory: &Path,
    profile: &Path,
    dev: &Dev,
    begun: Begun,
    hands: Hands<R>,
) -> Updates {
    let handle = app.clone();
    let (show, end) = (hands.show, hands.end);
    let is_quiet = dev.window_at.is_some() || dev.update_fake.is_some();
    let tell: Tell = Box::new(move |out| {
        // Without a window there is nobody to tell; the next `update_status` says the same.
        match out {
            Out::Changed(status) => drop(handle.emit("update-changed", status)),
            Out::Prepare(question) => drop(handle.emit("update-prepare", question)),
            Out::Open(address) if is_quiet => eprintln!("updates: would open {address}"),
            Out::Open(address) => system::open(address),
            Out::Show => show(&handle),
            Out::End => end(&handle),
        }
    });
    if DEV && let Some(name) = &dev.update_fake {
        if let Some(core) = fake::core(name, now()) {
            return Updates::with(Kind::Fake(Duration::from_millis(200)), core, tell, None);
        }
        eprintln!(
            "TABULA_UPDATE_FAKE: {name:?} is none of {}",
            fake::STATES.join(", ")
        );
    }
    let current = app.package_info().version.clone();
    // The plugin refuses to start without its part of the configuration, and nobody needs it without the keys.
    let site = begun.site.filter(|_| {
        let plugin = app.plugin(tauri_plugin_updater::Builder::new().build());
        plugin
            .inspect_err(|error| eprintln!("updates: {error}"))
            .is_ok()
    });
    let Some(site) = site else {
        let core = Core::new(current, Record::default(), UpdateState::Disabled, 0);
        return Updates::with(Kind::Off, core, tell, begun.lock);
    };
    let setup = Setup {
        system: Box::new(Computer {
            app: app.clone(),
            profile: profile.to_path_buf(),
            tray: hands.tray,
            minds_rights: site.minds_rights,
        }),
        keys: Some(site.keys),
        stable: site.stable,
        beta: site.beta,
        directory: directory.join("updates"),
        current,
        schema: tabula_store::SCHEMA_VERSION,
        profile: profile.to_path_buf(),
        built_at: env!("TABULA_BUILT_AT")
            .parse()
            .expect("build.rs writes seconds"),
        transport: Transport {
            limits: Limits::NORMAL,
            #[cfg(any(test, debug_assertions, feature = "dev-switches"))]
            is_local: site.is_local,
        },
        tick: site.tick,
        resting: site.resting,
    };
    let updates = Updates::real(setup, tell, begun.lock);
    if let Some(version) = begun.failed {
        updates.step(|core, now| {
            core.failed_before(&version, now);
            None
        });
    }
    if begun.installs {
        updates.install_at_once(Occasion::NextStart);
    }
    updates
}

fn now() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |time| {
        i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
    })
}

impl Updates {
    fn with(kind: Kind, core: Core, tell: Tell, lock: Option<Lock>) -> Self {
        Updates(Arc::new(Shared {
            kind,
            core: Mutex::new(core),
            tell,
            task: Mutex::new(None),
            is_started: AtomicBool::new(false),
            language: Mutex::new(None),
            _lock: lock,
        }))
    }

    /// Never looks, writes or tells anything.
    pub fn off() -> Self {
        let core = Core::new(running(), Record::default(), UpdateState::Disabled, 0);
        Updates::with(Kind::Off, core, Box::new(|_| {}), None)
    }

    /// Without keys: the same as [`Updates::off`], but it can open the download page.
    fn real(mut setup: Setup, tell: Tell, lock: Option<Lock>) -> Self {
        let current = setup.current.clone();
        let Some(keys) = setup.keys.take() else {
            let core = Core::new(current, Record::default(), UpdateState::Disabled, 0);
            return Updates::with(Kind::Off, core, tell, lock);
        };
        // The plugin's own `check` would do this, but it is not used.
        net::provide_tls();

        let mut record = Record::load(&setup.directory);
        if !record.stage.is_some_and(|stage| (1..=100).contains(&stage)) {
            record.stage = Some(u8::try_from(random() % 100 + 1).unwrap_or(100));
        }
        let mut core = Core::new(current, record, UpdateState::Idle, random() as i64 % HOUR);
        let known = core.record.known.clone();
        let manifest = known
            .as_ref()
            .and_then(|known| Manifest::open(&known.envelope, &keys, &core.record));
        let is_there = manifest.as_ref().is_some_and(|manifest| {
            let size = manifest.entry.as_ref().map(|(_, bytes)| *bytes);
            let file = fs::metadata(setup.directory.join(file_name(&manifest.version)));
            file.is_ok_and(|file| Some(file.len()) == size)
        });
        core.restore(
            manifest.as_ref(),
            &setup.facts(setup.system.languages()),
            is_there,
            setup.system.now(),
        );
        setup.save(&core.record);
        setup.tidy(core.stored_version());
        let kind = Kind::Real(Box::new(setup), Box::new(keys));
        Updates::with(kind, core, tell, lock)
    }

    /// Today is there: the first look comes a minute later, if one is due.
    pub fn start(&self) {
        let Kind::Real(setup, _) = &self.0.kind else {
            return;
        };
        if self.0.is_started.swap(true, Ordering::Relaxed) {
            return;
        }
        let (updates, tick) = (self.clone(), setup.tick);
        thread::spawn(move || {
            loop {
                thread::sleep(tick);
                updates.tick();
            }
        });
    }

    fn tick(&self) {
        // Asked before the state is locked: the system may take its time.
        let is_metered = self.is_metered();
        self.step(|core, now| core.tick(now, &|| is_metered));
        self.rest_in_tray();
    }

    /// Installs what waits when nobody has used the app for a while.
    fn rest_in_tray(&self) {
        if let Kind::Real(setup, _) = &self.0.kind
            && lock(&self.0.core).may_rest(setup.system.now())
            && setup.system.is_resting(setup.resting)
        {
            self.step(Core::rest_in_tray);
        }
    }

    /// Before anything is open, and without asking. Returns when it did not take place.
    fn install_at_once(&self, occasion: Occasion) {
        let Kind::Real(setup, keys) = &self.0.kind else {
            return;
        };
        let mut found = None;
        self.step(|core, _| {
            found = core
                .prepare_at_once()
                .map(|candidate| (candidate, core.run));
            None
        });
        let Some((candidate, run)) = found else {
            return;
        };
        let done = self.install(setup, keys, &candidate, occasion, run);
        if let Err(code) = async_runtime::block_on(done) {
            self.step(|core, now| {
                drop(core.install_failed(run, code, now));
                None
            });
        }
    }

    // The life of this process, for `start`.

    /// Whether marks are kept at all.
    pub fn has_marks(&self) -> bool {
        matches!(self.0.kind, Kind::Real(..))
    }

    /// This start works: what the last one left behind can go.
    pub fn healthy(&self) {
        let Kind::Real(setup, _) = &self.0.kind else {
            return;
        };
        self.step(|core, _| {
            core.healthy();
            None
        });
        // Best effort: it is tried again at the next start. The guard may still be looking.
        let _ = fs::remove_file(setup.directory.join(guard::FILE));
        for folder in system::leftovers() {
            let _ = fs::remove_dir_all(folder);
        }
        self.start();
    }

    /// The window is about to open for the first time after a start without one.
    pub fn opening(&self) {
        self.step(|core, now| {
            core.opening(now);
            None
        });
    }

    pub fn window_opened(&self) {
        self.step(|core, _| {
            core.window_opened();
            None
        });
    }

    /// An orderly end, also when the computer shuts down.
    pub fn ended(&self) {
        self.step(|core, _| {
            core.ended();
            None
        });
    }

    /// Whether a verified version waits.
    pub fn is_waiting(&self) -> bool {
        matches!(
            self.status().state,
            UpdateState::Ready | UpdateState::Scheduled
        )
    }

    /// Whether quitting takes a moment: an update waits, or is being prepared.
    pub fn holds_quit(&self) -> bool {
        self.is_waiting() || self.status().state == UpdateState::Preparing
    }

    /// Ends the app, after the installation of what waits.
    pub fn quit(&self) {
        self.step(Core::quit);
    }

    fn is_metered(&self) -> bool {
        match &self.0.kind {
            Kind::Real(setup, _) => setup.system.is_metered(),
            _ => false,
        }
    }

    // The commands.

    /// `language`: of the interface, for the notes; also of those that come later.
    pub fn status_in(&self, language: &str) -> UpdateStatus {
        *lock(&self.0.language) = Some(language.to_owned());
        let languages = self.languages();
        self.step(|core, _| {
            core.say_in(&languages);
            None
        })
    }

    fn status(&self) -> UpdateStatus {
        lock(&self.0.core).status.clone()
    }

    /// That of the interface; those of the system until it is known.
    fn languages(&self) -> Vec<String> {
        let ours = lock(&self.0.language).clone();
        match (ours, &self.0.kind) {
            (Some(language), _) => vec![language],
            (None, Kind::Real(setup, _)) => setup.system.languages(),
            _ => Vec::new(),
        }
    }

    pub fn check(&self) -> UpdateStatus {
        self.step(|core, _| core.check())
    }

    pub fn download(&self) -> UpdateStatus {
        self.step(|core, _| core.download())
    }

    pub fn later(&self) -> UpdateStatus {
        self.step(|core, now| {
            core.later(now);
            None
        })
    }

    pub fn restart(&self) -> UpdateStatus {
        self.step(Core::restart)
    }

    pub fn prepared(&self, token: i64, result: PreparedResult) {
        let mut is_quit = false;
        let status = self.step(|core, _| {
            is_quit = core.is_quitting(token);
            core.prepared(token, result)
        });
        // Quit from the tray, with a closed window: the question is in it, or what keeps the app from ending.
        let is_asked = result == PreparedResult::Asking && status.state == UpdateState::Preparing;
        if is_asked || (is_quit && result == PreparedResult::Unsaved) {
            (self.0.tell)(Out::Show);
        }
    }

    pub fn set_options(&self, options: &UpdateOptions) -> UpdateStatus {
        let is_metered = self.is_metered();
        self.step(|core, now| core.set_options(options, now, &|| is_metered))
    }

    pub fn seen(&self) -> UpdateStatus {
        self.step(|core, _| {
            core.seen();
            None
        })
    }

    /// Newest first.
    pub fn notes(&self, language: &str) -> Vec<NotesEntry> {
        let status = self.status_in(language);
        let past = match self.0.kind {
            Kind::Fake(_) => fake::past(),
            _ => serde_json::from_str(include_str!("notes.json")).unwrap_or_default(),
        };
        let languages = self.languages();
        let offer = status.offer.map(|offer| NotesEntry {
            version: offer.version,
            published_at: offer.published_at,
            lines: offer.lines,
            language: offer.lines_language,
        });
        let past = past.into_iter().map(|past| {
            let (lines, language) = notes_in(&past.notes, &languages);
            NotesEntry {
                version: past.version,
                published_at: past.published_at,
                lines,
                language,
            }
        });
        offer.into_iter().chain(past).collect()
    }

    pub fn open_page(&self, page: UpdatePage) {
        let version = match page {
            UpdatePage::Download => None,
            UpdatePage::Release => {
                let status = self.status();
                Some(
                    status
                        .offer
                        .map_or(status.current.version, |offer| offer.version),
                )
            }
        };
        let address = version.map(|version| format!("{RELEASES}/tag/v{version}"));
        (self.0.tell)(Out::Open(address.as_deref().unwrap_or(RELEASES)));
    }

    // The work.

    /// The only way to change the state. Saves and tells what is new, then starts the work that follows.
    fn step(&self, change: impl FnOnce(&mut Core, i64) -> Option<Work>) -> UpdateStatus {
        let setup = match &self.0.kind {
            Kind::Real(setup, _) => Some(setup),
            _ => None,
        };
        let time = setup.map_or_else(now, |setup| setup.system.now());
        let mut core = lock(&self.0.core);
        let (status, record) = (core.status.clone(), core.record.clone());
        let stored = core.stored_version().cloned();
        let work = change(&mut core, time);
        let is_changed = core.status != status;
        if is_changed {
            core.status.revision += 1;
        }
        if let Some(setup) = setup {
            if core.record != record {
                setup.save(&core.record);
            }
            if core.stored_version() != stored.as_ref() {
                setup.tidy(core.stored_version());
            }
        }
        let (status, run) = (core.status.clone(), core.run);
        drop(core);

        self.end_before(run);
        if is_changed {
            (self.0.tell)(Out::Changed(&status));
        }
        if let Some(work) = work {
            self.perform(work, run);
        }
        status
    }

    /// Ends work that was given up. Its result would not count; this ends its traffic too. Never newer work: somebody else
    /// may have started some since the state was unlocked.
    fn end_before(&self, run: u64) {
        let mut task = lock(&self.0.task);
        if let Some((_, old)) = task.take_if(|(number, _)| *number < run) {
            old.abort();
        }
    }

    fn perform(&self, work: Work, run: u64) {
        match &work {
            Work::Prepare(question) => (self.0.tell)(Out::Prepare(question)),
            Work::End => return (self.0.tell)(Out::End),
            _ => {}
        }
        let updates = self.clone();
        let task = match (&self.0.kind, work) {
            (Kind::Off, _) => return,
            (_, Work::Prepare(question)) => {
                async_runtime::spawn(async move { updates.wait_for_answer(question).await })
            }
            (_, Work::Wait(token)) => async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(ASKING as u64)).await;
                updates.step(|core, _| core.unanswered(token, true));
            }),
            (Kind::Fake(step), work) => return fake::perform(self, work, run, *step),
            (Kind::Real(..), work) => {
                async_runtime::spawn(async move { updates.work(work, run).await })
            }
        };
        let mut slot = lock(&self.0.task);
        // Somebody may have been faster.
        if lock(&self.0.core).run != run {
            task.abort();
        } else if let Some((_, old)) = slot.replace((run, task)) {
            old.abort();
        }
    }

    /// Asks again and again: a page that is still loading, or was loaded again, has not heard the question. One that has
    /// heard it takes no notice (`prepare.ts`).
    async fn wait_for_answer(&self, question: UpdatePrepare) {
        for _ in 1..PREPARE / REPEAT {
            tokio::time::sleep(Duration::from_millis(REPEAT as u64)).await;
            if !lock(&self.0.core).is_open(question.token) {
                return;
            }
            (self.0.tell)(Out::Prepare(&question));
        }
        tokio::time::sleep(Duration::from_millis(REPEAT as u64)).await;
        self.step(|core, _| core.unanswered(question.token, false));
    }

    async fn work(&self, work: Work, run: u64) {
        let Kind::Real(setup, keys) = &self.0.kind else {
            return;
        };
        match work {
            Work::Check => {
                let found = self
                    .look(setup, keys, setup.transport.limits.manifest)
                    .await;
                let (facts, is_metered) = (setup.facts(self.languages()), self.is_metered());
                self.step(|core, now| match found {
                    Ok(Some(manifest)) => core.found(run, &manifest, &facts, now, &|| is_metered),
                    Ok(None) => {
                        core.nothing_published(run, now);
                        None
                    }
                    Err(code) => {
                        core.missed(run, code, now);
                        None
                    }
                });
            }
            Work::Download(candidate) => {
                let done = self.fetch(setup, keys, &candidate, run).await;
                self.step(|core, now| match done {
                    Ok(()) => core.downloaded(run, now),
                    Err(problem) => {
                        core.download_failed(run, problem, now);
                        None
                    }
                });
            }
            Work::Install(candidate, occasion) => {
                let done = self.install(setup, keys, &candidate, occasion, run).await;
                self.step(|core, now| match done {
                    Ok(true) => None,
                    Ok(false) => core.nothing_to_install(),
                    Err(code) => core.install_failed(run, code, now),
                });
            }
            // `perform` has done them.
            Work::Prepare(_) | Work::Wait(_) | Work::End => {}
        }
    }

    /// Asks each address until one gives a manifest that may be believed. `None`: the first one, which holds every manifest
    /// from the first day, has no such file, and the reserve did not help either.
    async fn look(
        &self,
        setup: &Setup,
        keys: &Keys,
        limit: Duration,
    ) -> Result<Option<Manifest>, UpdateError> {
        let (record, now) = (lock(&self.0.core).record.clone(), setup.system.now());
        let addresses = match record.channel {
            Channel::Stable => &setup.stable,
            Channel::Beta => &setup.beta,
        };
        let client = setup.transport.client()?;
        let mut misses = Vec::new();
        let mut is_empty = false;
        for (number, address) in addresses.iter().enumerate() {
            let text = match net::manifest(&client, address, limit).await {
                Ok(Some(text)) => text,
                Ok(None) => {
                    is_empty |= number == 0;
                    misses.push(UpdateError::Server);
                    continue;
                }
                Err(code) => {
                    misses.push(code);
                    continue;
                }
            };
            match Manifest::accept(&text, keys, &record, now) {
                Ok(manifest) => return Ok(Some(manifest)),
                Err(Refusal::TooNew) => misses.push(UpdateError::Clock),
                Err(Refusal::Invalid | Refusal::Old) => misses.push(UpdateError::Server),
            }
        }
        if is_empty && !misses.contains(&UpdateError::Clock) {
            return Ok(None);
        }
        let is_offline = misses.iter().all(|code| *code == UpdateError::Offline);
        Err(if misses.contains(&UpdateError::Clock) {
            UpdateError::Clock
        } else if is_offline {
            UpdateError::Offline
        } else {
            UpdateError::Server
        })
    }

    /// Downloads, checks and keeps the file.
    async fn fetch(
        &self,
        setup: &Setup,
        keys: &Keys,
        candidate: &Candidate,
        run: u64,
    ) -> Result<(), UpdateProblem> {
        let record = lock(&self.0.core).record.clone();
        let update = setup
            .update(keys, &record, candidate, &[])
            .map_err(UpdateProblem::new)?;
        let bytes = usize::try_from(candidate.offer.bytes).unwrap_or(0);
        let needed = 3 * bytes as u64 + SPARE_SPACE;
        let free = fs::create_dir_all(&setup.directory)
            .and_then(|()| setup.system.free_space(&setup.directory));
        // When the system does not say, the attempt will.
        if let Ok(free) = free
            && free < needed
        {
            return Err(UpdateProblem {
                needed_bytes: i64::try_from(needed).ok(),
                free_bytes: i64::try_from(free).ok(),
                ..UpdateProblem::new(UpdateError::DiskSpace)
            });
        }

        let limit = setup.transport.limits.budget(bytes);
        let mut attempt = 1;
        let file = loop {
            let mut told = Instant::now();
            let progress = |done: usize| {
                if done == bytes || told.elapsed() >= PROGRESS {
                    told = Instant::now();
                    self.step(|core, _| {
                        core.progress(run, done as i64);
                        None
                    });
                }
            };
            match net::file(&update, bytes, limit, progress).await {
                Ok(file) => break file,
                Err(UpdateError::Download) if attempt < ATTEMPTS => {
                    self.step(|core, _| {
                        core.progress(run, 0);
                        None
                    });
                    tokio::time::sleep(setup.transport.limits.pause * attempt as u32).await;
                    attempt += 1;
                }
                Err(code) => return Err(UpdateProblem::new(code)),
            }
        };
        if !is_installer(&file) {
            return Err(UpdateProblem::new(UpdateError::Verification));
        }
        if lock(&self.0.core).run != run {
            // Given up in the meantime; the caller's report will not count either.
            return Err(UpdateProblem::new(UpdateError::Internal));
        }
        let kept = write_whole(&setup.directory, &file_name(&candidate.version), &file);
        kept.map_err(|error| {
            UpdateProblem::new(match error.kind() {
                std::io::ErrorKind::StorageFull => UpdateError::DiskSpace,
                std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::NotFound => {
                    UpdateError::Blocked
                }
                _ => UpdateError::Internal,
            })
        })
    }

    /// Steps 3 to 9 of UPDATES §5.3. `false`: there is nothing to install any more. When it succeeds on Windows, the
    /// program has ended.
    async fn install(
        &self,
        setup: &Setup,
        keys: &Keys,
        candidate: &Candidate,
        occasion: Occasion,
        run: u64,
    ) -> Result<bool, Stop> {
        // The state machine does not let it come to this. The rule is too important for one place.
        if setup.system.is_administrator() {
            return Err(UpdateError::Internal.into());
        }
        match self
            .look(setup, keys, setup.transport.limits.last_look)
            .await
        {
            Ok(Some(manifest)) => {
                let facts = setup.facts(self.languages());
                let mut may = false;
                self.step(|core, now| {
                    may = core.may_install(run, &manifest, &facts, now);
                    None
                });
                if !may {
                    return Ok(false);
                }
            }
            // Being offline is no obstacle, except for a version of a channel the student has left.
            _ if lock(&self.0.core).record.channel != candidate.offer.channel => {
                return Err(UpdateError::Offline.into());
            }
            _ => {}
        }
        let record = lock(&self.0.core).record.clone();
        let update = setup.update(keys, &record, candidate, occasion.installer_options())?;
        // Gone or not to be read: most likely security software.
        let path = setup.directory.join(file_name(&candidate.version));
        let bytes = fs::read(path).map_err(|_| UpdateError::Blocked)?;
        if !is_installer(&bytes) || update.verify(&bytes).is_err() {
            return Err(UpdateError::Verification.into());
        }

        let system = &setup.system;
        system.back_up()?;
        let place = system.place();
        if lock(&self.0.core).run != run {
            // The window was opened from the tray meanwhile.
            return Ok(true);
        }
        if occasion.comes_back() {
            let guard = system.start_guard(&setup.directory);
            guard.map_err(|_| Stop::Guard)?;
        }
        let mut is_marked = false;
        self.step(|core, now| {
            is_marked = core.mark_installing(run, &candidate.version, occasion, place, now);
            None
        });
        if !is_marked {
            return Ok(true);
        }
        system.close();
        if let Err(code) = system.run_installer(&update, &bytes) {
            // First: whatever happens now, no later start may believe that an installation is under way.
            self.step(|core, _| {
                core.unmark();
                None
            });
            system.reopen();
            return Err(match code {
                UpdateError::Verification => Stop::File(code),
                _ => Stop::Refused(code),
            });
        }
        system.leave(occasion);
        Ok(true)
    }
}

impl Setup {
    fn facts(&self, languages: Vec<String>) -> Facts {
        // The data can be newer than this build: somebody installed an older one by hand. Read anew each time, as the
        // store may have been migrated since. One that cannot be read must not keep a repaired version away.
        let ours = tabula_store::Reader::open(&self.profile)
            .and_then(|reader| reader.schema_version())
            .unwrap_or(0);
        Facts {
            current: self.current.clone(),
            schema: self.schema.max(ours),
            built_at: self.built_at,
            is_writable: self.system.is_writable(),
            is_administrator: self.system.is_administrator(),
            languages,
            transport: self.transport,
        }
    }

    /// The plugin's view of a candidate, with the one public key that may have signed its file.
    fn update(
        &self,
        keys: &Keys,
        record: &Record,
        candidate: &Candidate,
        options: &[&str],
    ) -> Result<Update, UpdateError> {
        let refused = UpdateError::Verification;
        let manifest = Manifest::open(&candidate.envelope, keys, record).ok_or(refused)?;
        let (entry, _) = manifest.entry.ok_or(refused)?;
        let key = keys.for_program(&entry.signature).ok_or(refused)?;
        let url = Url::parse(&entry.url).map_err(|_| refused)?;
        if !self.transport.allows(&url) {
            return Err(refused);
        }
        let transport = self.transport;
        let placeholder = Url::parse(RELEASES).map_err(|_| UpdateError::Internal)?;
        let updater = self
            .system
            .updater()
            .pubkey(key)
            // Exactly the entry we looked at. By itself the plugin would first look for `…-nsis`.
            .target(TARGET)
            // It insists on an address, though it never asks for a manifest here.
            .endpoints(vec![placeholder])
            .map_err(|_| UpdateError::Internal)?
            // It would pass the arguments of this start on. `options` say whether the app comes back.
            .restart_after_install(false)
            .installer_args(options)
            .configure_client(move |builder| transport.configure(builder))
            .build()
            .map_err(|_| UpdateError::Internal)?;
        updater
            .restore_update(manifest.raw)
            .ok()
            .flatten()
            .ok_or(refused)
    }

    fn save(&self, record: &Record) {
        if let Err(error) = record.save(&self.directory) {
            // It holds in memory until the next change.
            eprintln!("updates: state not saved: {}", error.kind());
        }
    }

    /// Only one version is kept.
    fn tidy(&self, stored: Option<&Version>) {
        let keep = stored.map(file_name);
        let entries = fs::read_dir(&self.directory)
            .into_iter()
            .flatten()
            .flatten();
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_ours = name.starts_with(PREFIX) || name.ends_with(".part");
            if is_ours && Some(&name) != keep.as_ref() {
                // Best effort: it is tried again at the next start.
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

const PREFIX: &str = "tabula-desktop_";

/// Of the file that waits. Never a name from the network.
fn file_name(version: &Version) -> String {
    let end = if cfg!(target_os = "macos") {
        "app.tar.gz"
    } else {
        "setup.exe"
    };
    format!("{PREFIX}{version}_{end}")
}

/// What the updater of this system can install: a Windows program, or a gzip archive.
fn is_installer(bytes: &[u8]) -> bool {
    let start: &[u8] = if cfg!(target_os = "macos") {
        &[0x1f, 0x8b]
    } else {
        b"MZ"
    };
    bytes.starts_with(start)
}

fn random() -> u32 {
    getrandom::u32().unwrap_or(99)
}
