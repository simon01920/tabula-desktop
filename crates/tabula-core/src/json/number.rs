// SPDX-License-Identifier: MIT OR Apache-2.0
//! Numbers that are not plain integers.

/// From here on mobile does not read a number with a fraction or exponent as an integer.
const INTEGER_LIMIT: f64 = 9.2e18;

/// A JSON number in the text it was written with, so that a field of a newer app version is never rounded.
/// Compared by text: `1.5` and `1.50` differ. Only the parser makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Number(Box<str>);

impl Number {
    /// `text` must be a JSON number. `None` when it is too large for a double, which mobile refuses.
    pub(super) fn new(text: &str) -> Option<Self> {
        let is_finite = text.parse::<f64>().is_ok_and(f64::is_finite);
        is_finite.then(|| Number(text.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The nearest double.
    pub fn as_f64(&self) -> f64 {
        self.0.parse().unwrap_or(f64::NAN)
    }

    /// The integer this stands for, as mobile reads `5.0` and `5e0` in integer fields.
    pub fn as_i64(&self) -> Option<i64> {
        let whole = self
            .0
            .split_once('.')
            .filter(|(_, fraction)| fraction.bytes().all(|byte| byte == b'0'));
        if let Some(integer) = whole.and_then(|(whole, _)| whole.parse().ok()) {
            return Some(integer);
        }
        let double = self.as_f64();
        (double.fract() == 0.0 && double.abs() < INTEGER_LIMIT).then_some(double as i64)
    }
}
