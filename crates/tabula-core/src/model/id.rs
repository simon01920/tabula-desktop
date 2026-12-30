// SPDX-License-Identifier: MIT OR Apache-2.0
//! Identifiers. The name strings and occurrence forms here are frozen: another form would duplicate records that
//! two devices create independently.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::str::FromStr;

use sha2::{Digest, Sha256};

use super::{
    Absence, AppSettings, Exam, Lesson, LocalDate, LocalTime, ScheduleOverride, Subtask, TaskItem,
};
use crate::json::{DecodeError, Json, JsonCodec};

/// A UUID, written in uppercase. Order = byte order = order of the text.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Uuid([u8; 16]);

impl Uuid {
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Uuid(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }

    /// A version 4 UUID from 16 random bytes of the caller.
    pub const fn from_random(bytes: [u8; 16]) -> Self {
        Self::with_version(bytes, 0x40)
    }

    /// A version 8 UUID: the caller says what the bytes mean.
    pub(crate) const fn custom(bytes: [u8; 16]) -> Self {
        Self::with_version(bytes, 0x80)
    }

    const fn with_version(mut bytes: [u8; 16], version: u8) -> Self {
        bytes[6] = bytes[6] & 0x0F | version;
        bytes[8] = bytes[8] & 0x3F | 0x80;
        Uuid(bytes)
    }
}

impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, byte) in self.0.iter().enumerate() {
            if matches!(index, 4 | 6 | 8 | 10) {
                f.write_str("-")?;
            }
            write!(f, "{byte:02X}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Uuid {
    type Err = DecodeError;

    /// Accepts the hyphenated form in either case, nothing else.
    fn from_str(text: &str) -> Result<Self, DecodeError> {
        let invalid = || DecodeError::invalid("not a UUID");
        if text.len() != 36 {
            return Err(invalid());
        }
        let mut digits = 0;
        let mut bytes = [0u8; 16];
        for (index, character) in text.char_indices() {
            if matches!(index, 8 | 13 | 18 | 23) {
                if character != '-' {
                    return Err(invalid());
                }
                continue;
            }
            let digit = character.to_digit(16).ok_or_else(invalid)?;
            bytes[digits / 2] = bytes[digits / 2] << 4 | digit as u8;
            digits += 1;
        }
        Ok(Uuid(bytes))
    }
}

/// The identifier of a `T`; IDs of different record types do not mix.
pub struct Id<T>(Uuid, PhantomData<fn() -> T>);

impl<T> Id<T> {
    pub const fn new(uuid: Uuid) -> Self {
        Id(uuid, PhantomData)
    }

    pub const fn uuid(self) -> Uuid {
        self.0
    }
}

// Written out because derives would ask the same traits of `T`.
impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Id<T> {}
impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl<T> Eq for Id<T> {}
impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl<T> Ord for Id<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}
impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
impl<T> fmt::Display for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}
impl<T> FromStr for Id<T> {
    type Err = DecodeError;
    fn from_str(text: &str) -> Result<Self, DecodeError> {
        text.parse().map(Id::new)
    }
}
impl<T> JsonCodec for Id<T> {
    fn to_json(&self) -> Json {
        Json::String(self.to_string())
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        json.as_str()
            .ok_or_else(|| DecodeError::expected("a UUID", json))?
            .parse()
    }
}

/// The settings record has this ID on every device, so settings made independently merge.
pub const SETTINGS_ID: Id<AppSettings> = Id::new(Uuid([
    0x7A, 0xB0, 0x1A, 0x00, 0x5E, 0x77, 0x40, 0x00, 0x80, 0x00, 0, 0, 0, 0, 0, 1,
]));

/// The version 8 UUID of `name`: the first 16 bytes of its SHA-256 with the version and variant bits set.
pub fn derived_uuid(name: &str) -> Uuid {
    let mut bytes = [0; 16];
    bytes.copy_from_slice(&Sha256::digest(name.as_bytes())[..16]);
    Uuid::custom(bytes)
}

/// The task that follows the repeating task `completed`. Insert it only if no task has this ID, live or deleted.
pub fn next_task_id(completed: Id<TaskItem>) -> Id<TaskItem> {
    Id::new(derived_uuid(&format!("tabula.task.next.v1|{completed}")))
}

/// The copy of `subtask` inside the next task `next`.
pub fn next_subtask_id(next: Id<TaskItem>, subtask: Id<Subtask>) -> Id<Subtask> {
    Id::new(derived_uuid(&format!(
        "tabula.subtask.next.v1|{next}|{subtask}"
    )))
}

/// The absence record of `lesson` on `date`.
pub fn absence_id(lesson: Id<Lesson>, date: LocalDate) -> Id<Absence> {
    Id::new(derived_uuid(&format!("tabula.absence.v1|{lesson}|{date}")))
}

