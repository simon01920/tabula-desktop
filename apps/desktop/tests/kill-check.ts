// The real editor writes through the real commands, whose process is killed again and again. Not part of the gates; it needs the test
// program: cargo test -p tabula-desktop --lib --no-run, then: node tests/kill-check.ts <that program> [kills]
import "./dom.ts";
import assert from "node:assert/strict";
import { spawn, type ChildProcessWithoutNullStreams } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import type { NoteStore, OpenedNote } from "../src/lib/editor/store.ts";

const { contentOf, createEditor } = await import("../src/lib/editor/editor.ts");
const { NoteSession } = await import("../src/lib/editor/session.ts");
const { Note } = await import("../src/lib/editor/note.svelte.ts");

const [, , program, kills = "40"] = process.argv;
const folder = mkdtempSync(join(tmpdir(), "tabula-kill-check-"));
let child: ChildProcessWithoutNullStreams | undefined;
let ready: Promise<void> | undefined;
let waiting: ((line?: string) => void)[] = [];
function begin() {
  const mine = (child = spawn(program, ["commands::tests::notes::storage_over_a_pipe", "--exact", "--ignored", "--nocapture"], { env: { ...process.env, TABULA_NOTE_KILL_DIR: folder }, windowsHide: true }));
  let isReady = () => {};
  ready = new Promise((done) => (isReady = done));
  const mineWaiting = (waiting = []) as typeof waiting;
  createInterface({ input: mine.stdout }).on("line", (line) => {
    if (line === "@ready") isReady();
    else if (line.startsWith("@")) mineWaiting.shift()?.(line.slice(1));
  });
  mine.stdin.on("error", () => {});
  mine.on("exit", () => {
    if (child === mine) child = undefined;
    isReady();
    for (const done of mineWaiting.splice(0)) done();
  });
}
const kill = async () => {
  const mine = child;
  if (!mine) return;
  const over = new Promise((done) => mine.once("exit", done));
  mine.kill("SIGKILL");
  await over;
};
/** Dies with the process it was sent to, as a call of the web view does. */
async function call(command: string, more: object = {}) {
  if (!child) begin();
  await ready;
  if (!child) throw { code: "storageUnavailable" };
  const line = await new Promise<string | undefined>((done) => (waiting.push(done), child!.stdin.write(`${JSON.stringify({ command, ...more })}\n`)));
  if (line === undefined) throw { code: "storageUnavailable" };
  const answer = JSON.parse(line);
  if ("error" in answer) throw answer.error;
  return answer.ok;
}
const store = {
  openNote: (page) => call("open", { page }),
  writeNote: (session, first, operations) => call("write", { session, first, operations }),
  createNoteTask: (session, first, operation, task) => call("task", { session, first, operation, ...task }),
  closeNote: async () => {},
} as Partial<NoteStore> as NoteStore;
const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));
const words = { words: (key: string) => key };
const form = { title: "x", kind: "homework", subjectId: null, timetableId: null, due: { kind: "none" as const }, priority: "normal", notes: null, subtasks: [], repeat: null };
const openEditor = async (id: string) => new NoteSession(store, id, (await call("open", { page: id })) as Extract<OpenedNote, { status: "editor" }>, {}, 5);

try {
  const id = (await call("create")) as string;
  const note = new Note(store, { id, title: "Vektory" } as never);
  const session = (note.session = await openEditor(id));
  const editor = (note.editor = createEditor(session.doc, { ...words, restructured: () => void session.flush() }, { element: document.body.appendChild(document.createElement("div")) }));
  editor.commands.setTextSelection(1);
  /** What has been called "Saved" must be on the disk after every kill. */
  let saved = "";
  let inFlight = 0;
  let letters = 0;
  const made: Promise<unknown>[] = [];
  for (let round = 0; round < Number(kills); round++) {
    const until = performance.now() + 20 + Math.random() * 250;
    while (performance.now() < until) {
      editor.view.dispatch(editor.state.tr.insertText(String.fromCharCode(97 + (letters++ % 26))));
      if (letters % 17 === 0) editor.commands.splitBlock();
      if (letters % 60 === 0) made.push(note.makeHomework(form));
      if (letters % 43 === 0) editor.commands.undo();
      if (letters % 45 === 0) editor.commands.redo();
      await pause(Math.random() * 6);
      if (session.state === "saved") saved = JSON.stringify(contentOf(session.doc));
    }
    if (session.state !== "saved") inFlight++;
    const isAtRest = session.state === "saved" && saved;
    await kill();
    if (round % 5 === 0) {
      const { doc } = await openEditor(id); // as the next start of the app would
      const found = JSON.stringify(contentOf(doc));
      if (isAtRest) assert.equal(found, saved, `kill ${round}`);
      assert.ok(found.length > 10, `kill ${round}: empty`);
      await kill();
    }
  }
  while (!(await session.settle())) await pause(200);
  await Promise.all(made);
  await kill();
  const last = await openEditor(id);
  assert.deepEqual(contentOf(last.doc), contentOf(session.doc), "all that was typed, once");
  const blocks = (JSON.stringify(contentOf(last.doc)).match(/"taskId":"[^"]+"/g) ?? []).map((text) => text.slice(10, -1));
  const tasks = (await call("tasks")) as string[];
  assert.deepEqual(blocks.filter((task) => !tasks.includes(task)), [], "no block without its task");
  console.log(`${kills} kills, ${inFlight} with text on its way; ${letters} letters, ${blocks.length} homework blocks, ${tasks.length} tasks; nothing lost, nothing twice`);
} finally {
  await kill();
  rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
}
process.exit(0);
