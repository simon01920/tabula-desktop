// A paste of many lines: one part per frame, so that the window goes on answering. The time goes into the document and the screen, which
// both belong to the main thread.
import type { Editor } from "@tiptap/core";
import { Fragment, type Node, type Slice } from "@tiptap/pm/model";
import { Selection } from "@tiptap/pm/state";
import { yUndoPluginKey } from "@tiptap/y-tiptap";
import { isFrozen, PART, setPasting } from "./locks.ts";

/** More than this is refused, and said: text keys `editor.paste.*` name the same numbers. */
export const MOST_BLOCKS = 20_000;
export const MOST_BYTES = 6_000_000;
/** 625 rows of 8. Beyond it every later key in the table would be felt. */
export const MOST_CELLS = 5_000;
/** Up to here a paste is one change, in its place in the line. */
const SMALL_BLOCKS = 500;
const SMALL_BYTES = 500_000;
/** Of one part. One operation holds a part, and storage takes at most 8 MiB in one. */
const BLOCKS = 250;
const BYTES = 1_000_000;
/** Between their children they can be cut without anything being lost or changed; a table only where no cell reaches over. */
const CUT = new Set(["bulletList", "orderedList", "taskList", "blockquote", "callout", "table"]);
export type Refused = { refused: "large" | "table" | "block" };

/** The children that have to stay together. */
function groupsOf(node: Node): Node[][] {
  if (node.type.name !== "table") return node.content.content.map((child) => [child]);
  const groups: Node[][] = [];
  let reach = 0;
  node.forEach((row) => {
    if (reach > 0) groups.at(-1)!.push(row);
    else groups.push([row]);
    let own = 1;
    row.forEach((cell) => void (own = Math.max(own, Number(cell.attrs.rowspan) || 1)));
    reach = Math.max(reach, own) - 1;
  });
  return groups;
}
function mostCells(content: Fragment): number {
  let most = 0;
  content.descendants((node) => {
    if (node.type.name !== "table") return !node.isTextblock;
    let cells = 0;
    node.forEach((row) => void (cells += row.childCount));
    most = Math.max(most, cells);
    return false;
  });
  return most;
}

type Size = { blocks: number; bytes: number };
function sizeOf(content: Fragment): Size {
  let blocks = 0;
  let bytes = 0;
  content.descendants((node) => {
    if (node.isBlock) blocks++;
    if (node.isText) bytes += new TextEncoder().encode(node.text).length;
  });
  return { blocks, bytes };
}
/** `isMore`: these are further children of the list or box that the part before them ends with. */
type Part = { nodes: Node[]; isMore?: boolean };

function partsOf(content: Fragment): Part[] | undefined {
  const parts: Part[] = [];
  let now: Part | undefined;
  let size: Size = { blocks: 0, bytes: 0 };
  const add = (nodes: Node[], isMore?: boolean) => {
    const own = sizeOf(Fragment.from(nodes));
    if (!now || now.isMore !== isMore || size.blocks + own.blocks > BLOCKS || size.bytes + own.bytes > BYTES) {
      parts.push((now = { nodes: [], isMore }));
      size = { blocks: 0, bytes: 0 };
    }
    now.nodes.push(...nodes);
    size = { blocks: size.blocks + own.blocks, bytes: size.bytes + own.bytes };
    return own.blocks <= 4 * BLOCKS && own.bytes <= 4 * BYTES;
  };
  for (const node of content.content) {
    const isCut = CUT.has(node.type.name) && sizeOf(Fragment.from(node)).blocks > BLOCKS;
    if (!isCut) {
      if (!add([node])) return;
      continue;
    }
    now = undefined;
    const [first, ...others] = groupsOf(node);
    if (!add([node.copy(Fragment.from(first))])) return;
    now = undefined;
    for (const group of others) if (!add(group, true)) return;
    now = undefined;
  }
  return parts;
}
/** Until the last part has been drawn. A hidden window draws nothing, so not for ever. */
const drawn = () =>
  new Promise<void>((done) => {
    const late = setTimeout(done, 100);
    requestAnimationFrame(() => setTimeout(() => (clearTimeout(late), done())));
  });

/** Before anything is read of what is on the clipboard. */
export function isTooMuch(data: DataTransfer | null): boolean {
  const text = data?.getData("text/plain") ?? "";
  if (text.length > MOST_BYTES || (data?.getData("text/html").length ?? 0) > 3 * MOST_BYTES) return true;
  let lines = 0;
  for (let at = text.indexOf("\n"); at >= 0; at = text.indexOf("\n", at + 1)) if (++lines > MOST_BLOCKS) return true;
  return false;
}

/**
 * Puts a large slice under the block with the caret, as one step for undo. `small`: nothing done, it can go in as usual. `refused`: too much
 * (`large`), a table with too many cells, or a single block that is too large. `onpart`: how much is done, 0 to 1.
 */
export function pasteLarge(editor: Editor, { content }: Slice, onpart?: (done: number) => void): "small" | Refused | Promise<void> {
  if (content.size < SMALL_BLOCKS * 2) return "small";
  const { blocks, bytes } = sizeOf(content);
  if (blocks <= SMALL_BLOCKS && bytes <= SMALL_BYTES) return "small";
  const { doc, selection } = editor.state;
  const at = selection.$to.depth ? selection.$to.after(1) : selection.to;
  const index = doc.resolve(at).index();
  if (mostCells(content) > MOST_CELLS) return { refused: "table" };
  if (blocks > MOST_BLOCKS || bytes > MOST_BYTES) return { refused: "large" };
  const parts = partsOf(content);
  if (!parts || !content.content.every((node) => doc.canReplaceWith(index, index, node.type))) return { refused: "block" };
  return run(editor, parts, at, onpart);
}

async function run(editor: Editor, parts: Part[], at: number, onpart?: (done: number) => void) {
  const manager = yUndoPluginKey.getState(editor.state)?.undoManager;
  const wait = manager?.captureTimeout ?? 0;
  // The addresses in it are not made into links: looking for them costs more than the paste.
  const send = (tr: Editor["state"]["tr"]) => editor.view.dispatch(tr.setMeta(PART, true).setMeta("preventAutolink", true));
  const hadFocus = editor.view.hasFocus();
  setPasting(editor, true);
  manager?.stopCapturing();
  if (manager) manager.captureTimeout = Infinity;
  try {
    let next = at;
    if (!editor.state.selection.empty) {
      const tr = editor.state.tr.deleteSelection();
      next = tr.mapping.map(at);
      send(tr);
    }
    for (const [index, { nodes, isMore }] of parts.entries()) {
      send(editor.state.tr.insert(isMore ? next - 1 : next, nodes));
      next += Fragment.from(nodes).size;
      onpart?.((index + 1) / parts.length);
      await drawn();
      while (isFrozen(editor)) await new Promise((later) => setTimeout(later, 50));
    }
    send(editor.state.tr.setSelection(Selection.near(editor.state.doc.resolve(next), -1)).scrollIntoView());
  } finally {
    if (manager) manager.captureTimeout = wait;
    manager?.stopCapturing();
    setPasting(editor, false);
    // Not taken from anything that the student has gone to meanwhile.
    if (hadFocus && !editor.isDestroyed && document.activeElement === document.body) editor.view.focus();
  }
}
