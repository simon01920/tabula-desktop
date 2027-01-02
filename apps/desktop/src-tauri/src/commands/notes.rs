// SPDX-License-Identifier: AGPL-3.0-only
//! The commands of pages, notes and the student's own dictionary. As in `edits.rs`: what a rule refuses is an answer; what
//! the interface should never send, and a store that fails, is a [`CommandError`].

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tabula_core::{SourceNote, Uuid};
use tabula_notes::{MAX_OPERATION_BYTES, Note, is_filling};
use ts_rs::TS;

use super::edits::{EditAnswer, Saved, counts, create_task_in_note, history_after, number};
use super::forms::{TaskInput, new_id};
use super::{CommandError, ErrorCode};
use crate::state::files::{ChangedFile, PurgeStop};
use crate::state::notes::{
    BlockError, MAX_OPERATIONS, NewPage, NoteRefusal, Notebook, NotebookEdit, Opened, Page,
    PageError, ReadOnly, Refused, Written, word_id,
};
use crate::state::{AppState, ChangeError, Changed, Step};

/// "Recent" shows this many.
const RECENT: usize = 50;

macro_rules! types {
    ($($(#[$meta:meta])* struct $name:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct $name { $($(#[$field_meta])* pub $field: $type),* }
    )*};
}

macro_rules! codes {
    ($($(#[$meta:meta])* enum $name:ident { $($(#[$code_meta:meta])* $code:ident),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub enum $name { $($(#[$code_meta])* $code),* }
    )*};
}

/// Which pages to list.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PageScope {
    /// All, by subject, as a tree.
    Library,
    /// Those of a subject, as a tree.
    Subject {
        subject_id: String,
    },
    /// Those without a subject, as a tree.
    NoSubject,
    /// The fifty last written into, the newest first.
    Recent,
    Starred,
}

/// A new note. Below a parent it gets the parent's subject.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PageInput {
    /// At most 300 characters; may be empty.
    pub title: String,
    /// The emblem: an emoji.
    pub icon: Option<String>,
    /// `plain`, `cream`, `tint` or `dark`.
    pub paper: Option<String>,
    pub subject_id: Option<String>,
    pub parent_page_id: Option<String>,
    /// The code of an interface language, or `none`. Send the language of the interface for a new note.
    pub spell_language: String,
}

/// An operation of the editor: one update of Yjs (`v1`), as its `update` event gives it.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NoteOperationInput {
    /// A random UUID of the editor. The same one when it is sent again.
    pub id: String,
    /// Base64.
    pub update: String,
    /// False for what the editor's own extension wrote to give the caret a place: an empty paragraph in an empty block. It
    /// does not change `lastEditedAt` then. Believed only when the update has nothing else; a new task is always an edit.
    pub is_edit: bool,
}

