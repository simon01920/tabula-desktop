// SPDX-License-Identifier: MIT OR Apache-2.0
//! Clocks, stamping of local edits, merge and the clean-ups after it.

mod cleanup;
mod clock;
mod merge;
mod stamp;

pub use cleanup::{
    clean_up_after_merge, obsolete_study_sessions, orphaned_absences, orphaned_grades,
};
pub use clock::HybridLogicalClock;
pub use merge::{MergeError, merge_databases, merge_entities, merge_records};
pub use stamp::{StampError, delete, restore, stamp, stamp_record};
