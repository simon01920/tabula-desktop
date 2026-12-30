// Questions put together from several commands, for the views and for what is loaded ahead (lib/shell/launch.ts).
import type { AbsenceRecordView } from "../bindings/AbsenceRecordView";
import type { LessonView } from "../bindings/LessonView";
import { absenceList, exams, gradeForm, timetableWeek } from "../commands";
import { addDays } from "./format";
import { lessonIdOf } from "./logic";

/** Which exam a grade is for stands in its form only. */
export async function gradedExams() {
  const all = (await exams("all")).grades.grades;
  const forms = await Promise.all(all.map((grade) => gradeForm(grade.id)));
  return all.map((grade, index) => ({ grade, form: forms[index] }));
}

export type Missed = AbsenceRecordView & { lesson?: LessonView };
/** The records; when a lesson was, and who teaches it, comes from the weeks they are in. */
export async function missedLessons(): Promise<Missed[]> {
  const { records } = await absenceList();
  const mondays = [...new Set(records.map(({ date }) => addDays(date, -((new Date(`${date}T00:00Z`).getUTCDay() + 6) % 7))))];
  const weeks = await Promise.all(mondays.map((date) => timetableWeek(date)));
  const lessons = weeks.flatMap(({ week }) => week?.days.flatMap((day) => day.lessons) ?? []);
  return records.map((record) => ({ ...record, lesson: lessons.find((lesson) => lesson.date === record.date && lessonIdOf(lesson.id) === record.lessonId) }));
}
