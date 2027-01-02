// SPDX-License-Identifier: AGPL-3.0-only
//! Notes between the editor and the store: which editors are open, the one way to write into a note
//! ([`AppState::append_note`]), and what is made from notes in the background: text for the search and snapshots.
//!
//! The store keeps bytes and does not know what they mean; `tabula-notes` reads them and cannot store anything. They meet
//! here.
//!
//! **What is not "outside".** The operations that `append_note` takes come from the editor of this window, about a note
//! that it got from `open_note`. They are this device's own and are only looked at for being an update at all. Whatever
//! comes from another device or a file is outside, and must go through a helper process first (ADR-0003). There
//! is none yet, so no function here takes such operations, and [`read_note`] never touches one that is not checked.

use std::collections::HashMap;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tabula_core::Uuid;
use tabula_notes::{Note, NoteError, Replica, is_update, news, text_of_operations};
use tabula_store::{
    Bytes, Gate, MAIN, MAX_BATCH, NOTE_ENGINE, NewOperation, NoteBlock, Reader, Recovered,
    RecoveredText, Seen, Store, StoreError, StoredNote, backups, newest_good_backup,
};
pub use tabula_store::{
    LANGUAGES, MAX_WORD, NO_LANGUAGE, NewPage, NoteRefusal, Notebook, NotebookEdit, OperationState,
    Page, PageError, RecordType, normal_word,
};

/// The ID of a word however it was typed, if it is one.
pub fn word_id(word: &str, language: &str) -> Option<Uuid> {
    Some(tabula_store::word_id(&normal_word(word)?, language))
}

use super::files::PurgeStop;
use super::{AppState, Records, Step, lock, log, save_error, store_error};
use crate::commands::{CommandError, ErrorCode, new_id};

/// Operations in one call of the editor. Leaves room for what is put before them.
pub const MAX_OPERATIONS: usize = MAX_BATCH / 2;
/// Why an operation is set aside. Names the build, because the next one may be able to read it.
pub(super) const UNREADABLE: &str = concat!("unreadable by ", env!("CARGO_PKG_VERSION"));
/// Open editors. The one that was quiet longest has to open its note again.
const MAX_EDITORS: usize = 64;
/// A snapshot is made when this much is not in the last one (ADR-0003).
const SNAPSHOT_OPERATIONS: usize = if cfg!(test) { 20 } else { 200 };
const SNAPSHOT_BYTES: usize = 256 * 1024;
/// Text and snapshot are made once the editor has been quiet this long.
const QUIET: Duration = Duration::from_secs(10);
const TEND_EVERY: Duration = Duration::from_secs(5);
const TEND_PAGES: usize = 16;
/// `lastEditedAt` is written with the first edit, and then at most this often.
const TOUCH_MS: i64 = 10 * 60 * 1000;
/// Edits further apart than this are two points of the history.
const PAUSE_MS: i64 = 10 * 60 * 1000;
const MAX_POINTS: usize = 500;

#[derive(Default)]
pub struct Editors {
    /// Taken before the store where both are.
    open: Mutex<HashMap<Uuid, Editor>>,
    /// Whether nothing was written since [`AppState::tend_notes`] began.
    are_tended: Mutex<bool>,
    /// Told when that cannot wait for the next round.
    is_urgent: Condvar,
}

impl Editors {
    /// Records changed, or the search asks for texts: a page can be back from "Recently deleted".
    pub(super) fn tend_soon(&self) {
        *lock(&self.are_tended) = false;
        self.is_urgent.notify_all();
    }
}

struct Editor {
    page: Uuid,
    /// How many operations of this editor are stored.
    stored: u32,
    /// What it got from other devices and no stored operation says yet.
    news: Vec<Seen>,
    touched_at: Option<i64>,
    /// Since the last touch.
    has_edits: bool,
    written: Instant,
}

/// Why a note is shown and not edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOnly {
    /// Written by a newer app.
    Newer,
    /// A part of it cannot be read.
    Damaged,
    /// A part of it came from outside and has not been checked.
    Unchecked,
    /// Something that it builds on is not here.
    Incomplete,
    /// It is in "Recently deleted".
    Deleted,
}

pub enum Opened {
    Editor {
        session: Uuid,
        /// To be applied in this order to an empty document.
        updates: Vec<Vec<u8>>,
    },
    ReadOnly {
        why: ReadOnly,
        /// Nothing when not even a part can be read.
        note: Option<Note>,
    },
    /// Not a note, as far as this version knows. Never show an editor for it.
    Closed,
    Missing,
}

