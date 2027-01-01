// SPDX-License-Identifier: AGPL-3.0-only
//! Pages and dictionary words: records of the desktop that the core does not know. They are stored, stamped, merged and
//! undone like the planner's, in the same transactions. What a page *contains* is not here but in the note tables.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use tabula_core::sync::{HybridLogicalClock, StampError, stamp_record};
use tabula_core::{
    Database, DecodeError, EntityMeta, EntityType, Json, JsonCodec, LocalDate, Object, Uuid,
    derived_uuid,
};

/// Longest texts, in characters.
pub const MAX_TITLE: usize = 300;
pub const MAX_ICON: usize = 16;
pub const MAX_WORD: usize = 40;
/// Levels of pages below each other.
pub const MAX_LEVELS: usize = 32;

/// The languages of a note: those of the interface.
pub const LANGUAGES: [&str; 13] = [
    "en", "sk", "cs", "pl", "hu", "ro", "de", "fr", "uk", "sr", "sr-Latn", "ja", "zh-Hans",
];
/// "Do not check", as the first language of a note.
pub const NO_LANGUAGE: &str = "none";
/// The looks of a sheet; absent = `plain`.
pub const PAPERS: [&str; 4] = ["plain", "cream", "tint", "dark"];

/// Every type of record in the store.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RecordType {
    /// Known to the core and to the mobile apps.
    Planner(EntityType),
    Page,
    DictionaryWord,
    /// The description of a file. Not among the records of a document: it has a table of its own.
    Attachment,
}

impl RecordType {
    pub(crate) const OWN: [RecordType; 2] = [RecordType::Page, RecordType::DictionaryWord];

    pub fn as_str(self) -> &'static str {
        match self {
            RecordType::Planner(entity) => entity.as_str(),
            RecordType::Page => "page",
            RecordType::DictionaryWord => "dictionaryWord",
            RecordType::Attachment => "attachment",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        let own = Self::OWN.into_iter().find(|own| own.as_str() == name);
        own.or_else(|| EntityType::from_name(name).map(RecordType::Planner))
    }

    /// The key of these records in a database document.
    pub fn root_key(self) -> &'static str {
        match self {
            RecordType::Planner(entity) => entity.root_key(),
            RecordType::Page => "pages",
            RecordType::DictionaryWord => "dictionaryWords",
            RecordType::Attachment => "attachments",
        }
    }

    pub(crate) fn child_collections(self) -> &'static [&'static str] {
        match self {
            RecordType::Planner(entity) => entity.child_collections(),
            _ => &[],
        }
    }
}

/// The metadata of a page (DATA_MODEL §3.1).
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: Uuid,
    pub title: String,
    /// Open; see [`Page::is_note`].
    pub kind: String,
    /// The emblem: an emoji.
    pub icon: Option<String>,
    /// The look of the sheet and of its card. Open; an unknown one is shown as `plain`.
    pub paper: Option<String>,
    pub subject_id: Option<Uuid>,
    pub parent_page_id: Option<Uuid>,
    pub sort_key: String,
    pub daily_date: Option<LocalDate>,
    pub is_favourite: bool,
    pub last_edited_at: Option<i64>,
    /// The page with which this one was deleted.
    pub deleted_with: Option<Uuid>,
    pub spell_language: Option<String>,
    pub spell_language_2: Option<String>,
    pub document_kind: Option<String>,
    pub source_attachment_id: Option<Uuid>,
    pub source_url: Option<String>,
    pub is_deleted: bool,
    /// Milliseconds since 1970, by the clock of the device that wrote.
    pub created_at: i64,
    pub updated_at: i64,
    /// The record as it is stored, unknown keys included.
    record: Arc<Object>,
}

/// A word of the student's own spelling list (DATA_MODEL §3.5a).
#[derive(Clone, Debug, PartialEq)]
pub struct DictionaryWord {
    pub id: Uuid,
    /// Empty once it is removed.
    pub word: String,
    pub language: String,
    pub is_deleted: bool,
    record: Arc<Object>,
}

fn invalid(path: &str) -> DecodeError {
    DecodeError::Invalid {
        path: path.to_owned(),
        reason: "missing or of the wrong type".to_owned(),
    }
}

/// Reads an optional member; a wrong type is an error, `null` is absent.
fn member<T: JsonCodec>(record: &Object, key: &str) -> Result<Option<T>, DecodeError> {
    match record.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(value) => T::from_json(value).map(Some).map_err(|_| invalid(key)),
    }
}

