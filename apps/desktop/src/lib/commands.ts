// The only place the interface calls into Rust. One function per command: first those that only read, then those that change the planner.
// A rejected call carries a CommandError; only an argument of the wrong type is refused by Tauri with a plain text.
import { invoke as send } from "@tauri-apps/api/core";
import { asOneCall, steady } from "./channel";
import { read } from "./kept";
import type { AbsenceAnswer } from "./bindings/AbsenceAnswer";
import type { AppInfo } from "./bindings/AppInfo";
import type { Backlinks } from "./bindings/Backlinks";
import type { Exams } from "./bindings/Exams";
import type { LessonDetail } from "./bindings/LessonDetail";
import type { Library } from "./bindings/Library";
import type { ReminderStatus } from "./bindings/ReminderStatus";
import type { SearchAnswer } from "./bindings/SearchAnswer";
import type { TaskList } from "./bindings/TaskList";
import type { Today } from "./bindings/Today";
import type { WeekAnswer } from "./bindings/WeekAnswer";

window.fetch = steady(window.fetch.bind(window));

const invoke = <T>(command: string, args?: Record<string, unknown>) => send<T>(command, args, asOneCall());

/** For what the views show: the last answer is kept (kept.ts). */
const ask = <T>(command: string, args?: Record<string, unknown>) => read(command + JSON.stringify(args ?? {}), () => invoke<T>(command, args));

export const appInfo = () => ask<AppInfo>("app_info");
export const today = () => ask<Today>("today");
export const timetableWeek = (date?: string, timetableId?: string) =>
  ask<WeekAnswer>("timetable_week", { date, timetableId });
export const lessonDetail = (occurrenceId: string, date: string, timetableId?: string) =>
  ask<LessonDetail>("lesson_detail", { occurrenceId, date, timetableId });
export const tasks = (subjectId?: string, kind?: string) => ask<TaskList>("tasks", { subjectId, kind });
export const exams = (gradePeriod?: "term" | "schoolYear" | "all") => ask<Exams>("exams", { gradePeriod });
export const absences = () => ask<AbsenceAnswer>("absences");
export const library = () => ask<Library>("library");
export const reminderStatus = () => ask<ReminderStatus>("reminder_status");
export const search = (query: string, limit?: number) => invoke<SearchAnswer>("search", { query, limit });

// Commands that change the planner. A saved, refused or outdated form is an answer (`status`); only a failure rejects. To edit,
// read the form, keep it as `opened`, and send it back with the changed copy: only the difference is written.
import type { DayChangeInput } from "./bindings/DayChangeInput";
import type { DayChangeList } from "./bindings/DayChangeList";
import type { EditAnswer } from "./bindings/EditAnswer";
import type { ExamInput } from "./bindings/ExamInput";
import type { UndoHistory } from "./bindings/UndoHistory";
import type { LessonInput } from "./bindings/LessonInput";
import type { NewTimetableInput } from "./bindings/NewTimetableInput";
import type { SubjectInput } from "./bindings/SubjectInput";
import type { TaskInput } from "./bindings/TaskInput";
import type { TermsInput } from "./bindings/TermsInput";
import type { TimetableInput } from "./bindings/TimetableInput";
import type { UndoAnswer } from "./bindings/UndoAnswer";

export const taskForm = (id: string) => ask<TaskInput>("task_form", { id });
export const createTask = (form: TaskInput) => invoke<EditAnswer>("create_task", { form });
export const updateTask = (id: string, opened: TaskInput, form: TaskInput) =>
  invoke<EditAnswer>("update_task", { id, opened, form });
export const deleteTask = (id: string) => invoke<EditAnswer>("delete_task", { id });
export const toggleTaskDone = (id: string, isDone: boolean) =>
  invoke<EditAnswer>("toggle_task_done", { id, isDone });

export const examForm = (id: string) => ask<ExamInput>("exam_form", { id });
export const createExam = (form: ExamInput) => invoke<EditAnswer>("create_exam", { form });
export const updateExam = (id: string, opened: ExamInput, form: ExamInput) =>
  invoke<EditAnswer>("update_exam", { id, opened, form });
export const deleteExam = (id: string) => invoke<EditAnswer>("delete_exam", { id });

export const subjectForm = (id: string) => invoke<SubjectInput>("subject_form", { id });
export const createSubject = (timetableId: string, form: SubjectInput) =>
  invoke<EditAnswer>("create_subject", { timetableId, form });
