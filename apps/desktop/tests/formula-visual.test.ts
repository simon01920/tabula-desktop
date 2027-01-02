// SPDX-License-Identifier: AGPL-3.0-only
// The formula between its two tabs, with the real MathLive field. How it looks and its keys: tests/render-check.mjs.
import "./dom.ts";
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { after, test } from "node:test";
import katex from "katex";
import { groups, insertPiece, insertSymbol, structures } from "../src/lib/editor/formula-input.ts";

// MathLive has no entry for Node, and jsdom lacks some of what it asks a browser for.
registerHooks({ resolve: (name, context, next) => (name === "mathlive" ? { url: new URL("../node_modules/mathlive/mathlive.min.mjs", import.meta.url).href, shortCircuit: true } : next(name, context)) });
const page = window as unknown as Record<string, never> & { close(): void; ShadowRoot: typeof ShadowRoot; ElementInternals: { prototype: object } };
for (const key of ["customElements", "ShadowRoot", "ElementInternals", "CustomEvent", "UIEvent", "InputEvent", "DOMRect", "AbortController"]) Object.defineProperty(globalThis, key, { value: page[key], configurable: true, writable: true });
const Watcher = class { observe() {} unobserve() {} disconnect() {} };
Object.assign(globalThis, { ResizeObserver: Watcher });
Object.assign(window, { ResizeObserver: Watcher });
Object.defineProperty(document, "fonts", { value: Object.assign([], { ready: Promise.resolve() }) });
Object.assign(HTMLElement.prototype, { scrollIntoView() {}, scroll() {} });
Reflect.deleteProperty(page.ElementInternals.prototype, "role");
const fragment = Object.getPrototypeOf(page.ShadowRoot.prototype) as ShadowRoot;
const find = fragment.querySelector;
fragment.querySelector = function (this: ShadowRoot, what: string) {
  return what === ":host > span" ? [...this.children].find((child) => child.tagName === "SPAN") ?? null : find.call(this, what);
} as typeof find;
after(() => page.close());

const { mathOptions } = await import("../src/lib/editor/schema.ts");
const { createField, endNumber, insert, isIdleSpace, paste, pieceAt, placeAt, reachesOut, read, show, toNextPlace } = await import("../src/lib/editor/formula-visual.ts");
const fresh = () => createField(document.body, "Formula");
const empty = { text: "", from: 0, to: 0 };
const renders = (latex: string) => katex.renderToString(latex, { throwOnError: true, trust: false, strict: false });

test("the three examples go over and come back", async () => {
  for (const [latex, back] of [
    ["\\frac{3}{4}", "\\frac{3}{4}"],
    ["x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}", "x=\\frac{-b\\pm\\sqrt{b^{2}-4ac}}{2a}"],
    ["\\int_{0}^{1} x^2 \\, dx", "\\int_{0}^{1}x^{2}\\,dx"],
  ]) {
    const field = await fresh();
    assert.equal(show(field, latex), true, latex);
    assert.equal(read(field), back);
    const again = await fresh();
    assert.equal(show(again, back), true);
    assert.equal(read(again), back, "a second time changes nothing more");
  }
});

test("the piece of every button goes over, empty and filled, and comes back", async () => {
  const fill = (tex: string) => [["1", "2", "3", "4"].reduce((text, digit) => text.replace("#", digit), tex), insertPiece(empty, { tex }).text];
  const all = [...structures.flatMap(({ tex }) => fill(tex)), ...Object.values(groups).flat().map(([, , tex]) => `a ${insertSymbol(empty, tex).text}b`)];
  for (const latex of all) {
    const field = await fresh();
    assert.equal(show(field, latex), true, latex);
    renders(read(field));
  }
});

test("a button's piece in the field is LaTeX that the note can show, and a selection goes into it", async () => {
  for (const piece of structures.filter(({ name }) => name !== "chemistry")) {
    const field = await fresh();
    insert(field, piece);
    assert.equal(placeAt(field)?.isBlank, true, `${piece.name}: the caret is in an empty place`);
    if (!["power", "index", "sum", "integral", "limit"].includes(piece.name)) assert.equal(pieceAt(field), piece.name);
    const count = piece.tex.split("#").length - (piece.base ? 0 : 1);
    for (let i = 0; i < count; i++) {
      field.insert(String(i + 1));
      assert.equal(toNextPlace(field), i < count - 1, `${piece.name}: Tab after ${i + 1}`);
    }
    const filled = read(field);
    renders(filled);
    for (let i = 1; i <= count; i++) assert(filled.includes(String(i)), `${piece.name}: ${filled}`);
    const other = await fresh();
    show(other, "a+b");
    other.selection = { ranges: [[0, other.lastOffset]] };
    insert(other, piece);
    assert.match(read(other), /a\+b/, piece.name);
    renders(read(other));
  }
});

