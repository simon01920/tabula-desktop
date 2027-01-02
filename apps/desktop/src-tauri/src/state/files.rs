// SPDX-License-Identifier: AGPL-3.0-only
//! Files in pages between the interface and the store: on their way in, shown, opened in other programs, and cleaned up.
//!
//! **In.** Bytes are copied beside the store, so that a large file holds up nobody; only its record goes through
//! [`AppState::change`]. The page sends pieces, or Rust copies what the student chose in the system's dialog; both are an
//! *upload* until [`AppState::finish_upload`] has stored the record. Only then may a block name it.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use tabula_core::Uuid;
use tabula_store::{Attachment, AttachmentError, Incoming, IncomingFile, NewAttachment, Reader};

use super::calendar::PickError;
use super::notes::{NoteRefusal, PageError, RecordType};
use super::{AppState, ChangeError, Changed, Step, StoreError, lock, log, save_error, store_error};
use crate::commands::{CommandError, FileRefusal, new_id};
use crate::files::system::{Choice, Desktop, is_from_the_web};
use crate::files::working::{self, Copy, CopyError, Original, hash_of};
use crate::files::{self, Show, clean_name};

/// One piece of the page (EDITOR §2.5).
pub const MAX_PIECE: usize = 4 * 1024 * 1024;
/// One exported note, its pictures inside.
// shortcut: one call with base64 in JSON; take `tauri::ipc::Request` with raw bytes if notes full of photos are slow.
pub(crate) const MAX_EXPORT: usize = 200 * 1024 * 1024;
/// What an export may offer to save.
const EXPORTED: [&str; 5] = ["md", "txt", "html", "docx", "pdf"];
/// Why an export is not on the disk: another program holds the file that it would replace, or the disk refuses.
fn not_written(error: &std::io::Error, to: &Path) -> FileRefusal {
    // Windows: "access denied" for an open file, 32 for one that is shared with nobody.
    let is_held = error.kind() == std::io::ErrorKind::PermissionDenied && to.exists()
        || cfg!(windows) && error.raw_os_error() == Some(32);
    if is_held {
        FileRefusal::InUse
    } else {
        FileRefusal::DiskFull
    }
}

