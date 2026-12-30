// SPDX-License-Identifier: MIT OR Apache-2.0
//! The database document: all records of a user in one JSON object.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::hash::Hash;

use super::*;
use crate::json::codec::take;
use crate::json::{DecodeError, Json, JsonCodec, MAX_VALUES, Object};

/// Every record of a user, as the mobile apps store it and as backups contain it.
#[derive(Clone, Debug, PartialEq)]
pub struct Database {
    pub schema_version: i64,
    pub settings: AppSettings,
    pub timetables: Vec<Timetable>,
    pub subjects: Vec<Subject>,
    pub bell_schedules: Vec<BellSchedule>,
    pub lessons: Vec<Lesson>,
    pub terms: Vec<Term>,
    pub breaks: Vec<CalendarBreak>,
    pub overrides: Vec<ScheduleOverride>,
    pub tasks: Vec<TaskItem>,
    pub exams: Vec<Exam>,
    pub reminder_rules: Vec<ReminderRule>,
    pub absences: Vec<Absence>,
    pub grades: Vec<Grade>,
    /// Root keys this version does not know, for example whole arrays of newer record types.
    pub extra: Object,
}

/// Calls the macro `$action` with the names of the record arrays of [`Database`].
macro_rules! with_collections {
    ($action:ident) => {
        $action!(
            timetables,
            subjects,
            bell_schedules,
            lessons,
            terms,
            breaks,
            overrides,
            tasks,
            exams,
            reminder_rules,
            absences,
            grades
        )
    };
}
pub(crate) use with_collections;

impl Database {
    /// The schema version this crate writes.
    pub const SCHEMA_VERSION: i64 = 1;

    /// A database without records.
    pub fn new(settings: AppSettings) -> Self {
        macro_rules! empty {
            ($($field:ident),*) => {
                Database { schema_version: Self::SCHEMA_VERSION, settings, extra: Object::new(), $($field: Vec::new()),* }
            };
        }
        with_collections!(empty)
    }

    /// Reads untrusted bytes of exactly [`Database::SCHEMA_VERSION`]. A newer version is recognised even when its
    /// shape is not.
    pub fn open(bytes: &[u8]) -> Result<Self, OpenError> {
        Self::open_limited(bytes, MAX_VALUES)
    }

    /// [`Database::open`] with another limit for the number of values, on a phone
    /// [`MAX_VALUES_PHONE`](crate::json::MAX_VALUES_PHONE).
    pub fn open_limited(bytes: &[u8], max_values: usize) -> Result<Self, OpenError> {
        let mut json = Json::parse_limited(bytes, max_values)?;
        match take(&json, "schemaVersion")? {
            Self::SCHEMA_VERSION => {}
            version if version > Self::SCHEMA_VERSION => return Err(OpenError::Newer(version)),
            version => return Err(OpenError::UnknownVersion(version)),
        }
        // Moved, not copied: unknown arrays can be most of a file.
        let extra = match &mut json {
            Json::Object(root) => root.split_off(|key| !Self::is_root_key(key)),
            _ => Object::new(),
        };
        Ok(Self::from_known(&json, extra)?)
    }

    /// Canonical JSON text.
    pub fn encode(&self) -> String {
        self.to_json().to_canonical()
    }

    /// Indented JSON text, as inside backups.
    pub fn encode_pretty(&self) -> String {
        self.to_json().to_pretty()
    }

    pub(crate) fn is_root_key(key: &str) -> bool {
        key == "schemaVersion" || EntityType::from_root_key(key).is_some()
    }

    /// The newest timestamp in the data, including record arrays this version does not know. A clock must be ahead
    /// of it before it stamps anything.
    pub fn latest_timestamp(&self) -> Hlc {
        let mut latest = self.settings.meta.latest();
        macro_rules! records {
            ($($field:ident),*) => { $(for record in &self.$field { latest = latest.max(record.meta.latest()); })* };
        }
        with_collections!(records);
        for task in &self.tasks {
            for child in &task.subtasks {
                latest = latest.max(child.meta.latest());
            }
            for child in &task.attachments {
                latest = latest.max(child.meta.latest());
            }
        }
        for value in self.extra.values() {
            let Json::Array(items) = value else { continue };
            for item in items {
                if let Json::Object(record) = item
                    && let Ok(meta) = EntityMeta::of_record(record)
                {
                    latest = latest.max(meta.latest());
                }
            }
        }
        latest
    }

