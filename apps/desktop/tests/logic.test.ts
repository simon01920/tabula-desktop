// Run: node --test apps/desktop/tests/*.test.ts (Node strips the types; no test dependency).
import assert from "node:assert/strict";
import { test } from "node:test";
import type { LessonView } from "../src/lib/bindings/LessonView.ts";
import type { WeekView } from "../src/lib/bindings/WeekView.ts";
import { readFileSync, readdirSync } from "node:fs";
import { errorKey, firstWeekday, languages, pickLocale, texts, translate, type Locale } from "../src/lib/i18n/core.ts";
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
  assert.equal(translate("en", "absences.line.used", 3, 1, 2), "1 of 3 absences used · 2 remaining");
});

const locales = Object.keys(languages) as Locale[];

test("every key has every language, or is flagged as an English stand-in", () => {
  for (const [key, entry] of Object.entries(texts)) {
    for (const locale of locales) {
      assert.ok(entry[locale], `${key} lacks ${locale}`);
      if (entry.untranslated?.includes(locale)) assert.deepEqual(entry[locale], entry.en, `${key} ${locale} is not the English text`);
    }
  }
});

test("plural texts hold every category their language needs", () => {
  for (const [key, entry] of Object.entries(texts)) {
    if (typeof entry.en === "string") continue;
    for (const locale of locales.filter((name) => !entry.untranslated?.includes(name))) {
      for (const category of new Intl.PluralRules(locale).resolvedOptions().pluralCategories) {
        // The mobile catalogue has no French "many" (exact millions only); "other" stands in.
        if (locale === "fr" && category === "many") continue;
        assert.ok((entry[locale] as Record<string, string>)[category], `${key} ${locale} lacks "${category}"`);
      }
    }
  }
});

test("plural choice follows the language, not English", () => {
  const tasks = (locale: Locale, n: number) => translate(locale, "lesson.badge.tasks", n);
  assert.notEqual(tasks("pl", 2), tasks("pl", 5));
  assert.equal(tasks("uk", 21).replace("21", "1"), tasks("uk", 1));
  assert.equal(translate("uk", "absences.untracked", 21), "21 absences are not tracked.");
});

test("the system language picks ours, else English", () => {
  const cases = [["de-AT", "de"], ["sr-RS", "sr"], ["sr-Latn-RS", "sr-Latn"], ["zh-CN", "zh-Hans"], ["zh-TW", "en"], ["es-ES", "en"]];
  for (const [tag, locale] of cases) assert.equal(pickLocale([tag]), locale, tag);
  assert.equal(pickLocale(["es-ES", "hu-HU"]), "hu");
  const script = (locale: Locale) => new Intl.DateTimeFormat(languages[locale][1], { weekday: "long" }).format(0);
  assert.match(script("sr"), /\p{Script=Cyrillic}/u);
  assert.match(script("sr-Latn"), /^[\p{Script=Latin}]+$/u);
  assert.match(script("zh-Hans"), /\p{Script=Han}/u);
});

test("every key the views use exists", () => {
  // Built keys: each family and the values it can take. A new family fails until it is listed.
  const families: Record<string, string> = {
    "exams.segment": "upcoming history",
    "tasks.kind": "homework assignment todo study",
    "tasks.section": "overdue today thisWeek later noDate completed",
    "timetable.view": "grid timeBlocks day tiles list",
    "lesson.badge": "absent exam",
  };
  const keys = Object.entries(families).flatMap(([family, values]) => values.split(" ").map((value) => `${family}.${value}`));
  const source = new URL("../src/", import.meta.url);
  const spaces = new Set([...Object.keys(texts).map((key) => key.split(".")[0]), "nav", "error"]);
  const notKeys = ["lesson.status", "schedule.change", "tasks.kind", "tasks.priority", "exams.kind", "timetable.turned", "timetable.view"];
  for (const folder of ["lib/views/", "routes/"]) {
    for (const file of readdirSync(new URL(folder, source), { recursive: true, encoding: "utf8" }).filter((name) => /\.(svelte|ts)$/.test(name))) {
      const code = readFileSync(new URL(folder + file.replaceAll("\\", "/"), source), "utf8");
      for (const [, key] of code.matchAll(/["'`]([a-zA-Z]\w*(?:\.\w+)+)["'`]/g)) {
        if (spaces.has(key.split(".")[0]) && !notKeys.includes(key)) keys.push(key);
      }
      for (const [, family] of code.matchAll(/`([a-zA-Z]+\.[a-zA-Z.]+)\.\$\{/g)) assert.ok(families[family], `${file}: unlisted key family ${family}`);
    }
  }
  const codes = readFileSync(new URL("lib/bindings/ErrorCode.ts", source), "utf8").split("=")[1].matchAll(/"(\w+)"/g);
  for (const [, code] of codes) assert.ok(errorKey(code) !== "store.problem.other.title" || code === "storageUnavailable", `no text for error ${code}`);
  for (const key of keys) assert.ok(texts[key], `${key} is used but has no text`);
});

test("every language keeps the placeholders", () => {
  const found = (text: string) => {
    let next = 0;
    return [...text.matchAll(/%(?:(\d+)\$)?(lld|@)/g)].map(([, position, type]) => `${position ?? ++next}${type}`).sort().join();
  };
  for (const [key, entry] of Object.entries(texts)) {
    const wanted = found(typeof entry.en === "string" ? entry.en : entry.en.other!);
    for (const locale of locales) {
      for (const form of Object.values(typeof entry[locale] === "string" ? { other: entry[locale] } : entry[locale]!)) {
        assert.equal(found(form), wanted, `${key} ${locale}: ${form}`);
      }
    }
  }
});

test("an English stand-in is flagged and listed per language", () => {
  const list = readFileSync(new URL("../src/lib/i18n/UNTRANSLATED.md", import.meta.url), "utf8");
  const desktop = JSON.parse(readFileSync(new URL("../src/lib/i18n/desktop.json", import.meta.url), "utf8")) as typeof texts;
  for (const [key, entry] of Object.entries(desktop)) {
    for (const locale of locales.filter((name) => name !== "en")) {
      const english = JSON.stringify(entry[locale]) === JSON.stringify(entry.en);
      assert.equal(entry.untranslated?.includes(locale) ?? false, english, `${key} ${locale}: flag and text disagree`);
      if (!english) continue;
      const section = list.split(`## ${locale} (untranslated)`)[1]?.split("\n## ")[0];
      assert.ok(section?.includes(`| \`${key}\` |`), `UNTRANSLATED.md: ${locale} lacks ${key}`);
    }
  }
});

test("the week starts as the region has it", () => {
  assert.deepEqual(["en-US", "ja-JP", "de-DE", "sk-SK"].map(firstWeekday), [7, 7, 1, 1]);
});