/// A folder for the files of an export that was not there before: "Tides assets", else "Tides assets 2".
fn new_folder(text: &Path) -> std::io::Result<(String, PathBuf)> {
    let stem = text.file_stem().unwrap_or_default().to_string_lossy();
    for number in 1..100 {
        let name = match number {
            1 => format!("{stem} assets"),
            _ => format!("{stem} assets {number}"),
        };
        let folder = text.with_file_name(&name);
        match std::fs::create_dir(&folder) {
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            made => return made.map(|()| (name, folder)),
        }
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

/// A name inside a Markdown or HTML link: what would end or change the link is written as its code.
fn in_a_link(name: &str) -> String {
    let code = |sign: char| match sign {
        ' ' | '"' | '#' | '%' | '&' | '(' | ')' | '<' | '>' | '?' => {
            format!("%{:02X}", sign as u32)
        }
        _ => sign.to_string(),
    };
    name.chars().map(code).collect()
}

/// Uploads from the page at the same time: each has a file open.
const MAX_UPLOADS: usize = 16;
/// Without a piece for this long the page has forgotten it.
const ABANDONED: Duration = Duration::from_secs(10 * 60);
/// A file of the dialog waits for its turn, and is only a name until then.
const FORGOTTEN: Duration = Duration::from_secs(24 * 60 * 60);

/// Kinds whose pictures, sound and video may be shown. Never an AI page, never one that this build does not know.
const SHOWN: [&str; 4] = ["file", "imagePreview", "aiInfographic", "aiAudio"];
/// Kinds that other programs may get (SYNC_CONTRACT §9, SECURITY §4.1).
const OPENED: [&str; 5] = [
    "file",
    "imagePreview",
    "aiInfographic",
    "aiAudio",
    "slidePictures",
];

#[derive(Default)]
pub struct Files {
    uploads: Mutex<HashMap<Uuid, Arc<Upload>>>,
    /// Absent in a test run: nothing may come up on the screen then.
    desktop: OnceLock<Box<dyn Desktop>>,
    /// Held while a dialog of ours is open.
    dialog: Mutex<()>,
    /// Held by whoever makes, hands over or deletes a working copy. Whether those of earlier runs have been looked at. Taken
    /// before the store where both are.
    are_tidied: Mutex<bool>,
}

struct Upload {
    page: Uuid,
    name: String,
    source: Source,
    bytes: AtomicU64,
    is_stopped: AtomicBool,
    touched: Mutex<Instant>,
}

enum Source {
    /// Taken out at the end.
    Pieces(Mutex<Option<Incoming>>),
    /// Taken out when the copy begins.
    Path(Mutex<Option<PathBuf>>),
}

impl Upload {
    fn new(page: Uuid, name: String, source: Source) -> Arc<Self> {
        Arc::new(Upload {
            page,
            name,
            source,
            bytes: AtomicU64::new(0),
            is_stopped: AtomicBool::new(false),
            touched: Mutex::new(Instant::now()),
        })
    }

    fn is_abandoned(&self, idle: Duration) -> bool {
        match &self.source {
            Source::Pieces(_) => idle >= ABANDONED,
            Source::Path(path) => idle >= FORGOTTEN && lock(path).is_some(),
        }
    }
}

impl Files {
    /// Before the data is closed. A copy that is just being made ends at its next piece.
    pub(super) fn stop_uploads(&self) {
        for (_, upload) in lock(&self.uploads).drain() {
            upload.is_stopped.store(true, Ordering::Relaxed);
        }
    }

    /// An upload that nobody goes on with must not hold its bytes until the end of the run.
    pub(super) fn drop_abandoned(&self) {
        lock(&self.uploads).retain(|_, upload| {
            let idle = lock(&upload.touched).elapsed();
            !upload.is_abandoned(idle)
        });
    }
}

/// Why nothing was done.
#[derive(Debug)]
pub enum FileError {
    Refused(FileRefusal),
    /// The store or the app is not able to.
    Failed(CommandError),
}

impl From<CommandError> for FileError {
    fn from(error: CommandError) -> Self {
        FileError::Failed(error)
    }
}

impl From<FileRefusal> for FileError {
    fn from(refusal: FileRefusal) -> Self {
        FileError::Refused(refusal)
    }
}

impl From<AttachmentError> for FileRefusal {
    fn from(error: AttachmentError) -> Self {
        match error {
            AttachmentError::NotFound => FileRefusal::NotFound,
            AttachmentError::Empty => FileRefusal::Empty,
            AttachmentError::TooLarge => FileRefusal::TooLarge,
            AttachmentError::NotAFile => FileRefusal::NotAFile,
            // Sizes are checked before they are handed to the store.
            AttachmentError::Unreadable | AttachmentError::BadPixels => FileRefusal::Unreadable,
            AttachmentError::Changed => FileRefusal::ChangedWhileCopied,
            AttachmentError::Stopped => FileRefusal::UploadEnded,
            AttachmentError::FileMissing => FileRefusal::FileMissing,
            AttachmentError::FileDamaged => FileRefusal::FileDamaged,
        }
    }
}

impl From<StoreError> for FileError {
    fn from(error: StoreError) -> Self {
        FileError::Refused(match error {
            StoreError::Attachment(error) => error.into(),
            StoreError::Page(PageError::Deleted) => FileRefusal::PageDeleted,
            StoreError::Page(_) => FileRefusal::PageMissing,
            StoreError::Note(NoteRefusal::NotANote) => FileRefusal::NotANote,
            StoreError::DiskFull => FileRefusal::DiskFull,
            error => return FileError::Failed(save_error(error)),
        })
    }
}

impl From<ChangeError> for FileError {
    fn from(error: ChangeError) -> Self {
        match error {
            ChangeError::Page(error) => StoreError::Page(error).into(),
            ChangeError::Note(refusal) => StoreError::Note(refusal).into(),
            ChangeError::File(error) => StoreError::Attachment(error).into(),
            ChangeError::Refused(error) => StoreError::Edit(error).into(),
            ChangeError::Failed(error) => FileError::Failed(error),
        }
    }
}

impl From<std::io::Error> for FileError {
    fn from(error: std::io::Error) -> Self {
        StoreError::from(error).into()
    }
}

impl From<CopyError> for FileError {
    fn from(error: CopyError) -> Self {
        match error {
            CopyError::Damaged => FileRefusal::FileDamaged.into(),
            CopyError::Io(error) => error.into(),
        }
    }
}

type Outcome<T> = Result<T, FileError>;

/// A record, and what is true of its file on this computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub record: Attachment,
    pub show: Show,
    pub is_missing: bool,
    /// Another program has changed the working copy.
    pub has_new_version: bool,
}

/// A working copy that was changed and not kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub page: Uuid,
    pub id: Uuid,
    pub copy: working::Changed,
}

