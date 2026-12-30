// The pure part of the lesson countdown (docs/DESIGN_SYSTEM.md §8.20): what to show, from the day's data alone.
import type { LessonView } from "../bindings/LessonView";
import type { Today } from "../bindings/Today";

export type Countdown = {
  /** The lesson that runs; in a break, the one that comes. */
  lesson: LessonView;
  isBreak: boolean;
  /** Whole minutes, rounded up: the last one reads 1. */
  minutes: number;
  /** The part that has passed, 0 to 1. It steps with the minutes. */
  passed: number;
  /** The last five minutes of a lesson. */
  isLast: boolean;
};

/** Nothing outside lessons and the breaks between them. `lessons`: today's, to know when the break began. */
export function countdown(today: Today | undefined, lessons: LessonView[]): Countdown | undefined {
  const isBreak = today?.state === "break";
  const lesson = isBreak ? today.next : today?.state === "inLesson" ? today.current : null;
  const left = isBreak ? today.untilNextMs : today?.remainingMs;
  if (!lesson || left == null || left <= 0) return undefined;
  const ended = lessons.filter((item) => item.status !== "cancelled" && item.end <= lesson.start - left).map((item) => item.end);
  const length = isBreak ? (ended.length ? lesson.start - Math.max(...ended) : 0) : lesson.end - lesson.start;
  const minutes = Math.ceil(left / 60_000);
  const passed = length > 0 ? Math.min(1, Math.max(0, 1 - (minutes * 60_000) / length)) : 0;
  return { lesson, isBreak, minutes, passed, isLast: !isBreak && minutes <= 5 };
}

/** How many subjects stay when the list must fit into `room` pixels, with the row "N more" after them; at least three. */
export function subjectsThatFit(count: number, room: number, row = 28): number {
  if (count * row <= room) return count;
  const shown = Math.max(3, Math.floor(room / row) - 1);
  return count - shown < 2 ? count : shown;
}
