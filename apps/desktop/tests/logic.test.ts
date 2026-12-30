// Run: node --test apps/desktop/tests/*.test.ts (Node strips the types; no test dependency).
import assert from "node:assert/strict";
import { test } from "node:test";
import type { LessonView } from "../src/lib/bindings/LessonView.ts";
import type { WeekView } from "../src/lib/bindings/WeekView.ts";
import { translate } from "../src/lib/i18n/core.ts";
import { stepDate } from "../src/lib/views/format.ts";
import { arrowTarget, columns, dayCells, lanes, textOn } from "../src/lib/views/logic.ts";

const lesson = (periodNumber: number | null, span = 1, startTime = "08:00", endTime = "08:45") =>
  ({ periodNumber, span, startTime, endTime }) as LessonView;
const period = (number: number, startTime: string, endTime: string) => ({ id: `${number}`, number, label: null, kind: "lesson", startTime, endTime });
const periods = [period(1, "08:00", "08:45"), period(2, "08:55", "09:40"), period(3, "10:00", "10:45"), period(4, "10:55", "11:40")];
const shape = (cells: ReturnType<typeof dayCells>) => cells.map((c) => [c.col, c.span, c.lessons.length]);

test("breaks are not columns", () => {
  const week = { periods: [...periods, { ...period(1, "09:40", "10:00"), number: null, kind: "break" }], days: [] };
  assert.equal(columns(week as unknown as WeekView).length, 4);
});

test("free cells, a double lesson, overlaps and a lesson without a period", () => {
  assert.deepEqual(shape(dayCells([lesson(2, 2)], periods)), [[0, 1, 0], [1, 2, 1], [3, 1, 0]]);
  assert.deepEqual(shape(dayCells([lesson(1, 2), lesson(2)], periods)), [[0, 2, 2], [2, 1, 0], [3, 1, 0]]);
  assert.deepEqual(shape(dayCells([lesson(null, 1, "10:05", "10:40")], periods))[2], [2, 1, 1]);
  assert.deepEqual(shape(dayCells([lesson(4, 3)], periods)).at(-1), [3, 1, 1]);
});

test("overlapping time blocks share the width", () => {
  const out = lanes([lesson(1, 1, "08:00", "09:00"), lesson(1, 1, "08:30", "09:15"), lesson(2, 1, "10:00", "10:45")]);
  assert.deepEqual(out.map((item) => [item.lane, item.of]), [[0, 2], [1, 2], [0, 1]]);
});

test("arrows move to the neighbouring cell, into and past a wide one", () => {
  const at = (r: number, c: number, cs = 1) => ({ r, c, rs: 1, cs });
  const cells = [at(0, 0), at(0, 1, 2), at(0, 3), at(1, 0), at(1, 1), at(1, 2), at(1, 3)];
  assert.equal(arrowTarget(cells, 1, "ArrowRight"), 2);
  assert.equal(arrowTarget(cells, 5, "ArrowUp"), 1);
  assert.equal(arrowTarget(cells, 1, "ArrowDown"), 4);
  assert.equal(arrowTarget(cells, 0, "ArrowLeft"), null);
  assert.equal(arrowTarget(cells, 0, "a"), null);
});

test("every lesson of a crowded slot stays and is reachable, in both orientations", () => {
  const four = [lesson(1), lesson(1), lesson(1), lesson(1)];
  assert.deepEqual(shape(dayCells(four, periods))[0], [0, 1, 4]);
  const at = (r: number, c: number, lane = 0) => ({ r, c, rs: 1, cs: 1, lane });
  // A stack at row 1 with a neighbour above, below and to the right.
  const cells = [at(0, 0), at(1, 0, 0), at(1, 0, 1), at(1, 0, 2), at(1, 0, 3), at(2, 0), at(1, 1)];
  const walk = (from: number, key: string, times: number) => {
    const seen = [from];
    for (let i = 0; i < times; i++) seen.push(arrowTarget(cells, seen.at(-1)!, key)!);
    return seen;
  };
  assert.deepEqual(walk(0, "ArrowDown", 5), [0, 1, 2, 3, 4, 5]);
  assert.deepEqual(walk(5, "ArrowUp", 5), [5, 4, 3, 2, 1, 0]);
  assert.equal(arrowTarget(cells, 3, "ArrowRight"), 6);
  assert.equal(arrowTarget(cells, 6, "ArrowLeft"), 1);
});

test("quick week steps add up, and start from today", () => {
  let asked: string | undefined;
  for (let click = 0; click < 3; click++) asked = stepDate(asked, "2026-10-13", 7);
  assert.equal(asked, "2026-11-03");
  assert.equal(stepDate(undefined, "2026-10-13", -7), "2026-10-06");
});

test("text on a subject colour", () => {
  assert.equal(textOn("#FDD835"), "#000000");
  assert.equal(textOn("#0B2545"), "#FFFFFF");
});

test("plural forms for 1, 2, 5 and 1.5", () => {
  assert.equal(translate("sk", "lesson.badge.tasks", 1), "1 úloha");
  assert.equal(translate("sk", "lesson.badge.tasks", 2), "2 úlohy");
  assert.equal(translate("sk", "lesson.badge.tasks", 5), "5 úloh");
  assert.equal(translate("sk", "lesson.badge.tasks", 1.5), "1,5 úlohy");
  assert.equal(translate("en", "lesson.badge.tasks", 1), "1 task");
  assert.equal(translate("en", "absences.line.under", 1, 3, 2), "1 of 3 · 2 left");
});