    /// The timetable to show: the one in the settings, else the first by `sort_index`, name and ID. Archived and deleted
    /// ones do not count, also when the settings name them. `None` when there is no other.
    pub fn active_timetable(&self) -> Option<&Timetable> {
        let in_use = |item: &&Timetable| !item.is_deleted() && item.archived_at.is_none();
        let timetables = || self.timetables.iter().filter(in_use);
        let chosen = self.settings.active_timetable_id;
        let first = || timetables().min_by_key(|item| (item.sort_index, &item.name, item.id));
        timetables()
            .find(|item| Some(item.id) == chosen)
            .or_else(first)
    }

    /// The timetables that are put away. Their tasks and exams belong to earlier years: not to Today, not to lists of
    /// what comes next, and not to reminders.
    pub fn archived_timetables(&self) -> BTreeSet<Id<Timetable>> {
        let timetables = self.timetables.iter();
        timetables
            .filter(|timetable| timetable.archived_at.is_some())
            .map(|timetable| timetable.id)
            .collect()
    }

    /// Every record with its root key: settings, the record types of this crate, then the records in unknown root
    /// arrays. Unknown root values that are not records stay in [`Database::extra`].
    pub fn records(&self) -> impl Iterator<Item = (&str, Object)> {
        fn rows<E: Entity>(records: &[E]) -> impl Iterator<Item = (&str, Object)> {
            records
                .iter()
                .map(|record| (E::TYPE.root_key(), record.to_object()))
        }
        let unknown = self
            .extra
            .iter()
            .filter(|(_, value)| is_record_array(value))
            .flat_map(|(key, value)| {
                let Json::Array(items) = value else {
                    return Vec::new();
                };
                let records = items.iter().filter_map(|item| item.object().ok());
                records
                    .map(|record| (key.as_str(), record.clone()))
                    .collect()
            });
        macro_rules! chained {
            ($($field:ident),*) => { rows(std::slice::from_ref(&self.settings))$(.chain(rows(&self.$field)))*.chain(unknown) };
        }
        with_collections!(chained)
    }

    /// Puts one record under its root key, in place of the one with the same ID. Of a type this crate does not know
    /// only `id` and `meta` are checked. Looks at all records of the type: use [`Database::insert_all`] for many.
    pub fn insert(&mut self, root_key: &str, record: Object) -> Result<(), DecodeError> {
        self.insert_all([(root_key, record)])
    }

    /// [`Database::insert`] for many records in one pass, in time proportional to the old and new records. Of new
    /// records with the same ID the last one stays. On an error nothing is changed.
    pub fn insert_all<'k>(
        &mut self,
        records: impl IntoIterator<Item = (&'k str, Object)>,
    ) -> Result<(), DecodeError> {
        fn read<E: Entity>(records: Option<Vec<Object>>) -> Result<Vec<E>, DecodeError> {
            let records = records.unwrap_or_default().into_iter();
            records
                .map(|record| E::from_json(&Json::Object(record)))
                .collect()
        }
        let mut by_key: BTreeMap<&str, Vec<Object>> = BTreeMap::new();
        for (root_key, record) in records {
            by_key.entry(root_key).or_default().push(record);
        }
        // Everything that can fail comes before the first change.
        let settings: Vec<AppSettings> = read(by_key.remove(EntityType::Settings.root_key()))?;
        let mut new = Database::new(self.settings.clone());
        macro_rules! read_known {
            ($($field:ident),*) => {
                $(new.$field = read(by_key.remove(root_key_of(&self.$field)))?;)*
            };
        }
        with_collections!(read_known);
        for (root_key, records) in &by_key {
            let is_array = matches!(self.extra.get(root_key), None | Some(Json::Array(_)));
            if *root_key == "schemaVersion" || !is_array {
                return Err(DecodeError::invalid("not a record array").at(root_key));
            }
            for record in records {
                record_id(record)?;
                EntityMeta::of_record(record)?;
            }
        }

        macro_rules! place_known {
            ($($field:ident),*) => {
                $(place(&mut self.$field, new.$field, Record::id, |record, id| record.id() == *id);)*
            };
        }
        with_collections!(place_known);
        if let Some(last) = settings.into_iter().next_back() {
            self.settings = last;
        }
        for (root_key, records) in by_key {
            if !self.extra.contains_key(root_key) {
                let empty = Json::Array(Vec::new());
                self.extra.insert(root_key.to_owned(), empty);
            }
            if let Some(Json::Array(items)) = self.extra.get_mut(root_key) {
                let records = records.into_iter().map(Json::Object).collect();
                let id = |item: &Json| item.get("id").and_then(Json::as_str).map(str::to_owned);
                place(items, records, id, |item, id| {
                    item.get("id").and_then(Json::as_str) == id.as_deref()
                });
            }
        }
        Ok(())
    }

