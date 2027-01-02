// SPDX-License-Identifier: MIT OR Apache-2.0
//! JSON trees and the canonical byte format.
//!
//! The reader and writer are our own because bytes must match the mobile apps whatever features other crates of
//! the build switch on in a shared JSON library (key order, number form), and because the first of two equal keys
//! wins there. Numbers other than plain integers keep the text they were written with.

pub(crate) mod codec;
mod number;
mod object;
mod parse;
mod write;

use std::fmt;

pub use codec::JsonCodec;
#[doc(hidden)]
pub use codec::{put, take};
pub use number::Number;
pub use object::Object;

/// Deepest nesting of arrays and objects accepted in a whole document.
pub const MAX_NESTING: usize = 64;
/// Deepest nesting accepted in a single record: inside a database it sits two levels deeper.
pub const MAX_RECORD_NESTING: usize = MAX_NESTING - 2;
/// Most values accepted in a document, unless the caller sets another limit. Real data has one value per 15 bytes or
/// more, so the largest backup stays below. For desktops: reading a hostile file at this limit can need about 1 GB of
/// memory (1,008 MB measured, with 4.4 million different keys in 45 MB).
pub const MAX_VALUES: usize = 4_500_000;
/// The limit to pass on iOS and Android, where the system may end an app long before 1 GB. The worst case needs about
/// a quarter of the memory, and the limit is still far above years of school data.
pub const MAX_VALUES_PHONE: usize = 1_000_000;

/// Any JSON value. Integers stay apart from other numbers, so 64-bit values survive a round trip.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    /// Any other number: with a fraction or an exponent, or outside the `i64` range.
    Number(Number),
    String(String),
    Array(Vec<Json>),
    Object(Object),
}

impl Json {
    /// Reads untrusted bytes. Never panics; nesting beyond [`MAX_NESTING`] and more than [`MAX_VALUES`] values are
    /// refused.
    pub fn parse(bytes: &[u8]) -> Result<Json, DecodeError> {
        Self::parse_limited(bytes, MAX_VALUES)
    }

    /// [`Json::parse`] with another limit for the number of values.
    pub fn parse_limited(bytes: &[u8], max_values: usize) -> Result<Json, DecodeError> {
        parse::parse(bytes, MAX_NESTING, max_values)
    }

    pub(crate) fn parse_record(bytes: &[u8], max_values: usize) -> Result<Json, DecodeError> {
        parse::parse(bytes, MAX_RECORD_NESTING, max_values)
    }

    /// The canonical text: sorted keys, no spaces, slashes not escaped.
    pub fn to_canonical(&self) -> String {
        write::write(self, false)
    }

    /// The indented text used inside backups.
    pub fn to_pretty(&self) -> String {
        write::write(self, true)
    }

    /// The member `key` when this is an object.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(members) => members.get(key),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(text) => Some(text),
            _ => None,
        }
    }

    pub fn object(&self) -> Result<&Object, DecodeError> {
        match self {
            Json::Object(members) => Ok(members),
            other => Err(DecodeError::expected("an object", other)),
        }
    }

    fn type_name(&self) -> &'static str {
        match self {
            Json::Null => "null",
            Json::Bool(_) => "a boolean",
            Json::Int(_) => "an integer",
            Json::Number(_) => "a number",
            Json::String(_) => "a string",
            Json::Array(_) => "an array",
            Json::Object(_) => "an object",
        }
    }
}

impl From<&str> for Json {
    fn from(text: &str) -> Self {
        Json::String(text.to_owned())
    }
}

/// Why bytes are not valid Tabula data. Names keys and shapes, never the values found there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Not JSON, or not UTF-8.
    Syntax { offset: usize, reason: &'static str },
    /// Nested deeper than the limit for untrusted input.
    TooDeep,
    /// More values than the limit, normally [`MAX_VALUES`].
    TooManyValues,
    /// JSON of the wrong shape; `path` leads to the value, e.g. `tasks[3].due.date`.
    Invalid { path: String, reason: String },
}

impl DecodeError {
    pub fn invalid(reason: impl Into<String>) -> Self {
        DecodeError::Invalid {
            path: String::new(),
            reason: reason.into(),
        }
    }

    pub fn expected(what: &str, found: &Json) -> Self {
        Self::invalid(format!("expected {what}, found {}", found.type_name()))
    }

    /// The same error seen from the parent of the value at `step` (`key` or `[index]`).
    pub(crate) fn at(self, step: &str) -> Self {
        match self {
            DecodeError::Invalid { path, reason } => {
                let dot = if path.is_empty() || path.starts_with('[') {
                    ""
                } else {
                    "."
                };
                DecodeError::Invalid {
                    path: format!("{step}{dot}{path}"),
                    reason,
                }
            }
            other => other,
        }
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Syntax { offset, reason } => {
                write!(f, "invalid JSON at byte {offset}: {reason}")
            }
            DecodeError::TooDeep => write!(f, "JSON is nested too deeply"),
            DecodeError::TooManyValues => write!(f, "JSON has too many values"),
            DecodeError::Invalid { path, reason } if path.is_empty() => write!(f, "{reason}"),
            DecodeError::Invalid { path, reason } => write!(f, "{path}: {reason}"),
        }
    }
}

