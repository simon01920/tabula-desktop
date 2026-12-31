// Added by the review of the editor core (docs/reviews/2026-12-31-editor-core.md). Each failed before its fix.
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Editor } from "@tiptap/core";
import * as Y from "yjs";
import type { OpenedNote } from "../src/lib/editor/store.ts";

const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { contentOf, createEditor, freeze } = await import("../src/lib/editor/editor.ts");
const { MemoryStore } = await import("./memory.ts");
const { toBase64 } = await import("../src/lib/editor/store.ts");
const { FIELD, NoteSession } = await import("../src/lib/editor/session.ts");
const { apply, place } = await import("../src/lib/editor/actions.ts");
const { encode } = await import("./fixtures.ts");

const words = { words: (key: string) => key };
const schema = schemaOf(blocks(words));
const paragraph = (text = "") => ({ type: "paragraph", ...(text ? { content: [{ type: "text", text }] } : {}) });
async function open(...lines: string[]) {
  const store = new MemoryStore();
  store.add({ id: "page", title: "T" }, encode(schema, { type: "doc", content: lines.map(paragraph) }));
  const stops: string[] = [];
  const session = new NoteSession(store, "page", (await store.openNote("page")) as Extract<OpenedNote, { status: "editor" }>, { onstop: (reason) => stops.push(reason) }, 1);
  const editor = createEditor(session.doc, { ...words, page: "page" }, { element: document.body.appendChild(document.createElement("div")) });
  return { store, session, editor, stops };
}
function type(editor: Editor, text: string) {
  for (const key of text) {
    const { from, to } = editor.state.selection;
    if (!editor.view.someProp("handleTextInput", (handle) => handle(editor.view, from, to, key, () => editor.state.tr.insertText(key, from, to)))) editor.view.dispatch(editor.state.tr.insertText(key, from, to));
  }
}
const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));

test("B1: after Ctrl+A a block can be put in", async () => {
  const { editor } = await open("one", "two");
  try {
    editor.commands.selectAll();
    assert.ok(apply(editor, place(schemaNode(editor, "horizontalRule"))));
    assert.ok(editor.state.doc.textContent.includes("one"));
  } finally {
    editor.destroy();
  }
});
const schemaNode = (editor: Editor, name: string) => editor.schema.nodes[name].create();

test("S1: what another device wrote survives a session that is renewed while the app is leaving", async () => {
  const { store, session, editor } = await open("one");
  try {
    const write = store.writeNote.bind(store);
    store.writeNote = async () => { throw {}; };
    editor.commands.setTextSelection(4);
    type(editor, "x");
    await session.flush();
    freeze(editor, session, true);
    const other = new Y.Doc();
    Y.applyUpdate(other, Y.encodeStateAsUpdate(session.doc));
    const before = Y.encodeStateVector(other);
    const line = new Y.XmlElement("paragraph");
    line.insert(0, [new Y.XmlText("remote")]);
    other.getXmlFragment(FIELD).push([line]);
    store.receive("page", { updates: [toBase64(Y.encodeStateAsUpdate(other, before))] });
    store.endSessions();
    store.writeNote = write;
    await session.flush();
    freeze(editor, session, false);
    editor.commands.setTextSelection(2);
    type(editor, "y");
    assert.match(JSON.stringify(contentOf(session.doc)), /remote/);
  } finally {
    await session.close();
    editor.destroy();
  }
});

test("S2: an operation that is too large for good is said, not tried for ever", async () => {
  const { store, session, editor, stops } = await open("one");
  const write = store.writeNote.bind(store);
  try {
    store.writeNote = async () => ({ status: "refused", reason: "tooLarge" });
    editor.commands.setTextSelection(4);
    type(editor, "x");
    await session.flush();
    assert.deepEqual(stops, ["tooLarge"]);
  } finally {
    store.writeNote = write;
    await session.close();
    editor.destroy();
  }
});

test("S3: a paste is an undo step of its own (EDITOR §4)", async () => {
  const { editor } = await open("one");
  try {
    editor.commands.setTextSelection(4);
    type(editor, " typed");
    editor.view.pasteText("PASTED");
    editor.commands.undo();
    assert.equal(editor.state.doc.textContent, "one typed");
  } finally {
    editor.destroy();
  }
});

test("S5: a list does not grow deeper than Rust reads (128 levels)", async () => {
  const { editor } = await open("");
  try {
    editor.commands.setTextSelection(1);
    type(editor, "- a");
    for (let i = 0; i < 70; i++) {
      editor.commands.splitListItem("listItem");
      type(editor, "b");
      editor.commands.sinkListItem("listItem");
    }
    let deepest = 0;
    editor.state.doc.descendants((_, pos) => void (deepest = Math.max(deepest, editor.state.doc.resolve(pos).depth)));
    assert.ok(deepest < 128, String(deepest));
  } finally {
    editor.destroy();
  }
});

