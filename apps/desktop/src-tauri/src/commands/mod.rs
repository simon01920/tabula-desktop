// SPDX-License-Identifier: AGPL-3.0-only
//! The commands: those that read, and those that change the planner (`edits.rs`, with the forms in `forms.rs`), all of
//! which go through [`AppState::change`]. To add one: add it to `commands!` below, to `build.rs`, to `capabilities/main.json` and as a
//! wrapper in `src/lib/commands.ts` (the tests fail until all four agree), then
//! `UPDATE_BINDINGS=1 cargo test -p tabula-desktop`.

mod edits;
mod forms;
mod types;
mod views;

use serde::{Deserialize, Serialize};
use tauri::State;
use ts_rs::TS;

use crate::reminders::ReminderStatus;
use crate::state::{AppState, Step};
use crate::updates::{
    Channel, NotesEntry, PreparedResult, UpdateOptions, UpdatePage, UpdateStatus,
};
use edits::{
    AbsenceList, BellsAnswer, DayChangeList, EditAnswer, StudyPlanAnswer, StudySessions,
    SubjectAllowances, UndoAnswer, UndoHistory,
};
use forms::{
    AbsenceSettingsInput, BellsInput, DayChangeInput, ExamInput, GradeInput, LessonInput,
    NewTimetableInput, StudyOptionsInput, StudySessionInput, SubjectInput, TaskInput, TermsInput,
    TimetableInput,
};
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

/// Of this computer, not of the planner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WindowSettings {
    /// "When I close the window": keep running in the tray, or quit.
    pub keeps_running: bool,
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
            $(match <$out as TS>::export_all(config) {
                // Nothing, or a list: they have no file of their own.
                Ok(()) | Err(ts_rs::ExportError::CannotBeExported(_)) => {}
                Err(error) => panic!("{}: {error}", stringify!($out)),
            })*
            CommandError::export_all(config).expect("CommandError");
            // No command answers with this one.
            NewTimetableInput::export_all(config).expect("NewTimetableInput");
            // Arguments and an event of the updates.
            NotesEntry::export_all(config).expect("NotesEntry");
            PreparedResult::export_all(config).expect("PreparedResult");
            UpdatePage::export_all(config).expect("UpdatePage");
            crate::updates::UpdatePrepare::export_all(config).expect("UpdatePrepare");
            vec![$((stringify!($name), <$out as TS>::name(config), &[$(stringify!($arg)),*])),*]
        }
    };
}

