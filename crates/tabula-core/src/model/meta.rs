// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hybrid logical timestamps and the sync metadata of every record.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use super::time::{digits, text_codec};
use crate::json::codec::{put, take};
use crate::json::{DecodeError, Json, JsonCodec, Object};

/// A hybrid logical timestamp. Orders by milliseconds, then counter, then node; its text of 43 characters
/// (`001791273600000-0000000003-00000000cafebabe`) sorts the same way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hlc {
    millis: u64,
    counter: u32,
    node: u64,
}

impl Hlc {
    pub const ZERO: Hlc = Hlc {
        millis: 0,
        counter: 0,
        node: 0,
    };
    /// The largest number of milliseconds the text can hold.
    pub const MAX_MILLIS: u64 = 999_999_999_999_999;

    /// `None` when `millis` exceeds [`Hlc::MAX_MILLIS`].
    pub fn new(millis: u64, counter: u32, node: u64) -> Option<Self> {
        (millis <= Self::MAX_MILLIS).then_some(Hlc {
            millis,
            counter,
            node,
        })
    }

    pub const fn millis(self) -> u64 {
        self.millis
    }
    pub const fn counter(self) -> u32 {
        self.counter
    }
    pub const fn node(self) -> u64 {
        self.node
    }
}

impl fmt::Display for Hlc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:015}-{:010}-{:016x}",
            self.millis, self.counter, self.node
        )
    }
}

impl FromStr for Hlc {
    type Err = DecodeError;
    fn from_str(text: &str) -> Result<Self, DecodeError> {
        let parse = |bytes: &[u8]| {
            if bytes.len() != 43 || bytes[15] != b'-' || bytes[26] != b'-' {
                return None;
            }
            let node = bytes[27..].iter().try_fold(0u64, |node, byte| match byte {
                b'0'..=b'9' | b'a'..=b'f' => {
                    Some(node << 4 | u64::from(char::from(*byte).to_digit(16)?))
                }
                _ => None,
            })?;
            Hlc::new(
                digits(&bytes[..15])?,
                digits(&bytes[16..26])?.try_into().ok()?,
                node,
            )
        };
        parse(text.as_bytes()).ok_or_else(|| DecodeError::invalid("not a hybrid logical timestamp"))
    }
}
text_codec!(Hlc);

/// Sync metadata of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityMeta {
    /// Creation, and the clock of every field without an entry in `field_clocks`.
    pub created_at: Hlc,
    /// The latest write, delete or restore. Decides between deleted and live.
    pub updated_at: Hlc,
    /// A deleted record stays in the data as a tombstone; readers skip it.
    pub is_deleted: bool,
    /// Clocks of the fields written after creation, by JSON key.
    pub field_clocks: BTreeMap<String, Hlc>,
}

impl EntityMeta {
    /// Metadata of a live record created at `time`.
    pub fn created(time: Hlc) -> Self {
        EntityMeta {
            created_at: time,
            updated_at: time,
            is_deleted: false,
            field_clocks: BTreeMap::new(),
        }
    }

    /// The clock that decides the field with this JSON key.
    pub fn clock(&self, key: &str) -> Hlc {
        self.field_clocks
            .get(key)
            .copied()
            .unwrap_or(self.created_at)
    }

    /// The newest timestamp in here.
    pub fn latest(&self) -> Hlc {
        self.field_clocks
            .values()
            .copied()
            .fold(self.created_at.max(self.updated_at), Hlc::max)
    }

    /// Drops the entries that only repeat `created_at`.
    pub(crate) fn canonical(mut self) -> Self {
        self.field_clocks
            .retain(|_, clock| *clock != self.created_at);
        self
    }

    /// Reads the `meta` of a raw record, where `isDeleted` and `fieldClocks` may be absent.
    pub(crate) fn of_record(record: &Object) -> Result<Self, DecodeError> {
        let meta = record
            .get("meta")
            .ok_or_else(|| DecodeError::invalid("missing").at("meta"))?;
        Self::lenient(meta).map_err(|error| error.at("meta"))
    }

    fn lenient(json: &Json) -> Result<Self, DecodeError> {
        json.object()?;
        let field_clocks = match json.get("fieldClocks") {
            Some(clocks @ Json::Object(_)) => {
                BTreeMap::from_json(clocks).map_err(|error| error.at("fieldClocks"))?
            }
            _ => BTreeMap::new(),
        };
        let is_deleted = json.get("isDeleted").map_or(Ok(false), bool::from_json);
        Ok(EntityMeta {
            created_at: take(json, "createdAt")?,
            updated_at: take(json, "updatedAt")?,
            is_deleted: is_deleted.map_err(|error| error.at("isDeleted"))?,
            field_clocks,
        })
    }
}

impl JsonCodec for EntityMeta {
    fn to_json(&self) -> Json {
        let mut object = Object::new();
        put(&mut object, "createdAt", &self.created_at);
        put(&mut object, "fieldClocks", &self.field_clocks);
        put(&mut object, "isDeleted", &self.is_deleted);
        put(&mut object, "updatedAt", &self.updated_at);
        Json::Object(object)
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        take::<bool>(json, "isDeleted")?;
        take::<BTreeMap<String, Hlc>>(json, "fieldClocks")?;
        Self::lenient(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_form_round_trips_and_is_strict() {
        for text in [
            "001791273600000-0000000003-00000000cafebabe",
            "999999999999999-4294967295-ffffffffffffffff",
        ] {
            assert_eq!(text.parse::<Hlc>().unwrap().to_string(), text);
        }
        assert_eq!(
            Hlc::ZERO.to_string(),
            "000000000000000-0000000000-0000000000000000"
        );
        for bad in [
            "",
            "001791273600000-0000000003-00000000CAFEBABE",
            "001791273600000_0000000003-00000000cafebabe",
            "001791273600000-4294967296-00000000cafebabe",
            "00179127360000a-0000000003-00000000cafebabe",
            "001791273600000-0000000003-cafebabe",
            "+01791273600000-0000000003-00000000cafebabe",
        ] {
            assert!(bad.parse::<Hlc>().is_err(), "{bad}");
        }
        assert_eq!(Hlc::new(Hlc::MAX_MILLIS + 1, 0, 0), None);
    }
}