pub enum Written {
    /// How many operations of this editor are stored now.
    Stored(u32),
    Refused(Refused),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The editor has to open the note again: the data was closed, or it is not one of ours.
    SessionEnded,
    /// Operations before these are missing.
    Gap,
    /// Not an update.
    Malformed,
    TooMany,
    Store(NoteRefusal),
}

/// A point of the history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    /// The last operation of it.
    pub number: i64,
    pub from: i64,
    pub until: i64,
    pub edits: u32,
    pub is_this_device: bool,
}

/// A note as far as this version can read it.
enum Reading {
    /// Everything that is stored.
    Whole {
        updates: Vec<Vec<u8>>,
        news: Vec<Seen>,
        /// `None`: it is beyond the limits of our own check, or the editor wrote something that the check does not know.
        /// The student goes on working; there are only no snapshots.
        replica: Option<Replica>,
        /// Not in the last snapshot.
        is_long: bool,
    },
    Partly {
        why: ReadOnly,
        note: Option<Note>,
        /// An operation that turned out to be unreadable just now.
        bad: Option<i64>,
        /// Text from operations that are not in `note`.
        lost: Vec<String>,
    },
    Foreign,
}

/// The note is not damaged; it is only too much, or too new, for the check.
fn is_limit(error: &NoteError) -> bool {
    matches!(
        error,
        NoteError::Unsupported(_)
            | NoteError::TooLarge(_)
            | NoteError::TooMuchMemory
            | NoteError::TooDeep
    )
}

fn good(note: &StoredNote) -> Vec<tabula_notes::Operation<'_>> {
    let operations = note.operations.iter();
    let operation = |op: &'_ tabula_store::Operation| op.state == OperationState::Good;
    operations
        .filter(|op| operation(op))
        .filter_map(|op| {
            Some(tabula_notes::Operation {
                device: &op.device,
                seq: op.seq,
                seen: &op.seen,
                bytes: op.bytes.as_deref()?,
            })
        })
        .collect()
}

fn base(note: &StoredNote) -> Option<tabula_notes::Snapshot> {
    let first = note.snapshots.first()?;
    Some(tabula_notes::Snapshot {
        bytes: first.bytes.clone(),
        covers: first.coverage.clone(),
    })
}

/// Reads the main part of a page. Slow for a large note, so never while the store is locked.
fn read_note(reader: &Reader, page: Uuid, device: &str) -> Result<Reading, StoreError> {
    let mut stored = reader.note(page, MAIN, Bytes::ToOpen)?;
    let mut bad = None;
    let why = match stored.gate(NOTE_ENGINE) {
        Gate::Foreign => return Ok(Reading::Foreign),
        Gate::Newer => ReadOnly::Newer,
        Gate::Open => {
            let has = |state| stored.operations.iter().any(|op| op.state == state);
            if has(OperationState::Quarantined) {
                ReadOnly::Damaged
            } else if has(OperationState::Unchecked) || !stored.unchecked.is_empty() {
                ReadOnly::Unchecked
            } else {
                match Replica::open(base(&stored).as_ref(), good(&stored)) {
                    Ok(replica) if replica.is_complete() && has_all(&stored, &replica) => {
                        return Ok(whole(&stored, Some(replica), device));
                    }
                    Ok(_) => ReadOnly::Incomplete,
                    Err(error) if is_limit(&error) => return Ok(whole(&stored, None, device)),
                    Err(_) => {
                        // The snapshot, or an operation: v1 has all of them.
                        stored = reader.note(page, MAIN, Bytes::All)?;
                        match first_bad(&stored) {
                            None => {
                                let replica = Replica::open(None, good(&stored)).ok();
                                return Ok(whole(&stored, replica, device));
                            }
                            Some(at) => {
                                let operation = &mut stored.operations[at];
                                operation.state = OperationState::Quarantined;
                                bad = Some(operation.arrival);
                                ReadOnly::Damaged
                            }
                        }
                    }
                }
            }
        }
    };
    let replica = Replica::open_to_read(base(&stored).as_ref(), good(&stored)).ok();
    let mut lost: Vec<Vec<u8>> = Vec::new();
    if why == ReadOnly::Damaged {
        let covers = replica.as_ref().map(|replica| replica.covers().clone());
        let covers = covers.unwrap_or_default();
        for op in &stored.operations {
            let is_in = covers.get(&op.device).is_some_and(|upto| op.seq <= *upto);
            if !is_in
                && op.state != OperationState::Unchecked
                && let Some(bytes) = reader.raw_operation(op.arrival)?
            {
                lost.push(bytes);
            }
        }
    }
    Ok(Reading::Partly {
        why,
        note: replica.map(Replica::into_note),
        bad,
        lost: text_of_operations(lost.iter().map(Vec::as_slice)),
    })
}

