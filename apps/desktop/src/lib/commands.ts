// The only place the interface calls into Rust. One function per command; all of them only read.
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
