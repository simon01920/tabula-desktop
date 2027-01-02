// Drives the real debug app (embedded frontend, release CSP) through the WebView2 debug protocol: renders every view
// at the five scripted instants, fails on script or CSP errors, and saves screenshots to .work/shell-shots/check.
// Windows only. First: pnpm tauri build --debug --no-bundle. Then: node tests/render-check.mjs [embeds|media]
// No website is ever asked: every name leads to the one on this computer (hostile-site.mjs), or nowhere.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { constants, crc32, deflateSync, inflateRawSync, inflateSync } from "node:zlib";
import * as Y from "yjs";
import { alone, end, start as startCopy } from "../../../scripts/test-copy.mjs";
import { backlinksReview } from "./backlinks-in-app.mjs";
import { embeds, within } from "./embeds-in-app.mjs";
import { hostileMenu } from "./hostile-menu.mjs";
import { startSite } from "./hostile-site.mjs";
import { media } from "./media-in-app.mjs";
import { answerWith, makeNote, update } from "./notes-in-app.mjs";
import { dictionaries, spell } from "./spell-in-app.mjs";

const root = join(import.meta.dirname, "../../..");
const shots = join(root, ".work/shell-shots/check");
const port = 9333;
const commands = [...readFileSync(join(root, "apps/desktop/src-tauri/build.rs"), "utf8").matchAll(/^ +"(\w+)",$/gm)].map(([, name]) => name);
const site = await startSite([...commands, "plugin:event|listen", "plugin:event|emit", "plugin:window|close", "plugin:webview|create_webview_window", "plugin:updater|check"]);
const { instants } = JSON.parse(readFileSync(join(root, "tests/fixtures/scenarios.json"), "utf8")).today;
const states = { "before-school": "beforeSchool", "in-lesson": "inLesson", break: "break", "after-school": "afterSchool", holiday: "holiday" };
/** How far the window or the page scrolls sideways. */
const sideways = `Math.max(document.documentElement.scrollWidth - innerWidth, ...[...document.querySelectorAll("main > div, aside > div")].map((e) => e.scrollWidth - e.clientWidth))`;
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
mkdirSync(shots, { recursive: true });

/**
 * The checks, by the environment they need: those with the same one share a start of the app, in the order of this file.
 * `isAlone`: it needs a start of its own, because it changes the data or loads the page in its own way.
 */
const checks = new Map();
function withApp(env, run, isAlone = false) {
  const key = JSON.stringify([env, isAlone && checks.size]);
  checks.set(key, [...(checks.get(key) ?? []), run]);
}
/** `early` runs as soon as there is a page, before the launch screen has gone. */
async function startApp(env, runs, early) {
  await alone();
  const app = startCopy(join(root, "target/debug/tabula-desktop.exe"), { ...env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} ${site.rules}` }, {
    stdio: ["ignore", "ignore", "pipe"], // stderr says why it did not start, and what was decided about the web view's menu
    windowsHide: true, // a debug build is a console program
  });
  let errors = "";
  app.stderr.setEncoding("utf8").on("data", (text) => {
    process.stderr.write(text);
    errors += text;
  });
  let socket;
  try {
    let target;
    for (let i = 0; !target && i < 240; i++) { // a busy computer needs more than 15 s
      await sleep(250);
      target = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json()).then((list) => list.find((t) => t.type === "page" && t.url !== "about:blank"), () => undefined);
    }
    assert(target, "no debug target: is another instance running?");
    socket = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((done, fail) => ((socket.onopen = done), (socket.onerror = fail)));
    let id = 0;
    const waiting = new Map();
    const problems = [];
    socket.onmessage = ({ data }) => {
      const message = JSON.parse(data);
      if (message.id) waiting.get(message.id)(message);
      else if (message.method === "Runtime.exceptionThrown") problems.push(message.params.exceptionDetails.exception?.description);
      else if (message.method === "Log.entryAdded" && message.params.entry.level === "error") problems.push(`${message.params.entry.text} ${message.params.entry.url ?? ""}`);
    };
    const send = (method, params) =>
      new Promise((done, fail) => {
        waiting.set(++id, (m) => (m.error ? fail(new Error(m.error.message)) : done(m.result)));
        socket.send(JSON.stringify({ id, method, params }));
      });
    const js = async (expression) => {
      const result = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      assert(!result.exceptionDetails, `${expression}: ${result.exceptionDetails?.exception?.description}`);
      return result.result.value;
    };
    await send("Runtime.enable");
    await send("Log.enable");
    await send("Emulation.setFocusEmulationEnabled", { enabled: true });
    // The launch screen covers the window until the data is there; then the parts come in for 0.4 s.
    const launched = async () => {
      const over = `!!document.querySelector("main h1") && !document.getElementById("launch") && !document.querySelector(".entering, .app[inert]")`;
      for (let i = 0; !(await js(over)) && i < 100; i++) await sleep(100);
      assert(await js(over), "the launch screen does not go");
    };
    await early?.({ js, send, sleep });
    await launched();
    const size = async (width, height) => {
      await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
      await sleep(250);
    };
    const click = async (selector) => {
      // Below 860 px the sidebar is an overlay that is closed at first.
      if (selector.startsWith("nav a") && !(await js(`!!document.querySelector("nav")`))) {
        await js(`document.querySelector('[data-toggle="sidebar"]').click()`);
        await sleep(100);
      }
      await js(`document.querySelector(${JSON.stringify(selector)}).click()`);
      await sleep(350);
    };
    // Modifiers: 1 Alt, 2 Ctrl, 8 Shift.
    const press = async (key, modifiers = 0, code = key) => {
      const windowsVirtualKeyCode = { Enter: 13, Escape: 27, Backspace: 8, Tab: 9, " ": 32, F6: 117, Delete: 46, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, End: 35, Home: 36 }[key] ?? key.toUpperCase().charCodeAt(0);
      const text = key === "Enter" ? "\r" : undefined;
      await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", key, code, modifiers, windowsVirtualKeyCode, text });
      await send("Input.dispatchKeyEvent", { type: "keyUp", key, code, modifiers, windowsVirtualKeyCode });
      await sleep(200);
    };
    const button = async (text) => {
      await js(`[...document.querySelectorAll("main button")].find((b) => b.textContent.trim() === ${JSON.stringify(text)}).click()`);
      await sleep(350);
    };
    /** A choice in the timetable's "More" menu. */
    const more = async (text) => {
      await click('main [aria-label="More"]');
      await js(`[...document.querySelectorAll(":popover-open [role^=menuitem]")].find((b) => b.textContent.trim() === ${JSON.stringify(text)}).click()`);
      await sleep(350);
    };
    const shot = async (name) => {
      const { data } = await send("Page.captureScreenshot", { format: "png" });
      writeFileSync(join(shots, `${name}.png`), Buffer.from(data, "base64"));
      assert.equal(await js(`document.querySelector("main [role=alert]")?.textContent ?? ""`), "", `${name} shows an error`);
      const overflow = await js(sideways);
      if (overflow > 0) problems.push(`${name}: the page scrolls sideways by ${overflow}px`);
    };
    const start = async (locale) => {
      await js(`localStorage.clear(); localStorage.setItem("locale", "${locale}"); location.replace("/")`);
      await sleep(200); // the old page is still there for a moment
      await launched();
      await sleep(200);
    };
    /** Another address, as if the app had started there. */
    const visit = async (path) => {
      await js(`location.replace("${path}")`);
      await sleep(200);
      await launched();
      await sleep(200);
    };
    // Two refusals by the CSP are SvelteKit, and harmless: the inline style of its screen-reader announcer (app.css does
    // that job) and its "new version?" request when the window regains focus.
    const known = ["sha256-S8qMpvofolR8Mpjy4kQvEm7m1q8clzU4dfDH0AmvZjo=", "_app/version.json"];
    const unknown = () => problems.filter((text) => !known.some((part) => text.includes(part)));
    for (const run of runs) {
      problems.length = 0;
      await start("en");
      await size(1024, 640);
      try {
        await run({ js, size, click, button, more, shot, start, visit, send, sleep, press, problems, site, port, shots, stderr: () => errors });
      } catch (error) {
        console.log(`reported before it failed: ${unknown().join("\n")}`);
        throw error;
      }
      assert.deepEqual(unknown(), []);
      await send("Emulation.setEmulatedMedia", { features: [] });
      await js(`localStorage.clear()`);
    }
  } finally {
    socket?.close();
    await end(app);
    await sleep(500);
  }
}

const at = (name, fixture = "secondary") => ({
  TABULA_FIXTURE: fixture,
  TABULA_NOW: String(instants.find((i) => i.name === name).epochMillis),
  TABULA_TZ: "Europe/Bratislava",
});
/** Text in a lesson that is not whole: cut by its own box, or outside its tile. */
const cutLines = `[...document.querySelectorAll("main .lesson .lines > *")].filter((e) => e.checkVisibility()).filter((e) => {
  const line = e.getBoundingClientRect(), tile = e.closest(".lesson").getBoundingClientRect();
  return e.scrollHeight > e.clientHeight + 1 || line.top < tile.top - 0.5 || line.bottom > tile.bottom + 0.5;
}).map((e) => e.className + ": " + e.textContent.trim())`;
/** Periods, Times, Day and List at the sizes that matter: every line of every tile is whole. */
async function wholeTiles({ js, size, click, button, more, shot }, name) {
  await click(nav("/timetable"));
  for (const [width, height] of [[1440, 900], [1024, 640], [800, 600]]) {
    for (const view of ["Periods", "Times", "Day", "List"]) {
      await size(width, height);
      await (["Periods", "Times"].includes(view) ? button : more)(view);
      assert.deepEqual(await js(cutLines), [], `${name}, ${view} at ${width}: cut text`);
      if (width === 1024) await shot(`${name}-${view.toLowerCase()}`);
    }
  }
  await size(1024, 640);
  await button("Periods");
}
const nav = (path) => `nav a[href$="${path}"]`;

// All thirteen languages: no sideways scrolling, no cut control labels, no clipped lines in the grid.
withApp(at("in-lesson"), async ({ js, size, click, shot, start, sleep }) => {
  const clipped = () =>
    js(`[
      ...[...document.querySelectorAll("nav h2, header button, main h1, main h2, main th, main th > *, main button:not(.lesson, .toast *), main a, main label, aside h2, aside button")]
        .filter((e) => e.clientWidth > 0 && !e.closest(".hidden, .cover") && e.scrollWidth > e.clientWidth + 1),
    ].map((e) => e.textContent.trim()).concat(${cutLines})`);
  await click("#settings");
  const locales = await js(`[...document.querySelectorAll("main option")].map((o) => o.value)`);
  assert.equal(locales.length, 13);
  const shown = ["de", "ja", "uk", "zh-Hans"];
  const failures = [];
  for (const locale of locales) {
    await start(locale);
    assert.equal(await js(`document.documentElement.lang`), locale);
    // Japanese and Chinese also in the grid cells: the fixtures' own texts are Latin.
    const cjk = { ja: ["数学", "理科室"], "zh-Hans": ["语文", "实验室"] }[locale];
    if (cjk) {
      await js(`
        const real = window.fetch.bind(window);
        window.fetch = async (input, init) => {
          const response = await real(input, init);
          if (!String(input.url ?? input).endsWith("/timetable_week")) return response;
          const answer = await response.json();
          for (const lesson of answer.week.days.flatMap((day) => day.lessons)) {
            lesson.subject.shortName = "${cjk[0]}";
            lesson.room = "${cjk[1]}";
          }
          return new Response(JSON.stringify(answer), { headers: response.headers });
        };
      `);
    }
    for (const [width, height] of [[1024, 640], [800, 600], [560, 640]]) {
      await size(width, height);
      for (const [path, view] of [["/", "today"], ["/timetable", "grid"], ["/tasks", "tasks"], ["/exams", "exams"], ["/settings", "settings"]]) {
        await click(nav(path));
        await sleep(100);
        const name = `${view}-${locale}-${width}`;
        const wanted = width === 1024 ? shown.includes(locale) && (view === "today" || view === "grid") : name === "grid-hu-560";
        if (wanted) await shot(name);
        const cut = await clipped();
        const overflow = await js(sideways);
        if (cut.length || overflow > 0) failures.push(`${name}: overflow ${overflow}, clipped ${[...new Set(cut)].join(" | ")}`);
      }
    }
  }
  assert.deepEqual(failures, []);
  console.log("ok languages");
});

// What Today says at every instant, against tests/fixtures/scenarios.json; then every other view.
for (const { name } of instants) {
  withApp(at(name), async ({ js, size, click, shot, button, more }) => {
    assert.equal(await js(`document.querySelector("[data-state]").dataset.state`), states[name], name);
    const { expected } = instants.find((instant) => instant.name === name);
    const said = await js(`(async () => {
      const today = await window.__TAURI_INTERNALS__.invoke("today");
      const text = (selector) => document.querySelector(selector)?.textContent.trim() ?? "";
      return {
        ids: [today.current?.id ?? null, today.next?.id ?? null],
        names: [today.current?.subject.name, today.next?.subject.name],
        hero: text("[data-state] h2"), now: text("[data-state] .now"), bar: document.querySelectorAll("[data-state] [role=progressbar]").length,
        first: text("main .lesson strong"), rows: document.querySelectorAll(".rest > ul .lesson").length, rest: today.restOfToday.length, inspector: text("aside h2"),
      };
    })()`);
    assert.deepEqual(said.ids, [expected.current, expected.next], `${name}: lessons`);
    assert.equal(said.hero, said.names[0] ?? said.names[1], `${name}: hero`);
    assert.deepEqual([said.now, said.bar], name === "in-lesson" ? ["Now", 1] : ["", 0], `${name}: NOW and the bar belong to a running lesson only`);
    assert.equal(said.rows, said.rest, `${name}: rest of today`);
    await shot(`today-${name}`);
    await size(1440, 900);
    assert.equal(await js(`document.querySelector("aside h2").textContent`), said.names[1], `${name}: the inspector shows the next lesson`);
    // The lesson countdown: in a lesson and in a break, and at no other time.
    const foot = `document.querySelector("nav [role=timer]")`;
    const row = await js(`${foot} && [${foot}.getAttribute("aria-label"), ${foot}.innerText.trim().split(/\\s*\\n\\s*/).join(" | "), !!${foot}.querySelector("button, a, [tabindex], [data-tip]")]`);
    const rows = {
      "in-lesson": ["Slovenský jazyk a literatúra, 25 minutes left, ends 10:45", "📖 | Slovenský jazyk a literatúra | 25 min", false],
      break: ["Break, 5 minutes until Biológia", "Break | 5 min", false],
    };
    assert.deepEqual(row, rows[name] ?? null, `${name}: countdown row`);
    const heard = { "in-lesson": "Slovenský jazyk a literatúra, until 10:45", break: "Break, until 10:55" }[name] ?? "";
    assert.equal(await js(`document.querySelector("[role=status]").textContent`), heard, `${name}: spoken once`);
    await shot(`today-${name}-1440`);
    await size(1024, 640);
    await click(nav("/timetable"));
    assert((await js(`document.querySelectorAll("table .lesson").length`)) > 0 || name === "holiday", "grid");
    assert.equal(await js(`document.querySelectorAll(".lesson.current").length`), name === "in-lesson" ? 1 : 0);
    await shot(`grid-${name}`);
    await button("Times");
    for (const view of ["Day", "List"]) await more(view);
    await click(nav("/tasks"));
    assert((await js(`document.querySelectorAll("main [data-task]").length`)) > 0, "tasks");
    await click(nav("/exams"));
    await button("Past");
    await button("Grades");
    assert((await js(`document.querySelectorAll("main details").length`)) > 0, "grades");
    console.log(`ok ${name}`);
  });
}

// The frame: panels, shortcuts, history, menus, and every control with the keyboard alone.
withApp(at("in-lesson"), async ({ js, size, click, shot, send, press, sleep }) => {
  const there = (selector) => js(`!!document.querySelector(${JSON.stringify(selector)})`);
  const focused = () => js(`(() => { const e = document.activeElement; return e.dataset.toggle ?? e.id ?? "" })()`);
  const path = () => js(`location.pathname`);
  assert(!(await there('nav a[href="/absences"]')), "no Absences while they are not tracked");
  await size(1440, 900);
  assert(await there("aside"), "the inspector is docked at 1440");
  assert(await js(`(() => {
    const data = new DataTransfer();
    data.items.add(new File(["x"], "x.txt"));
    return ["dragover", "drop"].every((type) => !document.querySelector("main").dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: data })));
  })()`), "a dropped file is refused");
  await press("I", 9, "KeyI");
  assert(!(await there("aside")), "Alt+Shift+I hides the inspector");
  await press("I", 9, "KeyI");
  await press("S", 9, "KeyS");
  assert(!(await there("nav")), "Alt+Shift+S hides the sidebar");
  assert.equal(await js(`document.querySelector("header [role=timer]")?.innerText.trim()`), "25 min", "the countdown moves to the title bar");
  await shot("frame-no-sidebar");
  await press("S", 9, "KeyS");
  const regions = [];
  for (let i = 0; i < 4; i++) {
    await press("F6");
    regions.push(await js(`document.activeElement.closest("[data-region]")?.dataset.region`));
  }
  assert.deepEqual(regions, ["sidebar", "page", "inspector", "sidebar"], "F6 walks the regions");

  // Every control: reached by Tab, named, and with a focus ring.
  await js(`document.querySelector("nav button").focus(); document.querySelector("nav button").dataset.reached = "yes"`);
  const seen = [];
  for (let i = 0; i < 90; i++) {
    await send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
    await send("Input.dispatchKeyEvent", { type: "keyUp", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
    // 2 px snaps to 1.6 on a display at 125 %.
    const stop = await js(`(() => {
      const e = document.activeElement;
      if (e === document.body) return null;
      const ring = [e, ...e.querySelectorAll("*")].some((n) => getComputedStyle(n).outlineStyle !== "none" && parseFloat(getComputedStyle(n).outlineWidth) >= 1.5);
      e.dataset.reached = "yes";
      return { name: (e.getAttribute("aria-label") ?? e.textContent).trim(), ring };
    })()`);
    if (!stop) { if (seen.length) break; else continue; }
    assert(stop.name && stop.ring, `no name or no focus ring: ${JSON.stringify(stop)}`);
    seen.push(stop.name);
  }
  const missed = await js(`[...document.querySelectorAll("a[href], button, input, summary, [role=separator]")]
    .filter((e) => e.checkVisibility() && !e.disabled && !e.dataset.reached && e.dataset.cell === undefined && !e.matches("[data-caret], nav [data-menu]")).map((e) => e.outerHTML.slice(0, 120))`);
  assert.deepEqual(missed, [], "controls that Tab does not reach");
  console.log(`   ${seen.length} tab stops`);

  // History.
  await press("2", 2, "Digit2");
  assert.equal(await path(), "/timetable", "Ctrl+2");
  await press("k", 2, "KeyK");
  assert(await there("dialog[open] [role=combobox]"), "Ctrl+K opens the palette");
  await press("Escape");
  assert(!(await there("dialog[open]")), "Escape closes it");
  await press("3", 2, "Digit3");
  await press("ArrowLeft", 1);
  assert.equal(await path(), "/timetable", "Alt+Left goes back one step");
  await press("ArrowRight", 1);
  assert.equal(await path(), "/tasks", "Alt+Right");
  assert(await js(`document.querySelector('[aria-label="Forward"]').disabled && !document.querySelector('[aria-label="Back"]').disabled`), "the ends of the history");
  await click('[aria-label="Back"]');
  assert.equal(await path(), "/timetable", "Back");

  // No dead control: every link of the sidebar leads to a page with a title.
  for (const href of await js(`[...document.querySelectorAll("nav a")].map((a) => a.getAttribute("href"))`)) {
    await click(`nav a[href="${href}"]`);
    assert.equal(await path(), href);
    assert(await js(`document.querySelector("main h1").textContent.trim().length > 0 && document.title.endsWith("Tabula")`), href);
  }
  await click(nav("/notes"));
  await shot("all-notes-none");
  await click('nav a[href^="/subject/"]');
  await shot("subject");

  // Menus: arrows, Escape, focus back.
  await click(nav("/"));
  await js(`document.querySelector("nav button").focus()`);
  await press("Enter");
  assert(await there("[role=menu]:popover-open"), "the workspace menu");
  const first = await js(`document.activeElement.textContent.trim()`);
  await shot("menu-workspace");
  await press("ArrowDown");
  assert.notEqual(await js(`document.activeElement.textContent.trim()`), first, "arrows move in the menu");
  await press("Escape");
  assert(!(await there(":popover-open:not([aria-hidden])")), "Escape closes the menu");
  assert(await js(`document.activeElement === document.querySelector("nav button")`), "and returns the focus");
  await press(",", 2, "Comma");
  assert.equal(await path(), "/settings", "Ctrl+, opens the settings");
  await sleep(200);
  await shot("settings");
  await js(`[...document.querySelectorAll("[role=radio]")].find((b) => b.textContent === "Dark").click()`);
  await sleep(200);
  assert.equal(await js(`document.documentElement.dataset.theme`), "dark");
  await shot("settings-dark");
  await js(`[...document.querySelectorAll("[role=radio]")].find((b) => b.textContent === "Solid").click()`);
  assert(await js(`document.documentElement.classList.contains("solid")`), "the solid variant");
  await js(`document.querySelectorAll("[role=radio]")[0].click(); document.querySelectorAll("[role=radio]")[3].click()`);
  await click('[aria-label="Reminders"]');
  await sleep(200);
  await shot("reminders");
  await press("Escape");

  // The sidebar's width with the keyboard, remembered; double-click for the default.
  const width = () => js(`Math.round(document.querySelector("nav").getBoundingClientRect().width)`);
  await js(`document.querySelector("[role=separator]").focus()`);
  await press("ArrowRight");
  assert.equal(await width(), 268);
  await press("End");
  assert.equal(await width(), 360);
  await js(`document.querySelector("[role=separator]").dispatchEvent(new MouseEvent("dblclick", { bubbles: true }))`);
  await sleep(100);
  assert.equal(await width(), 252);

  // The countdown reserves its place: at a low window the subjects fold, and "N more" unfolds them. Starred shows only
  // after the first star, so more subjects fit until then.
  await click(nav("/"));
  await js(`document.activeElement.blur()`);
  await size(1024, 640);
  await shot("countdown-folded");
  assert.deepEqual(await js(`[document.querySelectorAll('nav a[href^="/subject/"]').length, [...document.querySelectorAll("nav button")].find((b) => /more/.test(b.textContent))?.textContent.trim()]`), [5, "7 more"]);
  assert(await js(`document.querySelector("nav .scroll").getBoundingClientRect().bottom <= document.querySelector("nav [role=timer]").getBoundingClientRect().top + 0.5`), "nothing is covered");
  assert.equal(await js(`(() => { const e = document.querySelector("nav .scroll"); return e.scrollHeight - e.clientHeight; })()`), 0, "Starred and Years stay in view at 1024 x 640");
  await size(1024, 540);
  await shot("countdown-low-window");
  assert.notEqual(await js(`getComputedStyle(document.querySelector("nav .scroll")).maskImage`), "none", "a list that overflows fades out");
  await js(`document.querySelector("nav .scroll").scrollTo(0, 999)`);
  assert(await js(`[...document.querySelectorAll("nav .scroll a")].at(-1).getBoundingClientRect().bottom <= document.querySelector("nav .scroll").getBoundingClientRect().bottom - 27`), "the last row scrolls clear of the fade");
  await size(1024, 640);
  await js(`[...document.querySelectorAll("nav button")].find((b) => /more/.test(b.textContent)).click()`);
  await sleep(200);
  assert.equal(await js(`document.querySelectorAll('nav a[href^="/subject/"]').length`), 12, "unfolded");
  assert.equal(await js(`document.activeElement.textContent.trim().slice(-6)`), "Fyzika", "the focus goes on where the list was cut");

  // Narrow: both panels are overlays; Escape closes them and returns the focus.
  await size(800, 600);
  assert(!(await there("nav")) && !(await there("aside")), "closed at first");
  for (const [name, selector] of [["sidebar", "nav"], ["inspector", "aside"]]) {
    await click(`[data-toggle="${name}"]`);
    assert(await js(`document.querySelector("${selector}").contains(document.activeElement)`), `${name}: focus moves in`);
    await sleep(250);
    await shot(`overlay-${name}`);
    await press("Escape");
    assert(!(await there(selector)), `${name}: Escape closes`);
    assert.equal(await focused(), name, `${name}: focus back`);
  }
  await js(`document.querySelectorAll("main .lesson")[1].click()`);
  await sleep(350);
  assert.equal(await js(`document.querySelector("aside h2").textContent`), "Nemecký jazyk", "a picked lesson opens the overlay");
  await press("Escape");

  // The smallest window: every control of the title bar is inside.
  await size(480, 360);
  assert.deepEqual(await js(`[...document.querySelectorAll("header button")].filter((b) => { const r = b.getBoundingClientRect(); return r.left < 0 || r.right > innerWidth || r.width < 24; }).map((b) => b.getAttribute("aria-label") ?? b.textContent)`), [], "title bar at 480");
  await shot("frame-480x360");

  // Zoomed to 200 and 400 %, down to the smallest window: nothing in the bar overlaps or is cut, no page scrolls sideways.
  for (const [width, height] of [[430, 300], [370, 240], [320, 200], [240, 180], [120, 90]]) {
    await size(width, height);
    await click(nav("/"));
    const boxes = await js(`[...document.querySelectorAll("header button, header [role=timer]")].filter((e) => e.checkVisibility()).map((e) => { const r = e.getBoundingClientRect(); return [e.getAttribute("aria-label") ?? e.textContent, r.left, r.right]; }).sort((a, b) => a[1] - b[1])`);
    boxes.forEach(([name, left, right], index) => assert(left >= 0 && right <= width + 0.5 && (!index || left >= boxes[index - 1][2] - 0.5), `${width}: ${name} collides`));
    assert(boxes.some(([name]) => name === "Close") && boxes.length > 1, `${width}: the sidebar and Close stay`);
    for (const route of ["/", "/timetable", "/tasks", "/exams", "/notes"]) {
      await click(nav(route));
      if (width >= 240) assert((await js(sideways)) <= 0, `${width}: ${route} scrolls sideways`);
    }
    await click(nav("/"));
    // At 120 px single words are wider than the page: there it may scroll.
    if (width >= 240) await shot(`frame-${width}`);
  }

  // The bundled font, not one that happens to be installed.
  assert.deepEqual(await js(`document.fonts.ready.then(() => [...document.fonts].map((f) => [f.family.replaceAll('"', ""), f.status]))`), [["Inter Tabula", "loaded"]]);

  // The system's wishes.
  await size(1440, 900);
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-transparency", value: "reduce" }, { name: "prefers-reduced-motion", value: "reduce" }] });
  await sleep(200);
  assert.equal(await js(`getComputedStyle(document.querySelector("aside > div")).backdropFilter`), "none", "no blur when the system asks for less transparency");
  assert.equal(await js(`[...document.querySelectorAll("*")].filter((e) => getComputedStyle(e).transitionDuration.split(", ").some((d) => parseFloat(d) > 0)).length`), 0, "no movement when the system asks for less");
  await send("Emulation.setEmulatedMedia", { features: [] });
  console.log("ok frame");
});

// The launch screen, held for a moment: the same in both themes, still with less motion, and one thing to read.
withApp(at("in-lesson"), async ({ js, size, shot, send, sleep, press }) => {
  // The first page is long there: load it again with an answer that never comes.
  await send("Page.enable");
  const { identifier } = await send("Page.addScriptToEvaluateOnNewDocument", { source: `
    const real = window.fetch.bind(window);
    const refused = () => Promise.resolve(new Response('{"code":"storageDamaged","message":"-"}', { headers: { "Tauri-Response": "error", "Content-Type": "application/json" } }));
    window.fetch = (input, init) => (String(input.url ?? input).endsWith("/today") && !window.goOn ? sessionStorage.getItem("fails") ? refused() : new Promise((done) => (window.answer = () => done(real(input, init)))) : real(input, init));
  ` });
  const until = async (what) => {
    for (let i = 0; !(await js(what).catch(() => false)); i++) {
      assert(i < 300, what);
      await sleep(50);
    }
  };
  /** The new page has asked for the day and the mark has come in, or it says what failed. */
  const loaded = () => until(`!window.old && document.readyState === "complete" && !!document.querySelector(".app")?.inert && (document.querySelectorAll("#launch button").length > 0 || (!!window.answer && (document.documentElement.classList.contains("launch-swiped") || document.documentElement.dataset.motion === "none")))`);
  const again = async () => {
    await js("window.old = true; location.reload()");
    await loaded();
  };
  await size(1440, 900);
  for (const scheme of ["light", "dark"]) {
    await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    await again();
    await shot(`launch-${scheme}`);
    const seen = await js(`(() => {
      const box = (selector) => { const r = document.querySelector(selector).getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map(Math.round); };
      const e = document.getElementById("launch");
      return { name: e.querySelector(".mark").getAttribute("aria-label"), role: e.querySelector(".mark").getAttribute("role"), mark: box("#launch .mark"), cover: box("#launch"), said: e.querySelector(".help").textContent,
        inert: document.querySelector(".app").inert, swiped: document.documentElement.classList.contains("launch-swiped"), font: getComputedStyle(e.querySelector("p")).fontFamily.split(",")[0], loops: document.querySelectorAll("#launch .tile")[0].getAnimations().length };
    })()`);
    assert.deepEqual([seen.name, seen.role, seen.said, seen.inert, seen.swiped, seen.loops, seen.font], ["Loading…", "progressbar", "", true, true, 1, '"Inter Tabula"'], scheme);
    assert.deepEqual([seen.mark[0], seen.mark[2], seen.mark[3], seen.cover], [672, 96, 96, [0, 0, 1440, 900]], `${scheme}: place`);
    // Slow: words, and after ten seconds a way out that the keyboard reaches.
    const help = () => js(`(() => { const p = document.querySelector("#launch .line span:not(.out)")?.textContent ?? "", w = document.querySelector("#launch .told")?.textContent ?? "";
      return [p, w, [...document.querySelectorAll("#launch button")].map((b) => b.textContent).join()]; })()`);
    await sleep(1500);
    assert.deepEqual(await help(), ["Sharpening pencils…", "", ""], `${scheme}: first words`);
    await shot(`launch-slow-${scheme}`);
    await sleep(9300);
    assert.deepEqual((await help()).slice(1), ["Your data has not opened yet. You can wait or try again.", "Try again,Open anyway,Close"], `${scheme}: a way out`);
    await press("Tab");
    assert.deepEqual(await js(`[document.activeElement.textContent, getComputedStyle(document.activeElement).outlineStyle]`), ["Try again", "solid"]);
    await shot(`launch-help-${scheme}`);
    // The student need not wait.
    await js(`[...document.querySelectorAll("#launch button")][1].click()`);
    await until(`!document.getElementById("launch") && !document.querySelector(".app[inert]")`);
    // Failed: at once, without more words.
    await js(`sessionStorage.setItem("fails", "1")`);
    await again();
    assert.deepEqual(await help(), ["", "Your data could not be opened.The data file is damaged. Tabula has not changed it: keep it, restart the computer and try again.", "Try again,Quit Tabula"], `${scheme}: failed`);
    // Not `shot`: the view beneath shows the error too.
    writeFileSync(join(shots, `launch-failed-${scheme}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
    await js(`window.old = true; sessionStorage.removeItem("fails"); [...document.querySelectorAll("#launch button")][0].click()`);
    await loaded();
    assert.deepEqual(await help(), ["", "", ""], `${scheme}: tried again`);
  }
  // The choice in the settings wins over the system, before the app has started.
  await js(`localStorage.setItem("theme", "light")`);
  await again();
  assert.equal(await js(`getComputedStyle(document.documentElement).getPropertyValue("--launch-ink")`), "#2541b2", "the chosen theme");
  // Its one word in the chosen language, before the app has started.
  await js(`localStorage.setItem("locale", "sk")`);
  await again();
  assert.deepEqual(await js(`[document.documentElement.lang, document.querySelector("#launch .mark").getAttribute("aria-label")]`), ["sk", "Načítava sa…"]);
  await js(`localStorage.setItem("locale", "en")`);
  await again();
  // The data comes: the screen leaves, the parts come in, and nothing is left behind.
  await js("window.goOn = true; answer()");
  await sleep(60);
  assert(await js(`document.querySelector(".app.entering") && document.querySelector("#launch.leaving")`), "the change");
  // A real click while the parts still come in.
  const [x, y] = await js(`(() => { const r = document.querySelector('nav a[href="/tasks"]').getBoundingClientRect(); return [r.left + 60, r.top + 14]; })()`);
  for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
  await sleep(60);
  assert.deepEqual(await js(`[location.pathname, !!document.querySelector(".app.entering"), document.querySelector(".outgoing").childElementCount]`), ["/tasks", true, 0], "input during the entrance, and no second movement");
  await until(`!document.getElementById("launch") && !document.querySelector(".entering, .app[inert]") && !document.querySelector("nav").getAnimations().length`);
  // Coming back from the tray (what src-tauri/src/lib.rs sends): asks for the day at once, and nothing of the start again.
  const back = await js(`(async () => {
    let asked = 0;
    const real = window.fetch;
    window.fetch = (input, init) => ((asked += String(input.url ?? input).endsWith("/today")), real(input, init));
    document.dispatchEvent(new Event("visibilitychange"));
    await new Promise((done) => setTimeout(done, 100));
    window.fetch = real;
    return [asked > 0, !!document.querySelector("#launch, .entering"), location.pathname];
  })()`);
  assert.deepEqual(back, [true, false, "/tasks"], "back from the tray");
  // The items of the tray menu.
  for (const [view, path] of [["timetable", "/timetable"], ["today", "/"], ["tasks", "/tasks"], ["homework", "/tasks"], ["homework", "/tasks"]]) {
    await js(`document.activeElement.blur(); dispatchEvent(new CustomEvent("open-view", { detail: "${view}" }))`);
    await sleep(400);
    assert.equal(await js("location.pathname"), path, view);
    if (view === "homework") assert(await js(`document.activeElement.matches("form.open input")`), "the line for a new task is open");
  }
  // What was loaded during the launch: each view opens complete in its first frame, and nothing moves.
  await js(`(async () => {
    const call = window.__TAURI_INTERNALS__.invoke;
    const opened = await call("absence_settings_form");
    await call("update_absence_settings", { opened, form: { ...opened, isEnabled: true } });
    window.old = true;
    location.replace("/");
  })()`);
  await loaded();
  await js(`window.shifts = []; new PerformanceObserver((list) => shifts.push(...list.getEntries().map((e) => e.value))).observe({ type: "layout-shift" }); window.goOn = true; answer()`);
  await sleep(1500);
  assert.deepEqual(await js("shifts"), [], "nothing moves after the take-over");
  const late = [];
  for (const href of ["/timetable", "/tasks", "/exams", "/absences"]) {
    const seen = await js(`(async () => {
      const frame = () => new Promise((done) => requestAnimationFrame(done));
      const text = () => document.querySelector("main").innerText.replace(/\\s+/g, " ");
      const [title, from] = [document.title, performance.now()];
      document.querySelector('nav a[href="${href}"]').click();
      do await frame(); while (document.title === title);
      const [first, after] = [text(), Math.round(performance.now() - from)];
      await new Promise((done) => setTimeout(done, 700));
      return { first, after, settled: text(), shifts: shifts.splice(0) };
    })()`);
    if (seen.first !== seen.settled || seen.shifts.length) late.push([href, seen]);
    console.log(`   ${href} complete after ${seen.after} ms`);
  }
  assert.deepEqual(late, [], "opens complete, and nothing moves");
  // Less motion: the mark at rest, then a cut.
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  await again();
  assert.deepEqual(await js(`[document.getElementById("launch").getAnimations({ subtree: true }).length, [...document.querySelectorAll("#launch .tile")].map((e) => getComputedStyle(e).opacity)]`), [0, ["1", "0.66", "0.36"]], "at rest");
  await shot("launch-reduced-motion");
  await js("window.goOn = true; answer()");
  await sleep(60);
  assert(await js(`!document.getElementById("launch") && !document.querySelector(".entering")`), "a cut");
  // Zoomed in, and the smallest window at 200 %.
  await size(240, 180);
  await again();
  assert(await js(`(() => { const p = document.querySelector("#launch p").getBoundingClientRect(), m = document.querySelector("#launch .mark").getBoundingClientRect(); return m.top >= 0 && p.bottom <= innerHeight; })()`), "nothing cut at 200 %");
  await send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
  await send("Emulation.setEmulatedMedia", { features: [] });
  console.log("ok launch");
}, true);