impl ChangedFile {
    /// Names exactly this change; `None` while another program holds the file.
    pub fn change(&self) -> Option<String> {
        let content = self.copy.content.as_ref()?;
        Some(format!("{}:{content}", self.id))
    }
}

/// Why a page was not deleted for good.
#[derive(Debug)]
pub enum PurgeStop {
    /// These changes were not confirmed.
    Unconfirmed(Vec<ChangedFile>),
    Failed(ChangeError),
}

impl From<ChangeError> for PurgeStop {
    fn from(error: ChangeError) -> Self {
        PurgeStop::Failed(error)
    }
}

/// What [`AppState::open_file`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    Opened,
    ShownInFolder,
    Cancelled,
}

impl AppState {
    /// Without this, everything that needs the system is refused.
    pub fn set_desktop(&self, desktop: Box<dyn Desktop>) {
        let _ = self.files.desktop.set(desktop);
    }

    fn desktop(&self) -> Outcome<&dyn Desktop> {
        let desktop = self.files.desktop.get();
        Ok(&**desktop.ok_or(FileRefusal::NotAvailable)?)
    }

    fn file_reader(&self) -> Result<Reader, CommandError> {
        Ok(self.reader()?.0)
    }

    fn copies(&self) -> PathBuf {
        self.folder.join("opened")
    }

    /// Asked before anything is copied; the store asks again.
    fn require_live_page(&self, page: Uuid) -> Outcome<()> {
        let data = self.data()?;
        let page = data.notebook().page(page);
        let page = page.ok_or(FileRefusal::PageMissing)?;
        if page.is_deleted {
            return Err(FileRefusal::PageDeleted.into());
        }
        page.is_note()
            .then_some(())
            .ok_or(FileRefusal::NotANote.into())
    }

    /// Lets the student choose a calendar file; `None` when it was cancelled.
    pub(super) fn ask_for_calendar(&self) -> Result<Option<PathBuf>, PickError> {
        let desktop = self.files.desktop.get().ok_or(PickError::NotAvailable)?;
        let _open = self.files.dialog.try_lock().map_err(|_| PickError::Busy)?;
        Ok(desktop.pick_calendar())
    }

    /// Lets the student choose files. Nothing is copied yet: that is [`AppState::finish_upload`], one after the other.
    pub fn pick_files(&self, page: Uuid, only_pictures: bool) -> Outcome<Vec<(Uuid, String, u64)>> {
        self.require_live_page(page)?;
        let desktop = self.desktop()?;
        let paths = {
            let _open = self
                .files
                .dialog
                .try_lock()
                .map_err(|_| FileRefusal::Busy)?;
            desktop.pick(only_pictures)
        };
        let mut picked = Vec::new();
        for path in paths {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let name = clean_name(&name, files::MAX_NAME);
            // Only for the progress; it is counted again.
            let bytes = std::fs::metadata(&path).map_or(0, |data| data.len());
            let id = new_id()?;
            let source = Source::Path(Mutex::new(Some(path)));
            let upload = Upload::new(page, name.clone(), source);
            lock(&self.files.uploads).insert(id, upload);
            picked.push((id, name, bytes));
        }
        Ok(picked)
    }

    /// For bytes that only the page has: dropped or pasted.
    pub fn begin_upload(&self, page: Uuid, name: &str) -> Outcome<Uuid> {
        self.require_live_page(page)?;
        self.files.drop_abandoned();
        let id = new_id()?;
        let mut uploads = lock(&self.files.uploads);
        let from_page = |upload: &&Arc<Upload>| matches!(upload.source, Source::Pieces(_));
        if uploads.values().filter(from_page).count() >= MAX_UPLOADS {
            return Err(FileRefusal::TooManyUploads.into());
        }
        let source = Source::Pieces(Mutex::new(Some(Incoming::begin(&self.folder)?)));
        let name = clean_name(name, files::MAX_NAME);
        uploads.insert(id, Upload::new(page, name, source));
        Ok(id)
    }

    fn upload(&self, id: Uuid) -> Outcome<Arc<Upload>> {
        let upload = lock(&self.files.uploads).get(&id).cloned();
        Ok(upload.ok_or(FileRefusal::UploadEnded)?)
    }

