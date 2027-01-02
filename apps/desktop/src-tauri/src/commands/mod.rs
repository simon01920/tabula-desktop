// SPDX-License-Identifier: AGPL-3.0-only
//! The commands: those that read, and those that change the planner (`edits.rs`, with the forms in `forms.rs`), all of
//! which go through [`AppState::change`]. To add one: add it to `commands!` below, to `build.rs`, to `capabilities/main.json` and as a
//! wrapper in `src/lib/commands.ts` (the tests fail until all four agree), then
//! `UPDATE_BINDINGS=1 cargo test -p tabula-desktop`.

mod calendar;
mod edits;
mod files;
mod forms;
mod notes;
mod types;
mod views;

use serde::{Deserialize, Serialize};
use tabula_print::Paper;
use tauri::State;
use tauri::ipc::{Request, Response};
use ts_rs::TS;

use crate::embed::EmbedAnswer;
use crate::packs::PackError;
use crate::print::PdfAnswer;
use crate::quit::QuitAnswer;
use crate::reminders::ReminderStatus;
use crate::spell::{MAX_WORDS, SpellCheck, SpellStatus, Suggestions};
use crate::state::{AppState, Step};
use crate::updates::{
    Channel, NotesEntry, PreparedResult, UpdateOptions, UpdatePage, UpdateStatus,
};
use calendar::{CalendarChoice, CalendarPreview, PickCalendarAnswer};
use edits::{
    AbsenceList, BellsAnswer, DayChangeList, EditAnswer, StudyPlanAnswer, StudySessions,
    SubjectAllowances, UndoAnswer, UndoHistory,
};
pub use files::FileRefusal;
use files::{
    AddFileAnswer, BeginAnswer, CopyFilesAnswer, DiscardAnswer, FileAnswer, FileView,
    OpenFileAnswer, PickAnswer, PieceAnswer,
};
pub use forms::new_id;
use forms::{
    AbsenceSettingsInput, BellsInput, DayChangeInput, ExamInput, GradeInput, LessonInput,
    NewTimetableInput, StudyOptionsInput, StudySessionInput, SubjectInput, TaskInput, TermsInput,
    TimetableInput,
};
use notes::{
    Backlinks, ChangedFileView, DeletedPageList, DictionaryWords, NoteContent, NoteHistory,
    NoteOperationInput, NoteTaskAnswer, OpenedNote, PageAnswer, PageExcerpts, PageInput, PageList,
    PageScope, PurgeAnswer, RecoveredTexts, SinglePage, WriteAnswer,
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
    /// A repeated call whose first answer is no longer kept.
    MayBeDone,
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
/// main thread, and each call only once, however often it arrives (`once.rs`).
macro_rules! commands {
    ($($name:ident($state:ident $(, $arg:ident: $type:ty)*) -> $out:ty $body:block)*) => {
        $(
            #[allow(clippy::too_many_arguments, reason = "each is a named field of the call")]
            #[tauri::command]
            async fn $name(request: Request<'_>, state: State<'_, AppState> $(, $arg: $type)*) -> Result<Response, CommandError> {
                let $state: &AppState = &state;
                state.once().answer::<$out>(request.headers(), async { $body }).await
            }
        )*

        pub fn handler<R: tauri::Runtime>() -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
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
            QuitAnswer::export_all(config).expect("QuitAnswer");
            CalendarChoice::export_all(config).expect("CalendarChoice");
            // Arguments of the notes.
            PageScope::export_all(config).expect("PageScope");
            PageInput::export_all(config).expect("PageInput");
            NoteOperationInput::export_all(config).expect("NoteOperationInput");
            // In a list, which has no file of its own.
            FileView::export_all(config).expect("FileView");
            ChangedFileView::export_all(config).expect("ChangedFileView");
            // In an answer that is `null` otherwise.
            PackError::export_all(config).expect("PackError");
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
    open_link(_state, address: String) -> bool {
        let Some(url) = crate::links::checked(&address) else {
            return Err(CommandError::new(ErrorCode::InvalidArgument, "That address is not opened."));
        };
        // A test copy brings nothing to the screen of the person who works beside it.
        Ok(crate::is_test_window() || crate::links::open(&url))
    }
    embed_check(_state, address: String) -> EmbedAnswer {
        match crate::links::checked(&address) {
            Some(url) if url.scheme() == "https" => Ok(crate::embed::check(url).await),
            _ => Err(CommandError::new(ErrorCode::InvalidArgument, "That address is not embedded.")),
        }
    }
    answer_quit(state, answer: QuitAnswer) -> () {
        state.quit().answer(answer);
        Ok(())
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

    // Pages and notes (docs/specs/EDITOR.md). Only `write_note` and `create_note_task` write into a note.
    pages(state, scope: PageScope) -> PageList {
        notes::pages(state, &scope)
    }
    page(state, id: String) -> SinglePage {
        notes::page(state, &id)
    }
    page_excerpts(state) -> PageExcerpts {
        notes::page_excerpts(state)
    }
    page_backlinks(state, id: String) -> Backlinks {
        notes::page_backlinks(state, &id)
    }
    deleted_pages(state) -> DeletedPageList {
        notes::deleted_pages(state)
    }
    create_page(state, form: PageInput) -> PageAnswer {
        notes::create_page(state, &form)
    }
    rename_page(state, id: String, title: String) -> PageAnswer {
        notes::rename_page(state, &id, &title)
    }
    move_page(state, id: String, subject_id: Option<String>, parent_page_id: Option<String>, before_page_id: Option<String>) -> PageAnswer {
        notes::move_page(state, &id, subject_id.as_deref(), parent_page_id.as_deref(), before_page_id.as_deref())
    }
    star_page(state, id: String, is_starred: bool) -> PageAnswer {
        notes::star_page(state, &id, is_starred)
    }
    decorate_page(state, id: String, icon: Option<String>, paper: Option<String>) -> PageAnswer {
        notes::decorate_page(state, &id, icon.as_deref(), paper.as_deref())
    }
    set_page_languages(state, id: String, first: String, second: Option<String>) -> PageAnswer {
        notes::set_page_languages(state, &id, &first, second.as_deref())
    }
    delete_page(state, id: String) -> PageAnswer {
        notes::delete_page(state, &id)
    }
    restore_page(state, id: String) -> PageAnswer {
        notes::restore_page(state, &id)
    }
    changed_files(state, page_id: String) -> Vec<ChangedFileView> {
        notes::changed_files(state, &page_id)
    }
    purge_page(state, id: String, confirmed: Vec<String>) -> PurgeAnswer {
        notes::purge_page(state, &id, &confirmed)
    }
    open_note(state, id: String) -> OpenedNote {
        notes::open_note(state, &id)
    }
    write_note(state, session: String, first: u32, operations: Vec<NoteOperationInput>) -> WriteAnswer {
        notes::write_note(state, &session, first, &operations)
    }
    create_note_task(state, session: String, first: u32, operation: NoteOperationInput, task_id: String, page_id: String, block_id: String, form: TaskInput) -> NoteTaskAnswer {
        notes::create_note_task(state, &session, first, &operation, (&task_id, &page_id, &block_id), &form)
    }
    close_note(state, session: String) -> () {
        notes::close_note(state, &session)
    }
    note_history(state, id: String) -> NoteHistory {
        notes::note_history(state, &id)
    }
    note_version(state, id: String, number: i64) -> NoteContent {
        notes::note_version(state, &id, number)
    }
    recovered_texts(state, id: String) -> RecoveredTexts {
        notes::recovered_texts(state, &id)
    }
    settle_recovered_text(state, id: String, number: i64, is_inserted: bool) -> bool {
        state.settle_recovered(notes::parse(&id)?, number, is_inserted)
    }
    dictionary_words(state) -> DictionaryWords {
        notes::dictionary_words(state)
    }
    add_dictionary_word(state, word: String, language: String) -> PageAnswer {
        notes::add_dictionary_word(state, &word, &language)
    }
    remove_dictionary_word(state, id: String) -> PageAnswer {
        notes::remove_dictionary_word(state, &id)
    }

    // Spell-check (EDITOR §2.2). Words only, split by the editor; `languages`: the one or two of the note. Nothing but
    // `spell_install` fetches anything. They answer when the worker has; no answer is kept.
    spell_check(state, languages: Vec<String>, words: Vec<String>) -> SpellCheck {
        if words.len() > MAX_WORDS {
            return Err(CommandError::new(ErrorCode::InvalidArgument, "Too many words at once."));
        }
        let languages = two(&languages)?;
        Ok(state.spelling().check(languages, &words, &state.own_words(languages)))
    }
    spell_suggest(state, languages: Vec<String>, word: String) -> Suggestions {
        Ok(state.spelling().suggest(two(&languages)?, &word))
    }
    spell_ignore(state, word: String) -> bool {
        Ok(state.spelling().ignore(&word))
    }
    spell_status(state) -> SpellStatus {
        Ok(state.spelling().status())
    }
    spell_turn(state, is_on: bool) -> SpellStatus {
        state.turn_spelling(is_on).map_err(|_| {
            CommandError::new(ErrorCode::StorageUnavailable, "The setting could not be saved.")
        })
    }
    spell_install(state, language: String) -> SpellStatus {
        if !state.spelling().packs().install(&language) {
            return Err(CommandError::new(ErrorCode::NotFound, "No such dictionary is offered."));
        }
        Ok(state.spelling().status())
    }
    spell_cancel(state, language: String) -> SpellStatus {
        state.spelling().packs().cancel(&language);
        Ok(state.spelling().status())
    }
    spell_remove(state, language: String) -> Option<PackError> {
        Ok(state.spelling().remove(&language).err())
    }

    // A calendar file (SCHOOL_SYNC §3): chosen and read in Rust, looked at, then imported in one edit.
    pick_calendar(state, name: String, no_school: String, language: String) -> PickCalendarAnswer {
        calendar::pick_calendar(state, &name, &no_school, &language)
    }
    preview_calendar(state, id: String, choices: Vec<CalendarChoice>) -> CalendarPreview {
        calendar::preview_calendar(state, &id, &choices)
    }
    import_calendar(state, id: String, choices: Vec<CalendarChoice>) -> EditAnswer {
        calendar::import_calendar(state, &id, &choices)
    }

    // Files in pages (EDITOR §2.5). Bytes: `pick_files` or `begin_upload` with `upload_piece`, then `finish_upload`.
    pick_files(state, page_id: String, only_pictures: bool) -> PickAnswer {
        files::pick_files(state, &page_id, only_pictures)
    }
    begin_upload(state, page_id: String, file_name: String) -> BeginAnswer {
        files::begin_upload(state, &page_id, &file_name)
    }
    upload_piece(state, upload: String, at: u64, piece: String) -> PieceAnswer {
        files::upload_piece(state, &upload, at, &piece)
    }
    upload_progress(state, upload: String) -> PieceAnswer {
        files::upload_progress(state, &upload)
    }
    finish_upload(state, upload: String) -> AddFileAnswer {
        files::finish_upload(state, &upload)
    }
    cancel_upload(state, upload: String) -> () {
        state.cancel_upload(notes::parse(&upload)?);
        Ok(())
    }
    page_files(state, page_id: String, ids: Vec<String>) -> Vec<Option<FileView>> {
        files::page_files(state, &page_id, &ids)
    }
    copy_files(state, page_id: String, ids: Vec<String>) -> CopyFilesAnswer {
        files::copy_files(state, &page_id, &ids)
    }
    open_file(state, page_id: String, id: String, language: String) -> OpenFileAnswer {
        files::open_file(state, &page_id, &id, &language)
    }
    show_file(state, page_id: String, id: String) -> FileAnswer {
        files::show_file(state, &page_id, &id)
    }
    save_file(state, page_id: String, id: String) -> FileAnswer {
        files::save_file(state, &page_id, &id)
    }
    page_picture(state, page_id: String, id: String) -> Option<String> {
        files::page_picture(state, &page_id, &id)
    }
    export_file(state, page_id: String, file_name: String, extension: String, data: String, is_binary: bool, folder: String, ids: Vec<String>, names: Vec<String>) -> FileAnswer {
        let export = files::Export { file_name: &file_name, extension: &extension, data, is_binary };
        files::export_file(state, &page_id, export, &folder, &ids, &names)
    }
    // What the page has put on paper, in millimetres. False: it did not open.
    print_page(state, width: f64, height: f64, margin: f64) -> bool {
        Ok(match (state.printer(), Paper::new(width, height, margin)) {
            (Some(printer), Some(paper)) => printer.dialog(paper).await,
            _ => false,
        })
    }
    page_pdf(state, width: f64, height: f64, margin: f64) -> PdfAnswer {
        let (Some(printer), Some(paper)) = (state.printer(), Paper::new(width, height, margin)) else {
            return Ok(PdfAnswer::Failed);
        };
        Ok(printer.pdf(paper).await)
    }
    keep_new_version(state, page_id: String, id: String) -> AddFileAnswer {
        files::keep_new_version(state, &page_id, &id)
    }
    discard_new_version(state, page_id: String, id: String) -> DiscardAnswer {
        files::discard_new_version(state, &page_id, &id)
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

/// The languages of a note.
fn two(languages: &[String]) -> Result<&[String], CommandError> {
    let message = "A note has one or two languages.";
    let is_note = (1..=2).contains(&languages.len());
    is_note
        .then_some(languages)
        .ok_or(CommandError::new(ErrorCode::InvalidArgument, message))
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub use tests::one_at_a_time;