// The other views, keyboard, narrow windows, dark mode and Slovak, in a lesson.
withApp(at("in-lesson"), async ({ js, size, click, button, more, shot, start, send, sleep, press }) => {
  const scheme = (value) => send("Emulation.setEmulatedMedia", { features: value ? [{ name: "prefers-color-scheme", value }] : [] });
  await scheme("light");
  await shot("light-today");
  await click(nav("/timetable"));
  await shot("light-grid");
  await js(`document.querySelector("table .lesson.current").focus()`);
  const label = () => js(`document.activeElement.getAttribute("aria-label")`);
  const before = await label();
  for (const key of ["ArrowRight", "ArrowDown", "ArrowUp", "ArrowLeft"]) {
    await press(key);
    if (key === "ArrowRight") assert.notEqual(await label(), before, "arrow right moves");
  }
  assert.equal(await label(), before, "arrows return");
  assert.equal(await js(`document.querySelectorAll('.sheet [data-cell][tabindex="0"]').length`), 1, "one tab stop");
  await press("Enter");
  await sleep(400);
  assert.equal(await js(`document.querySelector("aside h2").textContent`), "Slovenský jazyk a literatúra", "Enter shows the detail");
  await shot("lesson-detail");
  await press("Escape");
  await button("Times");
  await shot("week");
  assert.equal(await js(`document.title`), "Timetable – Tabula");
  await js(`for (let i = 0; i < 3; i++) document.querySelector('[aria-label="Next Week"]').click()`);
  await sleep(500);
  assert.match(await js(`document.querySelector("main h1").textContent`), /2 to 6 November/, "three quick clicks, three weeks");
  await button("Today");
  await more("Day");
  await shot("day");
  await button("Periods");
  await click('[aria-label="Next Week"]');
  await shot("grid-next-week");
  await button("Today");
  await size(800, 600);
  await shot("grid-800x600");
  await size(560, 800);
  assert.equal(await js(`!!document.querySelector("main table")`), false, "list below 600");
  await shot("list-560");
  await click(nav("/"));
  await shot("today-560");
  await size(480, 360);
  for (const path of ["/timetable", "/tasks", "/exams", "/"]) {
    await click(nav(path));
    await shot(`min-480x360${path === "/" ? "-today" : path.replace("/", "-")}`);
  }
  await size(1024, 640);
  await click(nav("/tasks"));
  await shot("tasks");
  for (const view of ["Board", "By subject", "Done"]) {
    await js(`[...document.querySelectorAll("main [role=tab]")].find((b) => b.textContent.trim() === "${view}").click()`);
    await sleep(200);
    await shot(`tasks-${view.toLowerCase().replace(" ", "-")}`);
  }
  await js(`document.querySelector("main [role=tab]").click()`);
  await click(nav("/exams"));
  await shot("exams");
  await button("Grades");
  await shot("grades");
  await scheme("dark");
  await click(nav("/"));
  await shot("dark-today");
  await click(nav("/timetable"));
  await shot("dark-grid");
  await start("sk");
  await shot("sk-today");
  await click(nav("/timetable"));
  await shot("sk-grid");
  await click(nav("/tasks"));
  await shot("sk-tasks");
  console.log("ok views");
});

// One edit there and back, with the keyboard: add, refuse, change in the dialog, delete, undo and redo.
withApp(at("in-lesson"), async ({ js, size, click, shot, send, sleep, press }) => {
  await size(1440, 900);
  await click(nav("/tasks"));
  const titles = () => js(`window.__TAURI_INTERNALS__.invoke("tasks").then((list) => list.groups.flatMap((group) => group.tasks).map((task) => task.title))`);
  const type = async (text) => { await send("Input.insertText", { text }); await sleep(400); };
  const said = () => js(`document.querySelector(".toast .text")?.textContent ?? ""`);
  const before = await titles();
  await js(`document.querySelector("[data-task]").focus()`);
  await press("n");
  await press("Enter");
  await sleep(300);
  assert.match(await js(`document.querySelector("main form [role=alert]").textContent`), /Write a title/, "an empty title is refused");
  await type("Nákres na biológiu");
  await press("Enter");
  await sleep(400);
  assert.deepEqual([await said(), (await titles()).includes("Nákres na biológiu")], ["Task added", true]);
  await js(`[...document.querySelectorAll("aside button")].find((b) => b.textContent.trim() === "Edit task").focus()`);
  await press("Enter");
  assert(await js(`document.querySelector("dialog[open]").contains(document.activeElement)`), "the dialog takes the focus");
  for (let i = 0; i < 14; i++) {
    await press("Tab");
    // Leaving the last control, Chromium passes through the window's own frame once.
    assert(await js(`document.activeElement === document.body || document.querySelector("dialog[open]").contains(document.activeElement)`), "Tab stays in the dialog");
  }
  await js(`document.querySelector("dialog [data-first]").select()`);
  await type("Nákres bunky");
  await shot("task-dialog");
  await press("Enter", 2);
  await sleep(400);
  assert.equal(await js(`document.activeElement.textContent.trim()`), "Edit task", "saved, and the focus is back");
  assert((await titles()).includes("Nákres bunky"));
  await js(`[...document.querySelectorAll("[data-task]")].find((b) => b.textContent.includes("Nákres bunky")).focus()`);
  await press("Delete");
  await sleep(300);
  assert.deepEqual([await said(), await titles()], ["Task deleted", before]);
  await shot("toast");
  await press("z", 2);
  await sleep(300);
  assert((await titles()).includes("Nákres bunky"), "Ctrl+Z");
  await press("y", 2);
  await sleep(300);
  assert.deepEqual(await titles(), before, "Ctrl+Y");
  // The last task goes, and the focus lands in the quick-add line, which was typed in before: Ctrl+Z still brings the task back.
  const left = () => js(`document.querySelectorAll("main [data-task]").length`);
  let gone = 0;
  for (; (await left()) > 0; gone++) {
    await js(`document.querySelector("main [data-task]").focus()`);
    await press("Delete");
    await sleep(400);
  }
  assert(await js(`document.activeElement.matches("main form input")`));
  await press("z", 2);
  await sleep(400);
  assert.equal(await left(), 1, "Ctrl+Z in the emptied line");
  await js(`document.querySelector("main form input").focus()`);
  await type("x");
  await press("z", 2);
  await sleep(400);
  assert.equal(await left(), 1, "typed text is the field's own to undo");
  await press("Escape");
  await js(`document.querySelector('[data-region="page"]').focus()`);
  for (let i = 1; i < gone; i++) {
    await press("z", 2);
    await sleep(200);
  }
  assert.deepEqual(await titles(), before, "all are back");
  console.log("ok editing");
});

withApp(at("in-lesson", "university"), async (app) => {
  const { js, click, shot, press, sleep } = app;
  await wholeTiles(app, "university");
  await click(nav("/absences"));
  await shot("university-absences");
  // The three numbers and the states are the core's.
  const counted = () => js(`window.__TAURI_INTERNALS__.invoke("absences").then(({ summary }) => [summary.total, ...["reached", "exceeded"].map((level) => summary.groups.filter((group) => group.level === level).length)])`);
  const before = await counted();
  assert.deepEqual(await js(`[...document.querySelectorAll(".numbers b")].map((b) => Number(b.textContent))`), before, "absences: the numbers");
  await js(`document.querySelectorAll("main [role=tab]")[1].click()`);
  await sleep(600);
  assert.equal(await js(`[...document.querySelectorAll("main a")].filter((a) => a.textContent.trim() === "Catch up").length`), before[0], "every missed lesson that counts is listed");
  await js(`[...document.querySelectorAll("main a")].find((a) => a.textContent.trim() === "Catch up").click()`);
  await sleep(500);
  await shot("university-catch-up");
  await js(`document.querySelector('[data-toggle="inspector"]').click()`);
  await sleep(200);
  await js(`[...document.querySelectorAll("aside button")].find((b) => b.textContent.trim() === "Remove my absence").click()`);
  await sleep(500);
  assert.equal((await counted())[0], before[0] - 1, "an absence removed");
  await press("z", 2);
  await sleep(400);
  assert.deepEqual(await counted(), before, "and taken back");
  await click(nav("/exams"));
  await shot("university-exams");
  console.log("ok university");
});

// Synthetic cases no fixture holds: the app's own answers, rewritten on the way in.
withApp(at("in-lesson"), async ({ js, size, click, button, shot, start, sleep, press }) => {
  const fake = () =>
    js(`
      const real = window.fetch.bind(window);
      window.__fake = {};
      window.fetch = async (input, init) => {
        const response = await real(input, init);
        const url = String(input.url ?? input);
        const change = url.startsWith("http://ipc.localhost/") && window.__fake[url.slice("http://ipc.localhost/".length)];
        if (!change) return response;
        const [value, outcome = "ok"] = change(await response.json());
        const headers = new Headers(response.headers);
        headers.set("Tauri-Response", outcome);
        return new Response(JSON.stringify(value), { headers });
      };
    `);
  await fake();
  // Three more lessons on Monday in the slot of the first one.
  await js(`window.__fake.timetable_week = (answer) => {
    const day = answer.week.days[0];
    const first = day.lessons[0];
    day.lessons.push(...[1, 2, 3].map((n) => ({ ...first, id: first.id + "-" + n, subject: day.lessons[n].subject })));
    return [answer];
  }`);
  await click(nav("/timetable"));
  // Two are drawn, the other two wait behind "+2".
  const crowd = `[...document.querySelector(".stack").querySelectorAll("[data-cell]")]`;
  {
    const name = "overlap";
    assert.deepEqual(await js(`${crowd}.map((e) => e.textContent.trim().slice(-3))`).then((all) => [all.length, all[2]]), [3, "+2"], name);
    await js(`${crowd}[0].focus()`);
    const reached = [];
    for (let i = 0; i < 3; i++) {
      reached.push(await js(`${crowd}.indexOf(document.activeElement)`));
      if (i < 2) await press("ArrowDown");
    }
    assert.deepEqual(reached, [0, 1, 2], `${name}: arrows`);
    await press("Enter");
    await shot(name);
    await press("ArrowDown");
    await press("Enter");
    await sleep(300);
    assert.equal(await js(`document.querySelector("aside h2").textContent`), "Fyzika", `${name}: the fourth lesson through the menu`);
    await press("Escape");
  }
  // Lessons of 10, 20, 30 and 40 minutes in the week by the clock.
  await js(`window.__fake.timetable_week = (answer) => {
    for (const day of answer.week.days) day.lessons.forEach((lesson, index) => {
      const [hour, minute] = lesson.startTime.split(":").map(Number);
      const end = hour * 60 + minute + [10, 20, 30, 40][index % 4];
      lesson.endTime = String(Math.floor(end / 60)).padStart(2, "0") + ":" + String(end % 60).padStart(2, "0");
    });
    return [answer];
  }`);
  await button("Times");
  await click('[aria-label="Next Week"]');
  await button("Today");
  for (const [width, height] of [[1440, 900], [1024, 640]]) {
    await size(width, height);
    assert.deepEqual(await js(cutLines), [], `short lessons at ${width}`);
    await shot(`times-short-${width}`);
  }
  await button("Periods");
  await js(`delete window.__fake.timetable_week`);
  await click(nav("/"));
  await click(nav("/timetable"));

  // Narrow columns: no subject code is cut or under its badge.
  for (const width of [600, 700, 760]) {
    await size(width, 640);
    const hidden = await js(`[...document.querySelectorAll("table .lesson")].filter((lesson) => {
      const code = lesson.querySelector(".code").getBoundingClientRect();
      const box = lesson.getBoundingClientRect();
      const badge = lesson.querySelector(".badge")?.getBoundingClientRect();
      return code.right > box.right || (badge && badge.left < code.right && badge.bottom > code.top + 1);
    }).length`);
    assert.equal(hidden, 0, `codes hidden at ${width}`);
    await shot(`grid-${width}`);
  }

  // Very long subject names.
  await js(`
    const long = (subject) => subject && (subject.name = subject.name + " a mimoriadne dlhé pomenovanie voliteľného seminára pre maturantov");
    window.__fake.library = (a) => (a.subjects.forEach((s) => long(s.subject)), [a]);
    window.__fake.tasks = (a) => ([...a.groups.flatMap((g) => g.tasks), ...a.completed].forEach((t) => long(t.subject)), [a]);
  `);
  for (const width of [600, 480]) {
    await size(width, 640);
    await click(nav("/"));
    await click(nav("/tasks"));
    await shot(`tasks-long-name-${width}`);
  }

  // A failing command, in Slovak.
  await size(1024, 640);
  await start("sk");
  await fake();
  await js(`window.__fake.tasks = () => [{ code: "storageDamaged", message: "The data file is damaged." }, "error"]`);
  await click(nav("/tasks"));
  assert.equal(await js(`document.querySelector("main [role=alert]").textContent.trim()`), "Údaje sa nedajú otvoriť");
  console.log("ok synthetic");
});

withApp(at("in-lesson", "elementary"), async (app) => {
  await wholeTiles(app, "elementary");
  console.log("ok elementary");
});

// Every page opened directly: while the day is not known yet, and when it cannot be read at all.
withApp(at("in-lesson"), async (app) => {
  const { js, send, shot, sleep } = app;
  await wholeTiles(app, "secondary");
  const subject = await js(`document.querySelector('nav a[href^="/subject/"]').getAttribute("href")`);
  await js(`localStorage.setItem("day", "late")`);
  await send("Page.enable");
  await send("Page.addScriptToEvaluateOnNewDocument", { source: `{
    const real = window.fetch.bind(window);
    window.fetch = async (input, init) => {
      const how = localStorage.getItem("day");
      const response = await real(input, init);
      if (!how || String(input.url ?? input) !== "http://ipc.localhost/today") return response;
      if (how === "late") return new Promise((done) => setTimeout(() => done(response), 1500));
      const headers = new Headers(response.headers);
      headers.set("Tauri-Response", "error");
      return new Response(JSON.stringify({ code: "invalidArgument", message: "The data file is damaged." }), { headers });
    };
  }` });
  for (const route of ["/timetable", "/tasks", "/exams", "/exams?view=grades", "/absences", subject]) {
    await js(`localStorage.setItem("day", "late"); location.replace(${JSON.stringify(route)})`);
    await sleep(1000);
    assert(await js(`!!document.querySelector("main h1")?.textContent.trim()`), `${route}: blank while the day is not known`);
    await sleep(1600);
    if (route.startsWith("/exams") || route === "/timetable") assert(await js(`!!document.querySelector("aside .month") || innerWidth < 1180`), `${route}: the month comes with the day`);
    await js(`localStorage.setItem("day", "broken"); location.replace(${JSON.stringify(route)})`);
    await sleep(1200);
    assert(await js(`!!document.querySelector("main h1")?.textContent.trim()`), `${route}: blank without the day`);
    assert(await js(`!document.getElementById("launch") && !document.querySelector(".app[inert]")`), `${route}: one failing command does not keep the app closed`);
    if (route !== "/timetable" && route !== "/absences") assert.match(await js(`document.querySelector("main [role=alert]")?.textContent ?? ""`), /\S/, `${route}: says that the day cannot be read`);
    if (route === "/exams") {
      const { data } = await send("Page.captureScreenshot", { format: "png" });
      writeFileSync(join(shots, "exams-day-broken.png"), Buffer.from(data, "base64"));
    }
  }
  await js(`localStorage.removeItem("day"); location.replace("/exams")`);
  await sleep(1200);
  await shot("exams-direct");
  console.log("ok direct");
});

// Counting all subjects together: one total, no limits anywhere. It is the setting of these two schools.
for (const fixture of ["secondary", "elementary"]) {
  withApp(at("in-lesson", fixture), async ({ js, size, shot, sleep }) => {
    await size(1440, 900);
    await js(`location.replace("/absences")`);
    await sleep(1200);
    const button = async (text, within = "main") => {
      await js(`[...document.querySelectorAll("${within} button")].find((b) => b.textContent.trim() === "${text}").click()`);
      await sleep(600);
    };
    await button("Track absences");
    // The first lessons of last week, missed.
    await js(`(async () => {
      const call = window.__TAURI_INTERNALS__.invoke;
      const { week } = await call("timetable_week", { date: "2026-10-07" });
      for (const day of week.days) for (const lesson of day.lessons.slice(0, 2)) {
        const lessonId = lesson.id.split(":").at(-2) ?? lesson.id;
        await call("set_absence", { lessonId, date: day.date, isAbsent: true }).catch(() => {});
      }
    })()`);
    await js(`location.replace("/absences")`);
    await sleep(1200);
    for (const mode of ["overall", "perCourse", "overall"]) {
      await js(`document.querySelector(".period button").click()`);
      await sleep(500);
      await js(`(() => { const s = document.querySelector("dialog select"); s.value = "${mode}"; s.dispatchEvent(new Event("change", { bubbles: true })); })()`);
      await sleep(100);
      assert.equal(await js(`document.querySelectorAll("dialog input").length`), mode === "overall" ? 0 : 1, "the usual limit belongs to counting by subject");
      await button("Save", "dialog");
      await sleep(500);
      const seen = await js(`(async () => {
        const { summary } = await window.__TAURI_INTERNALS__.invoke("absences");
        return { total: summary.total, numbers: [...document.querySelectorAll(".numbers b")].map((b) => Number(b.textContent)), rows: document.querySelectorAll("main .entry-row").length, subjects: new Set(summary.groups.map((g) => g.subject?.id)).size, states: document.querySelectorAll("main .state, main .limit, main .warning, aside .verdict").length, limit: /Your limit/.test(document.querySelector("aside").textContent) };
      })()`);
      assert(seen.total > 0, `${fixture}: something was missed`);
      assert.equal(seen.numbers[0], seen.total);
      if (mode === "overall") assert.deepEqual([seen.numbers.length, seen.rows, seen.states, seen.limit], [1, seen.subjects, 0, false], `${fixture}: overall`);
      else assert(seen.numbers.length === 3 && seen.states > 0 && seen.limit, `${fixture}: by subject`);
      await shot(`absences-${fixture}-${mode}`);
    }
    console.log(`ok overall ${fixture}`);
  });
}