    /// The next piece, `at` being the bytes before it. Gives the bytes so far. After a failure the upload is over and has left
    /// nothing; only a wrong place can be put right.
    pub fn upload_piece(&self, id: Uuid, at: u64, piece: &[u8]) -> Outcome<u64> {
        let upload = self.upload(id)?;
        let Source::Pieces(incoming) = &upload.source else {
            return Err(FileRefusal::UploadEnded.into());
        };
        if piece.len() > MAX_PIECE {
            return Err(FileRefusal::Malformed.into());
        }
        let mut incoming = lock(incoming);
        let file = incoming.as_mut().ok_or(FileRefusal::UploadEnded)?;
        if at != file.bytes() {
            return Err(FileRefusal::WrongPlace.into());
        }
        if let Err(error) = file.write(piece) {
            *incoming = None;
            lock(&self.files.uploads).remove(&id);
            return Err(error.into());
        }
        upload.bytes.store(file.bytes(), Ordering::Relaxed);
        *lock(&upload.touched) = Instant::now();
        Ok(file.bytes())
    }

    /// The bytes that are copied so far.
    pub fn upload_progress(&self, id: Uuid) -> Outcome<u64> {
        Ok(self.upload(id)?.bytes.load(Ordering::Relaxed))
    }

    /// Ends an upload and removes its bytes. One that is finished stays: delete its block.
    pub fn cancel_upload(&self, id: Uuid) {
        if let Some(upload) = lock(&self.files.uploads).remove(&id) {
            upload.is_stopped.store(true, Ordering::Relaxed);
        }
    }

    /// Copies a chosen file, or takes the one whose pieces are all here, and stores its record. When this answers, the file
    /// and the record are on the disk, and a block may name it.
    pub fn finish_upload(&self, id: Uuid) -> Outcome<Found> {
        let upload = self.upload(id)?;
        let stored = self.store_upload(&upload);
        lock(&self.files.uploads).remove(&id);
        stored
    }

    fn store_upload(&self, upload: &Upload) -> Outcome<Found> {
        let (file, web_mark) = match &upload.source {
            // The web view does not say where the bytes come from, so they count as from the internet: a document with
            // macros must not lose the system's protection by being dropped here.
            Source::Pieces(incoming) => (lock(incoming).take(), true),
            Source::Path(path) => {
                let path = lock(path).take().ok_or(FileRefusal::UploadEnded)?;
                let mut file = Incoming::begin(&self.folder)?;
                file.copy(&path, |bytes| {
                    upload.bytes.store(bytes, Ordering::Relaxed);
                    !upload.is_stopped.load(Ordering::Relaxed)
                })?;
                (Some(file), is_from_the_web(&path))
            }
        };
        let file = file.ok_or(FileRefusal::UploadEnded)?.finish()?;
        if upload.is_stopped.load(Ordering::Relaxed) {
            return Err(FileRefusal::UploadEnded.into());
        }
        self.store_file(upload.page, file, &upload.name, web_mark)
    }

    fn store_file(
        &self,
        page: Uuid,
        file: IncomingFile,
        name: &str,
        web_mark: bool,
    ) -> Outcome<Found> {
        let id = new_id()?;
        let new = NewAttachment {
            id,
            page,
            mime_type: files::mime(file.head(), name),
            file_name: name.to_owned(),
            web_mark,
            pixels: files::pixel_size(&mut file.open()?),
            file,
        };
        self.change(Step::Attach(new))?;
        let found = self.files_in(page, &[id])?.pop().flatten();
        Ok(found.ok_or(FileRefusal::NotFound)?)
    }

    /// Gives a page its own records for files of other pages, before blocks that name them are pasted into it.
    pub fn copy_files(&self, page: Uuid, ids: &[Uuid]) -> Outcome<Vec<Option<Found>>> {
        self.change(Step::CopyAttachments(page, ids))?;
        Ok(self.files_in(page, ids)?)
    }

    fn describe(&self, reader: &Reader, record: Attachment) -> Found {
        let mut found = Found {
            record,
            show: Show::Card,
            is_missing: true,
            has_new_version: false,
        };
        let Ok(mut file) = reader.attachment_file(&found.record) else {
            return found;
        };
        found.is_missing = false;
        if SHOWN.contains(&&*found.record.kind) {
            found.show = files::look(&mut file).map_or(Show::Card, |(_, show)| show);
        }
        let copy = working::find(&self.copies(), &original(&found.record, file));
        found.has_new_version = matches!(copy, Ok(Copy::Changed(_)));
        found
    }

