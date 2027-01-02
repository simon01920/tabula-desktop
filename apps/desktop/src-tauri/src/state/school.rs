// SPDX-License-Identifier: AGPL-3.0-only
//! Putting the answer of a school into the data (docs/specs/SCHOOL_SYNC.md §7).

use std::cell::Cell;

use tabula_core::mutations::{EditError, Editing};
use tabula_school::planner::SchoolSyncError;
use tabula_school::sync::SyncError;

use super::{AppState, ChangeError, Changed, Step};

#[derive(Debug)]
pub enum SchoolError {
    /// By the rules of the sync; the student may be able to help.
    School(SchoolSyncError),
    Change(ChangeError),
}

impl AppState {
    /// One step with functions of [`tabula_school::sync`]. They plan on the newest records, so an edit that the student made
    /// while the school answered counts. Without a label it is an automatic refresh, which Undo passes over; what the student
    /// starts (connect, delete, the choice of a subject) has one.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "connections come with the next step")
    )]
    pub fn sync_school(
        &self,
        label: Option<&'static str>,
        sync: impl Fn(&mut Editing) -> Result<(), SyncError>,
    ) -> Result<Changed, SchoolError> {
        let refused = Cell::new(None);
        let change = |edit: &mut Editing| match sync(edit) {
            Ok(()) => Ok(()),
            Err(SyncError::Edit(error)) => Err(error),
            Err(SyncError::School(error)) => {
                refused.set(Some(error));
                // Any error ends the edit without a change.
                Err(EditError::Rejected(Vec::new()))
            }
        };
        let changed = self.change(Step::Edit(label, &change));
        changed.map_err(|error| match refused.take() {
            Some(refused) => SchoolError::School(refused),
            None => SchoolError::Change(error),
        })
    }
}
