// SPDX-License-Identifier: AGPL-3.0-only
#![doc = include_str!("../README.md")]

mod menu;
mod system;

pub use system::{dialog, filter_menus, pdf};

/// In millimetres, upright, with the same margin on every side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paper {
    width: f64,
    height: f64,
    margin: f64,
}

impl Paper {
    /// `None` for what cannot be a sheet: the numbers come from the page.
    pub fn new(width: f64, height: f64, margin: f64) -> Option<Self> {
        let is_side = |side| (100.0..=500.0).contains(&side);
        (is_side(width) && is_side(height) && (0.0..=40.0).contains(&margin)).then_some(Paper {
            width,
            height,
            margin,
        })
    }

    /// Width, height and margin. `unit`: how many make an inch.
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
    fn sides(self, unit: f64) -> [f64; 3] {
        [self.width, self.height, self.margin].map(|side| side / 25.4 * unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_sheet_is_paper() {
        // In hundredths of an inch.
        let sides = |width, height, margin| {
            Paper::new(width, height, margin).map(|paper| paper.sides(100.0).map(f64::round))
        };
        assert_eq!(sides(210.0, 297.0, 20.0), Some([827.0, 1169.0, 79.0]));
        assert_eq!(sides(215.9, 279.4, 25.4), Some([850.0, 1100.0, 100.0]));
        for [width, height, margin] in [
            [0.0, 297.0, 20.0],
            [210.0, 1e9, 20.0],
            [210.0, f64::NAN, 20.0],
            [f64::INFINITY, 297.0, 20.0],
            [210.0, 297.0, -1.0],
            [210.0, 297.0, 105.0],
        ] {
            assert_eq!(Paper::new(width, height, margin), None);
        }
    }
}
