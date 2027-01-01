// The note editor without a window: schema, saving, block commands, Markdown shortcuts. Pasting: paste.test.ts.
import "./dom.ts";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { Editor } from "@tiptap/core";
import { NodeSelection, TextSelection } from "@tiptap/pm/state";
import * as Y from "yjs";
import type { OpenedNote, Operation } from "../src/lib/editor/store.ts";

const { blocks, foreign, RESERVED, schemaOf } = await import("../src/lib/editor/schema.ts");
const { render } = await import("../src/lib/editor/reader.ts");
const { contentOf, createEditor, endComposition, freeze, history, lock } = await import("../src/lib/editor/editor.ts");
const { MemoryStore } = await import("./memory.ts");
const { toBase64 } = await import("../src/lib/editor/store.ts");
const { FIELD, NoteSession } = await import("../src/lib/editor/session.ts");
const { addLine, apply, duplicate, kindOf, lifted, move, place, remove, span, turnInto, unitAt, whyNot } = await import("../src/lib/editor/actions.ts");
const { encode, everyBlock, id, literature, longNote } = await import("./fixtures.ts");

const words = { words: (key: string) => key };
const schema = schemaOf(blocks(words));
type Json = ReturnType<typeof everyBlock>;
const doc = (...content: Json[]): Json => ({ type: "doc", content });
const p = (text = "", type = "paragraph", attrs?: Record<string, unknown>): Json => ({ type, attrs, ...(text ? { content: [{ type: "text", text }] } : {}) });
const list = (type: string, item: string, ...texts: string[]): Json => ({ type, content: texts.map((text) => ({ type: item, content: [p(text)] })) });

type Editable = Extract<OpenedNote, { status: "editor" }>;
const from = (update: Uint8Array) => ({ updates: [toBase64(update)] });
const batches = async (store: InstanceType<typeof MemoryStore>) => (await store.noteHistory("page")).points.length;
async function open(json: Json, store = new MemoryStore(), page = "page") {
  if (!(await store.page(page))) store.add({ id: page, title: "T" }, encode(schema, json));
  const opened = (await store.openNote(page)) as Editable;
  const states: string[] = [];
  const session = new NoteSession(store, page, opened, { onstate: (state) => states.push(state) }, 1);
  const said: string[] = [];
  const retasked: [string, boolean][] = [];
  const editor = createEditor(session.doc, { ...words, page, quietly: session.quietly, say: (key) => said.push(key), retask: (task, isBack) => retasked.push([task, isBack]) }, { element: document.body.appendChild(document.createElement("div")) });
  return { store, session, editor, states, said, retasked };
}
const plain = (editor: Editor) => {
  const strip = (node: Json): unknown => (node.text !== undefined ? node.text : node.content ? { [node.type]: node.content.map(strip) } : node.type);
  return (editor.getJSON().content as Json[]).map(strip);
};
const texts = (editor: Editor) => {
  const all: string[] = [];
  editor.state.doc.descendants((node) => void (node.isTextblock && all.push(node.textContent)));
  return all;
};
/** The caret in the text block with these words. */
function caret(editor: Editor, words: string, at: "start" | "end" = "end") {
  let pos = -1;
  editor.state.doc.descendants((node, start) => void (node.isTextblock && node.textContent === words && pos < 0 && (pos = start + 1 + (at === "end" ? node.content.size : 0))));
  assert.ok(pos >= 0, `no block "${words}"`);
  editor.commands.setTextSelection(pos);
}
function select(editor: Editor, from: string, to: string) {
  caret(editor, from, "start");
  const start = editor.state.selection.from;
  caret(editor, to);
  editor.commands.setTextSelection({ from: start, to: editor.state.selection.to });
}
/** As the browser's input reaches ProseMirror. */
function type(editor: Editor, text: string) {
  for (const key of text) {
    const { from, to } = editor.state.selection;
    if (!editor.view.someProp("handleTextInput", (handle) => handle(editor.view, from, to, key, () => editor.state.tr.insertText(key, from, to)))) editor.view.dispatch(editor.state.tr.insertText(key, from, to));
  }
}
const press = (editor: Editor, key: string, more: KeyboardEventInit = {}) => {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more });
  editor.view.dom.dispatchEvent(event);
  return event.defaultPrevented;
};

const table = new URL("../../../docs/specs/EDITOR_SCHEMA.md", import.meta.url);
test("the schema is the table of EDITOR_SCHEMA.md, name by name", () => {
  const rows = (name: string) =>
    readFileSync(table, "utf8").split(`<!-- schema:${name} -->`)[1].split("<!-- /schema")[0].trim().split("\n").slice(2)
      .map((row) => row.replaceAll("\\|", "¦").split("|").slice(1, -1).map((cell) => cell.trim().replaceAll("`", "").replaceAll("¦", "|")));
  const namesOf = (cell: string) => (cell === "-" ? [] : cell.split(" ").flatMap((name) => (name === "+B" ? ["blockId", "aiMade", "sourceBlockIds", "sourceSegments"] : [name.split(":")[0]]))).sort();
  const attributes = (attrs: object | null | undefined) => Object.keys(attrs ?? {}).sort();
  const nodes = rows("nodes").map(([name, group, content, attrs]) => ({ name, group: group === "-" ? "" : group, content: content === "-" ? "" : content, attrs: namesOf(attrs) }));
  const ours = Object.values(schema.nodes).map(({ name, spec }) => ({ name, group: (spec.group ?? "").replace(/ list$/, ""), content: spec.content ?? "", attrs: attributes(spec.attrs) }));
  const byName = (a: { name: string }, b: { name: string }) => (a.name < b.name ? -1 : 1);
  assert.deepEqual(ours.sort(byName), nodes.sort(byName));
  const marks = rows("marks").map(([name, attrs]) => ({ name, attrs: namesOf(attrs) }));
  assert.deepEqual(Object.values(schema.marks).map(({ name, spec }) => ({ name, attrs: attributes(spec.attrs) })).sort(byName), marks.sort(byName));
});

test("an absent attribute means the default of EDITOR_SCHEMA.md §2", () => {
  const stated: Record<string, unknown> = { level: 1, checked: false, start: 1, colspan: 1, rowspan: 1, latex: "", kind: "note" };
  for (const { name, spec } of Object.values(schema.nodes)) for (const [key, { default: value }] of Object.entries(spec.attrs ?? {})) assert.equal(value ?? null, stated[key] ?? null, `${name}.${key}`);
});

test("the fixture holds every block, attribute and mark", () => {
  const missing = new Set([...Object.values(schema.nodes).flatMap(({ name, spec }) => [name, ...Object.keys(spec.attrs ?? {}).map((key) => `${name}.${key}`)]), ...Object.keys(schema.marks)]);
  const visit = (node: Json) => {
    missing.delete(node.type);
    for (const [key, value] of Object.entries(node.attrs ?? {})) if (value !== null) missing.delete(`${node.type}.${key}`);
    for (const mark of node.marks ?? []) missing.delete(mark.type);
    node.content?.forEach(visit);
  };
  visit(everyBlock());
  // The three about sources are on two paragraphs and a mind map; they are the same attribute everywhere.
  assert.deepEqual([...missing].filter((name) => !/\.(aiMade|sourceBlockIds|sourceSegments)$/.test(name)), []);
});

test("every block: open, save, reopen and save again changes nothing", async () => {
  const wanted = schema.nodeFromJSON(everyBlock()).toJSON();
  const { store, session, editor, states } = await open(everyBlock());
  assert.deepEqual(editor.getJSON(), wanted);
  assert.equal(await session.close(), true);
  editor.destroy();
  assert.deepEqual([await batches(store), states], [0, []], "opening wrote something");

  const again = await open(everyBlock(), store);
  caret(again.editor, "The end");
  type(again.editor, "!");
  assert.equal(await again.session.close(), true);
  again.editor.destroy();
  const third = await open(everyBlock(), store);
  const expected = schema.nodeFromJSON(JSON.parse(JSON.stringify(wanted).replace("The end", "The end!"))).toJSON();
  assert.deepEqual(third.editor.getJSON(), expected);
  assert.equal(foreign(contentOf(third.session.doc), schema), undefined);
  // From a snapshot alone.
  const fourth = new MemoryStore();
  fourth.add({ id: "page", title: "T" }, Y.encodeStateAsUpdate(third.session.doc));
  const last = await open(everyBlock(), fourth);
  assert.deepEqual(last.editor.getJSON(), expected);
  third.editor.destroy();
  last.editor.destroy();
});