impl std::error::Error for DecodeError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn canonical(text: &str) -> String {
        Json::parse(text.as_bytes()).unwrap().to_canonical()
    }

    #[test]
    fn numbers_keep_their_text() {
        for text in [
            "0",
            "-5",
            "9223372036854775807",
            "-9223372036854775808", // plain integers
            "-0",
            "5.0",
            "5e0",
            "1.50",
            "0.00001",
            "1E+5",
            "4.958014810908467e+18",
            "9223372036854775807.0",
            "900719925474099.25",
            "9007199254740993.5",
            "9223372036854775808",
            "123456789012345678901234567890",
        ] {
            assert_eq!(canonical(text), text);
        }
        assert_eq!(
            Json::parse(b"9007199254740993"),
            Ok(Json::Int(9_007_199_254_740_993))
        );
    }

    #[test]
    fn integral_numbers_are_integers_for_known_fields() {
        let read = |text: &str| i64::from_json(&Json::parse(text.as_bytes()).unwrap()).ok();
        for (text, value) in [
            ("5.0", 5),
            ("5e0", 5),
            ("1.2e3", 1200),
            ("-0", 0),
            ("9007199254740993.0", 9_007_199_254_740_993),
        ] {
            assert_eq!(read(text), Some(value), "{text}");
        }
        for text in ["1.5", "1e19", "9223372036854775808", "1e300", "1e-9"] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn too_many_values_are_refused() {
        let zeros = |count: usize| format!("[{}0]", "0,".repeat(count - 1));
        assert!(Json::parse(zeros(MAX_VALUES - 1).as_bytes()).is_ok());
        assert_eq!(
            Json::parse(zeros(MAX_VALUES).as_bytes()),
            Err(DecodeError::TooManyValues)
        );
        assert!(Json::parse_limited(b"[0,{\"a\":0}]", 4).is_ok());
        assert_eq!(
            Json::parse_limited(b"[0,{\"a\":0}]", 3),
            Err(DecodeError::TooManyValues)
        );
    }

    #[test]
    fn strings_and_keys() {
        assert_eq!(
            canonical(r#" {"b":1 , "a":"\u00e9\/\u0001\n\ud83d\ude00"} "#),
            "{\"a\":\"é/\\u0001\\n😀\",\"b\":1}"
        );
        // UTF-8 byte order, not alphabetical order; the first of two equal keys wins.
        assert_eq!(
            canonical(r#"{"é":0,"a":1,"Z":2,"a":3}"#),
            r#"{"Z":2,"a":1,"é":0}"#
        );
        assert_eq!(canonical("\u{FEFF}[]"), "[]");
    }

    #[test]
    fn malformed_text_is_a_syntax_error() {
        for bad in [
            "",
            " ",
            "{",
            "[1,]",
            "{\"a\":1,}",
            "{a:1}",
            "[1 2]",
            "01",
            "-",
            "1.",
            "1e",
            "+1",
            ".5",
            "nul",
            "truex",
            "\"",
            "\"\\x\"",
            "\"\\ud800\"",
            "\"\\udc00\"",
            "\"\\ud800\\u0041\"",
            "\"\\u12",
            "\"\n\"",
            "1e999",
            "[] []",
            "\"\\u+123\"",
            "NaN",
        ] {
            assert!(
                matches!(Json::parse(bad.as_bytes()), Err(DecodeError::Syntax { .. })),
                "{bad:?}"
            );
        }
        assert!(matches!(
            Json::parse(b"\"\xff\""),
            Err(DecodeError::Syntax { .. })
        ));
    }

    #[test]
    fn nesting_limit() {
        let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        assert!(Json::parse(nested(MAX_NESTING).as_bytes()).is_ok());
        assert_eq!(
            Json::parse(nested(MAX_NESTING + 1).as_bytes()),
            Err(DecodeError::TooDeep)
        );
        assert_eq!(
            Json::parse("[{\"a\":".repeat(500_000).as_bytes()),
            Err(DecodeError::TooDeep)
        );
        assert_eq!(
            Json::parse_record(nested(MAX_RECORD_NESTING + 1).as_bytes(), MAX_VALUES),
            Err(DecodeError::TooDeep)
        );
        // Brackets inside strings do not count.
        assert!(Json::parse(format!("\"{}\"", "[".repeat(100)).as_bytes()).is_ok());
    }
}
