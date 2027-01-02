// Independent review of 2027-01-02 (docs/reviews/2027-01-02-export.md): what a Word file must never hold, and hostile text in HTML.
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import { inflateRawSync } from "node:zlib";

const { toHtml } = await import("../src/lib/formats/html.ts");
const { toDocx } = await import("../src/lib/formats/docx.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");

const schema = schemaOf(blocks({ words: (key: string) => key }));
type Json = { type: string; attrs?: object; text?: string; content?: Json[]; marks?: object[] };
const note = (...content: Json[]) => schema.nodeFromJSON({ type: "doc", content });
const words = (text: string): Json => ({ type: "paragraph", content: [{ type: "text", text }] });
const list = (...content: Json[]): Json => ({ type: "bulletList", content: [{ type: "listItem", content }] });
const facts = { word: (key: string) => key, file: () => "a.png", picture: () => ({ url: "data:image/png;base64,iVBORw0KGgo=", width: 400, height: 200 }) };
/** `word/document.xml` and its relations. */
async function partsOf(doc: ReturnType<typeof note>) {
  const bytes = Buffer.from((await toDocx(doc, facts)).data as Uint8Array);
  const part = (name: string) => {
    const at = bytes.indexOf(name) - 30;
    const start = at + 30 + bytes.readUInt16LE(at + 26);
    return inflateRawSync(bytes.subarray(start, start + bytes.readUInt32LE(at + 18))).toString("utf8");
  };
  return [part("word/document.xml"), part("word/_rels/document.xml.rels")];
}

// Word refuses the whole file ("an error occurred while opening") when a size is below zero.
test("Word: a picture deep in lists, or in a list in a narrow cell, has a size above zero", async () => {
  const picture: Json = { type: "image", attrs: { attachmentId: "p" } };
  let deep = list(words("a"), picture);
  for (let i = 0; i < 13; i++) deep = list(words("a"), deep);
  const cell = (width: number): Json => ({ type: "table", content: [{ type: "tableRow", content: [{ type: "tableCell", attrs: { colwidth: [width] }, content: [list(words("a"), list(words("b"), picture))] }] }] });
  for (const doc of [note(deep), note(cell(80))]) {
    const [body] = await partsOf(doc);
    const sizes = [...body.matchAll(/ c[xy]="(-?\d+)"/g)].map(([, size]) => Number(size));
    assert.ok(sizes.length && sizes.every((size) => size > 0), sizes.join());
  }
});

test("hostile text and addresses stay text in HTML and Word", async () => {
  const link = (href: string): Json => ({ type: "paragraph", content: [{ type: "text", text: "x", marks: [{ type: "link", attrs: { href } }] }] });
  const doc = note(
    ...["javascript:alert(1)", "file:///C:/a", "data:text/html,a", "\\\\evil\\share"].map(link),
    { type: "codeBlock", content: [{ type: "text", text: "</style></pre><script>a()</script>" }] },
    { type: "blockMath", attrs: { latex: "\\href{javascript:a()}{x}\\text{</annotation></math><script>a()</script>}" } },
    { type: "image", attrs: { attachmentId: "p", alt: '" onload="a()' } },
  );
  const page = new DOMParser().parseFromString((await toHtml(doc, facts)).data as string, "text/html");
  assert.equal(page.querySelectorAll("script, iframe, base, object, a[href]").length, 0);
  assert.ok([...page.querySelectorAll("*")].every((item) => [...item.attributes].every(({ name }) => !name.startsWith("on"))));
  assert.doesNotMatch((await partsOf(doc))[1], /TargetMode/);
});
