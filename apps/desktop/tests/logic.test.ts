// Run: node --test apps/desktop/tests/*.test.ts (Node strips the types; no test dependency).
import assert from "node:assert/strict";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import type { LessonView } from "../src/lib/bindings/LessonView.ts";
import type { Today } from "../src/lib/bindings/Today.ts";
import type { WeekView } from "../src/lib/bindings/WeekView.ts";
import { readFileSync, readdirSync } from "node:fs";
import { JSDOM } from "jsdom";
import { errorKey, firstWeekday, languages, pickLocale, texts, translate, type Locale } from "../src/lib/i18n/core.ts";
import { asOneCall, steady } from "../src/lib/channel.ts";
import { forget, fresh, read, recall } from "../src/lib/kept.ts";
import { ahead, essential, warmUp } from "../src/lib/shell/preload.ts";
import { change, Entrance, mayCopy, MOST_COPIED } from "../src/lib/shell/entrance.ts";
import { countdown, subjectsThatFit } from "../src/lib/shell/countdown.ts";
import { daysBetween, decimalSign, formatDays, formatRange, stepDate, upperFirst } from "../src/lib/views/format.ts";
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

test("a new page comes in moving, but not in a hurry, not from the keyboard, and not for a tab", () => {
  const url = (path: string) => new URL(path, "http://tauri.localhost");
  const [a, b] = [url("/subject/a"), url("/subject/b")];
  const entrance = new Entrance();
  assert.equal(entrance.may(undefined, a, 0, false), false, "the start");
  assert.equal(entrance.may(a, b, 1000, false), true);
  assert.equal(entrance.may(b, a, 1249, false), false, "too soon");
  assert.equal(entrance.may(a, b, 1498, false), false, "still in a hurry: counted from the last one, moving or not");
  assert.equal(entrance.may(b, a, 1748, false), true, "after a pause");
  assert.equal(entrance.may(a, b, 3000, true), false, "the keyboard");
  assert.equal(entrance.may(url("/exams"), url("/exams?view=past"), 4000, false), false, "a tab");
  assert.equal(entrance.may(url("/exams?view=past"), url("/exams?exam=1"), 5000, false), true, "an exam is a page");
});

test("how a page changes: both pages at once, the way back mirrored, faster is the same movement in less time", () => {
  const slow = change("default", false, "ease");
  assert.deepEqual([slow.duration, slow.in[0].transform, slow.out.at(-1)!.transform], [500, "translateX(56px)", "translateX(-24px)"], "in from the right, out to the left");
  const back = change("default", true, "ease");
  assert.deepEqual([back.in[0].transform, back.out.at(-1)!.transform], ["translateX(-56px)", "translateX(24px)"]);
  const fast = change("faster", false, "ease");
  assert.deepEqual([fast.duration, fast.in[0].transform], [320, "translateX(40px)"]);
  assert.deepEqual([slow.in.at(-1), slow.out.at(-1)!.opacity], [{ opacity: 1, transform: "none" }, 0], "ends with one whole page");
  assert.equal(change("default", false, "ease", { opacity: "0.4", transform: "matrix(1, 0, 0, 1, 9, 0)" }).out[0].opacity, "0.4", "a page that still came in leaves from where it stands");
});

test("a page with a website, a video or a sound in it is not copied when it leaves, nor is a long one", () => {
  const page = (content: string) => new JSDOM(`<main>${content}</main>`).window.document.querySelector("main")!;
  assert.equal(mayCopy(page("<p>text</p>")), true);
  for (const tag of ["iframe", "video", "audio"]) assert.equal(mayCopy(page(`<div><p>text</p><div><${tag}></${tag}></div></div>`)), false, tag);
  assert.deepEqual([MOST_COPIED, MOST_COPIED + 1].map((count) => mayCopy(page("<i></i>".repeat(count)))), [true, false]);
});

