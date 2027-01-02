// SPDX-License-Identifier: AGPL-3.0-only
//! Dictionary packs (EDITOR §2.2): what is on this computer, what could be fetched, and fetching it.
//!
//! Rules:
//! 1. Nothing is fetched except by [`Packs::install`], which only the command of the same name calls. Reading never does.
//! 2. A pack is a list of plain files. No archive is unpacked, and every name is checked (`manifest.rs`).
//! 3. The manifest must have the hash that the catalogue in this signed program names, and every file the hash and size of
//!    the manifest. A download stops at one byte too many.
//! 4. A pack is collected in `<version>.part` and gets its real name only when it is whole and the worker could load it.
//! 5. Manifest and files are checked again each time it is loaded, the offered version against the catalogue. One with a
//!    wrong file is deleted.
//!
//! Folder: `dictionaries/<language>/<version>/` in the app's local data, outside the profile: not in backups, not synced.

mod manifest;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use crate::state::notes::LANGUAGES;
use serde::Serialize;
use tauri::async_runtime::{self, JoinHandle};
use ts_rs::TS;

use crate::updates::UpdateError;
use crate::updates::net::{self, Limits, Transport};
use crate::updates::record::write_whole;
use manifest::{MANIFEST, MAX_MANIFEST, Manifest, Offer, sha256};

/// Where the packs lie. **Empty until the owner has decided** (EDITOR §2.2 "Hosting"): then no pack is offered, whatever
/// the catalogue says. Each file is `<BASE>/<language>-<version>-<name>`, so that a GitHub release can hold them.
const BASE: &str = "";
/// Written by `tools/dictionaries`; empty as long as nothing is published.
const CATALOGUE: &str = include_str!("catalogue.json");
const ATTEMPTS: u32 = 3;
/// Besides the pack itself.
const SPARE_SPACE: u64 = 50 * 1024 * 1024;

pub struct Site {
    pub base: String,
    pub offers: Vec<Offer>,
    pub transport: Transport,
}

impl Site {
    /// `elsewhere`: the switch `TABULA_DICTIONARY_SITE`, an address on this computer and the catalogue of what lies there.
    pub fn of_this_build(elsewhere: Option<(String, String)>) -> Self {
        #[cfg(any(debug_assertions, feature = "dev-switches"))]
        if let Some((base, catalogue)) = elsewhere {
            return Site {
                base,
                offers: manifest::catalogue(&catalogue).unwrap_or_default(),
                transport: Transport {
                    limits: Limits::NORMAL,
                    is_local: true,
                },
            };
        }
        #[cfg(not(any(debug_assertions, feature = "dev-switches")))]
        let _ = elsewhere;
        let offers = manifest::catalogue(CATALOGUE).filter(|_| !BASE.is_empty());
        Site {
            base: BASE.to_owned(),
            offers: offers.unwrap_or_default(),
            transport: Transport {
                limits: Limits::NORMAL,
                #[cfg(any(test, debug_assertions, feature = "dev-switches"))]
                is_local: false,
            },
        }
    }

    #[cfg(test)]
    pub fn of_test(base: String, catalogue: &str) -> Self {
        let second = std::time::Duration::from_secs(1);
        let limits = Limits {
            attempt: 5 * second,
            manifest: 5 * second,
            pause: second / 20,
            ..Limits::NORMAL
        };
        Site {
            base,
            offers: manifest::catalogue(catalogue).expect("catalogue"),
            transport: Transport {
                limits,
                is_local: true,
            },
        }
    }

    fn offer(&self, language: &str) -> Option<&Offer> {
        self.offers.iter().find(|offer| offer.language == language)
    }
}

/// The name of a file at the host.
fn address(base: &str, offer: &Offer, name: &str) -> String {
    let Offer {
        language, version, ..
    } = offer;
    format!("{}/{language}-{version}-{name}", base.trim_end_matches('/'))
}

/// Why a pack did not come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PackError {
    Offline,
    /// The host does not answer as it should.
    Server,
    /// What came is not what this version of Tabula expects, or cannot be loaded.
    Damaged,
    DiskSpace,
    /// The folder cannot be written to or emptied.
    Blocked,
    Internal,
}

