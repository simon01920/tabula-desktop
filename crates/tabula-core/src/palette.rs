// SPDX-License-Identifier: MIT OR Apache-2.0
//! The colours that new subjects get.

use crate::model::{Color, TextValue};

/// The "classic" palette of the mobile apps, in its order.
const COLORS: [(&str, u32); 12] = [
    ("red", 0xE53935),
    ("orange", 0xFB8C00),
    ("yellow", 0xFDD835),
    ("green", 0x43A047),
    ("teal", 0x00897B),
    ("cyan", 0x00ACC1),
    ("blue", 0x1E88E5),
    ("indigo", 0x3949AB),
    ("purple", 0x8E24AA),
    ("pink", 0xD81B60),
    ("brown", 0x6D4C41),
    ("gray", 0x757575),
];

/// The colour of this place, over and over again, and the key of its name.
pub fn classic(place: i64) -> (Color, TextValue) {
    let (key, rgb) = COLORS[place.rem_euclid(COLORS.len() as i64) as usize];
    let [_, red, green, blue] = rgb.to_be_bytes();
    let color = Color {
        red,
        green,
        blue,
        alpha: 255,
    };
    let value = format!("palette.classic.color.{key}");
    (color, TextValue::Key { value })
}
