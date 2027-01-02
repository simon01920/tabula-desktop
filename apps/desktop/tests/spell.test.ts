// Spell-check of a note: what is asked, when, and which marks are shown (docs/specs/EDITOR.md §2.2).
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Editor } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";
import type { SpellCheck } from "../src/lib/bindings/SpellCheck.ts";

const { createEditor, history } = await import("../src/lib/editor/editor.ts");
const { apply } = await import("../src/lib/editor/actions.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { NoteSession } = await import("../src/lib/editor/session.ts");
const { correct, languagesOf, misspeltAt, MOST, Speller, spelling, wordsIn } = await import("../src/lib/editor/spell.ts");
const { Note } = await import("../src/lib/editor/note.svelte.ts");
const { MemoryStore } = await import("./memory.ts");
const { encode } = await import("./fixtures.ts");

const words = { words: (key: string) => key };
const schema = schemaOf(blocks(words));
type Json = Parameters<typeof encode>[1];
const text = (value: string, ...marks: object[]) => ({ type: "text", text: value, marks }) as unknown as Json;
const p = (...content: (string | Json)[]): Json => ({ type: "paragraph", content: content.map((item) => (typeof item === "string" ? text(item) : item)) });
const wait = (ms = 15) => new Promise((done) => setTimeout(done, ms));

const RIGHT = new Set(["škola", "je", "veľká", "a", "žiak", "píše"]);
const judge = (list: string[], more: Partial<SpellCheck> = {}): SpellCheck => ({ wrong: list.flatMap((word, at) => (RIGHT.has(word) ? [] : [at])), unchecked: [], states: ["checked"], ...more });

/** `ask`: in place of the worker. Every textblock counts as visible, or those that `see` lets through. */
async function open(content: Json[], { ask = async (list: string[]) => judge(list), see = () => true, pause = 1 }: { ask?: (list: string[]) => Promise<SpellCheck>; see?: (node: Node) => boolean; pause?: number } = {}) {
  const store = new MemoryStore();
  store.add({ id: "page", title: "T" }, encode(schema, { type: "doc", content } as Json));
  const opened = await store.openNote("page");
  assert.ok(opened.status === "editor");
  const session = new NoteSession(store, "page", opened, { onstate: () => {} }, 1);
  const asked: string[][] = [];
  const speller = new Speller(["sk"], (_, list) => (asked.push(list), ask(list)));
  const visible = ({ state }: Editor["view"]) => {
    const found: { node: Node; pos: number }[] = [];
    state.doc.descendants((node, pos) => void (node.isTextblock && see(node) && found.push({ node, pos })));
    return found;
  };
  const marks = spelling(speller, { visible, pause });
  const editor = createEditor(session.doc, { ...words, page: "page", quietly: session.quietly }, { element: document.body.appendChild(document.createElement("div")), extensions: [marks.extension] });
  const marked = () => [...editor.view.dom.querySelectorAll(".misspelt")].map((item) => item.textContent);
  await wait();
  return { store, session, editor, asked, speller, marks, marked };
}
/** As the student does: with the focus, at the caret. */
function type(editor: Editor, letters: string) {
  editor.view.focus();
  editor.view.hasFocus = () => true;
  for (const letter of letters) editor.view.dispatch(editor.state.tr.insertText(letter));
}

test("the words of a block: no code, links, addresses, numbers or formulas, and every place is right", () => {
  const block = schema.nodeFromJSON(
    p("Škola v2 H2O ", text("kód", { type: "code" }), " ", text("odkaz", { type: "link", attrs: { href: "https://example.org" } }), " https://example.org/ahoj jano@example.org www.example.org example.org/kto koniec.Potom ", { type: "inlineMath", attrs: { latex: "xyzzy" } } as unknown as Json, text("ve", { type: "bold" }), "ľká atď. don’t foo_bar"),
  );
  const found = wordsIn(block);
  assert.deepEqual(found.map((word) => word.text), ["Škola", "veľká", "atď", "don’t"]);
  for (const { text, from, to } of found) assert.equal(block.textBetween(from, to), text);
  assert.equal(wordsIn(block), found, "a block that did not change is not read again");
  for (const piece of ["a", "a-", "a.", " ", "a_", "ab "]) {
    const start = performance.now();
    wordsIn(schema.nodeFromJSON(p(piece.repeat(100_000 / piece.length - 1))));
    assert.ok(performance.now() - start < 2_000, `${piece}: no pasted text holds the window up`);
  }
  assert.deepEqual(wordsIn(schema.nodeFromJSON({ type: "codeBlock", content: [{ type: "text", text: "zle" }] })), []);
});

test("the languages of a note: its own, the app's without one, none for none", () => {
  const of = (spellLanguage: string | null, spellLanguage2: string | null) => languagesOf({ spellLanguage, spellLanguage2 }, "cs");
  assert.deepEqual([of("sk", null), of("sk", "en"), of("sk", "sk"), of(null, "en"), of(null, null), of("none", "en")], [["sk"], ["sk", "en"], ["sk"], ["cs", "en"], ["cs"], []]);
});

test("the languages of a note are stored in one call, again after a failure, and count at once", async () => {
  const store = new MemoryStore();
  store.add({ id: "page", title: "T", spellLanguage: "en" });
  const note = new Note(store, (await store.page("page"))!);
  const calls: unknown[][] = [];
  const { setPageLanguages } = store;
  store.setPageLanguages = async (...call) => (calls.push(call), calls.length === 1 ? undefined : setPageLanguages(...call));
  await note.change({ spellLanguage: "sk", spellLanguage2: "en" });
  assert.deepEqual([note.saved, calls], ["failed", [["page", "sk", "en"]]]);
  await note.keepTitle();
  assert.deepEqual([note.saved, calls.length], ["saved", 2]);
  await note.change({ spellLanguage: "sk", spellLanguage2: null });
  const { spellLanguage, spellLanguage2 } = (await store.page("page"))!;
  assert.deepEqual([spellLanguage, spellLanguage2], ["sk", null]);

  const { speller, marks, marked } = await open([p("skola")]);
  assert.deepEqual(marked(), ["skola"]);
  speller.speak([]);
  marks.again();
  await wait();
  assert.deepEqual(marked(), [], "no language, no marks");
});

test("marks are decorations: nothing is written, nothing to undo, and only new words are asked", async () => {
  const { editor, asked, marked, store, session } = await open([p("škola je velka a skola"), p("skola píše")]);
  assert.deepEqual(marked(), ["velka", "skola", "skola"]);
  assert.deepEqual(asked, [["škola", "je", "velka", "a", "skola", "píše"]], "each word once");
  assert.equal(editor.view.dom.querySelector(".misspelt")?.getAttribute("aria-invalid"), "spelling");
  assert.equal(history(editor).canUndo, false);
  await session.flush();
  assert.equal((await store.noteHistory("page")).points.length, 0, "no operation");
  editor.commands.setTextSelection(editor.state.doc.content.size - 1);
  editor.commands.insertContent(" novna ");
  await wait();
  assert.deepEqual(asked.slice(1), [["novna"]]);
  assert.deepEqual(marked(), ["velka", "skola", "skola", "novna"]);
});

test("a block that is out of sight is asked about when it comes into view", async () => {
  let isSeen = false;
  const { editor, asked, marked } = await open([p("skola"), p("velka")], { see: (node) => isSeen || node.textContent === "skola" });
  assert.deepEqual([asked, marked()], [[["skola"]], ["skola"]]);
  isSeen = true;
  document.dispatchEvent(new Event("scroll"));
  await wait();
  assert.deepEqual([asked.slice(1), marked()], [[["velka"]], ["skola", "velka"]]);
  editor.destroy();
});

test("the word at the caret waits until it is left; a mark that is there stays until its word changes", async () => {
  const { editor, marked } = await open([p("škola")]);
  editor.commands.setTextSelection(6);
  type(editor, " velk");
  await wait();
  assert.deepEqual(marked(), [], "still being written");
  type(editor, "a ");
  await wait();
  assert.deepEqual(marked(), ["velka"]);
  editor.commands.setTextSelection(9);
  await wait();
  assert.deepEqual(marked(), ["velka"], "a caret alone changes nothing");
  type(editor, "x");
  assert.deepEqual(marked(), [], "gone with the first letter, before any answer");
  await wait();
  assert.deepEqual(marked(), []);
  editor.commands.setTextSelection(1);
  await wait();
  assert.equal(marked().length, 1);
});

test("an answer about text that has changed meanwhile marks nothing there", async () => {
  const waiting: (() => void)[] = [];
  const { editor, marked, asked } = await open([p("velka škola")], { ask: (list) => new Promise((done) => waiting.push(() => done(judge(list)))) });
  assert.equal(waiting.length, 1);
  editor.view.dispatch(editor.state.tr.insertText("žiak", 1, 6));
  await wait();
  assert.equal(asked.length, 1, "one question at a time");
  waiting[0]();
  await wait();
  assert.deepEqual([marked(), asked[1]], [[], ["žiak"]]);
  waiting[1]();
  await wait();
  assert.deepEqual(marked(), []);
});

test("after Add, Ignore or the switch everything is asked anew, and an older answer no longer counts", async () => {
  const waiting: (() => void)[] = [];
  const { marks, marked, asked } = await open([p("velka")], { ask: (list) => new Promise((done) => waiting.push(() => done(judge(list)))) });
  RIGHT.add("velka");
  marks.again();
  RIGHT.delete("velka");
  waiting[0]();
  await wait();
  assert.deepEqual([marked(), asked.length], [[], 2], "the answer from before is dropped");
  RIGHT.add("velka");
  waiting[1]();
  RIGHT.delete("velka");
  await wait();
  assert.deepEqual(marked(), []);
  marks.again();
  await wait();
  waiting[2]();
  await wait();
  assert.deepEqual(marked(), ["velka"]);
});

test("a word without an answer shows no mark and is asked once more, with few others", async () => {
  let round = 0;
  const open_ = (list: string[]) => judge(list, { wrong: [], unchecked: list.map((_, at) => at) });
  const { asked, marked } = await open([p("velka skola")], { ask: async (list) => (round++ ? open_(list) : open_(list)) });
  await wait();
  assert.deepEqual([asked, marked()], [[["velka", "skola"], ["velka", "skola"]], []], "twice, then never again");
  const second = await open([p("velka skola")], { ask: async (list) => (round++ === 2 ? open_(list) : judge(list)) });
  await wait();
  assert.deepEqual([second.asked.length, second.marked()], [2, ["velka", "skola"]]);
});

test("never more than 2,000 words at a time, and all of them in the end", async () => {
  const letters = (n: number): string => (n ? letters(Math.floor(n / 26)) + String.fromCharCode(97 + (n % 26)) : "x");
  const many = Array.from({ length: 2_500 }, (_, n) => letters(n + 1));
  const { asked, marked } = await open([p(many.join(" "))]);
  await wait(200);
  assert.deepEqual([asked.map((list) => list.length), marked().length], [[MOST, 500], 2_500]);
});

test("a missing dictionary is told, and a checker that fails harms nothing", async () => {
  const states: string[][] = [];
  const speller = new Speller(["sk", "en"], async () => ({ wrong: [], unchecked: [], states: ["checked", "noPack"] }));
  speller.onstates = () => states.push(speller.states);
  assert.ok(await speller.learn(["skola"]));
  assert.deepEqual([states, speller.isWrong("skola")], [[["checked", "noPack"]], false]);
  const silent = new Speller([], async () => assert.fail("nothing is asked for a note without a language"));
  assert.deepEqual(silent.next(["skola"]), []);
  // No worker: nothing was judged, so the words are asked again the next time.
  const none = new Speller(["sk"], async () => ({ wrong: [], unchecked: [], states: ["noWorker"] }));
  assert.equal(await none.learn(["skola"]), false);
  assert.deepEqual(none.next(["skola"]), ["skola"]);
  const { editor, marked } = await open([p("skola")], { ask: () => Promise.reject(new Error("gone")) });
  editor.commands.setTextSelection(6);
  type(editor, " ok");
  await wait();
  assert.deepEqual([marked(), editor.getText()], [[], "skola ok"]);
});

test("a suggestion replaces the word with its formatting, as one step of undo apart from the typing", async () => {
  const { editor, marked } = await open([p("je ", text("skola", { type: "bold" }), " a")]);
  editor.commands.setTextSelection(1);
  type(editor, "píše ");
  await wait();
  assert.equal(misspeltAt(editor.state, 2), undefined);
  const word = misspeltAt(editor.state, 11)!;
  assert.equal(word.text, "skola");
  assert.ok(apply(editor, correct(word, "škola")));
  type(editor, "!");
  await wait();
  assert.deepEqual([editor.getText(), marked()], ["píše je škola! a", []]);
  assert.match(editor.getHTML(), /<strong>škola!?<\/strong>/);
  editor.commands.undo();
  editor.commands.undo();
  assert.equal(editor.getText(), "píše je skola a", "the word alone");
  editor.commands.setTextSelection(11);
  await wait();
  assert.deepEqual(marked(), ["skola"], "undo brings the mark back, also with the caret at the word");
  assert.equal(apply(editor, correct({ ...word, text: "other" }, "škola")), false, "not if the word is another one now");
});

test("no mark is drawn while a word is being composed", async () => {
  const { editor, marked } = await open([p("škola velka")], { pause: 5 });
  const view = editor.view as unknown as { composing: boolean };
  editor.view.dispatch(editor.state.tr.insertText("skola ", 1));
  Object.defineProperty(view, "composing", { value: true, configurable: true });
  await wait(30);
  assert.deepEqual(marked(), ["velka"]);
  Object.defineProperty(view, "composing", { value: false, configurable: true });
  await wait(30);
  assert.deepEqual(marked(), ["skola", "velka"]);
});