export const updateSubject = (id: string, opened: SubjectInput, form: SubjectInput) =>
  invoke<EditAnswer>("update_subject", { id, opened, form });
export const deleteSubject = (id: string) => invoke<EditAnswer>("delete_subject", { id });

export const lessonForm = (id: string) => ask<LessonInput>("lesson_form", { id });
export const createLesson = (timetableId: string, form: LessonInput) =>
  invoke<EditAnswer>("create_lesson", { timetableId, form });
export const updateLesson = (id: string, opened: LessonInput, form: LessonInput) =>
  invoke<EditAnswer>("update_lesson", { id, opened, form });
export const deleteLesson = (id: string) => invoke<EditAnswer>("delete_lesson", { id });

export const dayChanges = (timetableId: string) => ask<DayChangeList>("day_changes", { timetableId });
export const createDayChange = (timetableId: string, date: string, change: DayChangeInput) =>
  invoke<EditAnswer>("create_day_change", { timetableId, date, change });
export const deleteDayChange = (id: string) => invoke<EditAnswer>("delete_day_change", { id });
// The lesson ID is the middle part of an occurrence `lesson:<id>:<date>`.
export const setAbsence = (lessonId: string, date: string, isAbsent: boolean) =>
  invoke<EditAnswer>("set_absence", { lessonId, date, isAbsent });

export const termsForm = (timetableId: string) => invoke<TermsInput>("terms_form", { timetableId });
export const saveTerms = (timetableId: string, opened: TermsInput, form: TermsInput) =>
  invoke<EditAnswer>("save_terms", { timetableId, opened, form });

export const timetableForm = (id: string) => ask<TimetableInput>("timetable_form", { id });
export const createTimetable = (form: NewTimetableInput) => invoke<EditAnswer>("create_timetable", { form });
export const updateTimetable = (id: string, opened: TimetableInput, form: TimetableInput, bellName: string) =>
  invoke<EditAnswer>("update_timetable", { id, opened, form, bellName });
export const deleteTimetable = (id: string) => invoke<EditAnswer>("delete_timetable", { id });

export const undo = () => invoke<UndoAnswer>("undo");
export const redo = () => invoke<UndoAnswer>("redo");
export const canUndoRedo = () => invoke<UndoHistory>("can_undo_redo");

import type { AbsenceList } from "./bindings/AbsenceList";
import type { AbsenceSettingsInput } from "./bindings/AbsenceSettingsInput";
import type { BellsAnswer } from "./bindings/BellsAnswer";
import type { BellsInput } from "./bindings/BellsInput";
import type { GradeInput } from "./bindings/GradeInput";
import type { StudyOptionsInput } from "./bindings/StudyOptionsInput";
import type { StudyPlanAnswer } from "./bindings/StudyPlanAnswer";
import type { StudySessionInput } from "./bindings/StudySessionInput";
import type { StudySessions } from "./bindings/StudySessions";
import type { SubjectAllowances } from "./bindings/SubjectAllowances";

// With a result, the grade is saved in the same step; one undo takes both back.
export const completeExam = (id: string, result?: GradeInput) =>
  invoke<EditAnswer>("complete_exam", { id, result });
export const reopenExam = (id: string) => invoke<EditAnswer>("reopen_exam", { id });
export const gradeForm = (id: string) => ask<GradeInput>("grade_form", { id });
export const createGrade = (form: GradeInput) => invoke<EditAnswer>("create_grade", { form });
export const updateGrade = (id: string, opened: GradeInput, form: GradeInput) =>
  invoke<EditAnswer>("update_grade", { id, opened, form });
export const deleteGrade = (id: string) => invoke<EditAnswer>("delete_grade", { id });

export const studySessions = (examId: string) => ask<StudySessions>("study_sessions", { examId });
// Only a proposal; without options, the ones the dialog opens with.
export const studyPlan = (examId: string, options?: StudyOptionsInput) =>
  invoke<StudyPlanAnswer>("study_plan", { examId, options });
export const setStudyPlan = (examId: string, sessions: StudySessionInput[]) =>
  invoke<EditAnswer>("set_study_plan", { examId, sessions });

export const updateDayChange = (id: string, date: string, change: DayChangeInput) =>
  invoke<EditAnswer>("update_day_change", { id, date, change });

