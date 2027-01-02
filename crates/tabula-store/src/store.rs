// SPDX-License-Identifier: AGPL-3.0-only
//! Opening the database, and records in and out of it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior, params,
};
use sha2::{Digest, Sha256};
use tabula_core::calendar::Calendar;
use tabula_core::mutations::validation::Issue;
use tabula_core::mutations::{Applied, ChangedRecord, EditError, Editing, Skipped, undo};
use tabula_core::sync::{HybridLogicalClock, MergeError, merge_records};
use tabula_core::{
    AppSettings, Database, DecodeError, Entity, EntityMeta, EntityType, Hlc, Json, JsonCodec,
    Object, SourceNote, Uuid, Weekday,
};

use crate::attachments;
use crate::backup::{self, BackupFile, Reason, Retention};
use crate::error::{Result, StoreError};
use crate::files::{self, Lock, State};
use crate::journal::{self, Journaled, Overwritten};
use crate::notes::pages::{self, Notebook, NotebookEdit, PageError, RecordType, Step};
use crate::notes::{self, NoteBlock, NoteRefusal};
use crate::schema::{self, MIGRATIONS};
use crate::search::{self, SearchResults};

pub(crate) const FILE: &str = "tabula.db";
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(0);

/// Who writes: random numbers of the caller, used when the database is created or restored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Device {
    pub id: Uuid,
    pub hlc_node: u64,
}

/// One stamped record to store.
#[derive(Clone, Debug)]
pub struct Change {
    pub(crate) entity: RecordType,
    pub(crate) id: String,
    pub(crate) record: Json,
    is_deleted: bool,
}

impl Change {
    /// `record` comes from `stamp`, `delete`, `restore` or a merge of `tabula_core`.
    pub fn new<E: Entity>(record: &E) -> Self {
        Change {
            entity: RecordType::Planner(E::TYPE),
            id: record.id().to_string(),
            record: record.to_json(),
            is_deleted: record.is_deleted(),
        }
    }

    fn from_json(entity: RecordType, record: Json) -> Result<Self> {
        let id = record.get("id").and_then(Json::as_str).unwrap_or_default();
        let meta = meta(&record)?;
        Ok(Change {
            entity,
            id: id.to_owned(),
            is_deleted: meta.is_deleted,
            record,
        })
    }
}

impl From<&Step> for Change {
    fn from(step: &Step) -> Self {
        Change {
            entity: step.kind,
            id: step.id.to_string(),
            is_deleted: pages::is_deleted(&step.after),
            record: Json::Object(step.after.clone()),
        }
    }
}

impl From<&ChangedRecord> for Change {
    fn from(record: &ChangedRecord) -> Self {
        Change {
            entity: RecordType::Planner(record.entity_type()),
            id: record.id().to_string(),
            record: record.to_json(),
            is_deleted: record.is_deleted(),
        }
    }
}

/// The database at one moment, to be changed with [`Session::edit`] and [`Session::edit_notebook`]. It is good for one edit of the [`Store`] it came from:
/// saving gives the next session, and any other write of records makes it out of date. What is written into notes does not.
#[derive(Clone, Debug)]
pub struct Session {
    /// Without the pages and words, which are in `notebook`.
    database: Database,
    notebook: Notebook,
    clock: HybridLogicalClock,
    /// `Store::record_writes` when it was read.
    writes: u64,
    /// Which opened store it was read from.
    store: u64,
}

impl Session {
    pub fn database(&self) -> &Database {
        &self.database
    }

    /// Pages and dictionary words.
    pub fn notebook(&self) -> &Notebook {
        &self.notebook
    }

    pub fn clock(&self) -> &HybridLogicalClock {
        &self.clock
    }

    /// Changes pages or words, as [`Session::edit`] does the planner. Stored with [`Store::save_notebook`].
    pub fn edit_notebook(
        &self,
        now_ms: i64,
        change: impl FnOnce(&mut NotebookEdit) -> Result<(), PageError>,
    ) -> Result<EditedNotebook<'_>, PageError> {
        let mut edit = NotebookEdit::new(&self.notebook, &self.database, &self.clock, now_ms);
        change(&mut edit)?;
        let (notebook, clock, steps) = edit.finish();
        Ok(EditedNotebook {
            session: self,
            notebook,
            clock,
            steps,
        })
    }

    /// Runs functions of `tabula_core::mutations` as one edit and finishes it. Nothing is stored yet: that is
    /// [`Store::save_edit`].
    pub fn edit<E: From<EditError>>(
        &self,
        calendar: &Calendar,
        now_ms: i64,
        change: impl FnOnce(&mut Editing) -> Result<(), E>,
    ) -> Result<Edited<'_>, E> {
        let mut edit = Editing::new(&self.database, &self.clock, calendar, now_ms);
        change(&mut edit)?;
        Ok(Edited {
            session: self,
            applied: edit.finish()?,
        })
    }
}

/// A finished edit together with the session it was made in. Only [`Session::edit`] makes one, so the result of one store
/// cannot be saved as that of another. Everything of [`Applied`] can be read, for example `changes` and `warnings`.
#[derive(Clone, Debug)]
pub struct Edited<'a> {
    session: &'a Session,
    applied: Applied,
}

impl Edited<'_> {
    /// Type and ID of the records that differ from before.
    pub fn changed(&self) -> Vec<(RecordType, Uuid)> {
        let changes = self.applied.changes.iter();
        changes
            .map(|record| (RecordType::Planner(record.entity_type()), record.id()))
            .collect()
    }
}

/// A finished edit of pages or words, with its session as in [`Edited`].
#[derive(Clone, Debug)]
pub struct EditedNotebook<'a> {
    session: &'a Session,
    notebook: Notebook,
    clock: HybridLogicalClock,
    steps: Vec<Step>,
}

impl EditedNotebook<'_> {
    /// Type and ID of the records that differ from before.
    pub fn changed(&self) -> Vec<(RecordType, Uuid)> {
        self.steps.iter().map(|step| (step.kind, step.id)).collect()
    }
}

