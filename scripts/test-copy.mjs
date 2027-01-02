// SPDX-License-Identifier: AGPL-3.0-only
// The only way a script starts the app (Windows): one test copy at a time on the whole PC, ended as a user ends it, and
// nothing of it left behind. Why: docs/DEVELOPMENT.md, "Automated runs".
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const WAIT_MINUTES = 10;
/** The app itself waits up to 10 s for a page that says nothing (UPDATES §5.3); as much again for a busy computer. */
const CLOSES_WITHIN = 20_000;
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));
/** `exit 0`: a `Get-Process` that finds nothing is an answer, not a failure. */
const ps = (command) => execFileSync("powershell.exe", ["-NoProfile", "-Command", `${command}; exit 0`], { encoding: "utf8", windowsHide: true }).trim();
const isOwners = (path) => /[\\/]\.work[\\/]tryout[\\/]/i.test(path);
/** Copies that are not the owner's own try-out. */
const others = () =>
  ps(`Get-Process tabula-desktop -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Id) $($_.Path)" }`)
    .split(/\r?\n/)
    .filter((line) => line && !isOwners(line));

let turn;
/** Held until this script ends, however it ends: two waiting scripts must not start at the same moment. */
const takeTurn = () =>
  new Promise((done) => {
    const server = createServer();
    server.once("error", () => done(undefined));
    server.listen("\\\\.\\pipe\\tabula-desktop-test-copy", () => done(server.unref()));
  });

/** Waits until no other test copy runs. */
export async function alone() {
  const until = Date.now() + WAIT_MINUTES * 60_000;
  for (let isTold = false; ; isTold = true) {
    turn ??= await takeTurn();
    const running = turn ? others() : ["another script has its turn"];
    if (!running.length) return;
    assert(Date.now() < until, `Not started: after ${WAIT_MINUTES} minutes there is still another test copy (${running.join(", ")})`);
    if (!isTold) console.log(`waiting up to ${WAIT_MINUTES} minutes for another test copy: ${running.join(", ")}`);
    await sleep(2000);
  }
}

/** Cargo's own list of the files that a program was made from lies beside it, so nothing has to be guessed. */
function assertIsNew(program) {
  const again = `build it again: ${program}`;
  assert(readFileSync(program).includes("tray: none in a test run"), `Not started: this build would leave a tray icon behind, ${again}`);
  const built = statSync(program).mtimeMs;
  const list = readFileSync(program.replace(/\.exe$/, ".d"), "utf8");
  for (const file of list.slice(list.indexOf(": ") + 2).trim().split(/(?<!\\) /).map((name) => name.replaceAll("\\ ", " "))) {
    const changed = statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? Infinity;
    assert(changed <= built, `Not started: ${file} is newer than the program, ${again}`);
  }
}

const started = new Map();
/** After `alone()`. On the second screen unless the caller's environment says otherwise. */
export function start(program, env, options) {
  assert(turn, "call alone() first");
  assert(!isOwners(resolve(program)), "the owner's try-out copy is never a test copy");
  assert(env.TABULA_FIXTURE, "TABULA_FIXTURE is not set: the copy would open the real profile and meet the owner's app");
  assertIsNew(program);
  const all = { ...process.env, TABULA_WINDOW_AT: process.env.TABULA_WINDOW_AT || "second", ...env };
  const startedAt = Date.now();
  const app = Object.assign(spawn(program, [], { env: all, ...options }), { startedAt });
  if (app.pid) started.set(app, all.TMP ?? tmpdir());
  return app;
}

/** Closes the window, which quits the app, and makes sure that it is gone. */
export async function end(app) {
  const temporary = started.get(app);
  if (!temporary) return;
  const isOver = () => app.exitCode !== null || app.signalCode !== null;
  const over = async (ms) => {
    for (const until = Date.now() + ms; !isOver() && Date.now() < until; ) await sleep(50);
    return isOver();
  };
  const asked = Date.now();
  // Again and again: at first there may be no window yet.
  for (const until = Date.now() + CLOSES_WITHIN; !isOver() && Date.now() < until; await over(2000)) {
    ps(`$app = Get-Process -Id ${app.pid} -ErrorAction SilentlyContinue; if ($app) { [void]$app.CloseMainWindow() }`);
  }
  if (!isOver()) {
    console.log(`test copy ${app.pid} did not close within ${CLOSES_WITHIN / 1000} s: killed`);
    process.exitCode = 1; // a copy that had to be killed fails the run
    app.kill();
    assert(await over(5000), `test copy ${app.pid} is still running`);
  } else if (app.exitCode !== 0) console.log(`test copy ${app.pid} ended with code ${app.exitCode}`);
  const seconds = Math.round((Date.now() - asked) / 1000);
  if (seconds >= 10) console.log(`test copy ${app.pid} took ${seconds} s to close`);
  started.delete(app);
  // The web view's processes hold their files a moment longer.
  for (const kind of ["fixture", "webview"]) {
    try {
      // Not rmSync: in Node 24.4 it gives up at once on a busy folder, whatever its retry options say.
      await rm(join(temporary, `tabula-${kind}-${app.pid}`), { recursive: true, force: true, maxRetries: 30, retryDelay: 200 });
    } catch (error) {
      console.log(`left behind: ${error.message}`);
    }
  }
}

for (const signal of ["SIGINT", "SIGTERM", "SIGBREAK", "SIGHUP"]) {
  process.once(signal, async () => {
    try {
      for (const app of [...started.keys()]) await end(app);
    } finally {
      process.exit(130);
    }
  });
}