test("reserved blocks are moved, copied and deleted as one, and stay as they were", async () => {
  for (const name of [...RESERVED, "homeworkBlock", "image", "fileAttachment", "embedBlock", "pageBreak"]) {
    const block = everyBlock().content!.find((item) => item.type === name)!;
    const { editor, said } = await open(doc(p("before"), block, p("after")));
    const find = () => editor.getJSON().content!.find((item) => item.type === name);
    const first = find();
    caret(editor, "before");
    type(editor, " it");
    caret(editor, "after", "start");
    press(editor, "Enter");
    assert.deepEqual(find(), first, `${name}: edits around it`);
    let pos = 0;
    editor.state.doc.forEach((node, start) => void (node.type.name === name && (pos = start)));
    editor.view.dispatch(editor.state.tr.setSelection(NodeSelection.create(editor.state.doc, pos)));
    assert.ok(apply(editor, move(-1)));
    assert.deepEqual(editor.getJSON().content![0], first, `${name}: moved`);
    if (name === "inkBlock") {
      apply(editor, duplicate());
      assert.deepEqual([editor.getJSON().content!.filter((item) => item.type === name), said], [[first], ["editor.ink.copy"]], "a drawing has one place");
      editor.destroy();
      continue;
    }
    assert.ok(apply(editor, duplicate()));
    const [one, two] = editor.getJSON().content!;
    assert.deepEqual(one, first);
    const bare = (value: unknown) => JSON.stringify(value).replace(/"blockId":"[^"]+"/g, '""');
    assert.equal(bare(two), bare(first), `${name}: copied`);
    assert.notEqual(two.attrs!.blockId, first!.attrs!.blockId);
    assert.ok(apply(editor, remove()));
    assert.ok(editor.commands.undo() && editor.commands.undo() && editor.commands.undo(), `${name}: undo`);
    assert.deepEqual(find(), first, `${name}: undone`);
    editor.destroy();
  }
});

test("block IDs: none while typing or on opening, one each after a structural edit, new ones for copies", async () => {
  const { editor, session } = await open(doc(p("one"), p("two")));
  const ids = () => editor.getJSON().content!.map((node) => node.attrs?.blockId ?? null);
  caret(editor, "one");
  type(editor, " more");
  assert.deepEqual(ids(), [null, null]);
  press(editor, "Enter");
  assert.equal(new Set(ids()).size, 3);
  assert.ok(ids().slice(0, 2).every((value) => /^[0-9A-F-]{36}$/.test(value)));
  assert.equal(ids()[2], null, "not touched, not written");
  // A remote change gets none from us.
  const before = Y.encodeStateVector(session.doc);
  const other = new Y.Doc();
  Y.applyUpdate(other, Y.encodeStateAsUpdate(session.doc));
  const line = new Y.XmlElement("paragraph");
  line.insert(0, [new Y.XmlText("remote")]);
  other.getXmlFragment(FIELD).push([line]);
  session.receive(from(Y.encodeStateAsUpdate(other, before)));
  assert.deepEqual([texts(editor).at(-1), ids().at(-1)], ["remote", null]);
  editor.destroy();
});

test("Markdown shortcuts", async () => {
  const cases: [typed: string, wanted: unknown[]][] = [
    ["# T", [{ heading: ["T"] }]],
    ["### T", [{ heading: ["T"] }]],
    ["- a", [{ bulletList: [{ listItem: [{ paragraph: ["a"] }] }] }]],
    ["* a", [{ bulletList: [{ listItem: [{ paragraph: ["a"] }] }] }]],
    ["1. a", [{ orderedList: [{ listItem: [{ paragraph: ["a"] }] }] }]],
    ["[ ] a", [{ taskList: [{ taskItem: [{ paragraph: ["a"] }] }] }]],
    ["> a", [{ blockquote: [{ paragraph: ["a"] }] }]],
    ["> [!warning] a", [{ callout: [{ paragraph: ["a"] }] }]],
    [">> a", [{ details: [{ detailsSummary: ["a"] }, { detailsContent: ["paragraph"] }] }]],
    ["--- a", ["horizontalRule", { paragraph: [" a"] }]],
    ["```python a", [{ codeBlock: ["a"] }]],
    ["**b** `c` ==h== ~~s~~", [{ paragraph: ["b", " ", "c", " ", "h", " ", "s"] }]],
    ["v $a_1$ x", [{ paragraph: ["v ", "inlineMath", " x"] }]],
    ["5 $ and 10 $ x", [{ paragraph: ["5 $ and 10 $ x"] }]],
    ["$$ ", ["blockMath"]],
    ["[!note] a", [{ paragraph: ["[!note] a"] }]],
  ];
  for (const [typed, wanted] of cases) {
    const { editor } = await open(doc(p()));
    editor.commands.setTextSelection(1);
    type(editor, typed);
    assert.deepEqual(plain(editor), wanted, typed);
    editor.destroy();
  }
  const { editor } = await open(doc(p()));
  editor.commands.setTextSelection(1);
  type(editor, "> [!exam-tip] ");
  assert.equal(editor.state.doc.firstChild!.attrs.kind, "exam-tip");
  editor.destroy();
  const code = await open(doc(p("", "codeBlock")));
  code.editor.commands.setTextSelection(1);
  type(code.editor, "# $a$ **b** ");
  assert.deepEqual(plain(code.editor), [{ codeBlock: ["# $a$ **b** "] }]);
  code.editor.destroy();
});

test("a shortcut is taken back with the characters that made it", async () => {
  const { editor } = await open(doc(p()));
  editor.commands.setTextSelection(1);
  type(editor, "# ");
  assert.deepEqual(plain(editor), ["heading"]);
  press(editor, "z", { ctrlKey: true });
  assert.deepEqual(plain(editor), [{ paragraph: ["# "] }]);
  editor.destroy();
});

test("Tab never leaves the text while the caret is in it: code, lines, lists", async () => {
  const code: Json = { type: "codeBlock", attrs: { language: "xml" }, content: [{ type: "text", text: "<ul>\n<li>\n\n</ul>" }] };
  const { editor } = await open(doc(p("one"), p("two"), code, list("bulletList", "listItem", "first")));
  const code$ = () => editor.state.doc.child(2).textContent;
  const at = editor.state.doc.child(0).nodeSize + editor.state.doc.child(1).nodeSize + 1;
  editor.commands.setTextSelection(at + 5);
  assert.ok(press(editor, "Tab"));
  assert.equal(code$(), "<ul>\n  <li>\n\n</ul>", "at the caret");
  assert.ok(press(editor, "Tab", { shiftKey: true }));
  assert.ok(press(editor, "Tab", { shiftKey: true }), "nothing to take away, and still not out of the block");
  assert.equal(code$(), "<ul>\n<li>\n\n</ul>");
  editor.commands.setTextSelection({ from: at + 2, to: at + 10 });
  press(editor, "Tab");
  assert.equal(code$(), "  <ul>\n  <li>\n\n</ul>", "the lines that are selected");
  assert.ok(!editor.state.selection.empty, "they stay selected");
  press(editor, "Tab", { shiftKey: true });
  editor.commands.undo();
  editor.commands.undo();
  assert.equal(code$(), "<ul>\n<li>\n\n</ul>");
  caret(editor, "one");
  assert.ok(press(editor, "Tab"));
  assert.equal(texts(editor)[0], "one\t");
  assert.ok(press(editor, "Tab", { shiftKey: true }));
  assert.ok(press(editor, "Tab", { shiftKey: true }));
  assert.equal(texts(editor)[0], "one");
  select(editor, "one", "two");
  press(editor, "Tab");
  assert.deepEqual(texts(editor).slice(0, 2), ["\tone", "\ttwo"], "every selected line");
  press(editor, "Tab", { shiftKey: true });
  assert.deepEqual(texts(editor).slice(0, 2), ["one", "two"]);
  caret(editor, "first");
  const before = JSON.stringify(editor.getJSON());
  assert.ok(press(editor, "Tab"), "the first item has nothing to go under, and the focus stays");
  assert.equal(JSON.stringify(editor.getJSON()), before);
  press(editor, "Escape");
  assert.equal(press(editor, "Tab"), false, "the way out for the keyboard");
  editor.destroy();
});

test("lists nest with Tab and Shift+Tab; Escape, then Tab leaves the editor", async () => {
  const { editor } = await open(doc(list("bulletList", "listItem", "a", "b")));
  caret(editor, "b");
  assert.ok(press(editor, "Tab"));
  assert.deepEqual(plain(editor), [{ bulletList: [{ listItem: [{ paragraph: ["a"] }, { bulletList: [{ listItem: [{ paragraph: ["b"] }] }] }] }] }]);
  assert.ok(press(editor, "Tab", { shiftKey: true }));
  assert.equal(editor.state.doc.firstChild!.childCount, 2);
  press(editor, "Escape");
  assert.equal(press(editor, "Tab"), false);
  assert.equal(editor.state.doc.firstChild!.childCount, 2);
  editor.destroy();
});