impl std::ops::Deref for Edited<'_> {
    type Target = Applied;
    fn deref(&self) -> &Applied {
        &self.applied
    }
}

/// An edit that was undone or repeated.
#[derive(Clone, Debug)]
pub struct Undone {
    pub session: Session,
    /// The label of the edit.
    pub label: String,
    pub outcome: Outcome,
    /// What was not taken back, and why. With `Done` the rest was: say that it is only a part.
    pub skipped: Vec<Skipped>,
    /// The same for pages and words: they have been deleted since, or are gone.
    pub skipped_pages: Vec<(RecordType, Uuid)>,
    /// Type and ID of the records that differ now.
    pub changed: Vec<(RecordType, Uuid)>,
    /// New problems of the result. An error among them came back with a restored record: show it.
    pub warnings: Vec<Issue>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Done,
    /// Everything the edit did has been changed again since. The edit is gone from the journal; the ones before it can
    /// still be undone.
    NothingLeft,
    /// The result would not be allowed, for example because a timetable was archived. Nothing has changed. The edit is
    /// gone from the journal, so that it does not block the ones before it.
    Refused(EditError),
}

/// Whether deleted text is gone from the database file and its WAL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Cleared {
    Gone,
    /// The entries are deleted, but a [`Reader`] in use keeps their text in `tabula.db-wal`. The store tries again after
    /// every write, in [`Store::expire_journals`] and at the next start.
    HeldByReader,
}

pub(crate) fn meta(record: &Json) -> Result<EntityMeta, DecodeError> {
    EntityMeta::from_json(record.get("meta").unwrap_or(&Json::Null))
}

/// The database of one profile, open for writing. Only one per directory can exist; wrap it in a mutex to share it.
/// Drop it before the process ends: otherwise the next start asks for a check of the whole file.
pub struct Store {
    pub(crate) conn: Connection,
    /// Can write only the search tables.
    pub(crate) index: Connection,
    pub(crate) dir: PathBuf,
    index_was_repaired: bool,
    check_is_due: bool,
    /// Tells the sessions of this store from those of others.
    token: u64,
    /// How often the records were written since the start: a session with another number is out of date. No other process
    /// can write, because of the lock.
    record_writes: u64,
    /// Deleted text may still be in the WAL.
    wal_has_old_text: bool,
    /// Last, so that the connections are closed before another store may start.
    pub(crate) lock: Lock,
}

impl Store {
    /// Opens or creates the database in `dir`: finishes an interrupted replacement, checks the tables that cannot be
    /// rebuilt, migrates after a backup, and repairs a damaged search index. It does not wait for the index to be
    /// complete: call [`Store::catch_up_search`] afterwards. `device` is used only for a new database.
    pub fn open(dir: &Path, device: Device, now_ms: i64) -> Result<Self> {
        Self::open_with(dir, device, now_ms, MIGRATIONS)
    }

    pub(crate) fn open_with(
        dir: &Path,
        device: Device,
        now_ms: i64,
        migrations: &[&str],
    ) -> Result<Self> {
        Self::open_locked(dir, Lock::take(dir)?, device, now_ms, migrations)
    }

    pub(crate) fn open_locked(
        dir: &Path,
        lock: Lock,
        device: Device,
        now_ms: i64,
        migrations: &[&str],
    ) -> Result<Self> {
        files::finish_replacement(dir, &lock, now_ms)?;
        files::recover_journal(dir, now_ms)?;
        let check_is_due = files::was_interrupted(dir);
        let index_failed = lock.state()?.check;
        let index_was_repaired = match examine(dir, &lock, migrations)? {
            Found::Sound => false,
            Found::Nothing => {
                files::replace(dir, &lock, now_ms, |path| create(path, device, migrations))?;
                false
            }
            Found::DamagedIndex => {
                files::replace(dir, &lock, now_ms, |path| {
                    let old = open_read_only(&dir.join(FILE))?;
                    let mut new = Connection::open(path)?;
                    configure(&new)?;
                    schema::copy_content(&old, &mut new, migrations)?;
                    files::close(new, path)
                })?;
                true
            }
        };

        let path = dir.join(FILE);
        let mut conn = Connection::open(&path)?;
        configure(&conn)?;
        // Deleted text is overwritten, not only released.
        conn.pragma_update(None, "secure_delete", true)?;
        schema::migrate(&mut conn, dir, migrations, now_ms)?;
        lock.set_state(State {
            writes: writes(&conn)?,
            check: false,
            ..lock.state()?
        })?;
        let age_ms = lock.advance_age(now_ms)?;
        journal::prune(&conn, age_ms)?;
        // Not worth failing a start: a program may hold one of the files.
        let _ = files::tidy_set_aside(dir, age_ms);
        let _ = attachments::clear_partial(dir);

        let mut index = Connection::open(&path)?;
        configure(&index)?;
        // A lost index commit also loses its `search_state`, so the next start notices.
        index.pragma_update(None, "synchronous", "NORMAL")?;
        index.pragma_update(None, "secure_delete", true)?;
        index.authorizer(Some(search_tables_only))?;
        let mut store = Store {
            conn,
            index,
            dir: dir.to_owned(),
            index_was_repaired,
            check_is_due,
            token: NEXT_TOKEN.fetch_add(1, Ordering::Relaxed),
            record_writes: 0,
            wal_has_old_text: true,
            lock,
        };
        let _ = store.empty_wal();
        if index_failed || !search::has_current_rules(&store.conn)? {
            // The records are fine without it; the caller sees `search_is_complete`.
            let _ = store.rebuild_search();
        }
        store.adopt_own_records()?;
        Ok(store)
    }

