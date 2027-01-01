// Added by the independent review of N6 (docs/reviews/2027-01-01-tables.md): IDs, columns, the pairs that were not tested, pastes.
// UPDATE_FIXTURES=1 writes tests/fixtures/notes/tables/review.json, read by crates/tabula-notes/tests/tables_review.rs.
// REVIEW_SEEDS=<n> and REVIEW_OUT=<file>: random sessions for the same Rust test.
import "./dom.ts";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { test } from "node:test";
import type { Editor } from "@tiptap/core";
import { CellSelection, TableMap } from "@tiptap/pm/tables";
import * as Y from "yjs";
import type { Edit } from "./tables.ts";

const { apart, edit, go, open, problems, shape, stateOf, tableOf, tables, type } = await import("./tables.ts");
const { apply } = await import("../src/lib/editor/actions.ts");
const { contentOf } = await import("../src/lib/editor/editor.ts");
const { toBase64 } = await import("../src/lib/editor/store.ts");
const { clearCells, deleteLines, duplicateLines, insertLines, mergeCells, paintCells, setWidths, splitCells, toggleHeader } = await import("../src/lib/editor/table/grid.ts");
const { columnKey, placed } = await import("../src/lib/editor/table/columns.ts");

type Change = Parameters<typeof apply>[1];
const SMALL = ["A|B|C", "a1|b1|c1", "a2|b2|c2", "a3|b3|c3"];
const does = (from: string, change: Change, to?: string): Edit => (editor) => (go(editor, from, to), assert.ok(apply(editor, change), `refused at ${from}`));
const writes = (at: string, text: string): Edit => (editor) => (go(editor, at), type(editor, text));
const pastes = (at: string, html: string, to?: string): Edit => (editor) => (go(editor, at, to), editor.view.pasteHTML(html));
const words = (editor: Editor) => editor.state.doc.textBetween(0, editor.state.doc.content.size, "\n");
const json = (editor: Editor) => JSON.stringify(editor.getJSON());

/** Blocks that share an ID; cells that do not name the column they are in; columns that share a name. */
function wrong(editor: Editor) {
  const ids = new Map<string, number>();
  editor.state.doc.descendants((node) => void (node.attrs.blockId && ids.set(node.attrs.blockId as string, (ids.get(node.attrs.blockId as string) ?? 0) + 1)));
  const lies: string[] = [];
  let shared = 0;
  for (const { node } of tables(editor)) {
    const own = new Map<number, Map<string, string[]>>();
    for (const { cell, left } of placed(node)) {
      const keys = own.get(left) ?? new Map<string, string[]>();
      own.set(left, keys);
      const key = columnKey(cell) ?? "none";
      keys.set(key, [...(keys.get(key) ?? []), cell.textContent || "(empty)"]);
    }
    for (const [left, keys] of own) if (keys.size > 1) lies.push(`column ${left}: ${[...keys.values()].map((cells) => cells.join("+")).join(" / ")}`);
    const main = [...own.values()].map((keys) => [...keys].sort((a, b) => b[1].length - a[1].length)[0][0]);
    shared += main.length - new Set(main).size;
  }
  return { twice: [...ids.values()].filter((count) => count > 1).length, lies, shared };
}
const FINE = { twice: 0, lies: [], shared: 0 };

