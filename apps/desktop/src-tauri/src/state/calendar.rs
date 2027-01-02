// SPDX-License-Identifier: AGPL-3.0-only
//! The calendar file that the student chose, until it is imported. It lives in memory only.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tabula_core::Uuid;
use tabula_core::ics::{self, CalendarFile, ImportError, Options};

use super::{AppState, lock};
use crate::commands::{CommandError, new_id};

/// The last file that was read. Another one takes its place.
#[derive(Default)]
pub(super) struct Calendars {
    pub open: Mutex<Option<(Uuid, Arc<CalendarFile>)>>,
    /// `TABULA_CALENDAR_FILE`, in place of the dialog.
    pub chosen: Option<PathBuf>,
}

pub enum Picked {
    Cancelled,
    Read(Uuid, Arc<CalendarFile>),
}

pub enum PickError {
    Import(ImportError),
    Unreadable,
    Busy,
    NotAvailable,
    Failed(CommandError),
}

impl AppState {
    /// Asks for a file and reads it. One that is too large is not read to its end.
    pub fn pick_calendar(&self, options: &Options) -> Result<Picked, PickError> {
        let path = match &self.calendars.chosen {
            Some(path) => Some(path.clone()),
            None => self.ask_for_calendar()?,
        };
        let Some(path) = path else {
            return Ok(Picked::Cancelled);
        };
        let bytes = read(&path).map_err(|_| PickError::Unreadable)?;
        let file = ics::read(&bytes, options).map_err(PickError::Import)?;
        let id = new_id().map_err(PickError::Failed)?;
        let file = Arc::new(file);
        *lock(&self.calendars.open) = Some((id, file.clone()));
        Ok(Picked::Read(id, file))
    }

    pub fn picked_calendar(&self, id: Uuid) -> Option<Arc<CalendarFile>> {
        let open = lock(&self.calendars.open);
        let (known, file) = open.as_ref()?;
        (*known == id).then(|| file.clone())
    }

    pub fn forget_calendar(&self) {
        *lock(&self.calendars.open) = None;
    }
}

fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    // One byte over the limit is enough to be refused.
    let limit = ics::MAX_BYTES as u64 + 1;
    File::open(path)?.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}