    /// Reads the known root keys of `json`.
    fn from_known(json: &Json, extra: Object) -> Result<Self, DecodeError> {
        fn read<E: Entity>(json: &Json) -> Result<Vec<E>, DecodeError> {
            Ok(take::<Option<Vec<E>>>(json, E::TYPE.root_key())?.unwrap_or_default())
        }
        macro_rules! records {
            ($($field:ident),*) => {
                Database {
                    schema_version: take(json, "schemaVersion")?,
                    settings: take(json, "settings")?,
                    $($field: read(json)?,)*
                    extra,
                }
            };
        }
        Ok(with_collections!(records))
    }
}

fn root_key_of<E: Entity>(_: &[E]) -> &'static str {
    E::TYPE.root_key()
}

/// Replaces the first item with the same ID, or appends.
fn place<T, K: Eq + Hash>(
    items: &mut Vec<T>,
    new: Vec<T>,
    id: impl Fn(&T) -> K,
    has_id: impl Fn(&T, &K) -> bool,
) {
    let mut positions = HashMap::new();
    // One record is not worth an index of all others.
    if let [item] = new.as_slice() {
        let id = id(item);
        if let Some(position) = items.iter().position(|old| has_id(old, &id)) {
            positions.insert(id, position);
        }
    } else if !new.is_empty() {
        for (position, item) in items.iter().enumerate() {
            positions.entry(id(item)).or_insert(position);
        }
    }
    for item in new {
        let position = *positions.entry(id(&item)).or_insert(items.len());
        match items.get_mut(position) {
            Some(old) => *old = item,
            None => items.push(item),
        }
    }
}

/// The ID of a record in JSON form.
pub(crate) fn record_id(record: &Object) -> Result<&str, DecodeError> {
    let id = record.get("id").and_then(Json::as_str);
    id.ok_or_else(|| DecodeError::invalid("missing").at("id"))
}

/// Whether this is an array of values with an ID and valid metadata. True for an empty array.
pub(crate) fn is_record_array(value: &Json) -> bool {
    let is_record = |item: &Json| {
        item.object()
            .is_ok_and(|record| record_id(record).is_ok() && EntityMeta::of_record(record).is_ok())
    };
    matches!(value, Json::Array(items) if items.iter().all(is_record))
}

impl JsonCodec for Database {
    fn to_json(&self) -> Json {
        fn write<E: Entity>(object: &mut Object, records: &Vec<E>) {
            // These two came later; an empty array would change the bytes of files without them.
            if records.is_empty() && matches!(E::TYPE, EntityType::Absence | EntityType::Grade) {
                object.remove(E::TYPE.root_key());
            } else {
                object.insert(E::TYPE.root_key().to_owned(), records.to_json());
            }
        }
        let mut object = self.extra.clone();
        object.insert("schemaVersion".to_owned(), Json::Int(self.schema_version));
        object.insert("settings".to_owned(), self.settings.to_json());
        macro_rules! records {
            ($($field:ident),*) => { $(write(&mut object, &self.$field);)* };
        }
        with_collections!(records);
        Json::Object(object)
    }

    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        let extra = json.object()?.filtered(|key| !Self::is_root_key(key));
        Self::from_known(json, extra)
    }
}

/// Why a database cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenError {
    /// Written by a newer app version. Never overwrite it.
    Newer(i64),
    /// Older than version 1, which never existed.
    UnknownVersion(i64),
    Decode(DecodeError),
}

impl From<DecodeError> for OpenError {
    fn from(error: DecodeError) -> Self {
        OpenError::Decode(error)
    }
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpenError::Newer(version) => write!(f, "schema version {version} needs a newer app"),
            OpenError::UnknownVersion(version) => write!(f, "unknown schema version {version}"),
            OpenError::Decode(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for OpenError {}
