// Tables: every command with undo, redo and reopening; keys; the clipboard; two devices that change one table apart.
// The last are also written to tests/fixtures/notes/table-*.json, which crates/tabula-notes/tests/editor.rs reads with the real check:
//   UPDATE_FIXTURES=1 node --test tests/tables.test.ts
import "./dom.ts";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { test } from "node:test";
import type { Editor } from "@tiptap/core";
import { Fragment } from "@tiptap/pm/model";
import { TextSelection } from "@tiptap/pm/state";
import { CellSelection, TableMap } from "@tiptap/pm/tables";
import * as Y from "yjs";
import type { Edit } from "./tables.ts";

const { apart, edit, go, open, press, problems, shape, stateOf, tableOf, tables, type } = await import("./tables.ts");
const { apply } = await import("../src/lib/editor/actions.ts");
const { contentOf } = await import("../src/lib/editor/editor.ts");
const { toBase64 } = await import("../src/lib/editor/store.ts");
const { clearCells, deleteLines, duplicateLines, insertLines, isHeaderOn, mergeCells, paintCells, removeTable, selectLines, setWidths, splitCells, toggleHeader } = await import("../src/lib/editor/table/grid.ts");
const { columnKey, repaired } = await import("../src/lib/editor/table/columns.ts");

type Change = Parameters<typeof apply>[1];
const SMALL = ["A|B|C", "a1|b1|c1", "a2|b2|c2", "a3|b3|c3"];
/** EDITOR §5.4. */
const TIDES = ["Port|Readings>3", "r2c1|r2c2|r2c3|r2c4", "r3c1|r3c2|r3c3|r3c4", "r4c1|r4c2|r4c3|r4c4"];
const does = (from: string, change: Change, to?: string): Edit => (editor) => {
  go(editor, from, to);
  assert.ok(apply(editor, change), `refused at ${from}`);
};
const writes = (at: string, text: string): Edit => (editor) => (go(editor, at), type(editor, text));
const both = (...all: Edit[]): Edit => (editor) => all.forEach((run) => run(editor));
const json = (editor: Editor) => JSON.stringify(editor.getJSON());
const widths = (editor: Editor) => tables(editor)[0].node.child(0).content.content.map(({ attrs }) => attrs.colwidth);

/** What a command makes of the table; then undo, redo and opening it again must each give exactly what was there. */
function after(rows: string[], run: Edit): string[] {
  const shared = new Y.Doc();
  Y.applyUpdate(shared, stateOf(tableOf(rows)));
  const editor = edit(shared);
  const before = json(editor);
  run(editor);
  editor.state.doc.check();
  assert.deepEqual(problems(editor), []);
  const [now, out] = [json(editor), shape(editor)];
  const ids = [...now.matchAll(/"blockId":"([^"]+)"/g)].map(([, id]) => id);
  assert.equal(new Set(ids).size, ids.length, "every block has an ID of its own");
  assert.ok(!now.includes('"blockId":null'), "and has one");
  editor.commands.undo();
  assert.equal(json(editor), before, "one undo");
  editor.commands.redo();
  assert.equal(json(editor), now, "one redo");
  const again = edit(shared);
  assert.equal(json(again), now, "opened again");
  again.destroy();
  editor.destroy();
  return out;
}

test("rows and columns go in where they belong, with merged cells and headers", () => {
  const H = ["#A|#B|#C", "a1|b1|c1", "a2|b2|c2", "a3|b3|c3"];
  assert.deepEqual(after(SMALL, does("b1", insertLines("row", "before"))), [H[0], "||", ...H.slice(1)]);
  assert.deepEqual(after(SMALL, does("b1", insertLines("row", "after"))), [H[0], H[1], "||", H[2], H[3]]);
  assert.deepEqual(after(SMALL, does("A", insertLines("row", "before"))), ["||", ...H], "a row above the header is none");
  assert.deepEqual(after(SMALL, does("b1", insertLines("column", "before")))[0], "#A|#|#B|#C");
  assert.deepEqual(after(SMALL, does("c1", insertLines("column", "after"))), ["#A|#B|#C|#", "a1|b1|c1|", "a2|b2|c2|", "a3|b3|c3|"]);
  assert.deepEqual(after(SMALL, does("a1", insertLines("row", "after"), "b2")).length, 6, "as many as are selected");
  // A merged cell across the line grows; beside it nothing does.
  assert.deepEqual(after(TIDES, does("r3c2", insertLines("column", "after"))), ["#Port|#Readings>4|-|-|-", "r2c1|r2c2||r2c3|r2c4", "r3c1|r3c2||r3c3|r3c4", "r4c1|r4c2||r4c3|r4c4"]);
  assert.deepEqual(after(["a^3|b", "-|c", "-|d"], does("c", insertLines("row", "after"))), ["#a^4|#b", "-|c", "-|", "-|d"]);
});