test("the keys of SHORTCUTS.md", async () => {
  const { editor } = await open(doc(p("line")));
  caret(editor, "line");
  const kind = () => kindOf(editor.state);
  // A Slovak keyboard: Shift with the digit row types the digit itself.
  for (const [key, keyCode, wanted] of [["1", 49, "heading1"], ["@", 50, "heading2"], ["3", 51, "heading3"], ["8", 56, "bullets"], ["9", 57, "checklist"], ["7", 55, "numbers"]] as const) {
    assert.ok(press(editor, key, { ctrlKey: true, shiftKey: true, keyCode }), key);
    assert.equal(kind(), wanted, key);
  }
  press(editor, "N", { ctrlKey: true, shiftKey: true, keyCode: 78 });
  assert.equal(kind(), "text");
  for (const key of ["1", "2", "3"]) assert.equal(press(editor, key, { ctrlKey: true, altKey: true, keyCode: 48 + Number(key) }), false, `Ctrl+Alt+${key} is AltGr`);
  assert.equal(press(editor, "c", { ctrlKey: true, altKey: true, keyCode: 67 }), false);
  editor.destroy();
});

test("blocks move by keyboard, out of a list at its edge, and the caret goes along", async () => {
  const { editor } = await open(doc(p("one"), list("bulletList", "listItem", "a", "b"), p("two")));
  const up = () => press(editor, "ArrowUp", { altKey: true, shiftKey: true });
  const down = () => press(editor, "ArrowDown", { altKey: true, shiftKey: true });
  const first = editor.getJSON();
  caret(editor, "b");
  up();
  assert.deepEqual(texts(editor), ["one", "b", "a", "two"]);
  assert.equal(editor.state.selection.$from.parent.textContent, "b");
  up();
  assert.deepEqual(plain(editor).map((item) => Object.keys(item as object)[0]), ["bulletList", "paragraph", "bulletList", "paragraph"]);
  assert.equal(editor.state.selection.$from.parent.textContent, "b");
  up();
  assert.deepEqual(texts(editor), ["b", "one", "a", "two"], "nothing above");
  down();
  down();
  assert.deepEqual(texts(editor), ["one", "a", "b", "two"]);
  while (history(editor).canUndo) editor.commands.undo();
  assert.deepEqual(editor.getJSON(), first);
  editor.destroy();
});

test("several selected blocks move, copy and go together", async () => {
  const { editor } = await open(doc(p("one"), p("two"), p("three"), p("four")));
  select(editor, "two", "three");
  assert.ok(apply(editor, move(-1)));
  assert.deepEqual(texts(editor), ["two", "three", "one", "four"]);
  assert.ok(apply(editor, duplicate()));
  assert.deepEqual(texts(editor), ["two", "three", "two", "three", "one", "four"]);
  assert.ok(apply(editor, remove()));
  assert.deepEqual(texts(editor), ["two", "three", "one", "four"]);
  select(editor, "two", "four");
  assert.ok(apply(editor, remove()));
  assert.deepEqual(plain(editor), ["paragraph"], "a note is never without a line");
  editor.destroy();
  const mixed = await open(doc(p("x"), list("bulletList", "listItem", "a", "b"), p("y")));
  select(mixed.editor, "b", "y");
  const range = span(mixed.editor.state)!;
  assert.deepEqual([range.from, range.to], [3, mixed.editor.state.doc.content.size], "from a list to a line: the whole list");
  mixed.editor.destroy();
});

test("turn into: every kind from every kind keeps the text, and the ID when nobody else has it", async () => {
  const kinds = ["text", "heading1", "heading2", "heading3", "bullets", "numbers", "checklist", "quote", "callout", "code", "toggle"] as const;
  for (const from of kinds) {
    for (const to of kinds) {
      const { editor } = await open(doc(p("before", "paragraph", { blockId: id(1) }), p("line", "paragraph", { blockId: id(2) })));
      caret(editor, "line");
      turnInto(editor, from);
      assert.equal(kindOf(editor.state), from, `text → ${from}`);
      turnInto(editor, to);
      assert.equal(kindOf(editor.state), to, `${from} → ${to}`);
      assert.ok(texts(editor).includes("line"), `${from} → ${to} lost the text`);
      assert.ok(JSON.stringify(editor.getJSON()).includes(id(2)), `${from} → ${to} lost the ID`);
      editor.state.doc.check();
      editor.destroy();
    }
  }
});

test("new blocks: in place of an empty line, else below, with a line to go on", async () => {
  const make = (editor: Editor, name: string, attrs = {}) => apply(editor, place(editor.schema.nodes[name].createAndFill(attrs)!));
  const { editor } = await open(doc(p("one"), p()));
  editor.commands.setTextSelection(editor.state.doc.content.size - 1);
  assert.ok(make(editor, "horizontalRule"));
  assert.deepEqual(plain(editor), [{ paragraph: ["one"] }, "horizontalRule", "paragraph"]);
  caret(editor, "one", "start");
  assert.ok(make(editor, "blockMath", { latex: "x" }));
  assert.deepEqual(plain(editor), [{ paragraph: ["one"] }, "blockMath", "horizontalRule", "paragraph"]);
  editor.destroy();
  const inner = await open(doc(list("bulletList", "listItem", "a"), { type: "callout", content: [p("c")] }));
  caret(inner.editor, "a");
  assert.ok(make(inner.editor, "pageBreak"), "only at the top level: goes below the list");
  assert.deepEqual(plain(inner.editor)[1], "pageBreak");
  caret(inner.editor, "c");
  assert.ok(apply(inner.editor, addLine("above")));
  assert.equal(inner.editor.state.selection.$from.parent.content.size, 0);
  inner.editor.state.doc.check();
  inner.editor.destroy();
});

test("a dragged list item lands between blocks in a list of its own kind, and in another list as an item", async () => {
  for (const [target, wanted] of [["head", ["orderedList", "heading", "orderedList"]], ["x", ["heading", "orderedList", "bulletList"]]] as const) {
    const { editor } = await open(doc(p("head", "heading", { level: 2 }), list("orderedList", "listItem", "a", "b"), list("bulletList", "listItem", "x", "y")));
    caret(editor, target, "start");
    const pos = editor.state.selection.from + 1;
    caret(editor, "b");
    const range = span(editor.state)!;
    editor.commands.setNodeSelection(range.from);
    editor.view.dragging = lifted(editor.state, range) as never;
    editor.view.posAtCoords = () => ({ pos, inside: -1 });
    const event = Object.assign(new Event("drop", { bubbles: true, cancelable: true }), { clientX: 1, clientY: 1, dataTransfer: { getData: () => "" } });
    editor.view.dom.dispatchEvent(event);
    editor.state.doc.check();
    assert.deepEqual(plain(editor).map((item) => Object.keys(item as object)[0]).slice(0, 3), wanted, target);
    assert.deepEqual(texts(editor).sort(), ["a", "b", "head", "x", "y"], target);
    editor.destroy();
  }
});

test("what each place does not allow (EDITOR §3)", async () => {
  const { editor } = await open(everyBlock());
  const at = (words: string, group: Parameters<typeof whyNot>[1]) => (caret(editor, words), whyNot(editor.state, group));
  assert.equal(at("a = 1", "marks"), "editor.why.code");
  assert.equal(at("What is a tide?", "lists"), "editor.why.toggle");
  assert.equal(at("What is a tide?", "marks"), undefined);
  assert.equal(at("low", "table"), "editor.why.table");
  assert.equal(at("low", "marks"), undefined);
  assert.equal(at("The end", "insert"), undefined);
  let quiz = 0;
  editor.state.doc.forEach((node, pos) => void (node.type.name === "quizBlock" && (quiz = pos)));
  editor.commands.setNodeSelection(quiz);
  assert.equal(whyNot(editor.state, "style"), "editor.why.block");
  assert.equal(unitAt(editor.state.doc, quiz)?.node.type.name, "quizBlock");
  editor.destroy();
});

test("across blocks: from a heading through a list, a toggle and a table into code, bold and delete are undone exactly", async () => {
  const json = everyBlock();
  const { editor } = await open(json);
  const first = editor.getJSON();
  select(editor, "Second", "a = 1");
  editor.commands.toggleBold();
  editor.state.doc.check();
  editor.commands.undo();
  assert.deepEqual(editor.getJSON(), first);
  let end = 0;
  editor.state.doc.descendants((node, pos) => void (node.type.name === "codeBlock" && node.attrs.language === "python" && (end = pos + 5)));
  editor.view.dispatch(editor.state.tr.setSelection(TextSelection.create(editor.state.doc, 20, end)));
  editor.commands.deleteSelection();
  editor.state.doc.check();
  editor.commands.undo();
  assert.deepEqual(editor.getJSON(), first);
  editor.destroy();
});

test("Ctrl+Z stays in the note when it has nothing left to undo: neither the web view nor the planner gets it (SHORTCUTS §2)", async () => {
  const { editor } = await open(doc(p("one")));
  const heard: string[] = [];
  const planner = (event: KeyboardEvent) => void (event.defaultPrevented || heard.push(event.key)); // as Frame.svelte listens
  window.addEventListener("keydown", planner);
  caret(editor, "one");
  type(editor, "x");
  for (const [key, wanted] of [["z", "one"], ["z", "one"], ["z", "one"], ["y", "onex"], ["y", "onex"]] as const) {
    assert.ok(press(editor, key, { ctrlKey: true }));
    assert.deepEqual([texts(editor), heard], [[wanted], []]);
  }
  window.removeEventListener("keydown", planner);
  editor.destroy();
});