impl From<UpdateError> for PackError {
    fn from(error: UpdateError) -> Self {
        match error {
            UpdateError::Offline => PackError::Offline,
            UpdateError::Internal => PackError::Internal,
            _ => PackError::Server,
        }
    }
}

fn disk(error: &io::Error) -> PackError {
    match error.kind() {
        io::ErrorKind::StorageFull => PackError::DiskSpace,
        _ => PackError::Blocked,
    }
}

/// A pack on this computer.
#[derive(Clone, Debug)]
pub struct Pack {
    pub manifest: Manifest,
    /// Of `manifest.json`. For the offered version it is the one in the catalogue.
    manifest_sha256: String,
    folder: PathBuf,
    /// Another one for each installation: what was learned about an earlier one does not count.
    pub serial: u64,
}

/// Rules and words.
pub type Texts = Vec<(Vec<u8>, Vec<u8>)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// A file is missing or is not the one of the manifest.
    Wrong,
    /// The system does not give it now: a scanner holds it, say. Nothing is deleted for that.
    Now,
}

impl Pack {
    /// The whole pack is read and every hash compared.
    pub fn texts(&self) -> Result<Texts, Unreadable> {
        let manifest = read_manifest(&self.folder)?;
        if sha256(&manifest) != self.manifest_sha256 {
            return Err(Unreadable::Wrong);
        }
        let mut files = BTreeMap::new();
        for file in &self.manifest.files {
            files.insert(&file.name, whole(&self.folder, file)?);
        }
        let mut pairs = self.manifest.dictionaries.iter();
        let found = pairs.try_fold(Vec::new(), |mut texts, pair| {
            texts.push((files.remove(&pair.rules)?, files.remove(&pair.words)?));
            Some(texts)
        });
        found.ok_or(Unreadable::Wrong)
    }
}

fn whole(folder: &Path, file: &manifest::File) -> Result<Vec<u8>, Unreadable> {
    let bytes = read(&folder.join(&file.name), |size| size == file.bytes)?;
    let is_it = sha256(&bytes) == file.sha256;
    is_it.then_some(bytes).ok_or(Unreadable::Wrong)
}

fn read_manifest(folder: &Path) -> Result<Vec<u8>, Unreadable> {
    read(&folder.join(MANIFEST), |size| size <= MAX_MANIFEST as u64)
}

/// A plain file of a size that is allowed. The size first: whatever lies there now may be anything.
fn read(path: &Path, is_allowed: impl Fn(u64) -> bool) -> Result<Vec<u8>, Unreadable> {
    let failed = |error: io::Error| match error.kind() {
        io::ErrorKind::NotFound => Unreadable::Wrong,
        _ => Unreadable::Now,
    };
    let found = fs::symlink_metadata(path).map_err(failed)?;
    if !found.is_file() || !is_allowed(found.len()) {
        return Err(Unreadable::Wrong);
    }
    fs::read(path).map_err(failed)
}

struct Download {
    run: u64,
    done: u64,
    task: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct Entry {
    pack: Option<Pack>,
    download: Option<Download>,
    /// Of the last attempt to fetch it.
    error: Option<PackError>,
    /// It lay here and was wrong, or could not be loaded.
    is_damaged: bool,
}

/// Whether the worker can load these texts. `Internal`: it could not be asked.
type Proof = Box<dyn Fn(&Texts) -> Result<(), PackError> + Send + Sync>;

struct Shared {
    directory: PathBuf,
    site: Site,
    proof: Proof,
    entries: Mutex<BTreeMap<String, Entry>>,
    /// Counts installations and downloads.
    serial: Mutex<u64>,
}

#[derive(Clone)]
pub struct Packs(Arc<Shared>);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What Settings shows for one language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PackState {
    /// Tabula has no dictionary for this language, or nowhere to get it from.
    NotOffered,
    Offered,
    Downloading,
    Ready,
    /// It was here and is of no use any more. It can be fetched again if it is still offered.
    Damaged,
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PackView {
    pub language: String,
    pub state: PackState,
    /// Of the pack that is here, else of the one that is offered.
    pub version: Option<String>,
    #[ts(type = "number | null")]
    pub bytes: Option<u64>,
    pub licence: Option<String>,
    /// The address of the original.
    pub source: Option<String>,
    /// While it is downloading.
    #[ts(type = "number | null")]
    pub done_bytes: Option<u64>,
    /// A newer one is offered for a pack that is here, with its size.
    #[ts(type = "number | null")]
    pub update_bytes: Option<u64>,
    /// Why the last attempt to fetch it failed.
    pub error: Option<PackError>,
}

impl Packs {
    pub fn open(directory: PathBuf, site: Site, proof: Proof) -> Self {
        let packs = Packs(Arc::new(Shared {
            directory,
            site,
            proof,
            entries: Mutex::default(),
            serial: Mutex::new(0),
        }));
        for language in LANGUAGES {
            let pack = packs.find(language);
            let is_there = pack.is_some();
            let entry = Entry {
                pack,
                ..Entry::default()
            };
            if is_there {
                lock(&packs.0.entries).insert(language.to_owned(), entry);
            }
        }
        packs
    }