    /// An older version of the app did not know pages and words and kept them as unknown root values. There nothing can be
    /// written into them, and a purge would not remove them.
    fn adopt_own_records(&mut self) -> Result<()> {
        for kind in RecordType::OWN {
            let key = kind.root_key();
            let query = "SELECT value FROM root_values WHERE key = ?1";
            let value = self.conn.query_row(query, [key], |row| row.get(0));
            let Some(value) = value.optional()? else {
                continue;
            };
            let value: String = value;
            let (records, rest) = pages::own_records(kind, Some(Json::parse(value.as_bytes())?));
            if records.is_empty() {
                continue;
            }
            let known = "SELECT EXISTS (SELECT 1 FROM entities WHERE type = ?1 AND id = ?2)
                         OR EXISTS (SELECT 1 FROM purged_pages WHERE page_id = ?2)";
            let mut changes: Vec<Change> = Vec::new();
            for record in records {
                let change = Change::from_json(kind, record)?;
                let query = params![kind.as_str(), change.id];
                let is_known: bool = self.conn.query_row(known, query, |row| row.get(0))?;
                // `load` never showed a second one.
                if !is_known && changes.iter().all(|other| other.id != change.id) {
                    changes.push(change);
                }
            }
            let mut root = Object::new();
            if let Some(rest) = rest {
                root.insert(key.to_owned(), rest);
            }
            self.write(&changes, &root, Hlc::ZERO, |tx| {
                tx.execute("DELETE FROM root_values WHERE key = ?1", [key])?;
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Whether this start found the search index damaged and built the database again around the records, all of which
    /// were sound. The damaged file is in `set-aside`.
    pub fn index_was_repaired(&self) -> bool {
        self.index_was_repaired
    }

    /// Whether the last process ended without closing the store. Then run [`Reader::check`] when the app is idle.
    pub fn check_is_due(&self) -> bool {
        self.check_is_due
    }

    /// Lets the next start check the whole file and repair the search index. For a `SearchIndex` answer of
    /// [`Reader::check`].
    pub fn repair_at_next_start(&self) -> Result<()> {
        self.lock.request_check()
    }

    /// The whole document: the planner, and pages and words among its other root keys, where a merge and an export find
    /// them. An empty store gives untouched settings and no records.
    pub fn load(&self) -> Result<Database> {
        load(&self.conn, false)
    }

    /// Stores all changes and the state of `clock`, or nothing. When this returns `Ok`, they survive a crash.
    pub fn apply(&mut self, changes: &[Change], clock: &HybridLogicalClock) -> Result<()> {
        self.write(changes, &Object::new(), clock.last(), |_| Ok(()))?;
        Ok(())
    }

    /// The database as it is now, to edit it.
    pub fn session(&self) -> Result<Session> {
        let mut database = self.load()?;
        let clock = self.clock(&database)?;
        let notebook = Notebook::take_from(&mut database);
        Ok(Session {
            clock,
            database,
            notebook,
            writes: self.record_writes,
            store: self.token,
        })
    }

    /// Stores a finished edit in one transaction: the records, the clock and the way back. An edit that changed nothing is
    /// not stored. `label` names the edit for "Undo …"; it is a code like `task.save`, never text of the user. Without one
    /// the edit cannot be undone and leaves the journal as it is: for what the student did not do, such as a refresh from
    /// the school. If anything was written since its session was read, or if that comes from another store, the answer is
    /// `Changed` and nothing is stored.
    pub fn save_edit<'l>(
        &mut self,
        edit: Edited,
        label: impl Into<Option<&'l str>>,
        now_ms: i64,
    ) -> Result<Session> {
        let (label, age_ms) = (label.into(), self.lock.advance_age(now_ms)?);
        self.finish_edit(edit, |tx, undo| match label {
            Some(label) => journal::add_edit(tx, label, undo, now_ms, age_ms),
            None => Ok(()),
        })
    }

    /// The same for an edit of pages or words. Without a label: what the student does not see as a change, such as
    /// `lastEditedAt`.
    pub fn save_notebook(
        &mut self,
        edit: EditedNotebook,
        label: Option<&str>,
        now_ms: i64,
    ) -> Result<Session> {
        let age_ms = self.lock.advance_age(now_ms)?;
        self.finish_notebook(edit, |tx, undo| match label {
            Some(label) => journal::add_edit(tx, label, undo, now_ms, age_ms),
            None => Ok(()),
        })
    }

    /// Creates a task that was written in a note: the task row, which names the note and the block, and the block,
    /// which names the task, in one transaction. `edit` is one with `save_task` whose form has a `source_note`; that has to
    /// name the page of the block.
    pub fn create_linked_task(
        &mut self,
        edit: Edited,
        block: Option<NoteBlock>,
        label: &str,
        now_ms: i64,
    ) -> Result<Session> {
        let before = &edit.session.database.tasks;
        let created: Vec<_> = edit
            .changes
            .iter()
            .filter_map(|change| match change {
                ChangedRecord::TaskItem(task) => Some(task),
                _ => None,
            })
            .filter(|task| before.iter().all(|old| old.id != task.id))
            .collect();
        let source = match created[..] {
            [task] => task.source_note.as_ref(),
            _ => None,
        };
        let is_there = |source: &SourceNote| {
            let mut pages = block.iter().map(|block| block.page);
            pages.all(|page| page == source.page_id.uuid())
        };
        if !source.is_some_and(is_there) {
            return Err(StoreError::NotALinkedTask);
        }
        let Some(block) = block else {
            return self.save_edit(edit, label, now_ms);
        };
        let age_ms = self.lock.advance_age(now_ms)?;
        self.finish_edit(edit, |tx, undo| {
            notes::append_block(tx, &block, now_ms)?;
            journal::add_edit(tx, label, undo, now_ms, age_ms)
        })
    }

    /// The labels of the edits that [`Store::undo`] and [`Store::redo`] would take next.
    pub fn undo_labels(&self) -> Result<(Option<String>, Option<String>)> {
        let label = |is_undone| -> Result<_> { journal::next_label(&self.conn, is_undone) };
        Ok((label(false)?, label(true)?))
    }

    /// Takes the last edit back, also one from before a restart; `None` when there is none. It is a new edit with a new
    /// clock, so other devices follow it, and values changed since stay.
    pub fn undo(&mut self, session: &Session, now_ms: i64) -> Result<Option<Undone>> {
        self.take_back(session, false, now_ms)
    }

    /// Repeats the edit that was undone last. A new edit ends this possibility.
    pub fn redo(&mut self, session: &Session, now_ms: i64) -> Result<Option<Undone>> {
        self.take_back(session, true, now_ms)
    }

    fn take_back(
        &mut self,
        session: &Session,
        is_undone: bool,
        now_ms: i64,
    ) -> Result<Option<Undone>> {
        self.require_current(session)?;
        let age_ms = self.lock.advance_age(now_ms)?;
        journal::prune(&self.conn, age_ms)?;
        let Some(label) = journal::next_label(&self.conn, is_undone)? else {
            return Ok(None);
        };
        let Some(entry) = journal::next(&self.conn, is_undone)? else {
            return Ok(None);
        };
        let steps = match entry.edit {
            Journaled::Planner(steps) => steps,
            Journaled::Notebook(steps) => {
                let turn =
                    |tx: &Transaction<'_>, undo| journal::turn(tx, entry.number, !is_undone, undo);
                return self.take_back_pages(session, &steps, label, turn, now_ms);
            }
        };
        let mut skipped = Vec::new();
        let edit = session.edit(&no_calendar(), now_ms, |edit| -> Result<(), EditError> {
            skipped = undo(edit, &steps)?;
            Ok(())
        });
        let (outcome, warnings) = match edit {
            Ok(edit) if !edit.changes.is_empty() => {
                let (warnings, changed) = (edit.warnings.clone(), edit.changed());
                let session = self.finish_edit(edit, |tx, undo| {
                    journal::turn(tx, entry.number, !is_undone, undo)
                })?;
                return Ok(Some(Undone {
                    session,
                    label,
                    outcome: Outcome::Done,
                    skipped,
                    skipped_pages: Vec::new(),
                    changed,
                    warnings,
                }));
            }
            Ok(_) => (Outcome::NothingLeft, Vec::new()),
            Err(error) => (Outcome::Refused(error), Vec::new()),
        };
        journal::turn(&self.conn, entry.number, !is_undone, None)?;
        Ok(Some(Undone {
            session: session.clone(),
            label,
            outcome,
            skipped,
            skipped_pages: Vec::new(),
            changed: Vec::new(),
            warnings,
        }))
    }

    /// Unlike the planner's, this can refuse nothing: a page may have a parent or a subject that is deleted.
    fn take_back_pages(
        &mut self,
        session: &Session,
        steps: &[Step],
        label: String,
        turn: impl FnOnce(&Transaction<'_>, Option<String>) -> Result<()>,
        now_ms: i64,
    ) -> Result<Option<Undone>> {
        let mut skipped_pages = Vec::new();
        let edit = session.edit_notebook(now_ms, |edit| {
            skipped_pages = edit.take_back(steps)?;
            Ok(())
        })?;
        let changed = edit.changed();
        let session = if changed.is_empty() {
            let tx = self.conn.transaction()?;
            turn(&tx, None)?;
            tx.commit()?;
            session.clone()
        } else {
            self.finish_notebook(edit, turn)?
        };
        let is_done = !changed.is_empty();
        Ok(Some(Undone {
            session,
            label,
            outcome: if is_done {
                Outcome::Done
            } else {
                Outcome::NothingLeft
            },
            skipped: Vec::new(),
            skipped_pages,
            changed,
            warnings: Vec::new(),
        }))
    }

    /// Deletes a page in "Recently deleted" for good, with the subpages that were deleted with it: records, content of all
    /// parts, history, and every other place of the database that has their text. **This cannot be undone.** Older backups
    /// still have them. Their attachments are released. Gives everything that is gone.
    pub fn purge_page(
        &mut self,
        session: &Session,
        page: Uuid,
        now_ms: i64,
    ) -> Result<(Session, Vec<(RecordType, Uuid)>)> {
        self.require_current(session)?;
        match session.notebook.page(page) {
            None => return Err(PageError::NotFound.into()),
            Some(page) if !page.is_deleted => return Err(PageError::NotDeleted.into()),
            Some(_) => {}
        }
        let family = session.notebook.deleted_family(page);
        self.wal_has_old_text = true;
        let mut files = Vec::new();
        self.write(&[], &Object::new(), Hlc::ZERO, |tx| {
            for page in &family {
                files.extend(notes::purge(tx, *page, now_ms)?);
            }
            Ok(())
        })?;
        let ids: Vec<String> = family.iter().map(Uuid::to_string).collect();
        let gone = ids.iter().map(|id| (RecordType::Page.as_str(), &**id));
        let indexed = search::index(&mut self.index, gone);
        let _ = self.note_index_failure(indexed);
        let _ = self.empty_wal();
        let mut session = self.renewed(session);
        family
            .iter()
            .for_each(|page| session.notebook.remove_page(*page));
        let pages = family.into_iter().map(|id| (RecordType::Page, id));
        let files = files.into_iter().map(|id| (RecordType::Attachment, id));
        Ok((session, pages.chain(files).collect()))
    }

    /// The same records after a write that changed none of those in a session.
    pub(crate) fn renewed(&self, session: &Session) -> Session {
        Session {
            writes: self.record_writes,
            ..session.clone()
        }
    }

    /// Deletes the undo journal and its text from the file. Older backups, freed pages of the search index and the
    /// tombstones of deleted records can still hold the same text.
    pub fn clear_undo(&mut self) -> Result<Cleared> {
        self.clear("DELETE FROM edit_journal")
    }

    /// The values that imports replaced, the newest first. They are kept for 90 days, or until newer
    /// imports need the room (16 MB together).
    pub fn overwritten_values(&self) -> Result<Vec<Overwritten>> {
        journal::overwritten(&self.conn, None)
    }

    /// Gives a field the value back that an import replaced. This is an edit like any other and can be undone. The
    /// entry leaves the journal.
    pub fn restore_overwritten(
        &mut self,
        session: &Session,
        number: i64,
        label: &str,
        now_ms: i64,
    ) -> Result<Session> {
        self.require_current(session)?;
        let value = journal::overwritten(&self.conn, Some(number))?
            .pop()
            .ok_or(StoreError::NoSuchEntry(number))?;
        let journal = |tx: &Transaction<'_>, undo, age_ms| {
            tx.execute("DELETE FROM overwritten_values WHERE number = ?1", [number])?;
            journal::add_edit(tx, label, undo, now_ms, age_ms)
        };
        let RecordType::Planner(entity) = value.entity else {
            let id = value.id.parse()?;
            let field = Some(&*value.field).filter(|field| *field != journal::IS_DELETED);
            let edit = session.edit_notebook(now_ms, |edit| {
                edit.put_back(value.entity, id, field, value.lost.as_ref())
            })?;
            let age_ms = self.lock.advance_age(now_ms)?;
            return self.finish_notebook(edit, |tx, undo| journal(tx, undo, age_ms));
        };
        let edit = session.edit(&no_calendar(), now_ms, |edit| {
            journal::put_back(edit, entity, &value)
        })?;
        let age_ms = self.lock.advance_age(now_ms)?;
        self.finish_edit(edit, |tx, undo| journal(tx, undo, age_ms))
    }

    /// Deletes the journal of imports with all replaced values and their text from the file. Older backups keep theirs.
    pub fn clear_overwritten_values(&mut self) -> Result<Cleared> {
        self.clear("DELETE FROM import_batches")
    }

    /// Deletes what is too old in the journals and in `set-aside`. Call it once a day while the app stays open; a start
    /// does the same.
    pub fn expire_journals(&mut self, now_ms: i64) -> Result<Cleared> {
        let age_ms = self.lock.advance_age(now_ms)?;
        journal::prune(&self.conn, age_ms)?;
        files::tidy_set_aside(&self.dir, age_ms)?;
        self.wal_has_old_text = true;
        self.empty_wal()
    }

    /// Moves the WAL into the database and cuts it to nothing, if no reader is in the way. Does not wait for one.
    fn empty_wal(&mut self) -> Result<Cleared> {
        self.conn.busy_timeout(Duration::ZERO)?;
        let is_busy = self
            .conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0));
        self.conn.busy_timeout(BUSY_TIMEOUT)?;
        self.wal_has_old_text = is_busy?;
        Ok(if self.wal_has_old_text {
            Cleared::HeldByReader
        } else {
            Cleared::Gone
        })
    }

    fn clear(&mut self, delete: &str) -> Result<Cleared> {
        self.conn.execute(delete, [])?;
        self.wal_has_old_text = true;
        self.empty_wal()
    }

    pub(crate) fn require_current(&self, session: &Session) -> Result<()> {
        if session.store == self.token && session.writes == self.record_writes {
            Ok(())
        } else {
            Err(StoreError::Changed)
        }
    }

    fn finish_edit(
        &mut self,
        edit: Edited,
        journal: impl FnOnce(&Transaction<'_>, Option<String>) -> Result<()>,
    ) -> Result<Session> {
        let Edited { session, applied } = edit;
        self.require_current(session)?;
        if !applied.changes.is_empty() {
            let changes: Vec<Change> = applied.changes.iter().map(Change::from).collect();
            self.write(&changes, &Object::new(), applied.clock.last(), |tx| {
                journal(tx, journal::undo_text(&applied.undo))
            })?;
        }
        Ok(Session {
            database: applied.database,
            notebook: session.notebook.clone(),
            clock: applied.clock,
            writes: self.record_writes,
            store: self.token,
        })
    }

    fn finish_notebook(
        &mut self,
        edit: EditedNotebook,
        journal: impl FnOnce(&Transaction<'_>, Option<String>) -> Result<()>,
    ) -> Result<Session> {
        self.require_current(edit.session)?;
        if !edit.steps.is_empty() {
            let changes: Vec<Change> = edit.steps.iter().map(Change::from).collect();
            self.write(&changes, &Object::new(), edit.clock.last(), |tx| {
                journal(tx, journal::steps_text(&edit.steps))
            })?;
        }
        Ok(Session {
            database: edit.session.database.clone(),
            notebook: edit.notebook,
            clock: edit.clock,
            writes: self.record_writes,
            store: self.token,
        })
    }

    /// Stores every record and unknown root key of `database`, or nothing. Records that are only in the store stay.
    /// To import into a store with data, merge first: `merge_databases(&store.load()?, &file)`. A backup is taken
    /// before anything is replaced, replaced values go to [`Store::overwritten_values`], and the undo journal is emptied.
    /// Pages that were deleted for good stay away.
    pub fn import(&mut self, database: &Database, now_ms: i64) -> Result<()> {
        if database.schema_version != Database::SCHEMA_VERSION {
            return Err(StoreError::UnsupportedDocument(database.schema_version));
        }
        let Json::Object(mut root) = database.to_json() else {
            unreachable!("a database is a JSON object");
        };
        root.remove("schemaVersion");
        let mut changes = Vec::new();
        for &entity in EntityType::ALL {
            let kind = RecordType::Planner(entity);
            match root.remove(entity.root_key()) {
                Some(Json::Array(records)) => {
                    for record in records {
                        changes.push(Change::from_json(kind, record)?);
                    }
                }
                Some(record) => changes.push(Change::from_json(kind, record)?),
                None => {}
            }
        }
        for kind in RecordType::OWN {
            let (records, rest) = pages::own_records(kind, root.remove(kind.root_key()));
            for record in records {
                let change = Change::from_json(kind, record)?;
                if kind != RecordType::Page || !notes::is_purged(&self.conn, &change.id)? {
                    changes.push(change);
                }
            }
            if let Some(rest) = rest {
                root.insert(kind.root_key().to_owned(), rest);
            }
        }
        let mut seen = BTreeSet::new();
        for change in &changes {
            if !seen.insert((change.entity.as_str(), &change.id)) {
                return Err(StoreError::Duplicate {
                    entity: change.entity,
                    id: change.id.clone(),
                });
            }
        }
        let has_data =
            "SELECT EXISTS (SELECT 1 FROM entities) OR EXISTS (SELECT 1 FROM root_values)";
        if self.conn.query_row(has_data, [], |row| row.get(0))? {
            self.backup(Reason::Import, now_ms)?;
        }
        let age_ms = self.lock.advance_age(now_ms)?;
        self.write(&changes, &root, Hlc::ZERO, |tx| {
            journal::add_import(tx, &changes, now_ms, age_ms)?;
            // "Undo" after an import must not take back something from before it.
            tx.execute("DELETE FROM edit_journal", [])?;
            Ok(())
        })?;
        Ok(())
    }

    /// The only way to change the records. `journal` runs in the same transaction, before they change.
    pub(crate) fn write(
        &mut self,
        changes: &[Change],
        root_values: &Object,
        clock: Hlc,
        journal: impl FnOnce(&Transaction<'_>) -> Result<()>,
    ) -> Result<()> {
        self.lock.require_in_place(&self.dir)?;
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        journal(&tx)?;
        for change in changes {
            put(&tx, change)?;
            search::mark(&tx, change.entity.as_str(), &change.id)?;
        }
        for (key, value) in root_values.iter() {
            tx.execute(
                "INSERT OR REPLACE INTO root_values VALUES (?1, ?2)",
                [key, &value.to_canonical()],
            )?;
        }
        // The text form of a timestamp sorts like the timestamp.
        tx.execute(
            "UPDATE sync_state SET hlc_last = max(hlc_last, ?1)",
            [clock.to_string()],
        )?;
        let writes = tx.query_row(
            "UPDATE sync_state SET writes = writes + 1 RETURNING writes",
            [],
            |row| row.get(0),
        )?;
        tx.commit()?;
        self.record_writes += 1;
        // Not worth failing a finished save: without it an old copy of the file may go unnoticed.
        let _ = self
            .lock
            .state()
            .and_then(|state| self.lock.set_state(State { writes, ..state }));

        // The records are safe from here on, so a failure below must not look like a failed save.
        // `search_is_complete` reports it. Of a large batch, only the first portion is indexed here.
        let records = changes
            .iter()
            .map(|change| (change.entity.as_str(), &*change.id));
        let indexed = search::index(&mut self.index, records);
        let _ = self.note_index_failure(indexed);
        if self.wal_has_old_text {
            let _ = self.empty_wal();
        }
        Ok(())
    }

    /// The clock to stamp with. `database` is what [`Store::load`] returned.
    pub fn clock(&self, database: &Database) -> Result<HybridLogicalClock> {
        let (node, last): (String, String) =
            self.conn
                .query_row("SELECT hlc_node, hlc_last FROM sync_state", [], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })?;
        let node = u64::from_str_radix(&node, 16)
            .map_err(|_| StoreError::Damaged(vec!["sync_state.hlc_node".to_owned()]))?;
        let last = last.parse::<Hlc>()?.max(database.latest_timestamp());
        Ok(HybridLogicalClock::new(node, last))
    }

    pub fn device_id(&self) -> Result<Uuid> {
        let id: String = self
            .conn
            .query_row("SELECT device_id FROM sync_state", [], |row| row.get(0))?;
        Ok(id.parse()?)
    }

    /// Type and ID of the records whose payload is not the one the server last acknowledged.
    pub fn unsent(&self) -> Result<Vec<(String, String)>> {
        let mut statement = self
            .conn
            .prepare("SELECT type, id, payload, acked_sha256 FROM entities ORDER BY type, id")?;
        let mut rows = statement.query([])?;
        let mut unsent = Vec::new();
        while let Some(row) = rows.next()? {
            let hash = Sha256::digest(row.get_ref(2)?.as_bytes().map_err(rusqlite::Error::from)?);
            let acked: Option<Vec<u8>> = row.get(3)?;
            if acked.as_deref() != Some(&hash[..]) {
                unsent.push((row.get(0)?, row.get(1)?));
            }
        }
        Ok(unsent)
    }

    /// See [`Reader::search`].
    pub fn search(&self, query: &str, limit: usize) -> Result<SearchResults> {
        self.note_index_failure(search::search(&self.conn, query, limit))
    }

    /// An index that fails may be damaged, so the next start looks at the whole file.
    pub(crate) fn note_index_failure<T>(&self, result: Result<T>) -> Result<T> {
        result.map_err(|error| {
            let _ = self.lock.request_check();
            search::index_error(error)
        })
    }

    /// The beginning of each page's text, for the lists. It follows the index, so it can be a moment old.
    pub fn page_texts(&self) -> Result<Vec<(String, String)>> {
        self.note_index_failure(search::page_texts(&self.conn))
    }

    /// The pages that link to `page`, as far as the index has their notes: ID, how often, and the text around the
    /// first link.
    pub fn links_to(&self, page: Uuid) -> Result<Vec<(String, u32, String)>> {
        self.note_index_failure(search::links_to(&self.conn, &page.to_string()))
    }

    /// Whether the search index holds the newest state of every record.
    pub fn search_is_complete(&self) -> Result<bool> {
        search::is_complete(&self.conn)
    }

    /// Indexes one portion of the records that wait for it, in a transaction of its own; true when none is left. The
    /// content of notes is not among them: see [`Reader::stale_notes`]. Call
    /// it until then after every start and import, and release the store in between so that saves get their turn. It
    /// goes on where it stopped, also after a crash.
    pub fn catch_up_search(&mut self) -> Result<bool> {
        let result = search::catch_up(&mut self.index);
        self.note_index_failure(result)
    }

    /// Empties the search index. [`Store::catch_up_search`] fills it again.
    pub fn rebuild_search(&mut self) -> Result<()> {
        let result = search::reset(&mut self.index);
        self.note_index_failure(result)
    }

    /// A second connection that reads while this store writes.
    pub fn reader(&self) -> Result<Reader> {
        Reader::open(&self.dir)
    }

    /// Takes a verified backup now. This is also the full check of the database: `Damaged` means that the live file
    /// is damaged. Damage to the search index alone does not stop the backup; the next start repairs it.
    pub fn backup(&self, reason: Reason, now_ms: i64) -> Result<BackupFile> {
        let (backup, index_is_damaged) =
            backup::create(&self.conn, &self.dir, reason, now_ms, MIGRATIONS)?;
        if index_is_damaged {
            self.lock.request_check()?;
        }
        Ok(backup)
    }

    /// The backup of the day: does nothing if there is one, else takes it and deletes what `retention` does not keep.
    pub fn daily_backup(&self, retention: &Retention, now_ms: i64) -> Result<Option<BackupFile>> {
        let created = backup::daily(&self.conn, &self.dir, retention, now_ms)?;
        if let Some((_, true)) = created {
            self.lock.request_check()?;
        }
        Ok(created.map(|(backup, _)| backup))
    }
}

/// A read-only connection. It also opens a database of a newer version, as far as that still has the known tables.
pub struct Reader {
    pub(crate) conn: Connection,
    pub(crate) dir: PathBuf,
}

impl Reader {
    pub fn open(dir: &Path) -> Result<Self> {
        Ok(Reader {
            conn: open_read_only(&dir.join(FILE))?,
            dir: dir.to_owned(),
        })
    }

    /// Of this file; higher than [`crate::SCHEMA_VERSION`] when a newer version of the app has written it.
    pub fn schema_version(&self) -> Result<u32> {
        Ok(u32::try_from(schema::version(&self.conn)?).unwrap_or(u32::MAX))
    }

    /// The whole planner in one consistent state, without records of types this version does not know.
    pub fn load(&self) -> Result<Database> {
        load(&self.conn, true)
    }

    /// [`Store::daily_backup`] without holding up the writer. The second value: the search index is damaged, so call
    /// [`Store::repair_at_next_start`].
    pub fn daily_backup(
        &self,
        retention: &Retention,
        now_ms: i64,
    ) -> Result<Option<(BackupFile, bool)>> {
        backup::daily(&self.conn, &self.dir, retention, now_ms)
    }

    /// Checks the whole file, which can take a second or more, without holding up the writer. `Damaged`: offer a
    /// restore. `SearchIndex`: only the index or unused pages are damaged; see [`Store::repair_at_next_start`].
    pub fn check(&self) -> Result<()> {
        let version = schema::version(&self.conn)?.min(MIGRATIONS.len());
        let problems = schema::content_problems(&self.conn, version, "integrity_check")?;
        if !problems.is_empty() {
            return Err(StoreError::Damaged(problems));
        }
        match schema::problems(&self.conn)? {
            problems if problems.is_empty() => Ok(()),
            problems => Err(StoreError::SearchIndex(problems.join("; "))),
        }
    }

    /// The record types that [`Reader::load`] leaves out, with the number of records, so that an export can say what it
    /// lacks. They stay in the file.
    pub fn unknown_types(&self) -> Result<Vec<(String, i64)>> {
        let mut statement = self
            .conn
            .prepare("SELECT type, count(*) FROM entities GROUP BY type ORDER BY type")?;
        let types = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<Vec<(String, i64)>>>()?;
        Ok(types
            .into_iter()
            .filter(|(name, _)| RecordType::from_name(name).is_none())
            .collect())
    }

    /// The best `limit` records that contain every word of `query`, as whole words or as beginnings of words of at
    /// least two letters. Accents and case do not matter. Any input is allowed; one without words finds nothing.
    pub fn search(&self, query: &str, limit: usize) -> Result<SearchResults> {
        search::search(&self.conn, query, limit)
    }
}

enum Found {
    /// No file, or one without tables, and no sign that there was more.
    Nothing,
    Sound,
    /// All records are sound; pages of the search index, or unused ones, are not.
    DamagedIndex,
}

/// Looks at the database read-only: a damaged, newer or older file must not be written to.
fn examine(dir: &Path, lock: &Lock, migrations: &[&str]) -> Result<Found> {
    let path = dir.join(FILE);
    let State {
        writes: last,
        check: mut check_all,
        ..
    } = lock.state()?;
    let mut version = 0;
    if path.try_exists()? {
        let conn = open_read_only(&path)?;
        version = schema::version(&conn)?;
        if version > migrations.len() {
            return Err(StoreError::NewerSchema {
                found: version,
                supported: migrations.len(),
            });
        }
        if version > 0 {
            check_all |= version < migrations.len();
            // After a crash the records are checked in full at once, the rest later: see `check_is_due`.
            let check = if check_all || files::was_interrupted(dir) {
                "integrity_check"
            } else {
                "quick_check"
            };
            let problems = schema::content_problems(&conn, version, check)?;
            if !problems.is_empty() {
                return Err(StoreError::Damaged(problems));
            }
            let found = writes(&conn)?;
            if found < last {
                return Err(StoreError::OlderFile { found, last });
            }
            if check_all && !schema::problems(&conn)?.is_empty() {
                return Ok(Found::DamagedIndex);
            }
        }
    }
    match version {
        0 if files::had_data(dir, lock)? => Err(StoreError::Missing),
        0 => Ok(Found::Nothing),
        _ => Ok(Found::Sound),
    }
}

/// Writes a new, empty database.
fn create(path: &Path, device: Device, migrations: &[&str]) -> Result<()> {
    let mut conn = Connection::open(path)?;
    configure(&conn)?;
    schema::migrate(&mut conn, path, migrations, 0)?;
    conn.execute(
        "INSERT INTO sync_state (one, device_id, hlc_node, hlc_last) VALUES (1, ?1, ?2, ?3)",
        params![
            device.id.to_string(),
            node_text(device),
            Hlc::ZERO.to_string()
        ],
    )?;
    search::reset(&mut conn)?;
    files::close(conn, path)
}

fn writes(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("SELECT writes FROM sync_state", [], |row| row.get(0))?)
}

/// Whether `new` has every change that is in `stored`: then merging the two gives `new`.
fn contains(new: &Json, mut stored: Json, entity: RecordType) -> Result<bool> {
    let (Json::Object(new), Json::Object(stored)) = (new, &mut stored) else {
        return Ok(false);
    };
    // Settings made before the fixed ID existed.
    if let (RecordType::Planner(EntityType::Settings), Some(id)) = (entity, new.get("id")) {
        stored.insert("id".to_owned(), id.clone());
    }
    let merge = |other: &Object| merge_records(other, new, entity.child_collections());
    // Merged with itself as well, because a merge also tidies clocks.
    let same = || -> Result<bool, MergeError> { Ok(merge(stored)? == merge(new)?) };
    same().map_err(|error| match error {
        MergeError::Malformed(error) => StoreError::Decode(error),
        other => StoreError::Damaged(vec![other.to_string()]),
    })
}

/// For edits that ask for no date.
fn no_calendar() -> Calendar {
    Calendar::new(|_| 0, Weekday::Monday)
}

pub(crate) fn node_text(device: Device) -> String {
    format!("{:016x}", device.hlc_node)
}

pub(crate) fn open_read_only(path: &Path) -> Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(BUSY_TIMEOUT)?;
    Ok(conn)
}

pub(crate) fn configure(conn: &Connection) -> Result<()> {
    conn.busy_timeout(BUSY_TIMEOUT)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "FULL")?;
    conn.pragma_update(None, "foreign_keys", true)?;
    // Only macOS acts on these: a plain fsync there may stop at the cache of the drive.
    conn.pragma_update(None, "fullfsync", true)?;
    conn.pragma_update(None, "checkpoint_fullfsync", true)?;
    Ok(())
}