    /// What the blocks of a page mean with these IDs, in their order.
    pub fn files_in(&self, page: Uuid, ids: &[Uuid]) -> Result<Vec<Option<Found>>, CommandError> {
        let reader = self.file_reader()?;
        let find = |id: &Uuid| {
            let record = reader.attachment_in(page, *id).map_err(store_error)?;
            Ok(record.map(|record| self.describe(&reader, record)))
        };
        ids.iter().map(find).collect()
    }

    /// For the protocol: a stored file that the page may ask for, with its hash. What it is, only its bytes tell.
    pub fn shown_file(&self, id: Uuid) -> Result<Option<(File, [u8; 32])>, CommandError> {
        let reader = self.file_reader()?;
        let record = reader.attachment(id).map_err(store_error)?;
        let record = record.filter(|record| SHOWN.contains(&&*record.kind));
        Ok(record.and_then(|record| Some((reader.attachment_file(&record).ok()?, record.sha256))))
    }

    /// The record that a block means and its file, for other programs.
    fn original_in(&self, page: Uuid, id: Uuid) -> Outcome<(Attachment, Original)> {
        let reader = self.file_reader()?;
        let record = reader.attachment_in(page, id)?;
        let record = record.ok_or(FileRefusal::NotFound)?;
        if !OPENED.contains(&&*record.kind) {
            return Err(FileRefusal::NotOpenable.into());
        }
        let file = reader.attachment_file(&record)?;
        let original = original(&record, file);
        Ok((record, original))
    }

    fn working_copy(&self, page: Uuid, id: Uuid) -> Outcome<(Attachment, PathBuf)> {
        let desktop = self.desktop()?;
        let _copies = self.tidied_copies();
        let (record, original) = self.original_in(page, id)?;
        let mark = |path: &Path| match record.web_mark {
            true => desktop.mark(path),
            false => Ok(()),
        };
        let path = working::make(&self.copies(), original, &mark)?;
        Ok((record, path))
    }

    /// Opens a working copy in its default program. Asks before a program, a script or a shortcut, until the student has let
    /// these bytes run once.
    pub fn open_file(&self, page: Uuid, id: Uuid, language: &str) -> Outcome<Opening> {
        let desktop = self.desktop()?;
        let (_, path) = self.working_copy(page, id)?;
        // The name and the bytes that the system will see, not those of the record.
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let ending = files::ending(&name);
        loop {
            let mut copy = File::open(&path)?;
            let Some(danger) = files::danger(&name, &files::head(&mut copy)?) else {
                break;
            };
            copy.rewind()?;
            // The yes is for these bytes. They are read again after it, because the question can stand for an hour.
            let sha256 = hash_of(&mut copy)?;
            if self.file_reader()?.may_run(&sha256, &ending)? {
                break;
            }
            let choice = {
                let dialog = self.files.dialog.try_lock();
                let _open = dialog.map_err(|_| FileRefusal::Busy)?;
                desktop.ask(&name, danger, language)
            };
            match choice {
                Choice::Cancel => return Ok(Opening::Cancelled),
                Choice::ShowInFolder => {
                    desktop.show(&path)?;
                    return Ok(Opening::ShownInFolder);
                }
                Choice::Open => self
                    .write_note(|store| store.allow_run(&sha256, &ending))
                    .map_err(CommandError::from)?,
            }
        }
        desktop.open(&path)?;
        Ok(Opening::Opened)
    }

    pub fn show_file(&self, page: Uuid, id: Uuid) -> Outcome<()> {
        let desktop = self.desktop()?;
        let (_, path) = self.working_copy(page, id)?;
        Ok(desktop.show(&path)?)
    }

    /// Writes the stored file to a place that the student chooses. False: cancelled.
    pub fn save_file(&self, page: Uuid, id: Uuid) -> Outcome<bool> {
        let desktop = self.desktop()?;
        let (record, mut original) = self.original_in(page, id)?;
        let to = {
            let _open = self
                .files
                .dialog
                .try_lock()
                .map_err(|_| FileRefusal::Busy)?;
            desktop.save_as(&original.name)
        };
        let Some(to) = to else {
            return Ok(false);
        };
        working::save(&mut original, &to, &|path| {
            if record.web_mark {
                // An ordinary USB stick cannot keep the mark. The copy is what the student wants.
                let _ = desktop.mark(path);
            }
            Ok(())
        })?;
        Ok(true)
    }

