// SPDX-License-Identifier: AGPL-3.0-only
// UPDATES.md §8, the parts of tests 9 to 13 and 15 that need an installed app. It installs, updates, breaks and removes Tabula,
// so it runs ONLY on a throw-away GitHub runner: .github/workflows/update-install.yml, started by hand. Nothing is published, the
// keys are made here and end with the runner, and the builds talk to a server on 127.0.0.1 (feature `dev-switches`).
//   node installed-update.mjs build    makes keys and three versions
//   node installed-update.mjs run      all scenarios; ends with 1 if one fails
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";

if (process.env.GITHUB_ACTIONS !== "true" || process.env.RUNNER_ENVIRONMENT !== "github-hosted" || process.platform !== "win32") {
  console.error("Only for a throw-away Windows runner of GitHub Actions: it installs and removes programs.");
  process.exit(1);
}

const app = join(import.meta.dirname, "..");
const root = join(app, "../..");
const work = join(process.env.RUNNER_TEMP, "tabula-update-test");
const local = process.env.LOCALAPPDATA;
const data = join(local, "sk.simondev.tabula.desktop");
const program = join(local, "Tabula Desktop/tabula-desktop.exe");
const [OLD, NEW, REPAIRED] = ["0.1.0", "0.1.1", "0.1.2"];
const PORT = 8765;
const host = `http://127.0.0.1:${PORT}`;
const setup = (version) => join(work, `Tabula_${version}_x64-setup.exe`);

const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
const ps = (command) => execFileSync("powershell.exe", ["-NoProfile", "-Command", command], { encoding: "utf8", windowsHide: true }).trim();
const cli = (args) => execFileSync(`pnpm exec tauri ${args}`, { cwd: app, encoding: "utf8", shell: true, stdio: ["ignore", "pipe", "inherit"], maxBuffer: 1 << 26 });
async function until(what, check, seconds) {
  const start = Date.now();
  while (Date.now() - start < seconds * 1000) {
    if (await check()) return Math.round((Date.now() - start) / 1000);
    await sleep(500);
  }
  throw new Error(`not within ${seconds} s: ${what}`);
}

// Keys and versions

const ROLES = ["main", "manifest", "spare"];
const publicKey = (role) => readFileSync(join(work, `${role}.key.pub`), "utf8").trim();
function sign(role, file, version) {
  cli(`signer sign -f "${join(work, `${role}.key`)}" -p test ${version ? `--app-version ${version} ` : ""}"${file}"`);
  return readFileSync(`${file}.sig`, "utf8").trim();
}
function build() {
  rmSync(work, { recursive: true, force: true });
  mkdirSync(work, { recursive: true });
  for (const role of ROLES) cli(`signer generate --ci -p test -w "${join(work, `${role}.key`)}"`);
  for (const version of [OLD, NEW, REPAIRED]) {
    const config = join(work, "config.json");
    writeFileSync(
      config,
      JSON.stringify({
        version,
        bundle: { windows: { allowDowngrades: false, nsis: { installMode: "currentUser" } } },
        plugins: { updater: { pubkey: publicKey("main"), requireSignedVersion: true, windows: { installMode: "basicUi" }, endpoints: ["https://example.invalid/"] } },
      }),
    );
    cli(`build --bundles nsis --features dev-switches --config "${config}"`);
    const folder = join(root, "target/release/bundle/nsis");
    const file = readdirSync(folder).find((name) => name.includes(`_${version}_`) && name.endsWith("-setup.exe"));
    copyFileSync(join(folder, file), setup(version));
  }
}

// The update host