// Updates, against the fake status of the back-end: from the first word at the foot to the restart that comes back.
withApp({ ...at("in-lesson"), TABULA_UPDATE_FAKE: "available" }, async ({ js, size, click, shot, start, visit, sleep, press }) => {
  await size(1440, 900);
  const foot = () => js(`document.querySelector("nav button.line")?.getAttribute("aria-label") ?? ""`);
  const popover = () => js(`document.querySelector(".calm:popover-open")?.innerText ?? ""`);
  const until = async (test, what) => { for (let i = 0; !(await test()); i++) { assert(i < 100, what); await sleep(100); } };
  const use = async (text, within = ".calm") => {
    await js(`(() => { const b = [...document.querySelectorAll("${within} button")].find((b) => b.textContent.trim() === "${text}"); b.focus(); b.click(); })()`);
    await sleep(300);
  };
  assert.equal(await foot(), "Update available, Tabula 1.4.0");
  await js(`document.querySelector("nav button.line").focus()`);
  await press("Enter");
  await sleep(300);
  assert(await js(`document.activeElement.matches(".calm")`), "the focus starts on the popover, not on a button");
  await shot("update-available");
  await press("Escape");
  assert(await js(`document.activeElement.matches("nav button.line")`), "Escape gives the focus back");
  await press("Enter");
  // With None the line moves in steps of 10 %, as when the system asks for less motion.
  await js(`localStorage.setItem("shell.motion", "none")`);
  await visit("/");
  await js(`(() => { window.widths = new Set(); const look = () => { const bar = document.querySelector("nav button.line .bar i"); if (bar) widths.add(parseFloat(bar.style.width)); requestAnimationFrame(look); }; look(); document.querySelector("nav button.line").focus(); })()`);
  await press("Enter");
  await use("Download");
  assert.match(await foot(), /^Downloading/);
  await until(async () => /^Update ready/.test(await foot()), "ready after the download");
  const widths = await js("[...widths]");
  assert(widths.some((width) => width > 0 && width < 100) && widths.every((width) => Math.round(width * 1e6) % 1e7 === 0), `in steps: ${widths}`);
  assert.match(await popover(), /Your notes are saved first/);
  assert(await js(`document.activeElement !== document.body`), "the focus stays in the popover");
  await use("Later");
  assert.match(await foot(), /^Installs later/);
  await click(nav("/tasks"));
  await js(`(() => { const i = document.querySelector("main form input"); i.focus(); i.value = "Návrh"; i.dispatchEvent(new Event("input", { bubbles: true })); })()`);
  await js(`window.__TAURI_INTERNALS__.invoke("update_restart")`);
  await sleep(400);
  assert.match(await js(`document.querySelector("dialog[open]").innerText`), /Save what you were writing/, "an open form is asked about");
  await shot("update-unsaved");
  await use("Don’t save", "dialog[open]");
  await until(() => js(`window.__TAURI_INTERNALS__.invoke("update_status", { language: "en" }).then((s) => s.error?.code === "busy")`), "the fake installation comes back");
  await until(() => js(`document.activeElement === document.querySelector("main form input")`), "the focus is in the form again");
  // "Don't save" counted for that request only: what is typed since is asked about again, and nobody has to hurry.
  await js(`(() => { const i = document.querySelector("main form input"); i.value = "Druhý návrh"; i.dispatchEvent(new Event("input", { bubbles: true })); })()`);
  await js(`window.__TAURI_INTERNALS__.invoke("update_restart")`);
  await sleep(10_500);
  const updateNow = `window.__TAURI_INTERNALS__.invoke("update_status", { language: "en" })`;
  assert.deepEqual(await js(`${updateNow}.then((s) => [s.state, s.error, !!document.querySelector("dialog[open]")])`), ["preparing", null, true], "asked again, and waited for longer than ten seconds");
  await use("Keep editing", "dialog[open]");
  assert.deepEqual(await js(`${updateNow}.then((s) => [s.state, s.error])`), ["scheduled", null], "it goes on waiting");
  for (const locale of ["en", "sk"]) {
    await start(locale);
    for (const what of ["", "/updates", "/changes"]) {
      await visit(`/settings${what}`);
      for (const [width, height] of [[1024, 640], [560, 640], [360, 400]]) {
        await size(width, height);
        await shot(`settings${what.replace("/", "-")}-${locale}-${width}`);
      }
      await size(1440, 900);
    }
    await visit("/settings/updates");
    assert.equal(await js(`document.querySelector(".setting img").width`), 44, "the mark beside the version");
    const switches = () => js(`[...document.querySelectorAll("[role=switch]")].map((b) => b.ariaChecked + (b.ariaDisabled ? " blocked" : "")).join()`);
    await js(`document.querySelectorAll("[role=switch]")[1].click()`);
    await sleep(300);
    const chosen = await switches();
    await js(`document.querySelectorAll("[role=switch]")[0].click()`);
    await sleep(300);
    assert.equal(await switches(), "false,false blocked", "installing by itself needs the daily look");
    await js(`document.querySelectorAll("[role=switch]")[0].click()`);
    await sleep(300);
    assert.equal(await switches(), chosen, "the earlier choice comes back");
  }
  // The place for the tray's "Check for updates".
  await js(`dispatchEvent(new CustomEvent("open-view", { detail: "today" }))`);
  await sleep(400);
  await js(`dispatchEvent(new CustomEvent("open-view", { detail: "updates" }))`);
  await sleep(400);
  assert.equal(await js("location.pathname"), "/settings/updates");
  console.log("ok updates");
});

// From "ready" on nothing can be written, not even into an open dialog; when the installation does not take place, all is as before.
withApp({ ...at("in-lesson"), TABULA_UPDATE_FAKE: "ready" }, async ({ js, size, click, send, press, sleep }) => {
  await size(1440, 900);
  await click(nav("/tasks"));
  await click("[data-task]");
  await js(`[...document.querySelectorAll("aside button")].find((b) => b.textContent.trim() === "Edit task").click()`);
  await sleep(400);
  const field = `document.querySelector("dialog[open] input:not([type=checkbox])")`;
  // Only entered, not changed: no question is asked.
  await js(`(() => { ${field}.focus(); ${field}.select(); })()`);
  const read = () => js(`(() => { const d = document.querySelector("dialog[open]"); return { value: ${field}?.value, isHeld: !!d?.inert && !!document.querySelector(".app")?.inert, hasFocus: document.activeElement === ${field}, spoken: document.querySelector("[data-spoken=updates]").textContent }; })()`);
  const before = await read();
  assert(before.hasFocus && !before.isHeld);
  // The copy of a page that leaves can hold a form too: it is only a picture, and nobody is asked about it.
  await js(`document.querySelector(".outgoing").innerHTML = "<form data-draft></form>"`);
  await js(`(() => { const p = document.querySelector("[data-spoken=updates]"); window.__said = []; new MutationObserver(() => window.__said.push(p.textContent)).observe(p, { childList: true, characterData: true, subtree: true }); })()`);
  await js(`window.__TAURI_INTERNALS__.invoke("update_restart")`);
  for (let i = 0; !(await read()).isHeld; i++) { assert(i < 300, "the page is held"); await sleep(10); }
  // The fake installation fails after a second; all of this comes before.
  await press("x");
  await send("Input.insertText", { text: "input method" });
  const got = await js(`(() => {
    const data = new DataTransfer(); data.setData("text/plain", "pasted");
    return [${field}.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true })),
      ${field}.dispatchEvent(new DragEvent("drop", { dataTransfer: data, bubbles: true, cancelable: true }))];
  })()`);
  // Made by a script they never insert anything: what counts is that the page refused them.
  assert.deepEqual(got, [false, false], "paste and drop are refused");
  const { x, y } = await js(`(() => { const b = [...document.querySelectorAll("dialog[open] button")].find((b) => b.textContent.trim() === "Cancel").getBoundingClientRect(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 }; })()`);
  for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
  const held = await read();
  assert(held.isHeld, "still held, so the attempts counted");
  assert.deepEqual([held.value, held.hasFocus, held.spoken], [before.value, false, "Preparing the update"], "nothing arrived");
  assert.equal(await js(`window.__said.filter((text) => text === "Preparing the update").length`), 1, "said once");
  for (let i = 0; (await read()).isHeld; i++) { assert(i < 100, "given back"); await sleep(100); }
  await sleep(200);
  assert((await read()).hasFocus, "in the same field again");
  await send("Input.insertText", { text: "Znova píšem" });
  await sleep(200);
  assert.match((await read()).value, /Znova píšem/);
  // Unsaved, it would be asked about when this copy is closed, and rightly so. On a busy computer the page is still loading
  // when that happens, which must work too: the update waits, so the page is asked first.
  await js("location.reload()");
  await sleep(1000);
  assert.equal(await js(`!!document.querySelector("form[data-draft]")`), false);
  console.log("ok updates hold the page");
});

// The old page leaves and the new one slides in after a click: at both speeds, not with None or when the system asks for
// less motion, not from the keyboard, not for a tab, not in a hurry.
withApp(at("in-lesson"), async ({ js, size, click, shot, start, send, sleep, press }) => {
  await size(1440, 900);
  // Every movement of the page area is counted and held where it starts, so nothing here depends on the clock.
  const hold = () => js(`(() => {
    const real = Element.prototype.animate;
    window.moved = [];
    window.unheld = () => (Element.prototype.animate = real);
    Element.prototype.animate = function (...how) {
      const movement = real.apply(this, how);
      if (this.matches("main > .scroll")) moved.push(how[1] + " " + how[0][0].transform);
      if (this.matches("main > .scroll, .outgoing > .scroll")) movement.pause();
      return movement;
    };
  })()`);
  await hold();
  const row = (index) => `document.querySelectorAll('nav a[href^="/subject/"]')[${index}]`;
  const SLOW = "500 translateX(56px)";
  const FAST = "320 translateX(40px)";
  /** The movements since the last time, how visible the page is, and the heading of the page that leaves. */
  const seen = async () => {
    await sleep(400);
    return js(`[moved.splice(0).join(), Number(getComputedStyle(document.querySelector("main > .scroll")).opacity), document.querySelector(".outgoing h1")?.textContent ?? ""]`);
  };
  const press2 = async (target) => {
    const [x, y] = await js(`(() => { const r = ${target}.getBoundingClientRect(); return [r.left + Math.min(60, r.width / 2), r.top + r.height / 2]; })()`);
    for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
  };
  const mouse = (index) => press2(row(index));
  const heading = () => js(`document.querySelector("main h1").textContent`);
  const names = await js(`[0, 1, 2].map((index) => [...document.querySelectorAll('nav a[href^="/subject/"]')][index].querySelector(".cut").textContent)`);
  const today = await heading();
  await mouse(0);
  assert.deepEqual(await seen(), [SLOW, 0, today], "a click: the old page leaves, the new one comes in");
  assert.equal(await heading(), names[0]);
  assert.deepEqual(await js(`(() => { const box = document.querySelector(".outgoing"); return [box.inert, box.ariaHidden, getComputedStyle(box).pointerEvents, box.querySelector("dialog")]; })()`), [true, "true", "none", null], "the old page is only a picture");
  assert.equal(await js(`(() => { const r = document.querySelector("main h1").getBoundingClientRect(); return !!document.elementFromPoint(r.left + 5, r.top + 5).closest("main"); })()`), true, "a click reaches the new page at once");
  await js(`${row(1)}.focus()`);
  await press("Enter");
  assert.deepEqual(await seen(), ["", 1, ""], "the keyboard: at once, also while the last page still came in");
  assert.equal(await js(`document.activeElement === ${row(1)}`), true, "the focus stays in the sidebar");
  await mouse(2);
  assert.deepEqual(await seen(), [SLOW, 0, names[1]], "the mouse again");
  // Back is the way back.
  await press2(`document.querySelectorAll('header [data-bar="history"]')[0]`);
  assert.deepEqual(await seen(), ["500 translateX(-56px)", 0, names[2]], "Back comes from the other side");
  // The same kind of click, long after the last one: only the wish for less motion can stop it.
  const less = (on) => send("Emulation.setEmulatedMedia", { features: on ? [{ name: "prefers-reduced-motion", value: "reduce" }] : [] });
  await less(true);
  assert.deepEqual(await seen(), ["", 1, ""], "less motion ends what moves");
  await mouse(0);
  assert.deepEqual(await seen(), ["", 1, ""], "less motion");
  await less(false);
  // A tab inside a page.
  await press2(`document.querySelector('nav a[href="/exams"]')`);
  assert.equal((await seen())[0], SLOW);
  await press2(`document.querySelectorAll('main [role=tab]')[1]`);
  assert.equal((await seen())[0], "", "a tab does not move");

  // A page of 1,500 elements is copied; with one more only the new page moves.
  const fill = (most) => js(`(() => { const page = document.querySelector("main > .scroll"), box = page.firstElementChild; for (let left = ${most} - page.getElementsByTagName("*").length; left > 0; left--) box.append(document.createElement("i")); return page.getElementsByTagName("*").length; })()`);
  await mouse(0);
  await seen();
  assert.equal(await fill(1500), 1500);
  await mouse(1);
  assert.deepEqual(await seen(), [SLOW, 0, names[0]], "at the limit");
  assert.equal(await fill(1501), 1501);
  await mouse(2);
  assert.deepEqual(await seen(), [SLOW, 0, ""], "above it: no copy");

  // The setting counts at once, for everything that moves.
  const choose = (text) => press2(`[...document.querySelectorAll("main [role=radio]")].find((b) => b.textContent.trim() === "${text}")`);
  const everything = () => js(`[document.documentElement.dataset.motion, getComputedStyle(document.querySelector("nav a")).transitionDuration, localStorage.getItem("shell.motion")]`);
  const group = `document.querySelector('[role=radiogroup][aria-label="Animations"]')`;
  const note = () => js(`document.getElementById(${group}.getAttribute("aria-describedby")).textContent`);
  const settings = `document.querySelector("#settings")`;
  await press2(settings);
  assert.equal((await seen())[0], SLOW);
  await js("unheld()");
  await sleep(300);
  await js(`document.querySelector('nav a[href="/tasks"]').click()`);
  await sleep(700);
  await press2(settings);
  await sleep(100);
  assert(await js(`(window.copy = new WeakRef(document.querySelector(".outgoing > .scroll"))) && true`), "a copy leaves");
  await sleep(600);
  await send("HeapProfiler.collectGarbage");
  assert.equal(await js("copy.deref() === undefined"), true, "and is out of memory");
  assert.deepEqual(await js(`[document.querySelector(".outgoing").childElementCount, document.querySelector("main > .scroll").getAnimations().length]`), [0, 0], "at the end the old page is gone");
  await hold();
  await choose("Faster");
  assert.deepEqual(await everything(), ["faster", "0.12s", "faster"]);
  await sleep(300);
  await mouse(0);
  assert.equal((await seen())[0], FAST);
  await press2(settings);
  assert.equal((await seen())[0], FAST);
  await choose("None");
  assert.deepEqual(await everything(), ["none", "0s", "none"], "None stops everything");
  assert.deepEqual(await seen(), ["", 1, ""], "and what moves right now");
  await mouse(0);
  assert.deepEqual(await seen(), ["", 1, ""], "None");
  await press2(settings);
  assert.equal((await seen())[0], "");
  // From the keyboard, and with the note when the system asks.
  await js(`${group}.querySelector("[aria-checked=true]").focus()`);
  await press("ArrowRight");
  assert.deepEqual(await js(`[document.activeElement.textContent.trim(), document.activeElement.ariaChecked, document.documentElement.dataset.motion]`), ["Default", "true", "default"]);
  assert.doesNotMatch(await note(), /Your system/);
  await less(true);
  await sleep(100);
  assert.deepEqual(await everything(), ["none", "0s", "default"], "the system wins over the setting");
  assert.match(await note(), /Your system asks for less motion, so animations are off\./);
  await shot("settings-animations-system");
  await less(false);
  // Two pages at the same moment: the clock of the page stands still for it. The last one here:
  // after that time every click is "in a hurry".
  await js("performance.now = () => 1e9");
  await mouse(1);
  assert.deepEqual(await seen(), [SLOW, 0, "Settings"], "the first of two");
  await mouse(2);
  assert.deepEqual(await seen(), ["", 1, ""], "in a hurry: the first movement is dropped, one whole page is left");
  await js("delete performance.now");
  // The scroll position comes back with a page whose data comes a moment later (KI-39).
  await size(1024, 400);
  await click(nav("/timetable"));
  await js(`${row(0)}.click()`);
  await sleep(700);
  const left = await js(`(() => { const s = document.querySelector("main > .scroll"); s.scrollTo({ top: 150 }); return s.scrollTop; })()`);
  assert(left > 100, "the page is long enough for this check");
  await click(nav("/tasks"));
  await press("ArrowLeft", 1);
  await sleep(600);
  assert.equal(await js(`document.querySelector("main > .scroll").scrollTop`), left, "Back finds the place");
  // The choice holds from the first moment of the next start.
  await js(`localStorage.setItem("shell.motion", "none"); location.replace("/")`);
  await sleep(300);
  assert.equal(await js("document.documentElement.dataset.motion"), "none");
  await start("en");
  console.log("ok page transition");
});

// The focus never falls out of the window: after every action that takes away its own button.
withApp(at("in-lesson"), async ({ js, size, click, sleep }) => {
  await size(1440, 900);
  const held = () => js(`(() => { const e = document.activeElement; return e === document.body ? "" : (e.getAttribute("aria-label") ?? e.textContent).trim().slice(0, 40) || e.dataset.region; })()`);
  const said = () => js(`document.querySelector(".toast .text")?.textContent ?? ""`);
  /** Presses a button that has the focus, as a person with a keyboard does. */
  const use = async (text, within, toast, next) => {
    await js(`(() => { const b = [...document.querySelectorAll("${within} button")].find((b) => b.textContent.trim() === "${text}"); if (!b) throw Error("no button ${text}"); b.focus(); b.click(); })()`);
    await sleep(900);
    const now = await held();
    assert(now, `${text}: the focus is lost`);
    if (toast) assert.equal(await said(), toast);
    if (next) assert.equal(now, next, `the focus after ${text}`);
    console.log(`   ${text} -> ${now}`);
  };
  await click(nav("/timetable"));
  await sleep(1000);
  await js(`document.querySelector("table .lesson.current").focus(); document.activeElement.click()`);
  await sleep(500);
  await use("Cancel this lesson", "aside", "Lesson cancelled", "Restore this lesson");
  await use("Undo", ".toast", "Undone: Lesson cancelled");
  await use("Redo", ".toast");
  await use("Restore this lesson", "aside", "Lesson restored");
  await click(nav("/tasks"));
  await js(`document.querySelectorAll("main [data-task]")[1].click()`);
  await sleep(400);
  await use("Delete", "aside", "Task deleted");
  await use("Undo", ".toast");
  await click(nav("/exams"));
  await js(`[...document.querySelectorAll("main a")].find((a) => a.textContent.trim() === "Open exam").click()`);
  await sleep(600);
  await use("Mark done", "aside");
  await use("Open again", "aside");
  await use("Delete exam", "aside", "Exam deleted", "Exams");
  await use("Undo", ".toast");
  console.log("ok focus");
});

// The note page, on notes made through the app's own commands: it opens, is written in and says "Saved" only then; no size cuts it.
const notes = { literature: (task) => update("literature", task), every: () => update("every") };
withApp(at("in-lesson"), async ({ js, send, size, shot, visit, press, click, start, sleep }) => {
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const task = (await ask("tasks")).groups.flatMap((group) => group.tasks)[0].id;
  const subjectId = (await ask("library")).subjects.find((item) => /slov/i.test(item.subject.name)).subject.id;
  const page = `/page/${await makeNote(js, "Literárne druhy", notes.literature(task), { subjectId, spellLanguage: "sk" })}`;
  const every = await makeNote(js, "Every block", notes.every());
  await js(`localStorage.setItem("shell.embedsOnClick", "yes")`);
  const empty = await makeNote(js, "");
  const edits = async (id) => (await ask("note_history", { id })).points.reduce((all, point) => all + point.edits, 0);
  const type = async (text) => {
    for (const key of text) {
      const code = /^[a-z0-9]$/i.test(key) ? key.toUpperCase().charCodeAt(0) : 0;
      await send("Input.dispatchKeyEvent", { type: "keyDown", key, text: key, windowsVirtualKeyCode: code });
      await send("Input.dispatchKeyEvent", { type: "keyUp", key, windowsVirtualKeyCode: code });
    }
    await sleep(200);
  };
  const saved = async () => {
    for (let i = 0; (await js(`document.querySelector("[data-saved]").dataset.saved`)) !== "saved" && i < 40; i++) await sleep(100);
    return js(`document.querySelector("[data-saved]").dataset.saved`);
  };
  const text = `document.querySelector(".ProseMirror")`;
  const focused = `document.activeElement === ${text}`;
  for (const [width, height] of [[1440, 900], [1024, 640], [800, 600], [560, 640], [320, 480]]) {
    await size(width, height);
    await visit(page);
    await shot(`note-${width}`);
    const bar = await js(`(() => { const bar = document.querySelector("[role=toolbar]").getBoundingClientRect(), sheet = document.querySelector(".paper").getBoundingClientRect(); return bar.left >= sheet.left && bar.right <= sheet.right; })()`);
    assert(bar, `the toolbar fits at ${width}`);
  }
  await size(1024, 640);
  await visit(`/page/${every}`);
  assert.equal(await js(`document.querySelector("[data-saved]").dataset.saved`), "saved");
  assert.equal(await edits(every), 1, "opening writes nothing");
  assert.equal(await js(`document.querySelectorAll(".ProseMirror .card").length > 11 && document.querySelectorAll(".ProseMirror .katex").length`), 4);
  // Cards, and a page that waits for "Load": nothing is framed, nothing is asked of them, and a click stays out of the app's own window.
  await click(".ProseMirror .embed .open");
  assert.deepEqual(await js(`[document.querySelectorAll(".ProseMirror .embed").length, document.querySelectorAll("iframe").length, performance.getEntriesByType("resource").filter((entry) => !["http://tauri.localhost", "http://ipc.localhost", "data:", "blob:"].some((own) => entry.name.startsWith(own))).length, document.querySelectorAll('[data-region="toast"]').length]`), [3, 0, 0, 0]);
  // Focus mode steps the chrome back without moving the text, and Esc leaves it. Then export (a test run has no system dialog, so
  // it says that it could not) and import, whose file field is answered here instead of by the system.
  await visit(page);
  const chord = async (key, modifiers) => {
    for (const type of ["keyDown", "keyUp"]) await send("Input.dispatchKeyEvent", { type, key, code: "Key" + key.toUpperCase(), windowsVirtualKeyCode: key.toUpperCase().charCodeAt(0), modifiers });
    await sleep(300);
  };
  const chrome = () => js(`[getComputedStyle(document.querySelector('[data-region="sidebar"]')).visibility, Math.round(document.querySelector(".paper").getBoundingClientRect().left)]`);
  const [shown, left] = await chrome();
  await chord("f", 2 | 8);
  assert.deepEqual([shown, await chrome()], ["visible", ["hidden", left]]);
  await shot("note-focus");
  await press("Escape");
  await sleep(300);
  assert.deepEqual(await chrome(), ["visible", left]);
  // With the caret in the text, where the editor takes every Escape for itself.
  await js(`document.querySelector(".ProseMirror").focus()`);
  await chord("f", 2 | 8);
  await press("Escape");
  await sleep(300);
  assert.deepEqual(await chrome(), ["visible", left], "Escape leaves from the text");
  // Started from the panel, the keyboard ends up in the text.
  await size(1440, 900);
  await js(`[...document.querySelectorAll("aside [role=tab]")].at(-1).click()`);
  await sleep(200);
  await js(`const b = [...document.querySelectorAll("aside button")].find((b) => b.textContent.trim() === "Focus mode"); b.focus(); b.click()`);
  await sleep(300);
  assert.equal(await js(`document.activeElement.classList.contains("ProseMirror")`), true);
  await press("Escape");
  await sleep(300);
  await size(1024, 640);
  await chord("p", 2);
  assert.match(await js(`document.querySelector('[data-region="toast"]').innerText`), /print window could not be opened/);
  await visit(`/subject/${subjectId}`);
  await js(`HTMLInputElement.prototype.click = function () { const files = new DataTransfer(); files.items.add(new File(["# Imported\\n\\n- [x] done <script>x()</script>"], "Imported tides.md")); this.files = files.files; this.onchange(); }`);
  await click("main .split .more");
  await js(`[...document.querySelectorAll("main [role^=menuitem]")].find((b) => b.textContent.trim() === "Import Markdown file").click()`);
  await sleep(1200);
  assert.deepEqual(await js(`[document.querySelector("h1 textarea").value, document.querySelector(".ProseMirror h1").textContent, document.querySelectorAll(".ProseMirror li input:checked").length, document.querySelectorAll(".ProseMirror script").length]`), ["Imported tides", "Imported", 1, 0]);
  // A note of a newer version, by an answer put in the way of the real one.
  const opened = { status: "readOnly", reason: "newer", recovered: 0, note: { text: "", content: [{ type: "paragraph", attrs: {}, content: [{ text: "This text is known.", marks: { bold: {} } }] }, { type: "hologram", attrs: {}, content: [{ type: "paragraph", attrs: {}, content: [{ text: "This block is not.", marks: {} }] }] }] } };
  await answerWith(js, "open_note", { answer: opened });
  await click('nav a[href="/tasks"]');
  await js("history.back()");
  await sleep(700);
  assert.deepEqual(await js(`[document.querySelectorAll(".ProseMirror, [contenteditable]").length, document.querySelectorAll("main [role=toolbar] button:not([aria-disabled])").length, document.querySelector(".note-text .card").innerText.split("\\n")]`), [0, 1, ["This block needs a newer version of Tabula", "This block is not."]]);
  // From the title into the text, a block by its command, its menu, and out again: all by keyboard.
  await visit(`/page/${empty}`);
  await js(`document.querySelector("h1 textarea").focus()`);
  await type("Tides");
  await press("Enter");
  assert(await js(focused), "Enter in the title leads into the text");
  await type("/todo");
  assert.equal(await js(`document.getElementById(${text}.getAttribute("aria-activedescendant"))?.innerText.split("\\n")[0]`), "Checklist");
  await press("Enter");
  await type("read");
  assert.equal(await js(`${text}.querySelector("ul[data-type=taskList] p").textContent`), "read");
  assert.equal(await saved(), "saved");
  await js(`${text}.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }))`);
  await sleep(300);
  assert.equal(await js(`document.activeElement.innerText.trim()`), "Turn into");
  await shot("note-menu");
  await press("Escape");
  assert(await js(focused), "Escape gives the focus back to the text");
  await press("Escape");
  await press("Tab");
  assert(!(await js(focused)), "Escape, then Tab leaves the text");
  // The page's menu and the palette have the note's commands.
  const named = (role) => js(`[...document.querySelectorAll("[role=${role}]")].map((item) => item.innerText.trim()).filter((name) => name.startsWith("Export as") || name === "Focus mode")`);
  await press("k", 2, "KeyK");
  await sleep(300);
  assert.deepEqual(await named("option"), ["Export as Markdown", "Export as Word", "Export as Plain text", "Export as Web page", "Export as PDF", "Focus mode"]);
  await press("Escape");
  await sleep(300);
  await js(`document.querySelector("header [data-menu]").click()`);
  await sleep(300);
  assert.deepEqual(await named("menuitem"), ["Export as…", "Focus mode"]);
  await js(`[...document.querySelectorAll("[role=menuitem]")].find((item) => item.innerText.trim() === "Focus mode").click()`);
  await sleep(500);
  assert(await js(`${focused} && !!document.documentElement.dataset.focus`), "focus mode from the page menu, with the keyboard in the text");
  await press("Escape");
  await sleep(300);
  assert(!(await js(`document.documentElement.dataset.focus`)), "Escape leaves focus mode");
  // Homework from the whole note selected: the task and its block are there together, and Ctrl+Z takes both.
  const count = async () => [(await ask("tasks")).groups.flatMap((group) => group.tasks).filter((item) => item.title.endsWith("Read page 42")).length, await js(`document.querySelectorAll(".ProseMirror .homework").length`)];
  await js(`${text}.focus()`);
  await press("a", 2, "KeyA");
  await press("M", 10, "KeyM");
  await type("Read page 42");
  await press("Enter");
  await sleep(700);
  assert.deepEqual([await count(), await saved()], [[1, 1], "saved"]);
  await press("z", 2, "KeyZ");
  await sleep(700);
  assert.deepEqual(await count(), [0, 0]);
  await press("y", 2, "KeyY");
  await sleep(700);
  assert.deepEqual(await count(), [1, 1]);
  // Ctrl+Z stays in the note, however often: the planner keeps its last edit.
  const planner = (await ask("can_undo_redo")).undo;
  for (let i = 0; i < 12; i++) await press("z", 2, "KeyZ");
  assert.equal(await js(`${text}.textContent.trim()`), "");
  assert.equal((await count())[0], 0);
  assert.equal((await ask("can_undo_redo")).undo, planner === null ? null : "task.delete");
  // Text that could not be stored survives leaving the page, and quitting asks about it.
  const drafts = () => js(`document.querySelectorAll("form[data-draft]").length`);
  await answerWith(js, "write_note", { error: { code: "storageUnavailable", message: "" } });
  await js(`${text}.focus()`);
  await type("x");
  await click('nav a[href="/tasks"]');
  await sleep(400);
  assert.equal(await drafts(), 1);
  await js(`dispatchEvent(new Event("quit-asked"))`);
  await sleep(500);
  assert.equal(await js(`document.querySelector("dialog[open] #quit")?.textContent`), "Not everything is saved");
  await shot("note-quit");
  await press("Escape");
  await js("history.back()");
  await sleep(700);
  assert.match(await js(`${text}.textContent`), /x/);
  await answerWith(js, "write_note");
  assert.equal(await saved(), "saved");
  assert.equal(await drafts(), 0);
  // What storage refuses for good is said, and the student can go back to what is stored.
  await answerWith(js, "write_note", { answer: { status: "refused", reason: "tooLarge" } });
  await js(`${text}.focus()`);
  await type("y");
  await sleep(300);
  assert.deepEqual(await js(`[${text}.isContentEditable, document.querySelectorAll(".notice button").length]`), [false, 1]);
  await answerWith(js, "write_note");
  await click(".notice button");
  await sleep(700);
  assert.deepEqual(await js(`[${text}.isContentEditable, ${text}.textContent.includes("x"), ${text}.textContent.includes("y")]`), [true, true, false]);
  assert.equal(await drafts(), 0);
  // The title bar belongs to the page: gone with it.
  await js(`document.querySelector('nav a[href="/tasks"]').click()`);
  await sleep(400);
  assert.equal(await js(`document.querySelectorAll("header .crumbs, header [data-saved]").length`), 0);
  const failures = [];
  for (const locale of ["sk", "de", "ja"]) {
    await start(locale);
    for (const width of [1440, 1024, 560]) {
      await size(width, 640);
      await visit(page);
      const cut = await js(`[...document.querySelectorAll("header button, [role=toolbar] button, .chips > *, aside button")].filter((e) => e.clientWidth && !e.closest("[popover]") && e.scrollWidth > e.clientWidth + 1).map((e) => e.innerText.trim())`);
      if (cut.length || (await js(sideways)) > 0) failures.push(`${locale} ${width}: ${cut.join(" | ")}`);
    }
  }
  assert.deepEqual(failures, []);
  await start("en");
  console.log("ok notes");
});

