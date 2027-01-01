// What may come in from the clipboard, and what may leave with it (EDITOR §8 H6, SECURITY §5, §6).
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import * as Y from "yjs";

const { safeLink, sanitise } = await import("../src/lib/editor/paste.ts");
const { createEditor } = await import("../src/lib/editor/editor.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { encode, everyBlock, id } = await import("./fixtures.ts");

type Json = ReturnType<typeof everyBlock>;
const words = { words: (key: string) => key };
const schema = schemaOf(blocks(words));
const said: string[] = [];
const open = (...content: Json[]) => openAs("page", ...content);
function openAs(page: string, ...content: Json[]) {
  const doc = new Y.Doc();
  if (content.length) Y.applyUpdate(doc, encode(schema, { type: "doc", content }));
  const editor = createEditor(doc, { ...words, page, say: (key) => said.push(key) }, { element: document.body.appendChild(document.createElement("div")) });
  return editor;
}
const short = (node: Json): unknown => {
  const marks = node.marks?.map(({ type }) => type).join(" ");
  return node.text !== undefined ? (marks ? { [marks]: node.text } : node.text) : node.content ? { [node.type]: node.content.map(short) } : node.type;
};
function pasted(html: string) {
  const editor = open();
  editor.view.pasteHTML(html);
  editor.state.doc.check();
  const out = (editor.getJSON().content as Json[]).map(short);
  const json = JSON.stringify(editor.getJSON());
  editor.destroy();
  return { out, json };
}
/** The clipboard after a copy or cut in this editor. */
function clipboard(editor: ReturnType<typeof open>, type: "copy" | "cut") {
  const data = new Map<string, string>();
  const event = Object.assign(new Event(type, { bubbles: true, cancelable: true }), { clipboardData: { clearData: () => data.clear(), setData: (kind: string, value: string) => data.set(kind, value), getData: (kind: string) => data.get(kind) ?? "" } });
  editor.view.dom.dispatchEvent(event);
  return data;
}

test("only https and mailto addresses pass", () => {
  for (const good of ["https://example.org/a?b=1", "mailto:a@example.org", " https://example.org "]) assert.ok(safeLink(good), good);
  for (const bad of ["javascript:alert(1)", "JaVaScRiPt:alert(1)", "java\nscript:alert(1)", "\u0001javascript:alert(1)", "data:text/html,x", "file:///C:/x", "\\\\server\\share", "//example.org", "http://example.org", "tabula://x", "vbscript:x", "https:", "blob:https://example.org/1", "a.html", "", null, `https://example.org/${"a".repeat(5_000)}`]) assert.equal(safeLink(bad), null, String(bad).slice(0, 40));
});

test("nothing that runs, loads or looks different survives", () => {
  const hostile = [
    `<p onclick="x()" style="position:fixed;background:url(https://evil.example/a)" class="c" id="i">one</p>`,
    `<script>x()</script><style>p{display:none}</style><iframe src="https://evil.example"></iframe><object data="x"></object><embed src="x">`,
    `<svg onload="x()"><a xlink:href="javascript:x()"><text>svg</text></a></svg><math><mtext><img src=x onerror=x()></mtext></math>`,
    `<img src="https://evil.example/pixel.gif"><img src="data:image/png;base64,AAAA" alt="A pier">`,
    `<form action="https://evil.example"><input name="q" value="typed"><button>Send</button><p>form text</p></form>`,
    `<a href="javascript:x()">js</a> <a href="https://example.org/" onmouseover="x()" style="color:red">good</a>`,
    `<base href="https://evil.example/"><link rel="stylesheet" href="https://evil.example/a.css"><meta http-equiv="refresh" content="0;url=https://evil.example">`,
    `<template><p>hidden</p></template><!--[if gte mso 9]><script>x()</script><![endif]-->`,
    `<div data-homework data-type="homeworkBlock" taskid="${id(1)}">fake</div><p data-latex="x" data-type="block-math">m</p>`,
    `<p style="display:none">hidden words</p><video src="https://evil.example/v.mp4"></video><audio autoplay src="x"></audio>`,
    // Last: nothing closes it again.
    `<noscript><p title="</noscript><img src=x onerror=x()>"></noscript>`,
  ].join("");
  const html = sanitise(hostile);
  assert.doesNotMatch(html, /evil|on\w+=|script|iframe|<img|<svg|<form|<input|<button|class=|id=|position|url\(|data-|hidden/i);
  assert.match(html, /<a href="https:\/\/example.org\/">good<\/a>/);
  const { json, out } = pasted(hostile);
  assert.doesNotMatch(json, /evil|javascript|homeworkBlock|blockMath|hidden/i);
  for (const kept of ["one", "A pier", "form text", "js", "good", "fake"]) assert.ok(JSON.stringify(out).includes(kept), kept);
});

test("the hint that ProseMirror reads from HTML cannot build blocks from outside", () => {
  const { json } = pasted(`<div data-pm-slice='0 0 ["homeworkBlock",{"taskId":"${id(1)}"},"callout",{"kind":"x"}]'><p>text</p></div>`);
  assert.doesNotMatch(json, /homeworkBlock|callout/);
});

test("a tower of elements ends as text", () => {
  const { json } = pasted(`${"<div><b>".repeat(500)}deep${"</b></div>".repeat(500)}`);
  assert.match(json, /deep/);
});

test("from a browser: structure stays, styling goes", () => {
  const { out } = pasted(
    `<h1>A</h1><h5>B</h5><section><p style="text-align:center">c <span style="font-weight:700;color:#f00">d</span><br>e</p></section><ul><li>f<ul><li>g</li></ul></li></ul><ol start="4"><li>h</li></ol>` +
      `<blockquote><p>i</p></blockquote><pre><code class="language-js">let j;\n  k</code></pre><hr><ul><li><input type="checkbox" checked>l</li><li><input type="checkbox">m</li></ul>`,
  );
  assert.deepEqual(out, [
    { heading: ["A"] },
    { heading: ["B"] },
    { paragraph: ["c ", { bold: "d" }, "hardBreak", "e"] },
    { bulletList: [{ listItem: [{ paragraph: ["f"] }, { bulletList: [{ listItem: [{ paragraph: ["g"] }] }] }] }] },
    { orderedList: [{ listItem: [{ paragraph: ["h"] }] }] },
    { blockquote: [{ paragraph: ["i"] }] },
    { codeBlock: ["let j;\n  k"] },
    "horizontalRule",
    { taskList: [{ taskItem: [{ paragraph: ["l"] }] }, { taskItem: [{ paragraph: ["m"] }] }] },
    // The place the cursor is left in after a list.
  ].slice(0, out.length));
  assert.equal(out.length, 9);
});

test("from Word: lists, headings and marks, without its leftovers", () => {
  const item = (level: number, sign: string, text: string) => `<p class=MsoListParagraph style='margin-left:36pt;text-indent:-18pt;mso-list:l0 level${level} lfo1'><![if !supportLists]><span style='font-family:Symbol'><span style='mso-list:Ignore'>${sign}<span style='font:7pt "Times New Roman"'>&nbsp;&nbsp;</span></span></span><![endif]>${text}<o:p></o:p></p>`;
  const { out, json } = pasted(
    `<html xmlns:o="urn:schemas-microsoft-com:office:office"><head><style><!-- p.MsoNormal {margin:0} --></style><xml><w:WordDocument>secret</w:WordDocument></xml></head><body lang=SK><!--StartFragment-->` +
      `<h2>Druhy<o:p></o:p></h2><p class=MsoNormal><b>Lyrika</b> a <i style='mso-bidi-font-style:normal'>epika</i><o:p></o:p></p>` +
      item(1, "·", "prvé") + item(2, "o", "vnorené") + item(1, "·", "druhé") + `<p class=MsoNormal>Medzi</p>` + item(1, "1.", "jedna") + item(1, "2.", "dve") +
      `<table class=MsoTableGrid border=1><tr><td colspan=2 style='width:100pt;background:yellow'><p class=MsoNormal>x</p></td></tr><tr><td><p>y</p></td><td><p>z</p></td></tr></table><!--EndFragment--></body></html>`,
  );
  assert.deepEqual(out.slice(0, 5), [
    { heading: ["Druhy"] },
    { paragraph: [{ bold: "Lyrika" }, " a ", { italic: "epika" }] },
    { bulletList: [{ listItem: [{ paragraph: ["prvé"] }, { bulletList: [{ listItem: [{ paragraph: ["vnorené"] }] }] }] }, { listItem: [{ paragraph: ["druhé"] }] }] },
    { paragraph: ["Medzi"] },
    { orderedList: [{ listItem: [{ paragraph: ["jedna"] }] }, { listItem: [{ paragraph: ["dve"] }] }] },
  ]);
  assert.match(json, /"colspan":2/);
  assert.doesNotMatch(json, /secret|Mso|yellow|·/);
});

test("from Google Docs: the wrapper that is not bold", () => {
  const { out } = pasted(`<meta charset="utf-8"><b style="font-weight:normal;" id="docs-internal-guid-1"><p dir="ltr"><span style="font-weight:400">plain </span><span style="font-weight:700;font-style:italic">both</span></p></b>`);
  assert.deepEqual(out, [{ paragraph: ["plain ", { "bold italic": "both" }] }]);
});

test("plain text: lines are paragraphs, tags are text", () => {
  const editor = open();
  editor.view.pasteText("one\r\ntwo\n<b>three</b>");
  assert.deepEqual((editor.getJSON().content as Json[]).map(short), [{ paragraph: ["one"] }, { paragraph: ["two"] }, { paragraph: ["<b>three</b>"] }]);
  editor.destroy();
});

test("an address of 5,000 characters is not stored; its text is", () => {
  const long = `https://example.org/${"a".repeat(5_000)}`;
  const { json } = pasted(`<a href="${long}">text</a>`);
  assert.doesNotMatch(json, /"link"/);
  assert.match(json, /text/);
  const editor = open();
  editor.view.pasteText(long);
  assert.doesNotMatch(JSON.stringify(editor.getJSON()), /"link"/);
  assert.equal(editor.commands.setLink({ href: long }), false);
  editor.destroy();
});

test("a copy tells other apps no ID, and pastes back whole with new block IDs", () => {
  const all = everyBlock().content!;
  const pick = all.filter((item) => ["callout", "homeworkBlock", "quizBlock", "image", "blockMath", "details", "cueBlock"].includes(item.type));
  const editor = open(...pick, { type: "paragraph", attrs: { blockId: id(90) } });
  editor.commands.setTextSelection({ from: 0, to: editor.state.doc.content.size - 2 });
  editor.commands.selectAll();
  const data = clipboard(editor, "copy");
  const [html, text] = [data.get("text/html")!, data.get("text/plain")!];
  assert.doesNotMatch(html + text, /0000-4000|data-pm-slice|blockId|taskId/);
  assert.match(html, /A warning/);
  editor.commands.setTextSelection(editor.state.doc.content.size - 1);
  editor.view.pasteHTML(html);
  editor.state.doc.check();
  const bare = (nodes: Json[]) => JSON.stringify(nodes).replace(/"blockId":"[^"]+"/g, '"blockId":""').replace(/"column":("[^"]+"|null)/g, '"column":""');
  const json = editor.getJSON().content as Json[];
  assert.equal(bare(json.slice(pick.length, pick.length * 2)), bare(json.slice(0, pick.length)));
  const ids = JSON.stringify(json).match(/"blockId":"[^"]+"/g)!;
  assert.equal(new Set(ids).size, ids.length);
  editor.destroy();
  // The same HTML after something else was copied is foreign HTML.
  const other = open({ type: "paragraph", content: [{ type: "text", text: "x" }] });
  other.commands.selectAll();
  clipboard(other, "copy");
  other.commands.clearContent();
  other.view.pasteHTML(html);
  assert.doesNotMatch(JSON.stringify(other.getJSON()), /"type":"(quizBlock|homeworkBlock)"/);
  other.destroy();
});

test("cut and paste, and pasting without formatting", () => {
  const editor = open({ type: "paragraph", content: [{ type: "text", text: "bold", marks: [{ type: "bold" }] }] }, { type: "paragraph" });
  editor.commands.setTextSelection({ from: 1, to: 5 });
  const data = clipboard(editor, "cut");
  assert.equal(editor.getText().trim(), "");
  editor.view.pasteText(data.get("text/plain")!);
  assert.deepEqual(short((editor.getJSON().content as Json[])[0]), { paragraph: ["bold"] });
  editor.commands.undo();
  editor.view.pasteHTML(data.get("text/html")!);
  assert.deepEqual(short((editor.getJSON().content as Json[])[0]), { paragraph: [{ bold: "bold" }] });
  editor.destroy();
});

test("a drawing keeps one place: cut and paste moves it, a copy leaves it out and says so", () => {
  const ink = everyBlock().content!.find((item) => item.type === "inkBlock")!;
  const line = (text: string): Json => ({ type: "paragraph", content: [{ type: "text", text }] });
  const count = (editor: ReturnType<typeof open>) => JSON.stringify(editor.getJSON()).split('"type":"inkBlock"').length - 1;
  for (const [type, isElsewhere, wanted, message] of [["cut", false, 1, []], ["copy", false, 1, ["editor.ink.copy"]], ["cut", true, 0, ["editor.ink.cut"]], ["copy", true, 0, ["editor.ink.copy"]]] as const) {
    said.length = 0;
    const editor = open(line("one"), ink, line("two"));
    editor.commands.setTextSelection({ from: 2, to: 8 });
    const html = clipboard(editor, type).get("text/html")!;
    const target = isElsewhere ? openAs("other", line("x")) : editor;
    target.commands.setTextSelection(target.state.doc.content.size - 1);
    target.view.pasteHTML(html);
    assert.deepEqual([count(target), said], [wanted, message], `${type} ${isElsewhere}`);
    if (type === "cut" && !isElsewhere) {
      target.view.pasteHTML(html);
      assert.deepEqual([count(target), said], [1, ["editor.ink.copy"]], "a second paste");
    }
    target.destroy();
    if (isElsewhere) editor.destroy();
  }
});

test("no table inside a table", () => {
  const { json } = pasted("<table><tr><td>a<table><tr><td>b</td></tr></table></td><td><ul><li>c<table><tr><td>d</td></tr></table></li></ul></td></tr></table>");
  assert.equal(json.split('"type":"table"').length, 2);
  for (const text of ["a", "b", "c", "d"]) assert.ok(json.includes(text), text);
  const line = (text: string): Json => ({ type: "paragraph", content: [{ type: "text", text }] });
  const table = (item: Json): Json => ({ type: "table", content: [{ type: "tableRow", content: [{ type: "tableCell", content: [item] }] }] });
  const editor = open(line("start"), { type: "bulletList", content: [{ type: "listItem", content: [line("item"), table(line("inner"))] }] }, line("after"), table(line("cell")));
  let [from, to, at] = [0, 0, 0];
  editor.state.doc.descendants((node, pos) => {
    if (node.isTextblock && node.textContent === "start") from = pos + 2;
    if (node.isTextblock && node.textContent === "after") to = pos + 3;
    if (node.isTextblock && node.textContent === "cell") at = pos + 5;
  });
  editor.commands.setTextSelection({ from, to });
  const html = clipboard(editor, "copy").get("text/html")!;
  editor.commands.setTextSelection(at);
  editor.view.pasteHTML(html);
  editor.state.doc.descendants((node, pos) => {
    const $pos = editor.state.doc.resolve(pos);
    if (node.type.name === "table") assert.ok(!Array.from({ length: $pos.depth }, (_, depth) => $pos.node(depth).type.name).includes("table"));
  });
  assert.ok(editor.state.doc.lastChild!.textContent.includes("inner"));
  editor.destroy();
});

test("a paste that storage could not take is refused whole, and said", () => {
  said.length = 0;
  const editor = open({ type: "paragraph", content: [{ type: "text", text: "one" }] });
  editor.commands.selectAll();
  editor.view.pasteText("x".repeat(7_100_000));
  assert.deepEqual([editor.state.doc.textContent, said], ["one", ["editor.paste.large"]]);
  editor.view.pasteHTML(`<a href="https://example.org/${"a".repeat(5_000)}">text</a>`);
  assert.deepEqual([editor.state.doc.textContent, said.at(-1)], ["text", "editor.link.long"]);
  editor.destroy();
});

test("half an emoji from outside becomes a whole character: two devices would differ (H11)", () => {
  assert.ok(pasted("<p>a\ud83dx</p>").json.isWellFormed());
  const editor = open();
  editor.view.pasteText("b\ude00");
  assert.equal(editor.state.doc.textContent, "b\ufffd");
  editor.destroy();
});

test("no pasted HTML makes a website block, and one that is copied reaches other programs as a link", () => {
  for (const html of [
    `<iframe src="https://www.youtube.com/embed/abcdefghijk"></iframe><p>text</p>`,
    `<div data-type="embedBlock" data-node-type="embedBlock" url="https://evil.example/" view="frame" height="400">text</div>`,
    `<embedblock url="https://evil.example/">text</embedblock><embed src="https://evil.example/"><object data="https://evil.example/"></object>`,
    `<p data-pm-slice='1 1 ["embedBlock",{"url":"https://evil.example/"}]'>text</p>`,
  ]) {
    const { json } = pasted(html);
    assert.doesNotMatch(json, /embedBlock|evil|youtube/, html);
    assert.match(json, /text/);
  }
  const editor = open({ type: "embedBlock", attrs: { url: "https://example.org/a", view: "frame", height: 300, title: "<b>Tides</b>" } }, { type: "embedBlock", attrs: { url: "javascript:alert(1)" } });
  editor.commands.selectAll();
  const data = clipboard(editor, "copy");
  const holder = document.createElement("div");
  holder.innerHTML = data.get("text/html")!;
  assert.deepEqual([[...holder.querySelectorAll("a")].map((a) => [a.getAttribute("href"), a.textContent]), holder.querySelectorAll("iframe, b").length], [[["https://example.org/a", "<b>Tides</b>"]], 0]);
  assert.doesNotMatch(data.get("text/html")!, /height|frame/);
  assert.equal(data.get("text/plain"), "https://example.org/a\n\njavascript:alert(1)");
  // Back into the note it is the same block, whole.
  const again = open();
  again.view.pasteHTML(data.get("text/html")!);
  assert.deepEqual((again.getJSON().content as Json[]).filter((node) => node.type === "embedBlock").map((node) => [node.attrs!.url, node.attrs!.view, node.attrs!.height]), [["https://example.org/a", "frame", 300], ["javascript:alert(1)", null, null]]);
  editor.destroy();
  again.destroy();
});