test("undo takes back what was typed here, never what another device wrote", async () => {
  const { editor, session } = await open(doc(p("one")));
  caret(editor, "one");
  type(editor, "x");
  const other = new Y.Doc();
  Y.applyUpdate(other, Y.encodeStateAsUpdate(session.doc));
  const line = new Y.XmlElement("paragraph");
  line.insert(0, [new Y.XmlText("remote")]);
  other.getXmlFragment(FIELD).push([line]);
  session.receive(from(Y.encodeStateAsUpdate(other)));
  editor.commands.undo();
  assert.deepEqual(texts(editor), ["one", "remote"]);
  assert.equal(editor.commands.undo(), false);
  editor.destroy();
});

test("saved only when the store has said so; a failed batch is sent again as it is", async () => {
  const store = new MemoryStore();
  const write = store.writeNote.bind(store);
  const sent: string[] = [];
  let fails = 1;
  let release = () => {};
  store.writeNote = async (session, first, operations) => {
    sent.push(operations[0].id);
    if (fails-- > 0) throw { code: "storageUnavailable" };
    await new Promise<void>((done) => (release = done));
    return write(session, first, operations);
  };
  const { editor, session, states } = await open(doc(p("one")), store);
  caret(editor, "one");
  type(editor, "x");
  assert.deepEqual(states, ["saving"]);
  assert.equal(await session.close(), false, "it could not be stored");
  assert.deepEqual([states, await batches(store)], [["saving", "failed"], 0]);
  const flushed = session.flush();
  await new Promise((done) => setTimeout(done));
  assert.equal(states.at(-1), "failed", "not saved before the answer");
  release();
  await flushed;
  assert.deepEqual([states.at(-1), sent[0] === sent[1], await batches(store)], ["saved", true, 1]);
  assert.equal(await session.close(), true);
  editor.destroy();
});

test("batches go in their order and by number, at most 32 at a time, also when an answer got lost", async () => {
  const store = new MemoryStore();
  const write = store.writeNote.bind(store);
  const calls: [number, number][] = [];
  let mode: "down" | "deaf" | "up" = "down";
  store.writeNote = async (session: string, first: number, operations: Operation[]) => {
    if (mode === "down") throw { code: "storageUnavailable" };
    calls.push([first, operations.length]);
    const answer = await write(session, first, operations);
    if (mode === "deaf") throw { code: "storageUnavailable" };
    return answer;
  };
  const { editor, session } = await open(doc(p("one")), store);
  caret(editor, "one");
  for (let i = 0; i < 40; i++) {
    type(editor, "x");
    await session.flush();
  }
  mode = "deaf"; // stored, but nobody heard it
  await session.flush();
  mode = "up";
  await session.flush();
  assert.deepEqual(calls, [[0, 32], [0, 32], [32, 8]]);
  assert.equal(await batches(store), 40, "none twice");
  assert.equal(session.state, "saved");
  const again = await open(doc(), store);
  assert.deepEqual(texts(again.editor), [`one${"x".repeat(40)}`]);
  for (const item of [editor, again.editor]) item.destroy();
});

test("a session that Rust has ended is begun anew, with everything that is not stored and nothing twice", async () => {
  const store = new MemoryStore();
  const { editor, session } = await open(doc(p("one"), p("two")), store);
  caret(editor, "one");
  type(editor, "a");
  await session.flush();
  store.endSessions();
  type(editor, "b");
  caret(editor, "two");
  editor.commands.deleteNode("paragraph");
  await session.flush();
  assert.equal(session.state, "saved");
  type(editor, "c");
  assert.equal(await session.close(), true);
  const again = await open(doc(), store);
  assert.deepEqual(again.editor.getJSON(), editor.getJSON());
  for (const item of [editor, again.editor]) item.destroy();
});

test("what can never be stored is said, and stays unsaved", async () => {
  const store = new MemoryStore();
  store.add({ id: "page", title: "T" }, encode(schema, doc(p("one"))));
  store.writeNote = async () => ({ status: "refused", reason: "pageDeleted" });
  const reasons: string[] = [];
  const session = new NoteSession(store, "page", (await store.openNote("page")) as Editable, { onstop: (reason) => reasons.push(reason) }, 1);
  const editor = createEditor(session.doc, words, { element: document.createElement("div") });
  caret(editor, "one");
  type(editor, "x");
  assert.equal(await session.close(), false);
  assert.deepEqual([session.state, reasons], ["failed", ["pageDeleted"]]);
  await new Promise((done) => setTimeout(done));
  store.writeNote = async (_, first, operations) => ({ status: "stored", stored: first + operations.length });
  assert.equal(await session.close(), true);
  editor.destroy();
});

/** As leaving.ts has it from the page. */
const guarded = (editor: Editor, session: InstanceType<typeof NoteSession>) => ({
  settle: async () => (await endComposition(editor), session.settle()),
  freeze: (isFrozen: boolean) => freeze(editor, session, isFrozen),
});

test("before an update: a running composition is ended and its text stored", async () => {
  const { guard, settleNotes } = await import("../src/lib/editor/leaving.ts");
  const { editor, session, store } = await open(doc(p("one")));
  const done = guard(guarded(editor, session));
  const { view } = editor;
  view.focus();
  caret(editor, "one");
  view.dom.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
  assert.ok(view.composing);
  view.dom.querySelector("p")!.firstChild!.textContent = "oneに";
  assert.deepEqual([texts(editor), await batches(store)], [["one"], 0]);
  assert.equal(await settleNotes(), true);
  assert.deepEqual([view.composing, texts(editor), await batches(store)], [false, ["oneに"], 1]);
  done();
  editor.destroy();
});

test("before an update: as long as a batch is not stored the note says so", async () => {
  const { guard, settleNotes } = await import("../src/lib/editor/leaving.ts");
  const { editor, session, store } = await open(doc(p("one")));
  const done = guard(guarded(editor, session));
  assert.equal(await settleNotes(), true);
  const write = store.writeNote;
  store.writeNote = async () => { throw { code: "storageUnavailable" }; };
  caret(editor, "one");
  type(editor, "x");
  for (let i = 0; i < 2; i++) assert.deepEqual([await settleNotes(), session.state], [false, "failed"]);
  store.writeNote = write;
  assert.deepEqual([await settleNotes(), session.state], [true, "saved"]);
  done();
  assert.equal(await settleNotes(), true, "nobody to ask");
  editor.destroy();
});

test("while the app is leaving nothing changes the note; then it goes on with the same selection", async () => {
  const { freezeNotes, guard } = await import("../src/lib/editor/leaving.ts");
  const { editor, session, store, states } = await open(doc(p("one"), list("taskList", "taskItem", "two"), p("three")));
  const done = guard(guarded(editor, session));
  const { view } = editor;
  view.focus();
  select(editor, "one", "two");
  type(editor, "");
  const [selection, before] = [editor.state.selection.toJSON(), editor.getJSON()];
  freezeNotes("update", true);
  const other = new Y.Doc();
  Y.applyUpdate(other, Y.encodeStateAsUpdate(session.doc));
  other.getXmlFragment(FIELD).push([new Y.XmlElement("paragraph")]);
  const sources: Record<string, () => unknown> = {
    keys: () => (press(editor, "Backspace"), press(editor, "Enter"), press(editor, "b", { ctrlKey: true }), press(editor, "z", { ctrlKey: true })),
    letters: () => type(editor, "x"),
    "input method": () => {
      view.dom.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
      view.dom.dispatchEvent(new CompositionEvent("compositionend", { bubbles: true, data: "に" }));
    },
    paste: () => (view.pasteHTML("<p>pasted</p>"), view.pasteText("pasted")),
    drop: () => {
      view.dragging = lifted(editor.state, span(editor.state)!) as never;
      view.posAtCoords = () => ({ pos: editor.state.doc.content.size, inside: -1 });
      view.dom.dispatchEvent(Object.assign(new Event("drop", { bubbles: true, cancelable: true }), { clientX: 1, clientY: 1, dataTransfer: { getData: () => "" } }));
      view.dragging = null;
    },
    "a command of a menu, or after a timer": () => (apply(editor, move(1)), turnInto(editor, "heading1"), apply(editor, place(schema.nodes.horizontalRule.create()))),
    "a ticked box": () => view.dom.querySelector<HTMLInputElement>("input")!.click(),
    "another device": () => store.receive("page", from(Y.encodeStateAsUpdate(other))),
    "a new selection": () => editor.commands.setTextSelection(1),
  };
  for (const [name, run] of Object.entries(sources)) {
    run();
    await new Promise((later) => setTimeout(later, 30));
    assert.deepEqual([editor.getJSON(), editor.state.selection.toJSON()], [before, selection], name);
  }
  assert.deepEqual([editor.isEditable, states, session.state], [false, [], "saved"]);
  freezeNotes("update", false);
  assert.deepEqual([editor.isEditable, editor.state.selection.toJSON()], [true, selection]);
  assert.equal(texts(editor).length, 4, "what another device wrote comes in afterwards");
  editor.commands.setTextSelection(4);
  type(editor, "x");
  assert.equal(texts(editor)[0], "onex");
  done();
  editor.destroy();
  // A note that is opened meanwhile is frozen from the start.
  freezeNotes("update", true);
  const late = await open(doc(p("one")));
  const end = guard(guarded(late.editor, late.session));
  assert.equal(late.editor.isEditable, false);
  freezeNotes("update", false);
  assert.equal(late.editor.isEditable, true);
  end();
  late.editor.destroy();
});

