// The end of the app with a note open: an installation, with the updater's own preparation, and quitting (UPDATES §5.3, ADR-0003).
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import type { OpenedNote } from "../src/lib/editor/store.ts";

const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { createEditor } = await import("../src/lib/editor/editor.ts");
const { beforeUpdate, freezeNotes, Leaving } = await import("../src/lib/editor/leaving.ts");
const { Note } = await import("../src/lib/editor/note.svelte.ts");
const { NoteSession } = await import("../src/lib/editor/session.ts");
const { drafts, register, settled } = await import("../src/lib/updates/drafts.ts");
const { Hold } = await import("../src/lib/updates/hold.ts");
const { Preparation } = await import("../src/lib/updates/prepare.ts");
const { encode } = await import("./fixtures.ts");
const { MemoryStore } = await import("./memory.ts");

const words = { words: (key: string) => key };
const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));
/** An open note with "one", the caret after "on"; and the updater as updates.svelte.ts puts it together. */
async function opened() {
  const store = new MemoryStore();
  store.add({ id: "page", title: "Tides" }, encode(schemaOf(blocks(words)), { type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: "one" }] }] }));
  const note = new Note(store, (await store.page("page"))!);
  const session = (note.session = new NoteSession(store, "page", (await store.openNote("page")) as Extract<OpenedNote, { status: "editor" }>, { onstate: (state) => (note.text = state) }, 1));
  const editor = (note.editor = createEditor(session.doc, words, { element: document.body.appendChild(document.createElement("div")) }));
  const leave = note.show();
  editor.view.focus();
  editor.commands.setTextSelection(3);
  const answers: string[] = [];
  let isLeaving = false;
  const hold = new Hold(document);
  const release = register(beforeUpdate(() => isLeaving));
  const preparation = new Preparation({
    drafts, settled,
    answer: (token, result) => answers.push(`${token} ${result}`),
    ask: () => {},
    lock: async (isLocked) => {
      if (isLocked === hold.isHeld) return;
      if (isLocked) hold.take();
      isLeaving = isLocked;
      if (!isLocked) freezeNotes("update", false); // the effect of Quit.svelte
      await Promise.resolve();
      if (!isLocked) hold.give();
    },
  });
  const texts = async () => [editor.state.doc.textContent, (await store.noteHistory("page")).points.length] as const;
  const end = async () => {
    release();
    leave();
    await pause(20);
    editor.destroy();
  };
  return { store, note, editor, preparation, answers, texts, end };
}
const type = ({ view }: ReturnType<typeof createEditor>, text: string) => view.dispatch(view.state.tr.insertText(text));

test("a word that is being composed when an installation is prepared is stored, and only then the note stands still", async () => {
  const { editor, preparation, answers, texts, end } = await opened();
  const { view } = editor;
  view.dom.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
  // Leaving the field ends it, and the last word reaches the text a moment later.
  view.dom.addEventListener("blur", () => {
    view.dom.dispatchEvent(new CompositionEvent("compositionend", { bubbles: true }));
    setTimeout(() => (view.dom.querySelector("p")!.firstChild!.textContent = "oneに"), 20);
  }, { once: true });
  assert.ok(view.composing);
  await preparation.asked({ token: 1, reason: "button" });
  assert.deepEqual([await texts(), answers, editor.isEditable], [["oneに", 1], ["1 ready"], false]);
  type(editor, "lost");
  assert.deepEqual(await texts(), ["oneに", 1], "nothing after the answer");
  preparation.now("failed");
  await pause(5);
  assert.equal(editor.isEditable, true);
  await end();
});

test("an installation that does not take place gives the note back with the same selection and the focus", async () => {
  const { editor, preparation, answers, end } = await opened();
  await preparation.asked({ token: 1, reason: "button" });
  assert.deepEqual([answers, editor.isEditable, document.activeElement === document.body], [["1 ready"], false, true]);
  preparation.now("failed");
  await pause(5);
  assert.deepEqual([editor.isEditable, editor.state.selection.from, document.activeElement === editor.view.dom], [true, 3, true]);
  type(editor, "x");
  assert.equal(editor.state.doc.textContent, "onxe");
  await end();
});

test("a batch that fails keeps \"ready\" from being sent, once; stored after all, it is sent", async () => {
  for (const reason of ["button", "tray"] as const) {
    const { store, editor, preparation, answers, end } = await opened();
    const write = store.writeNote;
    store.writeNote = async () => { throw { code: "storageUnavailable" }; };
    type(editor, "x");
    await preparation.asked({ token: 1, reason });
    assert.deepEqual([answers, drafts().length, editor.isEditable, editor.state.selection.from], [[reason === "tray" ? "1 unsaved" : "1 asking"], 1, true, 4]);
    if (reason === "button") {
      await preparation.choose("keep");
      assert.deepEqual([answers.at(-1), editor.isEditable, editor.state.doc.textContent], ["1 cancelled", true, "onxe"]);
    }
    store.writeNote = write;
    await preparation.asked({ token: 2, reason });
    assert.deepEqual([answers.at(-1), drafts().length, editor.isEditable], ["2 ready", 0, false]);
    preparation.now("failed");
    await end();
  }
});

test("storage that answers after the installation was given up does not lock the note", async () => {
  const { store, editor, preparation, answers, end } = await opened();
  const write = store.writeNote.bind(store);
  let answer = () => {};
  store.writeNote = async (...all) => (await new Promise<void>((done) => (answer = done)), write(...all));
  type(editor, "x");
  const asked = preparation.asked({ token: 1, reason: "button" }, 1_200);
  await pause(100);
  preparation.now("failed");
  answer();
  await asked;
  await pause(100);
  assert.deepEqual([answers, editor.isEditable], [[], true]);
  store.writeNote = write;
  await end();
});

test("after \"Keep Tabula open\" the note goes on as it was; quitting and an update do not let go for each other", async () => {
  const { store, editor, end } = await opened();
  const write = store.writeNote;
  store.writeNote = async () => { throw { code: "storageUnavailable" }; };
  type(editor, "x");
  const said: string[] = [];
  const leaving = new Leaving({ answer: (what) => said.push(what), ask: (titles) => void said.push(...titles) });
  await leaving.begin();
  leaving.stay();
  assert.deepEqual([said, editor.isEditable, editor.state.selection.from], [["heard", "asking", "Tides", "stay"], true, 4]);
  type(editor, "y");
  assert.equal(editor.state.doc.textContent, "onxye");
  store.writeNote = write;
  freezeNotes("update", true);
  await leaving.begin();
  assert.equal(said.at(-1), "quit");
  leaving.stay();
  assert.equal(editor.isEditable, false, "the update still holds it");
  freezeNotes("update", false);
  assert.equal(editor.isEditable, true);
  await end();
});
