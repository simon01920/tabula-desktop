// Websites and online videos: what the stored values and the address say, how a link becomes an embed, and who may open a window
// (EDITOR_SCHEMA §2.2, EDITOR §2.4, SECURITY §4.2). What needs a frame is in render-check.mjs.
import "./dom.ts";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { NodeSelection } from "@tiptap/pm/state";
import * as Y from "yjs";
import type { EmbedAnswer } from "../src/lib/bindings/EmbedAnswer.ts";

const { addressOf, captionOf, clickedAddress, embedOf, isLocal } = await import("../src/lib/editor/embed.ts");
const { copy, erase, find, lineAt, placeLine, quietly, replaceLine, set, unmake } = await import("../src/lib/editor/blocks/embed/change.ts");
const { look } = await import("../src/lib/editor/blocks/embed/look.ts");
const { Permit } = await import("../src/lib/editor/blocks/embed/permit.ts");
const { createEditor } = await import("../src/lib/editor/editor.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { encode } = await import("./fixtures.ts");

test("what the card shows is read from the address, and a title cannot dress up as another one", () => {
  assert.deepEqual(embedOf({ url: "https://example.org/a?b#c", title: "Tides" }), { href: "https://example.org/a?b#c", host: "example.org", path: "/a", title: "Tides", player: undefined, isLocal: false });
  assert.equal(embedOf({ url: "https://example.org/u%C4%8Debnica/%E2%80%AEx/" })!.path, "/učebnica/ x");
  assert.equal(embedOf({ url: "https://example.org/", title: null })!.title, "example.org");
  assert.equal(embedOf({ url: "https://example.org/", title: "\u202egro.elgoog\n\u0000 x" })!.title, "gro.elgoog   x");
  assert.equal(embedOf({ url: "https://example.org/", title: `${"a".repeat(299)}👩‍🔬` })!.title.length, 299, "cut at a whole character");
  assert.equal(embedOf({ url: "https://bank.example@evil.example/" })!.host, "evil.example");
  for (const url of [undefined, null, "", 7, "http://example.org/", "javascript:alert(1)", "data:text/html,x", "file:///C:/x", "tabula://x", "mailto:a@example.org", "example.org", "https://", `https://example.org/${"a".repeat(4_096)}`]) assert.equal(embedOf({ url }), undefined, String(url).slice(0, 40));
});

test("a known video site is told from its look-alikes", () => {
  const id = "abcdefghi-_";
  for (const url of [`https://www.youtube.com/watch?v=${id}&t=90s`, `https://m.youtube.com/shorts/${id}`, `https://youtube.com/live/${id}`, `https://youtu.be/${id}?t=5`, `https://www.youtube-nocookie.com/embed/${id}`, "https://vimeo.com/123456", "https://vimeo.com/123456/ab12cd", "https://player.vimeo.com/video/123456?h=ab12"]) assert.ok(embedOf({ url })!.player, url);
  for (const url of [`https://youtube.com.example.org/watch?v=${id}`, `https://www.youtube.com/watch?v=${id}x`, "https://www.youtube.com/@channel", `https://notyoutu.be/${id}`, "https://www.youtube.com/embed/", `https://www.youtube.com/shorts/${id}/more`, `https://youtube.com:8443/watch?v=${id}`, "https://vimeo.com/features", "https://vimeo.com/123456/a-b", "https://example.org/youtube.com/watch?v=abcdefghijk"]) assert.equal(embedOf({ url })!.player, undefined, url);
});

test("the player's address is made from the address, never taken from it", () => {
  const id = "abcdefghi-_";
  const player = (url: string) => embedOf({ url })!.player!;
  const youtube = `https://www.youtube-nocookie.com/embed/${id}`;
  for (const [url, src] of [
    [`https://www.youtube.com/watch?v=${id}&list=x&autoplay=1`, youtube],
    [`https://youtu.be/${id}?t=90`, `${youtube}?start=90`],
    [`https://youtu.be/${id}?t=1m30s`, `${youtube}?start=90`],
    [`https://youtu.be/${id}?t=1h2m3s`, `${youtube}?start=3723`],
    [`https://www.youtube.com/embed/${id}?start=7&autoplay=1`, `${youtube}?start=7`],
    [`https://youtu.be/${id}?t=1%26autoplay%3D1`, youtube],
    ["https://vimeo.com/123", "https://player.vimeo.com/video/123?dnt=1"],
    ["https://vimeo.com/123/ab12?autoplay=1", "https://player.vimeo.com/video/123?dnt=1&h=ab12"],
    ["https://player.vimeo.com/video/123?h=ab12&autoplay=1", "https://player.vimeo.com/video/123?dnt=1&h=ab12"],
  ]) assert.equal(player(url).src, src, url);
  assert.equal(player(`https://m.youtube.com/shorts/${id}`).about, `https://www.youtube.com/oembed?format=json&url=https%3A%2F%2Fwww.youtube.com%2Fwatch%3Fv%3D${id}`);
  assert.equal(player("https://vimeo.com/123/ab12").about, "https://vimeo.com/api/oembed.json?url=https%3A%2F%2Fvimeo.com%2F123%2Fab12");
});

test("an address in the student's own network is known in every spelling, by the same list as Rust's", () => {
  const list = JSON.parse(readFileSync(new URL("../../../tests/fixtures/local-addresses.json", import.meta.url), "utf8")) as Record<"local" | "public", string[]>;
  for (const url of list.local) assert.ok(isLocal(new URL(url)), url);
  for (const url of list.public) assert.ok(!isLocal(new URL(url)), url);
});

test("what the student writes becomes an https address, or nothing", () => {
  for (const [text, address] of [
    [" example.org/a ", "https://example.org/a"],
    ["http://example.org/a?b#c", "https://example.org/a?b#c"],
    ["HTTP://EXAMPLE.org:80/", "https://example.org/"],
    ["example.org:8443/a", "https://example.org:8443/a"],
    ["https://bank.example@evil.example/", "https://evil.example/"],
  ]) assert.equal(addressOf(text), address, text);
  for (const text of ["", "word", "two words.org", "a@example.org", "mailto:a@example.org", "javascript:alert(1)", "file:///C:/a.b", "data:text/html,a.b", "tabula://a.b", "https://", '<iframe src="https://example.org">', `https://example.org/${"a".repeat(4_096)}`]) assert.equal(addressOf(text), null, text.slice(0, 40));
});

/** An editor on a shared document, as on one device. */
function device(...content: object[]) {
  const words = { words: (key: string) => key };
  const doc = new Y.Doc();
  Y.applyUpdate(doc, encode(schemaOf(blocks(words)), { type: "doc", content }));
  let offered = 0;
  const open = (from: Y.Doc) => createEditor(from, { ...words, onaddress: () => offered++ }, { element: document.body.appendChild(document.createElement("div")) });
  return { doc, editor: open(doc), open, offered: () => offered };
}
const text = (value: string, href?: string) => ({ type: "text", text: value, ...(href ? { marks: [{ type: "link", attrs: { href } }] } : {}) });
const paragraph = (blockId: string, ...content: object[]) => ({ type: "paragraph", attrs: { blockId }, content });
const ADDRESS = "https://example.org/a";
const made = { url: ADDRESS, view: "frame" as const, title: "Tides", blockId: "E" };

test("only a line with nothing but an address can become an embed, and only where one may stand", () => {
  const cell = { type: "tableCell", content: [paragraph("C", text(ADDRESS, ADDRESS))] };
  const { editor } = device(
    paragraph("A", text("My lab", ADDRESS)),
    paragraph("B", text("http://example.org/a")),
    paragraph("C", text("see "), text(ADDRESS, ADDRESS)),
    paragraph("D", text("mail", "mailto:a@example.org")),
    paragraph("F", text("a", ADDRESS), text("b", "https://example.org/b")),
    { type: "heading", attrs: { level: 1 }, content: [text(ADDRESS, ADDRESS)] },
    { type: "codeBlock", content: [text(ADDRESS)] },
    { type: "table", content: [{ type: "tableRow", content: [cell] }] },
    { type: "callout", content: [paragraph("G", text(ADDRESS, ADDRESS))] },
  );
  const found: (string | null)[] = [];
  editor.state.doc.descendants((node, pos) => {
    const line = node.type.name === "paragraph" || node.type.name === "heading" || node.type.name === "codeBlock" ? lineAt(editor.state, pos) : undefined;
    if (line) found.push(`${line.blockId} ${line.href}`);
  });
  assert.deepEqual(found, [`A ${ADDRESS}`, `B ${ADDRESS}`, `G ${ADDRESS}`]);
  editor.destroy();
});

test("a link becomes an embed above its own, now empty line, and one undo gives it back", () => {
  const { editor } = device(paragraph("A", text("one")), paragraph("B", text(ADDRESS, ADDRESS)), paragraph("C", text("two")));
  const before = editor.getJSON();
  editor.commands.setTextSelection(editor.state.doc.child(0).nodeSize + 3);
  assert.ok(quietly(editor, replaceLine({ blockId: "B", href: ADDRESS, text: ADDRESS }, made)));
  assert.deepEqual(editor.getJSON().content!.map(({ type, attrs }) => [type, attrs!.blockId]), [["paragraph", "A"], ["embedBlock", "E"], ["paragraph", "B"], ["paragraph", "C"]]);
  assert.deepEqual([editor.state.selection.$from.parent.attrs.blockId, editor.state.selection.$from.parent.content.size], ["B", 0], "the caret waits in the empty line");
  editor.commands.undo();
  assert.deepEqual(editor.getJSON(), before);
  // The student went on typing in the line, or it is gone: nothing is put in.
  editor.view.dispatch(editor.state.tr.insertText(" x", editor.state.doc.child(0).nodeSize + 1 + ADDRESS.length));
  assert.ok(!quietly(editor, replaceLine({ blockId: "B", href: ADDRESS, text: ADDRESS }, made)));
  assert.ok(!quietly(editor, replaceLine({ blockId: "gone", href: ADDRESS, text: ADDRESS }, made)));
  editor.destroy();
});

test("what another device types at the link while it becomes an embed is not lost", () => {
  for (const [name, surround] of [["page", (line: object) => line], ["callout", (line: object) => ({ type: "callout", content: [line] })], ["item", (line: object) => ({ type: "bulletList", content: [{ type: "listItem", content: [line] }] })]] as const) {
    for (const at of ["before", "behind", "inside", "both make it"]) {
      for (const isReversed of [false, true]) {
        const one = device(surround(paragraph("B", text(ADDRESS, ADDRESS))), paragraph("C", text("end")));
        const doc = new Y.Doc();
        Y.applyUpdate(doc, Y.encodeStateAsUpdate(one.doc));
        if (isReversed) [one.doc.clientID, doc.clientID] = [2, 1];
        else [one.doc.clientID, doc.clientID] = [1, 2];
        const other = one.open(doc);
        assert.ok(quietly(one.editor, replaceLine({ blockId: "B", href: ADDRESS, text: ADDRESS }, made)));
        if (at === "both make it") assert.ok(quietly(other, replaceLine({ blockId: "B", href: ADDRESS, text: ADDRESS }, { ...made, blockId: "E2" })));
        else {
          let start = -1;
          other.state.doc.descendants((node, pos) => void (node.attrs.blockId === "B" && (start = pos + 1)));
          other.view.dispatch(other.state.tr.insertText("typed", start + { before: 0, behind: ADDRESS.length, inside: 5 }[at]!));
        }
        const [a, b] = [Y.encodeStateAsUpdate(one.doc), Y.encodeStateAsUpdate(doc)];
        Y.applyUpdate(doc, a);
        Y.applyUpdate(one.doc, b);
        const label = `${name}, ${at}, ${isReversed}`;
        assert.deepEqual(one.editor.getJSON(), other.getJSON(), label);
        const all = JSON.stringify(other.getJSON());
        assert.equal(all.split('"embedBlock"').length - 1, at === "both make it" ? 2 : 1, label);
        if (at !== "both make it") assert.ok(other.state.doc.textContent.includes("typed"), label);
        one.editor.destroy();
        other.destroy();
      }
    }
  }
});

test("pasting an address offers an embed; other text, pasted HTML with frames in it and embed code do not make one", async () => {
  const { editor, offered } = device(paragraph("A"));
  const paste = async (plain: string, html = "") => {
    const event = Object.assign(new Event("paste", { bubbles: true, cancelable: true }), { clipboardData: { getData: (type: string) => (type === "text/html" ? html : type === "text/plain" ? plain : ""), types: [], files: [], items: [] } });
    const before = offered();
    editor.view.dom.dispatchEvent(event);
    await new Promise((done) => setTimeout(done, 5));
    return offered() - before;
  };
  assert.equal(await paste(ADDRESS), 1);
  assert.equal(editor.state.doc.textContent, ADDRESS, "it is pasted as a link, at once");
  assert.equal(lineAt(editor.state)?.href, ADDRESS);
  editor.commands.setContent("");
  assert.equal(await paste("http://example.org/a"), 1);
  editor.commands.setContent("");
  const code = '<iframe src="https://example.org/a"></iframe>';
  for (const [plain, html] of [["two words", ""], [code, ""], ["", `<p>x</p>${code}<embed src="https://example.org/a"><object data="https://example.org/a"></object><div class="embed" data-view="frame" data-type="embedBlock" url="https://example.org/a">y</div>`]]) {
    assert.equal(await paste(plain, html), 0, plain || html);
    assert.ok(!JSON.stringify(editor.getJSON()).includes("embedBlock"), plain || html);
  }
  editor.destroy();
});

test("the answer decides between page and card; a known video is a page without asking about its headers", async () => {
  const asked: string[] = [];
  const answer = (verdict: EmbedAnswer["verdict"], title: string | null = "Tides") => async (address: string) => (asked.push(address), { verdict, title });
  assert.deepEqual(await look(ADDRESS, "frame", answer("frame")), { view: "frame", title: "Tides" });
  for (const reason of ["refused", "noAnswer", "local"] as const) assert.deepEqual(await look(ADDRESS, "frame", answer(reason, null)), { view: "card", title: null, reason });
  assert.deepEqual(await look(ADDRESS, "card", answer("refused")), { view: "card", title: "Tides" }, "a card was asked for: no reason is given");
  assert.deepEqual(await look(ADDRESS, "frame", () => Promise.reject(new Error())), { view: "card", title: null, reason: "noAnswer" });
  asked.length = 0;
  assert.deepEqual(await look("https://vimeo.com/123", "frame", answer("noAnswer")), { view: "frame", title: "Tides" });
  assert.deepEqual(asked, ["https://vimeo.com/api/oembed.json?url=https%3A%2F%2Fvimeo.com%2F123"]);
});

test("a website opens one window for each press in it, and none by itself", () => {
  const permit = new Permit(true);
  permit.enter();
  assert.ok(!permit.take(0), "the pointer came onto it, and nothing was pressed");
  permit.look(true, 1_000);
  assert.ok(permit.take(1_200));
  permit.look(true, 1_210); // still reported for a moment
  assert.ok(!permit.take(1_220), "a second one for the same press");
  permit.look(false, 1_300);
  assert.ok(!permit.take(1_310));
  permit.look(true, 5_000);
  permit.look(false, 5_100);
  assert.ok(!permit.take(6_200), "too long ago");
  permit.look(true, 7_000);
  assert.ok(permit.take(7_100));

  const entry = new Permit(false);
  entry.look(true, 0);
  assert.ok(!entry.take(1), "not entered");
  entry.enter();
  assert.deepEqual([entry.take(2), entry.take(3)], [true, false], "where presses are not reported, one for each entry");
});

test("the focus goes into a website only for a press, as far as that can be told", () => {
  const permit = new Permit(true);
  assert.ok(!permit.mayEnter(0), "the pointer is over it, and nothing was pressed");
  permit.look(true, 10_000);
  assert.ok(permit.mayEnter(10_010));
  assert.ok(!permit.mayEnter(11_500), "long ago");
  permit.own(true, 20_000); // a letter in the note is reported as well
  permit.look(true, 20_500);
  assert.ok(!permit.mayEnter(20_500), "the student is writing");
  permit.look(true, 21_100);
  assert.ok(permit.mayEnter(21_100));
  permit.enter();
  permit.look(true, 21_150);
  assert.ok(!permit.mayEnter(21_150), "it was left, and the same press is still reported");
  permit.own(false, 21_160);
  permit.look(true, 21_300);
  assert.ok(permit.mayEnter(21_300), "a click in the note, then one in the site");
  assert.deepEqual([permit.isUnclear(21_300), permit.isUnclear(26_200)], [true, false]);
  assert.ok(new Permit(false).mayEnter(0), "where presses are not reported");
});

test("height, title and view are changed one by one; a plain link, a copy and a deletion", () => {
  const { editor } = device({ type: "embedBlock", attrs: { url: ADDRESS, blockId: "E" } });
  const change = (...[run]: [Parameters<typeof quietly>[1]]) => quietly(editor, run);
  const types = () => editor.getJSON().content!.map(({ type }) => type);
  assert.ok(change(set(0, { height: 560, title: "Tides" })) && change(set(0, { view: "frame" })));
  assert.ok(!change(set(0, { view: "frame" })), "nothing new: no step");
  const { url, view, height, title } = editor.state.doc.child(0).attrs;
  assert.deepEqual({ url, view, height, title }, { url: ADDRESS, view: "frame", height: 560, title: "Tides" });
  assert.ok(change(copy(0)));
  assert.deepEqual(types(), ["embedBlock", "embedBlock"]);
  assert.notEqual(editor.state.doc.child(1).attrs.blockId, "E");
  assert.ok(change(erase(1)) && change(erase(0)));
  assert.deepEqual(types(), ["paragraph"], "never an empty page");
  for (let step = 0; step < 2; step++) editor.commands.undo();
  assert.ok(change(unmake(0, ADDRESS, "Tides")));
  assert.equal(lineAt(editor.state, 0)?.href, ADDRESS, "and back again");
  assert.ok(change(placeLine(ADDRESS, "N")));
  assert.equal(find(editor.state, { blockId: "N", href: ADDRESS, text: ADDRESS }) !== undefined, true);
  editor.destroy();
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