const TWO = "<table><tr><td>P1</td><td>P2</td></tr><tr><td>P3</td><td>P4</td></tr></table>";
/** What a copy leaves on the clipboard. */
function copied(editor: Editor) {
  const data = new Map<string, string>();
  const clipboardData = { clearData: () => data.clear(), setData: (type: string, value: string) => data.set(type, value), getData: (type: string) => data.get(type) ?? "" };
  editor.view.dom.dispatchEvent(Object.assign(new Event("copy", { bubbles: true, cancelable: true }), { clipboardData }));
  return { html: data.get("text/html")!, text: data.get("text/plain")! };
}
test("every ID is one block's, and every cell names the column it is in, after each way cells get somewhere", () => {
  const two = "<table><tr><td>x</td><td>y</td></tr></table>";
  const ways: Record<string, Edit> = {
    "a column duplicated": does("b1", duplicateLines("column")),
    "a row duplicated": does("b1", duplicateLines("row")),
    "foreign cells over two": pastes("b1", two),
    "one pasted row into a larger selection": pastes("a1", "<table><tr><td>x</td></tr></table>", "c3"),
    "the table grows": pastes("c3", two),
    split: (editor) => (does("a1", mergeCells, "c3")(editor), apply(editor, splitCells)),
    "a table from elsewhere, under this one": (editor) => (editor.commands.setTextSelection(editor.state.doc.content.size - 1), editor.view.pasteHTML(TWO)),
    "cells copied here, pasted under the table": (editor) => {
      go(editor, "a1", "b2");
      const { html } = copied(editor);
      editor.commands.setTextSelection(editor.state.doc.content.size - 1);
      editor.view.pasteHTML(html);
    },
    "cells copied here, pasted in other columns": (editor) => {
      go(editor, "a1", "b2");
      const { html } = copied(editor);
      go(editor, "b2");
      editor.view.pasteHTML(html);
    },
    "a header switched": does("a1", toggleHeader("row")),
  };
  const found: Record<string, unknown> = {};
  for (const [name, run] of Object.entries(ways)) {
    const editor = open(SMALL);
    run(editor);
    const now = wrong(editor);
    if (JSON.stringify(now) !== JSON.stringify(FINE)) found[name] = now;
    editor.destroy();
  }
  assert.deepEqual(found, {});
});

const addColumn = does("a1", insertLines("column", "after"));
const merge = does("a1", mergeCells, "b2");
const W = "TYPED-BY-ONE";
const PAIRS: Record<string, [Edit, Edit, string[]?]> = {
  "delete row, typing in it": [does("b2", deleteLines("row")), writes("b2", W), [W]],
  "paste over, typing in a cell of it": [pastes("a1", TWO), writes("b2", W), [W]],
  "paste over, insert column": [pastes("a1", TWO), addColumn],
  "merge, insert row": [merge, does("b1", insertLines("row", "after"))],
  "merge, insert column": [merge, addColumn],
  "header row off, merge across it": [does("a1", toggleHeader("row")), does("A", mergeCells, "b1")],
  "header row off, merge below": [does("a1", toggleHeader("row")), merge],
  "insert column, insert column": [addColumn, addColumn],
  "duplicate column, typing in it": [does("b1", duplicateLines("column")), writes("b2", W), [W]],
  "overlapping merges": [merge, does("b2", mergeCells, "c3")],
  "merge, typing in the row below": [merge, writes("b3", W), [W]],
  "merge, split of the same": [merge, (editor) => (merge(editor), apply(editor, splitCells))],
  "clear, typing": [does("a1", clearCells(), "c3"), writes("b2", W), [W]],
  "colour, typing": [does("a1", paintCells("red"), "c3"), writes("b2", W), [W]],
  "table deleted by rows, typing": [does("A", deleteLines("row"), "a3"), writes("b2", W), [W]],
};
/** In both versions, or typed by one, and gone from the merge: nobody removed it on purpose, so recovery has to offer it. */
const mustOffer = (sides: string[], now: string, typed: string[]) =>
  [...["a1", "b1", "c1", "a2", "b2", "c2", "a3", "b3", "c3"].filter((word) => sides.every((side) => side.includes(word))), ...typed.filter((word) => sides.some((side) => side.includes(word)))].filter((word) => !now.includes(word));