    fn next(&self) -> u64 {
        let mut serial = lock(&self.0.serial);
        *serial += 1;
        *serial
    }

    fn folder(&self, language: &str) -> PathBuf {
        self.0.directory.join(language)
    }

    /// On the disk. An update that was cut short can leave two: the offered one counts, else any. The offered version must
    /// be the one of the catalogue; an older one, which this program does not know any more, has only its own manifest.
    fn find(&self, language: &str) -> Option<Pack> {
        let offer = self.0.site.offer(language);
        let offered = offer.map(|offer| &offer.version);
        let entries = fs::read_dir(self.folder(language)).ok()?.flatten();
        let mut packs: Vec<Pack> = entries
            .filter_map(|entry| {
                let folder = entry.path();
                let text = read_manifest(&folder).ok()?;
                let manifest = Manifest::read(&text)?;
                let manifest_sha256 = sha256(&text);
                let is_its_own = manifest.language == language
                    && entry.file_name().to_str() == Some(&manifest.version);
                let is_ours = offer.is_none_or(|offer| {
                    offer.version != manifest.version || offer.manifest_sha256 == manifest_sha256
                });
                (is_its_own && is_ours).then(|| Pack {
                    manifest,
                    manifest_sha256,
                    folder,
                    serial: self.next(),
                })
            })
            .collect();
        packs.sort_by_key(|pack| {
            let version = &pack.manifest.version;
            (Some(version) == offered, version.clone())
        });
        packs.pop()
    }

    pub fn get(&self, language: &str) -> Option<Pack> {
        let entries = lock(&self.0.entries);
        let entry = entries.get(language).filter(|entry| !entry.is_damaged)?;
        entry.pack.clone()
    }

    pub fn is_damaged(&self, language: &str) -> bool {
        lock(&self.0.entries)
            .get(language)
            .is_some_and(|entry| entry.is_damaged)
    }

    /// Whether the app knows an address at all. Without one, Settings says that no dictionaries can be downloaded yet.
    pub fn is_hosted(&self) -> bool {
        !self.0.site.base.is_empty()
    }

    pub fn views(&self) -> Vec<PackView> {
        let entries = lock(&self.0.entries);
        let none = Entry::default();
        let view = |language: &str| {
            let entry = entries.get(language).unwrap_or(&none);
            let offer = self.0.site.offer(language);
            let here = entry.pack.as_ref().map(|pack| &pack.manifest);
            let state = if entry.download.is_some() {
                PackState::Downloading
            } else if entry.is_damaged {
                PackState::Damaged
            } else if here.is_some() {
                PackState::Ready
            } else if offer.is_some() {
                PackState::Offered
            } else {
                PackState::NotOffered
            };
            // While the next version comes, its size is what counts.
            let here = here.filter(|_| entry.download.is_none());
            let update = offer.filter(|offer| here.is_some_and(|m| m.version != offer.version));
            let text = |of: fn(&Manifest) -> &String, or: fn(&Offer) -> &String| {
                here.map(of).or(offer.map(or)).cloned()
            };
            PackView {
                language: language.to_owned(),
                state,
                version: text(|m| &m.version, |o| &o.version),
                bytes: here.map(Manifest::bytes).or(offer.map(|o| o.bytes)),
                licence: text(|m| &m.licence, |o| &o.licence),
                source: text(|m| &m.source, |o| &o.source),
                done_bytes: entry.download.as_ref().map(|download| download.done),
                update_bytes: update.map(|offer| offer.bytes),
                error: entry.error,
            }
        };
        LANGUAGES.iter().map(|language| view(language)).collect()
    }