export const absenceList = () => ask<AbsenceList>("absence_list");
export const absenceSettingsForm = () => ask<AbsenceSettingsInput>("absence_settings_form");
export const updateAbsenceSettings = (opened: AbsenceSettingsInput, form: AbsenceSettingsInput) =>
  invoke<EditAnswer>("update_absence_settings", { opened, form });
export const subjectAllowances = (id: string) => invoke<SubjectAllowances>("subject_allowances", { id });
// Without an allowance, the settings decide again.
export const setSubjectAllowance = (id: string, lessonType?: string, allowance?: number) =>
  invoke<EditAnswer>("set_subject_allowance", { id, lessonType, allowance });

export const bellsForm = (timetableId: string) => invoke<BellsAnswer>("bells_form", { timetableId });
export const saveBells = (timetableId: string, opened: BellsInput | undefined, form: BellsInput) =>
  invoke<EditAnswer>("save_bells", { timetableId, opened, form });
export const setTimetableArchived = (id: string, isArchived: boolean) =>
  invoke<EditAnswer>("set_timetable_archived", { id, isArchived });
// On all devices of the student.
export const setActiveTimetable = (id: string) => invoke<EditAnswer>("set_active_timetable", { id });

// Updates (docs/specs/UPDATES.md §5.6). These never reject for a reason of the update: that is in `error` of the status. A command
// that does not fit the present state changes nothing.
import { listen } from "@tauri-apps/api/event";
import type { NotesEntry } from "./bindings/NotesEntry";
import type { PreparedResult } from "./bindings/PreparedResult";
import type { UpdateOptions } from "./bindings/UpdateOptions";
import type { UpdatePage } from "./bindings/UpdatePage";
import type { UpdatePrepare } from "./bindings/UpdatePrepare";
import type { UpdateStatus } from "./bindings/UpdateStatus";

// With the language of the interface: the notes then follow it, also in later events. Call it again after a change.
export const updateStatus = (language: string) => invoke<UpdateStatus>("update_status", { language });
export const updateCheck = () => invoke<UpdateStatus>("update_check");
export const updateDownload = () => invoke<UpdateStatus>("update_download");
export const updateLater = () => invoke<UpdateStatus>("update_later");
// Also during a quiet download of a security update: that goes on, and is installed at its end.
export const updateRestart = () => invoke<UpdateStatus>("update_restart");
// The answer to `onUpdatePrepare`, with its token. "asking": the student is being asked; the deadline then no longer counts, and
// one of the other answers must follow within ten minutes. Never for the reason "tray": answer "unsaved" there. For "quit" no more
// is needed: after "ready" Rust ends the app, after "unsaved" and "cancelled" it stays open.
export const updatePrepared = (token: number, result: PreparedResult) =>
  invoke<null>("update_prepared", { token, result });
// While `dailyCheck` is off or being switched, `automatic` keeps what the student chose before.
export const updateSetOptions = ({ automatic, dailyCheck, channel }: UpdateOptions) =>
  invoke<UpdateStatus>("update_set_options", { automatic, dailyCheck, channel });
export const updateNotes = (language: string) => invoke<Array<NotesEntry>>("update_notes", { language });
export const updateOpenPage = (page: UpdatePage) => invoke<null>("update_open_page", { page });
// After the toast "Updated to …".
export const updateSeen = () => invoke<UpdateStatus>("update_seen");
// Drop a status whose `revision` is not higher than the last one. Both give a function that stops listening.
export const onUpdateChanged = (hear: (status: UpdateStatus) => void) =>
  listen<UpdateStatus>("update-changed", ({ payload }) => hear(payload));
export const onUpdatePrepare = (hear: (question: UpdatePrepare) => void) =>
  listen<UpdatePrepare>("update-prepare", ({ payload }) => hear(payload));

// Only does something while the data could not be opened. Rejects with the reason when it still cannot.
export const reopenStore = () => invoke<null>("reopen_store");