withApp(at("in-lesson"), embeds, true);
// The tools of a table, with the mouse and by keyboard alone; what they make is stored; a screen reader gets a real table.
withApp(at("in-lesson"), async ({ js, send, shot, visit, press, size, sleep }) => {
  const id = await makeNote(js, "Tables", notes.literature(""));
  await size(1440, 900);
  await visit(`/page/${id}`);
  const middle = (selector, index = 0) => js(`(() => { const box = document.querySelectorAll(${JSON.stringify(selector)})[${index}].getBoundingClientRect(); return [box.left + box.width / 2, box.top + box.height / 2, box.right]; })()`);
  const mouse = async (type, x, y) => (await send("Input.dispatchMouseEvent", { type, x, y, button: type === "mouseMoved" ? "none" : "left", buttons: type === "mousePressed" ? 1 : 0, clickCount: type === "mouseMoved" ? 0 : 1 }), await sleep(120));
  const drag = async ([x, y], [toX, toY]) => {
    await mouse("mousePressed", x, y);
    for (let step = 1; step <= 5; step++) await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x + ((toX - x) * step) / 5, y: y + ((toY - y) * step) / 5, button: "left", buttons: 1 });
    await mouse("mouseReleased", toX, toY);
    await sleep(200);
  };
  const rows = () => js(`[...document.querySelectorAll(".ProseMirror tr")].map((row) => [...row.children].map((cell) => cell.innerText.trim().split("\\n")[0] + (cell.colSpan > 1 ? ">" + cell.colSpan : "")).join("|"))`);
  const on = () => js(`document.activeElement.textContent.trim()`);
  const choose = async (...letters) => { for (const letter of letters) await press(letter); };
  const menu = () => js(`document.querySelector(".ProseMirror").dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }))`).then(() => sleep(300));
  // The grip of a row: its menu has the focus, and Escape gives it back with the row still selected.
  const [x, y] = await middle(".ProseMirror td");
  await mouse("mouseMoved", x, y);
  await sleep(200);
  assert.deepEqual(await js(`[...document.querySelectorAll("[data-grip]")].map((grip) => grip.ariaLabel)`), ["Row 2", "Column 1", "Width of column 1"]);
  await js(`document.querySelector("[data-grip].row").click()`);
  await sleep(300);
  assert.deepEqual([await on(), await js(`document.activeElement.role + document.activeElement.ariaChecked`), await js(`document.querySelectorAll(".selectedCell").length`)], ["Header row", "menuitemcheckboxtrue", 3]);
  await shot("table-row-menu");
  await press("Escape");
  await sleep(200);
  assert.equal(await js(`document.querySelectorAll(".ProseMirror-focused .selectedCell").length`), 3);
  // Cells by mouse, merged and split by keyboard, one step of undo each.
  const before = await rows();
  await drag(await middle(".ProseMirror td", 1), await middle(".ProseMirror td", 5));
  assert.equal(await js(`document.querySelectorAll(".selectedCell").length`), 4);
  await menu();
  await shot("table-cells-menu");
  assert.equal(await on(), "Merge cells");
  await press("Enter");
  await sleep(200);
  assert.equal((await rows())[1].endsWith(">2"), true);
  await press("z", 2, "KeyZ");
  assert.deepEqual(await rows(), before);
  // A column by keyboard alone, and words in it.
  await press("Escape");
  await menu();
  await choose("C", "C", "C");
  assert.equal(await on(), "Column");
  await press("ArrowRight");
  await sleep(200);
  await choose("I", "I");
  assert.equal(await on(), "Insert column right");
  await press("Enter");
  await sleep(200);
  assert.deepEqual((await rows()).map((row) => row.split("|").length), [4, 4, 4, 4]);
  // An edge: dragged, then moved with the keys. Nothing else changes its width.
  const widths = () => js(`[...document.querySelectorAll(".ProseMirror tr:first-child > *")].map((cell) => Math.round(cell.getBoundingClientRect().width))`);
  const wide = await widths();
  const [, line, edge] = await middle(".ProseMirror td", 1);
  await mouse("mouseMoved", edge - 3, line);
  await sleep(200);
  await drag([edge, line], [edge - 40, line]);
  const after = await widths();
  assert.deepEqual(after.map((width, index) => Math.abs(width - wide[index]) > 2), [false, true, true, false], `${wide} became ${after}`);
  assert(Math.abs(after.reduce((all, width) => all + width) - wide.reduce((all, width) => all + width)) <= 4);
  assert.equal(await js(`(() => { const box = document.querySelector(".tableWrapper"); return box.scrollWidth - box.clientWidth; })()`), 0, "no scroll bar");
  await js(`document.querySelector("[role=separator][data-grip]").focus()`);
  for (const key of ["ArrowRight", "ArrowRight", "ArrowLeft"]) await press(key);
  assert.deepEqual(await widths(), [after[0], after[1] + 10, after[2] - 10, after[3]]);
  await press("Enter");
  await sleep(200);
  assert(await js(`document.activeElement === document.querySelector(".ProseMirror")`), "Enter on the edge leads back into the text");
  const { nodes } = await send("Accessibility.getFullAXTree");
  const count = (role) => nodes.filter((node) => node.role?.value === role).length;
  assert.deepEqual(["table", "row", "columnheader", "cell"].map(count), [1, 4, 4, 12]);
  for (const width of [800, 560, 320]) {
    await size(width, 640);
    await shot(`table-${width}`);
  }
  await size(1440, 900);
  for (let i = 0; (await js(`document.querySelector("[data-saved]").dataset.saved`)) !== "saved" && i < 40; i++) await sleep(100);
  const now = [await rows(), await widths()];
  await visit(`/page/${id}`);
  assert.deepEqual([await rows(), await widths()], now, "opened again");
  // The owner's points of 2027-01-01. The button of the toolbar leads to the same menu; the whole table gets a colour in one step.
  const pick = (text) => js(`[...document.querySelectorAll(":popover-open [role^=menuitem]")].find((item) => (item.ariaLabel ?? item.textContent).trim() === ${JSON.stringify(text)}).click()`).then(() => sleep(300));
  const inCell = (index) => js(`(() => { const { editor } = document.querySelector(".ProseMirror"); const found = []; editor.state.doc.descendants((node, pos) => void (node.type.name === "tableCell" && found.push(pos))); editor.chain().focus().setTextSelection(found[${index}] + 2).run(); })()`).then(() => sleep(200));
  await inCell(0);
  await js(`document.querySelector("[role=toolbar] [aria-label='Table menu']").click()`);
  await sleep(300);
  await js(`document.querySelector(":popover-open [data-opens=colour] button").click()`);
  await sleep(300);
  await shot("table-colours");
  await pick("Table colour: Blue");
  assert.equal(await js(`document.querySelectorAll('.ProseMirror :is(th, td)[data-color="blue"]').length`), 16);
  await press("z", 2, "KeyZ");
  assert.equal(await js(`document.querySelectorAll(".ProseMirror [data-color]").length`), 0);
  // The menu of the block: in a table it merges cells and inserts rows, never lines around the table.
  const blocks = () => js(`document.querySelector(".ProseMirror").children.length`);
  const [lines, high] = [await blocks(), (await rows()).length];
  for (const [item, more] of [["Insert row below", 1], ["Insert row above", 2]]) {
    await inCell(0);
    await menu();
    await pick("Table as a block");
    assert(await js(`[...document.querySelectorAll(":popover-open [role^=menuitem]")].some((row) => row.textContent.trim() === "Merge cells")`));
    await pick(item);
    assert.deepEqual([await blocks(), (await rows()).length], [lines, high + more], item);
  }
  for (let i = 0; i < 2; i++) await press("z", 2, "KeyZ");
  assert.equal((await rows()).length, high);
  // Merged with Shift and an arrow, split again from the same menu; the words stay.
  const split = await rows();
  await inCell(0);
  await press("End");
  await press("ArrowDown", 8);
  await menu();
  await pick("Merge cells");
  assert.match(await js(`document.querySelector(".ProseMirror td[rowspan='2']").innerText`), /Lyrika\s+Epika/);
  await menu();
  await pick("Split cell");
  assert.equal(await js(`document.querySelectorAll(".ProseMirror td[rowspan]").length`), 0);
  for (let i = 0; i < 2; i++) await press("z", 2, "KeyZ");
  assert.deepEqual(await rows(), split);
  // Tab stays in the text, also in code; Escape, then Tab leaves it.
  const writing = await makeNote(js, "Tab", "");
  await visit(`/page/${writing}`);
  const inText = `document.activeElement === document.querySelector(".ProseMirror")`;
  const body = () => js(`document.querySelector(".ProseMirror").editor.state.doc.textContent`);
  await js(`(() => { const { editor } = document.querySelector(".ProseMirror"); editor.chain().focus().insertContent("one").run(); })()`);
  await press("Tab");
  assert.deepEqual([await body(), await js(inText)], ["one\t", true]);
  await js(`(() => { const { editor } = document.querySelector(".ProseMirror"); editor.chain().focus().setCodeBlock().run(); })()`);
  for (const modifiers of [0, 0, 8, 8, 8, 8]) await press("Tab", modifiers);
  assert.deepEqual([await js(inText), await js(`document.querySelectorAll(".ProseMirror pre").length`)], [true, 1]);
  await press("Escape");
  await press("Tab");
  assert(!(await js(inText)), "Escape, then Tab leaves the text");
  await visit(`/page/${id}`);
  // Shift and arrows, one by one: at the edge of the table what is selected stays so.
  await js(`(() => { const { editor } = document.querySelector(".ProseMirror"); let at; editor.state.doc.descendants((node, pos) => void (node.type.name === "tableCell" && (at ??= pos))); editor.chain().focus().setTextSelection(at + 2).run(); })()`);
  await press("End");
  const counts = [];
  for (const key of ["ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowRight"]) {
    await press(key, 8);
    counts.push(await js(`document.querySelectorAll(".selectedCell").length`));
  }
  assert.deepEqual(counts, [2, 3, 3, 3, 6]);
  // Above 400 cells rows are drawn in another way: none may cut off its text, whether the columns have widths or not.
  const large = await makeNote(js, "Large table", "");
  await visit(`/page/${large}`);
  await js(`(async () => { const { editor } = document.querySelector(".ProseMirror"); editor.commands.focus(); editor.view.pasteHTML("<table>" + Array.from({ length: 51 }, (_, row) => "<tr>" + Array.from({ length: 8 }, (_, column) => "<td>" + (column % 4 ? row + "." + column : "A long sentence about the tides of an invented harbour and its two piers") + "</td>").join("") + "</tr>").join("") + "</table>"); })()`);
  await sleep(1500);
  // Rows out of sight have a height that is only guessed, so each is looked at where it can be seen.
  const cut = () => js(`(async () => { const rows = [...document.querySelectorAll(".ProseMirror tr")]; let bad = 0; for (const row of rows) { row.scrollIntoView({ block: "center" }); await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))); bad += [...row.children].filter((cell) => cell.scrollHeight > cell.clientHeight + 1 || cell.scrollWidth > cell.clientWidth + 1).length; } return [document.querySelectorAll("table[data-rows]").length, rows.length * rows[0].children.length, bad, rows[0].offsetHeight > 60]; })()`);
  assert.deepEqual(await cut(), [1, 408, 0, true]);
  await shot("table-large");
  await js(`(() => { const { editor } = document.querySelector(".ProseMirror"); let at; editor.state.doc.descendants((node, pos) => void (node.type.name === "tableCell" && (at ??= pos))); editor.chain().setTextSelection(at + 2).scrollIntoView().run(); })()`);
  await menu();
  await js(`document.querySelector(":popover-open [data-opens=column] button").click()`);
  await sleep(300);
  await js(`[...document.querySelectorAll(":popover-open [data-sub] button")].find((item) => item.textContent.trim() === "Equal widths").click()`);
  await sleep(500);
  assert.deepEqual([await cut(), await js(`document.querySelectorAll("table[data-widths]").length`)], [[1, 408, 0, true], 1]);
  console.log("ok tables");
});

withApp({ TABULA_FIXTURE: "empty" }, async ({ shot, click }) => {
  await shot("empty-today");
  for (const path of ["/timetable", "/tasks", "/exams"]) {
    await click(nav(path));
    await shot(`empty-${path.slice(1)}`);
  }
  console.log("ok empty");
});

// What the review of the pages found (docs/reviews/2027-01-01-pages.md), one step each, and the pictures for the owner.
async function pageFixes({ js, size, click, send, sleep, press, visit }) {
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const until = async (what, why, seconds = 8) => {
    for (let i = 0; !(await js(what)) && i < seconds * 10; i++) await sleep(100);
    assert(await js(what), why);
  };
  const failed = [];
  const fix = async (name, run) => {
    try {
      await run();
    } catch (error) {
      failed.push(`${name}: ${error.message.split("\n")[0].slice(0, 160)}`);
      await press("Escape");
    }
    await answerWith(js, "purge_page");
    await answerWith(js, "changed_files");
  };
  const approve = join(root, ".work/pages-shots/approve");
  mkdirSync(approve, { recursive: true });
  const snap = async (name) => writeFileSync(join(approve, `${name}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  const theme = (value) => send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value }] });
  const path = () => js("location.pathname");
  const all = async () => (await ask("pages", { scope: { kind: "library" } })).pages;
  const subjects = (await ask("library")).subjects.map((item) => item.subject);
  const named = (start) => subjects.find((subject) => subject.name.startsWith(start));
  const biology = named("Biol");
  const sport = named("Telesn");
  const write = (title, line, subjectId = null) => makeNote(js, title, update("typing", line), { subjectId });
  const menuItem = async (scope, text) => {
    await js(`document.querySelector(${JSON.stringify(scope)} + " [data-menu]").click()`);
    await sleep(250);
    await js(`[...document.querySelectorAll(":popover-open [role=menuitem]")].find((b) => b.textContent.trim() === ${JSON.stringify(text)}).click()`);
    await sleep(700);
  };
  const type = async (text) => {
    await send("Input.insertText", { text });
    await sleep(150);
  };
  const submit = async () => {
    await js(`document.querySelector("dialog[open] [type=submit]").click()`);
    await sleep(900);
  };
  const toast = () => js(`document.querySelector(".toast .text")?.textContent ?? ""`);
  const isHeld = async (why) => {
    await sleep(900);
    assert(await js("document.activeElement !== document.body"), why);
  };
  // What the steps before this one deleted goes for good: the first picture is of an empty trash.
  for (const { id } of (await ask("deleted_pages")).pages) await ask("purge_page", { id, confirmed: [] });
  await theme("light");
  await size(1440, 900);
  await visit("/trash");
  await until(`/Nothing was deleted/.test(document.querySelector("main").textContent)`, "the trash is empty");
  await snap("trash-empty");
  await write("Basketbal", "Hod na kôš.", sport.id);
  await write("Fotosystém", "Svetlo a chlorofyl.", biology.id);
  for (let i = 1; i <= 9; i++) await write(`Biológia ${i}`, "Poznámky z hodiny.", biology.id);
  await write("Dlhá", "slovo ".repeat(150), biology.id);
  await sleep(16_000);

  await fix("B1", async () => {
    await visit("/notes");
    await press("k", 2, "KeyK");
    await snap("palette-recent");
    await type("basketbal");
    await until(`document.querySelector("dialog [role=option][aria-selected=true]")?.textContent.includes("Basketbal")`, "found");
    await js(`document.querySelector("dialog input").select()`);
    await send("Input.insertText", { text: "fotosystém" });
    await send("Input.dispatchKeyEvent", { type: "keyDown", key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, text: "\r" });
    await sleep(900);
    const title = await js(`document.querySelector("h1 textarea")?.value ?? ""`);
    assert(title === "" || title === "Fotosystém", `Enter opened ${title}`);
    await press("Escape");
  });
  await fix("B8", async () => {
    await visit("/notes");
    await press("k", 2, "KeyK");
    await type("biológia");
    await until(`document.querySelectorAll("dialog [role=option]").length > 3`, "hits");
    await sleep(500);
    await snap("palette-results");
    assert.equal(await js(`document.querySelector("dialog [role=option] .title").textContent`), "Biológia", "the subject comes first");
    assert.equal(await js(`[...document.querySelectorAll("dialog [role=group]")].at(-1).getAttribute("aria-label")`), "Commands", "the commands come last");
    await press("Escape");
  });
  // S3: in the cards the arrows go where they point.
  await fix("S3", async () => {
    await visit("/trash");
    await js(`localStorage.setItem("notes.view", "grid")`);
    await visit("/notes");
    await until(`document.querySelectorAll("ul.grid a[data-cell]").length > 6`, "cards");
    await js(`document.querySelector("ul.grid a[data-cell]").focus()`);
    const at = () => js(`(() => { const { left, top } = document.activeElement.getBoundingClientRect(); return [Math.round(left), Math.round(top)]; })()`);
    const first = await at();
    await press("ArrowRight");
    const right = await at();
    assert(right[0] > first[0] && right[1] === first[1], `right: ${first} ${right}`);
    await press("ArrowDown");
    const under = await at();
    assert(under[0] === right[0] && under[1] > right[1], `down: ${right} ${under}`);
    await press("ArrowLeft");
    assert.deepEqual(await at(), [first[0], under[1]], "left");
    await js(`localStorage.removeItem("notes.view")`);
  });
  await fix("B2", async () => {
    await visit("/notes");
    const [first, second] = (await all()).filter((page) => page.title.startsWith("Biológia "));
    await js(`document.querySelector('main li[data-page="${first.id}"] [aria-pressed]').click()`);
    await sleep(700);
    await menuItem(`main li[data-page="${second.id}"]`, "Move to Recently deleted");
    await click(nav("/trash"));
    await until(`!!document.querySelector('main li[data-page="${second.id}"]')`, "in the trash");
    await js(`[...document.querySelectorAll('main li[data-page="${second.id}"] button')].find((b) => /permanently/.test(b.textContent + b.getAttribute("aria-label"))).click()`);
    await sleep(700);
    await snap("trash-purge-dialog");
    await fix("B7", async () => assert.equal(await js(`getComputedStyle(document.querySelector("dialog[open] [type=submit]")).backgroundColor`), "rgb(158, 22, 22)", "the destructive button is red"));
    if (!(await js(`!!document.querySelector("dialog[open]")`))) await js(`[...document.querySelectorAll('main li[data-page="${second.id}"] button')].at(-1).click()`);
    await sleep(500);
    await submit();
    await fix("B12 purge", () => isHeld("focus after a purge"));
    await js("document.activeElement.blur()");
    await press("z", 2, "KeyZ");
    await sleep(700);
    assert.match(await toast(), /[Ss]tar/, "Undo says what it did");
  });
  await fix("B2 title", async () => {
    await visit("/notes");
    await press("n", 2, "KeyN");
    await until(`document.activeElement?.matches("h1 textarea")`, "new");
    await type("Názov");
    await sleep(900);
    await js("document.activeElement.blur()");
    await press("z", 2, "KeyZ");
    await sleep(700);
    assert.match(await toast(), /renamed/, "Undo says what it did");
  });
  await fix("B3", async () => {
    await visit("/notes");
    await press("n", 2, "KeyN");
    await until(`document.activeElement?.matches("h1 textarea")`, "new");
    const address = await path();
    await sleep(700);
    await js("document.activeElement.blur()");
    await press("z", 2, "KeyZ");
    await sleep(1500);
    assert.notEqual(await path(), address, "the undone page is left");
  });
  await fix("B10", async () => {
    await visit("/notes");
    const before = (await all()).length;
    const key = { key: "n", code: "KeyN", modifiers: 2, windowsVirtualKeyCode: 78 };
    await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...key });
    for (let i = 0; i < 6; i++) await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...key, autoRepeat: true });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...key });
    await sleep(2000);
    assert.equal((await all()).length - before, 1, "one page per press");
  });
  await fix("B4", async () => {
    await js('localStorage.removeItem("notes.sort")'); // an earlier step leaves the list sorted by name
    await visit("/notes");
    await js(`document.querySelector('main [role=radio][aria-label="List"]').click()`);
    await sleep(300);
    assert.deepEqual(await js(`[...document.querySelectorAll("main .head-row button")].map((b) => b.textContent.trim())`), ["Name", "Updated", "Created"], "the columns");
    assert.equal(await js(`Math.round(document.querySelector("main li[data-page] a").getBoundingClientRect().height)`), 62);
    await js(`document.querySelector("main .head-row button").click()`);
    await sleep(300);
    // Pages without a title stand first.
    const names = (await js(`[...document.querySelectorAll("main li[data-page] strong")].map((e) => e.textContent.trim())`)).filter((name) => name !== "Untitled");
    assert.equal(names[0], "Basketbal", "the header sorts by name");
  });
  await fix("B5", async () => {
    await visit(`/subject/${biology.id}`);
    await js(`document.querySelector('main [role=radio][aria-label="Preview cards"]').click()`);
    await until(`!!document.querySelector("main li[data-page] .cover")`, "cards");
    assert.deepEqual(await js(`[document.querySelector("main li[data-page] .cover").style.getPropertyValue("--s"), !!document.querySelector("main li[data-page] .when > :not(.cut)")]`), [biology.color, true], "the subject's colour and emblem");
  });
  await fix("B11", async () => {
    const id = await write("Čerstvá", "Starý riadok.", biology.id);
    await sleep(16_000);
    await visit(`/page/${id}`);
    await js(`document.querySelector(".ProseMirror").focus()`);
    await press("a", 2, "KeyA");
    await type("Nový riadok.");
    await click(nav(`/subject/${biology.id}`));
    await js(`document.querySelector('main [role=radio][aria-label="List"]').click()`);
    await until(`document.querySelector('main li[data-page="${id}"]')?.textContent.includes("Nový riadok")`, "the new first line", 6);
  });
  await fix("B9", async () => {
    const id = (await all()).find((page) => page.title === "Basketbal").id;
    await size(1024, 640);
    await visit(`/page/${id}`);
    await until(`[...document.querySelectorAll("nav [role=treeitem]")].some((e) => e.textContent.trim() === "Basketbal" && e.getAttribute("aria-current") === "page")`, "the open page is in the tree", 3);
    await size(1440, 900);
  });
  await fix("B13", async () => {
    await visit("/notes");
    await js(`document.querySelector("nav [role=treeitem]").focus()`);
    await press("End");
    assert(await js(`document.activeElement === [...document.querySelectorAll("nav [role=treeitem]")].at(-1)`), "End");
    await press("Home");
    assert(await js(`document.activeElement === document.querySelector("nav [role=treeitem]")`), "Home");
  });
  await fix("B12 move", async () => {
    const id = (await all()).find((page) => page.title === "Fotosystém").id;
    await visit(`/subject/${biology.id}`);
    await menuItem(`main li[data-page="${id}"]`, "Move to…");
    await js(`(() => { const [subject] = document.querySelectorAll("dialog[open] select"); subject.value = ${JSON.stringify(sport.id)}; subject.dispatchEvent(new Event("change", { bubbles: true })); })()`);
    await submit();
    await isHeld("focus after a move");
  });
  await fix("B12 delete", async () => {
    const id = (await all()).find((page) => page.title === "Fotosystém").id;
    await visit(`/page/${id}`);
    await menuItem("header", "Move to Recently deleted");
    await isHeld("focus after the open page was deleted");
  });

  // The trash after the automatic purge left a page, and the purge of one with files changed elsewhere (answers of the real shape).
  await fix("purge", async () => {
    const id = (await all()).find((page) => page.title === "Basketbal").id;
    await ask("delete_page", { id });
    const file = (change) => ({ pageId: id, id: "9F4B1C5E-1111-4222-8333-944444444444", fileName: "referát.docx", change });
    await visit("/trash");
    await until(`!!document.querySelector('main li[data-page="${id}"]')`, "in the trash");
    const purge = `[...document.querySelectorAll('main li[data-page="${id}"] button')].find((b) => /permanently/.test(b.textContent + b.getAttribute("aria-label"))).click()`;
    await answerWith(js, "changed_files", { answer: [file(null)] });
    await js(purge);
    await sleep(700);
    assert.match(await js(`document.querySelector("dialog[open]").textContent`), /referát\.docx.*open in another program/s);
    assert.equal(await js(`document.querySelector("dialog[open] [type=submit]")`), null, "no Delete while a program holds a file");
    await press("Escape");
    await answerWith(js, "changed_files", { answer: [file("a1")] });
    await answerWith(js, "purge_page", { answer: { status: "unconfirmed", files: [{ ...file("a2"), fileName: "iný.docx" }] } });
    await js(purge);
    await sleep(700);
    assert.match(await js(`document.querySelector("dialog[open]").textContent`), /You changed “referát\.docx”/);
    await submit();
    assert.match(await js(`document.querySelector("dialog[open]")?.textContent ?? ""`), /iný\.docx/, "asks again");
    await snap("trash-purge-changed");
    await press("Escape");
  });

  await ask("delete_page", { id: await write("Zápis z hodiny", "Dnes sme preberali bunku.", biology.id) });
  await sleep(4000);
  for (const scheme of ["light", "dark"]) {
    await theme(scheme);
    await visit("/trash");
    await until(`!!document.querySelector("main li[data-page]")`, "rows");
    await snap(`trash-${scheme}-1440`);
    await visit("/search?q=biol");
    await until(`!!document.querySelector("main [data-hit]")`, "hits");
    await snap(`search-${scheme}-1440`);
  }
  await theme("light");
  await visit("/search");
  await snap("search-empty");
  await visit("/search?q=qqqq");
  await until(`/Nothing found/.test(document.querySelector("main").textContent)`, "none");
  await snap("search-none");
  assert.deepEqual(failed, []);
}

// A note from nothing to gone for good: made, typed, found, opened, deleted, restored and deleted again. Last, as it changes the data.
withApp(at("in-lesson"), async (app) => {
  const { js, size, click, shot, send, sleep, press, visit } = app;
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const until = async (what, why, seconds = 10) => {
    for (let i = 0; !(await js(what)) && i < seconds * 10; i++) await sleep(100);
    assert(await js(what), why);
  };
  const type = async (text) => {
    await send("Input.insertText", { text });
    await sleep(150);
  };
  const path = () => js("location.pathname");
  const menuItem = async (scope, text) => {
    await js(`document.querySelector(${JSON.stringify(scope)} + " [data-menu]").click()`);
    await sleep(250);
    await js(`[...document.querySelectorAll(":popover-open [role=menuitem]")].find((b) => b.textContent.trim() === ${JSON.stringify(text)}).click()`);
    await sleep(500);
  };
  const titles = `[...document.querySelectorAll("main li[data-page] strong")].map((e) => e.textContent.trim())`;
  const subjects = (await ask("library")).subjects;
  const biology = subjects.find((item) => /^Biol/.test(item.subject.name)).subject;
  const math = subjects.find((item) => /^Matem/.test(item.subject.name)).subject;
  const write = (title, line, more) => makeNote(js, title, update("typing", line), more);
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "light" }] });
  await size(1440, 900);
  // The subject's page, and a new page from it with the keyboard.
  await visit(`/subject/${biology.id}`);
  await until(`!!document.querySelector("main .add, main .empty")`, "the subject offers a new page");
  await shot("pages-subject-none");
  await press("n", 2, "KeyN");
  await until(`location.pathname.startsWith("/page/") && document.activeElement?.matches("h1 textarea")`, "Ctrl+N: a new page with its title focused");
  const id = (await path()).split("/")[2];
  assert.equal((await ask("page", { id })).page.subjectId, biology.id, "under the open subject");
  await type("Fotosyntéza");
  await press("Enter");
  await type("Chloroplast zachytáva svetlo.");
  await until(`document.querySelector("[data-saved]").dataset.saved === "saved"`, "saved");
  await until(`[...document.querySelectorAll("nav [role=treeitem]")].some((e) => e.textContent.trim() === "Fotosyntéza" && e.getAttribute("aria-current") === "page")`, "the tree shows it, open, under its subject");
  // A subpage from the menu of the note, and two more beside it.
  await menuItem("header", "New subpage");
  await until(`location.pathname !== "/page/${id}" && document.activeElement?.matches("h1 textarea")`, "the subpage opens");
  const below = (await path()).split("/")[2];
  await type("Svetelná fáza");
  await until(`document.querySelector("[data-saved]").dataset.saved === "saved"`, "saved");
  assert.equal((await ask("page", { id: below })).page.parentPageId, id);
  await write("Stavba bunky", "Bunka má jadro, cytoplazmu a membránu.", { subjectId: biology.id });
  const other = await write("Kvadratické rovnice", "Diskriminant rozhodne o počte riešení.", { subjectId: math.id });
  await write("Nápady", "Bez predmetu.");
  await ask("star_page", { id: other, isStarred: true });

  // Found by a word of its text, through the palette, and opened from there.
  await click(nav("/"));
  await sleep(1000);
  const search = async (word) => {
    for (let i = 0; i < 60; i++) {
      if ((await ask("search", { query: word })).hits.some((hit) => hit.kind === "page")) return true;
      await sleep(500);
    }
    return false;
  };
  assert(await search("chloroplast"), "the index holds the text");
  await press("k", 2, "KeyK");
  await shot("pages-palette-recent");
  await type("chloroplast");
  await until(`document.querySelector("dialog [role=option][aria-selected=true]")?.textContent.includes("Fotosyntéza")`, "the palette finds the note");
  await shot("pages-palette");
  await press("Enter");
  await until(`location.pathname === "/page/${id}"`, "Enter opens it");
  await visit("/search?q=chloroplast");
  await until(`!!document.querySelector('main [data-hit="page"] mark')`, "the search page marks the match");
  await shot("pages-search");
  await visit("/search?q=qqqq");
  await until(`/Nothing found/.test(document.querySelector("main").textContent)`, "the empty state");
  await answerWith(js, "search", { error: { code: "searchUnavailable", message: "-" } });
  await js(`(() => { const f = document.querySelector("main input"); f.value = "chloro"; f.dispatchEvent(new Event("input", { bubbles: true })); })()`);
  await until(`!!document.querySelector("main [role=alert]")`, "the error state");
  await answerWith(js, "search");

  // The lists: newest first with the first line, the tree by keyboard, all notes.
  await visit(`/subject/${biology.id}`);
  await js(`document.querySelector('[role=radio][aria-label="List"]').click()`);
  await until(`document.querySelectorAll("main li[data-page]").length === 3`, "the subject lists its pages and subpages");
  assert.deepEqual((await js(titles)).sort(), ["Fotosyntéza", "Stavba bunky", "Svetelná fáza"]);
  await until(`document.querySelector("main li[data-page='${id}']").textContent.includes("Chloroplast zachytáva")`, "with the first line", 30);
  await shot("pages-subject");
  const item = (text) => `[...document.querySelectorAll("nav [role=treeitem]")].find((e) => e.textContent.trim().endsWith(${JSON.stringify(text)}))`;
  await js(`${item("Biológia")}.focus()`);
  if ((await js(`${item("Biológia")}.getAttribute("aria-expanded")`)) === "false") await press("ArrowRight");
  await press("ArrowDown");
  assert.equal(await js(`document.activeElement.getAttribute("aria-level")`), "2", "down into the pages");
  await js(`${item("Fotosyntéza")}.focus()`);
  // The subpage that was open a moment ago has opened it already.
  if ((await js(`document.activeElement.getAttribute("aria-expanded")`)) === "true") await press("ArrowLeft");
  assert(!(await js(`!!${item("Svetelná fáza")}`)), "closed");
  await press("ArrowRight");
  assert(await js(`!!${item("Svetelná fáza")}`), "right opens a page");
  await shot("pages-tree");
  await press("ArrowLeft");
  assert(!(await js(`!!${item("Svetelná fáza")}`)), "left closes it");
  await press("ArrowLeft");
  assert.equal(await js(`document.activeElement.textContent.trim().endsWith("Biológia")`), true, "left goes to the parent");
  await visit("/notes");
  await until(`document.querySelectorAll("main li[data-page]").length === 5`, "all notes");
  await shot("pages-all");
  await js(`document.querySelector('[role=radio][aria-label="List"]').click()`);
  await sleep(200);
  await js(`document.querySelector("main .head-row button").click()`);
  await sleep(200);
  assert.equal((await js(titles))[0] ?? (await js(`document.querySelector("main li[data-page] strong").textContent`)), "Fotosyntéza", "sorted by title");
  await js(`document.querySelector('[role=radio][aria-label="List"]').click()`);
  await sleep(200);
  await shot("pages-all-list");

  // Rename, move, trash, restore, delete for good.
  await menuItem(`main li[data-page="${other}"]`, "Rename");
  await js(`document.querySelector("dialog[open] input").select()`);
  await type("Rovnice");
  await press("Enter");
  await until(`!document.querySelector("dialog[open]")`, "renamed");
  assert.equal((await ask("page", { id: other })).page.title, "Rovnice");
  await menuItem(`main li[data-page="${other}"]`, "Move to…");
  await js(`(() => { const [subject] = document.querySelectorAll("dialog[open] select"); subject.value = ${JSON.stringify(biology.id)}; subject.dispatchEvent(new Event("change", { bubbles: true })); })()`);
  await sleep(200);
  await js(`(() => { const parent = document.querySelectorAll("dialog[open] select")[1]; parent.value = ${JSON.stringify(id)}; parent.dispatchEvent(new Event("change", { bubbles: true })); })()`);
  await js(`document.querySelector("dialog[open] [type=submit]").click()`);
  await sleep(600);
  assert.equal((await ask("page", { id: other })).page.parentPageId, id, "moved below a page");
  await visit(`/page/${id}`);
  await menuItem("header", "Move to Recently deleted");
  await until(`location.pathname === "/subject/${biology.id}"`, "the open page goes, to its subject");
  await until(`document.querySelectorAll("main li[data-page]").length === 1`, "with its subpages");
  await click(nav("/trash"));
  await until(`document.querySelectorAll("main li[data-page]").length === 1`, "one entry for the family");
  await shot("pages-trash");
  await js(`document.querySelector('main li[data-page="${id}"] button').click()`);
  await until(`!document.querySelector("main li[data-page]")`, "restored");
  assert(await search("chloroplast"), "a restored page is found again");
  await visit(`/page/${id}`);
  assert.match(await js(`document.querySelector(".ProseMirror").textContent`), /Chloroplast/);
  await menuItem("header", "Move to Recently deleted");
  await click(nav("/trash"));
  await sleep(500);
  const purge = `document.querySelectorAll('main li[data-page="${id}"] button')[1].click()`;
  // A refusal of the storage is said beside the page, with the files it names.
  await answerWith(js, "purge_page", { answer: { status: "refused", reason: "notDeleted" } });
  await js(purge);
  await sleep(300);
  await shot("pages-purge-ask");
  await js(`document.querySelector("dialog[open] [type=submit]").click()`);
  await until(`document.querySelector('main li[data-page="${id}"] [role=status]')?.textContent.includes("not in Recently deleted")`, "the trash says why a page stays");
  // Not `shot`: this picture is meant to show an alert.
  writeFileSync(join(shots, "pages-trash-refused.png"), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  await answerWith(js, "purge_page");
  await js(purge);
  await sleep(300);
  await js(`document.querySelector("dialog[open] [type=submit]").click()`);
  await until(`/Nothing was deleted/.test(document.querySelector("main").textContent)`, "deleted for good");
  assert.deepEqual((await ask("pages", { scope: { kind: "library" } })).pages.map((page) => page.title).sort(), ["Nápady", "Stavba bunky"]);

  // Dark, and narrow: nothing scrolls sideways.
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "dark" }] });
  await write("Bunková membrána", "Oddeľuje bunku od okolia.", { subjectId: biology.id });
  await ask("delete_page", { id: await write("Osmóza", "Voda cez membránu.", { subjectId: biology.id }) });
  await sleep(16_000);
  for (const [route, name] of [[`/subject/${biology.id}`, "subject"], ["/notes", "all"], ["/trash", "trash"], ["/search?q=bunk", "search"]]) {
    await visit(route);
    if (name === "subject") await js(`document.querySelector('nav [role=treeitem][data-row="${biology.id}"][aria-expanded="false"]') && (document.querySelector('nav [role=treeitem][data-row="${biology.id}"]').parentElement.querySelector("[data-caret]").click())`);
    await sleep(500);
    await shot(`pages-${name}-dark`);
    for (const width of [600, 360]) {
      await size(width, 640);
      assert((await js(sideways)) <= 0, `${name} at ${width} scrolls sideways`);
    }
    await size(1440, 900);
  }
  await send("Emulation.setEmulatedMedia", { features: [] });
  await pageFixes(app);
  console.log("ok pages");
}, true);

// The characters (ui/Character.svelte): shown, loaded, in their place at once; and still when nothing should move.
withApp({ TABULA_FIXTURE: "empty" }, async ({ js, shot, click, send, sleep, visit }) => {
  const features = (scheme, less) => send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }, ...(less ? [{ name: "prefers-reduced-motion", value: "reduce" }] : [])] });
  const seen = () => js(`(() => { const i = document.querySelector("main .character img"); return i && [i.getAttribute("src"), i.complete && i.naturalWidth > 0, i.width, i.height, i.alt]; })()`);
  const moving = () => js(`document.querySelector("main .character").getAnimations({ subtree: true }).length`);
  const visible = () => js(`[...document.querySelectorAll("main .character img")].map((i) => getComputedStyle(i).opacity).join()`);
  for (const scheme of ["light", "dark"]) {
    await features(scheme);
    await visit("/");
    assert.deepEqual(await seen(), ["/characters/fox-hello.webp", true, 120, 120, ""], `${scheme}: first start`);
    assert.equal(await moving(), 4, "the greeting is a loop of drawings");
    await shot(`character-today-${scheme}`);
    await js(`window.shifts = []; new PerformanceObserver((list) => shifts.push(...list.getEntries().map((e) => e.value))).observe({ type: "layout-shift" })`);
    await click(nav("/tasks"));
    await sleep(900);
    assert.deepEqual(await seen(), ["/characters/tile-joy.webp", true, 92, 120, ""], `${scheme}: nothing to do`);
    assert.deepEqual(await js("shifts"), [], `${scheme}: no layout shift`);
    await shot(`character-tasks-${scheme}`);
  }
  await features("light", true);
  await visit("/");
  assert.deepEqual([await moving(), await visible()], [0, "1,0,0,0"], "the system asks for less motion");
  await features("light");
  await js(`localStorage.setItem("shell.motion", "none")`);
  await visit("/");
  assert.deepEqual([await moving(), await visible()], [0, "1,0,0,0"], "Animations: None");
  // The picture is there in the first frame that has the words.
  assert.equal(await js(`(async () => {
    document.querySelector('nav a[href="/tasks"]').click();
    let image;
    do await new Promise((done) => requestAnimationFrame(done)); while (!document.querySelector("main .empty p"));
    image = document.querySelector("main .empty .character img");
    return !!image && image.complete && image.naturalWidth > 0;
  })()`), true, "no frame with the words alone");
  console.log("ok characters");
});

// The fox in more places, and the greeting on Today (DESIGN_SYSTEM §7.1). Pictures for the owner: .work/fox-shots.
const foxShots = join(root, ".work/fox-shots");
function foxKit({ js, send, sleep }) {
  mkdirSync(foxShots, { recursive: true });
  const theme = (scheme) => send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
  /** Of the one character in the content: its file, loaded, its box, its alt. */
  const drawn = () => js(`(() => { const all = document.querySelectorAll("main .character"), i = all[0]?.querySelector("img"); return i ? [all.length, i.getAttribute("src"), i.complete && i.naturalWidth > 0, i.width, i.height, i.alt] : null; })()`);
  const picture = async (name) => {
    for (const scheme of ["light", "dark"]) {
      await theme(scheme);
      await sleep(300);
      writeFileSync(join(foxShots, `${name}-${scheme}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
    }
  };
  /** Clicks a link as the student does, and says whether the first frame with the words has the loaded picture too. */
  const firstFrame = (link, words) => js(`(async () => {
    ${link}.click();
    do await new Promise((done) => requestAnimationFrame(done)); while (!document.querySelector(${JSON.stringify(words)}));
    const i = document.querySelector("main .character img");
    return !!i && i.complete && i.naturalWidth > 0 && document.querySelector("main .character").getAnimations({ subtree: true }).length;
  })()`);
  return { drawn, picture, firstFrame };
}

