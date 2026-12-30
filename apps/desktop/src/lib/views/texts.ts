// Phrases that several views build from the data.
import type { DueInput } from "../bindings/DueInput";
import type { LessonView } from "../bindings/LessonView";
import type { RotationView } from "../bindings/RotationView";
import type { TaskView } from "../bindings/TaskView";
import { region, t } from "../i18n/index.svelte";
import { daysBetween, formatDate, formatTime, inDays, upperFirst } from "./format";
import { lessonIdOf } from "./logic";

/** "Room 214"; a room that has a name of its own ("Lab CHE") stands alone. */
export const roomText = (room: string) => (/^\d/.test(room) ? `${t("timetable.detail.field.room")} ${room}` : room);

export const rotationName = ({ kind, index, label }: RotationView) =>
  kind === "day"
    ? (label ?? t("timetable.cycle.numberedDay", index))
    : label
      ? t("timetable.cycle.namedWeek", label)
      : t("timetable.cycle.numberedWeek", index);

/** "Tomorrow", "Yesterday", else "Thursday 15 October". */
export function dayText(date: string, today?: string, options: Intl.DateTimeFormatOptions = { weekday: "long", day: "numeric", month: "long" }): string {
  const days = today ? daysBetween(today, date) : NaN;
  if (Math.abs(days) <= 1) return upperFirst(region(), inDays(region(), days));
  return upperFirst(region(), formatDate(region(), date, options));
}
/** "Period 4", the period's own name, or nothing for a lesson with free times. */
export const periodText = ({ periodNumber, periodLabel }: Pick<LessonView, "periodNumber" | "periodLabel">) =>
  periodNumber !== null ? t("timetable.detail.period", periodNumber) : (periodLabel ?? "");
/** The last column of a task row. `long`: with the day also for today and tomorrow. */
export function dueText(task: TaskView, today: string, long = false): string {
  if (!task.dueDate) return "";
  const time = task.studyStart ?? task.dueTime;
  const days = daysBetween(today, task.dueDate);
  if (days < 0) return task.group === "overdue" ? t("tasks.daysLate", -days) : formatDate(region(), task.dueDate);
  if (days <= 1 && !long) return time ? formatTime(region(), time) : t("tasks.anyTime");
  return [formatDate(region(), task.dueDate, long && time ? { weekday: "short" } : undefined), long && time && formatTime(region(), time)].filter(Boolean).join(", ");
}
/** A due date as the form has it. `next`: the date of the subject's next lesson, when it is known. */
export function dueChoice(due: DueInput, today: string, next?: string): string {
  if (due.kind === "nextLesson") return next ? `${t("today.header.nextLesson")}, ${formatDate(region(), next)}` : t("today.header.nextLesson");
  if (due.kind === "none" || due.kind === "unknown") return t("tasks.section.noDate");
  const day = Math.abs(daysBetween(today, due.date)) <= 1 ? dayText(due.date, today) : formatDate(region(), due.date);
  return due.kind === "dateTime" ? `${day}, ${formatTime(region(), due.time)}` : day;
}
/** Where "Add homework" on a lesson leads: due at that lesson, or at the next one once it has begun. */
export function homeworkQuery(lesson: LessonView, now: number): string {
  const query = new URLSearchParams({ new: "homework", subject: lesson.subject.id });
  if (lesson.start > now) {
    query.set("date", lesson.date);
    const id = lessonIdOf(lesson.id);
    if (id) query.set("lesson", id);
  }
  return `?${query}`;
}
