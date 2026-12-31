// When the editor takes no changes: while the app is leaving, when they could not be stored, and while a large paste comes in.
import { Extension, type Editor } from "@tiptap/core";
import { isChangeOrigin } from "@tiptap/extension-collaboration";
import { Plugin } from "@tiptap/pm/state";
import type { NoteSession } from "./session.ts";

/** The frozen editors, and whether each had the focus. */
const frozen = new WeakMap<Editor, boolean>();
/** Editors whose changes could not be stored: the student can still select and copy, and what comes in from outside is shown. */
const locked = new WeakSet<Editor>();
const pasting = new WeakSet<Editor>();
/** On a transaction of the paste itself. */
export const PART = "notePart";

export const isFrozen = (editor: Editor) => frozen.has(editor);
export const isShut = (editor: Editor) => frozen.has(editor) || locked.has(editor) || pasting.has(editor);
const settle = (editor: Editor) => void (editor.isDestroyed || editor.setEditable(!isShut(editor), false));

export const Locks = Extension.create({
  name: "locks",
  addProseMirrorPlugins() {
    const { editor } = this;
    return [
      new Plugin({
        filterTransaction(tr) {
          // What the shared document has must be shown, or the next key would delete it there. While frozen the session holds it back.
          if (isChangeOrigin(tr)) return true;
          if (frozen.has(editor) && (tr.docChanged || tr.selectionSet)) return false;
          return !tr.docChanged || !isShut(editor) || !!tr.getMeta(PART);
        },
      }),
    ];
  },
});
/** Nothing changes the document or the selection, wherever it comes from (leaving.ts); then it goes on as it was. */
export function freeze(editor: Editor, session: NoteSession, isFrozen: boolean) {
  if (isFrozen === frozen.has(editor)) return;
  if (isFrozen) {
    session.hold(true);
    const hadFocus = editor.view.hasFocus();
    frozen.set(editor, hadFocus);
    settle(editor);
    void session.flush(); // what was typed since it was settled
    return;
  }
  const hadFocus = frozen.get(editor);
  frozen.delete(editor);
  settle(editor);
  if (hadFocus) editor.view.focus();
  session.hold(false);
}
export function lock(editor: Editor, isLocked: boolean) {
  if (isLocked) locked.add(editor);
  else locked.delete(editor);
  settle(editor);
}
export function setPasting(editor: Editor, isPasting: boolean) {
  if (isPasting) pasting.add(editor);
  else pasting.delete(editor);
  settle(editor);
}