fn required<T: JsonCodec>(record: &Object, key: &str) -> Result<T, DecodeError> {
    member(record, key)?.ok_or_else(|| invalid(key))
}

fn uuid(record: &Object, key: &str) -> Result<Option<Uuid>, DecodeError> {
    let text = member::<String>(record, key)?;
    text.map(|text| text.parse()).transpose()
}

fn read_meta(record: &Object) -> Result<EntityMeta, DecodeError> {
    EntityMeta::from_json(record.get("meta").unwrap_or(&Json::Null))
}

fn millis(hlc: tabula_core::Hlc) -> i64 {
    i64::try_from(hlc.millis()).unwrap_or(i64::MAX)
}

impl Page {
    fn read(record: &Object) -> Result<Self, DecodeError> {
        let meta = read_meta(record)?;
        Ok(Page {
            id: uuid(record, "id")?.ok_or_else(|| invalid("id"))?,
            title: required(record, "title")?,
            kind: required(record, "kind")?,
            icon: member(record, "icon")?,
            paper: member(record, "paper")?,
            subject_id: uuid(record, "subjectID")?,
            parent_page_id: uuid(record, "parentPageID")?,
            sort_key: member(record, "sortKey")?.unwrap_or_default(),
            daily_date: member(record, "dailyDate")?,
            is_favourite: member(record, "isFavourite")?.unwrap_or(false),
            last_edited_at: member(record, "lastEditedAt")?,
            deleted_with: uuid(record, "deletedWith")?,
            spell_language: member(record, "spellLanguage")?,
            spell_language_2: member(record, "spellLanguage2")?,
            document_kind: member(record, "documentKind")?,
            source_attachment_id: uuid(record, "sourceAttachmentID")?,
            source_url: member(record, "sourceURL")?,
            is_deleted: meta.is_deleted,
            created_at: millis(meta.created_at),
            updated_at: millis(meta.updated_at),
            record: Arc::new(record.clone()),
        })
    }

    /// Whether its main part is the text of a note. A page of another kind, also an unknown one, is never opened in the
    /// note editor, whatever it contains (DATA_MODEL §3.6a).
    pub fn is_note(&self) -> bool {
        matches!(&*self.kind, "note" | "daily" | "template")
    }

    /// When it was last worked on, for "recent".
    pub fn touched_at(&self) -> i64 {
        self.last_edited_at.unwrap_or(self.created_at)
    }
}

impl DictionaryWord {
    fn read(record: &Object) -> Result<Self, DecodeError> {
        Ok(DictionaryWord {
            id: uuid(record, "id")?.ok_or_else(|| invalid("id"))?,
            word: required(record, "word")?,
            language: required(record, "language")?,
            is_deleted: read_meta(record)?.is_deleted,
            record: Arc::new(record.clone()),
        })
    }
}

/// All pages and words of a session, deleted ones included.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notebook {
    pages: BTreeMap<Uuid, Page>,
    words: BTreeMap<Uuid, DictionaryWord>,
}

/// Takes what is one of these records out of the value of their root key in a document. The rest, if there is any, is
/// something that this version does not understand, and has to be kept.
pub(crate) fn own_records(kind: RecordType, value: Option<Json>) -> (Vec<Json>, Option<Json>) {
    let Some(Json::Array(items)) = value else {
        return (Vec::new(), value);
    };
    let is_one = |item: &Json| match (kind, item) {
        (RecordType::Page, Json::Object(record)) => Page::read(record).is_ok(),
        (RecordType::DictionaryWord, Json::Object(record)) => DictionaryWord::read(record).is_ok(),
        _ => false,
    };
    let (own, rest): (Vec<Json>, Vec<Json>) = items.into_iter().partition(is_one);
    (own, (!rest.is_empty()).then_some(Json::Array(rest)))
}

impl Notebook {
    /// Moves the records out of the document. What it does not understand stays in the store only.
    pub(crate) fn take_from(database: &mut Database) -> Self {
        let mut notebook = Notebook::default();
        for kind in RecordType::OWN {
            let (records, _) = own_records(kind, database.extra.remove(kind.root_key()));
            for record in &records {
                if let Json::Object(record) = record {
                    // Cannot fail: `own_records` has read it.
                    let _ = notebook.insert(kind, record);
                }
            }
        }
        notebook
    }

    pub(crate) fn record(&self, kind: RecordType, id: Uuid) -> Option<&Object> {
        match kind {
            RecordType::Page => self.pages.get(&id).map(|page| &*page.record),
            RecordType::DictionaryWord => self.words.get(&id).map(|word| &*word.record),
            RecordType::Planner(_) | RecordType::Attachment => None,
        }
    }