let published;
const files = new Map();
const server = createServer((request, response) => {
  const body = request.url === "/latest-stable.json" ? published : files.get(request.url);
  response.writeHead(body ? 200 : 404, { "content-length": body?.length ?? 0 });
  response.end(body);
});
let sequence = Math.floor(Date.now() / 1000);
/** `bytes`: another file under the name of this version. `size`: filled up to so many bytes. */
function publish(version, { bytes = readFileSync(setup(version)), size = 0 } = {}) {
  if (size > bytes.length) bytes = Buffer.concat([bytes, Buffer.alloc(size - bytes.length)]);
  const file = join(work, "artefact.exe");
  writeFileSync(file, bytes);
  files.set(`/${version}`, bytes);
  const inner = JSON.stringify({
    version,
    platforms: { "windows-x86_64": { url: `${host}/${version}`, signature: sign("main", file, version) } },
    tabula: {
      kind: "tabula.update-manifest",
      channel: "stable",
      sequence: ++sequence,
      bytes: { "windows-x86_64": bytes.length },
      notes: { en: ["Test"] },
      rollout: 100,
      withdrawn: [],
      securityMinimum: null,
      databaseSchema: 1000,
      manualOnly: false,
    },
  });
  const text = join(work, "manifest.json");
  writeFileSync(text, inner);
  published = Buffer.from(JSON.stringify({ format: 1, manifest: inner, signature: sign("manifest", text) }));
}

// The installed app

const running = () =>
  JSON.parse(
    ps(
      "ConvertTo-Json -Compress @(Get-Process tabula-desktop -ErrorAction SilentlyContinue | Select-Object Id, @{n='window';e={[int64]$_.MainWindowHandle}}, @{n='peak';e={$_.PeakWorkingSet64}})",
    ) || "[]",
  );
const commandLines = () => ps("(Get-CimInstance Win32_Process -Filter \"Name='tabula-desktop.exe'\").CommandLine");
const installed = () => (existsSync(program) ? ps(`(Get-Item '${program}').VersionInfo.ProductVersion`) : "none");
const record = () => {
  try {
    return JSON.parse(readFileSync(join(data, "updates/state.json"), "utf8"));
  } catch {
    return {};
  }
};
const change = (values) => writeFileSync(join(data, "updates/state.json"), JSON.stringify({ ...record(), ...values }));
const kill = (name = "tabula-desktop") => ps(`Stop-Process -Name '${name}' -Force -ErrorAction SilentlyContinue`);
function start(args = [], env = {}) {
  const child = spawn(program, args, {
    env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=9333", TABULA_PERF: "1", ...env },
    stdio: ["ignore", "ignore", "pipe"],
    detached: true,
    windowsHide: true,
  });
  child.said = "";
  child.stderr.on("data", (text) => (child.said += text));
  child.unref();
  return child;
}
/** Calls one app command in the page. */
async function invoke(command, args = {}) {
  const pages = await (await fetch("http://127.0.0.1:9333/json")).json();
  const socket = new WebSocket(pages.find((page) => page.type === "page").webSocketDebuggerUrl);
  await new Promise((done, failed) => ((socket.onopen = done), (socket.onerror = failed)));
  const answer = new Promise((done) => (socket.onmessage = (event) => done(JSON.parse(event.data))));
  const expression = `window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`;
  socket.send(JSON.stringify({ id: 1, method: "Runtime.evaluate", params: { expression, awaitPromise: true, returnByValue: true } }));
  const { result } = await answer;
  socket.close();
  assert(!result.exceptionDetails, JSON.stringify(result.exceptionDetails));
  return result.result.value;
}
const closeWindow = () => ps("(Get-Process tabula-desktop | Where-Object MainWindowHandle -ne 0).CloseMainWindow()");
/** Presses a button of a system dialog of Tabula. */
const press = (label) =>
  ps(`
  Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
  $all = [Windows.Automation.TreeScope]::Descendants
  $name = New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::NameProperty, '${label}')
  $button = [Windows.Automation.AutomationElement]::RootElement.FindFirst($all, $name)
  if ($button) { $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke(); 'pressed' }`) === "pressed";

