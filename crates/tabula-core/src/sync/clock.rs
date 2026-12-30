// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hybrid logical clock of a device.

use crate::model::Hlc;

/// Issues timestamps for one device. Each is greater than every timestamp it issued or received before, even when
/// the system clock jumps back.
///
/// Keep `node` for the life of an installation and resume from the greater of the stored `last` and
/// [`Database::latest_timestamp`](crate::Database::latest_timestamp). At the end of the timestamp range (year 33658,
/// reachable only through a hostile timestamp) the clock stands still instead of failing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HybridLogicalClock {
    node: u64,
    last: Hlc,
}

impl HybridLogicalClock {
    /// `node` is a random number of the caller; `last` is [`Hlc::ZERO`] for a new device.
    pub fn new(node: u64, last: Hlc) -> Self {
        HybridLogicalClock { node, last }
    }

    pub fn node(&self) -> u64 {
        self.node
    }

    /// The latest timestamp issued or received.
    pub fn last(&self) -> Hlc {
        self.last
    }

    /// The timestamp of a local event. `now_ms` is the system time in milliseconds since 1970.
    pub fn tick(&mut self, now_ms: i64) -> Hlc {
        self.advance(self.last, now_ms)
    }

    /// Learns a timestamp of another device and returns one after it.
    pub fn receive(&mut self, remote: Hlc, now_ms: i64) -> Hlc {
        self.advance(self.last.max(remote), now_ms)
    }

    fn advance(&mut self, seen: Hlc, now_ms: i64) -> Hlc {
        let wall = u64::try_from(now_ms).unwrap_or(0).min(Hlc::MAX_MILLIS);
        let (millis, counter) = if wall > seen.millis() {
            (wall, 0)
        } else if let Some(counter) = seen.counter().checked_add(1) {
            (seen.millis(), counter)
        } else if seen.millis() < Hlc::MAX_MILLIS {
            (seen.millis() + 1, 0)
        } else {
            (Hlc::MAX_MILLIS, u32::MAX)
        };
        self.last = Hlc::new(millis, counter, self.node).unwrap_or(seen);
        self.last
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn hlc(millis: u64, counter: u32, node: u64) -> Hlc {
        Hlc::new(millis, counter, node).unwrap()
    }

    #[test]
    fn follows_the_system_clock_and_counts_within_a_millisecond() {
        let mut clock = HybridLogicalClock::new(7, Hlc::ZERO);
        assert_eq!(clock.tick(1000), hlc(1000, 0, 7));
        assert_eq!(clock.tick(1000), hlc(1000, 1, 7));
        assert_eq!(
            clock.tick(400),
            hlc(1000, 2, 7),
            "the system clock went back"
        );
        assert_eq!(clock.tick(1001), hlc(1001, 0, 7));
        assert_eq!(HybridLogicalClock::new(1, Hlc::ZERO).tick(-5), hlc(0, 1, 1));
    }

    #[test]
    fn receive_continues_after_the_greatest() {
        let mut clock = HybridLogicalClock::new(7, hlc(100, 4, 7));
        assert_eq!(clock.receive(hlc(500, 9, 2), 200), hlc(500, 10, 7));
        assert_eq!(clock.receive(hlc(50, 99, 2), 200), hlc(500, 11, 7));
        assert_eq!(clock.receive(hlc(500, 30, 2), 0), hlc(500, 31, 7));
        assert_eq!(clock.receive(hlc(600, 3, 2), 700), hlc(700, 0, 7));
    }

    #[test]
    fn counter_overflow_and_the_end_of_the_range() {
        let mut clock = HybridLogicalClock::new(7, hlc(100, u32::MAX, 7));
        assert_eq!(clock.tick(100), hlc(101, 0, 7));
        let end = hlc(Hlc::MAX_MILLIS, u32::MAX, 7);
        assert_eq!(clock.receive(hlc(Hlc::MAX_MILLIS, u32::MAX, 9), 0), end);
        assert_eq!(clock.tick(i64::MAX), end);
    }

    proptest! {
        #[test]
        fn strictly_increasing(steps in prop::collection::vec((any::<bool>(), 0..2000i64, 0..2000u64, 0..4u32, 0..9u64), 1..200)) {
            let mut clock = HybridLogicalClock::new(3, Hlc::ZERO);
            for (receives, now, millis, counter, node) in steps {
                let (before, remote) = (clock.last(), hlc(millis, counter, node));
                let issued = if receives { clock.receive(remote, now) } else { clock.tick(now) };
                prop_assert!(issued > before && issued.node() == 3);
                prop_assert!(!receives || issued > remote);
            }
        }
    }
}
