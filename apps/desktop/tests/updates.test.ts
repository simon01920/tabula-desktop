// What every state of the updater shows (docs/specs/UPDATES.md §6). The states are those of src-tauri/src/updates/fake.rs.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { UpdateError } from "../src/lib/bindings/UpdateError.ts";
import type { UpdateStatus } from "../src/lib/bindings/UpdateStatus.ts";
import { texts, translate } from "../src/lib/i18n/core.ts";
import { OwnUndo } from "../src/lib/shell/ownUndo.ts";
import { Preparation, type Question } from "../src/lib/updates/prepare.ts";
import { footOf, lineOf, noticeOf, spokenOf, steps, switchesOf, urgentAct, type Words } from "../src/lib/updates/logic.ts";

const MB = 1048576;
const NOW = Date.UTC(2026, 11, 30, 12);
const HOUR = 3_600_000;
const offer = { version: "1.4.0", channel: "stable" as const, bytes: 14 * MB, lines: ["a", "b", "c", "d"], linesLanguage: "en", publishedAt: NOW, security: false };
const idle: UpdateStatus = {
  revision: 1, state: "idle", current: { version: "1.3.2", channel: "stable", commit: "" }, offer: null, progress: null, quiet: false, hidden: false, thenRestart: false,
  waitReason: null, error: null, manualReason: null, lastCheckedAt: NOW - HOUR, newestManifestAt: NOW - HOUR, checkedByHand: false, security: null, updatedFrom: null,
  updatedWhileClosed: false, options: { automatic: true, dailyCheck: true, channel: "stable" }, automaticAvailable: true,
};
const with_ = (change: Partial<UpdateStatus>): UpdateStatus => ({ ...idle, ...change });
const failed = (code: UpdateError, more: Partial<UpdateStatus> = {}) => with_({ state: "failed", offer, error: { code, retryAt: null, neededBytes: 180 * MB, freeBytes: 64 * MB }, ...more });
const security = { minimum: "1.4.1", onlineOff: true };
const size = (bytes: number) => `${Math.round(bytes / MB)} MB`;
const say = ([key, ...args]: Words) => (assert.ok(texts[key], key), translate("en", key, ...args));
const foot = (status: UpdateStatus) => {
  const line = footOf(status);
  return line && [say([line.key]), line.isAsking];
};
const notice = (status: UpdateStatus) => {
  const found = noticeOf(status, "14 MB, Stable", size);
  return found && [say(found.title), found.text && say(found.text), found.choices.map((choice) => say([choice.text]))];
};

test("the foot: nothing for what needs nobody, a dot only for what asks", () => {
  const progress = { done: 6 * MB, total: 14 * MB };
  for (const status of [idle, with_({ state: "checking" }), with_({ state: "disabled" }), with_({ state: "downloading", offer, progress, quiet: true }), with_({ state: "available", offer, hidden: true })]) assert.equal(footOf(status), undefined, status.state);
  assert.deepEqual(foot(with_({ state: "available", offer })), ["Update available", true]);
  assert.deepEqual(foot(with_({ state: "ready", offer })), ["Update ready", true]);
  assert.deepEqual(foot(with_({ state: "scheduled", offer })), ["Installs later", false]);
  assert.deepEqual(foot(with_({ state: "preparing", offer })), ["Preparing the update", false]);
  assert.deepEqual(foot(with_({ state: "downloading", offer, progress })), ["Downloading", false]);
  assert.equal(footOf(with_({ state: "downloading", offer, progress }))?.progress, 6 / 14);
  const errors = { offline: "Waiting for internet", server: "Update failed", clock: "Update failed", download: "Update failed", verification: "Not installed", diskSpace: "Low disk space", installer: "Update failed", blocked: "Update failed", internal: "Update failed" } as const;
  for (const [code, text] of Object.entries(errors)) assert.deepEqual(foot(failed(code as UpdateError)), [text, false], code);
  assert.deepEqual(foot(with_({ state: "manual", offer, manualReason: "keys" })), ["Update by hand", false]);
  assert.deepEqual(foot(failed("offline", { security })), ["Update needed", true], "a security update stays in sight");
});