import type { EmbedAnswer } from "./bindings/EmbedAnswer";
import type { WindowSettings } from "./bindings/WindowSettings";
// "When I close the window"; the settings screen for it is not built yet.
/** Asks the site, once. Only when the student makes, retries or refreshes an embed (EDITOR §2.4). */
export const embedCheck = (address: string) => invoke<EmbedAnswer>("embed_check", { address });
// `https:` and `mailto:` only. False: the system did not take it.
export const openLink = (address: string) => invoke<boolean>("open_link", { address });
import type { QuitAnswer } from "./bindings/QuitAnswer";
// To the event "quit-asked" (src-tauri/src/quit.rs), which comes only while a note is open.
export const answerQuit = (answer: QuitAnswer) => invoke<null>("answer_quit", { answer });
export const windowSettings = () => invoke<WindowSettings>("window_settings");
export const updateWindowSettings = (form: WindowSettings) => invoke<WindowSettings>("update_window_settings", { form });

// Pages, notes and the student's own words. Edits of pages answer as those of the planner do, and Undo takes them back too.
import type { DeletedPageList } from "./bindings/DeletedPageList";
import type { DictionaryWords } from "./bindings/DictionaryWords";
import type { NoteContent } from "./bindings/NoteContent";
import type { NoteHistory } from "./bindings/NoteHistory";
import type { NoteOperationInput } from "./bindings/NoteOperationInput";
import type { NoteTaskAnswer } from "./bindings/NoteTaskAnswer";
import type { OpenedNote } from "./bindings/OpenedNote";
import type { PageAnswer } from "./bindings/PageAnswer";
import type { PageExcerpts } from "./bindings/PageExcerpts";
import type { PageInput } from "./bindings/PageInput";
import type { PageList } from "./bindings/PageList";
import type { PageScope } from "./bindings/PageScope";
import type { ChangedFileView } from "./bindings/ChangedFileView";
import type { PurgeAnswer } from "./bindings/PurgeAnswer";
import type { RecoveredTexts } from "./bindings/RecoveredTexts";
import type { SinglePage } from "./bindings/SinglePage";
import type { WriteAnswer } from "./bindings/WriteAnswer";

export const pages = (scope: PageScope) =>
  ask<PageList>("pages", { scope });
// How each page's text begins; it follows the search index, so it can be a moment old.
export const pageExcerpts = () => ask<PageExcerpts>("page_excerpts");
export const pageBacklinks = (id: string) => ask<Backlinks>("page_backlinks", { id });
// Also one in "Recently deleted". Read it before `openNote`, which has the content.
export const page = (id: string) =>
  invoke<SinglePage>("page", { id });
export const deletedPages = () =>
  invoke<DeletedPageList>("deleted_pages");
export const createPage = (form: PageInput) =>
  invoke<PageAnswer>("create_page", { form });
export const renamePage = (id: string, title: string) =>
  invoke<PageAnswer>("rename_page", { id, title });
// Before `beforePageId`, else to the end. With a parent the subject is that of the parent.
export const movePage = (id: string, subjectId?: string, parentPageId?: string, beforePageId?: string) =>
  invoke<PageAnswer>("move_page", { id, subjectId, parentPageId, beforePageId });
export const starPage = (id: string, isStarred: boolean) =>
  invoke<PageAnswer>("star_page", { id, isStarred });
export const decoratePage = (id: string, icon?: string, paper?: string) =>
  invoke<PageAnswer>("decorate_page", { id, icon, paper });
export const setPageLanguages = (id: string, first: string, second?: string) =>
  invoke<PageAnswer>("set_page_languages", { id, first, second });
export const deletePage = (id: string) =>
  invoke<PageAnswer>("delete_page", { id });
export const restorePage = (id: string) =>
  invoke<PageAnswer>("restore_page", { id });
// For good, with its subpages. Ask first; `backups` of the deleted page says how many backups still have it.
// Before that, `changedFiles`: files of the page and its subpages that were changed in another program and not kept. Ask for each with
// `pages.purge.changed`, and send the `change` of each as `confirmed`. `unconfirmed`: something else was changed meanwhile, ask again.
export const purgePage = (id: string, confirmed: Array<string>) =>
  invoke<PurgeAnswer>("purge_page", { id, confirmed });
// Of a page in "Recently deleted". While there are any, the page also stays there after its thirty days.
export const changedFiles = (pageId: string) =>
  invoke<Array<ChangedFileView>>("changed_files", { pageId });
// Every `editor` answer is a new session: end it with `closeNote`.
export const openNote = (id: string) =>
  invoke<OpenedNote>("open_note", { id });
