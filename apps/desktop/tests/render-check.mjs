// Drives the real debug app (embedded frontend, release CSP) through the WebView2 debug protocol: renders every view
// at the five scripted instants, fails on script or CSP errors, and saves screenshots to .work/w6-shots.
// Windows only. First: pnpm tauri build --debug --no-bundle. Then: node tests/render-check.mjs
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = join(import.meta.dirname, "../../..");
const shots = join(root, ".work/w6-shots");
const port = 9333;
const { instants } = JSON.parse(readFileSync(join(root, "tests/fixtures/scenarios.json"), "utf8")).today;
const states = { "before-school": "beforeSchool", "in-lesson": "inLesson", break: "break", "after-school": "afterSchool", holiday: "holiday" };
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
mkdirSync(shots, { recursive: true });

async function withApp(env, run) {
  const app = spawn(join(root, "target/debug/tabula-desktop.exe"), [], {
    env: { ...process.env, ...env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` },
    stdio: "ignore",
  });
  let socket;
  try {
    let target;
    for (let i = 0; !target && i < 60; i++) {
      await sleep(250);
      target = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json()).then((list) => list.find((t) => t.type === "page"), () => undefined);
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
      else if (message.method === "Log.entryAdded" && message.params.entry.level === "error") problems.push(message.params.entry.text);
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
    for (let i = 0; !(await js(`!!document.querySelector("nav a")`)) && i < 40; i++) await sleep(250);
    const size = async (width, height) => {
      await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
      await sleep(250);
    };
    const click = async (selector) => {
      await js(`document.querySelector(${JSON.stringify(selector)}).click()`);
      await sleep(350);
    };
    const button = async (text) => {
      await js(`[...document.querySelectorAll("main button")].find((b) => b.textContent.trim() === ${JSON.stringify(text)}).click()`);
      await sleep(350);
    };
    const shot = async (name) => {
      const { data } = await send("Page.captureScreenshot", { format: "png" });
      writeFileSync(join(shots, `${name}.png`), Buffer.from(data, "base64"));
      assert.equal(await js(`document.querySelector("main [role=alert]")?.textContent ?? ""`), "", `${name} shows an error`);
      const overflow = await js(`document.documentElement.scrollWidth - innerWidth`);
      if (overflow > 0) problems.push(`${name}: the page scrolls sideways by ${overflow}px`);
    };
    const start = async (locale) => {
      await js(`localStorage.clear(); localStorage.setItem("locale", "${locale}"); location.replace("/")`);
      await sleep(900);
    };
    await start("en");
    await size(1024, 640);
    await run({ js, size, click, button, shot, start, send, sleep });
    // Two refusals by the CSP are SvelteKit, and harmless: the inline style of its screen-reader announcer (app.css does
    // that job) and its "new version?" request when the window regains focus.
    const known = ["sha256-S8qMpvofolR8Mpjy4kQvEm7m1q8clzU4dfDH0AmvZjo=", "_app/version.json"];
    assert.deepEqual(problems.filter((text) => !known.some((part) => text.includes(part))), []);
    await js(`localStorage.clear()`);
  } finally {
    socket?.close();
    app.kill();
    await new Promise((done) => (app.exitCode === null ? app.once("exit", done) : done()));
    if (env.TABULA_FIXTURE) rmSync(join(tmpdir(), `tabula-fixture-${app.pid}`), { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
    await sleep(500);
  }
}

const at = (name, fixture = "secondary") => ({
  TABULA_FIXTURE: fixture,
  TABULA_NOW: String(instants.find((i) => i.name === name).epochMillis),
  TABULA_TZ: "Europe/Bratislava",
});
const nav = (path) => `nav a[href$="${path}"]`;

// All thirteen languages: no sideways scrolling, no cut control labels, no clipped lines in the grid.
await withApp(at("in-lesson"), async ({ js, size, click, shot, start, sleep }) => {
  const clipped = () =>
    js(`[
      ...[...document.querySelectorAll("nav a, main h1, main h2, main th, main th > *, main button:not(.lesson), main label")]
        .filter((e) => e.clientWidth > 0 && !e.closest(".hidden") && e.scrollWidth > e.clientWidth + 1),
      ...[...document.querySelectorAll(".lesson, .lesson > span")].filter((e) => e.clientHeight > 0 && e.scrollHeight > e.clientHeight + 1),
    ].map((e) => e.textContent.trim())`);
  const locales = await js(`[...document.querySelectorAll("nav option")].map((o) => o.value)`);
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
      for (const [path, view] of [["/", "today"], ["/timetable", "grid"], ["/tasks", "tasks"], ["/exams", "exams"]]) {
        await click(nav(path));
        await sleep(100);
        const name = `${view}-${locale}-${width}`;
        const wanted = width === 1024 ? shown.includes(locale) && (view === "today" || view === "grid") : name === "grid-hu-560";
        if (wanted) await shot(name);
        const cut = await clipped();
        const overflow = await js(`document.documentElement.scrollWidth - innerWidth`);
        if (cut.length || overflow > 0) failures.push(`${name}: overflow ${overflow}, clipped ${[...new Set(cut)].join(" | ")}`);
      }
    }
  }
  assert.deepEqual(failures, []);
  console.log("ok languages");
});

// Every view at every instant.
for (const { name } of instants) {
  await withApp(at(name), async ({ js, click, shot, button }) => {
    assert.equal(await js(`document.querySelector(".hero").dataset.state`), states[name], name);
    await shot(`today-${name}`);
    await click(nav("/timetable"));
    assert((await js(`document.querySelectorAll("table.grid .lesson").length`)) > 0 || name === "holiday", "grid");
    assert.equal(await js(`document.querySelectorAll(".lesson.current").length`), name === "in-lesson" ? 1 : 0);
    await shot(`grid-${name}`);
    for (const view of ["Week", "Day", "Tiles", "List"]) await button(view);
    await click(nav("/tasks"));
    assert((await js(`document.querySelectorAll("main .row").length`)) > 0, "tasks");
    await click(nav("/exams"));
    await button("History");
    await button("Grades");
    assert((await js(`document.querySelectorAll("main section").length`)) > 0, "grades");
    console.log(`ok ${name}`);
  });
}

// Orientations, the other views, keyboard, narrow windows, dark mode and Slovak, in a lesson.
await withApp(at("in-lesson"), async ({ js, size, click, button, shot, start, send, sleep }) => {
  const scheme = (value) => send("Emulation.setEmulatedMedia", { features: value ? [{ name: "prefers-color-scheme", value }] : [] });
  await scheme("light");
  await shot("light-today");
  await click(nav("/timetable"));
  await shot("light-grid");
  await button("⇅ Periods in rows");
  await shot("grid-periods-as-rows");
  await button("⇅ Periods in rows");
  await js(`document.querySelector("table.grid .lesson.current").focus()`);
  const label = () => js(`document.activeElement.getAttribute("aria-label")`);
  const before = await label();
  for (const key of ["ArrowRight", "ArrowDown", "ArrowUp", "ArrowLeft"]) {
    await send("Input.dispatchKeyEvent", { type: "keyDown", key, code: key });
    await send("Input.dispatchKeyEvent", { type: "keyUp", key, code: key });
    if (key === "ArrowRight") assert.notEqual(await label(), before, "arrow right moves");
  }
  assert.equal(await label(), before, "arrows return");
  assert.equal(await js(`document.querySelectorAll('.timetable [data-cell][tabindex="0"]').length`), 1, "one tab stop");
  await send("Input.dispatchKeyEvent", { type: "keyDown", key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, text: "\r" });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key: "Enter", code: "Enter", windowsVirtualKeyCode: 13 });
  await sleep(400);
  assert.equal(await js(`!!document.querySelector("dialog[open]")`), true, "Enter shows the detail");
  await shot("lesson-detail");
  await click("dialog[open] button");
  await button("Week");
  await shot("week");
  await js(`document.documentElement.style.fontSize = "28px"`);
  await sleep(300);
  assert.equal(await js(`[...document.querySelectorAll(".week .lesson")].filter((l) => l.scrollHeight > l.clientHeight + 1).length`), 0, "lines clipped at double size");
  await shot("week-double-font");
  await js(`document.documentElement.style.fontSize = ""`);
  assert.equal(await js(`document.title`), "Timetable – Tabula");
  await js(`for (let i = 0; i < 3; i++) document.querySelector('[aria-label="Next Week"]').click()`);
  await sleep(500);
  assert.match(await js(`document.querySelector(".bar [aria-live]").textContent`), /2 Nov/, "three quick clicks, three weeks");
  await button("Today");
  await button("Day");
  await shot("day");
  await button("Tiles");
  await shot("tiles");
  await button("Grid");
  await button("›");
  await shot("grid-next-week");
  await button("Today");
  await size(800, 600);
  await shot("grid-800x600");
  await size(560, 800);
  assert.equal(await js(`!!document.querySelector("table.grid")`), false, "list below 600");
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
  await click('main input[type="checkbox"]');
  await shot("tasks");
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

await withApp(at("in-lesson", "university"), async ({ click, shot }) => {
  await click(nav("/timetable"));
  await shot("university-grid");
  await click(nav("/absences"));
  await shot("university-absences");
  await click(nav("/exams"));
  await shot("university-exams");
  console.log("ok university");
});

// Synthetic cases no fixture holds: the app's own answers, rewritten on the way in.
await withApp(at("in-lesson"), async ({ js, size, click, button, shot, start, send, sleep }) => {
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
  const press = async (key) => {
    await send("Input.dispatchKeyEvent", { type: "keyDown", key, code: key });
    await send("Input.dispatchKeyEvent", { type: "keyUp", key, code: key });
  };
  await fake();
  // Three more lessons on Monday in the slot of the first one.
  await js(`window.__fake.timetable_week = (answer) => {
    const day = answer.week.days[0];
    const first = day.lessons[0];
    day.lessons.push(...[1, 2, 3].map((n) => ({ ...first, id: first.id + "-" + n, subject: day.lessons[n].subject })));
    return [answer];
  }`);
  await click(nav("/timetable"));
  const crowd = `[...document.querySelectorAll(".stack")].find((s) => s.children.length === 4)`;
  for (const name of ["overlap-days-as-rows", "overlap-periods-as-rows"]) {
    assert.equal(await js(`${crowd}?.children.length`), 4, `${name}: all four drawn`);
    await js(`${crowd}.children[0].focus()`);
    const reached = [];
    for (let i = 0; i < 4; i++) {
      reached.push(await js(`[...${crowd}.children].indexOf(document.activeElement)`));
      if (i < 3) await press("ArrowDown");
    }
    assert.deepEqual(reached, [0, 1, 2, 3], `${name}: arrows`);
    await js(`${crowd}.children[3].click()`);
    await sleep(300);
    assert.equal(await js(`!!document.querySelector("dialog[open]")`), true, `${name}: pointer`);
    await click("dialog[open] button");
    await shot(name);
    await button("⇅ Periods in rows");
  }
  await js(`delete window.__fake.timetable_week`);
  await click(nav("/"));
  await click(nav("/timetable"));

  // Narrow columns: no subject code is cut or under its badge.
  for (const width of [600, 700, 760]) {
    await size(width, 640);
    const hidden = await js(`[...document.querySelectorAll("table.grid .lesson")].filter((lesson) => {
      const code = lesson.querySelector("b").getBoundingClientRect();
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
  assert.equal(await js(`document.querySelector("main [role=alert]").textContent.trim()`), "⚠ Údaje sa nedajú otvoriť");
  const { data } = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(shots, "sk-error.png"), Buffer.from(data, "base64"));
  console.log("ok synthetic");
});

await withApp({ ...at("in-lesson", "elementary") }, async ({ shot, click }) => {
  await click(nav("/timetable"));
  await shot("elementary-grid");
  console.log("ok elementary");
});

await withApp({ TABULA_FIXTURE: "empty" }, async ({ shot, click }) => {
  await shot("empty-today");
  for (const path of ["/timetable", "/tasks", "/exams"]) {
    await click(nav(path));
    await shot(`empty-${path.slice(1)}`);
  }
  console.log("ok empty");
});
