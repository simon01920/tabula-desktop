// SPDX-License-Identifier: MIT OR Apache-2.0
//! Numbers a school sends ("1e300", "nan", "0x1p3"). One that no count can be is `None`, and the caller leaves its item
//! out.

/// A plain decimal number with a point, finite; `None` for "nan", "inf", hexadecimal and anything else.
pub fn double(text: &str) -> Option<f64> {
    let is_plain = |byte: u8| byte.is_ascii_digit() || b"+-.eE".contains(&byte);
    let number = text.bytes().all(is_plain).then(|| text.parse().ok())?;
    number.filter(|number: &f64| number.is_finite())
}

/// `value` rounded, ties away from zero; `None` when it does not fit a 32-bit count.
pub fn rounded(value: f64) -> Option<i64> {
    let rounded = value.round();
    // Not a number is in no range.
    (f64::from(i32::MIN)..=f64::from(i32::MAX))
        .contains(&rounded)
        .then_some(rounded as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cases of the Android twin.
    #[test]
    fn numbers_are_read_as_on_mobile() {
        for (text, number) in [
            ("1.", 1.0),
            (".5", 0.5),
            ("1e3", 1000.0),
            ("-1", -1.0),
            ("+1", 1.0),
        ] {
            assert_eq!(double(text), Some(number), "{text}");
        }
        for text in [
            " 1", "1 ", "1e", "", "1d", "1f", "nan", "inf", "1e400", "٣", ".", "0x1p3", "1,5",
        ] {
            assert_eq!(double(text), None, "{text}");
        }
        for (value, number) in [
            (0.5, Some(1)),
            (1.5, Some(2)),
            (2.5, Some(3)),
            (-0.5, Some(-1)),
            (-2.5, Some(-3)),
            (0.49999999999999994, Some(0)),
            (2147483647.4, Some(2147483647)),
            (2147483647.5, None),
            (1e300, None),
            (f64::NAN, None),
        ] {
            assert_eq!(rounded(value), number, "{value}");
        }
    }
}