/// The revision session of `exam` planned for this slot. `attempt` counts up while a finished session holds the ID.
pub fn study_session_id(
    exam: Id<Exam>,
    date: LocalDate,
    start: LocalTime,
    attempt: u32,
) -> Id<TaskItem> {
    let mut name = format!("tabula.study.v1|{exam}|{date}|{start}");
    if attempt > 0 {
        name.push_str(&format!("|{attempt}"));
    }
    Id::new(derived_uuid(&name))
}

/// One lesson on one date. The text form is frozen, reminder identifiers build on it; the order is that of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OccurrenceId {
    /// A recurring lesson, whatever was changed about it on that date.
    Lesson {
        lesson_id: Id<Lesson>,
        date: LocalDate,
    },
    /// A lesson that exists only through this override.
    Added { override_id: Id<ScheduleOverride> },
}

impl fmt::Display for OccurrenceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OccurrenceId::Lesson { lesson_id, date } => write!(f, "lesson:{lesson_id}:{date}"),
            OccurrenceId::Added { override_id } => write!(f, "override:{override_id}"),
        }
    }
}

/// The text of [`OccurrenceId::Lesson`].
pub fn lesson_occurrence_id(lesson_id: Id<Lesson>, date: LocalDate) -> String {
    OccurrenceId::Lesson { lesson_id, date }.to_string()
}

/// The text of [`OccurrenceId::Added`].
pub fn added_lesson_occurrence_id(override_id: Id<ScheduleOverride>) -> String {
    OccurrenceId::Added { override_id }.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOWER: &str = "0000abcd-0000-4000-8000-00000000000f";

    #[test]
    fn text_form() {
        let id: Id<Lesson> = LOWER.parse().unwrap();
        assert_eq!(id.to_string(), LOWER.to_uppercase());
        assert_eq!(
            SETTINGS_ID.to_string(),
            "7AB01A00-5E77-4000-8000-000000000001"
        );
        assert_eq!(
            Uuid::from_random([0xFF; 16]).to_string(),
            "FFFFFFFF-FFFF-4FFF-BFFF-FFFFFFFFFFFF"
        );
        for bad in [
            "",
            "0000abcd000040008000000000000001",
            "{0000abcd-0000-4000-8000-00000000000f}",
            "0000abcd-0000-4000-8000-00000000000g",
            "0000abcd-0000-4000-80000-0000000000f",
            "0000abcd-0000-4000-8000-0000000000é",
        ] {
            assert!(bad.parse::<Uuid>().is_err(), "{bad}");
        }
    }

    /// Check values of docs/specs/DATA_MODEL.md §3.2.
    #[test]
    fn derived_uuids_match_the_published_check_values() {
        for (name, uuid) in [
            (
                "tabula.pageLink.v1|55555555-5555-4555-8555-555555555555|lesson|44444444-4444-4444-8444-444444444444|2027-01-14",
                "C6DA6754-DBB1-8067-9A58-6CF4F09CBEBA",
            ),
            (
                "tabula.page.daily.v1|2027-01-14",
                "B5E88B72-9894-8C18-8F03-653FB716E7F8",
            ),
            (
                "tabula.examTopic.v1|66666666-6666-4666-8666-666666666666|Quadratic equations",
                "EEDF0F4D-1617-81B2-960E-2109690AC12F",
            ),
        ] {
            assert_eq!(derived_uuid(name).to_string(), uuid);
        }
    }

    #[test]
    fn frozen_names() {
        let upper = LOWER.to_uppercase();
        let date: LocalDate = "2026-10-12".parse().unwrap();
        let start: LocalTime = "08:05".parse().unwrap();
        let named = |name: String| derived_uuid(&name);
        assert_eq!(
            next_task_id(LOWER.parse().unwrap()).uuid(),
            named(format!("tabula.task.next.v1|{upper}"))
        );
        assert_eq!(
            next_subtask_id(LOWER.parse().unwrap(), Id::new(SETTINGS_ID.uuid())).uuid(),
            named(format!(
                "tabula.subtask.next.v1|{upper}|7AB01A00-5E77-4000-8000-000000000001"
            ))
        );
        assert_eq!(
            absence_id(LOWER.parse().unwrap(), date).uuid(),
            named(format!("tabula.absence.v1|{upper}|2026-10-12"))
        );
        let study = format!("tabula.study.v1|{upper}|2026-10-12|08:05");
        assert_eq!(
            study_session_id(LOWER.parse().unwrap(), date, start, 0).uuid(),
            named(study.clone())
        );
        assert_eq!(
            study_session_id(LOWER.parse().unwrap(), date, start, 2).uuid(),
            named(study + "|2")
        );
        assert_eq!(
            lesson_occurrence_id(LOWER.parse().unwrap(), date),
            format!("lesson:{upper}:2026-10-12")
        );
        assert_eq!(
            added_lesson_occurrence_id(LOWER.parse().unwrap()),
            format!("override:{upper}")
        );
    }
}