type Case = { name: string; a: string[]; b: string[]; updates: string[]; content: unknown; typed: string[] };
const caseOf = (name: string, { one, sides }: ReturnType<typeof apart>, typed: string[]): Case => {
  const state = Y.encodeStateAsUpdate(one.shared);
  const stored = new Y.Doc();
  Y.applyUpdate(stored, state);
  return { name, a: sides.a.map(toBase64), b: sides.b.map(toBase64), updates: [toBase64(state)], content: contentOf(stored), typed };
};
test("the pairs the review adds: the same whole table on both, IDs in order, reopened the same", () => {
  const cases: Case[] = [];
  const found: string[] = [];
  for (const [name, [a, b, typed = []]] of Object.entries(PAIRS)) {
    for (const first of ["a", "b"] as const) {
      const sides: string[] = [];
      const wrap = (run: Edit): Edit => (editor) => (run(editor), sides.push(words(editor)));
      const all = apart(SMALL, wrap(a), wrap(b), first);
      const { one, two, met } = all;
      const title = `${name}, ${first} first`;
      if (process.env.REVIEW_SHOW) console.log(title, shape(one.editor), typed.map((word) => `${word}: ${words(one.editor).split(word).length - 1}`), JSON.stringify(wrong(one.editor)));
      assert.deepEqual(met[0], met[1], title);
      assert.equal(json(one.editor), json(two.editor), title);
      assert.deepEqual(problems(one.editor), [], title);
      one.editor.state.doc.check();
      const again = edit(one.shared);
      assert.equal(json(again), json(one.editor), title);
      again.destroy();
      const now = wrong(one.editor);
      if (now.twice || now.shared || now.lies.length) found.push(`${title}: ${JSON.stringify(now)}`);
      cases.push(caseOf(title, all, mustOffer(sides, words(one.editor), typed)));
      all.close();
    }
  }
  const file = new URL("../../../tests/fixtures/notes/tables/review.json", import.meta.url);
  if (process.env.UPDATE_FIXTURES) writeFileSync(file, `${JSON.stringify(cases)}\n`);
  assert.deepEqual((JSON.parse(readFileSync(file, "utf8")) as Case[]).map(({ name }) => name), cases.map(({ name }) => name));
  assert.deepEqual(found, []);
});

test("one cell pasted over many, then a column here and a row there: every cell in its column", () => {
  const found: string[][] = [];
  const base = new Y.Doc();
  const filled = edit((Y.applyUpdate(base, stateOf(tableOf(SMALL))), base));
  pastes("a1", "<table><tr><td>x</td></tr></table>", "c3")(filled);
  const state = Y.encodeStateAsUpdate(base);
  filled.destroy();
  for (const first of [1, 2]) {
    const [one, two] = [first, 3 - first].map((clientID) => Object.assign(new Y.Doc(), { clientID }));
    for (const shared of [one, two]) Y.applyUpdate(shared, state);
    const [here, there] = [edit(one), edit(two)];
    does("A", insertLines("column", "after"))(here);
    does("x", insertLines("row", "after"))(there);
    type(there, "typed");
    Y.applyUpdate(one, Y.encodeStateAsUpdate(two), "other");
    found.push(shape(here));
    here.destroy();
    there.destroy();
  }
  const right = ["#A|#|#B|#C", "x||x|x", "typed|||", "x||x|x", "x||x|x"];
  assert.deepEqual(found, [right, right]);
});

test("cells copied under their table make a table like any other: what two devices then do in it", () => {
  const base = new Y.Doc({ gc: false });
  const editor = edit((Y.applyUpdate(base, stateOf(tableOf(SMALL))), base));
  go(editor, "a1", "c3");
  const { html } = copied(editor);
  editor.commands.setTextSelection(editor.state.doc.content.size - 1);
  editor.view.pasteHTML(html);
  const [{ pos, node }] = tables(editor);
  editor.view.dispatch(editor.state.tr.delete(pos, pos + node.nodeSize));
  editor.destroy();
  const state = Y.encodeStateAsUpdate(base);
  const row = does("b2", insertLines("row", "after"));
  const typedRow: Edit = (editor) => (row(editor), type(editor, W));
  const pairs: Record<string, [Edit, Edit, string[]]> = {
    "the same row deleted": [does("a2", deleteLines("row")), does("a2", deleteLines("row")), ["a1|b1|c1", "a3|b3|c3"]],
    "a row deleted, typing in it": [does("a2", deleteLines("row")), writes("b2", "!"), ["a1|b1|c1", "a3|b3|c3"]],
    "a new row with words, a column deleted": [typedRow, does("b1", deleteLines("column")), ["a1||c1", "a2||c2", `|${W}|`, "a3||c3"]],
    "two new rows": [typedRow, typedRow, ["a1|b1|c1", "a2|b2|c2", `|${W}|`, `|${W}|`, "a3|b3|c3"]],
  };
  const found: Record<string, string[]> = {};
  const right: Record<string, string[]> = {};
  const cases: Case[] = [];
  for (const [name, [a, b, gives]] of Object.entries(pairs)) {
    const sides: string[] = [];
    const [one, two] = [a, b].map((run, index) => {
      const shared = Object.assign(new Y.Doc({ gc: false }), { clientID: index + 1 });
      Y.applyUpdate(shared, state);
      const editor = edit(shared);
      run(editor);
      sides.push(words(editor));
      return { shared, editor };
    });
    const [fromA, fromB] = [one, two].map(({ shared }) => Y.encodeStateAsUpdate(shared));
    Y.applyUpdate(one.shared, fromB, "other");
    found[name] = shape(one.editor);
    right[name] = gives;
    const now = Y.encodeStateAsUpdate(one.shared);
    const stored = new Y.Doc();
    Y.applyUpdate(stored, now);
    cases.push({ name, a: [toBase64(fromA)], b: [toBase64(fromB)], updates: [toBase64(now)], content: contentOf(stored), typed: mustOffer(sides, words(one.editor), [W]) });
    one.editor.destroy();
    two.editor.destroy();
  }
  if (process.env.REVIEW_PASTED) writeFileSync(process.env.REVIEW_PASTED, JSON.stringify(cases));
  assert.deepEqual(found, right);
});