types! {
    struct PageView {
        id: String,
        title: String,
        /// `note`, `daily`, `template`, `document`, or one of a newer version.
        kind: String,
        /// Whether `open_note` can open it.
        is_note: bool,
        icon: Option<String>,
        /// Show one you do not know as `plain`.
        paper: Option<String>,
        /// It may be deleted or archived.
        subject_id: Option<String>,
        /// Only while that page is there: a page is never hidden by its parent.
        parent_page_id: Option<String>,
        /// 0 at the top. Only in the lists that are trees.
        level: u32,
        is_starred: bool,
        created_at: i64,
        last_edited_at: Option<i64>,
        spell_language: Option<String>,
        spell_language_2: Option<String>,
    }

    struct PageList { pages: Vec<PageView> }

    /// One page with what decides how to open it: `isNote` of the page, and whether it can only be read.
    struct SinglePage {
        page: PageView,
        /// It is in "Recently deleted".
        is_deleted: bool,
    }

    struct DeletedPage {
        id: String,
        title: String,
        kind: String,
        icon: Option<String>,
        subject_id: Option<String>,
        deleted_at: i64,
        /// How many subpages come back or go with it.
        subpages: u32,
        /// How many backups still have it after `purge_page`. Say so before.
        backups: u32,
    }

    /// "Recently deleted", the newest first. Each goes for good after 30 days.
    struct DeletedPageList { pages: Vec<DeletedPage> }

    /// A file that was changed in another program and not kept as a new version.
    struct ChangedFileView {
        page_id: String,
        /// For `showFile`, `keepNewVersion` and `discardNewVersion`.
        id: String,
        file_name: String,
        /// Names exactly this change, for `purgePage`. `null`: the other program holds the file, so it has to be closed first.
        change: Option<String>,
    }

    struct PageExcerpt { id: String, text: String }

    /// How the text of each page begins. A page without text is not named.
    struct PageExcerpts { pages: Vec<PageExcerpt> }

    struct Backlink {
        page: PageView,
        /// How often it links here.
        count: u32,
        /// The text around its first link.
        excerpt: String,
    }

    /// The pages that link to one page, the last edited first.
    struct Backlinks { pages: Vec<Backlink> }

    struct RecoveredText {
        number: i64,
        /// The kind of block it was in, for example `paragraph` or `homeworkBlock`.
        block: String,
        /// Empty for a block without text; then see `attributes`.
        text: String,
        /// The whole block, to recognise it.
        context: String,
        #[ts(type = "Record<string, unknown>")]
        attributes: Value,
        /// It comes from a note with a part that could not be read: something may be missing.
        is_incomplete: bool,
        found_at: i64,
    }

    /// "Recovered text": what a merge swallowed or damage took. Offer it until it is inserted or dismissed.
    struct RecoveredTexts { texts: Vec<RecoveredText> }

    struct HistoryPoint {
        /// For `note_version`.
        number: i64,
        from: i64,
        until: i64,
        edits: u32,
        is_this_device: bool,
    }

    /// The newest first, at most 500.
    struct NoteHistory { points: Vec<HistoryPoint> }

    /// A note to read. To go back to it, the editor writes `content` as a new edit, which can be undone.
    struct NoteContent {
        /// The document as JSON of ProseMirror. Blocks and marks can be there that this version does not know.
        #[ts(type = "unknown")]
        content: Value,
        /// The same as plain text, for an export.
        text: String,
    }

    struct DictionaryWord { id: String, word: String, language: String }

    /// By language and word.
    struct DictionaryWords { words: Vec<DictionaryWord> }
}

codes! {
    enum PageRefusal {
        NotFound,
        /// It is in "Recently deleted".
        Deleted,
        /// It is not, so it cannot be restored or deleted for good.
        NotDeleted,
        SubjectNotFound,
        ParentNotFound,
        /// A page cannot go below itself.
        Circle,
        /// At most 32 levels.
        TooDeep,
        TextTooLong,
        UnknownLanguage,
        UnknownPaper,
        /// Empty, longer than 40 characters, or more than one word.
        NotAWord,
    }

    enum ReadOnlyReason {
        /// "Update Tabula to edit this note."
        Newer,
        /// A part of it cannot be read. `content` is the rest; see the recovered texts for what could be saved of the part.
        Damaged,
        /// A part of it came from a file or another device and has not been checked.
        Unchecked,
        /// Something that it builds on has not arrived.
        Incomplete,
        /// It is in "Recently deleted".
        Deleted,
    }

    enum WriteRefusal {
        /// Open the note again, bring the editor's document up to it, and send what the note does not have.
        SessionEnded,
        /// `first` is higher than what is stored: send the operations before these.
        Gap,
        /// Not an update of Yjs, or an ID that is no UUID.
        Malformed,
        /// More than 32 operations, more than 16 MiB together, or one of more than 8 MiB.
        TooLarge,
        /// This ID was used for another operation, or for another task.
        IdReused,
        /// The page is gone for good.
        PageMissing,
        /// It is in "Recently deleted": restore it, then send again.
        PageDeleted,
        /// The note has become read-only: open it again.
        ReadOnly,
    }
}

