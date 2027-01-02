// The review's checks of page links: two devices, the title in every export, and how fast the menu's rows are found among many pages.
import assert from "node:assert/strict";
import test from "node:test";
import "./dom.ts";
import * as Y from "yjs";
import type { PageView } from "../src/lib/bindings/PageView";
import { apply } from "../src/lib/editor/actions.ts";
import { contentOf, createEditor } from "../src/lib/editor/editor.ts";
import { linkable, linkTo } from "../src/lib/editor/page-links.ts";
import { blocks, schemaOf } from "../src/lib/editor/schema.ts";
import { toDocx } from "../src/lib/formats/docx.ts";
import { toMarkdown } from "../src/lib/formats/export.ts";
import { toHtml } from "../src/lib/formats/html.ts";
import { toText } from "../src/lib/formats/text.ts";

test("a chip made on one device appears on the other, holds the page's ID alone, and undo takes it from both", () => {
  const [one, two] = [new Y.Doc(), new Y.Doc()];
  for (const [from, to] of [[one, two], [two, one]]) from.on("update", (update: Uint8Array, origin: unknown) => origin !== "other" && Y.applyUpdate(to, update, "other"));
  const open = (doc: Y.Doc) => createEditor(doc, { words: (key) => key }, { element: document.createElement("div") });
  const [here, there] = [open(one), open(two)];
  here.commands.insertContent("see ");
  apply(here, linkTo("8F14E45F-CEEA-467F-A8D3-0B5E6E2A9C11"));
  const chips = () => JSON.stringify(contentOf(two)).match(/\{"type":"pageChip".*?\}/g);
  assert.deepEqual(chips(), ['{"type":"pageChip","attrs":{"pageId":"8f14e45f-ceea-467f-a8d3-0b5e6e2a9c11"}']);
  assert.equal(there.getJSON().content![0].content![1].type, "pageChip");
  here.commands.undo();
  assert.equal(chips(), null);
  here.commands.redo();
  assert.equal(chips()?.length, 1);
  here.destroy();
  there.destroy();
});

test("5,000 pages answer within a tenth of a second", () => {
  const pages = Array.from({ length: 5_000 }, (_, at) => ({ id: String(at), title: `Téma číslo ${at}`, kind: "note", lastEditedAt: at, createdAt: 0 }) as PageView);
  linkable(pages, "x", "te", 7); // warm
  const start = performance.now();
  assert.equal(linkable(pages, "x", "tema", 7).length, 7);
  const took = performance.now() - start;
  console.log(`rows of 5,000 pages: ${took.toFixed(1)} ms`);
  assert.ok(took < 100, `${took} ms`);
});

test("every format writes the title as text and names what is lost", async () => {
  const doc = schemaOf(blocks({ words: (key) => key })).nodeFromJSON({ type: "doc", content: [{ type: "paragraph", content: [{ type: "pageChip", attrs: { pageId: "P1" } }] }] });
  const facts = { word: (key: string) => key, file: () => undefined, title: "Note", language: "en", picture: () => undefined, page: () => "Cells <b>" } as unknown as Parameters<typeof toText>[1];
  const [text, html, word, markdown] = [await toText(doc, facts), await toHtml(doc, facts), await toDocx(doc, facts), toMarkdown(doc, facts)];
  assert.match(text.data as string, /Cells <b>/);
  assert.match(html.data as string, /Cells &#60;b/);
  assert.match(markdown.text, /Cells \\?<b/);
  for (const { lost } of [text, html, word, markdown]) assert.deepEqual(lost.filter((one) => one === "targets" || one === "school"), ["targets"]);
});