// After `stored`, that many operations of this session are on the disk; until then keep them, and send them again with the same IDs.
// `first` = how many operations of the session came before these. One call at a time. `isEdit` is false only for the empty paragraph
// that our own extension writes for the caret.
export const writeNote = (session: string, first: number, operations: Array<NoteOperationInput>) =>
  invoke<WriteAnswer>("write_note", { session, first, operations });
// The task and its block, both or neither. `operation` is the edit of the editor that inserted the block; it counts like one of
// `writeNote`. `taskId` is a new random UUID in upper case, which the block names. The page has to be the one of the session.
// Without an answer send all of it again: the task is created once. `idReused`: the ID belongs to another task.
export const createNoteTask = (session: string, first: number, operation: NoteOperationInput, taskId: string, pageId: string, blockId: string, form: TaskInput) =>
  invoke<NoteTaskAnswer>("create_note_task", { session, first, operation, taskId, pageId, blockId, form });
export const closeNote = (session: string) =>
  invoke<null>("close_note", { session });
export const noteHistory = (id: string) =>
  invoke<NoteHistory>("note_history", { id });
export const noteVersion = (id: string, number: number) =>
  invoke<NoteContent>("note_version", { id, number });
export const recoveredTexts = (id: string) =>
  invoke<RecoveredTexts>("recovered_texts", { id });
export const settleRecoveredText = (id: string, number: number, isInserted: boolean) =>
  invoke<boolean>("settle_recovered_text", { id, number, isInserted });
export const dictionaryWords = () =>
  invoke<DictionaryWords>("dictionary_words");
export const addDictionaryWord = (word: string, language: string) =>
  invoke<PageAnswer>("add_dictionary_word", { word, language });
export const removeDictionaryWord = (id: string) =>
  invoke<PageAnswer>("remove_dictionary_word", { id });

// Files in pages (docs/specs/EDITOR.md §2.5). A block may name a file only after `added`: file and record are on the disk then.
// A refusal is an answer with its reason. Adding is no step of `undo`: taking the block out again is that of the editor.
import type { AddFileAnswer } from "./bindings/AddFileAnswer";
import type { BeginAnswer } from "./bindings/BeginAnswer";
import type { CopyFilesAnswer } from "./bindings/CopyFilesAnswer";
import type { DiscardAnswer } from "./bindings/DiscardAnswer";
import type { FileAnswer } from "./bindings/FileAnswer";
import type { FileView } from "./bindings/FileView";
import type { OpenFileAnswer } from "./bindings/OpenFileAnswer";
import type { PickAnswer } from "./bindings/PickAnswer";
import type { CalendarChoice } from "./bindings/CalendarChoice";
import type { CalendarPreview } from "./bindings/CalendarPreview";
import type { PickCalendarAnswer } from "./bindings/PickCalendarAnswer";
import type { PieceAnswer } from "./bindings/PieceAnswer";

// `/image` and `/file`: Rust shows the dialog. Then `finishUpload` for each file, one after the other, with `uploadProgress` beside it.
/** A calendar file: Rust asks for it and keeps what it read. `choices`: one for each of its single events. */
export const pickCalendar = (name: string, noSchool: string, language: string) =>
  invoke<PickCalendarAnswer>("pick_calendar", { name, noSchool, language });
export const previewCalendar = (id: string, choices: CalendarChoice[]) =>
  invoke<CalendarPreview>("preview_calendar", { id, choices });
export const importCalendar = (id: string, choices: CalendarChoice[]) =>
  invoke<EditAnswer>("import_calendar", { id, choices });

export const pickFiles = (pageId: string, onlyPictures: boolean) =>
  invoke<PickAnswer>("pick_files", { pageId, onlyPictures });
// Dropped or pasted: `uploadPiece` with at most 4 MB each, in base64, `at` = the bytes before it; then `finishUpload`. Sixteen files at a
// time. After a refused piece the upload is over, except after `wrongPlace`.
export const beginUpload = (pageId: string, fileName: string) =>
  invoke<BeginAnswer>("begin_upload", { pageId, fileName });
export const uploadPiece = (upload: string, at: number, piece: string) =>
  invoke<PieceAnswer>("upload_piece", { upload, at, piece });
export const uploadProgress = (upload: string) =>
  invoke<PieceAnswer>("upload_progress", { upload });
export const finishUpload = (upload: string) =>
  invoke<AddFileAnswer>("finish_upload", { upload });