test("S6: a list starts at 999,999 at most, and a language has 40 letters at most (EDITOR_SCHEMA §1, §2)", async () => {
  for (const [typed, key, isRight] of [["99999999. x", "start", (value: unknown) => Number(value) <= 999_999], [`\`\`\`${"a".repeat(60)} `, "language", (value: unknown) => String(value).length <= 40]] as const) {
    const { editor } = await open("");
    try {
      editor.commands.setTextSelection(1);
      type(editor, typed);
      const { attrs } = editor.state.doc.firstChild!;
      assert.ok(!(key in attrs) || isRight(attrs[key]), `${key} ${attrs[key]}`);
    } finally {
      editor.destroy();
    }
  }
});

test("after leaving, a line that came in above the caret does not move it out of its word", async () => {
  const { session, editor } = await open("one", "two");
  editor.commands.setTextSelection(7);
  freeze(editor, session, true);
  const other = new Y.Doc();
  Y.applyUpdate(other, Y.encodeStateAsUpdate(session.doc));
  const line = new Y.XmlElement("paragraph");
  line.insert(0, [new Y.XmlText("above")]);
  other.getXmlFragment(FIELD).insert(0, [line]);
  session.receive({ updates: [toBase64(Y.encodeStateAsUpdate(other))] });
  freeze(editor, session, false);
  await pause(20);
  const { $from } = editor.state.selection;
  assert.deepEqual([$from.parent.textContent, $from.parentOffset], ["two", 1]);
  await session.close();
  editor.destroy();
});

// Re-review of 2026-12-31. `todo` = fails today; take the mark off with the fix.
const { Note } = await import("../src/lib/editor/note.svelte.ts");
const form = { title: "Read", kind: "homework", subjectId: null, timetableId: null, due: { kind: "none" as const }, priority: "normal", notes: null, subtasks: [], repeat: null };
async function noteOf(...lines: string[]) {
  const all = await open(...lines);
  all.editor.destroy();
  const note = new Note(all.store, (await all.store.page("page"))!);
  note.session = all.session;
  const said: string[] = [];
  const retasked: boolean[] = [];
  const editor = (note.editor = createEditor(all.session.doc, { ...words, page: "page", say: (key) => said.push(key), onpaste: note.onpaste, retask: (task) => retasked.push(all.store.tasks.has(task)) }, { element: document.body.appendChild(document.createElement("div")) }));
  return { ...all, note, editor, said, retasked };
}
const blocksOf = (editor: Editor) => (JSON.stringify(editor.getJSON()).match(/"homeworkBlock"/g) ?? []).length;

test("R4: a table of 60 rows and 8 columns from a spreadsheet can be pasted", { todo: "fails: refused as '20,000 lines or 6 MB'" }, async () => {
  const { note, editor, said, session } = await noteOf("one");
  try {
    editor.view.pasteHTML(`<table>${`<tr>${"<td>1</td>".repeat(8)}</tr>`.repeat(60)}</table>`);
    await note.rest;
    assert.deepEqual([said, editor.state.doc.childCount > 1], [[], true]);
  } finally {
    await session.close();
    editor.destroy();
  }
});

test("R3: two homeworks that wait when the session has to be renewed are both made", { todo: "fails: the second block is stored without its task" }, async () => {
  const { store, session, note, editor } = await noteOf("one", "two");
  const create = store.createNoteTask.bind(store);
  try {
    store.createNoteTask = async () => { throw { code: "storageUnavailable" }; };
    editor.commands.setTextSelection(4);
    void note.makeHomework(form);
    void note.makeHomework(form);
    await session.flush();
    store.endSessions();
    store.createNoteTask = create;
    assert.equal(await session.settle(), true);
    assert.deepEqual([blocksOf(editor), store.tasks.size], [2, 2]);
  } finally {
    await session.close();
    editor.destroy();
  }
});

test("R5: undoing a homework before storage has answered leaves no task behind", { todo: "fails: the task is deleted before it is made" }, async () => {
  const { store, session, note, editor, retasked } = await noteOf("one");
  const create = store.createNoteTask.bind(store);
  let answer = () => {};
  store.createNoteTask = async (...all) => (await new Promise<void>((done) => (answer = done)), create(...all));
  try {
    const made = note.makeHomework(form);
    await pause(5);
    editor.commands.undo();
    answer();
    await made;
    await session.settle();
    assert.deepEqual([blocksOf(editor), retasked], [0, [true]], "told only once the task is there");
  } finally {
    await session.close();
    editor.destroy();
  }
});