test("the popover: the words and the buttons of each state", () => {
  const lost = "Nothing was lost.";
  const kept = "You still have version 1.3.2 and can keep working.";
  assert.deepEqual(notice(with_({ state: "scheduled", offer })), ["Tabula 1.4.0 is ready", "Installs when you quit Tabula, or later while its window is closed.", ["Close", "Restart now"]]);
  assert.deepEqual(notice(with_({ state: "downloading", offer, progress: { done: 14 * MB * 0.43, total: 14 * MB } })), ["Downloading Tabula 1.4.0", "6 of 14 MB", ["Close"]]);
  assert.deepEqual(notice(failed("offline")), ["No connection", "The update waits. Tabula tries again by itself when you are online.", ["Close", "Try now"]]);
  assert.deepEqual(notice(failed("offline", { options: { ...idle.options, dailyCheck: false } }))?.[1], "The update waits. Check again when you want.");
  assert.deepEqual(notice(failed("download")), ["The download stopped", kept, ["Close", "Retry"]]);
  assert.deepEqual(notice(failed("server", { offer: null }))?.[0], "Tabula could not check for updates", "nothing was being downloaded");
  assert.deepEqual(notice(failed("clock")), ["Check the date of this computer", kept, ["Close", "Try again"]]);
  assert.deepEqual(notice(failed("verification"))?.[2], ["Close", "Download again"]);
  assert.deepEqual(notice(failed("diskSpace")), ["Not enough disk space", "The update needs 180 MB. 64 MB are free on this disk.", ["Close", "Try again"]]);
  assert.deepEqual(notice(failed("installer")), ["The update didn’t work", lost, ["Close", "Download page"]]);
  assert.deepEqual(notice(failed("blocked"))?.[0], "Your security software stopped the update");
  for (const manualReason of ["notWritable", "repeatedFailure", "keys"] as const) assert.deepEqual(notice(with_({ state: "manual", offer, manualReason }))?.[2], ["Close", "Download page"]);
  const ready = noticeOf(with_({ state: "ready", offer }), "14 MB, Stable", size)!;
  assert.deepEqual([ready.hasNotes, ready.isSaved, ready.setback, ready.choices.map((choice) => say([choice.text]))], [true, true, undefined, ["Later", "Restart to update"]]);
  for (const code of ["unsaved", "busy", "backup"] as const) assert.equal(say(noticeOf(with_({ state: "ready", offer, error: { code, retryAt: null, neededBytes: null, freeBytes: null } }), "", size)!.setback!), "Tabula is still finishing something. Try again in a moment.");
});

test("a security update: “Update now” does what the state allows, and never “Later”", () => {
  const urgent = { ...offer, version: "1.4.1", security: true };
  assert.deepEqual(notice(with_({ state: "available", offer: urgent, security })), ["Tabula 1.4.1 closes a security problem", "14 MB. Your notes stay open and are saved first.", ["Update now"]]);
  for (const state of ["available", "ready", "scheduled", "failed"] as const) assert.equal(urgentAct(with_({ state, offer: urgent, security })), "restart", state);
  assert.equal(urgentAct(with_({ security })), "check", "known from the last manifest only");
  assert.equal(urgentAct(with_({ state: "manual", security })), "page");
  for (const state of ["checking", "downloading", "preparing"] as const) assert.equal(urgentAct(with_({ state, offer: urgent, security })), undefined, state);
});