test("rows and columns go; merged cells shrink and keep their words; the last one takes the table along", () => {
  assert.deepEqual(after(SMALL, does("b2", deleteLines("row"))), ["#A|#B|#C", "a1|b1|c1", "a3|b3|c3"]);
  assert.deepEqual(after(SMALL, does("b2", deleteLines("column"), "c3")), ["#A", "a1", "a2", "a3"]);
  assert.deepEqual(after(TIDES, does("r3c2", deleteLines("column"))), ["#Port|#Readings>2|-", "r2c1|r2c3|r2c4", "r3c1|r3c3|r3c4", "r4c1|r4c3|r4c4"]);
  assert.deepEqual(after(["a|b", "tall^2|c", "-|d"], does("c", deleteLines("row"))), ["#a|#b", "tall|d"], "its first row");
  assert.deepEqual(after(SMALL, does("A", deleteLines("row"), "a3")), []);
  assert.deepEqual(after(SMALL, does("A", removeTable)), []);
  const editor = open(SMALL);
  const { pos, node } = tables(editor)[0];
  editor.view.dispatch(editor.state.tr.delete(pos + node.nodeSize, editor.state.doc.content.size));
  go(editor, "a1");
  apply(editor, removeTable);
  assert.deepEqual(editor.getJSON().content?.map(({ type }) => type), ["paragraph"], "a note is never left empty");
  editor.destroy();
});

test("merging loses nothing, splitting keeps the words in the first cell", () => {
  assert.deepEqual(after(SMALL, does("a1", mergeCells, "b2")), ["#A|#B|#C", "a1/b1/a2/b2>2^2|-|c1", "-|-|c2", "a3|b3|c3"]);
});

test("a merge of empty cells leaves one line; one cell alone is not merged", () => {
  const editor = open(["|", "|", "x|y"]);
  const map = TableMap.get(tables(editor)[0].node);
  editor.view.dispatch(editor.state.tr.setSelection(CellSelection.create(editor.state.doc, 1 + map.map[0], 1 + map.map[3])));
  assert.ok(apply(editor, mergeCells));
  assert.equal(tables(editor)[0].node.child(0).child(0).childCount, 1);
  assert.deepEqual(shape(editor), ["#>2^2|-", "-|-", "x|y"]);
  go(editor, "x", "x");
  assert.equal(apply(editor, mergeCells), false);
  assert.equal(apply(editor, splitCells), false);
  editor.destroy();
  assert.deepEqual(after(["a>2^2|-|b", "c", "d|e|f"], does("a", splitCells)), ["#a|#|#b", "#|#|c", "d|e|f"]);
});

test("the script of EDITOR §5.4, steps 1 to 5", () => {
  const editor = open(TIDES);
  const first = json(editor);
  does("r3c3", insertLines("column", "before"))(editor);
  assert.equal(shape(editor)[0], "#Port|#Readings>4|-|-|-");
  for (const [step, isBack] of [["undo", true], ["redo", false], ["undo", true]] as const) {
    editor.commands[step]();
    assert.equal(json(editor) === first, isBack);
  }
  does("r2c2", deleteLines("column"))(editor);
  assert.equal(shape(editor)[0], "#Port|#Readings>2|-");
  editor.commands.undo();
  assert.equal(json(editor), first);
  does("Readings", splitCells)(editor);
  assert.equal(shape(editor)[0], "#Port|#Readings|#|#");
  apply(editor, selectLines("row", { from: 0, to: 1 }));
  const { doc, tr } = editor.state;
  const map = TableMap.get(tables(editor)[0].node);
  editor.view.dispatch(tr.setSelection(CellSelection.create(doc, 1 + map.map[1], 1 + map.map[3])));
  apply(editor, mergeCells);
  assert.equal(shape(editor)[0], "#Port|#Readings>3|-|-");
  editor.commands.undo();
  editor.commands.undo();
  assert.equal(json(editor), first);
  does("Port", deleteLines("row"))(editor);
  assert.equal(shape(editor).length, 3);
  editor.commands.undo();
  assert.equal(json(editor), first);
  editor.destroy();
});

test("copies of rows and columns; not where a merged cell reaches out", () => {
  assert.deepEqual(after(SMALL, does("b1", duplicateLines("row"))), ["#A|#B|#C", "a1|b1|c1", "a1|b1|c1", "a2|b2|c2", "a3|b3|c3"]);
  assert.deepEqual(after(SMALL, does("b1", duplicateLines("column"))), ["#A|#B|#B|#C", "a1|b1|b1|c1", "a2|b2|b2|c2", "a3|b3|b3|c3"]);
  const editor = open(TIDES);
  go(editor, "r2c2");
  assert.equal(apply(editor, duplicateLines("column")), false);
  editor.destroy();
});

