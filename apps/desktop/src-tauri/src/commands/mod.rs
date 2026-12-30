// SPDX-License-Identifier: AGPL-3.0-only
//! The read-only commands. To add one: add it to `commands!` below, to `build.rs`, to `capabilities/main.json` and as a
//! wrapper in `src/lib/commands.ts` (the tests fail until all four agree), then
//! `UPDATE_BINDINGS=1 cargo test -p tabula-desktop`.

mod types;
mod views;

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::reminders::ReminderStatus;
use crate::state::{AppState, store_error};
pub use types::*;
pub use views::today_view;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    StorageDamaged,
    StorageMissing,
    StorageInUse,
    StorageNewer,
    StorageOlderFile,
    StorageUnavailable,
    SearchUnavailable,
    NotFound,
    InvalidArgument,
}

/// What a command rejects with. The message is fixed text: never a path, a name or a record.
#[derive(Clone, Debug, Serialize, TS)]
pub struct CommandError {
    pub code: ErrorCode,
    #[ts(type = "string")]
    pub message: &'static str,
}

impl CommandError {
    pub fn new(code: ErrorCode, message: &'static str) -> Self {
        CommandError { code, message }
    }
}

/// Each command is declared once, so the handler, the names and the exported types cannot drift apart. They run off the
/// main thread.
macro_rules! commands {
    ($($name:ident($state:ident $(, $arg:ident: $type:ty)*) -> $out:ty $body:block)*) => {
        $(
            #[tauri::command(async)]
            fn $name(state: State<'_, AppState> $(, $arg: $type)*) -> Result<$out, CommandError> {
                let $state: &AppState = &state;
                $body
            }
        )*

        pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
            tauri::generate_handler![$($name),*]
        }

        /// Writes every type a command can answer with, and returns (command, TypeScript name of its answer, names of
        /// its arguments).
        #[cfg(test)]
        fn export(config: &ts_rs::Config) -> Vec<(&'static str, String, &'static [&'static str])> {
            $(<$out as TS>::export_all(config).expect(stringify!($out));)*
            CommandError::export_all(config).expect("CommandError");
            vec![$((stringify!($name), <$out as TS>::name(config), &[$(stringify!($arg)),*])),*]
        }
    };
}

commands! {
    app_info(_state) -> AppInfo {
        Ok(AppInfo::current())
    }
    today(state) -> Today {
        let today = views::today_view(state.data()?, &state.calendar(), state.now());
        state.mark_first_answer();
        Ok(today)
    }
    timetable_week(state, date: Option<String>, timetable_id: Option<String>) -> WeekAnswer {
        views::week_view(state.data()?, &state.calendar(), state.now(), date.as_deref(), timetable_id.as_deref())
    }
    lesson_detail(state, occurrence_id: String, date: String, timetable_id: Option<String>) -> LessonDetail {
        let (data, calendar) = (state.data()?, state.calendar());
        views::lesson_view(data, &calendar, state.now(), &occurrence_id, &date, timetable_id.as_deref())
    }
    tasks(state, subject_id: Option<String>, kind: Option<String>) -> TaskList {
        views::task_list(state.data()?, &state.calendar(), state.now(), subject_id.as_deref(), kind.as_deref())
    }
    exams(state, grade_period: Option<String>) -> Exams {
        views::exam_view_all(state.data()?, &state.calendar(), state.now(), grade_period.as_deref())
    }
    absences(state) -> AbsenceAnswer {
        Ok(views::absence_view(state.data()?, &state.calendar(), state.now()))
    }
    reminder_status(state) -> ReminderStatus {
        Ok(state.reminders().status(state.data()?, &state.calendar(), &|| state.now()))
    }
    library(state) -> Library {
        Ok(views::library_view(state.data()?))
    }
    search(state, query: String, limit: Option<u32>) -> SearchAnswer {
        state.data()?;
        let store = state.store();
        let unavailable = || CommandError::new(ErrorCode::SearchUnavailable, "Search is not available.");
        let store = store.as_ref().ok_or_else(unavailable)?;
        let found = store.search(&query, limit.unwrap_or(20).min(100) as usize).map_err(|error| {
            store_error(error);
            unavailable()
        })?;
        Ok(found.into())
    }
}

#[cfg(test)]
mod tests;
