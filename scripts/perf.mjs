// SPDX-License-Identifier: AGPL-3.0-only
// Measures the release app with the sample data. Windows only; method and results: docs/PERFORMANCE.md.
//   node scripts/perf.mjs                build, then measure everything (about 20 minutes; leave the PC alone)
//   node scripts/perf.mjs --skip-build   measure what is built
//   node scripts/perf.mjs --only=start,idle,blank,views
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const work = join(root, ".work/perf");
const shipped = join(root, "target/release/tabula-desktop.exe");
const measured = join(root, "target/perf/release/tabula-desktop.exe");
const RUNS = 5;
const port = 9334;
const only = process.argv.find((a) => a.startsWith("--only="))?.slice(7).split(",") ?? ["start", "idle", "blank", "views"];
const { instants } = JSON.parse(readFileSync(join(root, "tests/fixtures/scenarios.json"), "utf8")).today;
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const ps = (command) => execFileSync("powershell.exe", ["-NoProfile", "-Command", command], { encoding: "utf8", maxBuffer: 1 << 26, windowsHide: true });
const psJson = (command) => [JSON.parse(ps(`${command} | ConvertTo-Json -Compress`) || "[]")].flat();

if (!process.argv.includes("--skip-build")) {
  const build = (args, env) =>
    execFileSync(`pnpm tauri build --no-bundle ${args}`, {
      cwd: join(root, "apps/desktop"),
      env: { ...process.env, ...env },
      shell: true,
      windowsHide: true,
      stdio: "inherit",
    });
  build("", {});
  // Its own target folder: the build with the switches never lies where a bundle is made from.
  build("--features dev-switches", { CARGO_TARGET_DIR: join(root, "target/perf") });
}

const running = () => psJson("@(Get-Process tabula-desktop -ErrorAction SilentlyContinue | Select-Object Id)");

/** The app and every process below it. WebView2's are all children or grandchildren of the app that started them. */
function tree(pid) {
  const all = psJson(
    `Get-CimInstance Win32_Process -Filter "Name='tabula-desktop.exe' or Name='msedgewebview2.exe'" | Select-Object ProcessId,ParentProcessId,KernelModeTime,UserModeTime,CommandLine`,
  );
  const ids = new Set([pid]);
  for (let size = 0; size !== ids.size; ) {
    size = ids.size;
    for (const p of all) if (ids.has(p.ParentProcessId)) ids.add(p.ProcessId);
  }
  return all
    .filter((p) => ids.has(p.ProcessId))
    .map((p) => ({
      pid: p.ProcessId,
      kind: p.ProcessId === pid ? "app" : (/--type=([\w-]+)/.exec(p.CommandLine)?.[1] ?? "browser"),
      cpuMs: (Number(p.KernelModeTime) + Number(p.UserModeTime)) / 1e4,
    }));
}

