// SPDX-License-Identifier: AGPL-3.0-only
import assert from "node:assert/strict";
import { test } from "node:test";
import katex from "katex";
import "katex/contrib/mhchem";
import { around, type Edit, groups, insertPiece, insertSymbol, nextStop, structures } from "../src/lib/editor/formula-input.ts";

const empty: Edit = { text: "", from: 0, to: 0 };
const type = ({ text, from, to }: Edit, more: string): Edit => ({ text: text.slice(0, from) + more + text.slice(to), from: from + more.length, to: from + more.length });
const press = (edit: Edit, name: string) => insertPiece(edit, structures.find((s) => s.name === name)!);
const tab = (edit: Edit, back = false): Edit => {
  const at = nextStop(edit.text, edit.from, back);
  assert.notEqual(at, undefined, `nowhere to go in ${edit.text}`);
  return { ...edit, from: at!, to: at! };
};
const marked = (edit: Edit) => around(edit.text, edit.from).map(([a, b]) => edit.text.slice(a, b));

test("the three examples of the drawing", () => {
  let e = type(tab(type(press(empty, "fraction"), "3")), "4");
  assert.equal(e.text, "\\frac{3}{4}");
  assert.equal(nextStop(e.text, e.from), undefined);

  e = press(type(empty, "x = "), "fraction");
  e = insertSymbol(type(e, "-b "), "\\pm");
  e = type(press(e, "sqrt"), "b^2 - 4ac");
  e = type(tab(e), "2a");
  assert.equal(e.text, "x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}");
  assert.deepEqual(marked(e), ["\\frac{", "}{", "}"]);

  e = type(tab(type(press(empty, "integral"), "0")), "1");
  e = type(tab(e), "x^2");
  assert.equal(e.text, "\\int_{0}^{1} x^2 \\, dx");
  assert.equal(nextStop(e.text, e.from), undefined);
});

test("a selection becomes the first argument", () => {
  const x: Edit = { text: "x", from: 0, to: 1 };
  assert.deepEqual(press(x, "fraction"), { text: "\\frac{x}{}", from: 9, to: 9 });
  assert.deepEqual(press(x, "power"), { text: "x^{}", from: 3, to: 3 });
  assert.equal(press({ text: "a+b", from: 0, to: 3 }, "index").text, "{a+b}_{}");
  assert.deepEqual(press(x, "root"), { text: "\\sqrt[]{x}", from: 6, to: 6 });
});

test("Shift+Tab goes to the pair before, and out from the first", () => {
  const e = type(tab(type(press(empty, "fraction"), "3")), "4");
  const back = tab(e, true);
  assert.equal(back.from, "\\frac{3".length);
  assert.equal(nextStop(back.text, back.from, true), undefined);
  assert.equal(nextStop("\\{a\\} x", 0), undefined);
});

test("every button renders, empty and filled", () => {
  const options = { throwOnError: true, trust: false, maxExpand: 1_000, maxSize: 50 };
  for (const piece of structures) {
    katex.renderToString(piece.icon, options);
    katex.renderToString(insertPiece(empty, piece).text, options);
    katex.renderToString(insertPiece({ text: "x", from: 0, to: 1 }, piece).text, options);
  }
  for (const [, , tex] of Object.values(groups).flat()) katex.renderToString(`a ${insertSymbol(empty, tex).text}b`, options);
});

test("a symbol keeps its own space, also before a space", () => {
  const e = insertSymbol({ text: "\\int_{0}^{1}  \\, dx", from: 13, to: 13 }, "\\pi");
  assert.equal(e.text, "\\int_{0}^{1} \\pi  \\, dx");
  assert.equal(e.text.slice(0, e.from), "\\int_{0}^{1} \\pi ");
});
