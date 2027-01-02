// A note on paper (docs/specs/EDITOR.md §6): what the page is made of. How it is laid out is seen in the running app (render-check.mjs).
import "./dom.ts";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const kept = new Map<string, string>([["paper.size", "a5"]]);
Object.assign(globalThis, { localStorage: { getItem: (key: string) => kept.get(key) ?? null, setItem: (key: string, value: string) => kept.set(key, value) } });
const { around, forPaper, LAYOUT } = await import("../src/lib/formats/print.ts");
const { keepPaper, MARGINS, paper, SIZES, usualSize } = await import("../src/lib/formats/paper.svelte.ts");
const { toHtml } = await import("../src/lib/formats/html.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { everyBlock } = await import("./fixtures.ts");

const schema = schemaOf(blocks({ words: (key: string) => key }));
async function onPaper(doc: unknown) {
  const { data } = await toHtml(schema.nodeFromJSON(doc), { word: (key) => key, title: "Tides" });
  const main = new DOMParser().parseFromString(data as string, "text/html").querySelector("main")!;
  forPaper(main);
  return main;
}

test("every block: nothing of the editor, toggles open, answers shown, no frame", async () => {
  const main = await onPaper(everyBlock());
  assert.equal(main.querySelectorAll("details:not([open])").length, 0);
  assert.match(main.querySelector("details[open]")!.textContent!, /The sea rises\./);
  assert.match(main.querySelector(".cue")!.textContent!, /Why two tides\?.*The Moon pulls\./s);
  assert.equal(main.querySelectorAll("iframe, video, audio, script, button, [role=toolbar], [contenteditable], .ProseMirror, [hidden]").length, 0);
  const video = [...main.querySelectorAll("p")].find((line) => line.textContent!.startsWith("Tides in one minute"))!;
  assert.equal(video.textContent!.split("https://www.youtube.com/watch?v=abcdefghijk&t=90").length, 2, "its address once");
});

test("only the note is printed, on the sheet that was chosen", () => {
  const rules = around({ size: "letter", margin: "narrow" });
  assert.match(rules, /@page\{size:215\.9mm 279\.4mm;margin:12\.7mm;background:#fff\}/);
  const print = rules.split("@media print{")[1];
  assert.match(print, /\nbody>\*\{display:none!important\}\nbody>#on-paper\{display:block!important\}/);
  assert.match(rules.split("@media print{")[0], /#on-paper\{display:none\}/, "never on the screen");
  assert.match(LAYOUT, /thead\{display:table-header-group\}/);
});

test("the address stands after the words of a link, unless they are the address", async () => {
  const link = (text: string, href: string) => ({ type: "paragraph", content: [{ type: "text", text, marks: [{ type: "link", attrs: { href } }] }] });
  const main = await onPaper({ type: "doc", content: [link("Tides", "https://example.org/a?b=1&c=2"), link("example.org", "https://example.org/"), link("Ask", "mailto:tide@example.org")] });
  assert.deepEqual([...main.querySelectorAll("p")].map((line) => line.textContent), ["Tides (https://example.org/a?b=1&c=2)", "example.org", "Ask (tide@example.org)"]);
});

test("the header row can be repeated, and merged cells stay in one part", async () => {
  const cell = (type: string, text: string, attrs = {}) => ({ type, attrs, content: [{ type: "paragraph", content: [{ type: "text", text }] }] });
  const [head, body] = ["tableHeader", "tableCell"];
  const parts = async (...rows: unknown[][]) => {
    const main = await onPaper({ type: "doc", content: [{ type: "table", content: rows.map((content) => ({ type: "tableRow", content })) }] });
    return [...main.querySelector("table")!.children].map((part) => `${part.tagName} ${part.children.length}`).join();
  };
  assert.equal(await parts([cell(head, "a"), cell(head, "b")], [cell(body, "1"), cell(body, "2")]), "THEAD 1,TBODY 1");
  // Two rows of a header that a merged cell joins.
  assert.equal(await parts([cell(head, "a", { rowspan: 2 }), cell(head, "b", { colspan: 2 })], [cell(head, "c"), cell(head, "d")], [cell(body, "1"), cell(body, "2"), cell(body, "3")]), "THEAD 2,TBODY 1");
  // A header column is no header row; a merged cell in the body; a table of headers only.
  assert.equal(await parts([cell(head, "a", { rowspan: 2 }), cell(body, "1")], [cell(body, "2")], [cell(head, "b"), cell(body, "3")]), "TBODY 2,TBODY 1");
  assert.equal(await parts([cell(head, "a"), cell(head, "b")]), "TBODY 1");
});

test("paper: by the region, kept, and nothing unknown is taken", () => {
  assert.deepEqual(["en-US", "es-MX", "sk-SK", "en-GB", "de"].map(usualSize), ["letter", "letter", "a4", "a4", "a4"]);
  assert.ok(paper.size in SIZES, "a5 is not ours");
  keepPaper({ size: "letter", margin: "wide" });
  assert.deepEqual([paper.size, paper.margin, kept.get("paper.size"), kept.get("paper.margin")], ["letter", "wide", "letter", "wide"]);
  const texts = JSON.parse(readFileSync(new URL("../src/lib/i18n/desktop.json", import.meta.url), "utf8"));
  for (const key of [...Object.keys(SIZES).map((name) => `size.${name}`), ...Object.keys(MARGINS).map((name) => `margin.${name}`)]) assert.ok(texts[`formats.paper.${key}`], key);
});