const MB = 1 / (1024 * 1024);
// Not the WMI performance classes: they are missing on some PCs. A private working set is the pages of the working set
// that are not shared (QueryWorkingSet, bit 8).
const counter = `
Add-Type -TypeDefinition @'
using System; using System.Diagnostics; using System.Runtime.InteropServices;
public static class Ws {
  [DllImport("psapi.dll", SetLastError=true)] static extern bool QueryWorkingSet(IntPtr process, IntPtr buffer, int size);
  public static long Private(int pid) {
    using (var p = Process.GetProcessById(pid)) {
      for (int room = 1 << 16; ; room *= 2) {
        int size = (room + 1) * IntPtr.Size;
        IntPtr buffer = Marshal.AllocHGlobal(size);
        try {
          if (!QueryWorkingSet(p.Handle, buffer, size)) {
            if (Marshal.GetLastWin32Error() == 24) continue;
            throw new System.ComponentModel.Win32Exception();
          }
          long count = Marshal.ReadIntPtr(buffer).ToInt64(), pages = 0;
          for (long i = 1; i <= count; i++)
            if ((Marshal.ReadIntPtr(buffer, (int)(i * IntPtr.Size)).ToInt64() & 0x100) == 0) pages++;
          return pages * Environment.SystemPageSize;
        } finally { Marshal.FreeHGlobal(buffer); }
      }
    }
  }
}
'@
`;
function memory(pid) {
  const processes = tree(pid);
  const script = `${counter}
@(${processes.map((p) => p.pid).join(",")}) | ForEach-Object { $p = Get-Process -Id $_
  [pscustomobject]@{ id = $_; privateBytes = $p.PrivateMemorySize64; workingSet = $p.WorkingSet64; privateWorkingSet = [Ws]::Private($_) } } | ConvertTo-Json -Compress`;
  const encoded = Buffer.from(script, "utf16le").toString("base64");
  const output = execFileSync("powershell.exe", ["-NoProfile", "-EncodedCommand", encoded], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"], windowsHide: true });
  const counters = [JSON.parse(output)].flat();
  assert.equal(counters.length, processes.length, "a process left while it was measured");
  const sum = (key, list = counters) => list.reduce((total, c) => total + c[key] * MB, 0);
  return {
    processes: processes.length,
    privateWorkingSetMB: sum("privateWorkingSet"),
    privateBytesMB: sum("privateBytes"),
    workingSetMB: sum("workingSet"),
    appPrivateWorkingSetMB: sum("privateWorkingSet", counters.filter((c) => c.id === pid)),
  };
}

const env = (webview) => ({
  ...process.env,
  TABULA_WINDOW_AT: process.env.TABULA_WINDOW_AT || "second",
  TABULA_FIXTURE: "secondary",
  TABULA_NOW: String(instants.find((i) => i.name === "in-lesson").epochMillis),
  TABULA_NOW_RUNS: "1",
  TABULA_TZ: "Europe/Bratislava",
  TABULA_PERF: "1",
  TABULA_WEBVIEW_DIR: webview,
});

async function withApp(webview, run, extra = {}) {
  assert.equal(running().length, 0, "close every Tabula Desktop first: a second start is handed to the first one");
  const started = Date.now();
  // Not `windowsHide`: it would also ask for a hidden app window.
  const app = spawn(measured, [], { env: { ...env(webview), ...extra }, stdio: ["ignore", "ignore", "pipe"] });
  let log = "";
  app.stderr.on("data", (data) => (log += data));
  const first = async () => {
    for (let i = 0; i < 600; i++) {
      const at = /perf: first-today (\d+)/.exec(log);
      if (at) return Number(at[1]) - started;
      await sleep(50);
    }
    throw new Error(`no answer from today: ${log}`);
  };
  try {
    return await run({ pid: app.pid, first, started });
  } finally {
    const processes = app.exitCode === null ? tree(app.pid) : [];
    // Close the window as a user does, so that the web view writes its data; then nothing may be left.
    ps(`(Get-Process -Id ${app.pid} -ErrorAction SilentlyContinue).CloseMainWindow()`);
    for (let i = 0; app.exitCode === null && i < 100; i++) await sleep(100);
    if (app.exitCode === null) app.kill();
    for (let i = 0; i < 100 && processes.some((p) => alive(p.pid)); i++) await sleep(100);
    rmSync(join(tmpdir(), `tabula-fixture-${app.pid}`), { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
}

function alive(pid) {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
}

async function debugTarget() {
  for (let i = 0; i < 100; i++) {
    const list = await fetch(`http://127.0.0.1:${port}/json`).then((r) => r.json(), () => []);
    const page = list.find((t) => t.type === "page");
    if (page) return page;
    await sleep(100);
  }
  throw new Error("no debug target");
}

async function connect() {
  const socket = new WebSocket((await debugTarget()).webSocketDebuggerUrl);
  await new Promise((done, fail) => ((socket.onopen = done), (socket.onerror = fail)));
  let id = 0;
  const waiting = new Map();
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    waiting.get(message.id)?.(message);
  };
  const send = (method, params) =>
    new Promise((done, fail) => {
      waiting.set(++id, (m) => (m.error ? fail(new Error(m.error.message)) : done(m.result)));
      socket.send(JSON.stringify({ id, method, params }));
    });
  const js = async (expression) => {
    const result = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    assert(!result.exceptionDetails, result.exceptionDetails?.exception?.description);
    return result.result.value;
  };
  return { js, send, close: () => socket.close() };
}
const debugging = { WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` };

const folder = (name) => {
  const path = join(work, name);
  rmSync(path, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  return path;
};
mkdirSync(work, { recursive: true });
const raw = {};
const note = (name, value) => {
  (raw[name] ??= []).push(value);
  console.log(name, typeof value === "object" ? JSON.stringify(value, (_, v) => (typeof v === "number" ? Math.round(v * 100) / 100 : v)) : value);
};

if (only.includes("start")) {
  for (let i = 0; i < RUNS; i++) {
    await withApp(folder(`cold-${i}`), async ({ first }) => note("startNewWebViewDataMs", await first()));
  }
  const reused = folder("warm");
  await withApp(reused, async ({ first }) => (await first(), await sleep(5000)));
  for (let i = 0; i < RUNS; i++) {
    await withApp(reused, async ({ first }) => note("startExistingWebViewDataMs", await first()));
  }
}

// Until the Today card is on screen: two animation frames after it appears, asked from outside, so the interface stays
// as it is. The debug port this needs makes the figure a little higher.
if (only.includes("start")) {
  for (let i = 0; i < RUNS; i++) {
    await withApp(
      folder(`drawn-${i}`),
      async ({ started }) => {
        for (let n = 0; n < 100; n++) {
          try {
            const page = await connect();
            const seen = await page.js(`new Promise((done) => {
              const already = !!document.querySelector(".hero");
              const painted = () => requestAnimationFrame(() => requestAnimationFrame(() => done({ already, at: Date.now() })));
              if (already) return painted();
              new MutationObserver((_, o) => document.querySelector(".hero") && (o.disconnect(), painted()))
                .observe(document, { childList: true, subtree: true });
            })`);
            page.close();
            note("startDrawnMs", seen.at - started);
            note("startDrawnSeenLate", Number(seen.already));
            return;
          } catch {
            await sleep(50); // the first document is replaced by the app's
          }
        }
        throw new Error("the Today card never appeared");
      },
      debugging,
    );
  }
}

/** Memory 60 s after the start, then the CPU time of the next 60 s, per kind of process. */
async function idle(name, pid) {
  await sleep(60_000);
  note(`${name}Memory`, memory(pid));
  const before = tree(pid);
  const from = Date.now();
  await sleep(60_000);
  const after = tree(pid);
  const seconds = (Date.now() - from) / 1000;
  const percent = {};
  for (const p of after) {
    const used = p.cpuMs - (before.find((b) => b.pid === p.pid)?.cpuMs ?? 0);
    percent[p.kind] = (percent[p.kind] ?? 0) + used / (seconds * 10);
  }
  percent.total = Object.values(percent).reduce((a, b) => a + b, 0);
  note(`${name}CpuPercentOfOneCore`, percent);
}

if (only.includes("idle")) {
  for (let i = 0; i < RUNS; i++) {
    await withApp(folder(`idle-${i}`), async ({ pid, first }) => (await first(), await idle("idle", pid)));
  }
}

// The same with an empty page: what the shell, the tray and the web view cost without the interface.
if (only.includes("blank")) {
  for (let i = 0; i < 3; i++) {
    await withApp(
      folder(`blank-${i}`),
      async ({ pid, first }) => {
        await first();
        const page = await connect();
        await page.send("Page.navigate", { url: "about:blank" });
        page.close();
        await idle("blank", pid);
      },
      debugging,
    );
  }
}

if (only.includes("views")) {
  for (let i = 0; i < RUNS; i++) {
    await withApp(
      folder(`views-${i}`),
      async ({ pid, first }) => {
        await first();
        const page = await connect();
        for (let n = 0; !(await page.js(`!!document.querySelector(".hero")`)) && n < 100; n++) await sleep(100);
        await sleep(2000);
        const links = await page.js(`[...document.querySelectorAll("nav a")].map((a) => a.getAttribute("href"))`);
        const go = async (href) => {
          await page.js(`new Promise((done) => {
            document.querySelector('nav a[href=${JSON.stringify(href)}]').click();
            requestAnimationFrame(() => setTimeout(done, 100));
          })`);
          assert.equal(await page.js(`document.querySelector('nav a[aria-current="page"]').getAttribute("href")`), href);
        };
        note("beforeViewsMemory", memory(pid));
        for (const href of [...links, links[0]]) await go(href);
        await sleep(5000);
        note("allViewsMemory", { views: links.length, ...memory(pid) });
        for (let n = 1; n <= 200; n++) await go(links[n % links.length]);
        await sleep(5000);
        note("after200SwitchesMemory", memory(pid));
        for (const [name, calls] of [
          ["today", [["today", {}]]],
          ["timetableWeek", [["timetable_week", {}]]],
          ["search", ["ma", "mat", "slov", "slovencina", "ang", "test", "uloha", "zzzz"].map((query) => ["search", { query }])],
        ]) {
          const result = await page.js(`(async () => {
            const calls = ${JSON.stringify(calls)}, times = [];
            let hits = 0;
            for (let i = 0; i < 200; i++) {
              const [command, args] = calls[i % calls.length];
              const from = performance.now();
              const answer = await window.__TAURI_INTERNALS__.invoke(command, args);
              times.push(performance.now() - from);
              hits += answer.hits?.length ?? 0;
            }
            times.sort((a, b) => a - b);
            return { p50: times[99], p95: times[189], worst: times[199], hits };
          })()`);
          note(`${name}Ms`, result);
        }
        page.close();
      },
      debugging,
    );
  }
}

const stats = (values) => {
  const sorted = [...values].sort((a, b) => a - b);
  const round = (v) => Math.round(v * 100) / 100;
  return { median: round(sorted[Math.floor((sorted.length - 1) / 2)]), min: round(sorted[0]), max: round(sorted.at(-1)) };
};
console.log("\n== summary (median, min, max)");
for (const [name, values] of Object.entries(raw)) {
  if (typeof values[0] === "number") console.log(name, JSON.stringify(stats(values)));
  else for (const key of Object.keys(values[0])) console.log(`${name}.${key}`, JSON.stringify(stats(values.map((v) => v[key] ?? 0))));
}
const machine = {
  cpu: psJson("Get-CimInstance Win32_Processor | Select-Object Name,NumberOfCores,NumberOfLogicalProcessors"),
  ramGB: Math.round(Number(psJson("Get-CimInstance Win32_ComputerSystem | Select-Object TotalPhysicalMemory")[0].TotalPhysicalMemory) / 2 ** 30),
  refreshHz: psJson("Get-CimInstance Win32_VideoController | Select-Object CurrentRefreshRate").map((v) => v.CurrentRefreshRate),
  windows: psJson("Get-CimInstance Win32_OperatingSystem | Select-Object Caption,BuildNumber"),
  releaseExeBytes: statSync(shipped).size,
  measuredExeBytes: statSync(measured).size,
};
console.log("machine", JSON.stringify(machine));
writeFileSync(join(work, "raw.json"), JSON.stringify({ machine, raw }, null, 1));
