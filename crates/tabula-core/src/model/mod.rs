// SPDX-License-Identifier: MIT OR Apache-2.0
//! Schema version 1 of the mobile apps: thirteen record types, their value types and the database document.

mod database;
mod id;
mod meta;
mod records;
mod time;
mod values;
mod vocabulary;

pub use database::{Database, OpenError};
pub(crate) use database::{is_record_array, record_id, with_collections};
pub use id::{
    Id, OccurrenceId, SETTINGS_ID, Uuid, absence_id, added_lesson_occurrence_id, derived_uuid,
    lesson_occurrence_id, next_subtask_id, next_task_id, study_session_id,
};
pub use meta::{EntityMeta, Hlc};
pub use records::*;
pub(crate) use time::days_in_month;
pub use time::{LocalDate, LocalDateRange, LocalTime, Millis, Weekday};
pub use values::*;
pub(crate) use vocabulary::closed_vocabulary;
pub use vocabulary::*;
