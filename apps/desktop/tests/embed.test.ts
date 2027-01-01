// The card of a website: what it says of the stored values, and that it asks nobody (EDITOR_SCHEMA §2.2, EDITOR §2.4).
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import { NodeSelection } from "@tiptap/pm/state";
import * as Y from "yjs";

const { captionOf, clickedAddress, embedOf } = await import("../src/lib/editor/embed.ts");
const { createEditor } = await import("../src/lib/editor/editor.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { encode } = await import("./fixtures.ts");

test("what the card shows is read from the address, and a title cannot dress up as another one", () => {
  assert.deepEqual(embedOf({ url: "https://example.org/a?b#c", title: "Tides" }), { href: "https://example.org/a?b#c", host: "example.org", title: "Tides", isVideo: false });
  assert.equal(embedOf({ url: "https://example.org/", title: null })!.title, "example.org");
  assert.equal(embedOf({ url: "https://example.org/", title: "\u202egro.elgoog\n\u0000 x" })!.title, "gro.elgoog   x");
  assert.equal(embedOf({ url: "https://example.org/", title: `${"a".repeat(299)}👩‍🔬` })!.title.length, 299, "cut at a whole character");
  assert.equal(embedOf({ url: "https://bank.example@evil.example/" })!.host, "evil.example");
  for (const url of [undefined, null, "", 7, "http://example.org/", "javascript:alert(1)", "data:text/html,x", "file:///C:/x", "tabula://x", "mailto:a@example.org", "example.org", "https://", `https://example.org/${"a".repeat(4_096)}`]) assert.equal(embedOf({ url }), undefined, String(url).slice(0, 40));
});

test("a known video site is told from its look-alikes", () => {
  const id = "abcdefghi-_";
  for (const url of [`https://www.youtube.com/watch?v=${id}&t=90s`, `https://m.youtube.com/shorts/${id}`, `https://youtube.com/live/${id}`, `https://youtu.be/${id}?t=5`, `https://www.youtube-nocookie.com/embed/${id}`, "https://vimeo.com/123456", "https://vimeo.com/123456/ab12cd", "https://player.vimeo.com/video/123456?h=ab12"]) assert.equal(embedOf({ url })!.isVideo, true, url);
  for (const url of [`https://youtube.com.example.org/watch?v=${id}`, `https://www.youtube.com/watch?v=${id}x`, "https://www.youtube.com/@channel", `https://notyoutu.be/${id}`, "https://vimeo.com/features", "https://example.org/youtube.com/watch?v=abcdefghijk"]) assert.equal(embedOf({ url })!.isVideo, false, url);
});

test("a caption is one line of at most 500 units", () => {
  assert.equal(captionOf("a\r\n b\n\nc "), "a b c");
  assert.equal(captionOf(`${"a".repeat(499)}👩`).length, 499);
  assert.deepEqual([captionOf(null), captionOf(5), captionOf(" ")], ["", "", ""]);
});

test("a selected website opens with Enter, a broken one does nothing, and the block stays as it is", () => {
  const words = { words: (key: string) => key };
  const doc = new Y.Doc();
  Y.applyUpdate(doc, encode(schemaOf(blocks(words)), { type: "doc", content: [{ type: "embedBlock", attrs: { url: "https://example.org/a" } }, { type: "embedBlock", attrs: { url: "file:///C:/x" } }, { type: "paragraph" }] }));
  const opened: string[] = [];
  const editor = createEditor(doc, { ...words, open: (address) => opened.push(address) }, { element: document.body.appendChild(document.createElement("div")) });
  const before = editor.getJSON();
  for (const at of [0, 1]) {
    editor.view.dispatch(editor.state.tr.setSelection(NodeSelection.create(editor.state.doc, at)));
    const event = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    editor.view.dom.dispatchEvent(event);
    assert.ok(event.defaultPrevented);
  }
  assert.deepEqual([opened, editor.getJSON()], [["https://example.org/a"], before]);
  editor.destroy();
});

test("a link in the text opens with Ctrl and a click, on a Mac with Cmd; a plain click leaves the caret to the student", () => {
  const holder = document.body.appendChild(document.createElement("div"));
  holder.innerHTML = '<p><a href="https://example.org/a"><strong>good</strong></a> <a class="link" href="/tasks">own</a> <a href="javascript:alert(1)">bad</a> <a href="https://bank.example@evil.example/">dressed up</a> text</p>';
  const at = (target: Element, more: MouseEventInit, isMac = false, kind = "click") => {
    let address: string | null = null;
    target.addEventListener(kind, (event) => (address = clickedAddress(event as MouseEvent, isMac)), { once: true });
    target.dispatchEvent(new window.MouseEvent(kind, { bubbles: true, cancelable: true, ...more }));
    return address;
  };
  const [good, own, bad, dressed] = holder.querySelectorAll("a");
  const inside = good.firstElementChild!;
  assert.deepEqual([at(inside, { ctrlKey: true }), at(inside, {}), at(inside, { shiftKey: true }), at(inside, { ctrlKey: true, button: 1 }, false, "auxclick")], ["https://example.org/a", null, null, null]);
  assert.deepEqual([at(inside, { metaKey: true }, true), at(inside, { ctrlKey: true }, true)], ["https://example.org/a", null]);
  assert.deepEqual([at(own, { ctrlKey: true }), at(bad, { ctrlKey: true }), at(holder, { ctrlKey: true })], [null, null, null]);
  assert.equal(at(dressed, { ctrlKey: true }), "https://evil.example/", "without the name that hides the site");
  holder.remove();
});
