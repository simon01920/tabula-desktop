// What the student does with an embed, as changes of the document. An embed is a unit of its own wherever it stands, also in a callout.
import type { Editor } from "@tiptap/core";
import { Fragment, type Node } from "@tiptap/pm/model";
import { NodeSelection, Selection, type EditorState, type Transaction } from "@tiptap/pm/state";
import { yUndoPluginKey } from "@tiptap/y-tiptap";
import { newId, place, withIds } from "../../actions.ts";
import { addressOf } from "../../embed.ts";
import { safeLink } from "../../paste.ts";

type Change = (state: EditorState, tr: Transaction) => boolean;
export type View = "frame" | "card";
/**
 * A line with nothing but a link. By its ID, because a change from another device replaces every position; and by its text, because what is
 * typed behind a link belongs to the link.
 */
export type Line = { blockId: string | null; href: string; text: string };

/** Heights that are stored (EDITOR_SCHEMA §2), and a step of the menu. */
export const HEIGHT = { least: 160, most: 2_000, usual: 480, step: 80 };

/** The address, when the line holds nothing else: one link, or the written address of a website. */
export function loneAddress(line: Node | null | undefined): string | null {
  if (line?.type.name !== "paragraph" || !line.content.size) return null;
  const links = new Set<string | null>();
  let isText = true;
  line.forEach((node) => {
    isText &&= node.isText;
    links.add((node.marks.find((mark) => mark.type.name === "link")?.attrs.href as string | undefined) ?? null);
  });
  if (!isText) return null;
  const [href] = links;
  if (links.size === 1 && href) return /^https:/i.test(href) ? safeLink(href) : null;
  const text = line.textContent.trim();
  return /^https?:\/\//i.test(text) ? addressOf(text) : null;
}
/** The line at the caret, or the one that starts at `pos`, when it can become an embed where it stands. */
export function lineAt({ doc, selection, schema }: EditorState, pos?: number): (Line & { pos: number }) | undefined {
  const at = pos ?? (selection.$from.depth ? selection.$from.before() : 0);
  const line = doc.nodeAt(at);
  const href = loneAddress(line);
  const $at = doc.resolve(at);
  if (!href || !$at.parent.canReplaceWith($at.index(), $at.index(), schema.nodes.embedBlock)) return;
  return { pos: at, blockId: line!.attrs.blockId, href, text: line!.textContent };
}
/** Where it is now; undefined: it is gone, or no longer alone. */
export function find(state: EditorState, { blockId, href, text }: Line): number | undefined {
  let found: number | undefined;
  state.doc.descendants((node, pos) => {
    if (found === undefined && node.type.name === "paragraph" && node.attrs.blockId === blockId && node.textContent === text && loneAddress(node) === href && lineAt(state, pos)) found = pos;
    return found === undefined && !node.isTextblock;
  });
  return found;
}

export type Made = { url: string; view: View; title: string | null; blockId: string };
/** Above the line, which stays as an empty one: what another device types in it at the same time is not lost (EDITOR_SCHEMA §2.2). */
export const replaceLine = (line: Line, made: Made): Change => (state, tr) => {
  const at = find(state, line);
  if (at === undefined) return false;
  tr.delete(at + 1, at + 1 + state.doc.nodeAt(at)!.content.size).insert(at, state.schema.nodes.embedBlock.create(made));
  return true;
};
/** A new line with the link, where an embed could stand as well: out of a table, for one. */
export const placeLine = (href: string, blockId: string): Change => (state, tr) => {
  const { embedBlock, paragraph } = state.schema.nodes;
  if (!place(embedBlock.create({ blockId }))(state, tr)) return false;
  let at = -1;
  tr.doc.descendants((node, pos) => (node.attrs.blockId === blockId && (at = pos), at < 0));
  const line = paragraph.create({ blockId }, state.schema.text(href, [state.schema.marks.link.create({ href })]));
  tr.replaceWith(at, at + 1, line).setSelection(Selection.near(tr.doc.resolve(at + line.nodeSize - 1), -1));
  return true;
};

/** Changes values of the embed at `pos`. */
export const set = (pos: number, values: Partial<{ view: View; height: number | null; title: string | null; blockId: string }>): Change => ({ doc }, tr) => {
  const node = doc.nodeAt(pos);
  if (node?.type.name !== "embedBlock") return false;
  for (const [key, value] of Object.entries(values)) if (node.attrs[key] !== value) tr.setNodeAttribute(pos, key, value);
  return tr.docChanged;
};
/** "Plain link": its title, or its address, as a link in a line of its own. */
export const unmake = (pos: number, href: string, text: string): Change => ({ schema }, tr) => {
  const line = schema.nodes.paragraph.create({ blockId: newId() }, schema.text(text, [schema.marks.link.create({ href })]));
  tr.replaceWith(pos, pos + 1, line).setSelection(Selection.near(tr.doc.resolve(pos + line.nodeSize - 1), -1));
  return true;
};
export const copy = (pos: number): Change => ({ doc }, tr) => {
  tr.insert(pos + 1, withIds(Fragment.from(doc.nodeAt(pos)!)));
  tr.setSelection(NodeSelection.create(tr.doc, pos + 1)).scrollIntoView();
  return true;
};
export const erase = (pos: number): Change => ({ doc, schema }, tr) => {
  const $pos = doc.resolve(pos);
  // A place that must not be empty gets an empty line.
  if ($pos.parent.childCount === 1) tr.replaceWith(pos, pos + 1, schema.nodes.paragraph.create());
  else tr.delete(pos, pos + 1);
  tr.setSelection(Selection.near(tr.doc.resolve(Math.min(pos, tr.doc.content.size))));
  return true;
};

/** A step of its own for undo, without taking the focus: the answer may come while the student is elsewhere. */
export function quietly(editor: Editor, change: Change): boolean {
  const { tr } = editor.state;
  if (!change(editor.state, tr)) return false;
  const manager = yUndoPluginKey.getState(editor.state)?.undoManager;
  manager?.stopCapturing();
  const before = editor.state;
  editor.view.dispatch(tr);
  manager?.stopCapturing();
  return editor.state !== before;
}