withApp(at("in-lesson"), async (app) => {
  const { js, size, click, visit, send, sleep, press } = app;
  const { drawn, picture, firstFrame } = foxKit(app);
  const greeting = [1, "/characters/fox-hello.webp", true, 64, 64, ""];
  await size(1440, 900);
  await visit("/");
  assert.deepEqual(await drawn(), greeting, "the greeting by day");
  assert.deepEqual(await js(`[document.querySelectorAll("main .character img").length, document.querySelector("main .character").getAnimations({ subtree: true }).length, !!document.querySelector("main .character").closest("a, button")]`), [1, 0, false], "one still drawing, not a control");
  const top = `document.querySelector("main [data-state]").getBoundingClientRect().top`;
  const withIt = await js(top);
  await js(`document.querySelector("main .greeting").style.display = "none"`);
  assert.equal(await js(top), withIt, "the greeting pushes nothing");
  await js(`document.querySelector("main .greeting").style.display = ""`);
  await picture("today-1440");
  await size(600, 800);
  await picture("today-600");
  // A long date, with the side panels as they open: never more lines of facts, nor a lower card, than without the fox.
  const head = `(() => {
    const meta = document.querySelector("main .meta"), fox = document.querySelector("main .greeting");
    return [Math.round((meta.offsetHeight - 4) / parseFloat(getComputedStyle(meta).lineHeight)), document.querySelector("main [data-state]").getBoundingClientRect().top, fox.checkVisibility()];
  })()`;
  for (const [locale, date] of [["sk", "Streda 23. septembra"], ["de", "Donnerstag, 24. September"]]) {
    await size(1440, 900);
    await app.start(locale);
    for (const [width, isShown] of [[1440, true], [1200, false], [600, false]]) {
      await size(width, 900);
      if (width === 1200) assert.equal(await js(`document.querySelectorAll("nav, aside").length`), 2, "both panels are open");
      await js(`document.querySelector("main h1").textContent = ${JSON.stringify(date)}`);
      const [lines, cardTop, shown] = await js(head);
      await js(`document.querySelector("main .greeting").style.display = "none"`);
      const without = await js(head);
      await js(`document.querySelector("main .greeting").style.display = ""`);
      assert.equal(shown, isShown, `${locale} at ${width}: the greeting`);
      assert(lines <= without[0] && Math.abs(cardTop - without[1]) < 1, `${locale} at ${width}: ${lines} lines, card at ${cardTop}; without the fox ${without}`);
    }
  }
  await app.start("en");
  await size(1440, 900);

  // Tasks: a search that matches nothing.
  await click(nav("/tasks"));
  await click('main [aria-label="Search tasks"]');
  await js(`(() => { const field = document.querySelector(':popover-open input[type="search"]'); field.value = "zzzzqq"; field.dispatchEvent(new Event("input", { bubbles: true })); })()`);
  await sleep(500);
  assert.deepEqual(await drawn(), [1, "/characters/fox-search.webp", true, 120, 99, ""], "tasks not found");

  // An empty note: the fox under the first line, outside the document.
  const id = await makeNote(js, "Fox", "");
  await visit(`/page/${id}`);
  assert.deepEqual(await drawn(), [1, "/characters/fox-writing.webp", true, 120, 115, ""], "empty note");
  assert.equal(await js(`!!document.querySelector(".ProseMirror .character")`), false, "not in the document");
  await picture("note-empty");
  await js(`(() => {
    window.sent = [];
    const real = window.fetch;
    window.fetch = (address, init) => {
      if (!String(address).endsWith("/export_file")) return real(address, init);
      sent.push(JSON.parse(init.body));
      return Promise.resolve(new Response('{"status":"done"}', { headers: { "content-type": "application/json", "Tauri-Response": "ok" } }));
    };
    document.querySelector(".ProseMirror").focus();
  })()`);
  await send("Input.insertText", { text: "abc" });
  await sleep(300);
  assert.equal(await drawn(), null, "gone after typing");
  await press("k", 2, "KeyK");
  await sleep(300);
  await js(`[...document.querySelectorAll("[role=option]")].find((item) => item.innerText.trim() === "Export as Plain text").click()`);
  for (let i = 0; !(await js("sent.length")) && i < 100; i++) await sleep(100);
  assert.equal((await js("sent[0].data")).trim(), "Fox\n\nabc", "the export has the words only");
  await js(`document.querySelector(".ProseMirror").focus()`);
  await press("a", 2, "KeyA");
  await press("Delete");
  await sleep(300);
  assert.equal((await drawn())?.[1], "/characters/fox-writing.webp", "back when emptied");

  // A subject without pages and an address that is not there: in the first frame, and still with Animations None.
  await js(`localStorage.setItem("shell.motion", "none")`);
  await visit("/");
  assert.equal(await firstFrame(`document.querySelector('nav a[href^="/subject/"]')`, "main .empty p"), 0, "subject without pages");
  assert.deepEqual(await drawn(), [1, "/characters/fox-hello.webp", true, 120, 120, ""], "subject without pages");
  await picture("subject-no-pages");
  const gone = `Object.assign(document.querySelector("main").appendChild(document.createElement("a")), { href: "/page/00000000-0000-4000-8000-000000000000" })`;
  assert.equal(await firstFrame(gone, "main .missing h1"), 0, "page not found");
  assert.deepEqual(await drawn(), [1, "/characters/fox-search.webp", true, 120, 99, ""], "page not found");
  assert(await js(`document.querySelector("main .missing a").getAttribute("href").endsWith("/notes")`), "the way back");
  await picture("page-not-found");
  await visit("/no-such-route");
  assert.equal((await drawn())?.[1], "/characters/fox-search.webp", "a route that is not there");
  console.log("ok characters");
}, true);

// 21:30 of the same day in the app's zone, whatever the system's clock says.
withApp({ ...at("in-lesson"), TABULA_TZ: "Asia/Tokyo", TABULA_NOW: "1791894600000" }, async (app) => {
  const { drawn, picture } = foxKit(app);
  await app.size(1440, 900);
  await app.visit("/");
  assert.deepEqual(await drawn(), [1, "/characters/fox-yawn.webp", true, 57, 64, ""], "the greeting after 20:00 in the app's zone");
  assert.equal(await app.js(`document.querySelector("main .character").getAnimations({ subtree: true }).length`), 0, "still");
  await picture("today-evening");
  console.log("ok characters");
}, true);

withApp(at("holiday"), async (app) => {
  const { drawn } = foxKit(app);
  await app.visit("/");
  assert.deepEqual(await drawn(), [1, "/characters/fox-yawn.webp", true, 107, 120, ""], "a holiday: one fox, no second greeting");
  console.log("ok characters");
}, true);

