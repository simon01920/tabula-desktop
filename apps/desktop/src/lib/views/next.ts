import type { LessonView } from "../bindings/LessonView";
import { timetableWeek } from "../commands";
import { addDays } from "./format";

/** The next lessons of a subject, from now on; cancelled ones are left out. Looks `weeks` ahead. */
export async function nextLessons(subjectId: string, now: number, today: string, count = 1, weeks = 4): Promise<LessonView[]> {
  const found: LessonView[] = [];
  for (let step = 0; step < weeks && found.length < count; step++) {
    const { week } = await timetableWeek(addDays(today, step * 7));
    found.push(...(week?.days.flatMap((day) => day.lessons) ?? []).filter((lesson) => lesson.subject.id === subjectId && lesson.status !== "cancelled" && lesson.start > now));
  }
  return found.slice(0, count);
}