    /// Fetches the offered pack, or the newer version of the one that is here. Returns at once; [`Packs::views`] shows how
    /// it goes. False: none is offered. The only place from which anything is downloaded.
    pub fn install(&self, language: &str) -> bool {
        let Some(offer) = self.0.site.offer(language).cloned() else {
            return false;
        };
        let run = self.next();
        let mut entries = lock(&self.0.entries);
        let entry = entries.entry(language.to_owned()).or_default();
        let is_here = entry
            .pack
            .as_ref()
            .is_some_and(|pack| pack.manifest.version == offer.version && !entry.is_damaged);
        if is_here || entry.download.is_some() {
            return true;
        }
        entry.error = None;
        let shared = Arc::downgrade(&self.0);
        // It waits for `entries`, so it cannot be done before it is written down.
        let task = async_runtime::spawn(async move { collect(shared, offer, run).await });
        entry.download = Some(Download {
            run,
            done: 0,
            task: Some(task),
        });
        true
    }

    /// Stops a download. What is whole already is kept for the next attempt.
    pub fn cancel(&self, language: &str) {
        let mut entries = lock(&self.0.entries);
        if let Some(entry) = entries.get_mut(language) {
            stop(entry);
        }
    }

    pub fn cancel_all(&self) {
        lock(&self.0.entries).values_mut().for_each(stop);
    }

    /// Takes the pack away, with everything of this language.
    pub fn remove(&self, language: &str) -> Result<(), PackError> {
        let mut entries = lock(&self.0.entries);
        if let Some(entry) = entries.get_mut(language) {
            stop(entry);
        }
        // Also when the files resist: it is not used any more.
        entries.remove(language);
        if !LANGUAGES.contains(&language) {
            return Ok(());
        }
        match fs::remove_dir_all(self.folder(language)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(PackError::Blocked),
            _ => Ok(()),
        }
    }