test("header row and header column, alone and together; colours; widths; clearing", () => {
  assert.deepEqual(after(SMALL, does("b1", toggleHeader("row")))[0], "A|B|C");
  assert.deepEqual(after(SMALL, does("b1", toggleHeader("column"))), ["#A|#B|#C", "#a1|b1|c1", "#a2|b2|c2", "#a3|b3|c3"]);
  const two = both(does("b1", toggleHeader("column")), (editor) => apply(editor, toggleHeader("row")));
  const editor = open(SMALL);
  two(editor);
  assert.deepEqual(shape(editor).slice(0, 2), ["#A|B|C", "#a1|b1|c1"], "the corner belongs to the column now");
  assert.deepEqual([isHeaderOn(tables(editor)[0].node, "row"), isHeaderOn(tables(editor)[0].node, "column")], [false, true]);
  does("c3", insertLines("row", "after"))(editor);
  assert.equal(shape(editor).at(-1), "#||", "a header column goes on");
  editor.destroy();
  const coloured = open(SMALL);
  does("a1", paintCells("blue"), "b1")(coloured);
  assert.equal(coloured.view.dom.querySelectorAll('td[data-color="blue"]').length, 2);
  apply(coloured, paintCells(null));
  assert.equal(coloured.view.dom.querySelectorAll("[data-color]").length, 0);
  does("a1", setWidths([100.4, 20, 9_000]))(coloured);
  assert.deepEqual(widths(coloured), [[100], [60], [2_000]], "whole numbers, in their limits");
  assert.equal(coloured.view.dom.querySelector("table")!.style.width, "2162px", "as a property");
  assert.equal(json(coloured).match(/"colwidth":\[/g)!.length, 3, "only the first row holds them");
  does("a1", insertLines("column", "after"))(coloured);
  assert.deepEqual(widths(coloured), [[100], [100], [60], [2_000]], "a new one is as wide as its neighbour");
  does("A", deleteLines("row"))(coloured);
  assert.deepEqual(widths(coloured), [[100], [100], [60], [2_000]], "they go to the next row");
  coloured.destroy();
  assert.deepEqual(after(SMALL, does("a1", clearCells(), "b2")), ["#A|#B|#C", "||c1", "||c2", "a3|b3|c3"]);
});

test("the whole table, the header row, a row and a column get a colour in one step", () => {
  const all = { top: 0, left: 0, bottom: 4, right: 3 };
  for (const [area, count] of [[all, 12], [{ ...all, bottom: 1 }, 3], [{ ...all, top: 2, bottom: 3 }, 3], [{ ...all, left: 1, right: 2 }, 4]] as const) {
    const editor = open(SMALL);
    const before = json(editor);
    does("b2", paintCells("green", area))(editor);
    assert.equal(editor.view.dom.querySelectorAll(':is(td, th)[data-color="green"]').length, count);
    editor.commands.undo();
    assert.equal(json(editor), before);
    editor.destroy();
  }
});

test("the last row or column next to merged cells keeps a whole table", () => {
  assert.deepEqual(after(["wide>3", "a|b|c"], does("a", deleteLines("row"))), ["#wide>3|-|-"]);
  assert.deepEqual(after(["tall^2|a", "-|b"], does("a", deleteLines("column"))), ["#tall^2", "-"]);
});

test("keys: Tab, the edges, Delete, typing and Escape on selected cells", () => {
  const editor = open(SMALL);
  go(editor, "a1");
  press(editor, "Tab");
  assert.equal(editor.state.selection.$from.parent.textContent, "b1");
  press(editor, "Tab", { shiftKey: true });
  assert.equal(editor.state.selection.$from.parent.textContent, "a1");
  go(editor, "A");
  assert.ok(press(editor, "Tab", { shiftKey: true }), "taken, and does nothing");
  assert.equal(editor.state.selection.$from.parent.textContent, "A");
  const before = json(editor);
  go(editor, "c3");
  type(editor, "!");
  press(editor, "Tab");
  type(editor, "new");
  assert.equal(shape(editor).at(-1), "new||");
  editor.commands.undo();
  editor.commands.undo();
  assert.equal(shape(editor).at(-1), "a3|b3|c3!", "the row is a step of its own");
  editor.commands.undo();
  assert.equal(json(editor), before);
  // At the start and the end of a cell nothing is joined.
  for (const [key, at] of [["Backspace", 0], ["Delete", 2]] as const) {
    go(editor, "b2");
    editor.commands.setTextSelection(editor.state.selection.from - 2 + at);
    press(editor, key);
    assert.equal(json(editor), before, key);
  }
  go(editor, "a1", "b2");
  press(editor, "Delete");
  assert.deepEqual(shape(editor), ["#A|#B|#C", "||c1", "||c2", "a3|b3|c3"]);
  editor.commands.undo();
  assert.equal(json(editor), before);
  go(editor, "b2", "a1");
  type(editor, "xy");
  assert.deepEqual(shape(editor).slice(1, 3), ["xy|b1|c1", "a2|b2|c2"], "the first cell only");
  go(editor, "b2", "c3");
  press(editor, "Escape");
  assert.ok(editor.state.selection instanceof TextSelection);
  assert.equal(editor.state.selection.$from.parent.textContent, "b2");
  editor.destroy();
});

test("the first composed letter on selected cells has a place to go", () => {
  const editor = open(SMALL);
  go(editor, "a1", "b2");
  const event = new KeyboardEvent("keydown", { key: "Process", bubbles: true, cancelable: true });
  editor.view.dom.dispatchEvent(event);
  assert.ok(!event.defaultPrevented);
  assert.ok(editor.state.selection instanceof TextSelection);
  editor.destroy();
});

test("code in a cell: Tab belongs to the code", () => {
  const editor = open(SMALL);
  go(editor, "b1");
  editor.commands.setCodeBlock();
  press(editor, "Tab");
  assert.equal(editor.state.selection.$from.parent.textContent, "b1  ");
  editor.destroy();
});

test("Shift and an arrow select cells; at the edge of the table they stay selected", () => {
  const editor = open(SMALL);
  const selected = () => (editor.state.selection instanceof CellSelection ? editor.state.selection.ranges.length : 0);
  go(editor, "b1", "b1");
  const counts = ["ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "ArrowRight", "ArrowRight", "ArrowUp"].map((key) => (assert.ok(press(editor, key, { shiftKey: true }), `${key} is taken`), selected()));
  assert.deepEqual(counts, [2, 3, 3, 3, 6, 6, 4]);
  editor.destroy();
});

test("cells that came without the name of their column get one before the first command; their own IDs stay", () => {
  const shared = new Y.Doc();
  const nameless = tableOf(SMALL);
  const strip = (node: typeof nameless.firstChild & object): typeof node => (node.isText ? node : node.type.create("column" in node.attrs ? { ...node.attrs, column: null } : node.attrs, node.content.content.map(strip), node.marks));
  Y.applyUpdate(shared, stateOf(Fragment.from(nameless.content.map(strip))));
  const state = Y.encodeStateAsUpdate(shared);
  const ids = (editor: Editor) => [...json(editor).matchAll(/"blockId":"([^"]+)"/g)].map(([, id]) => id);
  const columns = (editor: Editor) => tables(editor)[0].node.content.content.map((row) => row.content.content.map(columnKey));
  const [one, two] = [1, 2].map((clientID) => (Object.assign(new Y.Doc(), { clientID })));
  for (const copy of [one, two]) Y.applyUpdate(copy, state);
  const [here, there] = [edit(one), edit(two)];
  const before = ids(here);
  assert.ok(columns(here).flat().every((name) => !name));
  does("b2", deleteLines("row"))(here);
  assert.deepEqual(ids(here).filter((id) => !before.includes(id)), [], "no new ID");
  const names = columns(here);
  assert.deepEqual(names, [names[0], names[0], names[0]]);
  does("a1", insertLines("column", "after"))(there);
  Y.applyUpdate(one, Y.encodeStateAsUpdate(two), "other");
  Y.applyUpdate(two, Y.encodeStateAsUpdate(one), "other");
  assert.deepEqual([shape(here), shape(there)], Array(2).fill(["#A|#|#B|#C", "a1||b1|c1", "a3||b3|c3"]));
  here.commands.undo();
  assert.deepEqual(shape(here)[2], "a2||b2|c2");
  here.destroy();
  there.destroy();
});

test("in a list in a cell Tab indents first", () => {
  const editor = open(SMALL);
  go(editor, "a1");
  editor.commands.toggleBulletList();
  press(editor, "Enter");
  type(editor, "two");
  press(editor, "Tab");
  assert.equal(editor.view.dom.querySelectorAll("td ul ul").length, 1);
  press(editor, "Tab");
  assert.equal(editor.state.selection.$from.parent.textContent, "b1");
  editor.destroy();
});

test("a selection takes merged cells whole, in the direction it was made", () => {
  const editor = open(TIDES);
  go(editor, "r3c3", "Readings");
  const { selection } = editor.state;
  assert.ok(selection instanceof CellSelection);
  const texts: string[] = [];
  selection.forEachCell((cell) => texts.push(cell.textContent));
  assert.deepEqual(texts, ["Readings", "r2c2", "r2c3", "r2c4", "r3c2", "r3c3", "r3c4"]);
  assert.equal(selection.$anchorCell.nodeAfter!.textContent, "r3c3", "starts below");
  const named = (name: string) => [...editor.view.dom.querySelectorAll(`.${name}`)].map((cell) => cell.textContent);
  assert.deepEqual([named("at-top"), named("at-start"), named("at-bottom")], [["Readings"], ["Readings", "r2c2", "r3c2"], ["r3c2", "r3c3", "r3c4"]], "one outline around all");
  // The header is only partly between these two.
  for (const [from, to, head] of [["Port", "r2c2", "r2c4"], ["r2c2", "Port", "Port"]]) {
    go(editor, from, to);
    const cells = editor.state.selection as CellSelection;
    assert.deepEqual([cells.ranges.length, cells.$headCell.nodeAfter!.textContent], [6, head]);
  }
  apply(editor, selectLines("column", { from: 0, to: 1 }));
  assert.ok((editor.state.selection as CellSelection).isColSelection());
  apply(editor, selectLines());
  assert.ok((editor.state.selection as CellSelection).isColSelection() && (editor.state.selection as CellSelection).isRowSelection());
  editor.destroy();
});

/** What a copy leaves on the clipboard, and its paste elsewhere, as the browser does it. */
function clipboard(editor: Editor, kind: "copy" | "cut") {
  const data = new Map<string, string>();
  const event = Object.assign(new Event(kind, { bubbles: true, cancelable: true }), { clipboardData: { clearData: () => data.clear(), setData: (type: string, value: string) => data.set(type, value), getData: (type: string) => data.get(type) ?? "" } });
  editor.view.dom.dispatchEvent(event);
  return { html: data.get("text/html")!, text: data.get("text/plain")! };
}
test("copying, cutting and pasting cells inside the note", () => {
  const editor = open(SMALL);
  go(editor, "a1", "b2");
  const copied = clipboard(editor, "copy");
  assert.equal(copied.text, "a1\tb1\na2\tb2", "for a spreadsheet");
  assert.match(copied.html, /<table.*<tr.*<td/s);
  go(editor, "c3");
  editor.view.pasteHTML(copied.html);
  assert.deepEqual(shape(editor), ["#A|#B|#C|#", "a1|b1|c1|", "a2|b2|c2|", "a3|b3|a1|b1", "||a2|b2"], "the table grows");
  assert.deepEqual(problems(editor), []);
  const ids = [...json(editor).matchAll(/"blockId":"([^"]+)"/g)].map(([, id]) => id);
  assert.equal(new Set(ids).size, ids.length);
  editor.commands.undo();
  assert.deepEqual(shape(editor), ["#A|#B|#C", ...SMALL.slice(1)]);
  go(editor, "a1", "b1");
  const cut = clipboard(editor, "cut");
  assert.equal(shape(editor)[1], "||c1", "the cells stay");
  go(editor, "a3");
  editor.view.pasteHTML(cut.html);
  assert.equal(shape(editor)[3], "a1|b1|c3");
  editor.commands.setTextSelection(editor.state.doc.content.size - 1);
  editor.view.pasteHTML(cut.html);
  assert.deepEqual(shape(editor, 1), ["a1|b1"], "outside a table they get one");
  editor.state.doc.check();
  editor.destroy();
});

test("pasting from a spreadsheet, over merged cells and into a larger selection", () => {
  const sheet = '<html xmlns:x="urn:schemas-microsoft-com:office:excel"><body><table border=0 cellpadding=0 style="border-collapse:collapse;width:96pt"><col width=64 span=2 style="width:48pt"><tr height=20><td height=20 class=xl65 width=64 style="width:48pt">1,5</td><td align=right>2</td></tr><tr><td colspan=2 style="font-weight:700">Sum</td></tr></table></body></html>';
  const editor = open(TIDES);
  go(editor, "r3c1");
  editor.view.pasteHTML(sheet);
  assert.deepEqual(shape(editor), ["#Port|#Readings>3|-|-", "r2c1|r2c2|r2c3|r2c4", "1,5|2|r3c3|r3c4", "Sum>2|-|r4c3|r4c4"]);
  editor.commands.undo();
  // Into a part of the merged header: it is split, and the words that are not written over stay.
  const before = json(editor);
  go(editor, "Port");
  editor.view.pasteHTML("<table><tr><td>1</td><td>2</td></tr></table>");
  assert.deepEqual(shape(editor)[0], "#1|#2|#|#");
  editor.commands.undo();
  assert.equal(json(editor), before);
  go(editor, "r2c1", "r3c4");
  editor.view.pasteHTML("<table><tr><td>x</td><td>y</td></tr></table>");
  assert.deepEqual(shape(editor).slice(1, 3), ["x|y|x|y", "x|y|x|y"], "as often as it fits");
  // One selected cell is a place, not a limit.
  go(editor, "r4c1", "r4c1");
  editor.view.pasteHTML("<table><tr><td>1</td><td>2</td></tr><tr><td>3</td><td>4</td></tr></table>");
  assert.deepEqual(shape(editor).slice(3), ["1|2|r4c3|r4c4", "3|4||"]);
  assert.deepEqual(problems(editor), []);
  editor.state.doc.check();
  editor.destroy();
});

test("in a toggle and in a list a table has all its commands, and a cell takes no table", () => {
  for (const wrap of ["details", "listItem"]) {
    const editor = open(SMALL);
    const { nodes } = editor.schema;
    const { node, pos } = tables(editor)[0];
    const holder = wrap === "details" ? nodes.details.create(null, [nodes.detailsSummary.create(), nodes.detailsContent.create(null, node)]) : nodes.bulletList.create(null, nodes.listItem.create(null, [nodes.paragraph.create(), node]));
    editor.view.dispatch(editor.state.tr.replaceWith(pos, pos + node.nodeSize, holder));
    does("b1", insertLines("column", "after"))(editor);
    does("a1", mergeCells, "b2")(editor);
    does("c3", deleteLines("row"))(editor);
    assert.deepEqual(shape(editor), ["#A|#B|#|#C", "a1/b1/a2/b2>2^2|-||c1", "-|-||c2"], wrap);
    go(editor, "c2");
    press(editor, "Tab");
    assert.equal(shape(editor).length, 4);
    apply(editor, removeTable);
    assert.equal(tables(editor).length, 0);
    editor.state.doc.check();
    editor.destroy();
  }
  const editor = open(SMALL);
  go(editor, "a1");
  editor.view.pasteHTML("<p>x</p><table><tr><td>inner</td></tr></table>");
  assert.equal(tables(editor).length, 1);
  editor.destroy();
});

test("typing in a table writes only the letters, whatever the size of the table", () => {
  const editor = open(Array.from({ length: 30 }, (_, row) => Array.from({ length: 8 }, (_, column) => `v${row}c${column}`).join("|")));
  apply(editor, (go(editor, "v1c1"), setWidths(Array.from({ length: 8 }, () => 90))));
  const sizes: number[] = [];
  const shared = (editor.extensionManager.extensions.find(({ name }) => name === "collaboration")!.options as { document: Y.Doc }).document;
  shared.on("update", (update: Uint8Array) => sizes.push(update.length));
  go(editor, "v9c3");
  type(editor, "abc");
  assert.equal(sizes.length, 3);
  assert.ok(Math.max(...sizes) < 40, `${sizes}`);
  editor.destroy();
});

// --- Two devices ---

const addColumn = does("a1", insertLines("column", "after"));
const addRow = both(does("b2", insertLines("row", "after")), (editor) => type(editor, "typed"));
const merge = does("a1", mergeCells, "b2");
const [DELETED, SWALLOWED] = ["TYPED-IN-DELETED", "TYPED-IN-MERGED"];
/** What both show afterwards; `lost`: what one typed and the other's change took away, which lost-text recovery has to offer. */
const PAIRS: Record<string, { a: Edit; b: Edit; gives: string[]; /** The first row when the other device wins: both are a whole table. */ orFirst?: string; lost?: string[]; from?: string[] }> = {
  "insert column, insert row": { a: addColumn, b: addRow, gives: ["#A|#|#B|#C", "a1||b1|c1", "a2||b2|c2", "||typed|", "a3||b3|c3"] },
  "insert column with a header, insert row": { a: both(does("A", insertLines("column", "after")), (editor) => type(editor, "New")), b: addRow, gives: ["#A|#New|#B|#C", "a1||b1|c1", "a2||b2|c2", "||typed|", "a3||b3|c3"] },
  "insert and delete a column, insert row": { a: both(addColumn, does("c1", deleteLines("column"))), b: addRow, gives: ["#A|#|#B", "a1||b1", "a2||b2", "||typed", "a3||b3"] },
  "delete column, typing in it": { a: does("b1", deleteLines("column")), b: writes("b2", DELETED), gives: ["#A|#C", "a1|c1", "a2|c2", "a3|c3"], lost: [DELETED] },
  "delete column, insert row": { a: does("b1", deleteLines("column")), b: does("b2", insertLines("row", "after")), gives: ["#A|#C", "a1|c1", "a2|c2", "|", "a3|c3"] },
  "delete column, a new row with words in it": { a: does("b1", deleteLines("column")), b: addRow, gives: ["#A|#|#C", "a1||c1", "a2||c2", "|typed|", "a3||c3"] },
  "merge, typing in the first cell": { a: merge, b: writes("a1", "!"), gives: ["#A|#B|#C", "a1!/b1/a2/b2>2^2|-|c1", "-|-|c2", "a3|b3|c3"] },
  "merge, typing in another cell of it": { a: merge, b: writes("b2", SWALLOWED), gives: ["#A|#B|#C", "a1/b1/a2/b2>2^2|-|c1", "-|-|c2", "a3|b3|c3"], lost: [SWALLOWED] },
  "merge, insert column through it": { a: merge, b: addColumn, gives: ["#A|#|#B|#C", "a1/b1/a2/b2>3^2|-|-|c1", "-|-|-|c2", "a3||b3|c3"] },
  "merge, insert row through it": { a: merge, b: does("c1", insertLines("row", "after")), gives: ["#A|#B|#C", "a1/b1/a2/b2>2^3|-|c1", "-|-|", "-|-|c2", "a3|b3|c3"] },
  "merge, a row through it with words": { a: merge, b: both(does("b1", insertLines("row", "after")), (editor) => type(editor, "typed")), gives: ["#A|#B|#C", "a1/b1/a2/b2>2|-|c1", "|typed|", "||c2", "a3|b3|c3"] },
  "merge, delete row": { a: merge, b: does("c2", deleteLines("row")), gives: ["#A|#B|#C", "a1/b1/a2/b2>2|-|c1", "a3|b3|c3"] },
  "the same merge twice": { a: merge, b: merge, gives: ["#A|#B|#C", "a1/b1/a2/b2>2^2|-|c1", "-|-|c2", "a3|b3|c3"] },
  "split, split": { from: TIDES, a: does("Readings", splitCells), b: does("Readings", splitCells), gives: ["#Port|#Readings|#|#", ...TIDES.slice(1)] },
  "split, typing in the merged cell": { from: TIDES, a: does("Readings", splitCells), b: writes("Readings", "!"), gives: ["#Port|#Readings!|#|#", ...TIDES.slice(1)] },
  "split, insert column through it": { from: TIDES, a: does("Readings", splitCells), b: does("r2c2", insertLines("column", "after")), gives: ["#Port|#Readings>2|-|#|#", "r2c1|r2c2||r2c3|r2c4", "r3c1|r3c2||r3c3|r3c4", "r4c1|r4c2||r4c3|r4c4"], orFirst: "#Port|#Readings|#|#|#" },
  "split, insert row": { from: TIDES, a: does("Readings", splitCells), b: does("r2c2", insertLines("row", "after")), gives: ["#Port|#Readings|#|#", TIDES[1], "|||", ...TIDES.slice(2)] },
  "merge, merge beside it": { a: merge, b: does("a3", mergeCells, "c3"), gives: ["#A|#B|#C", "a1/b1/a2/b2>2^2|-|c1", "-|-|c2", "a3/b3/c3>3|-|-"] },
  "resize, insert column": { a: does("a1", setWidths([100, 200, 150])), b: addColumn, gives: ["#A|#|#B|#C", "a1||b1|c1", "a2||b2|c2", "a3||b3|c3"] },
  "resize, insert row": { a: does("a1", setWidths([100, 200, 150])), b: addRow, gives: ["#A|#B|#C", "a1|b1|c1", "a2|b2|c2", "|typed|", "a3|b3|c3"] },
  "resize, resize": { a: does("a1", setWidths([100, 200, 150])), b: does("a1", setWidths([150, 200, 100])), gives: ["#A|#B|#C", ...SMALL.slice(1)] },
  "resize, merge": { a: does("a1", setWidths([100, 200, 150])), b: merge, gives: ["#A|#B|#C", "a1/b1/a2/b2>2^2|-|c1", "-|-|c2", "a3|b3|c3"] },
  "delete row, delete column": { a: does("a2", deleteLines("row")), b: does("b1", deleteLines("column")), gives: ["#A|#C", "a1|c1", "a3|c3"] },
  "insert column, insert column": { a: addColumn, b: addColumn, gives: ["#A|#|#|#B|#C", "a1|||b1|c1", "a2|||b2|c2", "a3|||b3|c3"] },
  "header row off, insert column": { a: does("a1", toggleHeader("row")), b: addColumn, gives: ["A|#|B|C", "a1||b1|c1", "a2||b2|c2", "a3||b3|c3"] },
  "header row off twice": { a: does("a1", toggleHeader("row")), b: does("a1", toggleHeader("row")), gives: SMALL },
  "header row off, typing in it": { a: does("a1", toggleHeader("row")), b: writes("B", "TYPED-IN-HEADER"), gives: SMALL, lost: ["TYPED-IN-HEADER"] },
  // EDITOR §5.4, step 7.
  "a column in the merged header, typing and a row": { from: TIDES, a: does("r2c2", insertLines("column", "after")), b: both(writes("r3c2", "!"), does("r3c1", insertLines("row", "after"))), gives: ["#Port|#Readings>4|-|-|-", "r2c1|r2c2||r2c3|r2c4", "r3c1|r3c2!||r3c3|r3c4", "||||", "r4c1|r4c2||r4c3|r4c4"] },
};
const words = (editor: Editor) => editor.state.doc.textBetween(0, editor.state.doc.content.size, "\n");

test("two devices change one table apart: no column lost, no cell out of its column, and nothing typed goes unsaid", () => {
  const cases: unknown[] = [];
  for (const [name, { a, b, gives: usual, orFirst, lost = [], from = SMALL }] of Object.entries(PAIRS)) {
    for (const first of ["a", "b"] as const) {
      const { one, two, met, sides, close } = apart(from, a, b, first);
      const title = `${name}, ${first} first`;
      const gives = orFirst && first === "b" ? [orFirst, ...usual.slice(1)] : usual;
      assert.deepEqual(met, [gives, gives], title);
      assert.deepEqual([shape(one.editor), shape(two.editor)], [gives, gives], `${title}: after both have stored it`);
      assert.deepEqual([problems(one.editor), problems(two.editor)], [[], []], title);
      assert.equal(json(one.editor), json(two.editor), title);
      one.editor.state.doc.check();
      for (const word of lost) assert.ok(!words(one.editor).includes(word), `${title}: ${word} is there after all`);
      for (const shared of [one.shared, two.shared]) {
        const again = edit(shared);
        assert.deepEqual(shape(again), gives, `${title}: what is stored is a whole table`);
        assert.equal(json(again), json(one.editor), title);
        again.destroy();
      }
      const state = Y.encodeStateAsUpdate(one.shared);
      const stored = new Y.Doc();
      Y.applyUpdate(stored, state);
      if (first === "a" || lost.length) cases.push({ name: title, a: sides.a.map(toBase64), b: sides.b.map(toBase64), lost, updates: [toBase64(state)], content: contentOf(stored) });
      close();
    }
  }
  const file = new URL("../../../tests/fixtures/notes/tables/pairs.json", import.meta.url);
  if (process.env.UPDATE_FIXTURES) writeFileSync(file, `${JSON.stringify(cases)}\n`);
  assert.deepEqual((JSON.parse(readFileSync(file, "utf8")) as { name: string }[]).map(({ name }) => name), (cases as { name: string }[]).map(({ name }) => name), "Rust reads the same cases");
});

test("undo takes back only what this device did", () => {
  const { one, two, close } = apart(SMALL, addColumn, addRow);
  one.editor.commands.undo(); // the full stop under the table
  one.editor.commands.undo();
  assert.deepEqual(shape(one.editor), ["#A|#B|#C", "a1|b1|c1", "a2|b2|c2", "|typed|", "a3|b3|c3"]);
  Y.applyUpdate(two.shared, Y.encodeStateAsUpdate(one.shared), "other");
  assert.deepEqual(shape(two.editor), shape(one.editor));
  close();
});

test("the caret stays in its word when a table is put right around it", () => {
  const base = stateOf(tableOf(SMALL));
  const shared = new Y.Doc();
  Y.applyUpdate(shared, base);
  const other = new Y.Doc();
  Y.applyUpdate(other, base);
  const [here, there] = [edit(shared), edit(other)];
  addRow(here);
  addColumn(there);
  Y.applyUpdate(shared, Y.encodeStateAsUpdate(other), "other");
  const { $from } = here.state.selection;
  assert.deepEqual([$from.parent.textContent, $from.parentOffset], ["typed", 5]);
  here.destroy();
  there.destroy();
});

test("opening a table and putting it right writes nothing; cells without an ID are left alone", () => {
  const json = { type: "table", content: [{ type: "tableRow", content: [{ type: "tableCell" }, { type: "tableCell" }] }, { type: "tableRow", content: [{ type: "tableCell" }] }] };
  const editor = open(SMALL);
  const plain = editor.schema.nodeFromJSON(json);
  assert.equal(repaired(tables(editor)[0].node), undefined, "nothing to do");
  assert.deepEqual(repaired(plain)?.child(1).childCount, 2, "still made whole");
  const node = tables(editor)[0].node;
  const ids = new Set(node.content.content.flatMap((row) => row.content.content.map(columnKey)));
  assert.equal(ids.size, 3, "one for each column");
  const shared = new Y.Doc();
  Y.applyUpdate(shared, stateOf(tableOf(SMALL)));
  let writes = 0;
  shared.on("update", () => writes++);
  const other = edit(shared);
  other.commands.focus("start");
  assert.equal(writes, 0);
  other.destroy();
  editor.destroy();
});

test("many changes at random on two devices: both show the same whole table, and storing it twice adds nothing", () => {
  const names = (editor: Editor) => tables(editor).flatMap(({ node }) => node.content.content.flatMap((row) => row.content.content.map(columnKey)));
  const session = (seed: number, name: string, known: Set<string | undefined>): Edit => (editor) => {
    try {
      changeAtRandom(seed, name, editor);
    } finally {
      for (const column of names(editor)) known.add(column);
    }
  };
  const changeAtRandom = (seed: number, name: string, editor: Editor) => {
    const random = (below: number) => (seed = (seed * 48_271) % 2_147_483_647) % below;
    for (let step = 0; step < 4; step++) {
      const [found] = tables(editor);
      if (!found) return;
      const { map } = TableMap.get(found.node);
      const [from, to] = [0, 0].map(() => found.pos + 1 + map[random(map.length)]);
      if (random(3)) editor.commands.setTextSelection(from + found.node.nodeAt(from - found.pos - 1)!.nodeSize - 2);
      else editor.view.dispatch(editor.state.tr.setSelection(CellSelection.create(editor.state.doc, from, to)));
      const axis = random(2) ? "row" : "column";
      const changes = [insertLines(axis, random(2) ? "before" : "after"), deleteLines(axis), mergeCells, splitCells, toggleHeader(axis), duplicateLines(axis), setWidths([100, 150, 90]), clearCells(), paintCells("red")];
      const pick = random(changes.length + 4);
      if (pick < changes.length) apply(editor, changes[pick]);
      else if (pick === changes.length) editor.commands.undo();
      else if (pick === changes.length + 1) editor.view.pasteHTML("<table><tr><td>p1</td><td>p2</td></tr><tr><td colspan=2>p3</td></tr></table>");
      else type(editor, `${name}${step} `);
      editor.state.doc.check();
      assert.deepEqual(problems(editor), [], `seed ${seed}`);
    }
  };
  for (let seed = 1; seed <= 120; seed++) {
    const known = new Set<string | undefined>();
    const { one, two, met, close } = apart(["A|B>2", "a1|b1|c1", "a2^2|b2|c2", "-|b3|c3"], session(seed * 7_919, "x", known), session(seed * 104_729, "y", known), seed % 2 ? "a" : "b");
    assert.deepEqual(met[0], met[1], `seed ${seed}`);
    assert.equal(json(one.editor), json(two.editor), `seed ${seed}`);
    assert.deepEqual(problems(one.editor), [], `seed ${seed}`);
    const own = tables(one.editor)[0] && new Set(names(one.editor));
    for (const column of own ?? []) assert.ok(known.has(column), `seed ${seed}: a column that nobody made`);
    const size = (rows: string[]) => [rows.length, rows[0]?.split("|").length];
    assert.deepEqual(size(shape(one.editor)), size(met[0]), `seed ${seed}: it grew`);
    close();
  }
});