commands! {
    app_info(_state) -> AppInfo {
        Ok(AppInfo::current())
    }
    today(state) -> Today {
        // First: also a version that cannot open its data must be able to update itself.
        state.updates().start();
        let today = views::today_view(&*state.data()?, &state.calendar(), state.now());
        state.mark_first_answer()?;
        Ok(today)
    }
    timetable_week(state, date: Option<String>, timetable_id: Option<String>) -> WeekAnswer {
        views::week_view(&*state.data()?, &state.calendar(), state.now(), date.as_deref(), timetable_id.as_deref())
    }
    lesson_detail(state, occurrence_id: String, date: String, timetable_id: Option<String>) -> LessonDetail {
        let (data, calendar) = (state.data()?, state.calendar());
        views::lesson_view(&data, &calendar, state.now(), &occurrence_id, &date, timetable_id.as_deref())
    }
    tasks(state, subject_id: Option<String>, kind: Option<String>) -> TaskList {
        views::task_list(&*state.data()?, &state.calendar(), state.now(), subject_id.as_deref(), kind.as_deref())
    }
    exams(state, grade_period: Option<String>) -> Exams {
        views::exam_view_all(&*state.data()?, &state.calendar(), state.now(), grade_period.as_deref())
    }
    absences(state) -> AbsenceAnswer {
        Ok(views::absence_view(&*state.data()?, &state.calendar(), state.now()))
    }
    reopen_store(state) -> () {
        state.reopen()
    }
    window_settings(state) -> WindowSettings {
        Ok(WindowSettings { keeps_running: state.keeps_running() })
    }
    update_window_settings(state, form: WindowSettings) -> WindowSettings {
        state.set_keeps_running(form.keeps_running).map_err(|_| {
            CommandError::new(ErrorCode::StorageUnavailable, "The setting could not be saved.")
        })?;
        Ok(form)
    }
    reminder_status(state) -> ReminderStatus {
        Ok(state.reminders().status(&*state.data()?, &state.calendar(), &|| state.now()))
    }
    library(state) -> Library {
        Ok(views::library_view(&*state.data()?))
    }
    search(state, query: String, limit: Option<u32>) -> SearchAnswer {
        Ok(state.search(&query, limit.unwrap_or(20).min(100) as usize)?.into())
    }

    task_form(state, id: String) -> TaskInput {
        edits::task_form(state, &id)
    }
    create_task(state, form: TaskInput) -> EditAnswer {
        edits::create_task(state, &form)
    }
    update_task(state, id: String, opened: TaskInput, form: TaskInput) -> EditAnswer {
        edits::update_task(state, &id, &opened, &form)
    }
    delete_task(state, id: String) -> EditAnswer {
        edits::delete_task_command(state, &id)
    }
    toggle_task_done(state, id: String, is_done: bool) -> EditAnswer {
        edits::toggle_task(state, &id, is_done)
    }
    exam_form(state, id: String) -> ExamInput {
        edits::exam_form(state, &id)
    }
    create_exam(state, form: ExamInput) -> EditAnswer {
        edits::create_exam(state, &form)
    }
    update_exam(state, id: String, opened: ExamInput, form: ExamInput) -> EditAnswer {
        edits::update_exam(state, &id, &opened, &form)
    }
    delete_exam(state, id: String) -> EditAnswer {
        edits::delete_exam_command(state, &id)
    }
    subject_form(state, id: String) -> SubjectInput {
        edits::subject_form(state, &id)
    }
    create_subject(state, timetable_id: String, form: SubjectInput) -> EditAnswer {
        edits::create_subject(state, &timetable_id, &form)
    }
    update_subject(state, id: String, opened: SubjectInput, form: SubjectInput) -> EditAnswer {
        edits::update_subject(state, &id, &opened, &form)
    }
    delete_subject(state, id: String) -> EditAnswer {
        edits::delete_subject_command(state, &id)
    }
    lesson_form(state, id: String) -> LessonInput {
        edits::lesson_form(state, &id)
    }
    create_lesson(state, timetable_id: String, form: LessonInput) -> EditAnswer {
        edits::create_lesson(state, &timetable_id, &form)
    }
    update_lesson(state, id: String, opened: LessonInput, form: LessonInput) -> EditAnswer {
        edits::update_lesson(state, &id, &opened, &form)
    }
    delete_lesson(state, id: String) -> EditAnswer {
        edits::delete_lesson_command(state, &id)
    }
    day_changes(state, timetable_id: String) -> DayChangeList {
        edits::day_changes(state, &timetable_id)
    }
    create_day_change(state, timetable_id: String, date: String, change: DayChangeInput) -> EditAnswer {
        edits::create_day_change(state, &timetable_id, &date, &change)
    }
    delete_day_change(state, id: String) -> EditAnswer {
        edits::delete_day_change_command(state, &id)
    }
    set_absence(state, lesson_id: String, date: String, is_absent: bool) -> EditAnswer {
        edits::set_absence(state, &lesson_id, &date, is_absent)
    }
    terms_form(state, timetable_id: String) -> TermsInput {
        edits::terms_form(state, &timetable_id)
    }
    save_terms(state, timetable_id: String, opened: TermsInput, form: TermsInput) -> EditAnswer {
        edits::save_terms_command(state, &timetable_id, &opened, &form)
    }
    timetable_form(state, id: String) -> TimetableInput {
        edits::timetable_form(state, &id)
    }
    create_timetable(state, form: NewTimetableInput) -> EditAnswer {
        edits::create_timetable(state, &form)
    }
    update_timetable(
        state, id: String, opened: TimetableInput, form: TimetableInput, bell_name: String
    ) -> EditAnswer {
        edits::update_timetable(state, &id, &opened, &form, &bell_name)
    }
    delete_timetable(state, id: String) -> EditAnswer {
        edits::delete_timetable_command(state, &id)
    }
    complete_exam(state, id: String, result: Option<GradeInput>) -> EditAnswer {
        edits::complete_exam_command(state, &id, result.as_ref())
    }
    reopen_exam(state, id: String) -> EditAnswer {
        edits::reopen_exam_command(state, &id)
    }
    grade_form(state, id: String) -> GradeInput {
        edits::grade_form(state, &id)
    }
    create_grade(state, form: GradeInput) -> EditAnswer {
        edits::create_grade(state, &form)
    }
    update_grade(state, id: String, opened: GradeInput, form: GradeInput) -> EditAnswer {
        edits::update_grade(state, &id, &opened, &form)
    }
    delete_grade(state, id: String) -> EditAnswer {
        edits::delete_grade_command(state, &id)
    }
    study_sessions(state, exam_id: String) -> StudySessions {
        edits::study_sessions(state, &exam_id)
    }
    study_plan(state, exam_id: String, options: Option<StudyOptionsInput>) -> StudyPlanAnswer {
        edits::study_plan(state, &exam_id, options.as_ref())
    }
    set_study_plan(state, exam_id: String, sessions: Vec<StudySessionInput>) -> EditAnswer {
        edits::set_study_plan_command(state, &exam_id, &sessions)
    }
    update_day_change(state, id: String, date: String, change: DayChangeInput) -> EditAnswer {
        edits::update_day_change(state, &id, &date, &change)
    }
    absence_list(state) -> AbsenceList {
        edits::absence_list(state)
    }
    absence_settings_form(state) -> AbsenceSettingsInput {
        edits::absence_settings_form(state)
    }
    update_absence_settings(state, opened: AbsenceSettingsInput, form: AbsenceSettingsInput) -> EditAnswer {
        edits::update_absence_settings(state, &opened, &form)
    }
    subject_allowances(state, id: String) -> SubjectAllowances {
        edits::subject_allowances(state, &id)
    }
    set_subject_allowance(state, id: String, lesson_type: Option<String>, allowance: Option<i64>) -> EditAnswer {
        edits::set_subject_allowance_command(state, &id, lesson_type.as_deref(), allowance)
    }
    bells_form(state, timetable_id: String) -> BellsAnswer {
        edits::bells_form(state, &timetable_id)
    }
    save_bells(state, timetable_id: String, opened: Option<BellsInput>, form: BellsInput) -> EditAnswer {
        edits::save_bells_command(state, &timetable_id, opened.as_ref(), &form)
    }
    set_timetable_archived(state, id: String, is_archived: bool) -> EditAnswer {
        edits::set_timetable_archived(state, &id, is_archived)
    }
    set_active_timetable(state, id: String) -> EditAnswer {
        edits::choose_timetable(state, &id)
    }
    undo(state) -> UndoAnswer {
        edits::take_back(state, Step::Undo)
    }
    redo(state) -> UndoAnswer {
        edits::take_back(state, Step::Redo)
    }
    can_undo_redo(state) -> UndoHistory {
        edits::history(state)
    }

    // Updates never fail as a command: what went wrong is in the status, and a command that does not fit the present
    // state changes nothing.
    // `language`: of the interface, as in its list of languages. The notes of the update then follow it, also in the event.
    update_status(state, language: String) -> UpdateStatus {
        Ok(state.updates().status_in(&language))
    }
    update_check(state) -> UpdateStatus {
        Ok(state.updates().check())
    }
    update_download(state) -> UpdateStatus {
        Ok(state.updates().download())
    }
    update_later(state) -> UpdateStatus {
        Ok(state.updates().later())
    }
    update_restart(state) -> UpdateStatus {
        Ok(state.updates().restart())
    }
    update_prepared(state, token: i64, result: PreparedResult) -> () {
        state.updates().prepared(token, result);
        Ok(())
    }
    update_set_options(state, automatic: bool, daily_check: bool, channel: Channel) -> UpdateStatus {
        Ok(state.updates().set_options(&UpdateOptions { automatic, daily_check, channel }))
    }
    update_notes(state, language: String) -> Vec<NotesEntry> {
        Ok(state.updates().notes(&language))
    }
    update_open_page(state, page: UpdatePage) -> () {
        state.updates().open_page(page);
        Ok(())
    }
    update_seen(state) -> UpdateStatus {
        Ok(state.updates().seen())
    }
}

#[cfg(test)]
mod tests;
