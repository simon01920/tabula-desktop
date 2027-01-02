// SPDX-License-Identifier: MIT OR Apache-2.0
//! How typed values become JSON trees and back. The macros write the coding of the model types, so a field's Rust
//! name, JSON key and type stand in one place.

use std::collections::{BTreeMap, BTreeSet};

use super::{DecodeError, Json, Object};

/// A value with a JSON form.
pub trait JsonCodec: Sized {
    fn to_json(&self) -> Json;
    fn from_json(json: &Json) -> Result<Self, DecodeError>;

    /// The form as an object member; `None` leaves the key out.
    #[doc(hidden)]
    fn to_member(&self) -> Option<Json> {
        Some(self.to_json())
    }

    #[doc(hidden)]
    fn from_member(member: Option<&Json>) -> Result<Self, DecodeError> {
        member.map_or_else(|| Err(DecodeError::invalid("missing")), Self::from_json)
    }

    /// Records are written in a fixed order; other arrays keep theirs.
    #[doc(hidden)]
    fn sort_for_encoding(_items: &mut [&Self]) {}
}

/// Reads the member `key` of `json`.
#[doc(hidden)]
pub fn take<T: JsonCodec>(json: &Json, key: &str) -> Result<T, DecodeError> {
    T::from_member(json.get(key)).map_err(|error| error.at(key))
}

/// Writes `value` as the member `key`; an absent value removes the key.
#[doc(hidden)]
pub fn put(object: &mut Object, key: &str, value: &impl JsonCodec) {
    match value.to_member() {
        Some(json) => object.insert(key.to_owned(), json),
        None => object.remove(key),
    };
}

impl<T: JsonCodec> JsonCodec for Option<T> {
    fn to_json(&self) -> Json {
        self.to_member().unwrap_or(Json::Null)
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        Self::from_member(Some(json))
    }
    fn to_member(&self) -> Option<Json> {
        self.as_ref().map(T::to_json)
    }
    fn from_member(member: Option<&Json>) -> Result<Self, DecodeError> {
        match member {
            None | Some(Json::Null) => Ok(None),
            Some(json) => T::from_json(json).map(Some),
        }
    }
}

impl JsonCodec for bool {
    fn to_json(&self) -> Json {
        Json::Bool(*self)
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        match json {
            Json::Bool(flag) => Ok(*flag),
            other => Err(DecodeError::expected("a boolean", other)),
        }
    }
}

impl JsonCodec for i64 {
    fn to_json(&self) -> Json {
        Json::Int(*self)
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        match json {
            Json::Int(number) => Ok(*number),
            Json::Number(number) => number
                .as_i64()
                .ok_or_else(|| DecodeError::expected("an integer", json)),
            other => Err(DecodeError::expected("an integer", other)),
        }
    }
}

impl JsonCodec for String {
    fn to_json(&self) -> Json {
        Json::String(self.clone())
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        json.as_str()
            .map(str::to_owned)
            .ok_or_else(|| DecodeError::expected("a string", json))
    }
}

impl<T: JsonCodec> JsonCodec for Vec<T> {
    fn to_json(&self) -> Json {
        let mut items: Vec<&T> = self.iter().collect();
        T::sort_for_encoding(&mut items);
        Json::Array(items.into_iter().map(T::to_json).collect())
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        let Json::Array(items) = json else {
            return Err(DecodeError::expected("an array", json));
        };
        let item =
            |(index, item)| T::from_json(item).map_err(|error| error.at(&format!("[{index}]")));
        items.iter().enumerate().map(item).collect()
    }
}

impl<T: JsonCodec + Ord> JsonCodec for BTreeSet<T> {
    fn to_json(&self) -> Json {
        Json::Array(self.iter().map(T::to_json).collect())
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        Vec::from_json(json).map(BTreeSet::from_iter)
    }
}

impl<T: JsonCodec> JsonCodec for BTreeMap<String, T> {
    fn to_json(&self) -> Json {
        Json::Object(
            self.iter()
                .map(|(key, value)| (key.clone(), value.to_json()))
                .collect(),
        )
    }
    fn from_json(json: &Json) -> Result<Self, DecodeError> {
        let member = |(key, value): (&String, _)| match T::from_json(value) {
            Ok(value) => Ok((key.clone(), value)),
            Err(error) => Err(error.at(key)),
        };
        json.object()?.iter().map(member).collect()
    }
}

/// Reads one member, with or without a default for an absent one.
#[doc(hidden)]
#[macro_export]
macro_rules! read_member {
    ($json:ident, $key:literal) => {
        $crate::json::take($json, $key)?
    };
    ($json:ident, $key:literal, $default:expr) => {
        $crate::json::take::<Option<_>>($json, $key)?.unwrap_or_else(|| $default)
    };
}

/// A value object. Unknown keys inside it are dropped, as on mobile. Exported for `tabula-school`, whose types have the
/// same coding.
#[doc(hidden)]
#[macro_export]
macro_rules! value_object {
    ($(#[$meta:meta])* $name:ident {
        $($(#[$field_meta:meta])* $field:ident: $type:ty = $key:literal $(or $default:expr)?),* $(,)?
    }) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name { $($(#[$field_meta])* pub $field: $type),* }

        impl $crate::json::JsonCodec for $name {
            fn to_json(&self) -> $crate::json::Json {
                let mut object = $crate::json::Object::new();
                $($crate::json::put(&mut object, $key, &self.$field);)*
                $crate::json::Json::Object(object)
            }
            fn from_json(json: &$crate::json::Json) -> Result<Self, $crate::json::DecodeError> {
                json.object()?;
                Ok(Self { $($field: $crate::read_member!(json, $key $(, $default)?)),* })
            }
        }
    };
}

/// A union written as an object with a `kind`. With `unknown` it is open: anything of another kind is kept as is.
/// Without it, another kind is an error. A known kind with a wrong payload is always an error.
macro_rules! tagged_union {
    ($(#[$meta:meta])* $name:ident {
        $($(#[$variant_meta:meta])* $variant:ident $({
            $($field:ident: $type:ty = $key:literal $(or $default:expr)?),* $(,)?
        })? = $kind:literal),* $(,)?
    } $(unknown $unknown:ident)?) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq)]
        pub enum $name {
            $($(#[$variant_meta])* $variant $({ $($field: $type),* })?,)*
            $(/// A kind of a newer app version, kept unchanged.
            $unknown(Json),)?
        }

        impl JsonCodec for $name {
            fn to_json(&self) -> Json {
                match self {
                    $(Self::$variant $({ $($field),* })? => {
                        let mut object = Object::from([("kind".to_owned(), Json::from($kind))]);
                        $($(put(&mut object, $key, $field);)*)?
                        // `mut` is needed only by variants with a payload.
                        let _ = &mut object;
                        Json::Object(object)
                    })*
                    $(Self::$unknown(json) => json.clone(),)?
                }
            }
            fn from_json(json: &Json) -> Result<Self, DecodeError> {
                match json.get("kind").and_then(Json::as_str) {
                    $(Some($kind) => Ok(Self::$variant $({
                        $($field: read_member!(json, $key $(, $default)?)),*
                    })?),)*
                    _ => tagged_union!(@other json $($unknown)?),
                }
            }
        }
    };
    (@other $json:ident $unknown:ident) => { Ok(Self::$unknown($json.clone())) };
    (@other $json:ident) => { Err(DecodeError::invalid("unknown kind").at("kind")) };
}

pub(crate) use {read_member, tagged_union, value_object};