/// Whether no older snapshot has something that is nowhere else (KI-21). That cannot happen while every operation is kept.
/// shortcut: such a note is then only read; merge the older snapshot (`Replica::merge_snapshot`) before pruning or sync.
fn has_all(stored: &StoredNote, replica: &Replica) -> bool {
    let covers = replica.covers();
    let has = |(device, upto): (&String, &u64)| covers.get(device).is_some_and(|has| upto <= has);
    stored
        .snapshots
        .iter()
        .all(|item| item.coverage.iter().all(has))
}

/// The place of the first operation with which the note cannot be read; `None` when all of them are good.
fn first_bad(stored: &StoredNote) -> Option<usize> {
    let operations = good(stored);
    let fails = |count: usize| {
        let first = operations[..count].iter().map(copy);
        Replica::open(None, first).is_err_and(|error| !is_limit(&error))
    };
    if !fails(operations.len()) {
        return None;
    }
    let (mut readable, mut unreadable) = (0, operations.len());
    while readable + 1 < unreadable {
        let middle = usize::midpoint(readable, unreadable);
        *(if fails(middle) {
            &mut unreadable
        } else {
            &mut readable
        }) = middle;
    }
    let bad = operations.get(unreadable - 1)?;
    let mut all = stored.operations.iter();
    all.position(|op| op.device == bad.device && op.seq == bad.seq)
}

fn copy<'a>(op: &tabula_notes::Operation<'a>) -> tabula_notes::Operation<'a> {
    tabula_notes::Operation {
        device: op.device,
        seq: op.seq,
        seen: op.seen,
        bytes: op.bytes,
    }
}

fn whole(stored: &StoredNote, replica: Option<Replica>, device: &str) -> Reading {
    let has_snapshot = stored
        .snapshots
        .first()
        .filter(|item| !item.bytes.is_empty());
    let mut updates: Vec<Vec<u8>> = has_snapshot
        .map(|item| item.bytes.clone())
        .into_iter()
        .collect();
    // By arrival, which is an order in which they can be applied: one from outside is stored after what it needs, and the
    // editor holds back what comes too early.
    let operations = good(stored);
    let bytes: usize = operations.iter().map(|op| op.bytes.len()).sum();
    let is_long = operations.len() >= SNAPSHOT_OPERATIONS || bytes >= SNAPSHOT_BYTES;
    updates.extend(operations.iter().map(|op| op.bytes.to_vec()));
    let mut covers = has_snapshot
        .map(|item| item.coverage.clone())
        .unwrap_or_default();
    for op in &stored.operations {
        let highest = covers.entry(op.device.clone()).or_default();
        *highest = op.seq.max(*highest);
    }
    let mut news = news(device, &covers, stored.listed_by(device));
    news.retain(|portion| !portion.is_empty());
    Reading::Whole {
        updates,
        news,
        replica,
        is_long,
    }
}

impl AppState {
    pub(super) fn reader(&self) -> Result<(Reader, String), CommandError> {
        self.data()?;
        let store = self.store();
        let store = store.as_ref().ok_or(StoreError::Missing);
        let parts = store.and_then(|store| Ok((store.reader()?, store.device_id()?.to_string())));
        parts.map_err(store_error)
    }

