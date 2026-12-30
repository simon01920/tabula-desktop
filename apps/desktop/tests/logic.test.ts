// Run: node --test apps/desktop/tests/*.test.ts (Node strips the types; no test dependency).
import assert from "node:assert/strict";
import { test } from "node:test";
import type { LessonView } from "../src/lib/bindings/LessonView.ts";
import type { Today } from "../src/lib/bindings/Today.ts";
import type { WeekView } from "../src/lib/bindings/WeekView.ts";
import { readFileSync, readdirSync } from "node:fs";
import { errorKey, firstWeekday, languages, pickLocale, texts, translate, type Locale } from "../src/lib/i18n/core.ts";
import { countdown, subjectsThatFit } from "../src/lib/shell/countdown.ts";
import { daysBetween, formatDays, formatRange, stepDate, upperFirst } from "../src/lib/views/format.ts";
import { arrowTarget, bySeverity, bySubject, columns, dayCells, guessSubject, lanes, lessonIdOf, monthDays, textOn, weeksTo, workspaceMark } from "../src/lib/views/logic.ts";
import type { SubjectView } from "../src/lib/bindings/SubjectView.ts";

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
  assert.deepEqual(out.map((item) => [item.lane, item.of, item.group]), [[0, 2, 0], [1, 2, 0], [0, 1, 1]]);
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

test("the dates of a week in words", () => {
  assert.equal(formatRange("en-GB", "2026-10-12", "2026-10-16"), "12 to 16 October");
  assert.equal(formatRange("en-GB", "2026-10-26", "2026-11-01"), "26 October to 1 November");
  assert.equal(formatRange("sk-SK", "2026-10-12", "2026-10-16").replaceAll("\u00a0", " "), "12. – 16. októbra");
  assert.deepEqual([daysBetween("2026-10-24", "2026-10-26"), daysBetween("2026-10-13", "2026-10-12")], [2, -1], "over a clock change, and back");
});

test("a month in whole weeks from Monday", () => {
  const october = monthDays("2026-10-01");
  assert.deepEqual([october.length, october[0], october.at(-1)], [35, "2026-09-28", "2026-11-01"]);
  assert.deepEqual([monthDays("2027-02-01").length, monthDays("2028-02-01").at(-1)], [28, "2028-03-05"]);
});

test("week A or B: the nearest one, of two the one nearer to today", () => {
  assert.equal(weeksTo(2, 2, 2, 5), 0);
  assert.equal(weeksTo(1, 2, 2, 0), 1, "from this week forwards");
  assert.equal(weeksTo(1, 2, 2, 1), -1, "from next week back to this one");
  assert.equal(weeksTo(1, 2, 2, -3), 1);
  assert.equal(weeksTo(4, 1, 4, 0), -1);
  assert.equal(weeksTo(2, 4, 4, 0), 2);
});

test("a typed line names its subject by code or by name, also inflected", () => {
  const subjects = [["Biológia", "BIO"], ["Slovenský jazyk a literatúra", "SJL"], ["Matematika", "MAT"], ["Etická výchova", null]].map(([name, shortName]) => ({ name, shortName }) as SubjectView);
  const guess = (text: string) => guessSubject(text, subjects)?.name;
  assert.equal(guess("Nákres mitochondrie na ďalšiu hodinu biológie"), "Biológia");
  assert.equal(guess("sjl: čítanka s. 42"), "Slovenský jazyk a literatúra");
  assert.equal(guess("úlohy z matematiky"), "Matematika");
  assert.equal(guess("Odovzdať súhlas na exkurziu"), undefined);
  assert.equal(guess("biolog"), undefined);
});

test("the lesson behind an occurrence", () => {
  assert.equal(lessonIdOf("lesson:7AB0:2026-10-13"), "7AB0");
  assert.equal(lessonIdOf("override:7AB0"), undefined);
});

test("absences: nearest to the limit first", () => {
  const group = (level: "noAllowance" | "under" | "reached" | "exceeded", count: number, difference: number | null) => ({ level, count, difference });
  const all = [group("noAllowance", 9, null), group("under", 0, 2), group("reached", 2, 0), group("under", 1, 1), group("exceeded", 3, 1), group("exceeded", 5, 3)];
  assert.deepEqual(bySeverity(all).map((item) => [item.level, item.count]), [["exceeded", 5], ["exceeded", 3], ["reached", 2], ["under", 1], ["under", 0], ["noAllowance", 9]]);
});

test("absences counted overall: a subject once, without a limit, the most missed first", () => {
  const course = (id: string, lessonType: string | null, count: number) => ({ subject: { id } as SubjectView, lessonType, count, allowance: 2, level: "exceeded" as const, difference: 1 });
  const all = bySubject([course("a", "lecture", 1), course("b", null, 2), course("a", "lab", 3)]);
  assert.deepEqual(all.map((item) => [item.subject?.id, item.lessonType, item.count, item.allowance, item.level]), [["a", null, 4, null, "noAllowance"], ["b", null, 2, null, "noAllowance"]]);
});

test("a timetable's mark: the class, else the emoji, else two letters", () => {
  assert.equal(workspaceMark({ name: "Gymnázium – 2.B", emoji: "🏫" }), "2.B");
  assert.equal(workspaceMark({ name: "FIIT – 2. ročník", emoji: "🎓" }), "🎓");
  assert.equal(workspaceMark({ name: "Doma", emoji: null }), "Do");
});