    fn insert(&mut self, kind: RecordType, record: &Object) -> Result<(), DecodeError> {
        match kind {
            RecordType::Page => {
                let page = Page::read(record)?;
                self.pages.insert(page.id, page);
            }
            RecordType::DictionaryWord => {
                let word = DictionaryWord::read(record)?;
                self.words.insert(word.id, word);
            }
            RecordType::Planner(_) | RecordType::Attachment => return Err(invalid("type")),
        }
        Ok(())
    }

    pub(crate) fn remove_page(&mut self, id: Uuid) {
        self.pages.remove(&id);
    }

    /// Deleted ones included.
    pub fn page(&self, id: Uuid) -> Option<&Page> {
        self.pages.get(&id)
    }

    /// Those that are not deleted.
    pub fn pages(&self) -> impl Iterator<Item = &Page> {
        self.pages.values().filter(|page| !page.is_deleted)
    }

    pub(crate) fn tombstones(&self) -> impl Iterator<Item = &Page> {
        self.pages.values().filter(|page| page.is_deleted)
    }

    /// "Recently deleted": without the subpages that went with a page that is in here itself.
    pub fn deleted_pages(&self) -> impl Iterator<Item = &Page> {
        self.tombstones().filter(|page| {
            let with = page.deleted_with.and_then(|id| self.pages.get(&id));
            with.is_none_or(|with| !with.is_deleted)
        })
    }

    /// The deleted page and the deleted pages that go and come with it.
    pub fn deleted_family(&self, id: Uuid) -> Vec<Uuid> {
        let with = |page: &&Page| page.id == id || page.deleted_with == Some(id);
        self.tombstones().filter(with).map(|page| page.id).collect()
    }

    /// The live parent. A page is never hidden by a parent that is deleted, purged or missing (DATA_MODEL §3.9).
    pub fn parent(&self, page: &Page) -> Option<&Page> {
        let parent = self.pages.get(&page.parent_page_id?)?;
        (!parent.is_deleted && !self.is_in_circle(page.id)).then_some(parent)
    }

    /// Two devices can each move one page below the other. Such pages are shown at the top.
    fn is_in_circle(&self, id: Uuid) -> bool {
        let above = |id: Uuid| self.pages.get(&id).and_then(|page| page.parent_page_id);
        let mut at = above(id);
        // More steps than pages: a circle further up, on which this page only hangs.
        for _ in 0..=self.pages.len() {
            match at {
                None => return false,
                Some(parent) if parent == id => return true,
                Some(parent) => at = above(parent),
            }
        }
        false
    }

    /// The live pages directly below `parent`, or at the top level of `subject`, in their order.
    pub fn children(&self, parent: Option<Uuid>, subject: Option<Uuid>) -> Vec<&Page> {
        let is_child = |page: &&Page| match (self.parent(page), parent) {
            (Some(own), Some(parent)) => own.id == parent,
            (None, None) => page.subject_id == subject,
            _ => false,
        };
        let mut found: Vec<&Page> = self.pages().filter(is_child).collect();
        found.sort_by(|a, b| (&a.sort_key, a.id).cmp(&(&b.sort_key, b.id)));
        found
    }

    /// The live pages as a tree, each with its level, in the order of the lists. Only those under a top page for which
    /// `is_wanted` is true.
    pub fn outline(&self, is_wanted: impl Fn(&Page) -> bool) -> Vec<(usize, &Page)> {
        let mut below: BTreeMap<Option<Uuid>, Vec<&Page>> = BTreeMap::new();
        for page in self.pages() {
            let parent = self.parent(page).map(|parent| parent.id);
            below.entry(parent).or_default().push(page);
        }
        for pages in below.values_mut() {
            // From the last to the first, because the stack below turns them round.
            let key = |page: &Page| (page.subject_id, page.sort_key.clone(), page.id);
            pages.sort_by_key(|page| std::cmp::Reverse(key(page)));
        }
        let mut found = Vec::new();
        let top = below.remove(&None).unwrap_or_default().into_iter();
        let mut next: Vec<_> = top
            .filter(|page| is_wanted(page))
            .map(|page| (0, page))
            .collect();
        while let Some((level, page)) = next.pop() {
            found.push((level, page));
            let pages = below.remove(&Some(page.id)).unwrap_or_default().into_iter();
            next.extend(pages.map(|page| (level + 1, page)));
        }
        found
    }