    /// Opens a note for the editor, or to read when it must not be edited. What is found damaged is set aside, and its text
    /// offered back.
    pub fn open_note(&self, page: Uuid) -> Result<Opened, CommandError> {
        let data = self.data()?;
        let Some(record) = data.notebook().page(page) else {
            return Ok(Opened::Missing);
        };
        if !record.is_note() {
            return Ok(Opened::Closed);
        }
        let (reader, device) = self.reader()?;
        match read_note(&reader, page, &device).map_err(store_error)? {
            Reading::Foreign => Ok(Opened::Closed),
            Reading::Partly {
                why,
                note,
                bad,
                lost,
            } => {
                self.keep_lost(page, bad, lost);
                Ok(Opened::ReadOnly { why, note })
            }
            Reading::Whole {
                updates, replica, ..
            } if record.is_deleted => {
                let note = match replica {
                    Some(replica) => Some(replica.into_note()),
                    None => Note::load_to_read(updates.iter().map(Vec::as_slice)).ok(),
                };
                let why = ReadOnly::Deleted;
                Ok(Opened::ReadOnly { why, note })
            }
            Reading::Whole { updates, news, .. } => {
                let session = new_id()?;
                let mut open = lock(&self.editors.open);
                if open.len() >= MAX_EDITORS {
                    let quietest = open.iter().min_by_key(|(_, editor)| editor.written);
                    let quietest = quietest.map(|(session, _)| *session);
                    quietest.and_then(|session| open.remove(&session));
                }
                let editor = Editor {
                    page,
                    stored: 0,
                    news,
                    touched_at: None,
                    has_edits: false,
                    written: Instant::now(),
                };
                open.insert(session, editor);
                Ok(Opened::Editor { session, updates })
            }
        }
    }

    /// Best effort: a note is shown also when this cannot be written, and the next time finds the same.
    fn keep_lost(&self, page: Uuid, bad: Option<i64>, lost: Vec<String>) {
        // The store keeps equal pieces once. So one that was there already goes to the piece before it, on a line of its own.
        let mut pieces: Vec<String> = Vec::new();
        for mut piece in lost {
            while pieces.contains(&piece)
                && let Some(before) = pieces.pop()
            {
                piece = format!("{before}\n{piece}");
            }
            pieces.push(piece);
        }
        let lost: Vec<RecoveredText> = pieces
            .into_iter()
            .map(|text| RecoveredText {
                kind: "paragraph".to_owned(),
                context: text.clone(),
                text,
                attributes: "{}".to_owned(),
                is_incomplete: true,
            })
            .collect();
        let now = self.now();
        let kept = self.write_note(|store| {
            if let Some(arrival) = bad {
                store.quarantine_operation(arrival, UNREADABLE, now)?;
            }
            if lost.is_empty() {
                return Ok(());
            }
            store.offer_recovered(page, MAIN, &lost, now)
        });
        if let Err(Unwritten::Store(error)) = kept {
            log(&error);
        }
    }

    /// The only way to the functions of the store that write notes. Those that also change a record are steps of
    /// [`AppState::change`].
    pub(super) fn write_note<T>(
        &self,
        write: impl FnOnce(&mut Store) -> Result<T, StoreError>,
    ) -> Result<T, Unwritten> {
        let mut store = self.store();
        let store = self.writable(&mut store).map_err(Unwritten::Closed)?;
        write(store).map_err(Unwritten::Store)
    }

    /// Stores what the editor wrote. `first` counts the operations of this session before these, from 0.
    ///
    /// **After `Stored(n)` the first `n` operations are on the disk** and survive the end of the app at any moment. Without
    /// an answer the editor sends the same operations again, with the same IDs; each is stored once. Operations are taken in
    /// their order only, so one that was never stored cannot be missing under later ones.
    ///
    /// Without `is_edit` the page does not count as worked on (`lastEditedAt`). That is all it changes: the operations are
    /// stored, listed in the history and synced like any other, and nothing in the file tells them apart.
    pub fn append_note(
        &self,
        session: Uuid,
        first: u32,
        operations: Vec<(Uuid, Vec<u8>)>,
        is_edit: bool,
    ) -> Result<Written, CommandError> {
        if operations.len() > MAX_OPERATIONS {
            return Ok(Written::Refused(Refused::TooMany));
        }
        if !operations.iter().all(|(_, bytes)| is_update(bytes)) {
            return Ok(Written::Refused(Refused::Malformed));
        }
        let count = u32::try_from(operations.len()).unwrap_or(u32::MAX);
        let written = self.with_editor(
            session,
            first,
            (count, is_edit),
            |state, page, mut before| {
                before.extend(operations.into_iter().map(|(op_id, bytes)| NewOperation {
                    op_id,
                    seen: Seen::new(),
                    bytes,
                }));
                let now = state.now();
                let stored = state
                    .write_note(|store| store.append_note(page, MAIN, NOTE_ENGINE, &before, now));
                stored.map(|_| ())
            },
        );
        match written {
            Ok((stored, ())) => Ok(Written::Stored(stored)),
            Err(Stop::Refused(refused)) => Ok(Written::Refused(refused)),
            Err(Stop::Failed(Unwritten::Store(StoreError::Note(refusal)))) => {
                Ok(Written::Refused(Refused::Store(refusal)))
            }
            Err(Stop::Failed(error)) => Err(error.into()),
        }
    }