test("days in words, and the first letter of a line", () => {
  assert.deepEqual([0, 1, 9].map((days) => formatDays("en-GB", days)), ["today", "tomorrow", "9 days"]);
  assert.equal(upperFirst("sk-SK", "štvrtok"), "Štvrtok");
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

const minute = 60_000;
const lessonAt = (start: number, end: number, status = "scheduled") => ({ start: start * minute, end: end * minute, status }) as LessonView;
const dayAt = (now: number, state: Today["state"], current: LessonView | null, next: LessonView | null) =>
  ({ state, current, next, remainingMs: current && current.end - now, untilNextMs: next && next.start - now }) as Today;

test("countdown: a lesson", () => {
  const lesson = lessonAt(600, 645);
  const at = (now: number) => {
    const { minutes, passed, isLast, isBreak } = countdown(dayAt(now * minute, "inLesson", lesson, null), [])!;
    return [minutes, Math.round(passed * 1000) / 1000, isLast, isBreak];
  };
  assert.deepEqual(at(600), [45, 0, false, false]);
  assert.deepEqual(at(620), [25, 0.444, false, false]);
  // Rounded up, and the line steps with the minutes.
  assert.deepEqual(at(620.5), at(620));
  assert.deepEqual(at(639.9), [6, 0.867, false, false]);
  assert.deepEqual(at(640), [5, 0.889, true, false]);
  assert.deepEqual(at(644.99), [1, 0.978, true, false]);
  assert.equal(countdown(dayAt(645 * minute, "inLesson", lesson, null), []), undefined);
});

test("countdown: a break counts from the lesson before to the next one", () => {
  const next = lessonAt(655, 700);
  const lessons = [lessonAt(535, 580), lessonAt(600, 645), lessonAt(645, 650, "cancelled"), next];
  const { minutes, passed, isLast, isBreak, lesson } = countdown(dayAt(650 * minute, "break", null, next), lessons)!;
  assert.deepEqual([minutes, passed, isLast, isBreak], [5, 0.5, false, true]);
  assert.equal(lesson, next);
  assert.equal(countdown(dayAt(650 * minute, "break", null, next), [])!.passed, 0, "start unknown");
  assert.equal(translate("en", "countdown.untilNext", 5, "Biológia", ""), "Break, 5 minutes until Biológia");
  assert.equal(translate("sk", "countdown.lesson", 3, "Biológia", "10:45"), "Biológia, zostávajú 3 minúty, koniec 10:45");
});

test("countdown: nothing outside lesson time", () => {
  const next = lessonAt(480, 525);
  for (const state of ["noTimetable", "beforeSchool", "afterSchool", "dayOff", "holiday"] as const) assert.equal(countdown(dayAt(0, state, null, next), []), undefined, state);
  assert.equal(countdown(undefined, []), undefined);
});

test("subjects fold only as far as needed, never below three", () => {
  assert.equal(subjectsThatFit(12, 12 * 28), 12);
  assert.equal(subjectsThatFit(12, 12 * 28 - 1), 10);
  assert.equal(subjectsThatFit(12, 8 * 28), 7);
  assert.equal(subjectsThatFit(12, 0), 3);
  assert.equal(subjectsThatFit(4, 0), 4, "one hidden row would save nothing");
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
    "grades.period": "term schoolYear all",
    "tasks.kind": "homework assignment todo study",
    "tasks.section": "overdue today thisWeek later noDate completed",
    "tasks.priority": "high urgent",
    "timetable.view": "grid timeBlocks day list",
    "subject.colour": "red orange yellow green teal cyan blue indigo purple pink brown gray",
    "updates.channel": "stable beta",
    "updates.link": "all fixed means",
    "updates.foot": "available downloading ready scheduled preparing offline failed verification diskSpace manual needed",
    "updates.text": "metered notWritable repeatedFailure keys",
    "updates.text.offline": "daily hand",
    "updates.do": "tryNow tryAgain retry downloadAgain",
    "updates.daily": "on off",
    "updates.automatic": "on off blocked",
    "edit.refused": "invalid notFound deleted inUse lastTimetable archived rejected",
    // Looked up with `has`: a code without a text falls back.
    "edit.problem": "titleMissing nameMissing subjectMissing nothingChanged endNotAfterStart notStarted invalid",
    "edit.done": "exam.graded lesson.cancelled lesson.restored lesson.extraRemoved exam.complete exam.reopen grade.create grade.update grade.delete studyPlan.update subject.allowance absenceSettings.update dayChange.update exam.create exam.update exam.delete task.create task.update task.delete task.complete task.reopen subject.update lesson.create dayChange.create dayChange.delete absence.mark absence.clear",
  };
  const keys = Object.entries(families).flatMap(([family, values]) => values.split(" ").map((value) => `${family}.${value}`));
  const source = new URL("../src/", import.meta.url);
  const spaces = new Set([...Object.keys(texts).map((key) => key.split(".")[0]), "nav", "error"]);
  // "palette.classic.color" is a name that the data keeps, not a text.
  const notKeys = ["lesson.status", "schedule.change", "tasks.kind", "tasks.priority", "exams.kind", "timetable.turned", "timetable.view", "tasks.view", "subject.view"];
  for (const folder of ["lib/views/", "lib/shell/", "lib/ui/", "lib/updates/", "routes/"]) {
    for (const file of readdirSync(new URL(folder, source), { recursive: true, encoding: "utf8" }).filter((name) => /\.(svelte|ts)$/.test(name))) {
      const code = readFileSync(new URL(folder + file.replaceAll("\\", "/"), source), "utf8");
      for (const [, key] of code.matchAll(/["'`]([a-zA-Z]\w*(?:\.\w+)+)["'`]/g)) {
        if (spaces.has(key.split(".")[0]) && !notKeys.includes(key)) keys.push(key);
      }
      for (const [, family] of code.matchAll(/`([a-zA-Z]+\.[a-zA-Z.]+)\.\$\{/g)) assert.ok(family === "palette.classic.color" || families[family], `${file}: unlisted key family ${family}`);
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
