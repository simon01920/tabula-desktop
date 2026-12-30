// Pure view logic: grid layout, overlap lanes, arrow keys, subject colour and code.
import type { LessonView } from "../bindings/LessonView";
import type { PeriodView } from "../bindings/PeriodView";
import type { SubjectView } from "../bindings/SubjectView";
import type { WeekView } from "../bindings/WeekView";
import { addDays } from "./format.ts";

export const minutes = (time: string) => Number(time.slice(0, 2)) * 60 + Number(time.slice(3, 5));

export type Column = { id?: string; number: number | null; label: string | null; startTime: string; endTime: string };
/** `lessons` is empty for a free cell. */
export type Cell = { col: number; span: number; lessons: LessonView[] };

/** The lesson periods of the default bell schedule; without one, the distinct lesson times of the week. */
export function columns(week: WeekView): Column[] {
  const periods: PeriodView[] = week.periods.filter((period) => period.kind === "lesson");
  if (periods.length) return periods;
  const times = new Map<string, Column>();
  for (const lesson of week.days.flatMap((day) => day.lessons)) {
    times.set(lesson.startTime, { number: null, label: null, startTime: lesson.startTime, endTime: lesson.endTime });
  }
  return [...times.values()].sort((a, b) => minutes(a.startTime) - minutes(b.startTime));
}

/** By period number; a lesson without one goes to the column it overlaps most, else the nearest. */
function columnOf(lesson: LessonView, cols: Column[]): number {
  const numbered = cols.findIndex((col) => col.number !== null && col.number === lesson.periodNumber);
  if (numbered >= 0) return numbered;
  const overlap = (col: Column) =>
    Math.min(minutes(lesson.endTime), minutes(col.endTime)) - Math.max(minutes(lesson.startTime), minutes(col.startTime));
  return cols.reduce((best, col, index) => (overlap(col) > overlap(cols[best]) ? index : best), 0);
}

/** One day's cells covering every column; lessons that share a column share a cell. */
export function dayCells(lessons: LessonView[], cols: Column[]): Cell[] {
  if (!cols.length) return [];
  const placed = lessons
    .map((lesson) => {
      const col = columnOf(lesson, cols);
      return { col, span: Math.min(Math.max(lesson.span, 1), cols.length - col), lesson };
    })
    .sort((a, b) => a.col - b.col);
  const cells: Cell[] = [];
  let end = 0;
  for (const { col, span, lesson } of placed) {
    const last = cells.at(-1);
    if (last && col < end) {
      last.lessons.push(lesson);
      last.span = Math.max(last.span, col + span - last.col);
    } else {
      for (let free = end; free < col; free++) cells.push({ col: free, span: 1, lessons: [] });
      cells.push({ col, span, lessons: [lesson] });
    }
    end = cells.at(-1)!.col + cells.at(-1)!.span;
  }
  for (let free = end; free < cols.length; free++) cells.push({ col: free, span: 1, lessons: [] });
  return cells;
}

/** Side-by-side lanes for overlapping time blocks. `group` counts the blocks that hang together. */
export function lanes(lessons: LessonView[]): { lesson: LessonView; lane: number; of: number; group: number }[] {
  const out: { lesson: LessonView; lane: number; of: number; group: number }[] = [];
  let count = 0;
  let group: typeof out = [];
  let ends: number[] = [];
  let groupEnd = 0;
  const close = () => {
    for (const item of group) item.of = ends.length;
    out.push(...group);
    count++;
    group = [];
    ends = [];
  };
  for (const lesson of [...lessons].sort((a, b) => minutes(a.startTime) - minutes(b.startTime))) {
    const start = minutes(lesson.startTime);
    const end = minutes(lesson.endTime);
    if (group.length && start >= groupEnd) close();
    let lane = ends.findIndex((laneEnd) => laneEnd <= start);
    if (lane < 0) lane = ends.length;
    ends[lane] = end;
    group.push({ lesson, lane, of: 1, group: count });
    groupEnd = Math.max(groupEnd, end);
  }
  close();
  return out;
}

/** `lane` orders the lessons stacked in one cell. */
export type Spot = { r: number; c: number; rs: number; cs: number; lane?: number };

/** The cell an arrow key leads to: the nearest one in that direction, preferring the same row or column. */
export function arrowTarget(cells: Spot[], from: number, key: string): number | null {
  const horizontal = key === "ArrowLeft" || key === "ArrowRight";
  if (!horizontal && key !== "ArrowUp" && key !== "ArrowDown") return null;
  const sign = key === "ArrowRight" || key === "ArrowDown" ? 1 : -1;
  const here = cells[from];
  const lane = (spot: Spot) => spot.lane ?? 0;
  // Up and down walk the lessons of a stacked cell before leaving it.
  if (!horizontal) {
    const stacked = cells.findIndex((cell) => cell.r === here.r && cell.c === here.c && lane(cell) === lane(here) + sign);
    if (stacked >= 0) return stacked;
  }
  let best: number | null = null;
  let bestScore = Infinity;
  cells.forEach((cell, index) => {
    const along = horizontal ? cell.c - here.c : cell.r - here.r;
    if (along * sign <= 0) return;
    const across = horizontal
      ? Math.max(cell.r - here.r, here.r - (cell.r + cell.rs - 1), 0)
      : Math.max(cell.c - here.c, here.c - (cell.c + cell.cs - 1), 0);
    // Entering a stack from below lands on its last lesson, else on its first.
    const score = across * 1e6 + along * sign * 1e3 + (key === "ArrowUp" ? -lane(cell) : lane(cell));
    if (score < bestScore) [best, bestScore] = [index, score];
  });
  return best;
}