// Also when the note is closed. Files of `pickFiles` that are not wanted any more, too.
export const cancelUpload = (upload: string) =>
  invoke<null>("cancel_upload", { upload });
// What the blocks of a page mean with their IDs, in the same order; `null` = no such record here.
export const pageFiles = (pageId: string, ids: Array<string>) =>
  invoke<Array<FileView | null>>("page_files", { pageId, ids });
// Before blocks from another page are pasted: the page gets records of its own, and the blocks have to name those.
export const copyFiles = (pageId: string, ids: Array<string>) =>
  invoke<CopyFilesAnswer>("copy_files", { pageId, ids });
// In its default program. Rust asks before programs, scripts and shortcuts, in the language of the interface.
export const openFile = (pageId: string, id: string, language: string) =>
  invoke<OpenFileAnswer>("open_file", { pageId, id, language });
export const showFile = (pageId: string, id: string) =>
  invoke<FileAnswer>("show_file", { pageId, id });
// "Save a copy": Rust shows the dialog.
export const saveFile = (pageId: string, id: string) =>
  invoke<FileAnswer>("save_file", { pageId, id });
// For `hasNewVersion`. `discarded` names files beside the copy that are still there: say so. After `added` put the new ID into the block, as one step of the editor's undo.
export const keepNewVersion = (pageId: string, id: string) =>
  invoke<AddFileAnswer>("keep_new_version", { pageId, id });
export const discardNewVersion = (pageId: string, id: string) =>
  invoke<DiscardAnswer>("discard_new_version", { pageId, id });

import type { PackError } from "./bindings/PackError";
import type { SpellCheck } from "./bindings/SpellCheck";
import type { SpellStatus } from "./bindings/SpellStatus";
import type { Suggestions } from "./bindings/Suggestions";

// Spell-check. `languages`: the note's first and, if it has one, its second. At most 2,000 words at a time, without code, formulas and
// addresses; the answer names the wrong ones by their place, and as `unchecked` those it did not get to: show no mark there, and ask for them at most once more. Do not wait for it with anything: the first answer of a language comes after
// its dictionary is loaded. Words of `addDictionaryWord` count from the next call on, in notes with their language; those of `spellIgnore` in all.
export const spellCheck = (languages: Array<string>, words: Array<string>) =>
  invoke<SpellCheck>("spell_check", { languages, words });
// For one marked word, when its menu opens. Can take seconds on a busy computer: show the menu first.
export const spellSuggest = (languages: Array<string>, word: string) =>
  invoke<Suggestions>("spell_suggest", { languages, word });
// Until the app is started again. False: that was no word.
export const spellIgnore = (word: string) =>
  invoke<boolean>("spell_ignore", { word });
// For Settings. Ask again every half second while a pack is `downloading`.
export const spellStatus = () => invoke<SpellStatus>("spell_status");
export const spellTurn = (isOn: boolean) =>
  invoke<SpellStatus>("spell_turn", { isOn });
// Only after the student's own click, with the size shown.
export const spellInstall = (language: string) =>
  invoke<SpellStatus>("spell_install", { language });
export const spellCancel = (language: string) =>
  invoke<SpellStatus>("spell_cancel", { language });
// The dictionary is not used any more in any case; an error says that its files are still there.
export const spellRemove = (language: string) =>
  invoke<PackError | null>("spell_remove", { language });

// Export of a note (lib/formats): Rust asks where, writes the text (or, if `isBinary`, the bytes of the base64) there and
// the named files into a new folder beside it, whose name replaces `folder` in the text.
export const exportFile = (pageId: string, fileName: string, extension: string, data: string, isBinary: boolean, folder: string, ids: Array<string>, names: Array<string>) =>
  invoke<FileAnswer>("export_file", { pageId, fileName, extension, data, isBinary, folder, ids, names });
import type { PdfAnswer } from "./bindings/PdfAnswer";
// Paper: what lib/formats/print.ts has put into the window's page, in millimetres. False: it did not open.
export const printPage = (width: number, height: number, margin: number) => invoke<boolean>("print_page", { width, height, margin });
/** The bytes as base64. */
export const pagePdf = (width: number, height: number, margin: number) => invoke<PdfAnswer>("page_pdf", { width, height, margin });
/** A picture of a page as a data address, to be put inside an export. */
export const pagePicture = (pageId: string, id: string) => invoke<string | null>("page_picture", { pageId, id });
