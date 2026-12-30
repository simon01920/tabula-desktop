// The only place the interface calls into Rust. One function per command: first those that only read, then those that change the planner.
// A rejected call carries a CommandError; only an argument of the wrong type is refused by Tauri with a plain text.
import { invoke } from "@tauri-apps/api/core";
import type { AbsenceAnswer } from "./bindings/AbsenceAnswer";
import type { AppInfo } from "./bindings/AppInfo";
import type { Exams } from "./bindings/Exams";
import type { LessonDetail } from "./bindings/LessonDetail";
import type { Library } from "./bindings/Library";
import type { ReminderStatus } from "./bindings/ReminderStatus";
import type { SearchAnswer } from "./bindings/SearchAnswer";
import type { TaskList } from "./bindings/TaskList";
import type { Today } from "./bindings/Today";
import type { WeekAnswer } from "./bindings/WeekAnswer";

export const appInfo = () => invoke<AppInfo>("app_info");
export const today = () => invoke<Today>("today");
export const timetableWeek = (date?: string, timetableId?: string) =>
  invoke<WeekAnswer>("timetable_week", { date, timetableId });
export const lessonDetail = (occurrenceId: string, date: string, timetableId?: string) =>
  invoke<LessonDetail>("lesson_detail", { occurrenceId, date, timetableId });
export const tasks = (subjectId?: string, kind?: string) => invoke<TaskList>("tasks", { subjectId, kind });
export const exams = (gradePeriod?: "term" | "schoolYear" | "all") => invoke<Exams>("exams", { gradePeriod });
export const absences = () => invoke<AbsenceAnswer>("absences");
export const library = () => invoke<Library>("library");
export const reminderStatus = () => invoke<ReminderStatus>("reminder_status");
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

export const taskForm = (id: string) => invoke<TaskInput>("task_form", { id });
export const createTask = (form: TaskInput) => invoke<EditAnswer>("create_task", { form });
export const updateTask = (id: string, opened: TaskInput, form: TaskInput) =>
  invoke<EditAnswer>("update_task", { id, opened, form });
export const deleteTask = (id: string) => invoke<EditAnswer>("delete_task", { id });
export const toggleTaskDone = (id: string, isDone: boolean) =>
  invoke<EditAnswer>("toggle_task_done", { id, isDone });

export const examForm = (id: string) => invoke<ExamInput>("exam_form", { id });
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

export const lessonForm = (id: string) => invoke<LessonInput>("lesson_form", { id });
export const createLesson = (timetableId: string, form: LessonInput) =>
  invoke<EditAnswer>("create_lesson", { timetableId, form });
export const updateLesson = (id: string, opened: LessonInput, form: LessonInput) =>
  invoke<EditAnswer>("update_lesson", { id, opened, form });
export const deleteLesson = (id: string) => invoke<EditAnswer>("delete_lesson", { id });

export const dayChanges = (timetableId: string) => invoke<DayChangeList>("day_changes", { timetableId });
export const createDayChange = (timetableId: string, date: string, change: DayChangeInput) =>
  invoke<EditAnswer>("create_day_change", { timetableId, date, change });
export const deleteDayChange = (id: string) => invoke<EditAnswer>("delete_day_change", { id });
// The lesson ID is the middle part of an occurrence `lesson:<id>:<date>`.
export const setAbsence = (lessonId: string, date: string, isAbsent: boolean) =>
  invoke<EditAnswer>("set_absence", { lessonId, date, isAbsent });

export const termsForm = (timetableId: string) => invoke<TermsInput>("terms_form", { timetableId });
export const saveTerms = (timetableId: string, opened: TermsInput, form: TermsInput) =>
  invoke<EditAnswer>("save_terms", { timetableId, opened, form });

export const timetableForm = (id: string) => invoke<TimetableInput>("timetable_form", { id });
export const createTimetable = (form: NewTimetableInput) => invoke<EditAnswer>("create_timetable", { form });
export const updateTimetable = (id: string, opened: TimetableInput, form: TimetableInput, bellName: string) =>
  invoke<EditAnswer>("update_timetable", { id, opened, form, bellName });
export const deleteTimetable = (id: string) => invoke<EditAnswer>("delete_timetable", { id });

export const undo = () => invoke<UndoAnswer>("undo");
export const redo = () => invoke<UndoAnswer>("redo");
export const canUndoRedo = () => invoke<UndoHistory>("can_undo_redo");