/// Whether an edit of pages or words was saved. If not, nothing has changed.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum PageAnswer {
    Saved(Saved),
    Refused { reason: PageRefusal },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum PurgeAnswer {
    /// The page, its subpages and the confirmed changes are gone.
    Saved(Saved),
    Refused {
        reason: PageRefusal,
    },
    /// Nothing has changed. These files were changed and are not all confirmed, or were saved again since: ask (anew).
    Unconfirmed {
        files: Vec<ChangedFileView>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OpenedNote {
    /// Apply the updates, each in base64, in this order to an empty document. Then the editor may be shown.
    Editor {
        session: String,
        updates: Vec<String>,
        recovered: u32,
    },
    /// Show it without an editor. `note` is absent when nothing of it can be read.
    ReadOnly {
        reason: ReadOnlyReason,
        note: Option<NoteContent>,
        recovered: u32,
    },
    /// Nothing that this version can show, for example a page of a newer kind: "Update Tabula to open this."
    Closed,
    NotFound,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum WriteAnswer {
    /// The first `stored` operations of this session are on the disk. Forget them.
    Stored { stored: u32 },
    /// Nothing of this call was stored.
    Refused { reason: WriteRefusal },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum NoteTaskAnswer {
    /// Task and block are stored: `stored` as in `WriteAnswer`.
    Stored { stored: u32, task: Saved },
    /// By the planner. Take the block out of the editor again; nothing was stored.
    TaskRefused { answer: EditAnswer },
    /// By the note. Nothing was stored.
    Refused { reason: WriteRefusal },
}

impl From<PageError> for PageRefusal {
    fn from(error: PageError) -> Self {
        match error {
            PageError::NotFound => PageRefusal::NotFound,
            PageError::Deleted => PageRefusal::Deleted,
            PageError::NotDeleted => PageRefusal::NotDeleted,
            PageError::SubjectNotFound => PageRefusal::SubjectNotFound,
            PageError::ParentNotFound => PageRefusal::ParentNotFound,
            PageError::Circle => PageRefusal::Circle,
            PageError::TooDeep => PageRefusal::TooDeep,
            PageError::TextTooLong => PageRefusal::TextTooLong,
            PageError::UnknownLanguage => PageRefusal::UnknownLanguage,
            PageError::UnknownPaper => PageRefusal::UnknownPaper,
            // Stamping does not fail with our own records.
            PageError::NotAWord | PageError::Stamping => PageRefusal::NotAWord,
        }
    }
}

impl From<Refused> for WriteRefusal {
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::SessionEnded => WriteRefusal::SessionEnded,
            Refused::Gap => WriteRefusal::Gap,
            Refused::Malformed => WriteRefusal::Malformed,
            Refused::TooMany | Refused::Store(NoteRefusal::TooLarge) => WriteRefusal::TooLarge,
            Refused::Store(NoteRefusal::IdReused) => WriteRefusal::IdReused,
            Refused::Store(NoteRefusal::PageMissing) => WriteRefusal::PageMissing,
            Refused::Store(NoteRefusal::PageDeleted) => WriteRefusal::PageDeleted,
            Refused::Store(
                NoteRefusal::NotANote
                | NoteRefusal::Newer
                | NoteRefusal::Quarantined
                | NoteRefusal::Unchecked
                | NoteRefusal::BadSeen,
            ) => WriteRefusal::ReadOnly,
        }
    }
}

pub(super) fn parse(id: &str) -> Result<Uuid, CommandError> {
    let wrong = |_| CommandError::new(ErrorCode::InvalidArgument, "That is not an ID.");
    id.parse().map_err(wrong)
}

fn optional(id: Option<&str>) -> Result<Option<Uuid>, CommandError> {
    id.map(parse).transpose()
}

type PageChange<'a> = dyn Fn(&mut NotebookEdit) -> Result<(), PageError> + 'a;

fn run(
    state: &AppState,
    label: &'static str,
    id: Uuid,
    change: &PageChange,
) -> Result<PageAnswer, CommandError> {
    run_step(state, Step::Notebook(Some(label), change), id)
}

fn run_step(state: &AppState, step: Step<'_>, id: Uuid) -> Result<PageAnswer, CommandError> {
    page_answer(state, state.change(step), id)
}

fn page_answer(
    state: &AppState,
    done: Result<Changed, ChangeError>,
    id: Uuid,
) -> Result<PageAnswer, CommandError> {
    match done {
        Ok(done) => Ok(PageAnswer::Saved(Saved {
            id: id.to_string(),
            changed: counts(&done.changed),
            warnings: Vec::new(),
            history: history_after(state),
        })),
        Err(ChangeError::Page(error)) => Ok(PageAnswer::Refused {
            reason: error.into(),
        }),
        Err(ChangeError::Failed(error)) => Err(error),
        // Only steps of the planner and of notes answer like this.
        Err(ChangeError::Refused(_) | ChangeError::Note(_) | ChangeError::File(_)) => {
            let message = "The change was not saved.";
            Err(CommandError::new(ErrorCode::StorageUnavailable, message))
        }
    }
}

fn view(notebook: &Notebook, page: &Page, level: usize) -> PageView {
    let text = |id: Option<Uuid>| id.map(|id| id.to_string());
    PageView {
        id: page.id.to_string(),
        title: page.title.clone(),
        kind: page.kind.clone(),
        is_note: page.is_note(),
        icon: page.icon.clone(),
        paper: page.paper.clone(),
        subject_id: text(page.subject_id),
        parent_page_id: text(notebook.parent(page).map(|parent| parent.id)),
        level: number(level),
        is_starred: page.is_favourite,
        created_at: page.created_at,
        last_edited_at: page.last_edited_at,
        spell_language: page.spell_language.clone(),
        spell_language_2: page.spell_language_2.clone(),
    }
}

pub fn pages(state: &AppState, scope: &PageScope) -> Result<PageList, CommandError> {
    let data = state.data()?;
    let notebook = data.notebook();
    let by_title = |page: &&Page| (page.title.to_lowercase(), page.id);
    let found: Vec<(usize, &Page)> = match scope {
        PageScope::Library => notebook.outline(|_| true),
        PageScope::Subject { subject_id } => {
            let subject = Some(parse(subject_id)?);
            notebook.outline(|page| page.subject_id == subject)
        }
        PageScope::NoSubject => notebook.outline(|page| page.subject_id.is_none()),
        PageScope::Recent => {
            let mut pages: Vec<&Page> = notebook.pages().collect();
            pages.sort_by_key(|page| (std::cmp::Reverse(page.touched_at()), page.id));
            pages.truncate(RECENT);
            pages.into_iter().map(|page| (0, page)).collect()
        }
        PageScope::Starred => {
            let mut pages: Vec<&Page> = notebook.pages().filter(|page| page.is_favourite).collect();
            pages.sort_by_key(by_title);
            pages.into_iter().map(|page| (0, page)).collect()
        }
    };
    let pages = found.into_iter();
    Ok(PageList {
        pages: pages
            .map(|(level, page)| view(notebook, page, level))
            .collect(),
    })
}

pub fn page_excerpts(state: &AppState) -> Result<PageExcerpts, CommandError> {
    let pages = state.page_texts()?.into_iter();
    Ok(PageExcerpts {
        pages: pages.map(|(id, text)| PageExcerpt { id, text }).collect(),
    })
}

/// Pages in "Recently deleted" are not named, also before the index has heard of it.
pub fn page_backlinks(state: &AppState, id: &str) -> Result<Backlinks, CommandError> {
    let links = state.links_to(parse(id)?)?;
    let data = state.data()?;
    let notebook = data.notebook();
    let mut found: Vec<(&Page, u32, String)> = links
        .into_iter()
        .filter_map(|(source, count, excerpt)| {
            let page = notebook.page(source.parse().ok()?)?;
            (!page.is_deleted).then_some((page, count, excerpt))
        })
        .collect();
    found.sort_by_key(|(page, ..)| (std::cmp::Reverse(page.touched_at()), page.id));
    let pages = found.into_iter();
    Ok(Backlinks {
        pages: pages
            .map(|(page, count, excerpt)| Backlink {
                page: view(notebook, page, 0),
                count,
                excerpt,
            })
            .collect(),
    })
}

/// Deleted ones too.
pub fn page(state: &AppState, id: &str) -> Result<SinglePage, CommandError> {
    let id = parse(id)?;
    let data = state.data()?;
    let notebook = data.notebook();
    let missing = || CommandError::new(ErrorCode::NotFound, "There is no such page.");
    let page = notebook.page(id).ok_or_else(missing)?;
    Ok(SinglePage {
        page: view(notebook, page, 0),
        is_deleted: page.is_deleted,
    })
}

pub fn deleted_pages(state: &AppState) -> Result<DeletedPageList, CommandError> {
    let data = state.data()?;
    let notebook = data.notebook();
    let backups = state.backup_times();
    let mut pages: Vec<&Page> = notebook.deleted_pages().collect();
    pages.sort_by_key(|page| (std::cmp::Reverse(page.updated_at), page.id));
    let view = |page: &Page| DeletedPage {
        id: page.id.to_string(),
        title: page.title.clone(),
        kind: page.kind.clone(),
        icon: page.icon.clone(),
        subject_id: page.subject_id.map(|id| id.to_string()),
        deleted_at: page.updated_at,
        subpages: number(notebook.deleted_family(page.id).len().saturating_sub(1)),
        backups: number(backups.iter().filter(|at| **at >= page.created_at).count()),
    };
    Ok(DeletedPageList {
        pages: pages.into_iter().map(view).collect(),
    })
}

pub fn create_page(state: &AppState, form: &PageInput) -> Result<PageAnswer, CommandError> {
    let new = NewPage {
        id: new_id()?,
        title: form.title.clone(),
        icon: form.icon.clone(),
        paper: form.paper.clone(),
        subject_id: optional(form.subject_id.as_deref())?,
        parent_page_id: optional(form.parent_page_id.as_deref())?,
        spell_language: form.spell_language.clone(),
    };
    run(state, "page.create", new.id, &|edit| {
        edit.create_page(&new).map(|_| ())
    })
}

pub fn rename_page(state: &AppState, id: &str, title: &str) -> Result<PageAnswer, CommandError> {
    let id = parse(id)?;
    run(state, "page.rename", id, &|edit| {
        edit.rename_page(id, title)
    })
}

pub fn move_page(
    state: &AppState,
    id: &str,
    subject: Option<&str>,
    parent: Option<&str>,
    before: Option<&str>,
) -> Result<PageAnswer, CommandError> {
    let id = parse(id)?;
    let (subject, parent, before) = (optional(subject)?, optional(parent)?, optional(before)?);
    run(state, "page.move", id, &|edit| {
        edit.move_page(id, subject, parent, before)
    })
}

pub fn star_page(state: &AppState, id: &str, is_starred: bool) -> Result<PageAnswer, CommandError> {
    let id = parse(id)?;
    let label = if is_starred {
        "page.star"
    } else {
        "page.unstar"
    };
    run(state, label, id, &|edit| edit.star_page(id, is_starred))
}

pub fn decorate_page(
    state: &AppState,
    id: &str,
    icon: Option<&str>,
    paper: Option<&str>,
) -> Result<PageAnswer, CommandError> {
    let id = parse(id)?;
    run(state, "page.decorate", id, &|edit| {
        edit.decorate_page(id, icon, paper)
    })
}

pub fn set_page_languages(
    state: &AppState,
    id: &str,
    first: &str,
    second: Option<&str>,
) -> Result<PageAnswer, CommandError> {
    let id = parse(id)?;
    run(state, "page.languages", id, &|edit| {
        edit.set_page_languages(id, first, second)
    })
}

pub fn delete_page(state: &AppState, id: &str) -> Result<PageAnswer, CommandError> {
    let id = parse(id)?;
    run(
        state,
        "page.delete",
        id,
        &|edit| match edit.delete_page(id) {
            // Deleted elsewhere meanwhile: just what the student wants.
            Err(PageError::Deleted) => Ok(()),
            done => done,
        },
    )
}

pub fn restore_page(state: &AppState, id: &str) -> Result<PageAnswer, CommandError> {
    let id = parse(id)?;
    run(state, "page.restore", id, &|edit| edit.restore_page(id))
}

pub fn purge_page(
    state: &AppState,
    id: &str,
    confirmed: &[String],
) -> Result<PurgeAnswer, CommandError> {
    let id = parse(id)?;
    let purged = match state.purge(id, confirmed) {
        Ok(done) => Ok(done),
        Err(PurgeStop::Failed(error)) => Err(error),
        Err(PurgeStop::Unconfirmed(files)) => {
            return Ok(PurgeAnswer::Unconfirmed {
                files: files.iter().map(changed_view).collect(),
            });
        }
    };
    Ok(match page_answer(state, purged, id)? {
        PageAnswer::Saved(saved) => PurgeAnswer::Saved(saved),
        PageAnswer::Refused { reason } => PurgeAnswer::Refused { reason },
    })
}

fn changed_view(file: &ChangedFile) -> ChangedFileView {
    ChangedFileView {
        page_id: file.page.to_string(),
        id: file.id.to_string(),
        file_name: file.copy.name.clone(),
        change: file.change(),
    }
}

pub fn changed_files(state: &AppState, id: &str) -> Result<Vec<ChangedFileView>, CommandError> {
    let files = state.changed_files(parse(id)?)?;
    Ok(files.iter().map(changed_view).collect())
}

fn content(note: &Note) -> NoteContent {
    NoteContent {
        content: note.content().unwrap_or_default(),
        text: note.plain_text().unwrap_or_default(),
    }
}

pub fn open_note(state: &AppState, id: &str) -> Result<OpenedNote, CommandError> {
    let id = parse(id)?;
    let opened = state.open_note(id)?;
    let recovered = number(state.recovered(id)?.len());
    Ok(match opened {
        Opened::Editor { session, updates } => OpenedNote::Editor {
            session: session.to_string(),
            updates: updates
                .iter()
                .map(|update| STANDARD.encode(update))
                .collect(),
            recovered,
        },
        Opened::ReadOnly { why, note } => OpenedNote::ReadOnly {
            reason: match why {
                ReadOnly::Newer => ReadOnlyReason::Newer,
                ReadOnly::Damaged => ReadOnlyReason::Damaged,
                ReadOnly::Unchecked => ReadOnlyReason::Unchecked,
                ReadOnly::Incomplete => ReadOnlyReason::Incomplete,
                ReadOnly::Deleted => ReadOnlyReason::Deleted,
            },
            note: note.as_ref().map(content),
            recovered,
        },
        Opened::Closed => OpenedNote::Closed,
        Opened::Missing => OpenedNote::NotFound,
    })
}

fn decode(operation: &NoteOperationInput) -> Result<(Uuid, Vec<u8>), WriteRefusal> {
    // Before the memory for it is taken.
    if operation.update.len() > MAX_OPERATION_BYTES.div_ceil(3) * 4 {
        return Err(WriteRefusal::TooLarge);
    }
    let bytes = STANDARD.decode(&operation.update);
    let bytes = bytes.map_err(|_| WriteRefusal::Malformed)?;
    if bytes.len() > MAX_OPERATION_BYTES {
        return Err(WriteRefusal::TooLarge);
    }
    let id = operation.id.parse();
    Ok((id.map_err(|_| WriteRefusal::Malformed)?, bytes))
}

pub fn write_note(
    state: &AppState,
    session: &str,
    first: u32,
    operations: &[NoteOperationInput],
) -> Result<WriteAnswer, CommandError> {
    let refuse = |reason| Ok(WriteAnswer::Refused { reason });
    let session = parse(session)?;
    if operations.len() > MAX_OPERATIONS {
        return refuse(WriteRefusal::TooLarge);
    }
    let decoded: Result<Vec<_>, _> = operations.iter().map(decode).collect();
    let decoded = match decoded {
        Ok(decoded) => decoded,
        Err(reason) => return refuse(reason),
    };
    let mut both = operations.iter().zip(&decoded);
    let is_edit = both.any(|(input, (_, bytes))| input.is_edit || !is_filling(bytes));
    match state.append_note(session, first, decoded, is_edit)? {
        Written::Stored(stored) => Ok(WriteAnswer::Stored { stored }),
        Written::Refused(refused) => refuse(refused.into()),
    }
}

/// An ID that the editor made: a random UUID in upper case (DATA_MODEL §1). The derived ones, of the next occurrence of a
/// repeated task for example, are of another version, so none of them can be taken.
fn new_task_id(text: &str) -> Result<Uuid, CommandError> {
    let id = parse(text)?;
    let bytes = id.as_bytes();
    let is_random = bytes[6] >> 4 == 4 && bytes[8] >> 6 == 0b10;
    if !is_random || id.to_string() != text {
        let message = "That is not a new random ID in upper case.";
        return Err(CommandError::new(ErrorCode::InvalidArgument, message));
    }
    Ok(id)
}

pub fn create_note_task(
    state: &AppState,
    session: &str,
    first: u32,
    operation: &NoteOperationInput,
    (task, page, block): (&str, &str, &str),
    form: &TaskInput,
) -> Result<NoteTaskAnswer, CommandError> {
    let session = parse(session)?;
    let refuse = |reason| Ok(NoteTaskAnswer::Refused { reason });
    let task = new_task_id(task)?;
    let source = SourceNote {
        page_id: tabula_core::Id::new(parse(page)?),
        block_id: parse(block)?.to_string(),
    };
    let operation = match decode(operation) {
        Ok(operation) => operation,
        Err(reason) => return refuse(reason),
    };
    match create_task_in_note(state, session, first, operation, task, &source, form) {
        Ok(done) => Ok(match done? {
            (stored, EditAnswer::Saved(task)) => NoteTaskAnswer::Stored { stored, task },
            (_, answer) => NoteTaskAnswer::TaskRefused { answer },
        }),
        Err(BlockError::Refused(refused)) => refuse(refused.into()),
        Err(BlockError::Failed(error)) => Err(error),
    }
}

pub fn close_note(state: &AppState, session: &str) -> Result<(), CommandError> {
    state.close_note(parse(session)?);
    Ok(())
}

pub fn note_history(state: &AppState, id: &str) -> Result<NoteHistory, CommandError> {
    let points = state.note_history(parse(id)?)?.into_iter();
    let points = points.map(|point| HistoryPoint {
        number: point.number,
        from: point.from,
        until: point.until,
        edits: point.edits,
        is_this_device: point.is_this_device,
    });
    Ok(NoteHistory {
        points: points.collect(),
    })
}

pub fn note_version(state: &AppState, id: &str, number: i64) -> Result<NoteContent, CommandError> {
    let note = state.note_version(parse(id)?, number)?;
    let note = note.as_ref().map(content);
    note.ok_or_else(|| CommandError::new(ErrorCode::NotFound, "There is no such version."))
}

pub fn recovered_texts(state: &AppState, id: &str) -> Result<RecoveredTexts, CommandError> {
    let found = state.recovered(parse(id)?)?.into_iter();
    let texts = found.map(|item| RecoveredText {
        number: item.number,
        block: item.text.kind,
        text: item.text.text,
        context: item.text.context,
        attributes: serde_json::from_str(&item.text.attributes).unwrap_or_default(),
        is_incomplete: item.text.is_incomplete,
        found_at: item.found_at_ms,
    });
    Ok(RecoveredTexts {
        texts: texts.collect(),
    })
}

pub fn dictionary_words(state: &AppState) -> Result<DictionaryWords, CommandError> {
    let data = state.data()?;
    let words = data.notebook().words().into_iter();
    let words = words.map(|word| DictionaryWord {
        id: word.id.to_string(),
        word: word.word.clone(),
        language: word.language.clone(),
    });
    Ok(DictionaryWords {
        words: words.collect(),
    })
}

pub fn add_dictionary_word(
    state: &AppState,
    word: &str,
    language: &str,
) -> Result<PageAnswer, CommandError> {
    // The ID follows from the word; what is no word has none.
    let Some(id) = word_id(word, language) else {
        let reason = PageRefusal::NotAWord;
        return Ok(PageAnswer::Refused { reason });
    };
    run(state, "word.add", id, &|edit| {
        edit.add_word(word, language).map(|_| ())
    })
}

pub fn remove_dictionary_word(state: &AppState, id: &str) -> Result<PageAnswer, CommandError> {
    let id = parse(id)?;
    run(state, "word.remove", id, &|edit| edit.remove_word(id))
}