    /// The type and bytes of a picture of the page, told by the bytes themselves.
    pub fn picture(&self, page: Uuid, id: Uuid) -> Outcome<(&'static str, Vec<u8>)> {
        let (_, original) = self.original_in(page, id)?;
        let mut file = original.file;
        let unreadable = |_| FileRefusal::NotOpenable;
        let (mime, show) = files::look(&mut file).map_err(unreadable)?;
        let mut bytes = Vec::new();
        file.rewind().map_err(unreadable)?;
        let mut most = file.take(files::MAX_PICTURE_BYTES + 1);
        most.read_to_end(&mut bytes).map_err(unreadable)?;
        if !matches!(show, Show::Picture) || bytes.len() as u64 > files::MAX_PICTURE_BYTES {
            return Err(FileRefusal::NotOpenable.into());
        }
        Ok((mime, bytes))
    }

    /// Writes an exported note to a place that the student chooses, and the files that it links into a new folder beside
    /// it, named after it: nothing that is there is ever replaced. A text names that folder `folder`, a random word of
    /// the page. False: cancelled. The page gives the names, so each must be a plain name of a file.
    pub fn export_file(
        &self,
        page: Uuid,
        name: &str,
        extension: &str,
        mut data: Vec<u8>,
        folder: Uuid,
        files: &[(Uuid, &str)],
    ) -> Outcome<bool> {
        let is_plain = |name: &str| clean_name(name, files::MAX_NAME + 16) == name;
        if data.len() > MAX_EXPORT {
            return Err(FileRefusal::TooLarge.into());
        }
        if !EXPORTED.contains(&extension) || !files.iter().all(|(_, name)| is_plain(name)) {
            return Err(FileRefusal::Malformed.into());
        }
        let desktop = self.desktop()?;
        // Before the dialog: a file that cannot be given refuses the whole export.
        let mut originals = Vec::new();
        for (id, name) in files {
            originals.push((*name, self.original_in(page, *id)?));
        }
        let to = {
            let _open = self
                .files
                .dialog
                .try_lock()
                .map_err(|_| FileRefusal::Busy)?;
            desktop.save_as(&format!("{}.{extension}", clean_name(name, 100)))
        };
        let Some(to) = to else {
            return Ok(false);
        };
        if !originals.is_empty() {
            // Only a text can name the folder.
            let mut text = String::from_utf8(data).map_err(|_| FileRefusal::Malformed)?;
            let (folder_name, made) = new_folder(&to)?;
            text = text.replace(&folder.to_string().to_lowercase(), &in_a_link(&folder_name));
            text = text.replace(&folder.to_string().to_uppercase(), &in_a_link(&folder_name));
            for (name, (record, mut original)) in originals {
                let saved = working::save(&mut original, &made.join(name), &|path| {
                    if record.web_mark {
                        let _ = desktop.mark(path);
                    }
                    Ok(())
                });
                saved.map_err(|error| match error {
                    CopyError::Io(error) => not_written(&error, &made.join(name)),
                    CopyError::Damaged => FileRefusal::FileDamaged,
                })?;
            }
            data = text.into_bytes();
        }
        // Last: a text whose files are missing is not left behind.
        working::save_bytes(&data, &to).map_err(|error| not_written(&error, &to))?;
        Ok(true)
    }

    /// "Keep the new version": stores the changed working copy as a new file of the page. The block has to name it then; the
    /// old one stays for the history.
    pub fn keep_new_version(&self, page: Uuid, id: Uuid) -> Outcome<Found> {
        self.require_live_page(page)?;
        let _copies = self.tidied_copies();
        let (record, original) = self.original_in(page, id)?;
        let Copy::Changed(path) = working::find(&self.copies(), &original)? else {
            return Err(FileRefusal::NothingNew.into());
        };
        let mut file = Incoming::begin(&self.folder)?;
        file.copy(&path, |_| true)?;
        let stored = self.store_file(page, file.finish()?, &record.file_name, record.web_mark)?;
        // The program may still save into the old copy. Without this it is only not offered.
        let _ = working::hand_over(
            &self.copies(),
            record.id,
            stored.record.id,
            &stored.record.sha256,
        );
        Ok(stored)
    }

    /// Deletes the changed working copy. The stored file was never changed. Gives the names of other files that were saved
    /// beside the copy: they stay.
    pub fn discard_new_version(&self, page: Uuid, id: Uuid) -> Outcome<Vec<String>> {
        let _copies = self.tidied_copies();
        let (record, _) = self.original_in(page, id)?;
        working::discard(&self.copies(), record.id).map_err(|_| FileRefusal::InUse.into())
    }