test("the line in the settings", () => {
  const moment = (at: number, isDayOnly?: boolean) => (isDayOnly ? "1 March" : `yesterday at ${new Date(at).getUTCHours()}:00`);
  const line = (change: Partial<UpdateStatus>) => {
    const { text, choice, isWaiting } = lineOf(with_(change), NOW, size, moment);
    return [say(text), say([choice.text]), !!isWaiting];
  };
  const check = "Check for updates";
  assert.deepEqual(line({}), ["Last checked yesterday at 11:00", check, false]);
  assert.deepEqual(line({ lastCheckedAt: null }), ["Not checked yet", check, false]);
  assert.deepEqual(line({ lastCheckedAt: NOW - 31 * 24 * HOUR }), ["No news since 1 March", check, false]);
  assert.deepEqual(line({ checkedByHand: true, lastCheckedAt: NOW - 1000 }), ["You are up to date, checked a minute ago", check, false]);
  assert.deepEqual(line({ checkedByHand: true }), ["You are up to date, checked yesterday at 11:00", check, false]);
  assert.deepEqual(line({ state: "checking" }), ["Checking for updates", check, true]);
  assert.deepEqual(line({ state: "available", offer, hidden: true }), ["Version 1.4.0 is available, 14 MB", "Download", false], "the settings always show the truth");
  assert.deepEqual(line({ state: "downloading", offer, quiet: true, progress: { done: 6 * MB, total: 14 * MB } }), ["Downloading, 6 of 14 MB", check, true]);
  assert.deepEqual(line({ state: "ready", offer }), ["Tabula 1.4.0 is ready", "Restart to update", false]);
  assert.deepEqual(line({ state: "manual", offer, manualReason: "keys" }), ["Update by hand", "Download page", false]);
});

test("a costly connection says why it waits, a security update has one button everywhere", () => {
  const metered = with_({ state: "available", offer, waitReason: "metered" });
  const why = "This connection may cost money, so Tabula waits for you.";
  assert.equal(say(noticeOf(metered, "", size)!.why!), why);
  assert.equal(say(lineOf(metered, NOW, size, String).why!), why);
  assert.equal(noticeOf(with_({ state: "available", offer, waitReason: "askFirst" }), "", size)!.why, undefined);
  for (const state of ["available", "failed", "ready", "scheduled"] as const) assert.equal(say([lineOf(with_({ state, offer, security }), NOW, size, String).choice.text]), "Update now", state);
});

const prepared = (state = "preparing") => {
  const seen = { answers: [] as string[], question: undefined as Question | undefined, restarts: 0, quits: 0, forms: [] as object[] };
  const preparation = new Preparation({
    drafts: () => seen.forms,
    answer: (token, result) => seen.answers.push(`${token} ${result}`),
    restart: async () => (seen.restarts++, state as UpdateStatus["state"]),
    quit: () => seen.quits++,
    ask: (question) => (seen.question = question),
  });
  return { seen, preparation };
};

test("before an installation: ready at once, asked when something is unsaved, never asked from the tray", async () => {
  const { seen, preparation } = prepared();
  preparation.asked({ token: 1, reason: "restart" }, 10_000);
  assert.deepEqual([seen.answers, seen.question], [["1 ready"], undefined]);
  seen.forms = [{}];
  preparation.asked({ token: 2, reason: "tray" }, 10_000);
  assert.deepEqual([seen.answers.at(-1), seen.question], ["2 unsaved", undefined]);
  preparation.asked({ token: 3, reason: "restart" }, 10_000);
  assert.equal(seen.question?.token, 3);
  await preparation.choose("keep");
  assert.deepEqual([seen.answers.at(-1), seen.question], ["3 cancelled", undefined]);
  preparation.asked({ token: 4, reason: "quit" }, 10_000);
  await preparation.choose("drop");
  assert.deepEqual([seen.answers.at(-1), seen.restarts, seen.quits], ["4 ready", 0, 0], "in time, the back-end goes on by itself");
});