fn search_tables_only(context: AuthContext<'_>) -> Authorization {
    match context.action {
        AuthAction::Insert { table_name }
        | AuthAction::Delete { table_name }
        | AuthAction::DropTable { table_name }
        | AuthAction::Update { table_name, .. }
        | AuthAction::AlterTable { table_name, .. }
            if !table_name.starts_with("search_") && !table_name.starts_with("sqlite_") =>
        {
            Authorization::Deny
        }
        _ => Authorization::Allow,
    }
}

fn put(conn: &Connection, change: &Change) -> Result<()> {
    let kind = change.entity.as_str();
    // There is one settings record, whatever its ID.
    let stored: Option<(String, String)> = conn
        .prepare_cached(
            "SELECT id, payload FROM entities WHERE type = ?1 AND (id = ?2 OR type = 'settings')",
        )?
        .query_row([kind, &change.id], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    if let Some((id, payload)) = stored {
        let stored = Json::parse(payload.as_bytes())?;
        if stored == change.record {
            return Ok(());
        }
        if !contains(&change.record, stored, change.entity)? {
            return Err(StoreError::Stale {
                entity: change.entity,
                id: change.id.clone(),
            });
        }
        if id != change.id {
            conn.execute(
                "DELETE FROM entities WHERE type = ?1 AND id = ?2",
                [kind, &id],
            )?;
        }
    } else if change.entity == RecordType::Page && notes::is_purged(conn, &change.id)? {
        return Err(StoreError::Note(NoteRefusal::PageMissing));
    }
    // The sync columns stay: the new hash against the old `acked_sha256` is what makes the record unsent.
    conn.prepare_cached(
        "INSERT INTO entities (type, id, payload, is_deleted) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT DO UPDATE SET payload = excluded.payload, is_deleted = excluded.is_deleted",
    )?
    .execute(params![
        kind,
        change.id,
        change.record.to_canonical(),
        change.is_deleted
    ])?;
    if change.entity == RecordType::Page {
        // Its thirty days begin again: brought back, or deleted anew since the last look at the trash.
        conn.prepare_cached("DELETE FROM page_trash WHERE page_id = ?1")?
            .execute([&change.id])?;
    }
    Ok(())
}

fn load(conn: &Connection, skip_unknown: bool) -> Result<Database> {
    // One read transaction, so that a writer in between cannot split the result.
    let tx = conn.unchecked_transaction()?;
    let mut root = Object::new();
    let mut statement = tx.prepare("SELECT key, value FROM root_values")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let value = Json::parse(row.get_ref(1)?.as_bytes().map_err(rusqlite::Error::from)?)?;
        root.insert(row.get(0)?, value);
    }
    root.insert(
        "schemaVersion".to_owned(),
        Json::Int(Database::SCHEMA_VERSION),
    );
    root.insert("settings".to_owned(), AppSettings::untouched().to_json());

    let mut arrays: BTreeMap<String, Vec<Json>> = BTreeMap::new();
    let mut statement = tx.prepare("SELECT type, payload FROM entities ORDER BY type, id")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let kind: String = row.get(0)?;
        let Some(entity) = RecordType::from_name(&kind) else {
            if skip_unknown {
                continue;
            }
            return Err(StoreError::UnknownRecordType(kind));
        };
        let record = Json::parse(row.get_ref(1)?.as_bytes().map_err(rusqlite::Error::from)?)?;
        let key = entity.root_key().to_owned();
        if entity == RecordType::Planner(EntityType::Settings) {
            root.insert(key, record);
        } else {
            arrays.entry(key).or_default().push(record);
        }
    }
    for (key, mut records) in arrays {
        // An older version of the app did not know pages and kept all of them as one root value.
        if let Some(Json::Array(rest)) = root.remove(&key) {
            let is_stored = |item: &Json| records.iter().any(|own| own.get("id") == item.get("id"));
            let rest: Vec<Json> = rest.into_iter().filter(|item| !is_stored(item)).collect();
            records.extend(rest);
        }
        root.insert(key, Json::Array(records));
    }
    Ok(Database::from_json(&Json::Object(root))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_connection_cannot_write_records() {
        let dir = tempfile::tempdir().unwrap();
        let device = Device {
            id: Uuid::from_bytes([1; 16]),
            hlc_node: 1,
        };
        let store = Store::open(dir.path(), device, 0).unwrap();
        for sql in [
            "INSERT INTO entities (type, id, payload, is_deleted) VALUES ('task', '', '', 0)",
            "UPDATE entities SET payload = ''",
            "DELETE FROM note_ops",
            "DELETE FROM note_snapshots",
            "UPDATE sync_state SET hlc_last = ''",
            "DROP TABLE root_values",
            "ALTER TABLE entities ADD COLUMN more TEXT",
        ] {
            let error = store.index.execute_batch(sql).unwrap_err();
            assert_eq!(
                error.sqlite_error_code(),
                Some(rusqlite::ErrorCode::AuthorizationForStatementDenied),
                "{sql}"
            );
        }
    }
}