test("Shift+Tab goes back through the places, and out from the first", async () => {
  const field = await fresh();
  show(field, "x = \\frac{-b}{\\sqrt{2a}}");
  field.position = field.lastOffset;
  const seen: (string | undefined)[] = [];
  while (toNextPlace(field, true)) seen.push(field.getElementInfo(field.position)?.latex);
  assert.deepEqual(seen, ["a", "", "b"]);
});

test("a formula that the field would change is refused, not rewritten", async () => {
  for (const latex of ["\\foo", "\\left( a \\middle| b \\right)", "\\boldsymbol{x}", "\\frac{1", "\\href{https://example.org}{x}", "\\htmlStyle{position:fixed}{x}", "\\begin{array}{c|c} 1 & 2 \\\\ \\hline 3 & 4 \\end{array}"]) assert.equal(show(await fresh(), latex), false, latex);
  for (const latex of ["", "\\ce{2H2 + O2 -> 2H2O}", "\\vec{v}", "\\text{ak } x>0", "x''", "{}^{14}_{6}C", "\\begin{cases} 1 & x \\\\ 2 & y \\end{cases}", "\\mathrm{H_2O}", "\\tg x", "30^\\circ"]) assert.equal(show(await fresh(), latex), true, latex);
});

test("no command that reaches out of the formula stays in the field or sets a style, however it is spelt", async () => {
  for (const [name, value] of [["htmlData", "style=position:fixed"], ["htmlData", "a<b=c,style=position:fixed"], ["htmlData", "style"], ["htmlStyle", "margin-left:-99em"], ["style", "opacity:0"], ["htmlClass", "a"], ["class", "a"], ["cssId", "a"], ["htmlId", "a"], ["href", "https://example.org"]]) {
    for (const latex of [`\\${name}{${value}}{x}`, `\\csname ${name}\\endcsname{${value}}{x}`, `^^5c${name}{${value}}{x}`, `\\ce{H2O $\\${name}{${value}}{x}$}`, `\\frac{1}{\\csname ${name}\\endcsname{${value}}{x}}`, `$$\\csname ${name}\\endcsname{${value}}{x}$$`]) {
      const field = await fresh();
      show(field, "a+");
      field.position = field.lastOffset;
      field.insert("b");
      assert.equal(paste(field, latex), "editor.formula.blocked", latex);
      assert.equal(reachesOut(field), false, latex);
      assert.doesNotMatch(read(field), /htmlData|position|opacity/, latex);
      assert.match(read(field), /^a\+b$/, `what was there stays: ${latex}`);
      // The second wall: even when it is put in past every guard, only MathLive's own styles are set.
      const raw = await fresh();
      raw.setValue(latex);
      await new Promise((done) => requestAnimationFrame(() => setTimeout(done)));
      const parts = [...raw.shadowRoot!.querySelectorAll<HTMLElement>("[part=content] *")];
      assert(parts.length > 0);
      assert(parts.every((part) => part.style.position !== "fixed" && !part.hasAttribute("href") && !part.id), latex);
      assert(parts.some((part) => part.style.height), `MathLive's own styles are set: ${latex}`);
    }
  }
});

test("undo takes back a paste or a piece alone, not what was typed before it", async () => {
  for (const add of [(field: Awaited<ReturnType<typeof fresh>>) => paste(field, "c"), (field: Awaited<ReturnType<typeof fresh>>) => insert(field, structures[0])]) {
    const field = await fresh();
    field.insert("a");
    field.insert("b");
    add(field);
    assert.notEqual(read(field), "ab");
    field.executeCommand("undo");
    assert.equal(read(field), "ab");
  }
});

test("a paste goes in as LaTeX or as text", async () => {
  for (const [text, latex] of [["$$\\frac{1}{2}$$", "\\frac{1}{2}"], ["\\sqrt{x}", "\\sqrt{x}"], ["x+1", "x+1"]]) {
    const field = await fresh();
    assert.equal(paste(field, text), undefined);
    assert.equal(read(field), latex);
  }
});

