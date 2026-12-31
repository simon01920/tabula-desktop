// The one place that puts an editor together, for the page and for the tests.
import { Editor, type EditorOptions } from "@tiptap/core";
import Collaboration from "@tiptap/extension-collaboration";
import { ySyncPluginKey, yUndoPluginKey } from "@tiptap/y-tiptap";
import * as Y from "yjs";
import { Order, Keys, type Hooks } from "./keys.ts";
import { isShut, Locks } from "./locks.ts";
import { blocks, type Options } from "./schema.ts";
import { blockOf, FIELD } from "./session.ts";
import type { Stored } from "./store.ts";

/** Undo works on the shared document itself, behind the back of `Locks`. */
const TASK = "task";
const shared = (options: Partial<Hooks>) => Collaboration.extend({
  addCommands() {
    const { undo, redo } = this.parent!();
    const either = (command: typeof undo, isRedo: boolean): typeof undo => () => (props) => {
      const { editor, dispatch } = props;
      if (isShut(editor)) return false;
      const manager = yUndoPluginKey.getState(editor.state)?.undoManager;
      const [from, to] = [manager?.[isRedo ? "redoStack" : "undoStack"], manager?.[isRedo ? "undoStack" : "redoStack"]];
      const task = from?.at(-1)?.meta.get(TASK) as string | undefined;
      const isDone = command!()(props);
      if (isDone && dispatch && task) {
        to?.at(-1)?.meta.set(TASK, task);
        options.retask?.(task, isRedo);
      }
      return isDone;
    };
    return { undo: either(undo, false), redo: either(redo, true) };
  },
});
/** The last step made a block and its task: undo and redo take both. */
export const linkStep = (editor: Editor, task: string) => void yUndoPluginKey.getState(editor.state)?.undoManager.undoStack.at(-1)?.meta.set(TASK, task);
/** Takes a new block out again, as if it had never been there. `text`: the line that it replaced. */
export function takeOut(editor: Editor | undefined, doc: Y.Doc, task: string, blockId: string, text?: string) {
  const manager = editor && !editor.isDestroyed ? yUndoPluginKey.getState(editor.state)?.undoManager : undefined;
  if (manager?.undoStack.at(-1)?.meta.get(TASK) === task) {
    manager.undo();
    manager.redoStack.pop();
    return;
  }
  // Something was written since, or the page is gone.
  const block = blockOf(doc, blockId);
  const parent = block?.parent as Y.XmlFragment | undefined;
  if (!block || !parent) return;
  doc.transact(() => {
    const at = parent.toArray().indexOf(block);
    parent.delete(at);
    if (text === undefined && parent.length) return;
    const line = new Y.XmlElement("paragraph");
    if (text) line.insert(0, [new Y.XmlText(text)]);
    parent.insert(at, [line]);
  });
}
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
  const { page, hint, homework, link, say, quietly, restructured, retask, onpaste } = options;
  const hooks = Object.fromEntries(Object.entries({ page, hint, homework, link, say, quietly, restructured, retask, onpaste }).filter(([, value]) => value));
  const editor = new Editor({
    injectCSS: false, // the CSP refuses it; editor.css has what is needed
    enableContentCheck: true, // content that does not fit is kept and nothing is written (spike, defect 7)
    ...more,
    extensions: [Locks, ...blocks(options), Order.configure(hooks), Keys.configure(hooks), shared(options).configure({ document: doc, field: FIELD }), ...(more.extensions ?? [])],
  });
  // The binding takes an empty document for a new note only until something was in it. Undoing the first words, or a deletion by another
  // device, would then count as content that does not fit, and lock the note.
  const { binding } = ySyncPluginKey.getState(editor.state) as { binding: object };
  Object.defineProperty(binding, "hasSharedContent", { get: () => doc.getXmlFragment(FIELD).length > 0, set() {} });
  return editor;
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
export { freeze, lock } from "./locks.ts";