test("a note with something newer is shown, with a box in its place, and has no document to write to", async () => {
  const { editor, session: { doc: whole } } = await open(everyBlock());
  const content = [
    { type: "paragraph", attrs: {}, content: [{ text: "known ", marks: { bold: {}, sparkle: {} } }, { text: "code", marks: { "code--LpaW+ak5": {} } }] },
    { type: "hologram", attrs: { size: 3 }, content: [{ type: "paragraph", attrs: {}, content: [{ text: "inside", marks: {} }] }] },
  ];
  assert.equal(foreign(content, schema), "sparkle");
  assert.equal(foreign(content.slice(1), schema), "hologram");
  assert.equal(foreign([{ type: "paragraph", attrs: { shape: 1 }, content: [] }], schema), "paragraph.shape");
  const holder = document.createElement("div");
  holder.append(render(content, { ...words, embed: () => document.createElement("div"), known: (name) => name in schema.nodes }));
  assert.match(holder.innerHTML, /<strong>known <\/strong><code>code<\/code>.*editor\.block\.unknown.*inside/);
  holder.replaceChildren(render(contentOf(whole), { ...words, embed: () => document.createElement("div"), known: (name) => name in schema.nodes }));
  editor.state.doc.descendants((node) => void (node.isText && assert.ok(holder.textContent!.includes(node.text!), node.text!)));
  editor.destroy();
});

test("a composition is left alone: no shortcut, no menu, no block made of it", async () => {
  const { editor } = await open(doc(p()));
  editor.commands.setTextSelection(1);
  Object.defineProperty(editor.view, "composing", { get: () => true, configurable: true });
  type(editor, "# ");
  assert.deepEqual(plain(editor), [{ paragraph: ["# "] }]);
  editor.destroy();
});

test("the page to look at and a long note fit the schema", () => {
  assert.ok(encode(schema, literature(id(1))).length > 100);
  assert.equal(schema.nodeFromJSON(longNote(100)).childCount, 100);
});

/** Two copies of one note: each is changed, then both get what the other did. */
async function twoDevices(json: Json, first: (editor: Editor) => void, second: (editor: Editor) => void) {
  const store = new MemoryStore();
  const update = encode(schema, json);
  for (const page of ["a", "b"]) store.add({ id: page, title: "T" }, update);
  const [a, b] = [await open(json, store, "a"), await open(json, store, "b")];
  first(a.editor);
  second(b.editor);
  const [fromA, fromB] = [a, b].map(({ session }) => Y.encodeStateAsUpdate(session.doc));
  a.session.receive(from(fromB));
  b.session.receive(from(fromA));
  // What a binding repairs reaches the other one too.
  a.session.receive(from(Y.encodeStateAsUpdate(b.session.doc)));
  b.session.receive(from(Y.encodeStateAsUpdate(a.session.doc)));
  assert.deepEqual(a.editor.getJSON(), b.editor.getJSON());
  const out = [plain(a.editor), texts(a.editor)] as const;
  a.editor.destroy();
  b.editor.destroy();
  return out;
}
/** Takes a line away in the shared document itself: the editor's own commands never leave the place empty. */
const without = (words: string) => (editor: Editor) => {
  caret(editor, words);
  const { $from } = editor.state.selection;
  editor.view.dispatch(editor.state.tr.delete($from.before(), $from.after()));
};

test("two devices that empty one place: what is around it stays (EDITOR_SCHEMA §2.1)", async () => {
  const toggle: Json = { type: "details", content: [{ type: "detailsSummary", content: [{ type: "text", text: "title" }] }, { type: "detailsContent", content: [p("one"), p("two")] }] };
  assert.ok((await twoDevices(doc(toggle), without("one"), without("two")))[1].includes("title"));
  const cell = (...content: Json[]): Json => ({ type: "tableCell", content });
  const table: Json = { type: "table", content: [{ type: "tableRow", content: [cell(p("left")), cell(p("one"), p("two")), cell(p("right"))] }] };
  const [shape, words] = await twoDevices(doc(table), without("one"), without("two"));
  assert.deepEqual([words[0], words.at(-1)], ["left", "right"]);
  assert.equal((shape[0] as { table: { tableRow: unknown[] }[] }).table[0].tableRow.length, 3, "no cell is missing");
  const map: Json = { type: "mindMapBlock", content: [list("bulletList", "listItem", "old")] };
  const rebuild = (name: string) => (editor: Editor) => editor.view.dispatch(editor.state.tr.replaceWith(1, editor.state.doc.firstChild!.nodeSize - 1, editor.schema.nodeFromJSON(list("bulletList", "listItem", name))));
  const [, lists] = await twoDevices(doc(map, p("end")), rebuild("mine"), rebuild("theirs"));
  assert.ok(["mine", "theirs", "end"].every((name) => lists.join().includes(name)), `both and what follows: ${lists}`);
});

test("an empty place gets a line from a local edit or from the caret, never from opening or from another device", async () => {
  const cell = (...content: Json[]): Json => ({ type: "tableCell", ...(content.length ? { content } : {}) });
  const table: Json = { type: "table", content: [{ type: "tableRow", content: [cell(p("a")), cell()] }] };
  const { editor, session, states, store } = await open(doc(table, p("end")));
  const edits: boolean[] = [];
  const write = store.writeNote.bind(store);
  store.writeNote = async (id, first, operations) => (edits.push(...operations.map(({ isEdit }) => isEdit)), write(id, first, operations));
  const empty = () => { let count = 0; editor.state.doc.descendants((node) => void (node.type.name === "tableCell" && !node.childCount && count++)); return count; };
  assert.deepEqual([empty(), states], [1, []]);
  const other = new Y.Doc();
  Y.applyUpdate(other, Y.encodeStateAsUpdate(session.doc));
  other.getXmlFragment(FIELD).push([new Y.XmlElement("paragraph")]);
  session.receive(from(Y.encodeStateAsUpdate(other)));
  assert.equal(empty(), 1, "remote");
  caret(editor, "end");
  type(editor, "!");
  assert.equal(empty(), 1, "typing elsewhere");
  editor.commands.setTextSelection(4);
  editor.commands.focus("start");
  editor.commands.selectAll();
  assert.equal(empty(), 1, "a selection made by the program");
  await session.flush();
  caret(editor, "a");
  press(editor, "Tab");
  assert.equal(empty(), 0, "the caret went there");
  await session.flush();
  assert.deepEqual(edits, [true, false], "no edit of the student's");
  assert.equal(editor.state.selection.$from.node(-1).type.name, "tableCell");
  type(editor, "b");
  assert.deepEqual(texts(editor).slice(0, 2), ["a", "b"]);
  editor.destroy();
  const second = await open(doc(table, p("end")));
  caret(second.editor, "end");
  press(second.editor, "Enter");
  assert.deepEqual(texts(second.editor), ["a", "", "end", ""], "a structural edit");
  second.editor.destroy();
  const third = await open(doc({ type: "homeworkBlock", attrs: { taskId: id(1) } }, p("end")));
  caret(third.editor, "end");
  press(third.editor, "Enter");
  assert.deepEqual(plain(third.editor)[0], "homeworkBlock", "may stay empty");
  third.editor.destroy();
});

test("a note that became read-only is announced; what a merge swallowed is offered until it is settled", async () => {
  const store = new MemoryStore();
  store.add({ id: "page", title: "T" }, encode(schema, doc(p("one"))));
  const opened = async () => (await store.openNote("page")) as Editable;
  const heard: object[] = [];
  const session = new NoteSession(store, "page", await opened(), { onnews: (news) => heard.push(news) }, 1);
  const lost = { number: 1, block: "paragraph", text: "lost", context: "lost", attributes: {}, isIncomplete: false };
  store.receive("page", {}, { recovered: [lost] });
  assert.deepEqual([(await opened()).recovered, (await store.recoveredTexts("page")).texts], [1, [lost]]);
  await store.settleRecoveredText("page", 1);
  assert.equal((await opened()).recovered, 0);
  store.receive("page", { isReadOnly: true }, { read: { status: "readOnly", reason: "newer", note: null, recovered: 0 } });
  assert.equal(heard.length, 2);
  assert.equal((await store.openNote("page")).status, "readOnly");
  assert.equal(await session.close(), true);
});