    /// The page and all live pages below it, parents first.
    fn family(&self, id: Uuid) -> Vec<Uuid> {
        let mut family = vec![id];
        let mut seen = BTreeSet::from([id]);
        let mut next = 0;
        while let Some(parent) = family.get(next).copied() {
            next += 1;
            let below = self
                .pages()
                .filter(|page| page.parent_page_id == Some(parent));
            family.extend(below.map(|page| page.id).filter(|id| seen.insert(*id)));
        }
        family
    }

    fn depth(&self, id: Uuid) -> usize {
        let mut depth = 0;
        let mut at = self.pages.get(&id);
        while let Some(parent) = at.and_then(|page| self.parent(page)) {
            depth += 1;
            if depth > self.pages.len() {
                break;
            }
            at = Some(parent);
        }
        depth
    }

    /// The live words, sorted.
    pub fn words(&self) -> Vec<&DictionaryWord> {
        let mut words: Vec<_> = self.words.values().filter(|w| !w.is_deleted).collect();
        words.sort_by(|a, b| (&a.language, &a.word).cmp(&(&b.language, &b.word)));
        words
    }
}

/// Why an edit of pages or words is refused. Nothing has changed then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageError {
    NotFound,
    /// It is in "Recently deleted".
    Deleted,
    /// It is not deleted, so it cannot be restored or purged.
    NotDeleted,
    SubjectNotFound,
    ParentNotFound,
    /// A page cannot be moved below itself.
    Circle,
    TooDeep,
    TextTooLong,
    /// Not one of [`LANGUAGES`].
    UnknownLanguage,
    /// Not one of [`PAPERS`].
    UnknownPaper,
    /// Empty, too long, or more than one word.
    NotAWord,
    /// Does not happen with records of this crate.
    Stamping,
}

impl fmt::Display for PageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PageError::NotFound => "no such page",
            PageError::Deleted => "the page is deleted",
            PageError::NotDeleted => "the page is not deleted",
            PageError::SubjectNotFound => "no such subject",
            PageError::ParentNotFound => "no such parent page",
            PageError::Circle => "a page cannot be below itself",
            PageError::TooDeep => "too many levels of pages",
            PageError::TextTooLong => "the text is too long",
            PageError::UnknownLanguage => "not a known language",
            PageError::UnknownPaper => "not a known paper",
            PageError::NotAWord => "not a word",
            PageError::Stamping => "the record could not be stamped",
        })
    }
}

impl std::error::Error for PageError {}

impl From<StampError> for PageError {
    fn from(_: StampError) -> Self {
        PageError::Stamping
    }
}

/// What a new note is made with.
#[derive(Clone, Debug)]
pub struct NewPage {
    /// Random, of the caller.
    pub id: Uuid,
    pub title: String,
    pub icon: Option<String>,
    pub paper: Option<String>,
    pub subject_id: Option<Uuid>,
    pub parent_page_id: Option<Uuid>,
    /// Always written, so that a note does not change its language with the reader.
    pub spell_language: String,
}

/// One record of an edit, before and after it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Step {
    pub kind: RecordType,
    pub id: Uuid,
    pub before: Option<Object>,
    pub after: Object,
}

/// An edit of pages and words in progress. Works on a copy.
pub struct NotebookEdit<'a> {
    before: &'a Notebook,
    database: &'a Database,
    notebook: Notebook,
    clock: HybridLogicalClock,
    now: i64,
    touched: Vec<(RecordType, Uuid)>,
}

impl<'a> NotebookEdit<'a> {
    pub(crate) fn new(
        before: &'a Notebook,
        database: &'a Database,
        clock: &HybridLogicalClock,
        now: i64,
    ) -> Self {
        NotebookEdit {
            before,
            database,
            notebook: before.clone(),
            clock: clock.clone(),
            now,
            touched: Vec::new(),
        }
    }

    /// As it is after the edits so far.
    pub fn notebook(&self) -> &Notebook {
        &self.notebook
    }

    pub(crate) fn finish(self) -> (Notebook, HybridLogicalClock, Vec<Step>) {
        let step = |(kind, id): &(RecordType, Uuid)| {
            let before = self.before.record(*kind, *id);
            let after = self.notebook.record(*kind, *id)?;
            (before != Some(after)).then(|| Step {
                kind: *kind,
                id: *id,
                before: before.cloned(),
                after: after.clone(),
            })
        };
        let steps = self.touched.iter().filter_map(step).collect();
        (self.notebook, self.clock, steps)
    }

