// Written by the independent review of step N13: what the author's tests did not ask.
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import * as Y from "yjs";

const { createEditor } = await import("../src/lib/editor/editor.ts");
const { mediaUploads, Uploads } = await import("../src/lib/editor/blocks/media/uploads.svelte.ts");
const { lock } = await import("../src/lib/editor/locks.ts");
const { FakeFiles } = await import("./memory.ts");

const words = { words: (key: string) => key };
const open = (doc: Y.Doc, uploads?: InstanceType<typeof Uploads>) =>
  createEditor(doc, { ...words, page: "page" }, { element: document.body.appendChild(document.createElement("div")), extensions: uploads ? [mediaUploads(uploads, () => () => {})] : [] });
const set = (editor: ReturnType<typeof open>, attrs: Record<string, unknown>) => {
  const { tr } = editor.state;
  for (const [key, value] of Object.entries(attrs)) tr.setNodeAttribute(0, key, value);
  editor.view.dispatch(tr);
};
const source = (name: string) => ({ name, size: 3, file: new File([new Uint8Array(3)], name) });
const blocks = (editor: ReturnType<typeof open>) => editor.state.doc.content.content.filter((node) => node.type.name === "fileAttachment").length;
const meet = (a: Y.Doc, b: Y.Doc) => {
  const [fromA, fromB] = [Y.encodeStateAsUpdate(a), Y.encodeStateAsUpdate(b)];
  Y.applyUpdate(a, fromB);
  Y.applyUpdate(b, fromA);
};

test("review: two devices change the same picture", () => {
  const [one, two] = [new Y.Doc(), new Y.Doc()];
  const a = open(one);
  a.commands.setContent({ type: "doc", content: [{ type: "image", attrs: { attachmentId: "x", width: 75 } }, { type: "paragraph" }] });
  Y.applyUpdate(two, Y.encodeStateAsUpdate(one));
  const b = open(two);
  set(a, { caption: "From A" });
  set(b, { width: 50, alt: "From B" });
  meet(one, two);
  for (const editor of [a, b]) {
    const { caption, width, alt, attachmentId } = editor.state.doc.firstChild!.attrs;
    assert.deepEqual([caption, width, alt, attachmentId], ["From A", 50, "From B", "x"], "different fields: both stay");
  }
  set(a, { caption: "A again" });
  set(b, { caption: "B again" });
  meet(one, two);
  const now = a.state.doc.firstChild!.attrs.caption;
  assert(["A again", "B again"].includes(now), "one of the two, whole");
  assert.equal(b.state.doc.firstChild!.attrs.caption, now);
  assert.equal(a.state.doc.childCount, 2);
});

// docs/reviews/2027-01-01-media.md, B2.
test("review: a file that is ready while the note is locked is not lost", async () => {
  const files = new FakeFiles();
  const uploads = new Uploads(files, "page");
  const editor = open(new Y.Doc(), uploads);
  let go!: () => void;
  const finish = files.finishUpload.bind(files);
  files.finishUpload = async (upload) => (await new Promise<void>((done) => (go = done)), finish(upload));
  const running = uploads.add([source("a.pdf")]);
  while (!go) await new Promise((later) => setTimeout(later, 5));
  lock(editor, true);
  go();
  await running;
  assert.equal(uploads.groups[0]?.jobs.length, 1, "it waits while the note is shut");
  lock(editor, false);
  await new Promise((later) => setTimeout(later, 5));
  assert.equal(blocks(editor), 1, "it lands when the lock ends");
  assert.deepEqual(uploads.groups, []);
});

// B1: the reviewer left the note while the second file was still being copied.
test("review: a finished file is in the note before the next one is copied, and the batch is one step of undo", async () => {
  const files = new FakeFiles();
  const uploads = new Uploads(files, "page");
  const editor = open(new Y.Doc(), uploads);
  let go!: () => void;
  let calls = 0;
  const finish = files.finishUpload.bind(files);
  files.finishUpload = async (upload) => {
    if (++calls === 2) await new Promise<void>((done) => (go = done));
    return finish(upload);
  };
  const running = uploads.add([source("a.pdf"), source("b.pdf"), source("c.pdf")]);
  while (calls < 2) await new Promise((later) => setTimeout(later, 5));
  assert.equal(blocks(editor), 1, "the first is in the document already: leaving now cannot lose it");
  editor.commands.insertContentAt(editor.state.doc.content.size, { type: "paragraph", content: [{ type: "text", text: "typed meanwhile" }] });
  go();
  await running;
  assert.equal(blocks(editor), 3);
  editor.commands.undo();
  assert.equal(blocks(editor), 3, "the typing goes first");
  editor.commands.undo();
  assert.equal(blocks(editor), 0, "the whole batch in one step");
  editor.commands.redo();
  assert.equal(blocks(editor), 3);
});

// A lock that never ends: the student is told which file did not land.
test("review: a note that is left while shut says which file did not land", async () => {
  const uploads = new Uploads(new FakeFiles(), "page");
  const lost: string[] = [];
  uploads.onlost = (names) => lost.push(...names);
  lock(open(new Y.Doc(), uploads), true);
  await uploads.add([source("a.pdf")]);
  uploads.close();
  uploads.settle();
  assert.deepEqual(lost, ["a.pdf"]);
});
