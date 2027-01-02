// The list "Timetables…" of step 3 of the school connections, by keyboard alone: two, ten and one timetable, both themes and
// languages, 600 px. Windows only, after a debug build: node apps/desktop/tests/timetables-review.mjs
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { alone, end, start } from "../../../scripts/test-copy.mjs";

const root = join(import.meta.dirname, "../../..");
const shots = join(root, ".work/timetables-review");
mkdirSync(shots, { recursive: true });
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
await alone();
const app = start(join(root, "target/debug/tabula-desktop.exe"), {
  TABULA_FIXTURE: "secondary", TABULA_NOW: String(Date.UTC(2026, 9, 13, 8, 20)), TABULA_TZ: "Europe/Bratislava",
  TABULA_CALENDAR_FILE: join(root, "tests/fixtures/school/week-and-exams.ics"),
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=9351",
}, { stdio: ["ignore", "ignore", "inherit"], windowsHide: true });
let socket;
try {
  let target;
  for (let i = 0; !target && i < 240; i++) {
    await sleep(250);
    target = await fetch("http://127.0.0.1:9351/json").then((r) => r.json()).then((l) => l.find((t) => t.type === "page" && t.url !== "about:blank"), () => undefined);
  }
  assert(target, "no debug target");
  socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((done, fail) => ((socket.onopen = done), (socket.onerror = fail)));
  let id = 0;
  const waiting = new Map(), problems = [];
  socket.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) waiting.get(m.id)(m);
    else if (m.method === "Runtime.exceptionThrown") problems.push(m.params.exceptionDetails.exception?.description);
  };
  const send = (method, params) => new Promise((done, fail) => { waiting.set(++id, (m) => (m.error ? fail(new Error(m.error.message)) : done(m.result))); socket.send(JSON.stringify({ id, method, params })); });
  const js = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    assert(!r.exceptionDetails, `${expression}: ${r.exceptionDetails?.exception?.description}`);
    return r.result.value;
  };
  await send("Runtime.enable"); await send("Accessibility.enable");
  await send("Emulation.setFocusEmulationEnabled", { enabled: true });
  const until = async (e, why) => { for (let i = 0; !(await js(e)) && i < 100; i++) await sleep(100); assert(await js(e), why ?? e); };
  const ready = `!!document.querySelector("main h1") && !document.getElementById("launch") && !document.querySelector(".entering, .app[inert]")`;
  const visit = async (path) => { await js(`location.replace("${path}")`); await sleep(400); await until(ready); await sleep(400); };
  const size = async (width, height) => { await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false }); await sleep(250); };
  const codes = { Enter: 13, Escape: 27, Tab: 9, " ": 32, ArrowUp: 38, ArrowDown: 40, Home: 36, End: 35 };
  const press = async (key, modifiers = 0) => {
    const windowsVirtualKeyCode = codes[key] ?? key.toUpperCase().charCodeAt(0), code = key === " " ? "Space" : codes[key] ? key : `Key${key.toUpperCase()}`;
    const text = key === "Enter" ? "\r" : key === " " ? " " : undefined;
    await send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", key, code, modifiers, windowsVirtualKeyCode, text });
    await send("Input.dispatchKeyEvent", { type: "keyUp", key, code, modifiers, windowsVirtualKeyCode });
    await sleep(150);
  };
  const shoot = async (name) => writeFileSync(join(shots, `${name}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  const ask = (command, args = {}) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  const active = async () => (await ask("library")).timetables.find((t) => t.isActive)?.name;
  /** The menu by keyboard, then the item whose text is `text`. */
  const menu = async (text) => {
    await js(`document.querySelector('main .views [aria-haspopup]').focus()`);
    await press("Enter"); await sleep(250);
    for (let i = 0; i < 40 && (await js(`document.activeElement.textContent.trim()`)) !== text; i++) await press("ArrowDown");
    const is = (await js(`document.activeElement.textContent.trim()`)) === text;
    return is;
  };
  const names = async () => {
    const { nodes } = await send("Accessibility.getFullAXTree");
    return nodes.filter((n) => ["radio", "radiogroup", "dialog"].includes(n.role?.value) && !n.ignored).map((n) => `${n.role.value}: ${n.name?.value}`);
  };
  const fits = () => js(`(() => { const d = document.querySelector("dialog[open]"), b = d.querySelector(".body"); return [d.scrollWidth <= d.clientWidth, b.scrollWidth <= b.clientWidth, b.scrollHeight > b.clientHeight]; })()`);
  await size(1440, 900);
  await js(`localStorage.setItem("locale", "en")`); await visit("/timetable");
  console.log("one timetable, entry offered:", await menu("Timetables…")); await press("Escape"); await sleep(200);
  const read = await ask("library");
  console.log("start", read.timetables.map((t) => [t.name, t.isActive, t.isArchived, t.isFromSchool, t.lessonCount]));
  // Import by keyboard: the new sentence.
  assert(await menu("Import a calendar file…")); await press("Enter");
  await until(`!!document.querySelector("dialog[open]")`); await sleep(300);
  console.log("preview:", await js(`document.querySelector("dialog .sum").innerText`)); await shoot("preview-en-light");
  await js(`document.documentElement.dataset.theme = "dark"`); await sleep(200); await shoot("preview-en-dark");
  await press("Enter", 2); await until(`!document.querySelector("dialog[open]")`); await sleep(600);
  const imported = await active(); console.log("active after import:", imported);
  const list = async (label, name) => {
    assert(await menu(label), `no ${label}`); await press("Enter");
    await until(`!!document.querySelector("dialog[open]")`); await sleep(300);
    console.log(name, await names(), "focus:", await js(`document.activeElement.type + " checked " + document.activeElement.checked`), "fits/scrolls", await fits());
    await shoot(name);
  };
  await list("Timetables…", "list-en-dark");
  await js(`document.documentElement.dataset.theme = "light"`); await sleep(200); await shoot("list-en-light");
  await press("ArrowUp"); await shoot("list-moved-ring");
  await press("Escape"); await sleep(300);
  console.log("Escape:", await active(), "focus after:", await js(`document.activeElement.getAttribute("aria-label") ?? document.activeElement.tagName`));
  await list("Timetables…", "again");
  await press("ArrowUp"); await press("Enter"); await until(`!document.querySelector("dialog[open]")`); await sleep(500);
  console.log("after Enter:", await active(), "toast:", await js(`document.querySelector(".toast")?.innerText`), "focus:", await js(`document.activeElement.getAttribute("aria-label") ?? document.activeElement.tagName`), "page title timetable:", await js(`document.querySelector("nav .workspace").innerText`));
  await press("z", 2); await sleep(500); console.log("after Undo:", await active());
  // Ten.
  for (let i = 0; i < 8; i++) {
    const form = { name: i === 3 ? "A very long name of a timetable that a student typed for the second specialisation at the faculty" : `Rozvrh ${i + 3}`, emoji: null, times: { kind: "free", minutes: 45 }, bellName: "Regular", like: null, schoolYear: null, school: i === 1 ? "Gymnázium" : null };
    try { const answer = await ask("create_timetable", { form }); if (i === 0) console.log("created", JSON.stringify(answer).slice(0, 200)); } catch (error) { console.log("create", error.message.slice(0, 400)); break; }
  }
  await js(`localStorage.setItem("locale", "sk")`); await visit("/timetable"); await size(600, 800);
  await js(`document.documentElement.dataset.theme = "dark"`);
  console.log("all:", (await ask("library")).timetables.length);
  await list("Rozvrhy…", "ten-sk-dark-600");
  const last = [];
  for (let i = 0; i < 11; i++) { await press("ArrowDown"); last.push(await js(`(() => { const r = document.activeElement.getBoundingClientRect(), b = document.querySelector("dialog .body").getBoundingClientRect(); return r.top >= b.top && r.bottom <= b.bottom; })()`)); }
  console.log("focused one always in view:", last.every(Boolean));
  await press("Tab"); console.log("Tab:", await js(`document.activeElement.textContent.trim()`)); await press("Tab"); console.log("Tab:", await js(`document.activeElement.textContent.trim()`));
  await js(`document.documentElement.dataset.theme = "light"`); await sleep(200); await shoot("ten-sk-light-600");
  await press("Escape"); await sleep(200);
  await menu("Importovať súbor kalendára…");
  await shoot("menu-sk-600"); await press("Escape");
  await size(600, 800);
  await js(`document.querySelector('main .views [aria-haspopup]').click()`); await sleep(250);
  await js(`[...document.querySelectorAll(":popover-open [role=menuitem]")].find((b) => b.textContent.includes("kalendára")).click()`);
  await until(`!!document.querySelector("dialog[open]")`); await sleep(300);
  console.log("sk:", await js(`document.querySelector("dialog .sum").innerText`), await fits()); await shoot("preview-sk-600");
  console.log("problems", problems);
} finally {
  socket?.close();
  await end(app);
}
process.exit(process.exitCode);