    fn put(&mut self, kind: RecordType, id: Uuid, mut record: Object) -> Result<(), PageError> {
        if kind == RecordType::DictionaryWord && is_deleted(&record) {
            // The list can hold names of people, and a tombstone stays for good.
            set_member(&mut record, "word", Some(Json::from("")));
        }
        let old = self.notebook.record(kind, id);
        let stamped = stamp_record(old, &record, &[], &mut self.clock, self.now)?;
        self.notebook
            .insert(kind, &stamped)
            .map_err(|_| PageError::Stamping)?;
        if !self.touched.contains(&(kind, id)) {
            self.touched.push((kind, id));
        }
        Ok(())
    }

    fn live(&self, id: Uuid) -> Result<&Page, PageError> {
        match self.notebook.page(id) {
            None => Err(PageError::NotFound),
            Some(page) if page.is_deleted => Err(PageError::Deleted),
            Some(page) => Ok(page),
        }
    }

    /// Sets fields of a live page; `None` removes the key.
    fn set(&mut self, id: Uuid, fields: &[(&str, Option<Json>)]) -> Result<(), PageError> {
        let mut record = (*self.live(id)?.record).clone();
        for (key, value) in fields {
            set_member(&mut record, key, value.clone());
        }
        self.put(RecordType::Page, id, record)
    }

    /// The subject a page gets at this place: below a parent, that of the parent.
    fn subject_at(
        &self,
        subject: Option<Uuid>,
        parent: Option<Uuid>,
    ) -> Result<Option<Uuid>, PageError> {
        if let Some(parent) = parent {
            let parent = self.live(parent).map_err(|_| PageError::ParentNotFound)?;
            return Ok(parent.subject_id);
        }
        if let Some(subject) = subject {
            let mut subjects = self.database.subjects.iter();
            if !subjects.any(|item| item.id.uuid() == subject && !item.meta.is_deleted) {
                return Err(PageError::SubjectNotFound);
            }
        }
        Ok(subject)
    }

    /// The place before the page `before`, or the last one there.
    fn sort_key(
        &self,
        id: Uuid,
        subject: Option<Uuid>,
        parent: Option<Uuid>,
        before: Option<Uuid>,
    ) -> String {
        let siblings = self.notebook.children(parent, subject).into_iter();
        let siblings: Vec<_> = siblings.filter(|page| page.id != id).collect();
        let at = siblings.iter().position(|page| Some(page.id) == before);
        let at = at.unwrap_or(siblings.len());
        let key = |at: usize| siblings.get(at).map(|page| &*page.sort_key);
        key_between(at.checked_sub(1).and_then(key), key(at))
    }

    /// Creates a note and returns its ID.
    pub fn create_page(&mut self, new: &NewPage) -> Result<Uuid, PageError> {
        check_text(&new.title, MAX_TITLE)?;
        check_text(new.icon.as_deref().unwrap_or_default(), MAX_ICON)?;
        check_paper(new.paper.as_deref())?;
        check_first_language(&new.spell_language)?;
        let parent = new.parent_page_id;
        let subject = self.subject_at(new.subject_id, parent)?;
        if parent.is_some_and(|parent| self.notebook.depth(parent) + 2 > MAX_LEVELS) {
            return Err(PageError::TooDeep);
        }
        let sort_key = self.sort_key(new.id, subject, parent, None);
        let mut record = Object::new();
        for (key, value) in [
            ("id", Some(id_json(new.id))),
            ("title", Some(Json::String(new.title.trim().to_owned()))),
            ("kind", Some(Json::from("note"))),
            ("icon", text_json(new.icon.as_deref())),
            ("paper", text_json(new.paper.as_deref())),
            ("subjectID", subject.map(id_json)),
            ("parentPageID", parent.map(id_json)),
            ("sortKey", Some(Json::String(sort_key))),
            ("spellLanguage", text_json(Some(&new.spell_language))),
        ] {
            set_member(&mut record, key, value);
        }
        self.put(RecordType::Page, new.id, record)?;
        Ok(new.id)
    }

    pub fn rename_page(&mut self, id: Uuid, title: &str) -> Result<(), PageError> {
        check_text(title, MAX_TITLE)?;
        let title = Json::String(title.trim().to_owned());
        self.set(id, &[("title", Some(title))])
    }