test("lists behave as Tiptap's own rule makes them: Backspace, Delete, Enter, Tab, shortcuts, undo", async () => {
  const { Editor: Stock } = await import("@tiptap/core");
  const { default: StarterKit } = await import("@tiptap/starter-kit");
  const { TaskItem, TaskList } = await import("@tiptap/extension-list");
  const item = (type: string, ...content: Json[]): Json => ({ type, content });
  const shapes = (list: string, one: string): Json[] => [
    { type: list, content: [item(one, p("a")), item(one, p("b")), item(one, p("c"))] },
    { type: list, content: [item(one, p("a"), { type: list, content: [item(one, p("b")), item(one, p())] }), item(one, p("c"))] },
    { type: list, content: [item(one, p("a"), p("b")), item(one, p())] },
  ];
  const places: [string, "start" | "end"][] = [["a", "start"], ["a", "end"], ["b", "start"], ["b", "end"], ["c", "start"], ["", "start"], ["after", "start"], ["before", "end"]];
  const acts: Record<string, (editor: Editor) => void> = {
    Backspace: (editor) => press(editor, "Backspace"),
    Delete: (editor) => press(editor, "Delete"),
    Enter: (editor) => press(editor, "Enter"),
    Tab: (editor) => press(editor, "Tab"),
    "Shift+Tab": (editor) => press(editor, "Tab", { shiftKey: true }),
    "Backspace twice": (editor) => (press(editor, "Backspace"), press(editor, "Backspace")),
    "- ": (editor) => type(editor, "- "),
    "[ ] ": (editor) => type(editor, "[ ] "),
    "> ": (editor) => type(editor, "> "),
  };
  let compared = 0;
  const different: string[][] = [];
  for (const [list, one] of [["bulletList", "listItem"], ["orderedList", "listItem"], ["taskList", "taskItem"]]) {
    for (const shape of shapes(list, one).slice(0, list === "orderedList" ? 1 : 3)) {
      for (const [words, at] of places) {
        for (const [name, act] of Object.entries(acts)) {
          const content = doc(p("before"), shape, p("after"));
          let has = false;
          schema.nodeFromJSON(content).descendants((node) => void (has ||= node.isTextblock && node.textContent === words));
          if (!has) continue;
          const { editor } = await open(content);
          const stock = new Stock({ element: document.createElement("div"), content, extensions: [StarterKit.configure({ trailingNode: false }), TaskList, TaskItem.configure({ nested: true })] });
          const first = plain(editor);
          const before = texts(editor);
          for (const one of [editor, stock]) {
            caret(one, words, at);
            act(one);
          }
          const where = `${name} at the ${at} of "${words}" in ${JSON.stringify(plain(stock))}`;
          if (JSON.stringify(plain(editor)) !== JSON.stringify(plain(stock))) different.push([`${name}, ${at} of "${words}", ${shape.content!.length} in ${list}`, JSON.stringify(plain(editor)), JSON.stringify(plain(stock))]);
          assert.ok(before.every((text) => texts(editor).join("").includes(text)), where);
          editor.state.doc.check();
          while (history(editor).canUndo) editor.commands.undo();
          assert.deepEqual(plain(editor), first, `undo of ${where}`);
          editor.destroy();
          stock.destroy();
          compared++;
        }
      }
    }
  }
  assert.ok(compared > 300, String(compared));
  // Delete: theirs is left to the browser there; ours takes the item out whole. Tab in the line above the list is a tab in our text.
  assert.deepEqual([...new Map(different.filter(([name]) => !name.startsWith('Tab, end of "before"')).map((item) => [item[0], item])).values()].map(([name, ours]) => [name, ours.startsWith('[{"paragraph":["before"]},{"paragraph":["a"]},{"')]), ["bulletList", "taskList"].map((list) => [`Delete, end of "before", 2 in ${list}`, true]));
});

test("an item may begin with any block, and two devices never lose the list below it", async () => {
  const nested = (name: string): Json => ({ type: "bulletList", content: [{ type: "listItem", content: [p(name)] }] });
  const all = doc({ type: "bulletList", content: [{ type: "listItem", content: [p("one"), p("two"), nested("below")] }] }, p("end"));
  const [, words] = await twoDevices(all, without("one"), without("two"));
  assert.ok(words.includes("below"), words.join());
  const [, code] = await twoDevices(all, without("one"), (editor) => { caret(editor, "two"); editor.commands.setCodeBlock(); });
  assert.ok(code.includes("two") && code.includes("below"), code.join());
  const { editor } = await open(doc({ type: "taskList", content: [{ type: "taskItem", content: [p("x = 1", "codeBlock"), p("then")] }] }));
  editor.state.doc.check();
  caret(editor, "then");
  assert.ok(apply(editor, addLine("below")));
  editor.state.doc.check();
  editor.destroy();
});

test("while the app is leaving no undo changes the shared document, and a locked note stays locked afterwards", async () => {
  const { editor, session, states } = await open(doc(p("one")));
  caret(editor, "one");
  type(editor, "x");
  await session.flush();
  const before = [contentOf(session.doc), [...states]];
  freeze(editor, session, true);
  editor.commands.undo();
  editor.commands.redo();
  assert.deepEqual([contentOf(session.doc), states], before);
  freeze(editor, session, false);
  assert.ok(editor.commands.undo());
  assert.deepEqual(texts(editor), ["one"]);
  lock(editor, true);
  freeze(editor, session, true);
  freeze(editor, session, false);
  assert.equal(editor.isEditable, false);
  editor.commands.redo();
  type(editor, "y");
  apply(editor, addLine("below"));
  assert.deepEqual(texts(editor), ["one"]);
  editor.commands.setTextSelection({ from: 1, to: 4 });
  assert.equal(editor.state.selection.to, 4, "what is there can still be copied");
  lock(editor, false);
  type(editor, "z");
  assert.deepEqual(texts(editor), ["z"]);
  editor.destroy();
});

test("shared content that breaks a rule is kept, and nothing is written over it", async () => {
  const update = new Y.Doc();
  const half = new Y.XmlElement("details");
  half.insert(0, [new Y.XmlElement("detailsSummary")]);
  update.getXmlFragment(FIELD).push([half, new Y.XmlElement("paragraph")]);
  const store = new MemoryStore();
  store.add({ id: "page", title: "T" }, Y.encodeStateAsUpdate(update));
  const session = new NoteSession(store, "page", (await store.openNote("page")) as Editable, {}, 1);
  let isUnfit = false;
  const editor = createEditor(session.doc, words, { element: document.createElement("div"), onContentError: ({ editor }) => ((isUnfit = true), lock(editor, true)) });
  assert.deepEqual([isUnfit, editor.isEditable], [true, false]);
  apply(editor, addLine("below"));
  type(editor, "x");
  assert.equal(await session.close(), true);
  assert.equal(await batches(store), 0);
  editor.destroy();
});

test("a structural edit is stored at once, without waiting for the batch", async () => {
  const store = new MemoryStore();
  store.add({ id: "page", title: "T" }, encode(schema, doc(p("one"))));
  const session = new NoteSession(store, "page", (await store.openNote("page")) as Editable, {}, 60_000);
  const editor = createEditor(session.doc, { ...words, restructured: () => void session.flush() }, { element: document.createElement("div") });
  caret(editor, "one");
  type(editor, "x");
  await new Promise((done) => setTimeout(done, 10));
  assert.equal(await batches(store), 0);
  press(editor, "Enter");
  await new Promise((done) => setTimeout(done, 10));
  assert.deepEqual([await batches(store), session.state], [1, "saved"]);
  editor.destroy();
});

test("what is too large for one batch goes in several; a note that is gone or read-only meanwhile is said", async () => {
  const store = new MemoryStore();
  const sizes: number[] = [];
  const write = store.writeNote.bind(store);
  store.writeNote = async (id, first, operations) => {
    sizes.push(...operations.map(({ update }) => update.length));
    return operations.some(({ update }) => update.length > 11_184_812) ? { status: "refused", reason: "tooLarge" } : write(id, first, operations);
  };
  const { editor, session } = await open(doc(p()), store);
  for (let i = 0; i < 3; i++) editor.view.dispatch(editor.state.tr.insertText(String(i).repeat(3_000_000), 1));
  assert.equal(await session.settle(), true);
  assert.deepEqual([sizes.length, session.state], [2, "saved"]);
  editor.destroy();
  for (const [status, reason] of [["readOnly", "readOnly"], ["notFound", "pageMissing"]] as const) {
    const heard: string[] = [];
    const other = new MemoryStore();
    other.add({ id: "page", title: "T" }, encode(schema, doc(p("one"))));
    const second = new NoteSession(other, "page", (await other.openNote("page")) as Editable, { onstop: (why) => heard.push(why) }, 1);
    second.doc.getXmlFragment(FIELD).push([new Y.XmlElement("paragraph")]);
    other.endSessions();
    other.openNote = async () => (status === "notFound" ? { status } : { status, reason: "newer", note: null, recovered: 0 });
    assert.equal(await second.settle(), false);
    assert.deepEqual(heard, [reason]);
    other.writeNote = async (_, first, operations) => ({ status: "stored", stored: first + operations.length });
    await second.close();
  }
});

