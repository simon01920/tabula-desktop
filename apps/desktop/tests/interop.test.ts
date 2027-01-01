// What the editor writes and what `tabula-notes` reads: this makes tests/fixtures/notes/*.json, and crates/tabula-notes/tests/editor.rs reads
// them with the real check. After a change of the editor or the schema: UPDATE_FIXTURES=1 node --test tests/interop.test.ts
import "./dom.ts";
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { test } from "node:test";
import type { Editor } from "@tiptap/core";
import { TextSelection } from "@tiptap/pm/state";
import * as Y from "yjs";
import type { Operation, OpenedNote } from "../src/lib/editor/store.ts";

const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { contentOf, createEditor } = await import("../src/lib/editor/editor.ts");
const { MemoryStore } = await import("./memory.ts");
const { fromBase64 } = await import("../src/lib/editor/store.ts");
const { NoteSession } = await import("../src/lib/editor/session.ts");
const { addLine, apply, duplicate, move, place, remove, turnInto } = await import("../src/lib/editor/actions.ts");
const { encode, everyBlock } = await import("./fixtures.ts");

const words = { words: (key: string) => key };
const folder = new URL("../../../tests/fixtures/notes/", import.meta.url);
type Fixture = { updates: string[]; content: unknown };

/** An editing session, the same one every time for the same `seed`. */
async function session(seed: number): Promise<Fixture> {
  const random = (below: number) => (seed = (seed * 48_271) % 2_147_483_647) % below;
  const store = new MemoryStore();
  store.add({ id: "page", title: "" }, encode(schemaOf(blocks(words)), everyBlock()));
  const opened = (await store.openNote("page")) as Extract<OpenedNote, { status: "editor" }>;
  const note = new NoteSession(store, "page", opened, {}, 1);
  const updates = [...opened.updates];
  const write = store.writeNote.bind(store);
  store.writeNote = async (id: string, first: number, operations: Operation[]) => (updates.push(...operations.map(({ update }) => update)), write(id, first, operations));
  const editor = createEditor(note.doc, { ...words, restructured: () => void note.flush() }, { element: document.createElement("div") });
  const kinds = ["text", "heading1", "bullets", "numbers", "checklist", "quote", "callout", "code", "toggle"] as const;
  const steps: ((editor: Editor) => unknown)[] = [
    ({ state, view }) => view.dispatch(state.tr.insertText(["tide ", "é", "👩‍🔬", "かな"][random(4)])),
    (editor) => apply(editor, move(random(2) ? 1 : -1)),
    (editor) => apply(editor, duplicate()),
    (editor) => apply(editor, remove()),
    (editor) => apply(editor, addLine("below")),
    (editor) => turnInto(editor, kinds[random(kinds.length)]),
    (editor) => apply(editor, place(editor.schema.nodes.blockMath.create({ latex: "x" }))),
    (editor) => editor.commands.toggleBold(),
    (editor) => editor.commands.toggleCode(),
    (editor) => editor.commands.undo(),
    (editor) => editor.commands.redo(),
    ({ view }) => view.pasteHTML("<h2>Pasted</h2><ul><li>one</li></ul><table><tr><td>a</td></tr></table>"),
  ];
  for (let step = 0; step < 40; step++) {
    const { doc, tr } = editor.state;
    // No caret stands in the middle of a character (EDITOR §8 H11).
    const place = () => {
      const $at = doc.resolve(random(doc.content.size));
      return /^[\udc00-\udfff]/.test($at.nodeAfter?.text ?? "") ? doc.resolve($at.pos + 1) : $at;
    };
    editor.view.dispatch(tr.setSelection(TextSelection.between(place(), place())));
    if (random(3)) editor.commands.setTextSelection(editor.state.selection.head);
    steps[random(steps.length)](editor);
    editor.state.doc.check();
    await note.flush();
  }
  const content = contentOf(note.doc);
  await note.close();
  editor.destroy();
  return { updates, content };
}

test("the notes that the Rust side reads are what this editor writes and shows", async () => {
  if (process.env.UPDATE_FIXTURES) {
    mkdirSync(folder, { recursive: true });
    for (const seed of [1, 2, 3, 4, 5, 6]) writeFileSync(new URL(`editing-${seed}.json`, folder), `${JSON.stringify(await session(seed))}\n`);
  }
  for (const seed of [1, 2, 3, 4, 5, 6]) {
    const { updates, content } = JSON.parse(readFileSync(new URL(`editing-${seed}.json`, folder), "utf8")) as Fixture;
    const doc = new Y.Doc();
    for (const update of updates) Y.applyUpdate(doc, fromBase64(update));
    assert.deepEqual(contentOf(doc), content);
    const editor = createEditor(doc, words, { element: document.createElement("div") });
    editor.state.doc.check();
    assert.deepEqual(contentOf(doc), content, "opening changes nothing");
    editor.destroy();
  }
  // They must cover today's schema: a new block or attribute has to be in the fixture before Rust can be asked about it.
  const newest = await session(1);
  const names = (value: unknown) => new Set(JSON.stringify(value).match(/"type":"\w+"|"\w+":/g));
  const kept = names([1, 2, 3, 4, 5, 6].map((seed) => (JSON.parse(readFileSync(new URL(`editing-${seed}.json`, folder), "utf8")) as Fixture).content));
  assert.deepEqual([...names(newest.content)].filter((name) => !kept.has(name)), []);
});