test("a paste that is too long or too deep is refused at once and leaves nothing behind", async () => {
  const field = await fresh();
  field.insert("a");
  const from = performance.now();
  assert.equal(paste(field, "x+".repeat(6_000)), "editor.formula.long");
  assert(performance.now() - from < 100, "it is not read at all");
  assert.equal(paste(field, "\\sqrt{".repeat(200) + "x" + "}".repeat(200)), "editor.formula.deep");
  assert.equal(document.querySelectorAll("math-field").length, 1, "the field that reads a paste is gone");
  assert.equal(read(field), "a");
  assert.equal(paste(field, "+b"), undefined, "the next paste works");
  assert.equal(read(field), "a+b");
});

test("the decimal sign is the one of the note's language", async () => {
  /** As VisualField does before MathLive sees a key. */
  const type = (field: Awaited<ReturnType<typeof fresh>>, text: string) => {
    for (const key of text) {
      if (!/\d/.test(key)) endNumber(field);
      if (key === " " && isIdleSpace(field)) continue;
      field.executeCommand(["typedText", key, { simulateKeystroke: true }]);
    }
    return read(field);
  };
  for (const language of ["sk", "cs", "de", "fr", "pl", "hu", "uk"]) assert.equal(type(await createField(document.body, "Formula", language), "3,5/2"), "\\frac{3{,}5}{2}", language);
  const slovak = () => createField(document.body, "Formula", "sk");
  assert.equal(type(await slovak(), "(3, 5)"), "\\left(3,5\\right)");
  const field = await slovak();
  type(field, "3,5/2,5");
  assert.equal(placeAt(field)?.end, field.position, "the caret is in the denominator, not in its comma");
  assert.equal(toNextPlace(field), false);
  assert.equal(toNextPlace(field, true), true);
  assert.equal(toNextPlace(field, true), false, "a comma is no place of its own");
  assert.equal(type(await slovak(), "f(x, y)"), "f\\left(x,y\\right)");
  assert.equal(type(await slovak(), "(a + b) / 2"), "\\frac{\\left(a+b\\right)}{2}", "a space does not leave the brackets");
  assert.equal(type(await slovak(), "x^2 + 1"), "x^{2}+1", "a space leaves the power");
  assert.equal(type(await slovak(), "f(3,x)"), "f\\left(3,x\\right)");
  assert.equal(type(await createField(document.body, "Formula", "en"), "3.5/2"), "\\frac{3.5}{2}");
  assert.equal(type(await createField(document.body, "Formula", "en"), "(3,5)"), "\\left(3,5\\right)");
});

test("the note draws every button's piece and the common school commands without a style attribute", () => {
  const school = ["\\vec{v}", "\\vec{AB}", "\\begin{cases} x+y=1 \\\\ x-y=3 \\\\ z=2 \\end{cases}", "\\oiint", "\\hat{x}", "\\bar{x}", "\\overline{AB}", "\\widehat{ABC}", "\\underbrace{a+b}_{c}", "\\binom{n}{k}", "\\sqrt[3]{\\frac{a}{b}}", "\\left( \\frac{\\frac{a}{b}}{\\frac{c}{d}} \\right)", "\\left| x \\right|", "\\cancel{x}", "\\boxed{x}", "\\xrightarrow{t}", "\\text{ak } x>0", "3{,}5", "30^\\circ", "\\begin{vmatrix} 1 & 2 \\\\ 3 & 4 \\\\ 5 & 6 \\end{vmatrix}", "\\lim_{x \\to 0}", "\\textcolor{red}{x}", "\\ce{2H2 + O2 -> 2H2O}"];
  const offered = [...structures.flatMap((piece) => [piece.icon, insertPiece(empty, piece).text, insertPiece({ text: "x", from: 0, to: 1 }, piece).text]), ...Object.values(groups).flat().map(([, , tex]) => `a ${tex}`)];
  const set = Element.prototype.setAttribute;
  const styled: string[] = [];
  let now = "";
  Element.prototype.setAttribute = function (name, value) {
    if (name === "style") styled.push(now);
    set.call(this, name, value);
  };
  try {
    for (now of [...offered, ...school]) for (const displayMode of [true, false]) katex.render(now, document.createElement("div"), { ...mathOptions, strict: false, displayMode });
  } finally {
    Element.prototype.setAttribute = set;
  }
  assert.deepEqual(styled, []);
  const holder = document.createElement("div");
  katex.render("\\vec{v}", holder, mathOptions);
  assert.match(holder.querySelector("svg")!.style.width, /em$/, "the arrow has its width");
});
