// Pictures and files in a note, without a window: the sizes, and how a file becomes a block (EDITOR §2.5).
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";

const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { createEditor } = await import("../src/lib/editor/editor.ts");
const { NoteSession } = await import("../src/lib/editor/session.ts");
const { claim, endingOf, fitWidth, ofText, pixelsOf, sizeText, snap, takesFiles, timeText } = await import("../src/lib/editor/blocks/media/logic.ts");
const { mediaUploads, Uploads, PIECE } = await import("../src/lib/editor/blocks/media/uploads.svelte.ts");
const { FakeFiles, MemoryStore } = await import("./memory.ts");
const { encode } = await import("./fixtures.ts");

const words = { words: (key: string) => key };
const schema = schemaOf(blocks(words));

async function open(files = new FakeFiles(), text = "") {
  const store = new MemoryStore();
  store.add({ id: "page", title: "T" }, encode(schema, { type: "doc", content: [{ type: "paragraph", ...(text ? { content: [{ type: "text", text }] } : {}) }] }));
  const opened = await store.openNote("page");
  assert(opened.status === "editor");
  const session = new NoteSession(store, "page", opened, { onstate: () => {} }, 1);
  const uploads = new Uploads(files, "page");
  // jsdom has no layout: the room of a block is said.
  const render = mediaUploads(uploads, (_, dom) => (Object.defineProperty(dom, "clientWidth", { value: 640 }), () => {}));
  const editor = createEditor(session.doc, { ...words, page: "page" }, { element: document.body.appendChild(document.createElement("div")), extensions: [render] });
  return { files, uploads, editor };
}
const source = (name: string, bytes = 3) => ({ name, size: bytes, file: new File([new Uint8Array(bytes)], name) });
const content = (editor: Awaited<ReturnType<typeof open>>["editor"]) => editor.state.doc.content.content.map((node) => node.type.name);

test("sizes and words", () => {
  // 3:4 in the full column: 75 %. A wide picture keeps its natural size.
  assert.deepEqual([fitWidth(1200, 1600, 640), fitWidth(1600, 900, 640), fitWidth(300, 600, 640), fitWidth(null, 600, 640), fitWidth(100, 10_000, 640)], [75, null, null, null, 10]);
  assert.deepEqual([snap(24), snap(26.4), snap(27), snap(99), snap(3), snap(250)], [25, 25, 27, 100, 10, 100]);
  assert.deepEqual([sizeText(3, "en"), sizeText(14 * 1024 * 1024, "en"), sizeText(2.4 * 1024 * 1024, "en")], ["3 B", "14 MB", "2.4 MB"]);
  assert.deepEqual([timeText(42), timeText(3723), timeText(NaN)], ["0:42", "1:02:03", "0:00"]);
  assert.deepEqual([endingOf("a.pdf"), endingOf("a.webarchive"), endingOf("a")], ["PDF", "", ""]);
  assert.deepEqual([takesFiles(1, ""), takesFiles(1, `<html><body><!--x--><img src="a"></body></html>`), takesFiles(1, "<p>Text</p><img>"), takesFiles(1, `<div data-tabula="x"></div>`), takesFiles(0, "")], [true, true, false, false, false]);
});

test("the shape of a picture is read from its head, and a huge one is never unpacked", () => {
  const head = (bytes: number[]) => Uint8Array.from([...bytes, ...Array(40 - bytes.length).fill(0)]);
  const be = (value: number) => [value >>> 24, (value >>> 16) & 255, (value >>> 8) & 255, value & 255];
  assert.equal(pixelsOf(head([0x89, 0x50, 0x4e, 0x47, 13, 10, 26, 10, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52, ...be(12000), ...be(9000)])), 108_000_000);
  assert.equal(pixelsOf(head([0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc0, 0, 11, 8, 0x0b, 0xb8, 0x0f, 0xa0])), 3000 * 4000);
  assert.equal(pixelsOf(head([...Buffer.from("GIF89a"), 0x20, 0x03, 0x58, 0x02])), 800 * 600);
  assert.equal(pixelsOf(head([...Buffer.from("RIFF"), 0, 0, 0, 0, ...Buffer.from("WEBPVP8X"), 10, 0, 0, 0, 0, 0, 0, 0, 0x1f, 0x03, 0, 0x57, 0x02, 0])), 800 * 600);
  assert.equal(pixelsOf(head([1, 2, 3])), undefined);
  assert.deepEqual(ofText(4 * 1024 ** 2, 500 * 1024 ** 2, "en"), ["4", "500 MB"]);
  assert.deepEqual(ofText(900, 500 * 1024 ** 2, "en"), ["900 B", "500 MB"]);
});

