// From the review of the cue column (docs/reviews/2027-01-02-cue.md): two devices, the shared document, and deleting rows.
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Editor } from "@tiptap/core";
import * as Y from "yjs";

const { createEditor } = await import("../src/lib/editor/editor.ts");
const { flip, recall } = await import("../src/lib/editor/blocks/cue/cue.ts");

const line = (value: string) => ({ type: "paragraph", content: [{ type: "text", text: value }] });
const row = (question: string, notes: string) => ({ type: "cueBlock", content: [{ type: "cuePrompt", content: [{ type: "text", text: question }] }, { type: "cueNotes", content: [line(notes)] }] });
const open = (doc: Y.Doc) => createEditor(doc, { words: (key: string) => key }, { element: document.body.appendChild(document.createElement("div")) });
const press = (editor: Editor, key: string) => editor.view.dom.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
function caret(editor: Editor, value: string, isEnd = true) {
  editor.state.doc.descendants((node, pos) => void (node.isTextblock && node.textContent === value && editor.commands.setTextSelection(pos + 1 + (isEnd ? value.length : 0))));
}
const hidden = (editor: Editor) => [...editor.view.dom.querySelectorAll(".cue-notes")].map((part) => part.classList.contains("cue-hidden"));

test("looking writes nothing into the shared document, and another device's edits neither show nor end the hiding", () => {
  const [here, there] = [new Y.Doc(), new Y.Doc()];
  here.on("update", (change, origin) => origin !== "wire" && Y.applyUpdate(there, change, "wire"));
  there.on("update", (change, origin) => origin !== "wire" && Y.applyUpdate(here, change, "wire"));
  const [mine, other] = [open(here), open(there)];
  mine.commands.setContent({ type: "doc", content: [row("Q1", "A1"), row("Q2", "A2")] });
  const before = Y.encodeStateAsUpdate(here);
  recall(mine.view, 0, true);
  flip(mine.view, 0);
  recall(mine.view, 0, false);
  assert.deepEqual(Y.encodeStateAsUpdate(here), before);
  recall(mine.view, 0, true);
  assert.deepEqual([hidden(mine), hidden(other)], [[true, true], [false, false]]);
  caret(other, "A1");
  other.view.dispatch(other.state.tr.insertText(" more"));
  press(other, "Enter");
  assert.match(mine.getText(), /A1 more/);
  assert.deepEqual(hidden(mine), [true, true]);
  mine.destroy();
  other.destroy();
});

test("Backspace after a row first selects it, then deletes it, and one undo brings it back", async () => {
  const editor = open(new Y.Doc());
  editor.commands.setContent({ type: "doc", content: [row("Q1", "A1"), line("end")] });
  await new Promise((done) => setTimeout(done, 600)); // undo joins what follows within half a second
  const before = editor.state.doc.toString();
  caret(editor, "end", false);
  press(editor, "Backspace");
  assert.equal(editor.state.doc.toString(), before);
  press(editor, "Backspace");
  assert.equal(editor.state.doc.childCount, 1);
  editor.commands.undo();
  assert.equal(editor.state.doc.toString(), before);
  editor.destroy();
});