    /// Moves a page with everything below it: under `parent`, or to the top level of `subject`, before the page `before`
    /// or to the end.
    pub fn move_page(
        &mut self,
        id: Uuid,
        subject: Option<Uuid>,
        parent: Option<Uuid>,
        before: Option<Uuid>,
    ) -> Result<(), PageError> {
        self.live(id)?;
        let family = self.notebook.family(id);
        let subject = self.subject_at(subject, parent)?;
        if let Some(parent) = parent {
            if family.contains(&parent) {
                return Err(PageError::Circle);
            }
            let deepest = family.iter().map(|page| self.notebook.depth(*page)).max();
            let below = deepest.unwrap_or(0).saturating_sub(self.notebook.depth(id));
            if self.notebook.depth(parent) + 2 + below > MAX_LEVELS {
                return Err(PageError::TooDeep);
            }
        }
        let sort_key = self.sort_key(id, subject, parent, before);
        let place = [
            ("subjectID", subject.map(id_json)),
            ("parentPageID", parent.map(id_json)),
            ("sortKey", Some(Json::String(sort_key))),
        ];
        self.set(id, &place)?;
        for page in family.into_iter().skip(1) {
            self.set(page, &[("subjectID", subject.map(id_json))])?;
        }
        Ok(())
    }

    pub fn star_page(&mut self, id: Uuid, is_favourite: bool) -> Result<(), PageError> {
        let star = is_favourite.then_some(Json::Bool(true));
        self.set(id, &[("isFavourite", star)])
    }

    /// The emblem and the paper. Does not touch `lastEditedAt`.
    pub fn decorate_page(
        &mut self,
        id: Uuid,
        icon: Option<&str>,
        paper: Option<&str>,
    ) -> Result<(), PageError> {
        check_text(icon.unwrap_or_default(), MAX_ICON)?;
        // A paper of a newer app stays when it is sent back unchanged.
        if paper != self.live(id)?.paper.as_deref() {
            check_paper(paper)?;
        }
        self.set(
            id,
            &[("icon", text_json(icon)), ("paper", text_json(paper))],
        )
    }

    /// Does not touch `lastEditedAt`.
    pub fn set_page_languages(
        &mut self,
        id: Uuid,
        first: &str,
        second: Option<&str>,
    ) -> Result<(), PageError> {
        check_first_language(first)?;
        if second.is_some_and(|second| !LANGUAGES.contains(&second)) {
            return Err(PageError::UnknownLanguage);
        }
        let second = second.filter(|second| *second != first);
        let languages = [
            ("spellLanguage", text_json(Some(first))),
            ("spellLanguage2", text_json(second)),
        ];
        self.set(id, &languages)
    }

    /// The liveness signal of the content: written with the first edit of a session and then at most every ten minutes.
    pub fn touch_page(&mut self, id: Uuid) -> Result<(), PageError> {
        self.set(id, &[("lastEditedAt", Some(Json::Int(self.now)))])
    }

    /// Deletes a page and the live pages below it, to "Recently deleted".
    pub fn delete_page(&mut self, id: Uuid) -> Result<(), PageError> {
        self.live(id)?;
        for page in self.notebook.family(id) {
            let mut record = (*self.live(page)?.record).clone();
            set_member(
                &mut record,
                "deletedWith",
                (page != id).then(|| id_json(id)),
            );
            set_deleted(&mut record, true);
            self.put(RecordType::Page, page, record)?;
        }
        Ok(())
    }

    /// Brings a page back, and the pages that were deleted with it.
    pub fn restore_page(&mut self, id: Uuid) -> Result<(), PageError> {
        let page = self.notebook.page(id).ok_or(PageError::NotFound)?;
        if !page.is_deleted {
            return Err(PageError::NotDeleted);
        }
        for page in self.notebook.deleted_family(id) {
            let record = self.notebook.record(RecordType::Page, page);
            let mut record = record.ok_or(PageError::NotFound)?.clone();
            set_member(&mut record, "deletedWith", None);
            set_deleted(&mut record, false);
            self.put(RecordType::Page, page, record)?;
        }
        Ok(())
    }

    /// Adds a word to the student's list. One that was removed before comes back.
    pub fn add_word(&mut self, word: &str, language: &str) -> Result<Uuid, PageError> {
        if !LANGUAGES.contains(&language) {
            return Err(PageError::UnknownLanguage);
        }
        let word = normal_word(word).ok_or(PageError::NotAWord)?;
        let id = word_id(&word, language);
        let stored = self.notebook.record(RecordType::DictionaryWord, id);
        let mut record = stored.cloned().unwrap_or_default();
        set_member(&mut record, "id", Some(id_json(id)));
        set_member(&mut record, "word", Some(Json::String(word)));
        set_member(&mut record, "language", Some(Json::from(language)));
        set_deleted(&mut record, false);
        self.put(RecordType::DictionaryWord, id, record)?;
        Ok(id)
    }

