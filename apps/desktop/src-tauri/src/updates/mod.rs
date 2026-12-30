// SPDX-License-Identifier: AGPL-3.0-only
//! Automatic updates, `docs/specs/UPDATES.md`. Here: looking for a version, downloading and checking it, and the state
//! the interface shows. Not yet: installing, recovery (step 3 of its §10), and the interface (step 2).
//!
//! `core` decides, this file does the work. A build without the three public keys, and every development build, does
//! nothing at all: [`UpdateState::Disabled`].

mod core;
mod fake;
mod manifest;
mod net;
mod record;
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
use core::{Candidate, Core, Facts, HOUR, PREPARE, Work};
use manifest::{Keys, Manifest, Notes, Refusal, TARGET, notes_in};
use net::{Limits, Transport};
use record::{Record, write_whole};
pub use status::*;
use system::{Computer, System};

/// The public halves of the manifest key and the spare key, as in their `.pub` files. The main one is `pubkey` in
/// `tauri.release.conf.json`. Empty until the owner has made them (UPDATES §9). A hand-over release also names the
/// old main and manifest keys, unless they leaked.
const MANIFEST_KEYS: &[&str] = &[];
const OLD_MAIN_KEYS: &[&str] = &[];
const SPARE_KEY: &str = "";
/// Changes with the keys: `-2`, …: UPDATES §4.1, "generations".
const GENERATION: &str = "";
/// Where the manifests lie: GitHub, then the project's own domain.
const HOSTS: [&str; 2] = [
    "https://github.com/simon01920/tabula-desktop/releases/download/updates",
    "https://tabula.simondev.app/updates",
];
const RELEASES: &str = "https://github.com/simon01920/tabula-desktop/releases";

/// Before the first look, counted from when Today is there; and between looks at the clock.
const TICK: Duration = Duration::from_secs(60);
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

fn addresses(channel: &str) -> Vec<String> {
    HOSTS
        .map(|host| format!("{host}/latest-{channel}{GENERATION}.json"))
        .to_vec()
}

/// For the app. `directory`: its local data folder. `profile`: that of the database, which may not be open yet.
pub fn open<R: Runtime>(
    app: &AppHandle<R>,
    directory: &Path,
    profile: &Path,
    dev: &Dev,
) -> Updates {
    let handle = app.clone();
    let is_quiet = dev.window_at.is_some() || dev.update_fake.is_some();
    let tell: Tell = Box::new(move |out| {
        // Without a window there is nobody to tell; the next `update_status` says the same.
        let _ = match out {
            Out::Changed(status) => handle.emit("update-changed", status),
            Out::Prepare(question) => handle.emit("update-prepare", question),
            Out::Open(address) if is_quiet => {
                eprintln!("updates: would open {address}");
                Ok(())
            }
            Out::Open(address) => {
                system::open(address);
                Ok(())
            }
        };
    });
    if DEV && let Some(name) = &dev.update_fake {
        if let Some(core) = fake::core(name, now()) {
            return Updates::with(Kind::Fake(Duration::from_millis(200)), core, tell);
        }
        eprintln!(
            "TABULA_UPDATE_FAKE: {name:?} is none of {}",
            fake::STATES.join(", ")
        );
    }
    let config = app.config().plugins.0.get("updater");
    let main = config
        .and_then(|config| config["pubkey"].as_str())
        .unwrap_or_default();
    let keys =
        Keys::new(&[&[main], OLD_MAIN_KEYS].concat(), MANIFEST_KEYS, SPARE_KEY).filter(|_| !DEV);
    // The plugin refuses to start without its part of the configuration, and nobody needs it without the keys.
    let keys = keys.filter(|_| {
        let plugin = app.plugin(tauri_plugin_updater::Builder::new().build());
        plugin
            .inspect_err(|error| eprintln!("updates: {error}"))
            .is_ok()
    });
    let setup = Setup {
        system: Box::new(Computer(app.clone())),
        keys,
        stable: addresses("stable"),
        beta: addresses("beta"),
        directory: directory.join("updates"),
        current: app.package_info().version.clone(),
        schema: tabula_store::SCHEMA_VERSION,
        profile: profile.to_path_buf(),
        built_at: env!("TABULA_BUILT_AT")
            .parse()
            .expect("build.rs writes seconds"),
        transport: Transport {
            limits: Limits::NORMAL,
            #[cfg(test)]
            is_local: false,
        },
    };
    Updates::real(setup, tell)
}

