// The cue column (lib/editor/blocks/cue): the keys between question and notes, and what hiding gives away.
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Editor } from "@tiptap/core";
import { GapCursor } from "@tiptap/pm/gapcursor";
import * as Y from "yjs";

const { createEditor, history } = await import("../src/lib/editor/editor.ts");
const { flip, recall, shownText } = await import("../src/lib/editor/blocks/cue/cue.ts");

const said: string[] = [];
const text = (value: string) => (value ? [{ type: "text", text: value }] : []);
const row = (id: string, question: string, notes: string) => ({ type: "cueBlock", attrs: { blockId: id }, content: [{ type: "cuePrompt", content: text(question) }, { type: "cueNotes", content: [{ type: "paragraph", content: text(notes) }] }] });
function open(...content: object[]) {
  const editor = createEditor(new Y.Doc(), { words: (key: string) => key, say: (key) => void said.push(key) }, { element: document.body.appendChild(document.createElement("div")) });
  editor.commands.setContent({ type: "doc", content });
  return editor;
}
const press = (editor: Editor, key: string, more: KeyboardEventInit = {}) => {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more });
  editor.view.dom.dispatchEvent(event);
  return event.defaultPrevented;
};
const write = (editor: Editor, value: string) => editor.view.dispatch(editor.state.tr.insertText(value));
/** The end of the text `value`. */
function caret(editor: Editor, value: string) {
  let at = 0;
  editor.state.doc.descendants((node, pos) => void (node.isTextblock && node.textContent === value && (at = pos + 1 + value.length)));
  editor.commands.setTextSelection(at);
}
const here = (editor: Editor) => `${editor.state.selection.$from.node(Math.min(2, editor.state.selection.$from.depth)).type.name}:${editor.state.selection.$from.parent.textContent}`;
const rows = (editor: Editor) => (editor.getJSON().content ?? []).map((node) => (node.type === "cueBlock" ? node.content!.map((part) => JSON.stringify(part).match(/"text":"[^"]*"/g)?.map((item) => item.slice(8, -1)).join("/") ?? "").join("|") : node.type));
const hidden = (editor: Editor) => [...editor.view.dom.querySelectorAll(".cue-notes")].map((part) => part.classList.contains("cue-hidden"));

test("Tab and Enter go from question to notes and on to a new row; Shift+Tab goes back", () => {
  const editor = open(row("1", "Why", "Moon"));
  caret(editor, "Why");
  press(editor, "Tab");
  assert.equal(here(editor), "cueNotes:Moon");
  press(editor, "Tab", { shiftKey: true });
  assert.equal(here(editor), "cuePrompt:Why");
  press(editor, "Enter");
  assert.equal(here(editor), "cueNotes:Moon");
  caret(editor, "Moon");
  press(editor, "Tab");
  assert.equal(here(editor), "cuePrompt:");
  write(editor, "How");
  press(editor, "Tab");
  write(editor, "Twice");
  press(editor, "Enter"); // a second line of the notes
  assert.equal(here(editor), "cueNotes:");
  press(editor, "Enter"); // Enter on that empty line: the next row
  assert.deepEqual(rows(editor), ["Why|Moon", "How|Twice", "|"]);
  assert.equal(here(editor), "cuePrompt:");
  press(editor, "Enter"); // and on an empty row: out
  assert.deepEqual(rows(editor), ["Why|Moon", "How|Twice", "paragraph"]);
  editor.destroy();
});

test("in the middle of the notes Tab is a tab, and Escape then Tab is left to the browser", () => {
  const editor = open(row("1", "Why", "Moon"));
  caret(editor, "Moon");
  editor.commands.setTextSelection(editor.state.selection.from - 2);
  press(editor, "Tab");
  assert.equal(editor.state.selection.$from.parent.textContent, "Mo\ton");
  press(editor, "Escape");
  assert.equal(press(editor, "Tab"), false);
  assert.equal(editor.state.selection.$from.parent.textContent, "Mo\ton");
  editor.destroy();
});

test("hiding changes nothing in the note or in undo, and gives nothing away", () => {
  const editor = open(row("1", "Why", "Moon"), row("2", "How", "Twice"), { type: "paragraph" }, row("3", "Other", "Sun"));
  const before = [JSON.stringify(editor.getJSON()), history(editor).canUndo];
  const [first, second] = [0, editor.state.doc.child(0).nodeSize];
  caret(editor, "Twice"); // the caret is in what gets hidden
  recall(editor.view, first, true);
  assert.deepEqual(hidden(editor), [true, true, false], "the rows that stand together, no others");
  assert.equal(here(editor), "cuePrompt:How");
  assert.deepEqual([JSON.stringify(editor.getJSON()), history(editor).canUndo], before);
  // Tab from a question with a hidden answer goes by it.
  caret(editor, "Why");
  press(editor, "Tab");
  assert.equal(here(editor), "cuePrompt:How");
  assert.deepEqual(hidden(editor), [true, true, false]);
  // A drag by the handle carries the question only, and the note keeps everything.
  assert.deepEqual([shownText(editor.state, first), shownText(editor.state, second)], ["Why", "How"]);
  assert.equal(JSON.stringify(editor.getJSON()), before[0]);
  // Cut would delete a hidden answer: refused. Copy leaves them out and says so.
  const copied = (type: string) => {
    const event = new Event(type, { bubbles: true, cancelable: true });
    Object.assign(event, { clipboardData: { clearData() {}, setData() {}, getData: () => "" } });
    editor.view.dom.dispatchEvent(event);
    return event.defaultPrevented;
  };
  editor.commands.selectAll();
  said.length = 0;
  assert.equal(copied("cut"), true);
  assert.deepEqual([said, JSON.stringify(editor.getJSON())], [["editor.cue.cut"], before[0]]);
  const taken = () => editor.view.serializeForClipboard(editor.state.selection.content()).text.replace(/\s+/g, " ").trim();
  said.length = 0;
  copied("copy");
  assert.deepEqual(said, ["editor.cue.copy"]);
  assert.equal(taken(), "Why How Other Sun");
  flip(editor.view, second);
  assert.deepEqual(hidden(editor), [true, false, false]);
  flip(editor.view, second);
  assert.deepEqual(hidden(editor), [true, true, false]);
  recall(editor.view, second, false);
  assert.deepEqual(hidden(editor), [false, false, false]);
  said.length = 0;
  copied("copy");
  assert.deepEqual(said, []);
  editor.destroy();
});

test("a row that joins a recalled block follows it; Backspace in empty notes goes back to the question", () => {
  const editor = open(row("1", "Why", "Moon"));
  recall(editor.view, 0, true);
  editor.commands.insertContentAt(editor.state.doc.content.size, row("2", "How", "Twice")); // as from another device, or a copy
  assert.deepEqual(hidden(editor), [true, true]);
  editor.commands.insertContentAt(editor.state.doc.content.size, row("3", "New", ""));
  assert.deepEqual(hidden(editor), [true, true, false]);
  caret(editor, "New");
  press(editor, "Tab");
  write(editor, "x");
  assert.deepEqual(hidden(editor), [true, true, false], "what is being written stays in sight");
  editor.view.dispatch(editor.state.tr.delete(editor.state.selection.from - 1, editor.state.selection.from));
  press(editor, "Backspace");
  assert.equal(here(editor), "cuePrompt:New");
  editor.destroy();
});

test("there is no invisible place between or inside rows", () => {
  const editor = open(row("1", "Why", "Moon"), row("2", "How", "Twice"));
  const shape = rows(editor);
  const between = editor.state.doc.child(0).nodeSize;
  assert.equal(GapCursor.valid(editor.state.doc.resolve(between + 1)), false);
  caret(editor, "Moon");
  editor.view.dispatch(editor.state.tr.setSelection(new GapCursor(editor.state.doc.resolve(between))));
  assert.equal(here(editor), "cuePrompt:How");
  editor.view.dispatch(editor.state.tr.setSelection(new GapCursor(editor.state.doc.resolve(between))));
  assert.equal(here(editor), "cueNotes:Moon");
  assert.deepEqual(rows(editor), shape);
  editor.destroy();
});