    /// The changed copies that would go with a page in "Recently deleted" and the subpages deleted with it.
    pub fn changed_files(&self, page: Uuid) -> Result<Vec<ChangedFile>, CommandError> {
        let data = self.data()?;
        let reader = self.file_reader()?;
        let mut changed = Vec::new();
        for page in data.notebook().deleted_family(page) {
            for record in reader.attachments_of(page).map_err(store_error)? {
                if let Some(copy) = working::changed(&self.copies(), record.id) {
                    changed.push(ChangedFile {
                        page,
                        id: record.id,
                        copy,
                    });
                }
            }
        }
        changed.sort_by(|a, b| (&a.copy.name, a.id).cmp(&(&b.copy.name, b.id)));
        Ok(changed)
    }

    /// The only way to delete a page for good. Refuses while there is a changed copy that is not in `confirmed`, with the
    /// content that it has now: the student may have saved again since the question.
    pub fn purge(&self, page: Uuid, confirmed: &[String]) -> Result<Changed, PurgeStop> {
        // Held to the end, so that no copy is made or handed over in between.
        let _copies = self.tidied_copies();
        let changed = self.changed_files(page).map_err(ChangeError::Failed)?;
        let is_confirmed = |file: &ChangedFile| {
            let change = file.change();
            change.is_some_and(|change| confirmed.contains(&change))
        };
        if !changed.iter().all(is_confirmed) {
            return Err(PurgeStop::Unconfirmed(changed));
        }
        for file in changed {
            if let Some(content) = file.copy.content {
                working::give_up(&self.copies(), file.id, content)
                    .map_err(|error| ChangeError::from(StoreError::from(error)))?;
            }
        }
        let done = self.change(Step::Purge(page))?;
        for (kind, id) in &done.changed {
            if *kind == RecordType::Attachment
                && let Err(error) = working::forget(&self.copies(), *id)
            {
                // The next start tries again.
                log(&error.into());
            }
        }
        Ok(done)
    }

    /// Once in each run, before the first copy is opened: deletes the unchanged ones of earlier runs.
    pub(super) fn tidied_copies(&self) -> MutexGuard<'_, bool> {
        let mut are_tidied = lock(&self.files.are_tidied);
        if *are_tidied {
            return are_tidied;
        }
        let Ok(reader) = self.file_reader() else {
            return are_tidied;
        };
        // The bytes themselves are read: the record may be there and the file lost.
        let is_stored = |hash: [u8; 32]| {
            let file = reader.content(&hash).ok().flatten();
            file.is_some_and(|mut file| hash_of(&mut file).is_ok_and(|found| found == hash))
        };
        let is_gone = |id| reader.attachment(id).is_ok_and(|record| record.is_none());
        if let Err(error) = working::tidy(&self.copies(), is_stored, is_gone) {
            log(&error.into());
        }
        *are_tidied = true;
        are_tidied
    }

    /// After the backup of the day and the trash, never beside a backup.
    pub(super) fn clean_files(&self) {
        let now = self.now();
        if self
            .write_note(|store| store.clean_attachments(now))
            .is_err()
        {
            // Nothing is lost: the next day looks again.
            eprintln!("files: not cleaned up");
        }
    }
}