    /// Deletes a word and empties it.
    pub fn remove_word(&mut self, id: Uuid) -> Result<(), PageError> {
        let record = self.notebook.record(RecordType::DictionaryWord, id);
        let mut record = record.ok_or(PageError::NotFound)?.clone();
        set_deleted(&mut record, true);
        self.put(RecordType::DictionaryWord, id, record)
    }

    /// Takes earlier steps back: only what still has the value of that edit. Returns the records that were left alone
    /// because they are gone or have been deleted since.
    pub(crate) fn take_back(
        &mut self,
        steps: &[Step],
    ) -> Result<Vec<(RecordType, Uuid)>, PageError> {
        let mut skipped = Vec::new();
        for step in steps {
            let now = self.notebook.record(step.kind, step.id);
            let now = now.filter(|now| !is_deleted(now) || is_deleted(&step.after));
            let Some(now) = now else {
                skipped.push((step.kind, step.id));
                continue;
            };
            let record = revert(step.before.as_ref(), &step.after, now.clone());
            self.put(step.kind, step.id, record)?;
        }
        Ok(skipped)
    }

    /// Gives one field its lost value again; for the values that an import replaced.
    pub(crate) fn put_back(
        &mut self,
        kind: RecordType,
        id: Uuid,
        field: Option<&str>,
        value: Option<&Json>,
    ) -> Result<(), PageError> {
        let record = self.notebook.record(kind, id);
        let mut record = record.ok_or(PageError::NotFound)?.clone();
        match field {
            Some(_) if is_deleted(&record) => return Err(PageError::Deleted),
            Some(field) => set_member(&mut record, field, value.cloned()),
            None => set_deleted(&mut record, value == Some(&Json::Bool(true))),
        }
        self.put(kind, id, record)
    }
}

/// The place of a page goes back as a whole or not at all.
const PLACE: [&str; 3] = ["subjectID", "parentPageID", "sortKey"];

/// `now` without the changes from `before` to `after`; the rule of `tabula_core::mutations::undo` for a flat record.
fn revert(before: Option<&Object>, after: &Object, now: Object) -> Object {
    let mut result = now.clone();
    let is_current = |key: &str| now.get(key) == after.get(key);
    if let Some(before) = before {
        for key in before.keys().chain(after.keys()) {
            let is_free = if PLACE.contains(&key.as_str()) {
                PLACE.iter().all(|key| is_current(key))
            } else {
                is_current(key)
            };
            if key != "id" && key != "meta" && before.get(key) != after.get(key) && is_free {
                set_member(&mut result, key, before.get(key).cloned());
            }
        }
    }
    let was_deleted = before.is_none_or(is_deleted);
    if was_deleted != is_deleted(after) {
        set_deleted(&mut result, was_deleted);
    }
    result
}

fn set_member(record: &mut Object, key: &str, value: Option<Json>) {
    match value {
        Some(value) => record.insert(key.to_owned(), value),
        None => record.remove(key),
    };
}

pub(crate) fn is_deleted(record: &Object) -> bool {
    let meta = record.get("meta");
    meta.and_then(|meta| meta.get("isDeleted")) == Some(&Json::Bool(true))
}

/// Of a stored record. A new one has no metadata yet: the stamper writes it.
pub(crate) fn set_deleted(record: &mut Object, is_deleted: bool) {
    if let Some(Json::Object(meta)) = record.get_mut("meta") {
        meta.insert("isDeleted".to_owned(), Json::Bool(is_deleted));
    }
}

fn id_json(id: Uuid) -> Json {
    Json::String(id.to_string())
}

fn text_json(text: Option<&str>) -> Option<Json> {
    let text = text.map(str::trim).filter(|text| !text.is_empty());
    text.map(Json::from)
}

fn check_text(text: &str, longest: usize) -> Result<(), PageError> {
    let is_good = text.chars().count() <= longest && !text.contains('\0');
    is_good.then_some(()).ok_or(PageError::TextTooLong)
}

fn check_paper(paper: Option<&str>) -> Result<(), PageError> {
    let is_known = paper.is_none_or(|paper| PAPERS.contains(&paper));
    is_known.then_some(()).ok_or(PageError::UnknownPaper)
}

fn check_first_language(language: &str) -> Result<(), PageError> {
    let is_known = language == NO_LANGUAGE || LANGUAGES.contains(&language);
    is_known.then_some(()).ok_or(PageError::UnknownLanguage)
}