/** Random sessions: everything typed is a word of its own, so what is doubled or gone can be counted. */
const SEEDS = Number(process.env.REVIEW_SEEDS ?? 0);
/** Always: those that doubled a word or widened the table once. */
const KNOWN = [69, 88, 219, 254, 269, 318];
test("random sessions", () => {
  const cases: Case[] = [];
  const doubled: string[] = [];
  const ids = { twice: 0, lies: 0, shared: 0 };
  const session = (seed: number, name: string, log: string[], typed: string[]): Edit => (editor) => {
    const random = (below: number) => (seed = (seed * 48_271) % 2_147_483_647) % below;
    for (let step = 0; step < 4; step++) {
      const [found] = tables(editor);
      if (!found) return;
      const { map } = TableMap.get(found.node);
      const [from, to] = [0, 0].map(() => found.pos + 1 + map[random(map.length)]);
      const text = (pos: number) => found.node.nodeAt(pos - found.pos - 1)!.textContent;
      if (random(3)) editor.commands.setTextSelection(from + found.node.nodeAt(from - found.pos - 1)!.nodeSize - 2);
      else editor.view.dispatch(editor.state.tr.setSelection(CellSelection.create(editor.state.doc, from, to)));
      const axis = random(2) ? "row" : "column";
      const names = ["insert", "delete", "merge", "split", "header", "widths", "clear"];
      const changes = [insertLines(axis, random(2) ? "before" : "after"), deleteLines(axis), mergeCells, splitCells, toggleHeader(axis), setWidths([100, 150, 90]), clearCells()];
      const pick = random(changes.length + 4);
      const where = editor.state.selection instanceof CellSelection ? `[${text(from)}..${text(to)}]` : `[${text(from)}]`;
      if (pick < changes.length) {
        if (apply(editor, changes[pick])) log.push(`${name}: ${names[pick]} ${axis} ${where}`);
      } else {
        const word = `${name}w${step}q`;
        type(editor, word);
        typed.push(word);
        log.push(`${name}: type ${word} ${where}`);
      }
    }
  };
  const count = (text: string, word: string) => text.split(word).length - 1;
  let widened = 0;
  for (const seed of SEEDS ? Array.from({ length: SEEDS }, (_, index) => index + 1) : KNOWN) {
    const log: string[] = [];
    const typed: string[] = [];
    let sides: string[] = [];
    const made = new Set<string | undefined>();
    let widest = 0;
    const columns = (editor: Editor) => [...new Set(tables(editor).flatMap(({ node }) => placed(node).map(({ cell }) => columnKey(cell))))];
    const wrap = (run: Edit): Edit => (editor) => (run(editor), columns(editor).forEach((name) => made.add(name)), (widest = Math.max(widest, ...tables(editor).map(({ node }) => TableMap.get(node).width))), sides.push(words(editor)));
    const all = apart(["A|B>2", "a1|b1|c1", "a2^2|b2|c2", "-|b3|c3"], wrap(session(seed * 7_919, "x", log, typed)), wrap(session(seed * 104_729, "y", log, typed)), seed % 2 ? "a" : "b");
    const { one, two, met } = all;
    assert.deepEqual(met[0], met[1], `seed ${seed}`);
    assert.equal(json(one.editor), json(two.editor), `seed ${seed}`);
    assert.deepEqual(problems(one.editor), [], `seed ${seed}`);
    one.editor.state.doc.check();
    const now = words(one.editor);
    for (const word of ["a1", "b1", "c1", "a2", "b2", "c2", "b3", "c3", ...typed]) {
      const [most, here] = [Math.max(...sides.map((side) => count(side, word))), count(now, word)];
      if (here > Math.max(1, most)) doubled.push(`seed ${seed} "${word}" ${here}×: ${log.join("; ")} => ${shape(one.editor).join("  ")}`);
    }
    const there = tables(one.editor)[0];
    if (there && (columns(one.editor).some((name) => !made.has(name)) || TableMap.get(there.node).width > Math.max(widest, made.size))) widened++;
    const state = wrong(one.editor);
    ids.twice += +!!state.twice;
    ids.lies += +!!state.lies.length;
    ids.shared += +!!state.shared;
    cases.push(caseOf(`seed ${seed}: ${log.join("; ")}`, all, mustOffer(sides, now, typed)));
    all.close();
    sides = [];
  }
  const seeds = new Set(doubled.map((line) => line.split(" ")[1]));
  console.log(`${SEEDS} sessions; doubled words in ${seeds.size}; sessions with a repeated ID ${ids.twice}, a cell that names another column ${ids.lies}, two columns with one key ${ids.shared}`);
  console.log(doubled.slice(0, 12).join("\n"), `widened: ${widened}`);
  assert.deepEqual([doubled, widened], [[], 0]);
  if (process.env.REVIEW_OUT) writeFileSync(process.env.REVIEW_OUT, JSON.stringify(cases));
});