/** A computer with OLD, and nothing of an earlier scenario. */
async function fresh(site = {}) {
  kill();
  kill("tabula-desktop-guard");
  await sleep(1500);
  const remove = { recursive: true, force: true, maxRetries: 20, retryDelay: 500 };
  rmSync(data, remove);
  rmSync(join(local, "Tabula Desktop"), remove);
  ps("Remove-Item 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tabula Desktop' -ErrorAction SilentlyContinue");
  execFileSync(setup(OLD), ["/S"], { windowsHide: true });
  await until("installed", () => installed() === OLD, 60);
  mkdirSync(data, { recursive: true });
  const stable = [`${host}/latest-stable.json`];
  const keys = Object.fromEntries(ROLES.map((role) => [role, publicKey(role)]));
  writeFileSync(join(data, "update-site.json"), JSON.stringify({ ...keys, stable, beta: stable, tick: 2, resting: 5, ...site }));
}
const downloaded = () => until("downloaded", () => record().known?.downloaded, 120);
const updated = (version = NEW, seconds = 180) =>
  until(`${version} runs and is healthy`, () => installed() === version && running().length === 1 && !record().installing && !record().start, seconds);
const healthy = () => until("healthy", () => record().start === null && running().length === 1, 60);
const intact = () => {
  const database = new DatabaseSync(join(data, "profile/tabula.db"), { readOnly: true });
  assert.equal(database.prepare("PRAGMA integrity_check").get().integrity_check, "ok");
  database.close();
};