    /// Stores a new block with the task that it refers to: `change` creates the task, `operation` is what the editor made of
    /// the block. Both or neither. `named` is the page that the task will lead to: it has to be the one of the session.
    pub fn with_note_block<T, E>(
        &self,
        session: Uuid,
        first: u32,
        named: Uuid,
        (op_id, bytes): (Uuid, Vec<u8>),
        change: impl FnOnce(&NoteBlock) -> Result<T, E>,
    ) -> Result<Result<(u32, T), E>, BlockError> {
        if !is_update(&bytes) {
            return Err(BlockError::Refused(Refused::Malformed));
        }
        let written = self.with_editor(session, first, (1, true), |state, page, before| {
            if page != named {
                let message = "The block is in another page than the task says.";
                let error = CommandError::new(ErrorCode::InvalidArgument, message);
                return Err(Failure::Store(Unwritten::Closed(error)));
            }
            if !before.is_empty() {
                let now = state.now();
                state
                    .write_note(|store| store.append_note(page, MAIN, NOTE_ENGINE, &before, now))
                    .map_err(Failure::Store)?;
            }
            let operation = NewOperation {
                op_id,
                seen: Seen::new(),
                bytes,
            };
            change(&NoteBlock { page, operation }).map_err(Failure::Change)
        });
        match written {
            Ok(done) => Ok(Ok(done)),
            Err(Stop::Refused(refused)) => Err(BlockError::Refused(refused)),
            Err(Stop::Failed(Failure::Change(error))) => Ok(Err(error)),
            Err(Stop::Failed(Failure::Store(Unwritten::Store(StoreError::Note(refusal))))) => {
                Err(BlockError::Refused(Refused::Store(refusal)))
            }
            Err(Stop::Failed(Failure::Store(error))) => Err(BlockError::Failed(error.into())),
        }
    }

    /// Whether exactly this block is stored already.
    pub fn has_block(&self, block: &NoteBlock) -> Result<bool, CommandError> {
        let (reader, _) = self.reader()?;
        let has = reader.has_operation(block.page, &block.operation);
        has.map_err(store_error)
    }

    /// Checks the place of new operations of an editor, lets `write` store them behind what has to stand before them, and
    /// counts them.
    fn with_editor<T, E>(
        &self,
        session: Uuid,
        first: u32,
        (count, is_edit): (u32, bool),
        write: impl FnOnce(&Self, Uuid, Vec<NewOperation>) -> Result<T, E>,
    ) -> Result<(u32, T), Stop<E>> {
        let mut open = lock(&self.editors.open);
        let editor = open.get_mut(&session);
        let editor = editor.ok_or(Stop::Refused(Refused::SessionEnded))?;
        if first > editor.stored {
            return Err(Stop::Refused(Refused::Gap));
        }
        let mut before = Vec::new();
        for seen in &editor.news {
            before.push(NewOperation {
                op_id: new_id().map_err(|_| Stop::Refused(Refused::SessionEnded))?,
                seen: seen.clone(),
                // An empty update.
                bytes: vec![0, 0],
            });
        }
        // At most half of a batch. More than 2,000 devices take several calls.
        before.truncate(MAX_BATCH - MAX_OPERATIONS);
        let told = before.len();
        let done = write(self, editor.page, before).map_err(Stop::Failed)?;
        editor.news.drain(..told);
        editor.stored = editor.stored.max(first.saturating_add(count));
        editor.written = Instant::now();
        editor.has_edits |= is_edit;
        let now = self.now();
        let is_due = is_edit
            && editor
                .touched_at
                .is_none_or(|at| (now - at).abs() >= TOUCH_MS);
        let (stored, page) = (editor.stored, editor.page);
        if is_due {
            (editor.touched_at, editor.has_edits) = (Some(now), false);
        }
        drop(open);
        *lock(&self.editors.are_tended) = false;
        if is_due {
            self.touch(page);
        }
        Ok((stored, done))
    }