// The formula box. Visual: the formula is edited as it looks, with the buttons and by keys alone. LaTeX: buttons that write
// it, Tab between the braces, the rows by keyboard. Between the two nothing is lost.
withApp(at("in-lesson"), async ({ js, size, send, sleep, press, visit }) => {
  const pictures = join(root, ".work/formula-shots");
  mkdirSync(pictures, { recursive: true });
  const page = `/page/${await makeNote(js, "")}`;
  const type = async (text) => {
    for (const key of text) {
      await send("Input.dispatchKeyEvent", { type: "keyDown", key, text: key });
      await send("Input.dispatchKeyEvent", { type: "keyUp", key });
    }
    await sleep(200);
  };
  const press$ = async (name) => {
    await js(`document.querySelector('[popover] button[aria-label="${name}"]').click()`);
    await sleep(100);
  };
  const field = `document.querySelector("[popover] textarea")`;
  const focused = `(document.activeElement.getAttribute("aria-label") ?? document.activeElement.value ?? document.activeElement.tagName)`;
  const openAny = async () => {
    await js(`document.querySelector(".ProseMirror").editor.chain().focus("end").run()`);
    await sleep(200); // the focus comes with the next frame
    await type("/formula");
    await press("Enter");
  };
  const open = async () => {
    await openAny();
    assert.equal(await js(`document.activeElement === ${field}`), true, "the formula box does not open with the caret in the field");
  };
  await size(1440, 900);
  await visit(page);

  const beside = join(root, ".work/formula-visual-shots");
  mkdirSync(beside, { recursive: true });
  const picture = async (name) => writeFileSync(join(beside, `${name}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  const math = `document.querySelector("[popover] math-field")`;
  const stored = () => js(`document.querySelector(".ProseMirror").editor.getJSON().content.filter((n) => n.type === "blockMath").map((n) => n.attrs.latex)`);
  const openVisual = async () => {
    await openAny();
    for (let i = 0; !(await js(`!!${math}?.shadowRoot.activeElement`)) && i < 40; i++) await sleep(50);
    assert.equal(await js(`document.activeElement === ${math} && ${math}.shadowRoot.activeElement?.role === "textbox"`), true, "the formula box does not open with the caret in the visual field");
  };
  const tab = async (name) => {
    await js(`[...document.querySelectorAll('[popover] [role=tab]')].find((one) => one.textContent === "${name}").click()`);
    await sleep(400);
  };
  const chosen = () => js(`document.querySelector('[popover] [role=tab][aria-selected=true]').textContent`);
  await js(`void (window.caretAfter = new Promise((done) => { let from; document.addEventListener("keydown", (event) => { if (event.key !== "Enter") return; from = performance.now(); const look = () => (${math}?.shadowRoot.activeElement ? done(Math.round(performance.now() - from)) : requestAnimationFrame(look)); look(); }, true); }))`);
  await openVisual();
  console.log("   ms from Enter to the caret in the visual field, its first opening:", await js("window.caretAfter"));
  console.log("   visual field, first opening:", await js(`(() => { const all = performance.getEntriesByType("resource").filter((one) => one.name.endsWith(".js")).sort((a, b) => b.decodedBodySize - a.decodedBodySize); return all.slice(0, 4).map((one) => Math.round(one.decodedBodySize / 1024) + " KB in " + Math.round(one.duration) + " ms").join(", "); })()`));
  assert.equal(await chosen(), "Visual");
  await press$("Fraction");
  await sleep(200);
  await picture("1440-places");
  await type("3");
  await press("Tab");
  await type("4");
  await press("Enter");
  assert.deepEqual(await stored(), ["\\frac{3}{4}"]);
  const drawnInNote = (index) => js(`(() => { const all = [...document.querySelectorAll(".ProseMirror .katex-display")]; return all.at(${index}).querySelector(".katex-html").innerText.replace(/\\s|\\u200b/g, ""); })()`);
  assert.match(await drawnInNote(-1), /^(34|43)$/);
  assert.equal(await js(`!!document.querySelector(".ProseMirror .katex-display .mfrac")`), true);

  // By keyboard alone, as the hint says. The square root and plus or minus are reached with Shift+Tab and the arrows.
  const button$ = async (stops, name) => {
    for (let i = 0; i < 20 && (await js(focused)) !== name; i++) {
      if (i < stops) await press("Tab", 8);
      else await press("ArrowRight");
    }
    assert.equal(await js(focused), name);
    await press("Enter");
    assert.equal(await js(`document.activeElement === ${math}`), true, "a button gives the focus back");
  };
  await openVisual();
  await type("x=/-b+-");
  await press("Tab", 8); // no place before the numerator: out of the field
  assert.notEqual(await js(`document.activeElement === ${math}`), true);
  assert.equal(await js(focused), "Plus or minus", "the row of symbols is the stop before the field");
  await js(`${math}.focus()`);
  await sleep(300);
  await button$(3, "Square root");
  await type("b^2");
  await press("ArrowRight");
  await type("-4ac");
  await press("Tab");
  await type("2a");
  await sleep(200);
  await picture("1440-light");
  const place = await js(`(() => { const r = document.querySelector("[popover] .place").getBoundingClientRect(); const f = ${math}.getBoundingClientRect(); return { width: r.width, height: r.height, below: r.top > f.top + f.height / 2 - 4 }; })()`);
  assert(place.width > 15 && place.width < 60 && place.height > 12 && place.below, `the denominator is not what is tinted: ${JSON.stringify(place)}`);
  await tab("LaTeX");
  const quadratic = "x=\\frac{-b\\pm\\sqrt{b^{2}-4ac}}{2a}";
  assert.equal(await js(`${field}.value`), quadratic);
  await js(`${field}.select()`);
  await type("x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}");
  await tab("Visual");
  await tab("LaTeX");
  assert.equal(await js(`${field}.value`), "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}", "there and back: not a character changed");
  await js(`${field}.select()`);
  await type("\\boldsymbol{x}");
  await tab("Visual");
  assert.equal(await chosen(), "LaTeX", "what the field cannot show stays LaTeX");
  assert.match(await js(`document.querySelector("[popover] [role=alert]").textContent`), /only be edited as LaTeX/);
  assert.equal(await js(`${field}.value`), "\\boldsymbol{x}");
  await picture("1440-latex-only");
  await js(`${field}.select()`);
  await type(quadratic);
  await tab("Visual");
  await js(`${math}.focus()`);
  await sleep(300);
  await press("Enter");
  assert.deepEqual(await stored(), ["\\frac{3}{4}", quadratic]);

  await openVisual();
  await press$("Integral");
  for (const part of ["0", "1", "x^2"]) {
    await type(part);
    if (part !== "x^2") await press("Tab");
  }
  await press("Tab"); // the exponent was the last place
  assert.equal(await js("document.activeElement.type"), "checkbox", "after the last place Tab goes on to the controls");
  await press("Tab", 8);
  await press("Enter");
  assert.equal((await stored()).at(-1), "\\int_{0}^{1}x^{2}\\,dx");

  // Slovak keys: the slash and the index are not where an English keyboard has them, and Ctrl+Z is another key.
  await openVisual();
  const key = async (key, code, modifiers = 0) => {
    await send("Input.dispatchKeyEvent", { type: modifiers & 2 ? "rawKeyDown" : "keyDown", key, code, modifiers, text: modifiers & 2 ? undefined : key, windowsVirtualKeyCode: key.toUpperCase().charCodeAt(0) });
    await send("Input.dispatchKeyEvent", { type: "keyUp", key, code, modifiers });
    await sleep(60);
  };
  for (const [name, code, shift] of [["a", "KeyA"], ["-", "Slash"], ["b", "KeyB"], ["/", "BracketLeft", 8], ["c", "KeyC"], ["_", "Slash", 8], ["1", "Digit1", 8]]) await key(name, code, shift);
  const shownLatex = async () => { await tab("LaTeX"); const latex = await js(`${field}.value`); await tab("Visual"); await js(`${math}.focus()`); await sleep(300); return latex; };
  assert.equal(await shownLatex(), "a-\\frac{b}{c_{1}}");
  await press("End");
  await key("+", "Equal");
  await key("z", "KeyY", 2);
  assert.equal(await shownLatex(), "a-\\frac{b}{c_{1}}", "Ctrl+Z with a Slovak keyboard");
  await key("\\", "KeyQ"); // no LaTeX mode, no menu of commands
  assert.equal(await js(`${math}.mode`), "math");
  await press("Backspace");
  await press("Escape");
  assert.equal((await stored()).length, 3, "Escape leaves everything as it was");
  assert.equal(await js(`!!document.querySelector("[popover] form")`), false);

  // A click goes into the place that it meets; the button of the piece around the caret is marked. A dead key's ^ comes as text.
  await openVisual();
  await type("7/8");
  await sleep(200);
  const marked$ = () => js(`[...document.querySelectorAll("[popover] .tools .on")].map((one) => one.ariaLabel).join()`);
  assert.equal(await marked$(), "Fraction");
  const over = await js(`(() => { const r = [...${math}.shadowRoot.querySelectorAll(".ML__content *")].find((one) => one.textContent === "7" && !one.children.length).getBoundingClientRect(); return { x: r.right - 2, y: r.top + r.height / 2 }; })()`);
  for (const kind of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type: kind, ...over, button: "left", clickCount: 1 });
  await sleep(200);
  await send("Input.insertText", { text: "^" });
  await type("2");
  await sleep(200);
  assert.equal(await marked$(), "Power");
  const paste = (text) => js(`(() => { const data = new DataTransfer(); data.setData("text/plain", ${JSON.stringify(text)}); ${math}.shadowRoot.activeElement.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, composed: true, cancelable: true })); })()`);
  await press("End");
  await paste("\\href{https://example.org}{x}");
  await paste("\\frac{1}{2}");
  assert.equal(await shownLatex(), "\\frac{7^{2}}{8}\\frac{1}{2}", "a command that reaches out of the formula is not pasted");
  await send("Accessibility.enable");
  await sleep(300);
  const names = (await send("Accessibility.getFullAXTree")).nodes.filter((node) => !node.ignored).map((node) => `${node.role?.value}: ${node.name?.value}`);
  await send("Accessibility.disable");
  for (const name of ["textbox: Formula, as it will look: the fraction 7 squared over 8", "tab: Visual", "tab: LaTeX", "tabpanel: Visual"]) assert(names.some((one) => one.startsWith(name)), `a screen reader does not get "${name}": ${names.filter((one) => /^(textbox|tab|tabpanel|group|dialog)/.test(one)).join("; ")}`);
  await press("ArrowLeft");
  assert.match(await js(`${math}.shadowRoot.querySelector("[role=status]").textContent`), /2/, "MathLive says where the caret is");
  await press("Escape");

  // A formula that is in the note: opened and saved unread it stays as it was written; one that the field cannot show opens as LaTeX.
  const change = async (latex) => {
    await js(`document.querySelector(".ProseMirror").editor.chain().focus("end").insertContent({ type: "blockMath", attrs: { latex: ${JSON.stringify(latex)} } }).run()`);
    await sleep(300);
    await js(`[...document.querySelectorAll(".ProseMirror .katex-display")].at(-1).click()`);
    await sleep(900);
  };
  const were = await stored();
  // A giant one from a note: the field keeps its size and Save stays in sight.
  const inSight = (name) => js(`(() => { const b = [...document.querySelectorAll("[popover] button")].find((one) => one.textContent.trim() === "${name}"); const r = b.getBoundingClientRect(); return b.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)); })()`);
  await change("\\rule{900em}{900em}");
  assert.equal(await chosen(), "Visual");
  assert.equal(await inSight("Save"), true, "a giant formula pushes Save away");
  await press("Escape");
  await js(`document.querySelector(".ProseMirror").editor.commands.undo()`);
  assert.deepEqual(await stored(), were);

  // What a pasted formula must not do, however it is spelt: set a style of its own, and with it cover the box.
  await openVisual();
  await type("a+b");
  for (const command of ["htmlData{style=position:fixed;inset:0;width:200vw;height:200vh;background:red}", "htmlStyle{margin:-99em}", "href{https://example.org}"]) {
    await paste(`\\csname ${command.replace("{", "\\endcsname{")}{x}`);
    await sleep(200);
    assert.match(await js(`document.querySelector("[popover] [role=alert]").textContent`), /^Not pasted/);
    assert.equal(await inSight("Insert"), true, command);
    await press("Tab", 8);
    await js(`${math}.focus()`);
    await sleep(200);
    await send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: "y", code: "KeyY", modifiers: 2, windowsVirtualKeyCode: 89 });
    await sleep(200);
    assert.equal(await inSight("Insert"), true, "redo does not bring it back");
  }
  assert.equal(await shownLatex(), "a+b");
  // Even put in past every guard, it paints nothing outside the field.
  await js(`${math}.setValue("\\\\htmlData{style=position:fixed}{x}\\\\htmlStyle{margin:-99em;font-size:99em}{x}")`);
  await sleep(300);
  assert.equal(await inSight("Insert"), true);
  await press("Escape");

  await change("{a} ^ 2");
  assert.equal(await chosen(), "Visual");
  await js(`${math}.focus()`);
  await sleep(300);
  await press("Enter");
  assert.deepEqual(await stored(), [...were, "{a} ^ 2"]);
  await change("\\boldsymbol{y}");
  assert.equal(await chosen(), "LaTeX");
  assert.equal(await js(`document.activeElement === ${field} && ${field}.value`), "\\boldsymbol{y}");
  await press("Escape");

  // A note in Slovak: the comma is the decimal sign, and a list stays a list. The note draws both, and \vec has its arrow.
  const slovak = await makeNote(js, "", undefined, { spellLanguage: "sk" });
  await visit(`/page/${slovak}`);
  for (const [keys, latex] of [["3,5/2", "\\frac{3{,}5}{2}"], ["(3, 5)", "\\left(3,5\\right)"]]) {
    await openVisual();
    await type(keys);
    await press("Enter");
    assert.equal((await stored()).at(-1), latex);
  }
  assert.match(await js(`document.querySelector(".ProseMirror .katex-display .katex-html").innerText.replace(/\\s|\\u200b/g, "")`), /3,5/);
  await change("\\vec{v}");
  await press("Escape");
  assert(await js(`[...document.querySelectorAll(".ProseMirror .katex-display")].at(-1).querySelector("svg").getBoundingClientRect().width > 5`), "\\vec has no arrow");
  await openVisual();
  await paste("\\sqrt{".repeat(200) + "x" + "}".repeat(200));
  await sleep(200);
  assert.match(await js(`document.querySelector("[popover] [role=alert]").textContent`), /nested too deeply/);
  await paste("x+".repeat(6000));
  await sleep(200);
  assert.match(await js(`document.querySelector("[popover] [role=alert]").textContent`), /too long/);
  assert.equal(await js(`document.querySelectorAll("math-field").length`), 1);
  await picture("1440-slovak-note");
  await press("Escape");
  await visit(page);

  // Chemistry, and the last character of a place.
  await openVisual();
  await press$("Chemistry");
  await type("H_2");
  await press("ArrowRight");
  await type("O");
  assert.equal(await js(`document.querySelector('[popover] [aria-label="Chemistry"]').ariaPressed`), "true");
  await press$("Chemistry");
  await press$("Fraction");
  await type("1");
  await press("Backspace");
  await sleep(200);
  await picture("1440-chemistry");
  await press("Enter");
  assert.equal((await stored()).at(-1), "\\mathrm{H_{2}O}\\frac{}{}");

  for (const [width, height] of [[1440, 900], [600, 640]]) {
    for (const scheme of ["light", "dark"]) {
      await size(width, height);
      await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      await openVisual();
      await type("x=/-b+-");
      await press$("Square root");
      await type("b^2");
      await press("ArrowRight");
      await type("-4ac");
      await press("Tab");
      await type("2a");
      await sleep(300);
      const box = await js(`(() => { const b = document.querySelector("[popover] form").closest("[popover]"); const r = b.getBoundingClientRect(); return { left: r.left, right: r.right, bottom: r.bottom, over: b.scrollWidth - b.clientWidth }; })()`);
      assert(box.left >= 0 && box.right <= width && box.bottom <= height && box.over <= 0, `the box does not fit at ${width}: ${JSON.stringify(box)}`);
      await picture(`${width}-${scheme}`);
      // Longer than the field: it stays inside, and the caret in view, at the end and at the start.
      await press("ArrowRight");
      await type("+1234567890+abcdefghijklmn+1234567890+abcdefghijklmn");
      for (const where of ["End", "Home"]) {
        await press(where);
        await sleep(200);
        const seen = await js(`(() => { const f = document.querySelector("[popover] .visual").getBoundingClientRect(); const c = ${math}.shadowRoot.querySelector(".ML__caret").getBoundingClientRect(); const b = document.querySelector("[popover] form").closest("[popover]"); return { from: f.left, to: f.right, caret: c.left, over: b.scrollWidth - b.clientWidth }; })()`);
        assert(seen.caret >= seen.from && seen.caret <= seen.to && seen.over <= 0, `the caret of a long formula is out of view at ${width}, ${where}: ${JSON.stringify(seen)}`);
      }
      await press("End");
      await picture(`${width}-${scheme}-long`);
      await press("Escape");
    }
  }
  await size(1440, 900);
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "light" }] });
  const paper = await js(`(() => { const sheet = document.querySelector(".ProseMirror").closest("[data-paper]"); const was = sheet.dataset.paper; sheet.dataset.paper = "dark"; return was; })()`);
  await openVisual();
  await type("1/2");
  await sleep(300);
  await picture("1440-dark-paper");
  await press("Escape");
  await js(`document.querySelector(".ProseMirror").closest("[data-paper]").dataset.paper = ${JSON.stringify(paper)}`);
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  await openVisual();
  await type("a");
  assert.equal(await js(`(() => { const caret = ${math}.shadowRoot.querySelector(".ML__caret"); return caret && getComputedStyle(caret, "::after").animationName; })()`), "none", "the caret stands still when nothing may move");
  await press("Escape");
  await send("Emulation.setEmulatedMedia", { features: [] });

  // The LaTeX tab, which is remembered from here on.
  await openVisual();
  await tab("LaTeX");
  await press("Escape");
  const kept = await stored();
  await open();
  await press$("Fraction");
  await type("3");
  await press("Tab");
  await type("4");
  assert.equal(await js(`${field}.value`), "\\frac{3}{4}");
  await press("Tab", 8);
  assert.equal(await js(`${field}.selectionStart`), 7, "Shift+Tab: the end of the numerator");
  await press("Tab");
  await press("Tab");
  assert.equal(await js(`document.activeElement !== ${field}`), true, "no further braces: Tab leaves the field");
  await js(`${field}.focus()`);
  await press("Enter");
  assert.deepEqual(await js(`document.querySelector(".ProseMirror").editor.getJSON().content.filter((n) => n.type === "blockMath").map((n) => n.attrs.latex)`), [...kept, "\\frac{3}{4}"]);

  await open();
  await js(`document.querySelector('[popover] [role=toolbar] button').focus()`);
  await press("ArrowRight");
  assert.equal(await js(focused), "Power");
  await press("End");
  assert.equal(await js(focused), "Chemistry");
  await press("Home");
  assert.equal(await js(focused), "Fraction");
  await press("Tab");
  assert.equal(await js(`document.activeElement.value`), "basic", "one Tab stop for the pieces");
  await press("ArrowRight");
  await press("Tab");
  assert.equal(await js(focused), "alpha");
  await press("Enter");
  assert.equal(await js(`${field}.value`), "\\alpha ");
  assert.equal(await js(`document.activeElement === ${field}`), true);
  await press$("Vector"); // its arrow must not trip the content security policy
  await type("AB");
  await js(`${field}.select()`);
  await type("x = ");
  await press$("Fraction");
  await type("-b ");
  await js(`document.querySelector('[popover] input[value=basic]').click()`);
  await sleep(100);
  await press$("Plus or minus");
  await press$("Square root");
  await type("b^2 - 4ac");
  await press("Tab");
  await type("2a");
  assert.equal(await js(`${field}.value`), "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}");
  assert.deepEqual(await js(`[...document.querySelectorAll("[popover] mark")].map((m) => m.textContent)`), ["\\frac{", "}{", "}"]);
  for (const [width, height] of [[1440, 900], [600, 640]]) {
    for (const scheme of ["light", "dark"]) {
      await size(width, height);
      await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      // A change of the window's size closes the box.
      if (!(await js(`!!${field}`))) {
        await open();
        await type("x = ");
        await press$("Fraction");
        await type("-b");
        await press("Tab");
        await type("2a");
      }
      await sleep(300);
      const box = await js(`(() => { const b = document.querySelector("[popover] form").closest("[popover]"); const r = b.getBoundingClientRect(); return { left: r.left, right: r.right, over: b.scrollWidth - b.clientWidth }; })()`);
      assert(box.left >= 0 && box.right <= width && box.over <= 0, `the box does not fit at ${width}: ${JSON.stringify(box)}`);
      const { data } = await send("Page.captureScreenshot", { format: "png" });
      writeFileSync(join(pictures, `${width}-${scheme}.png`), Buffer.from(data, "base64"));
    }
  }
  await type("{");
  assert.match(await js(`document.querySelector("[popover] [aria-live]").textContent`), /cannot be shown yet/);
  await press("Escape");
  console.log("ok formula");
}, true);

// The cue column: three rows by keyboard, hidden, one shown by keyboard, all shown; two columns wide, stacked when narrow.
withApp(at("in-lesson"), async ({ js, send, size, visit, press, sleep, problems }) => {
  const pictures = join(root, ".work/cue-shots");
  mkdirSync(pictures, { recursive: true });
  const id = await makeNote(js, "Príliv a odliv", update("json", JSON.stringify({ type: "doc", content: [{ type: "paragraph", attrs: { blockId: "A0000000-0000-4000-8000-000000000001" } }] })), { spellLanguage: "sk" });
  await size(1440, 900);
  await visit(`/page/${id}`);
  const type = async (text) => {
    for (const key of text) {
      await send("Input.dispatchKeyEvent", { type: "keyDown", key, text: key });
      await send("Input.dispatchKeyEvent", { type: "keyUp", key });
    }
    await sleep(200);
  };
  const stored = () => js(`window.__TAURI_INTERNALS__.invoke("note_history", { id: ${JSON.stringify(id)} }).then(({ points }) => JSON.stringify(points))`);
  const rows = () => js(`[...document.querySelectorAll(".ProseMirror .cue")].map((row) => [...row.querySelectorAll(".cue-prompt, .cue-notes")].map((part) => part.innerText.trim()).join(" | "))`);
  const focused = () => js(`document.activeElement.getAttribute("aria-label") ?? document.activeElement.textContent`);
  await js(`document.querySelector(".ProseMirror p").focus(); document.querySelector(".ProseMirror").focus()`);
  await type("/cue");
  const menu = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(pictures, "1440-slash.png"), Buffer.from(menu.data, "base64"));
  await press("Enter");
  const empty = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(pictures, "1440-new-row.png"), Buffer.from(empty.data, "base64"));
  const texts = [["Prečo sú dva prílivy denne?", "Mesiac priťahuje vodu na bližšej strane viac ako stred Zeme."], ["Čo je skočný príliv?", "Slnko a Mesiac sú v jednej priamke."], ["Ako často prichádza?", "Dvakrát za mesiac, pri nove a splne."]];
  for (const [index, [question, answer]] of texts.entries()) {
    if (index) await press("Tab");
    await type(question);
    await press("Tab");
    await type(answer);
  }
  assert.deepEqual(await rows(), texts.map((pair) => pair.join(" | ")));
  // Arrows go from notes to the next question and back, with no stop that cannot be seen.
  const inPart = () => js(`(() => { const node = getSelection().anchorNode; const part = (node.nodeType === 1 ? node : node.parentElement).closest(".cue-prompt, .cue-notes"); return part ? part.className.split(" ")[0] + " " + part.innerText.trim() : "outside"; })()`);
  const end = await js(`(() => { const range = document.createRange(); range.selectNodeContents(document.querySelector(".ProseMirror .cue-notes p")); const rect = [...range.getClientRects()].at(-1); return { x: rect.right - 2, y: rect.top + rect.height / 2 }; })()`);
  for (const kind of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type: kind, ...end, button: "left", clickCount: 1 });
  await press("End");
  await press("ArrowRight");
  assert.equal(await inPart(), `cue-prompt ${texts[1][0]}`);
  await press("ArrowLeft");
  assert.equal(await inPart(), `cue-notes ${texts[0][1]}`);
  await press("ArrowDown");
  assert.notEqual(await inPart(), "outside");
  await type("x");
  assert.equal((await rows()).length, 3, "typing after an arrow makes no stray row");
  await press("ArrowLeft");
  await press("Delete");
  assert.deepEqual(await rows(), texts.map((pair) => pair.join(" | ")));
  await sleep(1500);
  const before = await stored();
  await press("Escape");
  await press("Tab");
  assert.equal(await focused(), "Show all", "Escape, Tab reaches the control of the block");
  await press("Tab");
  assert.equal(await focused(), "Hide notes");
  await press("Enter");
  const seen = () => js(`[...document.querySelectorAll(".ProseMirror .cue-notes")].map((part) => part.checkVisibility())`);
  assert.deepEqual([await seen(), await focused()], [[false, false, false], "Hide notes"]);
  assert.equal(await js(`window.find("priťahuje")`), false, "find does not see a hidden answer");
  assert.equal(await js(`document.querySelector(".ProseMirror").innerText.includes("priťahuje")`), false);
  await send("Accessibility.enable");
  const read = async () => JSON.stringify((await send("Accessibility.getFullAXTree")).nodes.filter((node) => !node.ignored).map((node) => node.name?.value));
  assert(!(await read()).includes("priťahuje"), "a screen reader does not get a hidden answer");
  await press("Tab");
  assert.equal(await focused(), `Show the answer to: ${texts[0][0]}`);
  await press("Enter");
  assert.deepEqual([await seen(), await focused()], [[true, false, false], `Hide the answer to: ${texts[0][0]}`]);
  assert((await read()).includes("priťahuje"));
  const columns = () => js(`(() => { const row = document.querySelector(".ProseMirror .cue"); const q = row.querySelector(".cue-prompt").getBoundingClientRect(); const a = row.querySelector(".cue-notes").getBoundingClientRect(); return a.left >= q.right - 1 ? "beside" : a.top >= q.bottom - 1 ? "below" : "overlapping"; })()`);
  for (const width of [1440, 600, 360]) {
    await size(width, 900);
    assert.equal(await columns(), width === 1440 ? "beside" : "below", `at ${width}`);
    const over = await js(sideways);
    if (over > 0) problems.push(`cue at ${width}: sideways by ${over}px`);
    for (const scheme of ["light", "dark"]) {
      await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      await sleep(300);
      const { data } = await send("Page.captureScreenshot", { format: "png" });
      writeFileSync(join(pictures, `${width}-${scheme}.png`), Buffer.from(data, "base64"));
    }
  }
  await size(1440, 900);
  await js(`document.querySelector(".cue-bar button").focus()`);
  await press("Enter");
  assert.deepEqual([await seen(), await focused()], [[true, true, true], "Show all"]);
  const { data } = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(pictures, "1440-shown.png"), Buffer.from(data, "base64"));
  await sleep(1500);
  assert.equal(await stored(), before, "looking changed nothing that is stored");
  console.log("ok cue");
}, true);

withApp(at("in-lesson"), media, true);

// Spell-check, with dictionaries from this computer.
const packs = await dictionaries();
withApp({ ...at("in-lesson"), ...packs.env }, spell(packs), true);
// Every export from the page's menu and the palette. A test run has no save dialog, so what the page would hand to Rust is
// kept instead and written here; Rust's side of it is covered by its own tests.
withApp(at("in-lesson"), async ({ js, visit, shot, press, sleep }) => {
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const id = await makeNote(js, "Export me", "");
  const pictures = [];
  for (const [fileName, bytes] of [
    ["dot.png", "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="],
    ["box.svg", Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="red"/></svg>').toString("base64")],
  ]) {
    const { upload } = await ask("begin_upload", { pageId: id, fileName });
    await ask("upload_piece", { upload, at: 0, piece: bytes });
    pictures.push((await ask("finish_upload", { upload })).file.id);
  }
  const visual = "x=\\frac{3{,}5-b}{2a^{2}}"; // as the visual formula field writes it
  const doc = { type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: "Tides rise." }] }, { type: "blockMath", attrs: { latex: visual } }, ...pictures.map((attachmentId) => ({ type: "image", attrs: { attachmentId } }))] };
  const { session } = await ask("open_note", { id });
  await ask("write_note", { session, first: 0, operations: [{ id: crypto.randomUUID(), update: update("json", JSON.stringify(doc)), isEdit: true }] });
  await ask("close_note", { session });
  const keep = () =>
    js(`(() => {
      window.sent = [];
      window.long = [];
      new PerformanceObserver((list) => long.push(...list.getEntries().map((entry) => Math.round(entry.duration)))).observe({ type: "longtask" });
      const real = window.fetch;
      window.fetch = (address, init) => {
        if (!String(address).endsWith("/export_file")) return real(address, init);
        sent.push(JSON.parse(init.body));
        return Promise.resolve(new Response('{"status":"done"}', { headers: { "content-type": "application/json", "Tauri-Response": "ok" } }));
      };
    })()`);
  const toast = () => js(`document.querySelector('[data-region="toast"]')?.innerText ?? ""`);
  const until = async (count) => {
    for (let i = 0; (await js("sent.length")) < count && i < 150; i++) await sleep(100);
    await sleep(300);
    assert.equal(await js("sent.length"), count, await toast());
    return js("sent.at(-1)");
  };
  /** One file of a Word document. */
  const partOf = (zip, name) => {
    for (let at = zip.indexOf("PK\x01\x02"); at >= 0; at = zip.indexOf("PK\x01\x02", at + 4)) {
      if (zip.toString("utf8", at + 46, at + 46 + zip.readUInt16LE(at + 28)) !== name) continue;
      const local = zip.readUInt32LE(at + 42);
      const from = local + 30 + zip.readUInt16LE(local + 26) + zip.readUInt16LE(local + 28);
      const bytes = zip.subarray(from, from + zip.readUInt32LE(at + 20));
      return (zip.readUInt16LE(at + 10) ? inflateRawSync(bytes) : bytes).toString("utf8");
    }
    return "";
  };
  await visit(`/page/${id}`);
  await keep();
  const kinds = [["Markdown", "md", /^Tides rise\./], ["Word", "docx", /^PK[\s\S]*word\/media\/image2\.png/], ["Plain text", "txt", /^Export me\n\nTides rise\./], ["Web page", "html", /^<!doctype html>[\s\S]*data:image\/png;base64,[\s\S]*data:image\/svg\+xml;base64,/], ["PDF", "pdf", /^%PDF/]];
  for (const [at, [name, extension, starts]] of kinds.entries()) {
    await js(`document.querySelector("header [data-menu]").click()`);
    await sleep(300);
    await js(`[...document.querySelectorAll(":popover-open [role=menuitem]")].find((item) => item.innerText.trim() === "Export as…").click()`);
    await sleep(200);
    assert.deepEqual(await js(`[...document.querySelectorAll(":popover-open [data-sub]")].map((item) => item.innerText.trim())`), kinds.map(([name]) => name));
    if (!at) await shot("export-menu");
    await js(`[...document.querySelectorAll(":popover-open [data-sub] button")].find((item) => item.innerText.trim() === ${JSON.stringify(name)}).click()`);
    const sent = await until(at + 1);
    assert.deepEqual([sent.extension, sent.isBinary, sent.fileName], [extension, ["docx", "pdf"].includes(extension), "Export me"]);
    const data = Buffer.from(sent.data, sent.isBinary ? "base64" : "utf8");
    writeFileSync(join(shots, `export.${extension}`), data);
    assert.match(data.toString("utf8"), starts, extension);
    const words = extension === "docx" ? partOf(data, "word/document.xml") : extension === "pdf" ? execFileSync("pdftotext", ["-enc", "UTF-8", join(shots, "export.pdf"), "-"], { encoding: "utf8" }) : data.toString("utf8");
    assert(extension === "html" ? /<mfrac>/.test(words) : extension === "pdf" ? /3,\s*5/.test(words) && /[a\u{1d44e}]/u.test(words) : words.includes(visual), `${extension}: the formula`);
    assert.match(await toast(), new RegExp(`^Saved(\\.| as) ${name}`));
  }
  // The palette has the same list.
  await press("k", 2, "KeyK");
  await sleep(300);
  await js(`[...document.querySelectorAll("[role=option]")].find((item) => item.innerText.trim() === "Export as Web page").click()`);
  assert.equal((await until(kinds.length + 1)).extension, "html");
  // Phone photos: stored lying, turned by their EXIF note. Word gets them upright, all eight ways.
  const lying = await js(`(() => {
    const canvas = Object.assign(document.createElement("canvas"), { width: 64, height: 32 }), draw = canvas.getContext("2d");
    ["#f00", "#0f0", "#00f", "#ff0"].forEach((colour, at) => ((draw.fillStyle = colour), draw.fillRect((at % 2) * 32, Math.floor(at / 2) * 16, 32, 16)));
    return canvas.toDataURL("image/jpeg", 1).split(",")[1];
  })()`);
  const turned = (turn) => {
    const note = Buffer.from([0xff, 0xe1, 0, 34, ...Buffer.from("Exif\0\0MM\0*"), 0, 0, 0, 8, 0, 1, 1, 0x12, 0, 3, 0, 0, 0, 1, 0, turn, 0, 0, 0, 0, 0, 0]);
    const bytes = Buffer.from(lying, "base64");
    return Buffer.concat([bytes.subarray(0, 2), note, bytes.subarray(2)]).toString("base64");
  };
  const photos = await makeNote(js, "Photos", "");
  const images = [];
  for (let turn = 1; turn <= 8; turn++) {
    const { upload } = await ask("begin_upload", { pageId: photos, fileName: `turned-${turn}.jpg` });
    await ask("upload_piece", { upload, at: 0, piece: turned(turn) });
    images.push({ type: "image", attrs: { attachmentId: (await ask("finish_upload", { upload })).file.id } });
  }
  // A PNG with the same note (turn 6, in an eXIf chunk) is turned too.
  {
    const png = Buffer.from(await js(`(() => { const image = new Image(); image.src = "data:image/jpeg;base64,${lying}"; return image.decode().then(() => { const canvas = Object.assign(document.createElement("canvas"), { width: 64, height: 32 }); canvas.getContext("2d").drawImage(image, 0, 0); return canvas.toDataURL("image/png").split(",")[1]; }); })()`), "base64");
    const chunk = Buffer.from([...Buffer.from("eXIfMM\0*"), 0, 0, 0, 8, 0, 1, 1, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0]);
    const [length, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
    length.writeUInt32BE(chunk.length - 4);
    sum.writeUInt32BE(crc32(chunk));
    const { upload } = await ask("begin_upload", { pageId: photos, fileName: "turned.png" });
    await ask("upload_piece", { upload, at: 0, piece: Buffer.concat([png.subarray(0, 33), length, chunk, sum, png.subarray(33)]).toString("base64") }); // after IHDR
    images.push({ type: "image", attrs: { attachmentId: (await ask("finish_upload", { upload })).file.id } });
  }
  const opened = await ask("open_note", { id: photos });
  await ask("write_note", { session: opened.session, first: 0, operations: [{ id: crypto.randomUUID(), update: update("json", JSON.stringify({ type: "doc", content: images })), isEdit: true }] });
  await ask("close_note", { session: opened.session });
  await visit(`/page/${photos}`);
  await keep();
  await press("k", 2, "KeyK");
  await sleep(300);
  await js(`[...document.querySelectorAll("[role=option]")].find((item) => item.innerText.trim() === "Export as Word").click()`);
  const word = Buffer.from((await until(1)).data, "base64");
  assert.equal(await js(`document.activeElement.classList.contains("ProseMirror")`), true, "the focus is back in the note");
  const media = [];
  for (let at = word.indexOf("PK\x01\x02"); at >= 0; at = word.indexOf("PK\x01\x02", at + 4)) {
    const [size, name, local] = [word.readUInt32LE(at + 20), word.readUInt16LE(at + 28), word.readUInt32LE(at + 42)];
    const found = /^word\/media\/image(\d+)/.exec(word.toString("utf8", at + 46, at + 46 + name));
    const from = local + 30 + word.readUInt16LE(local + 26) + word.readUInt16LE(local + 28);
    if (found) media[found[1] - 1] = word.subarray(from, from + size).toString("base64");
  }
  // Without the EXIF note, as Word reads it: size, then the top corners.
  const seen = await js(`Promise.all(${JSON.stringify(media)}.map(async (data) => {
    const image = await createImageBitmap(new Blob([Uint8Array.from(atob(data), (c) => c.charCodeAt(0))], { type: "image/jpeg" }), { imageOrientation: "none" });
    const canvas = Object.assign(document.createElement("canvas"), { width: image.width, height: image.height }), draw = canvas.getContext("2d");
    draw.drawImage(image, 0, 0);
    const colour = (x) => { const [r, g, b] = draw.getImageData(x, 4, 1, 1).data; return r > 128 ? (g > 128 ? "yellow" : "red") : g > 128 ? "green" : "blue"; };
    return [image.width, image.height, colour(4), colour(image.width - 5)].join(" ");
  }))`);
  assert.deepEqual(seen, ["64 32 red green", "64 32 green red", "64 32 yellow blue", "64 32 blue yellow", "32 64 red blue", "32 64 blue red", "32 64 yellow green", "32 64 green yellow", "32 64 blue red"]);
  writeFileSync(join(shots, "photos.docx"), word);
  // A very long note: how long the window stands still.
  const long = await makeNote(js, "Long", update("long", 10_000));
  await visit(`/page/${long}`);
  await sleep(3000);
  await keep();
  let count = 0;
  for (const name of ["Markdown", "Word", "Plain text", "Web page"]) {
    await press("k", 2, "KeyK");
    await sleep(500);
    await js(`(long.length = 0, [...document.querySelectorAll("[role=option]")].find((item) => item.innerText.trim() === ${JSON.stringify(`Export as ${name}`)}).click())`);
    await until(++count);
    console.log(`${name} of 10,000 blocks: long tasks ${await js("long.join()")} ms`);
  }
  console.log("ok export");
}, true);

/** A picture that no packing makes smaller, as PNG: three bytes for each of its dots. */
function noise(side) {
  const chunk = (name, data) => {
    const whole = Buffer.concat([Buffer.from(name), data]);
    const [length, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
    length.writeUInt32BE(data.length);
    sum.writeUInt32BE(crc32(whole));
    return Buffer.concat([length, whole, sum]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(side, 0);
  head.writeUInt32BE(side, 4);
  head.set([8, 2], 8);
  const dots = randomBytes((side * 3 + 1) * side);
  for (let row = 0; row < side; row++) dots[row * (side * 3 + 1)] = 0;
  return Buffer.concat([Buffer.from("89504e470d0a1a0a", "hex"), chunk("IHDR", head), chunk("IDAT", deflateSync(dots, { level: 0 })), chunk("IEND", Buffer.alloc(0))]);
}

// Paper. The print dialog cannot be driven, and a test run opens none: what it would print is asked of the debug protocol, by the same
// rules of the page. The PDF is the real one of the app; only the save dialog is answered here.
withApp(at("in-lesson"), async ({ js, send, size, visit, press, sleep }) => {
  const pictures = join(root, ".work/print-shots");
  mkdirSync(pictures, { recursive: true });
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const text = (words, ...marks) => ({ type: "text", text: words, marks: marks.map((mark) => (typeof mark === "string" ? { type: mark } : mark)) });
  const node = (type, attrs, ...content) => ({ type, attrs, ...(content.length && { content }) });
  const p = (...content) => node("paragraph", {}, ...content.map((item) => (typeof item === "string" ? text(item) : item)));
  const cell = (type, words, attrs = {}) => node(type, attrs, p(words));
  const filler = "The Moon pulls the water on the near side more than the middle of the Earth. ".repeat(4).trim();
  const id = await makeNote(js, "Príliv a odliv", "");
  const { upload } = await ask("begin_upload", { pageId: id, fileName: "pier.svg" });
  await ask("upload_piece", { upload, at: 0, piece: Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="600" height="1400"><rect width="600" height="1400" fill="#cfe3f7"/><circle cx="300" cy="700" r="290" fill="#3b6ef0"/></svg>').toString("base64") });
  const attachmentId = (await ask("finish_upload", { upload })).file.id;
  const doc = node("doc", {},
    p("Water ", text("rises", "bold"), " and ", text("falls", { type: "highlight", attrs: { color: "yellow" } }), ", see ", text("the tables", { type: "link", attrs: { href: "https://example.org/tides?year=2026" } }), ": ", node("inlineMath", { latex: "F = G\\frac{m_1 m_2}{r^2}" })),
    node("blockMath", { latex: "\\int_0^1 x\\,dx = \\frac{1}{2}" }),
    node("details", {}, node("detailsSummary", {}, text("What is a tide?")), node("detailsContent", {}, p("Togglebody is printed."))),
    node("cueBlock", {}, node("cuePrompt", {}, text("Why two tides?")), node("cueNotes", {}, p("Hiddenanswer is printed."))),
    node("callout", { kind: "exam-tip" }, p("Springs come with the new and the full Moon.")),
    node("taskList", {}, node("taskItem", { checked: true }, p("read")), node("taskItem", {}, p("learn"))),
    node("embedBlock", { url: "https://www.youtube.com/watch?v=abcdefghijk", title: "Tides in one minute" }),
    node("codeBlock", { language: "python" }, text("def tide(h):\n    return h * 2")),
    node("table", {},
      node("tableRow", {}, cell("tableHeader", "Harbour", { rowspan: 2 }), cell("tableHeader", "Readings", { colspan: 2, background: "blue" })),
      node("tableRow", {}, cell("tableHeader", "high"), cell("tableHeader", "low")),
      ...Array.from({ length: 70 }, (_, row) => node("tableRow", {}, ...(row % 7 === 1 ? [] : [cell("tableCell", row % 7 ? `Port ${row}` : `Joined ${row}`, row % 7 ? {} : { rowspan: 2, background: "green" })]), cell("tableCell", `${row}.1 m`), cell("tableCell", `${row}.2 m`)))),
    node("image", { attachmentId, caption: "The pier" }),
    ...Array.from({ length: 14 }, (_, at) => [node("heading", { level: 2 }, text(`Heading${at} of a part`)), p(filler), p(`${filler} End${at}.`)]).flat(),
    node("codeBlock", {}, text(Array.from({ length: 30 }, (_, line) => `line ${line}`).join("\n"))),
    node("blockMath", { latex: Array.from({ length: 60 }, (_, at) => `a_{${at}}`).join("+") + "=Z" }),
    p("In line ", node("inlineMath", { latex: Array.from({ length: 60 }, (_, at) => `b_{${at}}`).join("+") + "=Y" })),
    node("blockMath", { latex: `\\frac{${Array.from({ length: 40 }, (_, at) => `c_{${at}}`).join("+")}}{2}=X` }),
    node("table", {}, node("tableRow", {}, cell("tableHeader", "one"), cell("tableHeader", "two")), node("tableRow", {}, cell("tableCell", "words"), node("tableCell", {}, node("blockMath", { latex: `\\frac{${Array.from({ length: 40 }, (_, at) => `d_{${at}}`).join("+")}}{2}=W` })))),
    p("שלום עולם."),
    // A number in a narrow column is never cut to its first line.
    node("table", {}, node("tableRow", {}, ...Array.from({ length: 8 }, (_, at) => cell("tableHeader", `c${at}`))), node("tableRow", {}, node("tableCell", {}, node("paragraph", {}, node("inlineMath", { latex: "12345670" }))), ...Array.from({ length: 7 }, () => cell("tableCell", "words")))),
    p("Lastword."),
  );
  const file = join(pictures, "note.json"); // too long for a command line
  writeFileSync(file, JSON.stringify(doc));
  const { session } = await ask("open_note", { id });
  await ask("write_note", { session, first: 0, operations: [{ id: crypto.randomUUID(), update: update("file", file), isEdit: true }] });
  await ask("close_note", { session });
  const every = await makeNote(js, "Every block", update("every"));
  const toast = () => js(`document.querySelector('[data-region="toast"]')?.innerText ?? ""`);
  const until = async (what) => {
    for (let i = 0; !(await js(what)) && i < 200; i++) await sleep(100);
    assert(await js(what), `${what}: ${await toast()}`);
  };
  const keep = () =>
    js(`(() => {
      window.sent = [];
      const real = window.fetch;
      window.fetch = (address, init) => {
        const command = String(address).split("/").at(-1);
        if (!["export_file", "print_page"].includes(command)) return real(address, init);
        sent.push({ command, ...JSON.parse(init.body) });
        return Promise.resolve(new Response(command === "print_page" ? "true" : '{"status":"done"}', { headers: { "content-type": "application/json", "Tauri-Response": "ok" } }));
      };
    })()`);
  const choose = async (name) => {
    await press("k", 2, "KeyK");
    await sleep(400);
    await js(`[...document.querySelectorAll("[role=option]")].find((item) => item.innerText.trim() === ${JSON.stringify(name)}).click()`);
  };
  const inPdf = (file) => execFileSync("pdftotext", ["-layout", "-enc", "UTF-8", file, "-"], { encoding: "utf8" }).split("\f").slice(0, -1);
  /** What every page is filled with first: the whole sheet, margins too. */
  const ground = (file) => {
    const bytes = readFileSync(file);
    return [...bytes.toString("latin1").matchAll(/[^d]stream\r?\n/g)].flatMap(({ 0: start, index }) => {
      try {
        return inflateSync(bytes.subarray(index + start.length), { finishFlush: constants.Z_SYNC_FLUSH }).toString("latin1").match(/^[\s\S]{0,90}?(\S+ \S+ \S+) rg\n/)?.[1] ?? [];
      } catch {
        return []; // not packed, or a picture
      }
    });
  };
  const pdf = async (name) => {
    await js("sent.length = 0");
    await choose("Export as PDF");
    await until("sent.length");
    assert.equal(await js(`document.activeElement.classList.contains("ProseMirror")`), true, "the focus is back in the note");
    const sent = await js("sent[0]");
    assert.deepEqual([sent.extension, sent.isBinary], ["pdf", true]);
    const file = join(pictures, `${name}.pdf`);
    writeFileSync(file, Buffer.from(sent.data, "base64"));
    assert.equal(readFileSync(file).subarray(0, 4).toString(), "%PDF");
    assert.deepEqual([...new Set(ground(file))], ["1 1 1"], "white paper, also in a dark theme");
    await sleep(200);
    assert.equal(await js(`!!document.getElementById("on-paper") || document.adoptedStyleSheets.length > 0`), false, "the page is as it was");
    return inPdf(file);
  };
  await size(1440, 900);
  await visit(`/page/${id}`);
  // Rust opens no dialog in a test run: the student is told, and nothing stays behind.
  await press("p", 2, "KeyP");
  await until(`document.querySelector('[data-region="toast"]')?.innerText.includes("print window could not be opened")`);
  assert.equal(await js(`!!document.getElementById("on-paper") || document.adoptedStyleSheets.length > 0`), false);
  await keep();
  await js(`[...document.querySelectorAll(".cue-bar button")].find((item) => /Hide/.test(item.ariaLabel + item.innerText)).click()`);
  await sleep(300);
  assert.equal(await js(`document.querySelector(".ProseMirror .cue-notes").checkVisibility()`), false, "the answer is hidden on the screen");
  const pages = await pdf("long");
  assert.match(await toast(), /^Saved\. PDF could not keep: folding .*live websites and videos.*full-size formulas/);
  const title = /\/Title ?(\([^)]*\)|<[^>]*>)/.exec(readFileSync(join(pictures, "long.pdf"), "latin1"))?.[1] ?? "";
  assert(title && !/Tabula|0054006100620075006c0061/i.test(title.replaceAll("\0", "")), `the title is the note's: ${title}`);
  const all = pages.join("\n");
  assert(pages.length > 4, `${pages.length} pages`);
  for (const words of ["Príliv a odliv", "Togglebody", "Hiddenanswer", "Why two tides?", "(https://example.org/tides?year=2026)", "https://www.youtube.com/watch?v=abcdefghijk", "The pier", "Lastword"]) assert(all.includes(words), words);
  for (const words of ["Saved", "Show all", "Export", "Today", "tauri.localhost"]) assert(!all.includes(words), `${words} is not the note's`);
  assert(all.includes("12345670"), "the number in the narrow column is whole");
  for (const last of ["𝑍", "𝑌", "𝑋", "𝑊"]) assert(all.includes(last), `the end of the formula ${last}`);
  const withRows = pages.filter((page) => /\d+\.1 m/.test(page));
  assert(withRows.length > 1 && withRows.every((page) => /Harbour/.test(page) && /Readings/.test(page) && /high/.test(page)), "the header rows are on every page of the table");
  for (const page of withRows) for (const [, row] of page.matchAll(/Joined (\d+)/g)) assert(page.includes(`${row}.1 m`) && page.includes(`${Number(row) + 1}.1 m`), `the merged cell of row ${row} is whole`);
  for (const page of pages) assert.doesNotMatch(page.trim(), /Heading\d+ of a part$/, "no heading is alone at the end of a page");
  // Print: the same page is there until it has been printed.
  await press("p", 2, "KeyP");
  await until("sent.at(-1).command === 'print_page'");
  assert.deepEqual(await js("[sent.at(-1).width, sent.at(-1).height, sent.at(-1).margin]"), await js("/US|CA/.test(navigator.language)") ? [215.9, 279.4, 20] : [210, 297, 20]);
  assert.equal(await js(`document.getElementById("on-paper").checkVisibility()`), false, "not on the screen");
  // While the dialog may be open, its page is not replaced.
  await js(`document.querySelector(".ProseMirror").focus()`);
  await press("p", 2, "KeyP");
  await sleep(300);
  assert.match(await toast(), /^Preparing the pages…/);
  assert.equal(await js("sent.filter((item) => item.command === 'print_page').length"), 1);
  await size(Math.round((170 / 25.4) * 96) + 15, 1123); // and the scroll bar
  // The same on the way to the printer.
  for (const scheme of ["light", "dark"]) {
    await send("Emulation.setEmulatedMedia", { media: "print", features: [{ name: "prefers-color-scheme", value: scheme }] });
    await sleep(300);
    assert.deepEqual(await js(`[...document.body.children].filter((part) => part.checkVisibility()).map((part) => part.id)`), ["on-paper"]);
    const edges = await js(`(() => {
      const main = document.getElementById("on-paper").shadowRoot.querySelector("main"), { left, right } = main.getBoundingClientRect();
      const hebrew = document.createRange();
      hebrew.selectNodeContents([...main.querySelectorAll("p")].find((line) => /[א-ת]/.test(line.textContent)));
      const maths = [...main.querySelectorAll("math *:not(annotation)")].map((sign) => sign.getBoundingClientRect());
      return { formulas: main.querySelectorAll("math").length, cut: maths.filter((box) => box.left < left - 1 || box.right > right + 1).length, sideways: main.scrollWidth - main.clientWidth, over: [...main.querySelectorAll("*")].filter((part) => part.getBoundingClientRect().right > right + 1).map((part) => part.tagName + " " + Math.round(part.getBoundingClientRect().right - right) + " " + part.textContent.slice(0, 20)).slice(0, 9), hebrew: right - hebrew.getBoundingClientRect().right };
    })()`);
    assert(edges.formulas > 120, "the long ones are broken");
    assert(edges.cut === 0 && edges.sideways <= 0 && edges.hebrew < 2, JSON.stringify(edges));
    const { data } = await send("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(pictures, `layout-${scheme}.png`), Buffer.from(data, "base64"));
  }
  await send("Emulation.setEmulatedMedia", { media: "", features: [] });
  const asked = await send("Page.printToPDF", { preferCSSPageSize: true, printBackground: true });
  writeFileSync(join(pictures, "as-printed.pdf"), Buffer.from(asked.data, "base64"));
  assert.equal(inPdf(join(pictures, "as-printed.pdf")).join("\f"), pages.join("\f"), "print and PDF are the same pages");
  await sleep(300);
  assert.equal(await js(`!!document.getElementById("on-paper")`), false, "it goes when it was printed");
  // Another sheet, by its form.
  await size(1440, 900);
  await choose("Paper and margins…");
  await sleep(300);
  const form = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(pictures, "form.png"), Buffer.from(form.data, "base64"));
  for (const name of ["Letter", "Wide"]) await js(`[...document.querySelectorAll("dialog[open] [role=radio]")].find((item) => item.innerText.startsWith("${name}")).click()`);
  await js(`document.querySelector("dialog[open] [type=submit]").click()`);
  await sleep(300);
  const wide = await pdf("letter-wide");
  assert(wide.length > pages.length, `${wide.length} pages`);
  assert.match(readFileSync(join(pictures, "letter-wide.pdf"), "latin1"), /MediaBox ?\[0 0 612(\.\d+)? 79[12](\.\d+)?\]/);
  await js(`document.querySelector("header [data-menu]").click()`);
  await sleep(400);
  const menu = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(pictures, "menu.png"), Buffer.from(menu.data, "base64"));
  await visit(`/page/${every}`);
  await keep();
  assert((await pdf("every")).join("\n").includes("The Moon pulls."));
  const beat = () => js(`(window.gap = 0, window.beating ??= (function beat(last) { const now = performance.now(); gap = Math.max(gap, now - last); setTimeout(beat, 16, now); return true; })(performance.now()))`);
  // Notes full of photos: 150 MB used to end the window, and 200 MB is the most. The whole way to Rust and back; it stops at the save dialog,
  // which a test run has not. More is refused before any work.
  for (const [count, wanted] of [[8, /could not be exported/], [10, /could not be exported/], [12, /200 MB|too large/]]) {
    const photos = await makeNote(js, "Photos", "");
    const images = [];
    for (let at = 0; at < count; at++) {
      const { upload } = await ask("begin_upload", { pageId: photos, fileName: `${at}.png` });
      const bytes = noise(2500);
      for (let from = 0; from < bytes.length; from += 3_000_000) await ask("upload_piece", { upload, at: from, piece: bytes.subarray(from, from + 3_000_000).toString("base64") });
      images.push(node("image", { attachmentId: (await ask("finish_upload", { upload })).file.id }));
    }
    const { session } = await ask("open_note", { id: photos });
    await ask("write_note", { session, first: 0, operations: [{ id: crypto.randomUUID(), update: update("json", JSON.stringify(node("doc", {}, ...images))), isEdit: true }] });
    await ask("close_note", { session });
    await visit(`/page/${photos}`);
    await js(`(() => { window.lengths = []; const real = window.fetch; window.fetch = (address, init) => (String(address).endsWith("/export_file") && lengths.push(init.body.length), real(address, init)); })()`);
    await beat();
    const begun = Date.now();
    await choose("Export as PDF");
    for (let i = 0; !wanted.test(await toast()) && i < 900; i++) await sleep(100);
    assert.match(await toast(), wanted);
    const [size] = await js("lengths");
    assert.equal(size > 0, count < 12);
    console.log(`PDF of ${count} pictures: ${size ? `${Math.round((size * 0.75) / 1e6)} MB` : "refused"} in ${Date.now() - begun} ms; the window stood still for at most ${Math.round(await js("gap"))} ms`);
  }
  // A very long note: how long it takes, and how long the window stands still.
  await visit(`/page/${await makeNote(js, "Long", update("long", 10_000))}`);
  await sleep(3000);
  await keep();
  await beat();
  const begun = Date.now();
  const sheets = await pdf("10000");
  console.log(`PDF of 10,000 blocks: ${sheets.length} pages in ${Date.now() - begun} ms; the window stood still for at most ${Math.round(await js("gap"))} ms`);
  console.log("ok print");
}, true);

