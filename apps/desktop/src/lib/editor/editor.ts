// The one place that puts an editor together, for the page and for the tests.
import { Editor, Extension, type EditorOptions } from "@tiptap/core";
import Collaboration, { isChangeOrigin } from "@tiptap/extension-collaboration";
import { Plugin } from "@tiptap/pm/state";
import { yUndoPluginKey } from "@tiptap/y-tiptap";
import * as Y from "yjs";
import { Order, Keys, type Hooks } from "./keys.ts";
import { blocks, type Options } from "./schema.ts";
import { FIELD, type NoteSession } from "./session.ts";
import type { Stored } from "./store.ts";

/** The frozen editors, and whether each had the focus. */
const frozen = new WeakMap<Editor, boolean>();
/** Editors whose changes could not be stored: the student can still select and copy, and what comes in from outside is shown. */
const locked = new WeakSet<Editor>();
const Frozen = Extension.create({
  name: "frozen",
  addProseMirrorPlugins() {
    const { editor } = this;
    return [new Plugin({ filterTransaction: (tr) => !(frozen.has(editor) && (tr.docChanged || tr.selectionSet)) && !(locked.has(editor) && tr.docChanged && !isChangeOrigin(tr)) })];
  },
});
/** Nothing changes the document or the selection, wherever it comes from (leaving.ts); then it goes on as it was. */
export function freeze(editor: Editor, session: NoteSession, isFrozen: boolean) {
  if (isFrozen === frozen.has(editor)) return;
  if (isFrozen) {
    session.hold(true);
    const hadFocus = editor.view.hasFocus();
    editor.setEditable(false, false);
    frozen.set(editor, hadFocus);
    return;
  }
  const hadFocus = frozen.get(editor);
  frozen.delete(editor);
  editor.setEditable(!locked.has(editor), false);
  if (hadFocus) editor.view.focus();
  session.hold(false);
}
export function lock(editor: Editor, isLocked: boolean) {
  if (isLocked) locked.add(editor);
  else locked.delete(editor);
  editor.setEditable(!isLocked && !frozen.has(editor), false);
}
/** Undo works on the shared document itself, behind the back of `Frozen`. */
const Shared = Collaboration.extend({
  addCommands() {
    const { undo, redo } = this.parent!();
    const unless = (command: typeof undo): typeof undo => () => (props) => !frozen.has(props.editor) && !locked.has(props.editor) && command!()(props);
    return { undo: unless(undo), redo: unless(redo) };
  },
});
/** The word that is being composed becomes text, as when the student clicks elsewhere. */
export async function endComposition({ view }: Editor) {
  if (!view.composing) return;
  const hadFocus = view.hasFocus();
  view.dom.blur();
  // The browser says so by itself; a web view that does not must not keep the word to itself.
  if (view.composing) view.dom.dispatchEvent(new CompositionEvent("compositionend", { bubbles: true }));
  // ProseMirror reads the text 20 ms after that.
  await new Promise((done) => setTimeout(done, 60));
  if (hadFocus) view.focus();
}

export function createEditor(doc: Y.Doc, options: Options & Partial<Hooks>, more: Partial<EditorOptions> = {}): Editor {
  const { page, hint, homework, link, undone, say, quietly, restructured } = options;
  const hooks = Object.fromEntries(Object.entries({ page, hint, homework, link, undone, say, quietly, restructured }).filter(([, value]) => value));
  return new Editor({
    injectCSS: false, // the CSP refuses it; editor.css has what is needed
    enableContentCheck: true, // content that does not fit is kept and nothing is written (spike, defect 7)
    ...more,
    extensions: [Frozen, ...blocks(options), Order.configure(hooks), Keys.configure(hooks), Shared.configure({ document: doc, field: FIELD }), ...(more.extensions ?? [])],
  });
}

function stored(node: Y.XmlElement | Y.XmlText | Y.XmlHook): Stored[] {
  if (node instanceof Y.XmlText) return node.toDelta().map((run: { insert: unknown; attributes?: Record<string, unknown> }) => ({ text: typeof run.insert === "string" ? run.insert : null, marks: run.attributes ?? {} }));
  if (!(node instanceof Y.XmlElement)) return [{ type: "unknown", attrs: {}, content: [] }];
  return [{ type: node.nodeName, attrs: node.getAttributes(), content: (node.toArray() as Y.XmlElement[]).flatMap(stored) }];
}
/** The same tree as `Note::content` in Rust. */
export const contentOf = (doc: Y.Doc): Stored[] => (doc.getXmlFragment(FIELD).toArray() as Y.XmlElement[]).flatMap(stored);

export const history = (editor: Editor) => {
  const manager = yUndoPluginKey.getState(editor.state)?.undoManager;
  return { canUndo: !!manager?.undoStack.length, canRedo: !!manager?.redoStack.length };
};