/// The form of a word that is stored and from which its ID is made: composed characters (NFC), `'` for a typographic
/// apostrophe, no soft hyphen, zero-width space or space around it, the letter case as typed. `None` when it is not one word.
pub fn normal_word(word: &str) -> Option<String> {
    // Both come along with copied text and would make a second entry that looks the same.
    let word = word.replace(['\u{AD}', '\u{200B}'], "");
    let word = word.trim().replace(['\u{2019}', '\u{02BC}'], "'");
    let word = icu_normalizer::ComposingNormalizerBorrowed::new_nfc().normalize(&word);
    let is_word = !word.is_empty()
        && word.chars().count() <= MAX_WORD
        && !word.contains(|c: char| c.is_whitespace() || c.is_control());
    is_word.then(|| word.into_owned())
}

/// The same word added on two devices is one record.
pub fn word_id(normal_word: &str, language: &str) -> Uuid {
    derived_uuid(&format!(
        "tabula.dictionaryWord.v1|{language}|{normal_word}"
    ))
}

const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// A text that sorts between two others, by bytes. It never ends in the lowest digit, so there is always room before it.
/// Keys that are out of order or not ours are treated as far as their characters allow.
pub(crate) fn key_between(low: Option<&str>, high: Option<&str>) -> String {
    let digit = |key: Option<&str>, at: usize| {
        let byte = key.and_then(|key| key.as_bytes().get(at))?;
        DIGITS.iter().position(|digit| digit == byte)
    };
    let mut high = high.filter(|high| low.is_none_or(|low| low < *high));
    let mut key = String::new();
    for at in 0.. {
        // Nothing fits below a key that goes on with the lowest digit only. It is not one of ours.
        high = high.filter(|high| at < high.len());
        let from = digit(low, at).unwrap_or(0);
        let to = match high {
            Some(_) => digit(high, at).unwrap_or(0),
            None => DIGITS.len(),
        };
        if to > from + 1 {
            // At the end of a list only a small step, so that keys stay short there.
            let is_end = high.is_none() && low.is_some_and(|low| at < low.len());
            let next = if is_end { from + 1 } else { (from + to) / 2 };
            key.push(char::from(DIGITS[next]));
            break;
        }
        // No room at this digit: take the lower one and look behind it.
        key.push(char::from(DIGITS[from]));
        if to > from {
            high = None;
        }
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_leave_room_everywhere() {
        let first = key_between(None, None);
        let mut last = first.clone();
        for _ in 0..500 {
            let next = key_between(Some(&last), None);
            assert!(next > last, "{last} {next}");
            last = next;
        }
        assert!(last.len() < 40, "{last}");
        let mut front = first.clone();
        for _ in 0..200 {
            let next = key_between(None, Some(&front));
            assert!(next < front, "{next} {front}");
            front = next;
        }
        // Always in the same gap, from both sides.
        let (mut low, mut high) = (first.clone(), key_between(Some(&first), None));
        for turn in 0..200 {
            let next = key_between(Some(&low), Some(&high));
            assert!(low < next && next < high, "{low} {next} {high}");
            *(if turn % 2 == 0 { &mut low } else { &mut high }) = next;
        }
        // Equal or foreign keys give something, not a panic or an endless loop.
        for (low, high) in [("i", "i"), ("z", "a"), ("Ž", "ž"), ("", ""), ("a", "a0")] {
            assert!(!key_between(Some(low), Some(high)).is_empty());
        }
    }

    /// With the check values of DATA_MODEL §3.5a.
    #[test]
    fn one_word_is_one_record_however_it_was_typed() {
        for (typed, language, id) in [
            (
                " fy\u{AD}zika\u{301}rka\u{200B} ",
                "sk",
                "21925887-DCD3-8071-AC56-98427620EE5A",
            ),
            (
                "l\u{2019}Arlen",
                "fr",
                "E7033A02-AA26-861A-BF07-2F8BA0CFC307",
            ),
        ] {
            let word = normal_word(typed).unwrap();
            assert_eq!(word_id(&word, language).to_string(), id);
        }
        assert_ne!(word_id("Eva", "sk"), word_id("eva", "sk"));
        assert_ne!(word_id("Eva", "sk"), word_id("Eva", "cs"));
        for bad in ["", "  ", "two words", "a\nb", &"x".repeat(41)] {
            assert_eq!(normal_word(bad), None, "{bad:?}");
        }
    }
}