    /// The content is safe already, so a failure must not look like one of the edit.
    fn touch(&self, page: Uuid) {
        let _ = self.change(Step::Notebook(None, &|edit| edit.touch_page(page)));
    }

    pub fn close_note(&self, session: Uuid) {
        let editor = lock(&self.editors.open).remove(&session);
        if let Some(editor) = editor.filter(|editor| editor.has_edits) {
            self.touch(editor.page);
        }
    }

    pub fn has_open_notes(&self) -> bool {
        !lock(&self.editors.open).is_empty()
    }

    /// Runs beside [`AppState::maintain`]: makes texts and snapshots of notes that nobody is writing into.
    pub fn keep_notes(&self) {
        let mut is_left = false;
        loop {
            if self.store().is_none() && self.data().is_ok() {
                return; // closed
            }
            let is_new = !std::mem::replace(&mut *lock(&self.editors.are_tended), true);
            is_left = (is_new || is_left) && !self.tend_notes(QUIET);
            let are_tended = lock(&self.editors.are_tended);
            let wait =
                self.editors
                    .is_urgent
                    .wait_timeout_while(are_tended, TEND_EVERY, |are_tended| *are_tended);
            drop(wait.unwrap_or_else(PoisonError::into_inner));
        }
    }

    /// One round. False: something is left for the next one.
    pub fn tend_notes(&self, quiet: Duration) -> bool {
        let Ok((reader, device)) = self.reader() else {
            return false;
        };
        let Ok(waiting) = reader.stale_notes(TEND_PAGES) else {
            return false;
        };
        let mut is_done = waiting.len() < TEND_PAGES;
        for note in waiting {
            let is_busy = {
                let open = lock(&self.editors.open);
                let mut editors = open.values().filter(|editor| editor.page == note.page);
                editors.any(|editor| editor.has_edits_since(quiet))
            };
            if is_busy {
                is_done = false;
                continue;
            }
            let kept = read_note(&reader, note.page, &device).and_then(|reading| {
                let (text, links, snapshot) = text_and_snapshot(&reading);
                let now = self.now();
                let written = self.write_note(|store| {
                    if let Some(snapshot) = &snapshot {
                        store.put_note_snapshot(
                            note.page,
                            MAIN,
                            NOTE_ENGINE,
                            &snapshot.covers,
                            &snapshot.bytes,
                            now,
                        )?;
                    }
                    store.put_note_text(&note, &text, &links)
                });
                match written {
                    Err(Unwritten::Store(error)) => Err(error),
                    _ => Ok(()),
                }
            });
            if let Err(error) = kept {
                log(&error);
                is_done = false;
            }
        }
        is_done
    }

    /// The points of a note's history, the newest first. Edits with a pause of less than ten minutes are one.
    pub fn note_history(&self, page: Uuid) -> Result<Vec<Point>, CommandError> {
        let (reader, device) = self.reader()?;
        let stored = reader.note(page, MAIN, Bytes::None).map_err(store_error)?;
        let mut points: Vec<Point> = Vec::new();
        for op in &stored.operations {
            let is_this_device = op.device == device;
            match points.last_mut() {
                Some(last)
                    if last.is_this_device == is_this_device
                        && (op.stored_at_ms - last.until).abs() < PAUSE_MS =>
                {
                    (last.number, last.until) = (op.arrival, op.stored_at_ms);
                    last.edits += 1;
                }
                _ => points.push(Point {
                    number: op.arrival,
                    from: op.stored_at_ms,
                    until: op.stored_at_ms,
                    edits: 1,
                    is_this_device,
                }),
            }
        }
        points.reverse();
        points.truncate(MAX_POINTS);
        Ok(points)
    }

    /// The note as it was after this point, to read. To go back to it, the editor writes this content as a new edit.
    pub fn note_version(&self, page: Uuid, number: i64) -> Result<Option<Note>, CommandError> {
        let (reader, _) = self.reader()?;
        let mut stored = reader.note(page, MAIN, Bytes::All).map_err(store_error)?;
        if stored.gate(NOTE_ENGINE) == Gate::Foreign {
            return Ok(None);
        }
        stored.operations.retain(|op| op.arrival <= number);
        let operations = good(&stored);
        // Not an empty page for what is only not checked.
        let has_some = !operations.is_empty();
        let replica = Replica::open_to_read(None, operations);
        Ok(replica.ok().filter(|_| has_some).map(Replica::into_note))
    }