fn now() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |time| {
        i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
    })
}

impl Updates {
    fn with(kind: Kind, core: Core, tell: Tell) -> Self {
        Updates(Arc::new(Shared {
            kind,
            core: Mutex::new(core),
            tell,
            task: Mutex::new(None),
            is_started: AtomicBool::new(false),
            language: Mutex::new(None),
        }))
    }

    /// Never looks, writes or tells anything.
    pub fn off() -> Self {
        let core = Core::new(running(), Record::default(), UpdateState::Disabled, 0);
        Updates::with(Kind::Off, core, Box::new(|_| {}))
    }

    /// Without keys: the same as [`Updates::off`], but it can open the download page.
    fn real(mut setup: Setup, tell: Tell) -> Self {
        let current = setup.current.clone();
        let Some(keys) = setup.keys.take() else {
            let core = Core::new(current, Record::default(), UpdateState::Disabled, 0);
            return Updates::with(Kind::Off, core, tell);
        };
        // The plugin's own `check` would do this, but it is not used. Fails only if it was done before.
        #[allow(
            deprecated,
            reason = "the provider the plugin itself installs in its `check`"
        )]
        let provider = rustls::crypto::ring::default_provider();
        let _ = provider.install_default();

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
        Updates::with(Kind::Real(Box::new(setup), Box::new(keys)), core, tell)
    }

    /// Today is there: the first look comes a minute later, if one is due.
    pub fn start(&self) {
        if !matches!(self.0.kind, Kind::Real(..)) || self.0.is_started.swap(true, Ordering::Relaxed)
        {
            return;
        }
        let updates = self.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(TICK);
                updates.tick();
            }
        });
    }

    fn tick(&self) {
        // Asked before the state is locked: the system may take its time.
        let is_metered = self.is_metered();
        self.step(|core, now| core.tick(now, &|| is_metered));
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
        self.step(|core, _| core.prepared(token, result));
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
        if let Work::Prepare(question) = &work {
            (self.0.tell)(Out::Prepare(question));
        }
        let updates = self.clone();
        let task = match &self.0.kind {
            Kind::Off => return,
            Kind::Fake(step) => return fake::perform(self, work, run, *step),
            Kind::Real(..) => async_runtime::spawn(async move { updates.work(work, run).await }),
        };
        let mut slot = lock(&self.0.task);
        // Somebody may have been faster.
        if lock(&self.0.core).run != run {
            task.abort();
        } else if let Some((_, old)) = slot.replace((run, task)) {
            old.abort();
        }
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
            Work::Prepare(question) => {
                tokio::time::sleep(Duration::from_millis(PREPARE as u64)).await;
                self.step(|core, _| {
                    core.unanswered(question.token);
                    None
                });
            }
            Work::Install(candidate, reason) => {
                if let Err(code) = self.install(setup, keys, &candidate, reason, run).await {
                    self.step(|core, now| {
                        core.install_failed(run, code, now);
                        None
                    });
                }
            }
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
            .update(keys, &record, candidate)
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

    /// Step 4 of UPDATES §5.3, then the installer.
    async fn install(
        &self,
        setup: &Setup,
        keys: &Keys,
        candidate: &Candidate,
        reason: PrepareReason,
        run: u64,
    ) -> Result<(), UpdateError> {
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
                    return Ok(());
                }
            }
            // Being offline is no obstacle, except for a version of a channel the student has left.
            _ if lock(&self.0.core).record.channel != candidate.offer.channel => {
                return Err(UpdateError::Offline);
            }
            _ => {}
        }
        let record = lock(&self.0.core).record.clone();
        let update = setup.update(keys, &record, candidate)?;
        // Gone or not to be read: most likely security software.
        let path = setup.directory.join(file_name(&candidate.version));
        let bytes = fs::read(path).map_err(|_| UpdateError::Blocked)?;
        if !is_installer(&bytes) || update.verify(&bytes).is_err() {
            return Err(UpdateError::Verification);
        }
        setup.system.install(&update, &bytes, reason)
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
            .restart_after_install(false)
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