const scenarios = {
  async "9 restart: right version, no administrator, no repeated argument"() {
    // The first two would ask for administrator rights.
    const text = readFileSync(setup(NEW)).toString("latin1");
    assert(!/requireAdministrator|highestAvailable/.test(text) && /asInvoker/.test(text));
    await fresh();
    publish(NEW);
    start(["an-old-argument"]);
    await downloaded();
    await invoke("update_restart");
    console.log(`  back after ${await updated()} s`);
    assert.equal(record().updatedFrom, OLD);
    assert.equal(record().updatedWhileClosed, false);
    assert(!commandLines().includes("an-old-argument"));
    assert(running()[0].window !== 0, "the window is back");
    const uninstall = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tabula Desktop";
    assert.equal(ps(`Test-Path 'HKCU:\\${uninstall}'`), "True");
    assert.equal(ps(`Test-Path 'HKLM:\\${uninstall}'`), "False");
    // Test 12, the first half: the backup before the update.
    assert(readdirSync(join(data, "profile/backups")).some((name) => name.endsWith("-update.db")));
    intact();
  },
  async "9 restart, and the app started again at once"() {
    await fresh();
    publish(NEW);
    start();
    await downloaded();
    await invoke("update_restart");
    await until("the old one has left", () => record().installing && (running().length === 0 || installed() === NEW), 60);
    start();
    await updated(NEW, 420);
  },
  async "9 quit: installed, and it stays closed"() {
    await fresh();
    mkdirSync(join(data, "profile"), { recursive: true });
    writeFileSync(join(data, "profile/close-quits"), "");
    publish(NEW);
    start();
    await healthy();
    await downloaded();
    closeWindow();
    await until("installed", () => installed() === NEW, 120);
    await sleep(15_000);
    assert.equal(running().length, 0);
  },
  async "9 tray: installed and back without a window"() {
    await fresh();
    publish(NEW);
    start();
    await healthy();
    await downloaded();
    closeWindow();
    // Healthy only after a minute.
    await updated(NEW, 300);
    assert.equal(running()[0].window, 0);
    assert.equal(record().updatedWhileClosed, true);
    // The student opens it later: with its window, and what was left behind is gone after two healthy starts.
    kill();
    await sleep(1500);
    start();
    await healthy();
    assert(running()[0].window !== 0, "not hidden for ever");
    assert.deepEqual(readdirSync(join(data, "updates")).filter((name) => name.includes("guard")), []);
    assert.deepEqual(readdirSync(process.env.TEMP).filter((name) => name.startsWith("Tabula Desktop-") && name.includes("-updater-")), []);
  },
  async "9 next start: installed before anything opens"() {
    await fresh({ resting: 99_999 });
    publish(NEW);
    start();
    await downloaded();
    kill();
    await sleep(1500);
    change({ known: { ...record().known, since: 0 }, start: null });
    start();
    await updated();
  },
  async "9 a refused installer at the next start: the app opens as always"() {
    await fresh({ resting: 99_999 });
    publish(NEW);
    // The app writes the installer into its temporary folder. Here nothing may be started from there, as with security software.
    const temporary = join(work, "nothing-starts-here");
    rmSync(temporary, { recursive: true, force: true });
    mkdirSync(temporary, { recursive: true });
    ps(`icacls '${temporary}' /deny "${process.env.USERNAME}:(OI)(CI)(X)" | Out-Null`);
    const env = { TEMP: temporary, TMP: temporary };
    start([], env);
    await healthy();
    await downloaded();
    kill();
    await sleep(1500);
    change({ known: { ...record().known, since: 0 }, start: null });
    start([], env);
    // Windows may say so in a message of its own first.
    await until("refused, and the app is there", () => (press("OK"), record().failures?.[NEW] === 1 && record().start === null && running().length === 1), 120);
    assert.equal(installed(), OLD);
    assert(!record().installing, "no later start is told to wait");
    assert(running()[0].window !== 0, "with its window");
    const { error } = await invoke("update_status", { language: "en" });
    assert(["blocked", "installer"].includes(error?.code) && error.byHand === false, JSON.stringify(error));
    kill("tabula-desktop-guard");
    intact();
  },
  async "9 the installer fails after a tray occasion: the old version comes back hidden"() {
    await fresh();
    // A genuine program, signed for the new version, that installs nothing.
    publish(NEW, { bytes: readFileSync(join(process.env.SystemRoot, "System32/where.exe")) });
    start();
    await healthy();
    await downloaded();
    closeWindow();
    await until("the installer was started and the app has left", () => record().installing && running().length === 0, 90);
    console.log(`  back after ${await until("the old version", () => running().length === 1, 300)} s`);
    await until("the failure is counted", () => record().failures?.[NEW] === 1, 30);
    assert.equal(installed(), OLD);
    assert.equal(running()[0].window, 0);
    intact();
  },
  async "9 the guard cannot be started: no installation"() {
    await fresh();
    mkdirSync(join(data, "updates/tabula-desktop-guard.exe"), { recursive: true });
    publish(NEW);
    start();
    await downloaded();
    await invoke("update_restart");
    await until("blocked", async () => (await invoke("update_status", { language: "en" })).error?.code === "blocked", 60);
    assert.equal(installed(), OLD);
    assert.equal(running().length, 1);
  },
  async "5.4 started as administrator: nothing is installed"() {
    // Every program on this runner has these rights; the other scenarios look away.
    await fresh({ minds_rights: true });
    publish(NEW);
    start();
    await healthy();
    await until("it says why", async () => (await invoke("update_status", { language: "en" })).manualReason === "administrator", 60);
    await invoke("update_restart");
    closeWindow();
    await sleep(20_000);
    assert.equal(installed(), OLD);
    assert(!record().installing);
  },
  async "11 the installer is killed"() {
    await fresh();
    publish(NEW);
    start();
    await downloaded();
    await invoke("update_restart");
    const installer = "Get-Process | Where-Object Name -like 'Tabula Desktop-*-installer'";
    await until("the installer runs", () => ps(`@(${installer}).Count`) !== "0", 60);
    ps(`${installer} | Stop-Process -Force`);
    const back = await until("some Tabula runs", () => running().length === 1, 420).catch(() => undefined);
    console.log(back === undefined ? "  the program was damaged" : `  back after ${back} s: ${installed()}`);
    kill();
    await sleep(1500);
    // Installing by hand over it always works.
    execFileSync(setup(NEW), ["/S"], { windowsHide: true });
    await until("installed by hand", () => installed() === NEW, 60);
    change({ start: null, crashes: null });
    start();
    await healthy();
    intact();
  },
  ...Object.fromEntries(
    ["start", "migration", "interface", "hang"].map((point) => [
      `13 a version that ends at: ${point}`,
      async () => {
        await fresh({ resting: 99_999, breaks: { [NEW]: point } });
        // Data first, then the broken version over it.
        start();
        await healthy();
        kill();
        await sleep(1500);
        execFileSync(setup(NEW), ["/S"], { windowsHide: true });
        await until("the broken version", () => installed() === NEW, 60);
        change({ start: null });
        publish(REPAIRED);
        for (const count of [1, 2]) {
          start();
          await until(`mark ${count}`, () => record().start?.version === NEW, 30);
          if (point === "hang") {
            // Impatient clicks count as nothing.
            if (count === 1) for (let click = 0; click < 5; click++) start();
            await sleep(3000);
            kill();
          }
          await until(`end ${count}`, () => running().length === 0, 60);
        }
        start();
        await until("the dialog", () => press("Look for a repaired version"), 30);
        await until("the offer", () => press("Install"), 60);
        await updated(REPAIRED, 240);
        intact();
      },
    ]),
  ),
  async "13 the dialog without a web view runtime"() {
    await fresh({ resting: 99_999 });
    start();
    await healthy();
    kill();
    await sleep(1500);
    change({ start: { version: OLD, at: 0, hidden: false }, crashes: { version: OLD, count: 1 } });
    const empty = join(work, "no-runtime");
    mkdirSync(empty, { recursive: true });
    start([], { WEBVIEW2_BROWSER_EXECUTABLE_FOLDER: empty });
    await until("the dialog", () => press("More…"), 30);
    await until("the second dialog", () => press("Close"), 30);
    await until("it has left", () => running().length === 0, 30);
  },
  async "15 start-up time with and without the updater, memory while downloading 40 MB"() {
    const median = (numbers) => numbers.sort((a, b) => a - b)[numbers.length >> 1];
    for (const isOn of [true, false]) {
      await fresh();
      published = undefined;
      if (!isOn) rmSync(join(data, "update-site.json"));
      const times = [];
      for (let run = 0; run < 6; run++) {
        const from = Date.now();
        const child = start();
        await until("today", () => /first-today \d+/.test(child.said), 60);
        times.push(Number(/first-today (\d+)/.exec(child.said)[1]) - from);
        await sleep(3000);
        kill();
        await sleep(1500);
        if (isOn) change({ start: null });
      }
      console.log(`  start-up ${isOn ? "with" : "without"} the updater: ${median(times.slice(1))} ms (${times})`);
    }
    await fresh({ resting: 99_999 });
    start();
    await healthy();
    const [{ peak: before }] = running();
    publish(NEW, { size: 40_000_000 });
    await invoke("update_check");
    await downloaded();
    console.log(`  peak memory of the app: ${Math.round(before / 1e6)} MB before, ${Math.round(running()[0].peak / 1e6)} MB after 40 MB`);
  },
};

if (process.argv[2] === "build") build();
else {
  await new Promise((done) => server.listen(PORT, "127.0.0.1", done));
  let failures = 0;
  for (const [name, scenario] of Object.entries(scenarios)) {
    console.log(name);
    try {
      await scenario();
      console.log("  passed");
    } catch (error) {
      failures++;
      console.log(`  FAILED: ${error.message}\n  installed ${installed()}, running ${JSON.stringify(running())}\n  ${JSON.stringify(record())}`);
    }
  }
  kill();
  kill("tabula-desktop-guard");
  server.close();
  console.log(failures ? `${failures} failed` : "all passed");
  process.exit(failures ? 1 : 0);
}