// A calendar file: the system's dialog cannot be driven, so `TABULA_CALENDAR_FILE` is what the student chooses in it.
withApp({ ...at("in-lesson"), TABULA_CALENDAR_FILE: join(root, "tests/fixtures/school/week-and-exams.ics") }, async ({ js, send, size, visit, press, more, sleep }) => {
  const pictures = join(root, ".work/school-shots");
  mkdirSync(pictures, { recursive: true });
  const shoot = async (name) => writeFileSync(join(pictures, `${name}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const names = async () => (await ask("library")).timetables.map((item) => item.name);
  const dialog = (expression) => js(`(() => { const d = document.querySelector("dialog[open]"); return d && (${expression}); })()`);
  const until = async (expression, why) => {
    for (let i = 0; !(await js(expression)) && i < 60; i++) await sleep(100);
    assert(await js(expression), why);
  };
  const open = async () => {
    await more("Import a calendar file…");
    await until(`!!document.querySelector("dialog[open]")`, "the preview opens");
    await sleep(200);
  };
  await size(1440, 900);
  await js(`localStorage.setItem("locale", "en")`);
  await visit("/timetable");
  const before = await names();
  const exams = (await ask("exams")).next?.id;
  await open();
  assert.equal(await dialog(`d.querySelector(".sum p").textContent`), "6 lessons, 2 exams");
  assert.deepEqual(await dialog(`[...d.querySelectorAll("section")].map((s) => [s.querySelector("h3").textContent, s.querySelectorAll("li").length])`), [["One-time events", 3], ["Good to know", 1], ["Lessons", 4]], "the events that take place once stand apart");
  assert.deepEqual(await dialog(`[...d.querySelectorAll(".how")].map((how) => [...how.querySelectorAll("select")].map((s) => s.selectedOptions[0].textContent))`), [["Single lesson"], ["Exam", "Fyzika"], ["Exam", "Algebra"]]);
  assert(await dialog(`[...d.querySelectorAll("input[type=checkbox]")].every((box) => box.checked) && document.activeElement === d.querySelector("input")`), "all are ticked, and the first has the focus");
  for (const theme of ["light", "dark"]) {
    await js(`document.documentElement.dataset.theme = "${theme}"`);
    await sleep(200);
    await shoot(`preview-${theme}`);
    await dialog(`d.querySelector(".body").scrollTo(0, 9999)`);
    await sleep(100);
    await shoot(`preview-${theme}-lessons`);
    await dialog(`d.querySelector(".body").scrollTo(0, 0)`);
  }
  await js(`document.documentElement.dataset.theme = "light"`);

  // With the keyboard alone: every control is reached, named and has a ring; Space unticks the exam in physics.
  const seen = [];
  for (let i = 0; i < 20; i++) {
    const stop = await js(`(() => { const e = document.activeElement; if (e === document.body) return null; const style = getComputedStyle(e); return { name: e.getAttribute("aria-label") ?? e.textContent.trim(), ring: style.outlineStyle !== "none" && parseFloat(style.outlineWidth) >= 1.5 }; })()`);
    // After the last control the browser has its turn.
    if (!stop || seen.includes(stop.name)) break;
    seen.push(stop.name);
    assert(stop.name && (stop.ring || i === 0), `no name or no focus ring: ${JSON.stringify(stop)}`);
    if (stop.name.startsWith("Skúška z fyziky")) {
      await send("Input.dispatchKeyEvent", { type: "keyDown", key: " ", code: "Space", windowsVirtualKeyCode: 32, text: " " });
      await send("Input.dispatchKeyEvent", { type: "keyUp", key: " ", code: "Space", windowsVirtualKeyCode: 32 });
      await until(`document.querySelector("dialog .sum p").textContent === "6 lessons, 1 exam, 1 left out"`, "the numbers follow");
    }
    await press("Tab");
  }
  assert.deepEqual([seen.length, seen.at(-1)], [8, "Add as a new timetable"], `Tab reaches every control: ${seen.join(" | ")}`);
  await shoot("preview-one-left-out");

  // Narrow, and in Slovak: nothing scrolls sideways.
  await size(600, 800);
  assert(await dialog(`d.scrollWidth <= d.clientWidth && d.querySelector(".body").scrollWidth <= d.querySelector(".body").clientWidth`), "600 px");
  await shoot("preview-600");
  await size(1440, 900);

  // Escape writes nothing.
  await press("Escape");
  await sleep(200);
  assert.deepEqual([await dialog("true"), await names()], [null, before]);

  await open();
  await dialog(`d.querySelectorAll("input[type=checkbox]")[1].click()`);
  await until(`document.querySelector("dialog .sum p").textContent.endsWith("1 left out")`, "unticked");
  await js(`document.querySelector("dialog button[type=submit]").click()`);
  await until(`!document.querySelector("dialog[open]")`, "it closes");
  await sleep(500);
  assert.equal(await js(`document.querySelector(".toast .text").textContent`), "Imported: 6 lessons, 1 exam");
  assert.deepEqual(await names(), [...before, "Zimný semester"]);
  assert(await js(`document.querySelectorAll("main .lesson").length > 0`), "a week with lessons of the new timetable");
  await shoot("imported");
  // The earlier timetable can be made the active one again.
  const active = async () => (await ask("library")).timetables.find((item) => item.isActive).name;
  assert.equal(await active(), "Zimný semester");
  await more("Timetables…");
  await until(`!!document.querySelector("dialog[open]")`, "the list of timetables opens");
  await shoot("timetables");
  assert(await dialog(`document.activeElement === d.querySelector("input:checked") && d.querySelector("label:has(:checked)").innerText.includes("Active, 6 lessons")`), "the active one is chosen and has the focus");
  await dialog(`d.querySelector("input:not(:checked)").click()`);
  await js(`document.querySelector("dialog button[type=submit]").click()`);
  await until(`!document.querySelector("dialog[open]")`, "it closes");
  await sleep(300);
  assert.deepEqual([await active(), await js(`document.querySelector(".toast .text").textContent`)], [before[0], "Active timetable changed"]);
  await shoot("timetables-changed");
  await press("z", 2, "KeyZ");
  await sleep(300);
  assert.equal(await active(), "Zimný semester", "one Undo");
  await visit("/exams");
  assert(await js(`document.querySelector("main").innerText.includes("Algebra – zápočet") && !document.querySelector("main").innerText.includes("Skúška z fyziky")`), "the unticked exam is not there");
  await press("z", 2, "KeyZ");
  await sleep(500);
  assert.deepEqual([await names(), (await ask("exams")).next?.id], [before, exams], "one Undo takes all of it back");
  assert(!(await js(`document.querySelector("main").innerText.includes("Algebra – zápočet")`)));

  await js(`localStorage.setItem("locale", "sk")`);
  await visit("/timetable");
  await js(`document.querySelector('main .views [aria-haspopup]').click()`);
  await sleep(200);
  await shoot("menu-sk");
  await js(`[...document.querySelectorAll(":popover-open [role=menuitem]")].find((b) => b.textContent.includes("kalendára")).click()`);
  await until(`!!document.querySelector("dialog[open]")`, "opens in Slovak");
  await sleep(300);
  await shoot("preview-sk");
  await size(600, 800);
  assert(await dialog(`d.querySelector(".body").scrollWidth <= d.querySelector(".body").clientWidth`), "600 px in Slovak");
  await press("Escape");
  await js(`localStorage.setItem("locale", "en")`);
  console.log("ok calendar import");
}, true);


// "Linked from" in a note's Info tab: two notes link to a third, and one of them is deleted.
withApp(at("in-lesson"), async ({ js, size, visit, send, press, sleep }) => {
  const pictures = join(root, ".work/backlinks-shots");
  mkdirSync(pictures, { recursive: true });
  const target = await makeNote(js, "Vectors", "");
  const linking = (title, text) => makeNote(js, title, update("json", JSON.stringify({ type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text }, { type: "pageChip", attrs: { pageId: target } }] }] })));
  const [one, two] = [await linking("Dot product", "The angle needs "), await linking("Forces", "Add them as in ")];
  const rows = `[...document.querySelectorAll("[data-backlink]")].map((row) => row.dataset.backlink).sort().join()`;
  const until = async (wanted) => {
    for (let i = 0; (await js(rows)) !== wanted && i < 200; i++) await sleep(100);
    assert.equal(await js(rows), wanted);
  };
  await size(1440, 900);
  await visit(`/page/${target}`);
  await js(`[...document.querySelectorAll("[role=tab]")].find((tab) => tab.textContent === "Info").click()`);
  await until([one, two].sort().join());
  assert.match(await js(`document.querySelector('[data-backlink="${one}"]').innerText`), /Dot product[\s\S]*The angle needs/);
  for (const scheme of ["light", "dark"]) {
    await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    await js(`document.querySelector("[data-backlink]").scrollIntoView({ block: "center" })`);
    await sleep(500);
    const { data } = await send("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(pictures, `${scheme}.png`), Buffer.from(data, "base64"));
  }
  await send("Emulation.setEmulatedMedia", { features: [] });
  await js(`window.__TAURI_INTERNALS__.invoke("delete_page", { id: "${two}" })`);
  await until(one);
  await js(`document.querySelector('[data-backlink="${one}"]').focus()`);
  await press("Enter");
  assert.equal(await js("location.pathname"), `/page/${one}`);
  console.log("ok backlinks");
}, true);

withApp(at("in-lesson"), backlinksReview, true);

// A link from one note to another: made by `[[`, shown by the page's title of now, opened, and honest once the page is gone.
withApp(at("in-lesson"), async ({ js, size, click, send, sleep, press, visit }) => {
  const pictures = join(root, ".work/page-link-shots");
  mkdirSync(pictures, { recursive: true });
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const until = async (what, why) => {
    for (let i = 0; !(await js(what)) && i < 100; i++) await sleep(100);
    assert(await js(what), why);
  };
  const type = async (text) => {
    await send("Input.insertText", { text });
    await sleep(300);
  };
  const snap = async (name) => {
    for (const scheme of ["light", "dark"]) {
      await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
      await sleep(400);
      writeFileSync(join(pictures, `${name}-${scheme}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
    }
    await send("Emulation.setEmulatedMedia", { features: [] });
  };
  const text = `document.querySelector(".note-text")?.textContent`;
  const chips = `[...document.querySelectorAll(".note-text .note-chip")].map((chip) => chip.querySelector(":scope > span:not(.tile), :scope > s").textContent.trim())`;
  const rows = `[...document.querySelectorAll(":popover-open [role=option]")].map((row) => row.querySelector(".title").textContent)`;
  /** The page links of the stored document. */
  const stored = async (id) => {
    await until(`document.querySelector("[data-saved]").dataset.saved === "saved"`, "saved");
    const { session, updates } = await ask("open_note", { id });
    const doc = new Y.Doc();
    for (const one of updates) Y.applyUpdate(doc, Buffer.from(one, "base64"));
    await ask("close_note", { session });
    return [...doc.getXmlFragment("default").toString().matchAll(/<pagechip[^>]*pageid="([^"]+)"/gi)].map((found) => found[1]);
  };
  const path = () => js("location.pathname");
  await size(1440, 900);
  const biology = (await ask("library")).subjects.find((item) => /^Biol/.test(item.subject.name)).subject;
  const target = await makeNote(js, "Cell wall", update("typing", "Cellulose."), { subjectId: biology.id });
  const note = await makeNote(js, "Lesson notes", update("typing", "Start."), { subjectId: biology.id });
  await visit(`/page/${note}`);
  await until(`!!document.querySelector(".note-text")`, "the editor");
  await js(`document.querySelector(".note-text").editor.commands.focus("end")`);
  await type(" see [[Cel");
  await until(`${rows}.join() === "Cell wall,New page: Cel"`, "the menu: the page, then a new one");
  await snap("menu");
  await press("Enter");
  await until(`${chips}.join() === "Cell wall"`, "a chip with the title");
  assert.deepEqual(await stored(note), [target.toLowerCase()], "the document holds the page's ID, in one spelling");
  await type("[[Cel");
  await press("Escape");
  assert.equal(await js(`!!document.querySelector(":popover-open [role=option]")`), false, "Escape closes");
  assert((await js(text)).endsWith("[[Cel"), "and the text stays");
  // A new page: nothing matches, so Enter alone would be the line's; the arrow chooses it.
  await type(" [[Zebra");
  await until(`${rows}.join() === "New page: Zebra"`, "nothing but a new page");
  await press("ArrowDown");
  await press("Enter");
  await until(`${chips}.join() === "Cell wall,Zebra"`, "the new page is linked");
  const [, made] = await stored(note);
  assert.equal((await ask("page", { id: made })).page.subjectId, biology.id, "under the note's subject");
  await press("z", 2, "KeyZ");
  await until(`${chips}.join() === "Cell wall"`, "one undo takes the link");
  await sleep(700);
  assert.equal((await ask("page", { id: made })).isDeleted, true, "and its page");
  // The Insert panel opens the same pages, with a field of their own.
  await js(`[...document.querySelectorAll("aside [role=tabpanel] button")].find((b) => b.textContent.trim() === "Link to a page").click()`);
  await until(`document.activeElement?.matches(":popover-open input[role=combobox]")`, "its field has the focus");
  await type("wall");
  assert.equal(await js(`document.querySelectorAll(":popover-open [role=listbox]").length`), 1, "one menu, not that of the typed brackets too");
  await snap("panel");
  await press("Escape");
  // Renamed elsewhere: the chip says the title of now.
  await ask("rename_page", { id: target, title: "Bunkov\u00e1 stena" });
  await js(`dispatchEvent(new Event("focus"))`);
  await until(`${chips}.join() === "Bunkov\u00e1 stena"`, "the new title");
  await snap("chip");
  await js(`document.querySelector(".note-text a.note-chip").click()`);
  await until(`location.pathname === "/page/${target}"`, "a click opens the page");
  await sleep(500);
  await js(`history.back()`);
  await until(`location.pathname === "/page/${note}" && ${chips}.length === 1`, "back returns to the note");
  await sleep(500);
  await js(`(() => { const { editor } = document.querySelector(".note-text"); let at; editor.state.doc.descendants((node, pos) => { if (node.type.name === "pageChip") at = pos; }); editor.commands.focus(); editor.commands.setNodeSelection(at); })()`);
  await sleep(200);
  await press("Enter");
  await until(`location.pathname === "/page/${target}"`, "Enter on the selected chip opens it");
  // Read only, as a note of a newer version is: the link has its title, and a refresh leaves the selection alone.
  await click('nav a[href$="/tasks"]');
  const opened = { status: "readOnly", reason: "newer", recovered: 0, note: { text: "", content: [{ type: "paragraph", attrs: {}, content: [{ text: "Select these words. ", marks: {} }, { type: "pageChip", attrs: { pageId: target.toLowerCase() }, content: [] }] }] } };
  await answerWith(js, "open_note", { answer: opened });
  await click(`nav a[href$="${note}"]`);
  await until(`document.querySelector(".note-text a.note-chip")?.textContent === "Bunkov\u00e1 stena"`, "the read-only chip has the title");
  await js(`(() => { window.line = document.querySelector(".note-text p"); getSelection().selectAllChildren(line.firstChild.parentNode); })()`);
  await ask("rename_page", { id: target, title: "Cell wall" });
  await js(`dispatchEvent(new Event("focus"))`);
  await until(`document.querySelector(".note-text a.note-chip").textContent === "Cell wall"`, "and follows a rename");
  assert.deepEqual(await js(`[document.querySelector(".note-text p") === window.line, getSelection().toString().startsWith("Select these words.")]`), [true, true], "nothing was drawn anew");
  await answerWith(js, "open_note");
  // Chips that the store accepts and that name no page; `[[` with a slash in it; a caret that only passes an old one.
  const chip = (attrs) => ({ type: "pageChip", attrs });
  const line = (...content) => ({ type: "paragraph", content });
  const odd = await makeNote(js, "Odd", update("json", JSON.stringify({ type: "doc", content: [line(chip({}), chip({ pageId: "nope" })), line({ type: "text", text: "one [[Cel" }), line()] })));
  await visit(`/page/${odd}`);
  await until(`${chips}.join() === "Page not found,Page not found"`, "they draw");
  await js(`(() => { const { editor } = document.querySelector(".note-text"); editor.commands.focus(); editor.commands.setNodeSelection(1); })()`);
  await press("Enter");
  assert.equal(await path(), `/page/${odd}`, "Enter opens nothing, as a click does");
  await js(`document.querySelector(".note-text").editor.commands.focus(14)`);
  await press("ArrowRight");
  await press("ArrowLeft");
  assert.equal(await js(`document.querySelectorAll(":popover-open [role=listbox]").length`), 0, "a passing caret opens nothing");
  await js(`document.querySelector(".note-text").editor.commands.focus("end")`);
  await type("[[Cell /ta");
  assert.deepEqual(await js(`[document.querySelectorAll(":popover-open [role=listbox]").length, ${rows}]`), [1, ["New page: Cell /ta"]], "one menu");
  await press("Enter");
  assert.equal(await js(`!!document.querySelector(".note-text table")`), false, "no table");
  await ask("delete_page", { id: target });
  await visit(`/page/${note}`);
  await until(`${chips}.join() === "Deleted page"`, "a deleted page says so");
  assert.equal(await js(`!!document.querySelector(".note-text a.note-chip")`), false, "and is no link");
  await snap("deleted");
  assert.equal(await path(), `/page/${note}`);
  console.log("ok page-links");
}, true);

// The app's own menu on a right click, on the menu key and on Shift+F10 (DESIGN_SYSTEM §8.11), and the pictures of it.
async function menus({ js, size, send, sleep, press, visit }) {
  const pictures = join(root, ".work/menu-shots");
  mkdirSync(pictures, { recursive: true });
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const theme = (value) => send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value }] });
  const open = `[...document.querySelectorAll("[role=menu]:popover-open [role^=menuitem]")]`;
  const rows = () => js(`${open}.map((item) => item.querySelector(".grow").textContent.trim())`);
  const pick = async (text) => {
    await js(`${open}.find((item) => item.innerText.trim() === ${JSON.stringify(text)}).click()`);
    await sleep(700);
  };
  const key = async (name, windowsVirtualKeyCode, modifiers = 0) => {
    for (const type of ["rawKeyDown", "keyUp"]) await send("Input.dispatchKeyEvent", { type, key: name, code: name, windowsVirtualKeyCode, modifiers });
    await sleep(500);
  };
  /** The real right button. Every menu event of the window must be taken from the web view. */
  const right = async (selector, { atTop = false } = {}) => {
    const [x, y] = await js(`(() => { const node = document.querySelector(${JSON.stringify(selector)}); node.scrollIntoView({ block: "nearest" }); const box = node.getBoundingClientRect(); return [box.left + Math.min(40, box.width / 2), box.top + ${atTop ? 4 : "box.height / 2"}]; })()`);
    await js(`window.prevented = []`);
    await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "none" });
    await send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "right", buttons: 2, clickCount: 1 });
    await send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "right", buttons: 0, clickCount: 1 });
    await sleep(600);
    assert.deepEqual(await js("prevented"), [true], `${selector}: the web view's own menu could open`);
    assert(await js(`(() => { const menu = document.querySelector("[role=menu]:popover-open"); if (!menu) return true; const box = menu.getBoundingClientRect(); return box.left >= 0 && box.top >= 0 && box.right <= innerWidth && box.bottom <= innerHeight; })()`), `${selector}: the menu is off screen`);
    return rows();
  };
  const watch = () => js(`addEventListener("contextmenu", (event) => setTimeout(() => (window.prevented ??= []).push(event.defaultPrevented)), true)`);
  const go = async (path) => {
    await visit(path);
    await watch();
  };
  const snap = async (name) => {
    for (const scheme of ["light", "dark"]) {
      await theme(scheme);
      await sleep(300);
      writeFileSync(join(pictures, `${name}-${scheme}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
    }
    await theme("light");
  };
  const subject = (await ask("library")).subjects[0].subject;
  const page = await makeNote(js, "Fotosyntéza", update("typing", "Svetlo a chlorofyl."), { subjectId: subject.id });
  await theme("light");
  await size(1280, 800);

  await go("/notes");
  const card = `main li[data-page="${page}"]`;
  const pageRows = ["Open", "Rename", "Add star", "New subpage", "Move to…", "Move to Recently deleted"];
  assert.deepEqual(await right(card), pageRows, "a page card");
  await snap("page-card");
  // A right click elsewhere: that menu goes, the other comes.
  const subjectRows = ["Open", "New page", "Import Markdown file", "Add homework", "Add exam", "Edit subject"];
  const name = () => js(`document.querySelector("[role=menu]:popover-open").getAttribute("aria-label")`);
  assert.deepEqual(await right(`nav [role=treeitem][data-row="${subject.id}"]`), subjectRows, "a subject in the sidebar");
  assert.equal(await js(`document.querySelectorAll("[role=menu]:popover-open").length`), 1);
  assert.equal(await name(), `Actions for ${subject.name}`);
  assert(!(await js(`!!document.querySelector("[role=menu]:popover-open kbd")`)), "Ctrl+N would not make the page in this subject");
  await snap("subject");
  await pick("Edit subject");
  assert(await js(`!!document.querySelector("dialog[open]")`), "Edit subject opens the subject's form");
  assert.deepEqual(await right("dialog[open] h2"), [], "a dialog has no menu of its own");
  await press("Escape");
  await sleep(300);
  assert.deepEqual(await right("nav .gap"), ["New page"], "the empty area of the sidebar");
  await press("Escape");
  assert.equal(await js(`document.querySelector("input, textarea") ? 0 : document.body.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2 }))`), false, "where nothing is offered nothing opens at all");

  // The keys, on the card that has the focus.
  for (const [name, code, modifiers] of [["ContextMenu", 93, 0], ["F10", 121, 8]]) {
    await js(`document.querySelector('${card} [data-cell]').focus()`);
    await key(name, code, modifiers);
    assert.deepEqual(await rows(), pageRows, `${name} on a focused page card`);
    assert.equal(await js(`document.activeElement.innerText.trim()`), "Open", `${name}: the first row has the focus`);
    await press("End");
    assert.equal(await js(`document.activeElement.innerText.trim()`), "Move to Recently deleted");
    await press("r");
    assert.equal(await js(`document.activeElement.innerText.trim()`), "Rename", "a letter finds its row");
    await press("Escape");
    assert(await js(`document.activeElement === document.querySelector('${card} [data-cell]') && !document.querySelector(":popover-open[role=menu]")`), `${name}: Escape closes and gives the focus back`);
  }

  // A command from the menu does what it does elsewhere, and Undo takes it back.
  await right(card);
  await pick("Move to Recently deleted");
  assert(!(await js(`!!document.querySelector('${card}')`)), "the page left the list");
  assert((await ask("deleted_pages")).pages.some((item) => item.id === page), "it is in Recently deleted");
  await press("z", 2, "KeyZ");
  await sleep(900);
  assert(await js(`!!document.querySelector('${card}')`), "Undo brings it back");

  await right(card);
  await pick("Move to Recently deleted");
  await go("/trash");
  assert.deepEqual(await right(`main li[data-page="${page}"]`), ["Restore", "Delete permanently"], "a row of the trash");
  await pick("Delete permanently");
  assert(await js(`!!document.querySelector("dialog[open]")`), "with its question, as the button");
  await press("Escape");
  await sleep(300);
  await right(`main li[data-page="${page}"]`);
  await pick("Restore");
  assert(!(await ask("deleted_pages")).pages.some((item) => item.id === page), "put back");

  await go("/");
  const lesson = "main .rest [data-lesson]";
  assert.deepEqual(await right(lesson), ["Open notes", "Add homework", "Change time or room", "Cancel this lesson", "Mark me absent"], "a lesson of today");
  assert.equal(await js(`${open}.at(-1).getAttribute("aria-disabled")`), "true", "not begun yet: disabled, with its reason");
  await snap("lesson");
  await pick("Change time or room");
  assert(await js(`!!document.querySelector("dialog[open]")`), "the same form as in the panel");
  await press("Escape");
  await sleep(300);
  await go("/timetable");
  assert.equal((await right("main [data-lesson]"))[0], "Open notes", "a cell of the timetable");
  await press("Escape");
  assert.deepEqual(await right("main .free"), ["Add lesson"], "a free cell");
  await press("Escape");

  // A menu that is still being asked for does not open over the next view.
  await go("/");
  await js(`document.querySelector("${lesson}").dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2 })); document.querySelector('nav a[href="/tasks"]').click()`);
  await sleep(900);
  assert.equal(await js(`document.querySelectorAll("[role=menu]:popover-open").length`), 0, "no lesson's menu over the tasks");

  // The tick box of a to-do in a note has the editor's menu, not the web view's.
  const node = (type, attrs, ...content) => ({ type, attrs, ...(content.length && { content }) });
  const doc = node("doc", {}, node("taskList", {}, node("taskItem", {}, node("paragraph", {}, { type: "text", text: "learn" }))));
  const todo = await makeNote(js, "To do", update("json", JSON.stringify(doc)));
  await go(`/page/${todo}`);
  // Its panel stands in a popover of its own, not in one that is a menu.
  await right(".ProseMirror ul[data-type=taskList] input");
  assert(await js(`!!document.querySelector("[data-panel][role=menu]")?.textContent.includes("Turn into")`), "the tick box has the editor's menu");
  await press("Escape");

  await go("/tasks");
  const taskRows = await right("main [data-task]");
  assert.deepEqual([taskRows[0], taskRows.at(-1), taskRows.includes("Edit task"), taskRows.includes("Set priority")], ["Mark done", "Delete", true, true], `a task: ${taskRows}`);
  await snap("task");
  await js(`${open}.find((item) => item.innerText.trim() === "Set priority").focus()`);
  await press("ArrowRight");
  assert.deepEqual(await rows(), ["Set priority", "Low", "Normal", "High", "Urgent"]);
  await press("ArrowLeft");
  assert.deepEqual(await rows(), taskRows);
  await press("Escape");
  // The web view's own spell-check is off in every field: its suggestions are never shown.
  const checkedFields = `[...document.querySelectorAll("dialog[open] :is(input, textarea)")].map((field) => field.spellcheck)`;
  await right("main [data-task]");
  await pick("Edit task");
  const fields = await js(checkedFields);
  assert(!fields.includes(true) && (await js(`!!document.querySelector("dialog[open] textarea")`)), `the fields of a task, its notes among them: ${fields}`);
  await press("Escape");
  assert.deepEqual(await right("main h1"), ["New task", "Homework", "Assignment", "To-do"], "the empty area of the tasks");
  await press("Escape");
  await go("/exams");
  assert.equal((await right("main [data-next] .about h2"))[0], "Open exam", "an exam");
  await press("Escape");

  await go(`/page/${page}`);
  // The page's "…" menu is made from the same list.
  await js(`document.querySelector("header [data-menu]").click()`);
  await sleep(300);
  await pick("Export as…");
  assert.deepEqual((await rows()).sort(), ["Export as…", "Markdown", "PDF", "Plain text", "Web page", "Word"], "its formats");
  await press("Escape");
  const onSheet = await right("main .chips", { atTop: true });
  assert(onSheet.includes("Export as…") && onSheet.at(-1) === "Move to Recently deleted", `the open page: ${onSheet}`);
  await press("Escape");
  assert.equal(await js(`document.querySelector("main h1 textarea").dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2 }))`), true, "the title keeps the edit menu");
  console.log("ok menus");
}
withApp(at("in-lesson"), menus, true);

// What Rust lets through of the web view's own menu (SECURITY §4.2). The menu is a window of the system that no page sees,
// so its rows are read from Rust's word in stderr; in a test copy it does not open.
withApp(at("in-lesson"), async ({ js, size, send, sleep, visit, press, port, stderr }) => {
  await size(1280, 800);
  /** The real right button, in this page or, with `frame`, in that of a frame: for each menu asked for its target, the rows that stay, and all there were. */
  const right = async ([x, y], frame) => {
    const from = stderr().length;
    const calls = [["mouseMoved", {}], ["mousePressed", { button: "right", buttons: 2, clickCount: 1 }], ["mouseReleased", { button: "right", clickCount: 1 }]].map(([type, more]) => ["Input.dispatchMouseEvent", { type, x, y, ...more }]);
    if (frame) {
      // The pointer comes onto the frame first, as a real one: a site that gets the focus without that is closed (EDITOR §2.4).
      const [left, top] = await js(`(() => { const { left, top } = document.querySelector("iframe").getBoundingClientRect(); return [left, top]; })()`);
      for (const [dx, dy] of [[x, -8], [x, y], [x + 2, y]]) await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: left + dx, y: top + dy });
      await sleep(300);
      await within(await frame(), calls);
    }
    if (!frame) for (const call of calls) await send(...call);
    await sleep(1000);
    return [...stderr().slice(from).matchAll(/^menu: (\w+) (\[.*\]) of (\[.*\])\r?$/gm)].map(([, target, ...lists]) => [target, ...lists.map((list) => JSON.parse(list.replace(/Some\(("[^"]*")\)/g, "$1").replaceAll("None", '"-"')))]);
  };
  const decided = (menus) => menus.map(([target, kept]) => [target, kept]);
  const middle = (selector) => js(`(() => { const { left, top, height } = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return [left + 40, top + height / 2]; })()`);
  const doc = { type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: "Svetlo" }] }, { type: "embedBlock", attrs: { url: "https://lab.example/lab", view: "frame", title: "Lab" } }] };
  const page = await makeNote(js, "Lab", update("json", JSON.stringify(doc)));
  /** Asked for each time: its address changes, and for a moment there is none. */
  const frame = async () => {
    let list;
    for (let i = 0; i < 50; i++) {
      list = await fetch(`http://127.0.0.1:${port}/json`).then((answer) => answer.json());
      const found = list.find(({ type, url }) => type === "iframe" && url.includes("lab.example"));
      if (found) return found.webSocketDebuggerUrl;
      await sleep(100);
    }
    assert.fail(`no website: ${JSON.stringify(list.map(({ type, url }) => [type, url]))}, ${await js(`location.pathname + " " + document.querySelectorAll("iframe").length`)}, ${JSON.stringify(site.asked.map(({ address }) => address))}`);
  };
  const open = async () => {
    await visit(`/page/${page}`);
    await frame();
    await sleep(2000);
  };

  // The website: nothing of the browser, and Copy alone for words that are selected.
  const inFrame = async (expression) => (await within(await frame(), [["Runtime.evaluate", { expression, returnByValue: true }]]))[0].result.value;
  const place = (selector) => inFrame(`(() => { const { left, top, height } = document.querySelector("${selector}").getBoundingClientRect(); return [left + 20, top + height / 2]; })()`);
  await open();
  const plain = await right(await place("h1"), frame);
  assert.deepEqual(decided(plain), [["Other", []]], "a website");
  assert(plain[0][2].length, "where the web view had rows");
  await open();
  await inFrame(`getSelection().selectAllChildren(document.querySelector("h1"))`);
  const words = await right(await place("h1"), frame);
  assert.deepEqual(decided(words), [["WordsInFrame", ["copy"]]], "selected words of a website");
  await open();
  const fieldThere = await right(await place("#first"), frame);
  assert.deepEqual(decided(fieldThere), [["Other", []]], "a field of a website");

  // The app's own page: where the house menu opens, the web view does not even ask.
  assert.deepEqual(await right(await middle("nav [role=treeitem]")), [], "a subject in the sidebar");
  await press("Escape");
  // Should the page's handler ever miss one, Rust still shows nothing.
  await js(`addEventListener("contextmenu", (event) => event.stopImmediatePropagation(), { capture: true, once: true })`);
  const missed = await right(await middle("nav [role=treeitem]"));
  assert.deepEqual(decided(missed), [["Other", []]], "plain text of the app");

  // A field for words: edit commands. The web view's spelling, switched on here to see its rows, is taken out.
  await js(`(() => { const title = document.querySelector("main h1 textarea"); title.spellcheck = true; title.focus(); title.select(); })()`);
  for (const letter of "wrold helllo ") await send("Input.dispatchKeyEvent", { type: "char", text: letter });
  await sleep(1500);
  const field = await right(await middle("main h1 textarea"));
  assert.equal(field.length, 1, "the title asks once");
  const [[target, kept, all]] = field;
  assert.equal(target, "Field");
  assert(all.includes("spellcheck"), `the web view offers spelling, or this shows nothing: ${all}`);
  // On a misspelt word the web view offers fewer edit rows (no undo, redo or select all): what stays is what it offered and the rule allows.
  const allowed = ["undo", "redo", "cut", "copy", "paste", "pasteAndMatchStyle", "selectAll"];
  assert.deepEqual(kept.filter((row) => row !== "-"), all.filter((row) => allowed.includes(row)), `the title: ${all}`);
  for (const row of ["cut", "copy", "paste"]) assert(kept.includes(row), `${row} stays: ${kept}`);
  assert(!/^-|-,-|-$/.test(kept.join()), "no separator without a row on both sides");
  console.log("ok webview-menu");
}, true);
withApp(at("in-lesson"), hostileMenu, true);

