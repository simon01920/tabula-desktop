// A link to a page: what `[[` takes, what leaves the app as words, and that a page made for a link goes back with it.
import assert from "node:assert/strict";
import test from "node:test";
import "./dom.ts";
import * as Y from "yjs";
import { findSuggestionMatch } from "@tiptap/suggestion";
import type { PageView } from "../src/lib/bindings/PageView";
import { apply } from "../src/lib/editor/actions.ts";
import { createEditor, linkStep } from "../src/lib/editor/editor.ts";
import { items, matching } from "../src/lib/editor/insert.ts";
import { isLinkQuery, linkable, linkTo, madePages, pageOf } from "../src/lib/editor/page-links.ts";

const open = (options: Parameters<typeof createEditor>[1]) => createEditor(new Y.Doc(), options, { element: document.createElement("div") });
const page = (id: string, title: string, lastEditedAt: number, kind = "note") => ({ id, title, kind, lastEditedAt, createdAt: 0 }) as PageView;

test("what follows [[ is a title, until it cannot be one", () => {
  const editor = open({ words: (key) => key });
  const found = (text: string) => {
    editor.commands.setContent({ type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text }] }] });
    const $position = editor.state.doc.resolve(editor.state.doc.content.size - 1);
    const match = findSuggestionMatch({ char: "[[", allowSpaces: true, allowToIncludeChar: false, allowedPrefixes: null, startOfLine: false, $position });
    return match && isLinkQuery(match.query, $position) ? match.query : undefined;
  };
  assert.equal(found("see [[Cell wall"), "Cell wall");
  assert.equal(found("[["), "");
  assert.equal(found("[one"), undefined);
  assert.equal(found("[[done]] and on"), undefined);
  assert.equal(found(`[[${"a".repeat(101)}`), undefined);
  editor.commands.setContent({ type: "doc", content: [{ type: "codeBlock", content: [{ type: "text", text: "a[[b" }] }] });
  assert.equal(isLinkQuery("b", editor.state.doc.resolve(5)), false, "code stays code");
  editor.destroy();
});

test("the pages offered: never itself, the title's start first, then the recent ones", () => {
  const pages = [page("a", "Anatomy of a cell", 1), page("b", "Bunka", 3), page("c", "Cell wall", 2), page("t", "Cell template", 9, "template")];
  const ids = (query: string, own = "x") => linkable(pages, own, query, 8).map((item) => item.id);
  assert.deepEqual(ids(""), ["b", "c", "a"]);
  assert.deepEqual(ids("cell"), ["c", "a"]);
  assert.deepEqual(ids("cell", "c"), ["a"]);
  assert.deepEqual(ids("zzz"), []);
});

test("a chip leaves as the page's title, and a page made for it goes with its undo", () => {
  const asked: [string, boolean][] = [];
  const editor = open({ words: (key) => key, pageTitle: (id) => (id === "p1" ? "Cell wall" : undefined), retask: (task, isBack) => asked.push([task, isBack]) });
  editor.commands.setContent({ type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: "see [[Cel" }] }] });
  apply(editor, linkTo("P1", { from: 5, to: 10 }));
  linkStep(editor, "page:P1", true);
  assert.deepEqual(editor.getJSON().content![0].content!.map((node) => node.type), ["text", "pageChip", "text"]);
  assert.equal(editor.getJSON().content![0].content![1].attrs!.pageId, "p1", "one spelling");
  assert.equal(editor.getText(), "see Cell wall ");
  assert.match(editor.getHTML(), /<span>Cell wall<\/span>/);
  assert.doesNotMatch(editor.getHTML(), /P1/, "no ID leaves the app");
  editor.commands.undo();
  assert.equal(editor.getText(), "see [[Cel", "one step: the chip goes, the typed words are back");
  assert.deepEqual(asked, [["page:P1", false]]);
  editor.commands.redo();
  assert.deepEqual(asked.at(-1), ["page:P1", true]);
  editor.destroy();
});

test("/link is the command; /page is reserved; an ID in either spelling is the same page", () => {
  assert.deepEqual(matching("link", () => ""), [items.pageLink]);
  assert.ok(!matching("page", () => "").includes(items.pageLink));
  assert.equal(pageOf([page("AB-1", "One", 1)], "ab-1")?.title, "One");
  assert.equal(pageOf([page("AB-1", "One", 1)], null), undefined);
});

test("undo takes an untouched new page along and redo restores it, however fast; a changed one stays", async () => {
  const deleted = new Set<string>();
  const titles = new Map([["a", "A"], ["b", "B"]]);
  const said: string[] = [];
  const later = () => new Promise((done) => setTimeout(done, 1));
  const made = madePages({
    read: async (id) => (await later(), { page: { ...page(id, titles.get(id)!, 0) }, isDeleted: deleted.has(id) }),
    hasChildren: async () => false,
    remove: async (id) => (await later(), !!deleted.add(id)),
    restore: async (id) => (await later(), deleted.delete(id)),
    say: (what) => said.push(what),
  });
  await made.made("a");
  await made.made("b");
  // Two new pages, both undone and both redone, without a pause.
  void made.undone("b");
  void made.undone("a");
  void made.redone("a");
  await made.redone("b");
  assert.deepEqual([...deleted], []);
  assert.deepEqual(said, ["undone", "undone"]);
  await made.undone("a");
  assert.deepEqual([...deleted], ["a"]);
  await made.redone("a");
  titles.set("b", "written in since");
  await made.undone("b");
  assert.deepEqual([...deleted], [], "it stays");
  assert.equal(said.at(-1), "kept");
});
