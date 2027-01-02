// SPDX-License-Identifier: MIT OR Apache-2.0
#![doc = include_str!("../README.md")]
pub mod absences;
pub mod backup;
pub mod calendar;
pub mod credits;
pub mod exams;
pub mod grades;
pub mod ics;
pub mod json;
pub mod lesson_work;
pub mod model;
pub mod mutations;
pub mod palette;
pub mod reminders;
pub mod schedule;
pub mod spoken;
pub mod sync;
pub mod tasks;
pub mod text_fold;

pub use json::{DecodeError, Json, JsonCodec, Object};
pub use model::*;