test("a file of another page gets this page's own record first", async () => {
  const files = new FakeFiles();
  const own = files.add("page", "a.png");
  const foreign = files.add("other", "b.png");
  assert.equal((await claim(files, "page", [own.id], true))[0]?.id, own.id);
  assert.deepEqual(files.asked, [], "its own is not copied");
  assert.equal((await claim(files, "page", [foreign.id], false))[0]?.id, foreign.id, "a note that is only read copies nothing");
  assert.deepEqual(files.asked, []);
  const [copy] = await claim(files, "page", [foreign.id], true);
  assert(copy && copy.id !== foreign.id);
  assert.equal(files.records.get(copy.id)?.page, "page");
  assert.equal((await claim(files, "page", [foreign.id], true))[0]?.id, copy.id);
  assert.deepEqual(files.asked, ["copy"], "one record however often it is asked for");
});

test("dropped files become blocks in their order, in one step of undo", async () => {
  const { files, uploads, editor } = await open();
  await uploads.add([source("tall.png"), source("sheet.pdf")]);
  assert.deepEqual(content(editor), ["image", "fileAttachment", "paragraph"]);
  const [image, file] = editor.state.doc.content.content;
  assert.equal(image.attrs.width, 75, "3:4 in a column of 640 is 640 high at 75 %");
  assert.equal(files.records.get(file.attrs.attachmentId)?.view.fileName, "sheet.pdf");
  assert(image.attrs.blockId && image.attrs.blockId !== file.attrs.blockId);
  assert.deepEqual(uploads.groups, []);
  editor.commands.undo();
  assert.deepEqual(content(editor), ["paragraph"]);
  editor.commands.redo();
  assert.deepEqual(content(editor), ["image", "fileAttachment", "paragraph"]);
});

test("a picture chosen with /file stays a file, and a large file goes in pieces", async () => {
  const { files, uploads, editor } = await open();
  await uploads.add([source("photo.png", PIECE * 2 + 1)], undefined, true);
  assert.deepEqual(content(editor), ["fileAttachment", "paragraph"]);
  assert.equal(files.asked.filter((what) => what === "piece").length, 3);
});

test("what is refused is not part of the note, and stays until it is dismissed", async () => {
  const { files, uploads, editor } = await open(undefined, "Words");
  await uploads.add([source("empty.txt", 0), { name: "huge.mkv", size: 3 * 1024 ** 3 }, { name: "folder", size: 0, isFolder: true }]);
  assert.deepEqual(content(editor), ["paragraph"]);
  const [group] = uploads.groups;
  assert.deepEqual(group.jobs.map((job) => job.reason), ["empty", "tooLarge", "folder"]);
  assert.deepEqual(files.asked.filter((what) => what.startsWith("begin")), ["begin empty.txt"]);
  for (const job of group.jobs) uploads.drop(group, job);
  assert.deepEqual(uploads.groups, []);
});

test("cancelling one file keeps the others; leaving the note keeps what is finished", async () => {
  const first = await open(undefined, "Words");
  const done = first.uploads.add([source("a.pdf"), source("b.pdf")]);
  first.uploads.drop(first.uploads.groups[0], first.uploads.groups[0].jobs[1]);
  await done;
  assert.deepEqual(content(first.editor), ["paragraph", "fileAttachment", "paragraph"]);

  const files = new FakeFiles();
  let hold!: () => void;
  const finish = files.finishUpload.bind(files);
  let calls = 0;
  files.finishUpload = async (upload) => {
    if (++calls === 2) await new Promise<void>((go) => (hold = go));
    return finish(upload);
  };
  const { uploads, editor } = await open(files, "Words");
  const running = uploads.add([source("a.pdf"), source("b.pdf"), source("c.pdf")]);
  while (calls < 2) await new Promise((later) => setTimeout(later, 5));
  uploads.close();
  hold();
  await running;
  assert.deepEqual(content(editor), ["paragraph", "fileAttachment", "paragraph"], "only the finished one");
  assert.deepEqual([uploads.groups, files.asked.filter((what) => what === "cancel").length, files.asked.includes("begin c.pdf")], [[], 1, false]);
});

test("in a table cell a picture goes into the cell, a file under the table", async () => {
  const { uploads, editor } = await open();
  const { table, tableRow, tableCell, paragraph } = editor.schema.nodes;
  const node = table.create(null, tableRow.create(null, tableCell.create(null, paragraph.create())));
  editor.view.dispatch(editor.state.tr.replaceWith(0, editor.state.doc.content.size, [node, paragraph.create()]));
  editor.commands.setTextSelection(4);
  await uploads.add([source("cell.png")]);
  assert.equal(editor.state.doc.firstChild!.firstChild!.firstChild!.firstChild!.type.name, "image");
  editor.commands.setTextSelection(6);
  await uploads.add([source("sheet.pdf")]);
  assert.deepEqual(content(editor).slice(0, 2), ["table", "fileAttachment"]);
});