test("what a spreadsheet, and somebody hostile, puts on the clipboard", () => {
  const paste = (html: string, text?: string) => {
    const editor = open(SMALL);
    go(editor, "a1");
    if (text === undefined) editor.view.pasteHTML(html);
    else editor.view.pasteText(text);
    const out = { rows: shape(editor), json: json(editor), dom: editor.view.dom.innerHTML, fine: problems(editor).length === 0 && (editor.state.doc.check(), true) };
    editor.destroy();
    return out;
  };
  // Line breaks inside a cell, as Excel and Sheets write them.
  const breaks = paste('<table><tr><td>one<br style="mso-data-placement:same-cell">two</td><td>"quoted"</td></tr></table>');
  assert.ok(breaks.fine && breaks.rows[1].startsWith("one"), JSON.stringify(breaks.rows));
  assert.match(breaks.json, /hardBreak|"two"/);
  const plain = paste("", '1\t"two\nlines"\t3\n4\t5\t6');
  console.log("plain text with tabs:", JSON.stringify(plain.rows));
  const bad = [
    '<table><tr><td colspan="100000000">x</td></tr></table>',
    '<table><tr><td rowspan="100000000">x</td></tr></table>',
    '<table><tr><td colspan="-3" rowspan="0">x</td><td colspan="1e9">y</td></tr></table>',
    '<table><tr><td data-colwidth="-5,99999999">x</td></tr></table>',
    '<table><tr><td background="javascript:alert(1)" data-color="red;x" style="background:url(http://x)">x</td></tr></table>',
    '<table><tr><td><table><tr><td>inner</td></tr></table></td></tr></table>',
    '<table><tr><td onclick="alert(1)"><img src=x onerror=alert(1)><script>alert(1)</script>x</td></tr></table>',
    "<table><tr></tr><tr></tr></table>",
  ];
  for (const html of bad) {
    const from = performance.now();
    const out = paste(html);
    assert.ok(out.fine, html);
    assert.ok(performance.now() - from < 3_000, `${html} took too long`);
    assert.doesNotMatch(out.dom, /onerror|onclick|<script|javascript:|url\(/, html);
    console.log(html.slice(0, 70), JSON.stringify(out.rows).slice(0, 160), /"background":"[^"]*"/.exec(out.json)?.[0] ?? "", /"colwidth":\[[^\]]*\]/.exec(out.json)?.[0] ?? "");
  }
});