    pub fn recovered(&self, page: Uuid) -> Result<Vec<Recovered>, CommandError> {
        let (reader, _) = self.reader()?;
        reader.recovered(page).map_err(store_error)
    }

    /// The student took or dismissed a recovered text. False: it was not on offer.
    pub fn settle_recovered(
        &self,
        page: Uuid,
        number: i64,
        is_inserted: bool,
    ) -> Result<bool, CommandError> {
        let settled = self.write_note(|store| store.settle_recovered(page, number, is_inserted));
        Ok(settled?)
    }

    /// When the backups were taken, for "still in … backups".
    pub fn backup_times(&self) -> Vec<i64> {
        let found = backups(&self.folder).unwrap_or_default();
        found.iter().map(|backup| backup.created_at_ms).collect()
    }

    /// Deletes for good what has been in "Recently deleted" long enough, each page together with the subpages that were
    /// deleted with it or not at all. Gives the pages that were passed over because a file of them was changed in another
    /// program and not kept.
    pub(super) fn empty_trash(&self) -> Result<Vec<Uuid>, StoreError> {
        let has_some = |data: Records| data.notebook().deleted_pages().next().is_some();
        if !self.data().is_ok_and(has_some) {
            return Ok(Vec::new());
        }
        let now = self.now();
        let Some(backup) = newest_good_backup(&self.folder, now)? else {
            return Ok(Vec::new());
        };
        let expired = match self.write_note(|store| store.expired_pages(backup.created_at_ms, now))
        {
            Ok(expired) => expired,
            Err(Unwritten::Store(error)) => return Err(error),
            Err(Unwritten::Closed(_)) => return Ok(Vec::new()),
        };
        let Ok(data) = self.data() else {
            return Ok(Vec::new());
        };
        let notebook = data.notebook();
        let can_go = |page: &Uuid| {
            let family = notebook.deleted_family(*page);
            family.iter().all(|page| expired.contains(page))
        };
        let pages = notebook.deleted_pages().map(|page| page.id);
        let mut kept = Vec::new();
        for page in pages.filter(can_go) {
            if let Err(PurgeStop::Unconfirmed(_)) = self.purge(page, &[]) {
                kept.push(page);
            }
        }
        Ok(kept)
    }
}

/// What is made of a note in the background.
fn text_and_snapshot(reading: &Reading) -> (String, Links, Option<tabula_notes::Snapshot>) {
    let read = |note: &Note| {
        let text = note.plain_text().unwrap_or_default();
        (text, note.page_links().unwrap_or_default())
    };
    let (text, snapshot) = match reading {
        Reading::Foreign => Default::default(),
        Reading::Partly { note, .. } => (note.as_ref().map(read).unwrap_or_default(), None),
        Reading::Whole {
            replica: Some(replica),
            is_long,
            ..
        } => {
            let snapshot = is_long.then(|| replica.snapshot().ok()).flatten();
            // The store takes no larger one.
            let snapshot = snapshot.filter(|item| item.bytes.len() <= tabula_store::MAX_NOTE_BYTES);
            (read(replica.note()), snapshot)
        }
        Reading::Whole { updates, .. } => {
            let note = Note::load_to_read(updates.iter().map(Vec::as_slice));
            (note.as_ref().map(read).unwrap_or_default(), None)
        }
    };
    (text.0, text.1, snapshot)
}

/// [`Note::page_links`].
type Links = Vec<(String, u32, String)>;

impl Editor {
    fn has_edits_since(&self, quiet: Duration) -> bool {
        self.stored > 0 && self.written.elapsed() < quiet
    }
}

enum Stop<E> {
    Refused(Refused),
    Failed(E),
}

/// Why nothing was written.
pub(super) enum Unwritten {
    Store(StoreError),
    /// Nothing may be written now.
    Closed(CommandError),
}

impl From<Unwritten> for CommandError {
    fn from(error: Unwritten) -> Self {
        match error {
            Unwritten::Store(error) => save_error(error),
            Unwritten::Closed(error) => error,
        }
    }
}

enum Failure<E> {
    Store(Unwritten),
    Change(E),
}

pub enum BlockError {
    Refused(Refused),
    Failed(CommandError),
}