test("one switch for less motion: only the launch script and motion.svelte.ts ask the system", () => {
  const files = ["src", "static"].flatMap((folder) => readdirSync(new URL(`../${folder}/`, import.meta.url), { recursive: true, encoding: "utf8" }).filter((name) => /\.(svelte|ts|js|css|html)$/.test(name)).map((name) => `${folder}/${name.replaceAll("\\", "/")}`));
  const having = (what: RegExp) => files.filter((name) => what.test(readFileSync(new URL(`../${name}`, import.meta.url), "utf8"))).sort();
  // Svelte's own answer counts too, and by any other way to a media query.
  assert.deepEqual(having(/prefers-reduced-motion|prefersReducedMotion|\bMediaQuery\b/), ["src/lib/shell/motion.svelte.ts", "static/launch.js"]);
  // Motion from a script, which the rule in launch.css cannot stop: only where motionNow() is asked.
  assert.deepEqual(having(/svelte\/(motion|transition|animate)|\.animate\(|behavior: "smooth"/), ["src/lib/editor/blocks/cue/view.ts", "src/lib/editor/blocks/embed/Embed.svelte", "src/lib/editor/blocks/media/stage.ts", "src/lib/shell/Frame.svelte"]);
});

test("a command that did not get to Rust is sent again; nothing else is, and a real failure stays one", async () => {
  const sent: string[] = [];
  const failing = (times: number) => steady((async (input: string) => {
    sent.push(input);
    if (sent.length <= times) throw new TypeError("Failed to fetch");
    return "answer";
  }) as unknown as typeof fetch);
  assert.equal(await failing(2)("http://ipc.localhost/today"), "answer");
  assert.equal(sent.splice(0).length, 3);
  await assert.rejects(failing(9)("http://ipc.localhost/today"), TypeError);
  assert.equal(sent.splice(0).length, 7);
  for (const other of ["https://ipc.localhost/x", "http://ipc.localhost.example/", "/_app/version.json"]) {
    await assert.rejects(failing(9)(other), TypeError);
    assert.equal(sent.splice(0).length, 1, other);
  }
});

test("each call has an ID of its own, which stays when it is sent again; only commands.ts calls Rust", async () => {
  const [id, other] = [asOneCall(), asOneCall()].map(({ headers }) => headers["Tabula-Call"]);
  assert.match(id, /^[0-9a-f-]{36}$/);
  assert.notEqual(id, other);
  const sent: unknown[] = [];
  await steady((async (_: string, init: RequestInit) => {
    if (sent.push(init.headers) < 3) throw new TypeError("Failed to fetch");
  }) as unknown as typeof fetch)("http://ipc.localhost/undo", asOneCall());
  assert.equal(sent.length, 3);
  assert(sent.every((headers) => headers === sent[0]));
  const commands = readFileSync(new URL("../src/lib/commands.ts", import.meta.url), "utf8");
  assert.equal(commands.match(/\bsend[<(]/g)?.length, 1, "the one place that gives the ID");
  assert.match(commands, /=> send<T>\(command, args, asOneCall\(\)\);/);
  const source = new URL("../src/", import.meta.url);
  const others = readdirSync(source, { recursive: true, encoding: "utf8" }).filter((name) => /\.(svelte|ts)$/.test(name) && /\binvoke\b/.test(readFileSync(new URL(name.replaceAll("\\", "/"), source), "utf8")));
  assert.deepEqual(others.map((name) => name.replaceAll("\\", "/")), ["lib/commands.ts"]);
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
    "editor.paste": "large table block running",
    "editor.save": "saved saving failed over",
    "editor.align": "left center right",
    "editor.mark": "bold italic underline strike code superscript subscript clear",
    "editor.colour": "text highlight none red orange yellow green blue purple gray",
    "editor.kind": "homework exam flashcards text heading1 heading2 heading3 bullets numbers checklist quote callout toggle code table formula image file divider",
    "editor.hint": "homework exam flashcards text heading1 heading2 heading3 bullets numbers checklist quote callout toggle code table formula image file divider",
    "editor.slash": "none move insert close",
    "editor.menu": "turnInto colour callout language flashcard above below up down link duplicate page delete",
    "editor.table": "menu row column rowMenu columnMenu headerRow headerColumn rowColour columnColour cellColour tableColour headerColour rowAbove rowBelow columnLeft columnRight duplicateRow duplicateColumn width widthOf equal merge split clear selectRow selectColumn selectTable deleteRow deleteColumn block delete why.merge why.split why.crossed",
    "editor.callout": "note definition formula exam-tip warning",
    "editor.tab": "insert format style info",
    "editor.paper": "plain cream tint dark",
    "editor.locked": "newer damaged unchecked incomplete deleted gone leaving unfit refused",
    "editor.block": "newer unknown taskItem homeworkBlock image fileAttachment embedBlock pageBreak cueBlock examLink flashcardBlock quizBlock mindMapBlock aiPageBlock audioBlock recordingBlock documentBlock inkBlock lessonChip pageChip",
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
    "updates.text": "metered notWritable repeatedFailure keys administrator",
    "updates.text.offline": "daily hand",
    "updates.do": "tryNow tryAgain retry downloadAgain",
    "updates.daily": "on off",
    "updates.automatic": "on off blocked",
    "edit.refused": "invalid notFound deleted inUse lastTimetable archived rejected",
    // Looked up with `has`: a code without a text falls back.
    "edit.problem": "titleMissing nameMissing subjectMissing nothingChanged endNotAfterStart notStarted invalid",
    "edit.done": "exam.graded lesson.cancelled lesson.restored lesson.extraRemoved exam.complete exam.reopen grade.create grade.update grade.delete studyPlan.update subject.allowance absenceSettings.update dayChange.update exam.create exam.update exam.delete task.create task.update task.delete task.complete task.reopen subject.update lesson.create dayChange.create dayChange.delete absence.mark absence.clear page.create page.rename page.move page.star page.unstar page.delete page.restore word.add word.remove page.languages calendar.import",
    "calendar.refused": "tooLarge notACalendar damaged noLessons unreadable busy notAvailable",
    "import.calendar.notice": "onlyPeriod unknownTimeZone convertedTimeZone unsupportedRepeat allDay overMidnight unreadable",
    "spell.pack": "offered downloading ready damaged",
    "spell.error": "offline server damaged diskSpace blocked internal",
    "spell.line": "noPack coming off notAvailable damaged paused noWorker",
    "pages.sort": "updated created title",
    "pages.refused": "deleted circle tooDeep textTooLong",
    "pages.purge.refused": "notDeleted",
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

test("the decimal sign of a region", () => {
  assert.deepEqual(["sk-SK", "en-GB", "de-DE", "ja-JP"].map(decimalSign), [",", ".", ",", "."]);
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

const file = (path: string) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

test("the launch screen picks the language and its word as the app does", () => {
  const start = (stored: string | null, system: string[]) => {
    const root = { dataset: {}, classList: { toggle() {} }, lang: "" };
    let name = "";
    const document = { documentElement: root, querySelector: () => ({ setAttribute: (_: string, value: string) => (name = value) }), addEventListener: (type: string, run: () => void) => type === "DOMContentLoaded" && run() };
    const localStorage = { getItem: (key: string) => (key === "locale" ? stored : null) };
    const window = { __TAURI_INTERNALS__: {} };
    runInNewContext(file("static/launch.js"), { document, window, localStorage, navigator: { languages: system }, matchMedia: () => ({ matches: false }), Intl, addEventListener() {} });
    return [root.lang, name];
  };
  const words = new Set<string>();
  for (const locale of locales) {
    const [lang, name] = start(locale, ["en"]);
    assert.equal(lang, locale);
    assert.ok(name.length > 3 && (locale === "en" || name !== "Loading…"), locale);
    words.add(name);
  }
  assert.equal(words.size, locales.length);
  assert.deepEqual(start("sk", ["de"]), ["sk", "Načítava sa…"]);
  for (const tags of [["de-AT"], ["sr-RS"], ["sr-Latn-RS"], ["zh-CN"], ["zh-TW"], ["es-ES"], ["es-ES", "hu-HU"], []]) assert.equal(start(null, tags)[0], pickLocale(tags), tags.join());
  assert.equal(start("xx", ["sk-SK"])[0], "sk");
});

test("how much moves, before the first paint: the choice, but the system's wish wins", () => {
  const motion = (stored: string | null, matches: boolean) => {
    const root = { dataset: {} as Record<string, string>, classList: { toggle() {} } };
    const document = { documentElement: root, addEventListener() {} };
    runInNewContext(file("static/launch.js"), { document, window: { __TAURI_INTERNALS__: {} }, localStorage: { getItem: (key: string) => (key === "shell.motion" ? stored : null) }, navigator: { languages: ["en"] }, matchMedia: () => ({ matches }), Intl, addEventListener() {} });
    return root.dataset.motion;
  };
  assert.deepEqual([null, "default", "faster", "none", "odd"].map((stored) => motion(stored, false)), ["default", "default", "faster", "none", "default"]);
  assert.deepEqual([null, "faster", "none"].map((stored) => motion(stored, true)), ["none", "none", "none"]);
});

test("the launch screen speaks late, calmly, and offers a way out", () => {
  const start = (locale: string) => {
    let now = 0;
    let timers: { at: number; run: () => void; id: number }[] = [];
    let id = 0;
    const log: [number, string, string][] = [];
    const ways: { textContent: string; onclick: () => void }[] = [];
    const box = (where: string) => ({
      children: [],
      append: (span: { textContent: string }) => log.push([now, where, span.textContent]),
      replaceChildren: (...all: typeof ways) => ways.splice(0, 9, ...all),
      setAttribute() {},
      removeAttribute() {},
    });
    const listeners: Record<string, () => void> = {};
    const context = {
      document: { documentElement: { dataset: {}, classList: { toggle() {}, add() {} } }, querySelector: (where: string) => box(where.split(" ").at(-1)!), createElement: () => ({}), addEventListener() {} },
      window: { __TAURI_INTERNALS__: {} } as { launchScreen?: { slow(remote: boolean, run?: () => void): void; failed(remote: boolean, run?: () => void, why?: object): void; stop(): void } },
      localStorage: { getItem: (key: string) => (key === "locale" ? locale : null) },
      navigator: { languages: [] },
      matchMedia: () => ({ matches: false }),
      Intl,
      addEventListener: (type: string, run: () => void) => (listeners[type] = run),
      requestAnimationFrame: (run: (now: number) => void) => run(now),
      setTimeout: (run: () => void, wait: number) => (timers.push({ at: now + wait, run, id: ++id }), id),
      clearTimeout: (which: number) => (timers = timers.filter((timer) => timer.id !== which)),
    };
    // Two frames in step, or it would ask for ever.
    let frames = 0;
    context.requestAnimationFrame = (run) => run((frames += 16));
    runInNewContext(file("static/launch.js"), context);
    const until = (time: number) => {
      for (;;) {
        const due = timers.filter((timer) => timer.at <= time).sort((a, b) => a.at - b.at)[0];
        if (!due) break;
        timers = timers.filter((timer) => timer !== due);
        now = due.at;
        due.run();
      }
      now = time;
    };
    return { log, ways, until, show: () => listeners["launch-shown"](), screen: context.window.launchScreen! };
  };
  const slow = start("en");
  slow.until(5_000);
  assert.equal(slow.log.length, 0, "not while the window is hidden");
  slow.show();
  slow.screen.slow(false);
  slow.until(6_499);
  assert.equal(slow.log.length, 0, "nothing for 1.5 s");
  slow.until(65_000);
  assert.deepEqual(slow.log.slice(0, 4).map(([at, where]) => [at - 5_000, where]), [[1_500, ".line"], [4_500, ".line"], [7_500, ".line"], [10_500, ".what"]]);
  assert.ok(slow.log.every(([at], index) => !index || at - slow.log[index - 1][0] >= 3_000), "never more often than every 3 s");
  const lines = slow.log.filter(([, where]) => where === ".line").map(([, , text]) => text);
  assert.ok(lines.length > 10 && lines.every((text, index) => text !== lines[index - 1]), "no line twice in a row");
  assert.ok(!lines.some((text) => /network|sync/i.test(text)), "nothing remote is claimed");
  assert.deepEqual(slow.ways.map((way) => way.textContent), ["Try again", "Open anyway", "Close"]);
  slow.screen.stop();
  const count = slow.log.length;
  slow.until(99_000);
  assert.equal(slow.log.length, count, "silent after the app took over");

  let offline = 0;
  const remote = start("sk");
  remote.screen.slow(true, () => offline++);
  remote.show();
  remote.until(11_000);
  assert.deepEqual(remote.log.map(([, , text]) => text), ["Čakáme na sieť…", "Ešte synchronizujeme…", "Trvá to dlhšie ako zvyčajne…", "Sieť neodpovedá. Môžete pokračovať s údajmi v tomto počítači."]);
  remote.ways[0].onclick();
  assert.equal(offline, 1);

  const failed = start("de");
  let retried = 0;
  failed.screen.failed(false, () => {}, { code: "storageInUse", reason: "The data is already open.", retry: () => retried++ });
  failed.show();
  failed.until(20_000);
  assert.deepEqual(failed.log.map(([at, where]) => [at, where]), [[0, ".what"], [0, ".why"], [0, ".do"]], "at once, and then no more words");
  assert.equal(failed.log[1][2], "The data is already open.");
  assert.deepEqual(failed.ways.map((way) => way.textContent), ["Try again", "Quit Tabula"]);
  failed.ways[0].onclick();
  assert.equal(retried, 1);
  // Every reason has its advice.
  const codes = file("src/lib/bindings/ErrorCode.ts").match(/storage\w+/g)!;
  assert.equal(codes.length, 6);
  for (const code of codes) {
    const why = start("sk");
    why.screen.failed(false, () => {}, { code, reason: "-", retry() {} });
    assert.ok(why.log.at(-1)![2].length > 30 && why.log.at(-1)![1] === ".do", code);
  }
});

test("the launch waits for what is essential and for nothing else", async () => {
  const turn = () => new Promise((done) => setTimeout(done));
  const said: string[] = [];
  const screen = { slow: (remote: boolean) => said.push(remote ? "remote" : "local"), failed: (remote: boolean, error: unknown) => (said.push(remote ? "remote failed" : "failed"), (error as Error).message !== "passes") };
  const open: (() => void)[] = [];
  const waits = () => new Promise<void>((done) => open.push(done));
  let isReady = false;
  const run = essential([{ run: waits }, { run: waits, isRemote: true }], screen);
  run.ready.then(() => (isReady = true));
  await turn();
  open[0]();
  await turn();
  assert.deepEqual([said, isReady], [["local", "remote"], false], "says what is slow now");
  run.goOn();
  await turn();
  assert.ok(isReady);
  open[1](); // late, and without effect
  await turn();
  assert.equal(said.length, 2);

  isReady = false;
  essential([{ run: async () => {} }, { run: () => { throw new Error("no store"); } }], screen).ready.then(() => (isReady = true));
  await turn();
  assert.deepEqual([said.at(-1) === "failed" || said.includes("failed"), isReady], [true, false], "a failure of the store is told, not passed over");
  await essential([{ run: async () => {} }, { run: () => Promise.reject(new Error("passes")) }], screen).ready; // any other opens the app
  await essential([], screen).ready;

  const order: number[] = [];
  await ahead([async () => { await turn(); order.push(1); }, () => Promise.reject(new Error()), async () => order.push(3)]);
  assert.deepEqual(order, [1, 3], "in order, past a failure");
  let ended = false;
  warmUp([(signal) => new Promise(() => signal.addEventListener("abort", () => (ended = true))), () => { throw new Error("offline"); }], 20);
  await new Promise((done) => setTimeout(done, 60));
  assert.ok(ended, "a warm-up is told to end");
});

test("a view opens with the kept answer, and an edit forgets it", async () => {
  let asked = 0;
  const ask = (name: string) => read(name, async () => `${name}${++asked}`);
  const both = async () => (await ask("a")) + (await ask("b"));
  assert.equal(await both(), "a1b2");
  let shown = "";
  const show = (value: string) => (shown = value);
  const shownBeforeTheNextTask = async (question: () => Promise<string>) => {
    shown = "";
    recall(question, show);
    await new Promise((done) => setTimeout(done));
    return shown;
  };
  assert.equal(await shownBeforeTheNextTask(both), "a1b2");
  assert.equal(asked, 2, "nothing was asked");
  assert.equal(await fresh(() => ask("a")), "a3");
  assert.equal(await shownBeforeTheNextTask(() => ask("a")), "a3");
  const [one, two] = [ask("c"), ask("c")];
  assert.equal(one, two, "the same question is asked once");
  forget(1);
  await one;
  assert.equal(await shownBeforeTheNextTask(() => ask("c")), "c5", "an answer from before the edit is not kept");
});

test("the launch screen has the colours of the window, and the mark of the icon", () => {
  const [launch, tokens, mark] = ["static/launch.css", "src/styles/tokens.css", "static/favicon.svg"].map(file);
  // It is drawn before tokens.css is there, so it repeats them: glass in light and dark, solid in light and dark.
  for (const name of ["wall", "pane"]) {
    const wanted = [...tokens.matchAll(new RegExp(`--${name}: ([^;]+);`, "g"))].map(([, value]) => value);
    assert.equal(wanted.length, 4);
    for (const value of name === "wall" ? wanted.slice(0, 2) : wanted) assert.ok(launch.includes(`--launch-${name}: ${value};`), `${name}: ${value}`);
  }
  const inks = [...tokens.matchAll(/--ink: ([^;]+);/g)].map(([, value]) => value);
  for (const value of inks.slice(0, 2)) assert.ok(launch.includes(`--launch-ink: ${value};`), value);
  for (const [, x, y, width, height] of mark.matchAll(/<rect x="(\d+)" y="(\d+)" width="(\d+)" height="(\d+)"/g)) {
    for (const part of [`left: calc(${x} /`, `top: calc(${y} /`, `width: calc(${width} /`, `height: calc(${height} /`]) assert.ok(launch.includes(part), part);
  }
});

test("the week starts as the region has it", () => {
  assert.deepEqual(["en-US", "ja-JP", "de-DE", "sk-SK"].map(firstWeekday), [7, 7, 1, 1]);
});