test("“Don’t save” after the deadline counts for one request and for the forms that were open", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });
  const late = async (reason: "restart" | "quit", state?: string) => {
    const it = prepared(state);
    it.seen.forms = [{}];
    it.preparation.asked({ token: 1, reason }, 10_000);
    context.mock.timers.tick(9_000);
    assert.deepEqual([it.seen.answers, it.seen.question?.isLate], [["1 unsaved"], true]);
    await it.preparation.choose("drop");
    return it;
  };
  const { seen, preparation } = await late("restart");
  assert.equal(seen.restarts, 1);
  preparation.asked({ token: 2, reason: "restart" }, 10_000);
  assert.equal(seen.answers.at(-1), "2 ready");
  preparation.asked({ token: 3, reason: "tray" }, 10_000);
  assert.equal(seen.answers.at(-1), "3 unsaved", "the same form again, after it was used");

  const refused = await late("restart", "ready");
  refused.preparation.asked({ token: 2, reason: "tray" }, 10_000);
  assert.equal(refused.seen.answers.at(-1), "2 unsaved", "no restart followed: a task typed since is not given up");

  const other = await late("restart");
  other.seen.forms = [{}];
  other.preparation.asked({ token: 2, reason: "tray" }, 10_000);
  assert.equal(other.seen.answers.at(-1), "2 unsaved", "another form");

  const slow = await late("restart");
  context.mock.timers.tick(2_000);
  slow.preparation.asked({ token: 2, reason: "tray" }, 10_000);
  assert.equal(slow.seen.answers.at(-1), "2 unsaved", "not the request it was meant for");

  const quit = await late("quit");
  assert.deepEqual([quit.seen.quits, quit.seen.restarts], [1, 0], "who wanted to quit does not get a restart");
});

test("Ctrl+Z is a field's own only while it holds what was typed last", () => {
  const own = new OwnUndo();
  const field = { value: "" };
  assert.equal(own.has(field), false, "untouched");
  field.value = "abc";
  own.typed(field);
  assert.equal(own.has(field), true);
  field.value = ""; // sent, or put away with Escape
  assert.equal(own.has(field), false, "emptied by the app");
  own.typed(field);
  assert.equal(own.has(field), true, "emptied by the student");
});

test("installing by itself needs the daily look", () => {
  const of = (automatic: boolean, dailyCheck: boolean) => {
    const { daily, automatic: other } = switchesOf(with_({ options: { automatic, dailyCheck, channel: "stable" }, automaticAvailable: dailyCheck }));
    return [daily.isOn, other.isOn, other.isBlocked, other.text, daily.text].join();
  };
  assert.equal(of(true, true), "true,true,false,updates.automatic.on,updates.daily.on");
  assert.equal(of(false, true), "true,false,false,updates.automatic.off,updates.daily.on");
  assert.equal(of(false, false), "false,false,true,updates.automatic.blocked,updates.daily.off");
  assert.equal(of(true, false), "false,false,true,updates.automatic.blocked,updates.daily.off", "whatever is stored");
});

test("said once, and not for what nobody asked about", () => {
  const said = (before: UpdateStatus | undefined, after: UpdateStatus, isAsked = false) => spokenOf(before, after, isAsked).map(say).join(". ");
  const spoken = (words: Words[]) => words.map(([key, ...args]) => (texts[key] ? translate("en", key, ...args) : key)).join(", ");
  const ready = with_({ state: "ready", offer });
  assert.equal(spoken(spokenOf(idle, ready, false)), "Update ready, Tabula 1.4.0");
  assert.equal(spokenOf(ready, { ...ready, revision: 2 }, false).length, 0);
  assert.equal(said(idle, failed("offline")), "");
  assert.equal(said(idle, failed("offline"), true), "Waiting for internet. No connection");
  assert.equal(said(idle, failed("verification")), "Not installed. The update could not be verified");
  assert.equal(said(idle, with_({ state: "available", offer, security })), "Security update needed.");
  assert.equal(said(idle, with_({ state: "downloading", offer, quiet: true })), "");
  assert.equal(said(ready, with_({ state: "scheduled", offer })), "Installs when you quit Tabula, or later while its window is closed.");
});

test("with reduced motion the line moves in steps of 10 %", () => {
  assert.deepEqual([0, 0.43, 0.7, 1].map((value) => steps(value, true)), [0, 0.4, 0.7, 1]);
  assert.equal(steps(0.43, false), 0.43);
});

test("every fake state of the back-end is one this file knows", () => {
  const code = readFileSync(new URL("../src-tauri/src/updates/fake.rs", import.meta.url), "utf8");
  assert.equal(code.split("STATES: &[&str] = &[")[1].split("];")[0].match(/"/g)!.length / 2, 31);
});