const luminance = (hex: string) => {
  const [r, g, b] = [1, 3, 5].map((at) => {
    const c = parseInt(hex.slice(at, at + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
/** Black or white, whichever contrasts more with the fill (at least 4.5:1 for any colour). */
export function textOn(fill: string): "#000000" | "#FFFFFF" {
  const l = luminance(fill);
  return (l + 0.05) / 0.05 >= 1.05 / (l + 0.05) ? "#000000" : "#FFFFFF";
}
export const shortCode = (subject: SubjectView) => subject.shortName ?? subject.name.slice(0, 3);
export const symbolOf = (subject: SubjectView) => subject.emoji ?? "";
/** Up to four characters for a timetable's tile: the class in its name ("2.B"), else its emoji, else two letters. */
export function workspaceMark({ name, emoji }: { name: string; emoji: string | null }): string {
  const code = name.split(/\s+/).find((word) => word.length >= 2 && word.length <= 4 && /\d.*\p{L}|\p{L}.*\d/u.test(word));
  return code ?? emoji ?? name.slice(0, 2);
}

/** The weekly lesson behind an occurrence; one that was added to a single day has none. */
export const lessonIdOf = (occurrence: string) => /^lesson:([^:]+):/.exec(occurrence)?.[1];

/** The days of a month in whole weeks from Monday. `start`: its first day. */
export function monthDays(start: string): string[] {
  const before = (new Date(`${start}T00:00Z`).getUTCDay() + 6) % 7;
  const length = Number(addDays(`${addDays(start, 31).slice(0, 8)}01`, -1).slice(8));
  return Array.from({ length: Math.ceil((before + length) / 7) * 7 }, (_, index) => addDays(start, index - before));
}

/**
 * How many weeks to go to the nearest week `wanted` of a cycle, from the week `shown`. Of two that are equally near,
 * the one nearer to today; `ahead` is how many weeks the shown week is after today's.
 */
export function weeksTo(wanted: number, shown: number, length: number, ahead: number): number {
  const later = (((wanted - shown) % length) + length) % length;
  const earlier = later - length;
  if (!later || later < -earlier) return later;
  if (-earlier < later) return earlier;
  return Math.abs(ahead + earlier) < Math.abs(ahead + later) ? earlier : later;
}

export const plain = (text: string) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
/** The subject a typed line names: by its short name, or by its name without the ending ("na hodinu biológie"). */
export function guessSubject<T extends SubjectView>(text: string, subjects: T[]): T | undefined {
  const words = plain(text).split(/[^\p{L}\p{N}]+/u);
  return subjects.find((subject) => {
    const [first] = plain(subject.name).split(/\s+/);
    const code = plain(subject.shortName ?? "");
    return words.some((word) => (code.length > 1 && word === code) || word === first || (first.length > 5 && word.startsWith(first.slice(0, -1))));
  });
}

type Counted = { level: "noAllowance" | "under" | "reached" | "exceeded"; count: number; difference: number | null };
/** Nearest to the limit first: over it, at it, below it; those without a limit by how much was missed. */
export function bySeverity<T extends Counted>(groups: T[]): T[] {
  const order = ["exceeded", "reached", "under", "noAllowance"];
  return groups.toSorted((a, b) => {
    const level = order.indexOf(a.level) - order.indexOf(b.level);
    if (level) return level;
    const difference = (a.difference ?? 0) - (b.difference ?? 0);
    return (a.level === "exceeded" ? -difference : difference) || b.count - a.count;
  });
}
type Course = { subject: SubjectView | null; lessonType: string | null; count: number; allowance: number | null; level: "noAllowance" | "under" | "reached" | "exceeded"; difference: number | null };
/** Counted overall: a subject's lesson types together, without a limit, the most missed first. */
export function bySubject(groups: Course[]): Course[] {
  const found: Course[] = [];
  for (const { subject, count } of groups) {
    const same = found.find((item) => item.subject?.id === subject?.id);
    if (same) same.count += count;
    else found.push({ subject, lessonType: null, count, allowance: null, level: "noAllowance", difference: null });
  }
  return found.sort((a, b) => b.count - a.count);
}

/** In this computer's zone, also on the days when the clocks change. */
export const untilMidnight = (now: number) => new Date(now).setHours(24, 0, 0, 0) - now;