fn original(record: &Attachment, file: File) -> Original {
    Original {
        id: record.id,
        // Again, because a record can come from another device.
        name: clean_name(&record.file_name, files::MAX_DISK_NAME),
        sha256: record.sha256,
        file,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Dev;
    use crate::state::notes::NewPage;

    fn page(state: &AppState) -> Uuid {
        let new = NewPage {
            id: new_id().expect("id"),
            title: "Vektory".to_owned(),
            icon: None,
            paper: None,
            subject_id: None,
            parent_page_id: None,
            spell_language: "sk".to_owned(),
        };
        let create = |edit: &mut super::super::NotebookEdit| edit.create_page(&new).map(|_| ());
        let step = Step::Notebook(Some("page.create"), &create);
        state.change(step).expect("created");
        new.id
    }

    #[test]
    fn the_look_of_the_day_deletes_what_nobody_needs() {
        let dir = tempfile::tempdir().expect("directory");
        let state = AppState::open(dir.path(), Dev::default());
        let (gone, kept) = (page(&state), page(&state));
        for (page, bytes) in [(gone, b"gone"), (kept, b"kept")] {
            let upload = state.begin_upload(page, "a.txt").expect("begun");
            state.upload_piece(upload, 0, bytes).expect("copied");
            state.finish_upload(upload).expect("stored");
        }
        let count = || {
            let files = std::fs::read_dir(dir.path().join("attachments"));
            files.expect("folder").count()
        };
        assert_eq!(count(), 2);
        let delete = |edit: &mut super::super::NotebookEdit| edit.delete_page(gone);
        let step = Step::Notebook(Some("page.delete"), &delete);
        state.change(step).expect("deleted");
        state.purge(gone, &[]).expect("purged");
        assert_eq!(count(), 2, "not before the backup of the day");
        assert!(state.keep_a_day());
        assert_eq!(count(), 1);
        state.close();
    }

    /// Nobody is at the screen.
    struct Nobody;

    impl Desktop for Nobody {
        fn pick_calendar(&self) -> Option<PathBuf> {
            None
        }
        fn pick(&self, _only_pictures: bool) -> Vec<PathBuf> {
            Vec::new()
        }
        fn save_as(&self, _name: &str) -> Option<PathBuf> {
            None
        }
        fn ask(&self, _name: &str, _danger: files::Danger, _language: &str) -> Choice {
            Choice::Cancel
        }
        fn open(&self, _path: &Path) -> std::io::Result<()> {
            Ok(())
        }
        fn show(&self, _path: &Path) -> std::io::Result<()> {
            Ok(())
        }
        fn mark(&self, _path: &Path) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// The purge without a question passes a whole family over while one page of it has a changed file, and says so.
    #[test]
    fn the_trash_keeps_a_page_with_changed_files_and_says_so() {
        const DAY: i64 = 24 * 60 * 60 * 1000;
        let dir = tempfile::tempdir().expect("directory");
        let mut state = AppState::open(dir.path(), Dev::default());
        // A clock that stands is only for data that is thrown away.
        state.temporary = vec![dir.path().to_path_buf()];
        let start = state.now();
        state.fixed_now = Some(start);
        state.set_desktop(Box::new(Nobody));
        let (top, below, other) = (page(&state), page(&state), page(&state));
        let change = |edit: &mut super::super::NotebookEdit| {
            edit.move_page(below, None, Some(top), None)?;
            edit.delete_page(top)?;
            edit.delete_page(other)
        };
        let upload = state.begin_upload(below, "essay.txt").expect("begun");
        state.upload_piece(upload, 0, b"first").expect("copied");
        let id = state.finish_upload(upload).expect("stored").record.id;
        let (_, copy) = state.working_copy(below, id).expect("copy");
        std::fs::write(&copy, "my work").expect("saved");
        let step = Step::Notebook(Some("page.delete"), &change);
        state.change(step).expect("deleted");
        for day in [0, 14, 28] {
            state.fixed_now = Some(start + day * DAY + 1);
            state.back_up(Duration::ZERO).expect("a backup");
            assert_eq!(state.empty_trash().expect("looked"), [], "day {day}");
        }
        let is_there = |state: &AppState, page| {
            let data = state.data().expect("data");
            data.notebook().page(page).is_some()
        };
        assert!(is_there(&state, other));
        state.fixed_now = Some(start + 42 * DAY);
        for _ in 0..2 {
            assert_eq!(state.empty_trash().expect("looked"), [top]);
            assert!(is_there(&state, top) && is_there(&state, below));
            assert!(!is_there(&state, other));
            assert_eq!(std::fs::read(&copy).expect("kept"), b"my work");
        }
        state.discard_new_version(below, id).expect("discarded");
        assert_eq!(state.empty_trash().expect("looked"), []);
        assert!(!is_there(&state, top) && !is_there(&state, below));
        state.close();
    }

    #[test]
    fn an_upload_that_nobody_goes_on_with_is_given_up() {
        let dir = tempfile::tempdir().expect("directory");
        let file = Incoming::begin(dir.path()).expect("begun");
        let pieces = Source::Pieces(Mutex::new(Some(file)));
        let pieces = Upload::new(Uuid::from_bytes([1; 16]), String::new(), pieces);
        let path = Source::Path(Mutex::new(Some(PathBuf::new())));
        let path = Upload::new(Uuid::from_bytes([1; 16]), String::new(), path);
        let minutes = |minutes: u64| Duration::from_secs(minutes * 60);
        assert!(!pieces.is_abandoned(minutes(9)) && pieces.is_abandoned(minutes(10)));
        assert!(!path.is_abandoned(minutes(10)) && path.is_abandoned(minutes(24 * 60)));
        // One that is just being copied is not touched, however long it takes.
        if let Source::Path(path) = &path.source {
            lock(path).take();
        }
        assert!(!path.is_abandoned(minutes(24 * 60)));
    }
}
