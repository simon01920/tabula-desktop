// What every state of the updater shows (docs/specs/UPDATES.md §6). The states are those of src-tauri/src/updates/fake.rs.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { UpdateError } from "../src/lib/bindings/UpdateError.ts";
import type { UpdateStatus } from "../src/lib/bindings/UpdateStatus.ts";
import { texts, translate } from "../src/lib/i18n/core.ts";
import { OwnUndo } from "../src/lib/shell/ownUndo.ts";
import { drafts, register, settled } from "../src/lib/updates/drafts.ts";
import { Hold } from "../src/lib/updates/hold.ts";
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

const prepared = () => {
  const seen = { log: [] as string[], question: undefined as Question | undefined, isLocked: false, forms: [] as object[], limit: 0, wait: undefined as (() => Promise<unknown>) | undefined };
  const preparation = new Preparation({
    drafts: () => (seen.log.push("drafts"), seen.forms),
    settled: async (limit) => {
      seen.limit = limit;
      await seen.wait?.();
    },
    answer: (token, result) => seen.log.push(`${token} ${result}`),
    ask: (question) => (seen.question = question),
    lock: async (isLocked) => {
      if (isLocked !== seen.isLocked) seen.log.push(isLocked ? "lock" : "unlock");
      seen.isLocked = isLocked;
    },
  });
  const take = () => seen.log.splice(0).join(", ");
  return { seen, preparation, take };
};

test("before an installation: input stops, then it is known what is unsaved, then ready", async () => {
  for (const reason of ["restart", "quit", "tray"] as const) {
    const { seen, preparation, take } = prepared();
    preparation.now("preparing");
    await preparation.asked({ token: 1, reason }, 10_000);
    assert.deepEqual([take(), seen.question], ["lock, drafts, 1 ready", undefined]);
    preparation.now("preparing");
    assert.equal(seen.isLocked, true);
    // It did not take place after all.
    preparation.now("ready");
    assert.equal(take(), "unlock");
  }
});

test("a question that is repeated is heard once, whatever became of it", async () => {
  const { seen, preparation, take } = prepared();
  seen.forms = [{}];
  await preparation.asked({ token: 1, reason: "quit" });
  take();
  await preparation.asked({ token: 1, reason: "quit" });
  assert.deepEqual([take(), seen.question?.token], ["", 1], "the student is still being asked");
  preparation.now("ready");
  take();
  // Sent a moment before it was over: nobody would unlock the page again.
  await preparation.asked({ token: 1, reason: "quit" });
  assert.deepEqual([take(), seen.question], ["", undefined]);
  await preparation.asked({ token: 2, reason: "quit" });
  assert.equal(seen.question?.token, 2, "a new one is heard");
});

test("something unsaved: the student is asked without a hurry, nobody is asked from the tray", async () => {
  const { seen, preparation, take } = prepared();
  seen.forms = [{}];
  await preparation.asked({ token: 2, reason: "tray" });
  assert.deepEqual([take(), seen.question], ["lock, drafts, unlock, 2 unsaved", undefined]);
  const ends = { keep: "3 cancelled", drop: "drafts, lock, drafts, 3 ready", saved: "lock, drafts, 3 ready" } as const;
  for (const reason of ["restart", "quit"] as const) {
    for (const choice of ["keep", "drop", "saved"] as const) {
      const { seen, preparation, take } = prepared();
      seen.forms = [{}];
      await preparation.asked({ token: 3, reason });
      // At once, or a quit from the tray would ask in a window that stays closed.
      assert.deepEqual([take(), seen.question?.token], ["lock, drafts, unlock, 3 asking", 3]);
      if (choice === "saved") seen.forms = [];
      await preparation.choose(choice);
      assert.deepEqual([take(), seen.question], [ends[choice], undefined]);
      await preparation.choose("drop");
      assert.equal(take(), "", "one answer");
    }
  }
});

test("what was not given up, or is unsaved only now, stops the installation", async () => {
  const { seen, preparation, take } = prepared();
  seen.forms = [{}];
  await preparation.asked({ token: 4, reason: "restart" });
  await preparation.choose("saved");
  assert.equal(take(), "lock, drafts, unlock, 4 asking, lock, drafts, unlock, 4 cancelled", "“Save” with another form still unsaved");
  await preparation.asked({ token: 5, reason: "restart" });
  take();
  // The last word of an input method, in a second form, when the fields are left.
  seen.wait = async () => (seen.forms = [...seen.forms, {}]);
  await preparation.choose("drop");
  assert.equal(take(), "drafts, lock, drafts, unlock, 5 cancelled");
});

test("the back-end gives up waiting: the question goes, and an old choice counts for nothing", async () => {
  const { seen, preparation, take } = prepared();
  seen.forms = [{}];
  await preparation.asked({ token: 5, reason: "quit" });
  preparation.now("ready");
  assert.equal(seen.question, undefined);
  take();
  await preparation.choose("drop");
  assert.equal(take(), "");
  await preparation.asked({ token: 6, reason: "tray" });
  assert.match(take(), /6 unsaved$/, "the same form is not given up");
  // While the editors still save.
  seen.wait = async () => preparation.now("ready");
  await preparation.asked({ token: 7, reason: "restart" });
  assert.equal(take(), "lock, unlock", "no answer to a question that is over");
});