const { Note, takeLeft } = await import("../src/lib/editor/note.svelte.ts");
const { settleNotes } = await import("../src/lib/editor/leaving.ts");
/** A note as its page opens it. */
async function shown(store = new MemoryStore()) {
  store.add({ id: "page", title: "T" }, encode(schema, doc(p("one"))));
  const note = new Note(store, (await store.page("page"))!);
  note.session = new NoteSession(store, "page", (await store.openNote("page")) as Editable, { onstate: (state) => (note.text = state) }, 1);
  note.editor = createEditor(note.session.doc, words, { element: document.body.appendChild(document.createElement("div")) });
  return { note, store, leave: note.show(), editor: note.editor };
}
const drafts = () => document.querySelectorAll("form[data-draft]").length;
const later = (ms = 0) => new Promise((done) => setTimeout(done, ms));

test("the updater finds a note from the first letter, or a running composition, until all is stored", async () => {
  const { note, leave, editor } = await shown();
  assert.equal(drafts(), 0);
  caret(editor, "one");
  type(editor, "x");
  assert.equal(drafts(), 1);
  assert.deepEqual([await settleNotes(), drafts()], [true, 0]);
  editor.view.focus();
  editor.view.dom.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
  const settled = settleNotes();
  assert.equal(drafts(), 1, "before the word is ended");
  assert.deepEqual([await settled, drafts(), editor.view.composing], [true, 0, false]);
  leave();
  await later(5);
  assert.equal(document.querySelectorAll("body > form").length, 0);
  assert.equal(takeLeft("page"), undefined);
  assert.equal(note.saved, "saved");
  editor.destroy();
});

test("a page that is left before its text is stored is still reported, and goes on with it when it is opened again", async () => {
  const { note, store, leave, editor } = await shown();
  const write = store.writeNote;
  store.writeNote = async () => { throw { code: "storageUnavailable" }; };
  caret(editor, "one");
  type(editor, "x");
  leave();
  note.editor = undefined;
  editor.destroy();
  await later(20);
  assert.deepEqual([drafts(), await settleNotes()], [1, false]);
  assert.equal(takeLeft("page"), note);
  const leaveAgain = note.show();
  assert.equal(document.querySelectorAll("body > form").length, 1);
  store.writeNote = write;
  leaveAgain();
  await later(20);
  assert.deepEqual([drafts(), await batches(store), await settleNotes()], [0, 1, true]);
});

test("a title, a paper or a star that could not be stored is owed until it is", async () => {
  const { note, store, leave, editor } = await shown();
  const { decoratePage } = store;
  store.decoratePage = async () => { throw {}; };
  await note.change({ paper: "cream" });
  assert.deepEqual([note.saved, drafts()], ["failed", 1]);
  note.rename("New");
  await note.keepTitle();
  assert.deepEqual([note.saved, (await store.page("page"))!.title], ["failed", "New"], "the title is, the paper is not");
  store.decoratePage = decoratePage;
  assert.equal(await note.settle(), true);
  assert.deepEqual([drafts(), (await store.page("page"))!.paper], [0, "cream"]);
  leave();
  await later(5);
  editor.destroy();
});

test("a note that can no longer be stored is locked, and opened again when its page is back", async () => {
  const { note, leave, editor } = await shown();
  note.stop({ stopped: "pageDeleted" });
  assert.deepEqual([note.locked, editor.isEditable], ["editor.locked.gone", false]);
  note.freeze(true);
  note.freeze(false);
  assert.equal(editor.isEditable, false);
  note.stop({ stopped: undefined });
  assert.deepEqual([note.locked, editor.isEditable], [undefined, true]);
  leave();
  await later(5);
  editor.destroy();
});

const form = { title: "Read page 42", kind: "homework", subjectId: null, timetableId: null, due: { kind: "none" }, priority: "normal", notes: null, subtasks: [], repeat: null } as const;
const homework = (editor: Editor) => { const all: string[] = []; editor.state.doc.descendants((node) => void (node.type.name === "homeworkBlock" && all.push(node.attrs.taskId))); return all; };
/** The note of `shown`, whose editor tells of tasks that go and come. */
async function planned() {
  const all = await shown();
  const retasked: [string, boolean][] = [];
  all.editor.destroy();
  all.note.editor = createEditor(all.note.session!.doc, { ...words, retask: (task, isBack) => retasked.push([task, isBack]) }, { element: document.body.appendChild(document.createElement("div")) });
  return { ...all, editor: all.note.editor, retasked };
}

