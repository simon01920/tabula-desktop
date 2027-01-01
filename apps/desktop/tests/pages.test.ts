import assert from "node:assert/strict";
import { test } from "node:test";
import type { PageView } from "../src/lib/bindings/PageView.ts";
import { family, firstLine, groupHits, sortPages, treeRows } from "../src/lib/views/pages.ts";

const page = (id: string, more: Partial<PageView> = {}): PageView => ({ id, title: id, kind: "note", isNote: true, icon: null, paper: null, subjectId: "bio", parentPageId: null, level: 0, isStarred: false, createdAt: 0, lastEditedAt: null, spellLanguage: null, spellLanguage2: null, ...more });
// As `pages` answers: a tree in reading order.
const all = [page("a", { createdAt: 1 }), page("a1", { parentPageId: "a", level: 1, createdAt: 3 }), page("a11", { parentPageId: "a1", level: 2, lastEditedAt: 9 }), page("b", { createdAt: 2 }), page("x", { subjectId: null })];
const subject = { id: "bio", name: "Biológia", shortName: null, color: "#0aa", emoji: null, symbol: null };

test("pages are ordered by their last edit, their making or their title", () => {
  const own = all.slice(0, 4);
  assert.deepEqual(sortPages(own, "updated").map((item) => item.id), ["a11", "a1", "b", "a"]);
  assert.deepEqual(sortPages(own, "created").map((item) => item.id), ["a1", "b", "a", "a11"]);
  assert.deepEqual(sortPages(own, "title", true).map((item) => item.id), ["b", "a11", "a1", "a"]);
});

test("the first line with something in it, and everything below a page", () => {
  assert.equal(firstLine("\n  \n  Membrána \ndruhý"), "Membrána");
  assert.equal(firstLine(undefined), "");
  assert.deepEqual([...family(all, "a")], ["a", "a1", "a11"]);
  assert.deepEqual([...family(all, "b")], ["b"]);
});

test("the sidebar's tree shows what is open and hides what is below a closed page", () => {
  const rows = (...open: string[]) => treeRows([subject], all, new Set(open)).map((row) => `${row.level} ${row.id}${row.isOpen ? " open" : row.hasChildren ? " closed" : ""}`);
  assert.deepEqual(rows(), ["1 bio closed"]);
  assert.deepEqual(rows("bio"), ["1 bio open", "2 a closed", "2 b"]);
  assert.deepEqual(rows("bio", "a"), ["1 bio open", "2 a open", "3 a1 closed", "2 b"]);
  assert.deepEqual(rows("bio", "a", "a1"), ["1 bio open", "2 a open", "3 a1 open", "4 a11", "2 b"]);
  // Open below a closed page counts for nothing, and an empty subject has nothing to open.
  assert.deepEqual(rows("bio", "a1"), ["1 bio open", "2 a closed", "2 b"]);
  assert.deepEqual(treeRows([{ ...subject, id: "none" }], all, new Set(["none"])).map((row) => [row.hasChildren, row.isOpen]), [[false, false]]);
});

test("search hits stand by kind, subjects first, an exact title first in its kind", () => {
  const hit = (kind: string, title: string) => ({ kind, title: [{ text: title }] });
  const hits = [hit("page", "Biológia 1"), hit("page", "biológia"), hit("task", "Test"), hit("subject", "Biológia")];
  assert.deepEqual(groupHits(hits, " Biológia ").map((group) => [group.kind, ...group.hits.map((item) => item.title[0].text)]), [["subject", "Biológia"], ["page", "biológia", "Biológia 1"], ["task", "Test"]]);
});