/** `node tests/render-check.mjs media`: only the checks of that function, in their own start. `-media,recovery`: all but those (`recovery`: the last block). */
const only = process.argv[2];
const skipped = only?.startsWith("-") ? only.slice(1).split(",") : [];
const isWanted = (runs) => !only || (skipped.length ? !runs.some((run) => skipped.includes(run.name)) : runs.some((run) => run.name === only));
// ONLY=pages runs the checks that print "ok pages", and no others.
for (const [key, runs] of checks) {
  if (!isWanted(runs) || (process.env.ONLY && !runs.some((run) => run.toString().includes(`ok ${process.env.ONLY}`)))) continue;
  await startApp(JSON.parse(key)[0], runs);
}
if (process.env.ONLY) process.exit(process.exitCode);

/** Into the tray and back, and an undo that fails. */
async function trayAndUndo({ js, click, press, sleep }) {
  await js(`(() => {
    const real = window.fetch;
    window.asked = [];
    window.fetch = (input, init) => {
      const url = String(input.url ?? input);
      asked.push(url.split("/").at(-1));
      return window.failing && url.endsWith(failing) ? Promise.resolve(new Response('{"code":"storageUnavailable","message":"-"}', { headers: { "Tauri-Response": "error", "Content-Type": "application/json" } })) : real(input, init);
    };
  })()`);
  const asked = () => js("asked.splice(0)");
  await click(nav("/tasks"));
  await sleep(2500);
  // Hidden, it asks for nothing; back, it asks at once and says what the first close should have said.
  await js(`dispatchEvent(new Event("app-hidden"))`);
  await sleep(300);
  await asked();
  await sleep(6000);
  assert.deepEqual(await asked(), [], "it rests in the tray");
  await js(`dispatchEvent(new CustomEvent("app-shown", { detail: "Tabula keeps running." }))`);
  await sleep(200);
  assert((await asked()).includes("today"), "it asks when it is back");
  assert.equal(await js(`document.querySelector(".toast .text").textContent`), "Tabula keeps running.");
  // An undo that fails may be done in part: everything is asked again.
  await click("main input[type=checkbox]");
  await sleep(1500);
  await js(`window.failing = "undo"`);
  await asked();
  await press("z", 2, "KeyZ");
  const after = await asked();
  assert(after.includes("undo") && after.lastIndexOf("tasks") > after.indexOf("undo"), `asked after a failed undo: ${after}`);
}

// The data cannot be opened, and then it can; midnight; into the tray and back; a write that fails.
if (!only || (skipped.length && !skipped.includes("recovery"))) {
  const blocked = join(tmpdir(), `tabula-blocked-${process.pid}`);
  const webview = join(tmpdir(), `tabula-recovered-${process.pid}`);
  writeFileSync(blocked, ""); // a file where the folder of the data should be
  const env = { TABULA_FIXTURE: "secondary", TABULA_NOW: "1791928745000", TABULA_NOW_RUNS: "1", TABULA_TZ: "Europe/Bratislava", TABULA_WEBVIEW_DIR: webview, TMP: blocked, TEMP: blocked }; // 23:59:05
  const early = async ({ js, sleep }) => {
    const until = async (what) => {
      for (let i = 0; !(await js(what).catch(() => false)) && i < 80; i++) await sleep(100);
      assert(await js(what), what);
    };
    await until(`document.querySelectorAll("#launch button").length === 2`);
    await js(`localStorage.setItem("locale", "en"); window.old = true; document.querySelector("#launch button").click()`);
    await until(`!window.old && document.querySelectorAll("#launch button").length === 2`);
    assert.deepEqual(await js(`[document.querySelector("#launch .told").textContent, document.querySelector("#launch .mark").getAttribute("role"), [...document.querySelectorAll("#launch button")].map((b) => b.textContent).join()]`), ["Your data could not be opened.Check that the disk is connected and has free space, then try again.", null, "Try again,Quit Tabula"], "still in the way");
    rmSync(blocked);
    await js(`document.querySelector("#launch button").click()`);
    await sleep(700); // the old page is still there for a moment
  };
  await startApp(env, [async ({ js, size, click, press, sleep }) => {
    await size(1440, 900);
    const day = () => js(`window.__TAURI_INTERNALS__.invoke("today").then((today) => today.date)`);
    assert.equal(await day(), "2026-10-13", "before midnight");
    await click(nav("/tasks"));
    await click(nav("/"));
    for (let i = 0; (await day()) === "2026-10-13" && i < 700; i++) await sleep(100);
    await sleep(300);
    const seen = await js(`(async () => {
      const title = document.title;
      document.querySelector('nav a[href="/tasks"]').click();
      do await new Promise((done) => requestAnimationFrame(done)); while (document.title === title);
      const first = document.querySelector("main").innerText;
      await new Promise((done) => setTimeout(done, 700));
      return [first, document.querySelector("main").innerText];
    })()`);
    // Empty for a moment until all is loaded ahead again, but never yesterday's groups.
    assert(seen[1].includes("Overdue") && (seen[0] === seen[1] || !/Overdue|Today/.test(seen[0])), `after midnight no answer of yesterday is shown: ${seen[0]}`);
    await trayAndUndo({ js, click, press, sleep });
    console.log("ok recovery");
  }], early);
  rmSync(blocked, { recursive: true, force: true });
  await rm(webview, { recursive: true, force: true, maxRetries: 30, retryDelay: 200 }); // not rmSync: see scripts/test-copy.mjs
}
site.close();