    /// The pack is of no use. `is_wrong`: its files are not what they were; they go.
    pub fn damaged(&self, pack: &Pack, is_wrong: bool) {
        let mut entries = lock(&self.0.entries);
        let Some(entry) = entries.get_mut(&pack.manifest.language) else {
            return;
        };
        if entry.pack.as_ref().map(|now| now.serial) != Some(pack.serial) {
            return; // another one has come since
        }
        entry.is_damaged = true;
        if is_wrong {
            entry.pack = None;
            // Best effort: it is not used again in any case, because its manifest goes first.
            let _ = fs::remove_file(pack.folder.join(MANIFEST));
            let _ = fs::remove_dir_all(&pack.folder);
        }
    }
}

fn stop(entry: &mut Entry) {
    if let Some(task) = entry.download.take().and_then(|download| download.task) {
        task.abort();
    }
}

/// The whole of one download, and its end.
async fn collect(shared: Weak<Shared>, offer: Offer, run: u64) {
    let result = gather(&shared, &offer, run).await;
    let Some(shared) = shared.upgrade() else {
        return;
    };
    let mut entries = lock(&shared.entries);
    let Some(entry) = entries.get_mut(&offer.language) else {
        return;
    };
    if entry.download.as_ref().map(|download| download.run) != Some(run) {
        return; // given up, and perhaps begun again
    }
    entry.download = None;
    let settled = result.and_then(|manifest| settle(&shared, &offer, manifest, run));
    match settled {
        Ok(pack) => {
            entry.pack = Some(pack);
            entry.is_damaged = false;
        }
        Err(error) => entry.error = Some(error),
    }
}

/// All files into `<version>.part`, each checked.
async fn gather(shared: &Weak<Shared>, offer: &Offer, run: u64) -> Result<Manifest, PackError> {
    let gone = PackError::Internal;
    let (client, base, limits, part) = {
        let shared = shared.upgrade().ok_or(gone)?;
        let transport = shared.site.transport;
        let part = part_of(&shared, offer);
        let free = fs::create_dir_all(&part).and_then(|()| fs4::available_space(&part));
        match free {
            Ok(free) if free < offer.bytes + SPARE_SPACE => return Err(PackError::DiskSpace),
            Ok(_) => {}
            Err(error) => return Err(disk(&error)),
        }
        let client = transport.client()?;
        (client, shared.site.base.clone(), transport.limits, part)
    };
    let text = attempt(limits, || {
        let address = address(&base, offer, MANIFEST);
        let client = &client;
        async move { net::fetch(client, &address, MAX_MANIFEST, limits.manifest, |_| {}).await }
    })
    .await?;
    if sha256(&text) != offer.manifest_sha256 {
        return Err(PackError::Damaged);
    }
    let manifest = Manifest::read(&text).filter(|manifest| manifest.fits(offer));
    let manifest = manifest.ok_or(PackError::Damaged)?;

    let mut before = 0;
    let tell = |done: u64| {
        if let Some(shared) = shared.upgrade()
            && let Some(entry) = lock(&shared.entries).get_mut(&offer.language)
            && let Some(download) = entry.download.as_mut().filter(|one| one.run == run)
        {
            download.done = done;
        }
    };
    for file in &manifest.files {
        if whole(&part, file).is_err() {
            let size = usize::try_from(file.bytes).map_err(|_| PackError::Damaged)?;
            let bytes = attempt(limits, || {
                let address = address(&base, offer, &file.name);
                let (client, tell) = (&client, &tell);
                async move {
                    let progress = |done: usize| tell(before + done as u64);
                    net::fetch(client, &address, size, limits.budget(size), progress).await
                }
            })
            .await?;
            if bytes.len() != size || sha256(&bytes) != file.sha256 {
                return Err(PackError::Damaged);
            }
            write_whole(&part, &file.name, &bytes).map_err(|error| disk(&error))?;
        }
        before += file.bytes;
        tell(before);
    }
    write_whole(&part, MANIFEST, &text).map_err(|error| disk(&error))?;

    let pack = Pack {
        manifest: manifest.clone(),
        manifest_sha256: offer.manifest_sha256.clone(),
        folder: part.clone(),
        serial: run,
    };
    let shared = shared.upgrade().ok_or(gone)?;
    // The worker may need seconds, and this thread is not ours to hold.
    let proved = async_runtime::spawn_blocking(move || {
        let texts = pack.texts().map_err(|_| PackError::Blocked)?;
        (shared.proof)(&texts)
    });
    proved.await.unwrap_or(Err(gone)).inspect_err(|error| {
        if *error == PackError::Damaged {
            // It would fail again in the same way.
            let _ = fs::remove_dir_all(&part);
        }
    })?;
    Ok(manifest)
}

fn part_of(shared: &Shared, offer: &Offer) -> PathBuf {
    shared
        .directory
        .join(&offer.language)
        .join(format!("{}.part", offer.version))
}

/// Asks again after a failure of the host, as the updater does. A file that is not there is one of those.
async fn attempt<F>(limits: Limits, fetch: impl Fn() -> F) -> Result<Vec<u8>, PackError>
where
    F: Future<Output = Result<Option<Vec<u8>>, UpdateError>>,
{
    let mut count = 1;
    loop {
        match fetch().await {
            Ok(Some(bytes)) => return Ok(bytes),
            Err(UpdateError::Server) | Ok(None) if count < ATTEMPTS => {
                tokio::time::sleep(limits.pause * count).await;
                count += 1;
            }
            Ok(None) => return Err(PackError::Server),
            Err(error) => return Err(error.into()),
        }
    }
}

/// Gives the collected pack its name and throws away the other versions.
fn settle(
    shared: &Shared,
    offer: &Offer,
    manifest: Manifest,
    serial: u64,
) -> Result<Pack, PackError> {
    let home = shared.directory.join(&manifest.language);
    let folder = home.join(&manifest.version);
    let part = home.join(format!("{}.part", manifest.version));
    if folder.exists() {
        fs::remove_dir_all(&folder).map_err(|error| disk(&error))?;
    }
    fs::rename(&part, &folder).map_err(|error| disk(&error))?;

    for entry in fs::read_dir(&home).into_iter().flatten().flatten() {
        if entry.path() != folder {
            // Best effort: at the next start the offered version counts.
            let _ = fs::remove_dir_all(entry.path());
        }
    }
    Ok(Pack {
        manifest,
        manifest_sha256: offer.manifest_sha256.clone(),
        folder,
        serial,
    })
}