test("homework: block and task go to storage together, also after Ctrl+A, and undo and redo take both", async () => {
  for (const isAll of [false, true]) {
    const { note, store, editor, retasked, leave } = await planned();
    if (isAll) editor.commands.selectAll();
    else caret(editor, "one");
    const answer = await note.makeHomework({ ...form, due: { ...form.due }, subtasks: [] });
    assert.equal(answer?.status, "saved");
    const [task] = homework(editor);
    assert.deepEqual([[...store.tasks.keys()], texts(editor)[0]], [[task], "one"]);
    assert.match(task, /^[0-9A-F]{8}-[0-9A-F]{4}-4[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$/);
    assert.ok(JSON.stringify(editor.getJSON()).includes(store.tasks.get(task)!.blockId));
    editor.commands.undo();
    assert.deepEqual([homework(editor), retasked], [[], [[task, false]]]);
    editor.commands.redo();
    assert.deepEqual([homework(editor), retasked.at(-1)], [[task], [task, true]]);
    leave();
    await later(10);
    editor.destroy();
  }
});

test("homework that is refused leaves no block, no task and no step to redo; the line it was made of is back", async () => {
  const refusals = [
    { status: "taskRefused", answer: { status: "refused", fields: [], reason: "invalid" } },
    { status: "refused", reason: "idReused" },
    "invalidArgument",
  ];
  for (const refusal of refusals) {
    for (const isInterrupted of [false, true]) {
      const { note, store, editor, leave } = await planned();
      store.createNoteTask = (async () => {
        if (isInterrupted) type(editor, "z"); // written while storage was asked: then undo is not the way
        if (refusal === "invalidArgument") throw { code: refusal };
        return refusal;
      }) as never;
      caret(editor, "one");
      const answer = await note.makeHomework({ ...form, due: { ...form.due }, subtasks: [] }, 0);
      assert.equal(answer?.status, typeof refusal === "object" && refusal.status === "taskRefused" ? "refused" : undefined);
      assert.deepEqual([homework(editor), store.tasks.size], [[], 0]);
      assert.equal(texts(editor)[0], "one");
      if (!isInterrupted) assert.equal(history(editor).canRedo, false);
      assert.equal(await note.settle(), true, "what was taken back is stored too");
      const again = await open(doc(), store);
      assert.deepEqual(again.editor.getJSON(), editor.getJSON());
      again.editor.destroy();
      leave();
      await later(10);
      editor.destroy();
    }
  }
});

test("homework without an answer is sent again under the same IDs, and is made once", async () => {
  for (const isEnded of [false, true]) {
    const { note, store, editor, leave } = await planned();
    const create = store.createNoteTask.bind(store);
    const calls: string[] = [];
    store.createNoteTask = async (session, first, operation, task) => {
      calls.push(`${operation.id} ${task.taskId}`);
      if (calls.length > 1) return create(session, first, operation, task);
      await create(session, first, operation, task); // stored, but nobody hears it
      if (isEnded) store.endSessions();
      throw { code: "storageUnavailable" };
    };
    caret(editor, "one");
    const made = note.makeHomework({ ...form, due: { ...form.due }, subtasks: [] });
    await later(20);
    assert.deepEqual([note.saved, drafts(), homework(editor).length], ["failed", 1, 1]);
    assert.equal(await settleNotes(), true);
    assert.equal((await made)?.status, "saved");
    assert.deepEqual([new Set(calls).size, store.tasks.size, homework(editor)], [1, 1, [...store.tasks.keys()]]);
    leave();
    await later(10);
    editor.destroy();
  }
});

test("a final refusal is said once, nothing is sent any more, and the text stays reported until the student lets it go", async () => {
  const { note, store, editor, leave } = await shown();
  note.session!.listener = { onstate: (state) => (note.text = state), onstop: (stopped) => note.stop({ stopped }) };
  let calls = 0;
  store.writeNote = async () => (calls++, { status: "refused", reason: "tooLarge" });
  caret(editor, "one");
  type(editor, "x");
  assert.equal(await settleNotes(), false);
  await later(1_200);
  assert.deepEqual([calls, note.stopped, note.locked, editor.isEditable, drafts()], [1, "tooLarge", "editor.locked.refused", false, 1]);
  leave();
  await later(10);
  assert.deepEqual([drafts(), await settleNotes(), texts(editor)], [1, false, ["onex"]]);
  const same = takeLeft("page")!;
  assert.equal(same, note, "its page shows the text again");
  const leaveAgain = same.show();
  same.discard();
  leaveAgain();
  assert.equal(takeLeft("page"), undefined, "not taken up again");
  assert.deepEqual([drafts(), await settleNotes(), document.querySelectorAll("body > form").length], [0, true, 0]);
  editor.destroy();
});

test("only the line for the caret goes as no edit, and only when it goes alone", async () => {
  const empty: Json = { type: "table", content: [{ type: "tableRow", content: [{ type: "tableCell", content: [p("a")] }, { type: "tableCell" }] }] };
  const { editor, session, store } = await open(doc(empty));
  const sent: Operation[] = [];
  const write = store.writeNote.bind(store);
  store.writeNote = async (id, first, operations) => (sent.push(...operations), write(id, first, operations));
  caret(editor, "a");
  press(editor, "Tab");
  await session.settle();
  type(editor, "b");
  await session.settle();
  assert.deepEqual(sent.map(({ isEdit }) => isEdit), [false, true]);
  assert.deepEqual(Object.keys(sent[0]).sort(), ["id", "isEdit", "update"], "what the command takes, and nothing else");
  await session.close();
  editor.destroy();
});

test("every insert works after Ctrl+A and between two blocks", async () => {
  const { GapCursor } = await import("@tiptap/pm/gapcursor");
  for (const name of ["table", "blockMath", "horizontalRule", "homeworkBlock", "pageBreak", "callout"]) {
    for (const where of ["all", "gap"]) {
      const { editor } = await open(doc(p("one"), { type: "quizBlock", attrs: { quizId: id(1) } }, { type: "quizBlock", attrs: { quizId: id(2) } }));
      if (where === "all") editor.commands.selectAll();
      else editor.view.dispatch(editor.state.tr.setSelection(new GapCursor(editor.state.doc.resolve(6))));
      const { nodes } = editor.schema;
      const cell = nodes.tableCell.create(null, nodes.paragraph.create());
      const node = name === "table" ? nodes.table.create(null, nodes.tableRow.create(null, cell)) : nodes[name].createAndFill()!;
      assert.ok(apply(editor, place(node)), `${name} ${where}`);
      const names = editor.state.doc.content.content.map((node) => node.type.name);
      assert.equal(names.indexOf(name), where === "all" ? 3 : 2, `${name} ${where}: ${names}`);
      editor.destroy();
    }
  }
});

test("Enter in the title of an empty toggle leads into it", async () => {
  const { editor } = await open(doc({ type: "details", content: [p("title", "detailsSummary"), { type: "detailsContent" }] }, p("end")));
  // Open: jsdom has no layout, and that is how the toggle asks.
  Object.defineProperty(HTMLElement.prototype, "offsetParent", { get: () => document.body, configurable: true });
  caret(editor, "title");
  press(editor, "Enter");
  type(editor, "in");
  assert.deepEqual(plain(editor)[0], { details: [{ detailsSummary: ["title"] }, { detailsContent: [{ paragraph: ["in"] }] }] });
  editor.destroy();
});

/** A note whose editor tells it of a large paste, as in NoteEditor.svelte. */
async function pastable() {
  const all = await shown();
  const said: string[] = [];
  all.editor.destroy();
  all.note.editor = createEditor(all.note.session!.doc, { ...words, say: (key) => said.push(key), onpaste: all.note.onpaste }, { element: document.body.appendChild(document.createElement("div")) });
  return { ...all, editor: all.note.editor, said };
}
const many = (count: number) => Array.from({ length: count }, (_, index) => `Line ${index}`);

test("a paste of many lines comes in part by part, locked, whole, in small operations, and is one step for undo", async () => {
  const { note, store, editor, leave } = await pastable();
  const sizes: number[] = [];
  const write = store.writeNote.bind(store);
  store.writeNote = async (id, first, operations) => (sizes.push(...operations.map(({ update }) => update.length)), write(id, first, operations));
  editor.commands.setTextSelection({ from: 2, to: 4 });
  editor.view.pasteHTML(`<p>First</p>${many(1_500).map((line) => `<p>${line}</p>`).join("")}<ul>${many(1_500).map((line) => `<li>item ${line}</li>`).join("")}</ul><p>Last</p>`);
  assert.deepEqual([editor.isEditable, note.locked, drafts()], [false, "editor.paste.running", 1]);
  type(editor, "x");
  editor.commands.undo();
  const [before] = [texts(editor).length];
  freeze(editor, note.session!, true); // the app is leaving in the middle: it stands still, then goes on
  await later(300);
  const held = texts(editor).length;
  await later(200);
  assert.equal(texts(editor).length, held);
  freeze(editor, note.session!, false);
  assert.equal(await settleNotes(), true, "waits for the paste too");
  assert.ok(before < 1_000 && before > 100, `not all at once: ${before}`);
  const wanted = ["o", "First", ...many(1_500), ...many(1_500).map((line) => `item ${line}`), "Last"];
  assert.deepEqual(texts(editor), wanted);
  assert.equal(editor.state.doc.childCount, 1 + 1 + 1_500 + 1 + 1, "one list");
  editor.state.doc.check();
  const ids = new Set<string>();
  editor.state.doc.descendants((node, pos) => void (pos > 3 && node.isBlock && (assert.ok(node.attrs.blockId && !ids.has(node.attrs.blockId)), ids.add(node.attrs.blockId))));
  assert.ok(sizes.length > 5 && Math.max(...sizes) < 1_000_000, String(sizes));
  assert.deepEqual([editor.isEditable, note.locked, drafts()], [true, undefined, 0]);
  editor.commands.undo();
  assert.deepEqual([texts(editor), history(editor).canUndo], [["one"], false]);
  leave();
  await later(20);
  editor.destroy();
});

test("a page that is left during a paste still gets all of it", async () => {
  const { note, store, editor, leave } = await pastable();
  caret(editor, "one");
  editor.view.pasteText(many(1_200).join("\n"));
  leave();
  note.editor = undefined;
  const gone = note.rest.then(() => editor.destroy());
  await gone;
  await later(50);
  assert.equal(drafts(), 0);
  const again = await open(doc(), store);
  assert.deepEqual(texts(again.editor), ["one", ...many(1_200)]);
  again.editor.destroy();
});

test("too much to paste is refused whole, for its true reason: over 20,000 lines, over 6 MB, or one block that is too large", async () => {
  const { isTooMuch } = await import("../src/lib/editor/large.ts");
  const data = (text: string, html = "") => ({ getData: (kind: string) => (kind === "text/html" ? html : text) }) as DataTransfer;
  assert.deepEqual([many(20_000).join("\n"), many(20_002).join("\n"), "x".repeat(6_000_001)].map((text) => isTooMuch(data(text))), [false, true, true]);
  const { editor, said, leave } = await pastable();
  const lines = (count: number) => many(count).map((line) => `<p>${line}</p>`).join("");
  for (const [html, reason] of [[lines(20_001), "large"], [`<p>${"x".repeat(4_100_000)}</p>`, "block"]]) {
    said.length = 0;
    editor.view.pasteHTML(html);
    assert.deepEqual([texts(editor), said], [["one"], [`editor.paste.${reason}`]]);
  }
  leave();
  await later(20);
  editor.destroy();
});

test("a new note whose first words are undone is an empty note, not a broken one", async () => {
  const store = new MemoryStore();
  store.add({ id: "page", title: "T" });
  const session = new NoteSession(store, "page", (await store.openNote("page")) as Editable, {}, 1);
  const errors: string[] = [];
  const editor = createEditor(session.doc, words, { element: document.body.appendChild(document.createElement("div")), onContentError: ({ error }) => void errors.push(error.message) });
  editor.commands.setTextSelection(1);
  type(editor, "read");
  editor.commands.undo();
  assert.deepEqual([texts(editor), contentOf(session.doc), errors, editor.isEditable, editor.view.editable], [[""], [], [], true, true]);
  editor.commands.redo();
  editor.commands.undo();
  type(editor, "again");
  // Another device takes everything away.
  const other = new Y.Doc();
  Y.applyUpdate(other, Y.encodeStateAsUpdate(session.doc));
  other.getXmlFragment(FIELD).delete(0, 1);
  await session.settle();
  store.receive("page", from(Y.encodeStateAsUpdate(other)));
  assert.deepEqual([texts(editor), errors, editor.view.editable], [[""], [], true]);
  type(editor, "on");
  assert.equal(await session.close(), true);
  const last = await open(doc(), store);
  assert.deepEqual(texts(last.editor), ["on"]);
  last.editor.destroy();
  editor.destroy();
});