test("only a state that is newer than the preparation ends it", async () => {
  const { seen, preparation, take } = prepared();
  preparation.now("preparing", 8);
  await preparation.asked({ token: 9, reason: "restart" });
  assert.equal(take(), "lock, drafts, 9 ready");
  preparation.now("ready", 7);
  assert.equal(seen.isLocked, true, "told late, from before the preparation");
  preparation.now("ready", 9);
  assert.equal(take(), "unlock");
  // The next one, and the end of the one before it told late.
  preparation.now("preparing", 10);
  await preparation.asked({ token: 10, reason: "restart" });
  preparation.now("ready", 9);
  assert.equal(seen.isLocked, true);
  // The answer could not be delivered.
  preparation.now("failed");
  assert.equal(seen.isLocked, false);
});

/** An editor that needs so long to save, or fails. */
const editor = (needs: number, fails = false) => {
  const it = { unsaved: true, asked: 0, isUnsaved: () => it.unsaved, settle: () => (it.asked++, new Promise<void>((done, fail) => setTimeout(() => (fails ? fail(new Error("disk full")) : ((it.unsaved = false), done())), needs))) };
  return it;
};

test("an editor that is still saving is waited for, as long as the back-end waits", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });
  const flush = async () => { for (let i = 0; i < 20; i++) await Promise.resolve(); };
  const run = async (needs: number, fails: boolean, passes: number) => {
    const it = editor(needs, fails);
    const take = register(it);
    const answers: string[] = [];
    const real = new Preparation({ drafts: () => (it.isUnsaved() ? [it] : []), settled, answer: (token, result) => answers.push(`${token} ${result}`), ask: () => {}, lock: async () => {} });
    void real.asked({ token: 1, reason: "restart" }, 10_000);
    await flush();
    assert.deepEqual([it.asked, answers], [1, []], "asked to finish, nothing decided yet");
    context.mock.timers.tick(passes);
    await flush();
    take();
    return answers;
  };
  assert.deepEqual(await run(3_000, false, 2_999), [], "it still saves");
  assert.deepEqual(await run(3_000, false, 3_000), ["1 ready"]);
  assert.deepEqual(await run(500, true, 500), ["1 asking"], "it could not save");
  assert.deepEqual(await run(60_000, false, 8_999), []);
  assert.deepEqual(await run(60_000, false, 9_000), ["1 asking"], "a second before the back-end stops waiting");
  await settled(10_000); // with nobody registered nothing is waited for
});

test("the page is held and given back as it was", () => {
  const log: string[] = [];
  const body = {};
  const field = { isConnected: true, blur: () => (log.push("blur"), (page.activeElement = body)), focus: () => (log.push("focus"), (page.activeElement = field)) };
  const dialogs = [{ inert: false }];
  const page: { activeElement: unknown; body: unknown; querySelectorAll: () => typeof dialogs } = { activeElement: field, body, querySelectorAll: () => (log.push("dialogs"), dialogs) };
  const hold = new Hold(page);
  hold.take();
  hold.take();
  assert.deepEqual([log.splice(0), dialogs[0].inert, hold.isHeld], [["blur", "dialogs"], true, true], "left first, which ends a composition");
  // One that opens meanwhile.
  dialogs.push({ inert: false });
  hold.cover();
  assert.deepEqual([log.splice(0), dialogs.map((dialog) => dialog.inert)], [["dialogs"], [true, true]]);
  hold.give();
  assert.deepEqual([log.splice(0), dialogs.map((dialog) => dialog.inert), hold.isHeld], [["focus"], [false, false], false]);
  hold.cover();
  assert.deepEqual([log.splice(0), dialogs[1].inert], [[], false], "only while it is held");
  // The student is somewhere else by now, or the field is gone.
  hold.take();
  page.activeElement = {};
  hold.give();
  hold.take();
  field.isConnected = false;
  hold.give();
  assert(!log.includes("focus"));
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
  assert.equal(code.split("STATES: &[&str] = &[")[1].split("];")[0].match(/"/g)!.length / 2, 32);
});

// Written by the second re-review of step 3 (docs/reviews/2026-12-31-updates-step3.md).
test("a hook that throws or never settles still leads to the question", async (context) => {
  context.mock.timers.enable({ apis: ["setTimeout"] });
  const hooks = { throws: () => { throw new Error("broken"); }, never: () => new Promise<void>(() => {}) };
  for (const [name, settle] of Object.entries(hooks)) {
    const it = { settle, isUnsaved: () => true };
    const take = register(it);
    const answers: string[] = [];
    const real = new Preparation({ drafts: () => (it.isUnsaved() ? [it] : []), settled, answer: (token, result) => answers.push(`${token} ${result}`), ask: () => {}, lock: async () => {} });
    void real.asked({ token: 1, reason: "quit" }, 10_000);
    for (let i = 0; i < 20; i++) await Promise.resolve();
    context.mock.timers.tick(9_000);
    for (let i = 0; i < 20; i++) await Promise.resolve();
    // "Don't save" lets the app go all the same.
    void real.choose("drop");
    for (let i = 0; i < 20; i++) await Promise.resolve();
    context.mock.timers.tick(10_000);
    for (let i = 0; i < 20; i++) await Promise.resolve();
    take();
    assert.deepEqual(answers, ["1 asking", "1 ready"], name);
  }
});

// Otherwise the question would be lost, and after ten seconds a quit would end the app.
test("an editor that cannot say whether it is unsaved counts as unsaved", () => {
  const page = globalThis as { document?: unknown };
  page.document = { querySelectorAll: () => [] };
  const it = { settle: async () => {}, isUnsaved: () => { throw new Error("broken"); } };
  const take = register(it);
  try {
    assert.deepEqual(drafts(), [it]);
  } finally {
    take();
    delete page.document;
  }
});
