// Everything that works on whole blocks. A "unit" is what the handle takes hold of: a list item, or a block of the page or of a toggle.
import type { ChainedCommands, Editor } from "@tiptap/core";
import { Fragment, Slice, type Node, type ResolvedPos } from "@tiptap/pm/model";
import { NodeSelection, Selection, TextSelection, type EditorState, type Transaction } from "@tiptap/pm/state";
import { dropPoint, Mapping } from "@tiptap/pm/transform";
import { yUndoPluginKey } from "@tiptap/y-tiptap";
import { startsItem } from "./schema.ts";

const LISTS = new Set(["bulletList", "orderedList", "taskList"]);
const PLACES = new Set(["doc", "detailsContent"]);
/** Moved and deleted as one, whatever is in them. */
const WHOLE = new Set(["callout", "blockquote", "table"]);

export type Unit = { pos: number; node: Node };
const holds = (parent: Node) => PLACES.has(parent.type.name) || LISTS.has(parent.type.name);

function unitOf($pos: ResolvedPos): Unit | undefined {
  let unit: Unit | undefined;
  for (let depth = 1; depth <= $pos.depth; depth++) {
    const node = $pos.node(depth);
    if (holds($pos.node(depth - 1)) && !LISTS.has(node.type.name)) unit = { pos: $pos.before(depth), node };
    if (WHOLE.has(node.type.name)) return unit;
  }
  const after = $pos.nodeAfter;
  // Between blocks: the next one, for a selected card.
  return holds($pos.parent) && after && !LISTS.has(after.type.name) ? { pos: $pos.pos, node: after } : unit;
}
export const unitAt = (doc: Node, pos: number) => unitOf(doc.resolve(pos));
export const unitOfSelection = ({ doc, selection }: EditorState) => unitAt(doc, selection.from);

/** The selected units, or the one at `pos`: neighbours in one parent. */
export function span({ doc, selection }: EditorState, pos?: number): { from: number; to: number } | undefined {
  const first = unitAt(doc, selection.from);
  if (!first) return;
  const isNode = selection instanceof NodeSelection;
  const last = isNode || selection.empty ? first : (unitAt(doc, selection.to) ?? first);
  let from = first.pos;
  let to = Math.max(last.pos + last.node.nodeSize, first.pos + first.node.nodeSize);
  const shared = doc.resolve(from).sharedDepth(last.pos);
  if (doc.resolve(from).depth !== shared || doc.resolve(last.pos).depth !== shared) {
    const $from = doc.resolve(from);
    const $to = doc.resolve(last.pos);
    let depth = shared;
    while (depth > 0 && !holds($from.node(depth))) depth--;
    if ($from.depth > depth) from = $from.before(depth + 1);
    to = $to.depth > depth ? $to.after(depth + 1) : last.pos + last.node.nodeSize;
  }
  if (pos !== undefined && (pos < from || pos >= to)) {
    const unit = unitAt(doc, pos);
    return unit && { from: unit.pos, to: unit.pos + unit.node.nodeSize };
  }
  return { from, to };
}

/** What these transactions replaced, in the document after them. */
export function touched(transactions: readonly Transaction[]): { from: number; to: number } {
  const maps = transactions.flatMap(({ mapping }) => mapping.maps);
  let [from, to] = [Infinity, -1];
  maps.forEach((map, index) =>
    map.forEach((_, __, start, end) => {
      const rest = new Mapping(maps.slice(index + 1));
      from = Math.min(from, rest.map(start, -1));
      to = Math.max(to, rest.map(end, 1));
    }),
  );
  return { from, to };
}

/** Every command of a menu or button is one step of its own for undo, never joined to the typing before it. */
export function run(editor: Editor, command: (chain: ChainedCommands) => ChainedCommands): boolean {
  const manager = yUndoPluginKey.getState(editor.state)?.undoManager;
  manager?.stopCapturing();
  const isDone = command(editor.chain().focus(undefined, { scrollIntoView: false })).run();
  manager?.stopCapturing();
  return isDone;
}
type Change = (state: EditorState, tr: Transaction) => boolean;
export const apply = (editor: Editor, change: Change) => run(editor, (chain) => chain.command(({ state, tr }) => change(state, tr)));

/**
 * One operation holds one change, and storage takes at most 8 MiB in one: what is larger goes in as several, under the block with the
 * caret, and is still one step for undo. False, and nothing changed: a single block is too large, or it cannot stand there.
 */
const PART = 2_000_000;
const weight = (content: Fragment) => new TextEncoder().encode(JSON.stringify(content)).length;
export function pasteLarge(editor: Editor, { content }: Slice): "small" | "done" | "refused" {
  if (content.size < 50_000 || weight(content) < PART) return "small";
  const parts: Node[][] = [[]];
  let size = 0;
  for (const node of content.content) {
    const own = weight(Fragment.from(node));
    if (own > 3 * PART) return "refused";
    if (size + own > PART && size) [size] = [0, parts.push([])];
    size += own;
    parts.at(-1)!.push(node);
  }
  const { doc, selection } = editor.state;
  const $end = selection.$to;
  const at = $end.depth ? $end.after(1) : $end.pos;
  if (!content.content.every((node) => doc.canReplaceWith(doc.resolve(at).index(), doc.resolve(at).index(), node.type))) return "refused";
  const manager = yUndoPluginKey.getState(editor.state)!.undoManager;
  const { captureTimeout } = manager;
  manager.stopCapturing();
  manager.captureTimeout = Infinity;
  try {
    let next = at;
    if (!selection.empty) {
      const tr = editor.state.tr.deleteSelection();
      next = tr.mapping.map(at);
      editor.view.dispatch(tr);
    }
    for (const part of parts) {
      editor.view.dispatch(editor.state.tr.insert(next, part));
      next += Fragment.from(part).size;
    }
    editor.view.dispatch(editor.state.tr.setSelection(Selection.near(editor.state.doc.resolve(next), -1)).scrollIntoView());
  } finally {
    manager.captureTimeout = captureTimeout;
    manager.stopCapturing();
  }
  return "done";
}

/** Puts the selection back where it was inside blocks that now start at `to` instead of `from`. */
function follow(tr: Transaction, selection: Selection, from: number, to: number) {
  const move = (pos: number) => Math.max(0, Math.min(tr.doc.content.size, pos - from + to));
  if (selection instanceof NodeSelection) tr.setSelection(NodeSelection.create(tr.doc, move(selection.from)));
  else tr.setSelection(TextSelection.between(tr.doc.resolve(move(selection.anchor)), tr.doc.resolve(move(selection.head))));
}

/** One place up or down among its neighbours. The first or last item of a list leaves the list. */
export const move = (step: -1 | 1): Change => ({ doc, selection }, tr) => {
  const range = span({ doc, selection } as EditorState);
  if (!range) return false;
  const $from = doc.resolve(range.from);
  const parent = $from.parent;
  const [first, last] = [$from.index(), doc.resolve(range.to).index()];
  let content: Fragment = doc.slice(range.from, range.to).content;
  let target: number;
  let inside = 0;
  let [cut, end] = [range.from, range.to];
  if (step < 0 && first > 0) target = range.from - parent.child(first - 1).nodeSize;
  else if (step > 0 && last < parent.childCount) target = range.to + parent.child(last).nodeSize;
  else if (LISTS.has(parent.type.name) && holds($from.node(-1)) && !LISTS.has($from.node(-1).type.name)) {
    const [outer, index] = [$from.node(-1), $from.index(-1)];
    const other = step < 0 ? index - 1 : index + 1;
    if (other < 0 || other >= outer.childCount) return false;
    target = step < 0 ? $from.before() - outer.child(other).nodeSize : $from.after() + outer.child(other).nodeSize;
    content = Fragment.from(parent.type.create({ ...parent.attrs, blockId: null }, content));
    inside = 1;
    if (last - first === parent.childCount) [cut, end] = [$from.before(), $from.after()]; // the list would be empty
  } else return false;
  if (step < 0) tr.delete(cut, end).insert(target, content);
  else tr.insert(target, content).delete(cut, end);
  follow(tr, selection, range.from, (step < 0 ? target : target - (end - cut)) + inside);
  tr.scrollIntoView();
  return true;
};

export const remove = (pos?: number): Change => (state, tr) => {
  const range = span(state, pos);
  if (!range) return false;
  const $from = state.doc.resolve(range.from);
  const isAll = $from.parentOffset === 0 && range.to === $from.end();
  // The last item takes its list along; a place that must not be empty gets an empty line.
  if (isAll && LISTS.has($from.parent.type.name)) return clear($from.before(), $from.after(), state, tr);
  return clear(range.from, range.to, state, tr);
};
function clear(from: number, to: number, { doc, schema }: EditorState, tr: Transaction): boolean {
  const $from = doc.resolve(from);
  if ($from.parentOffset === 0 && to === $from.end()) tr.replaceWith(from, to, schema.nodes.paragraph.create());
  else tr.delete(from, to);
  tr.setSelection(Selection.near(tr.doc.resolve(Math.min(from, tr.doc.content.size))));
  return true;
}

/** The copies get IDs of their own (keys.ts); a school block becomes a second view of the same record. */
export const duplicate = (pos?: number): Change => (state, tr) => {
  const range = span(state, pos);
  if (!range) return false;
  tr.insert(range.to, state.doc.slice(range.from, range.to).content);
  follow(tr, state.selection.from >= range.from && state.selection.to <= range.to ? state.selection : TextSelection.near(state.doc.resolve(range.from + 1)), range.from, range.to);
  tr.scrollIntoView();
  return true;
};

/** An empty line above or below, of the same kind when it is a list item. */
export const addLine = (side: "above" | "below", pos?: number): Change => (state, tr) => {
  const range = span(state, pos);
  if (!range) return false;
  const { parent } = state.doc.resolve(range.from);
  const { paragraph } = state.schema.nodes;
  const at = side === "above" ? range.from : range.to;
  const item = LISTS.has(parent.type.name) ? parent.type.contentMatch.defaultType : null;
  tr.insert(at, item ? item.create(null, paragraph.create()) : paragraph.create());
  tr.setSelection(TextSelection.near(tr.doc.resolve(at + 1))).scrollIntoView();
  return true;
};

/** Puts a block in place of the empty line with the caret, else below the block that has it. */
export const place = (node: Node): Change => ({ selection, schema }, tr) => {
  const { $from } = selection;
  let at: number;
  const isEmptyLine = selection.empty && $from.parent.type.name === "paragraph" && !$from.parent.content.size;
  if (isEmptyLine && !startsItem($from) && $from.node(-1).canReplaceWith($from.index(-1), $from.indexAfter(-1), node.type)) {
    at = $from.before();
    tr.replaceWith(at, $from.after(), node);
  } else {
    // Out of whatever cannot hold it.
    let depth = selection instanceof NodeSelection ? $from.depth : $from.depth - 1;
    let after = selection instanceof NodeSelection ? selection.to : $from.depth ? $from.after() : $from.pos;
    while (depth > 0 && !$from.node(depth).canReplaceWith($from.indexAfter(depth), $from.indexAfter(depth), node.type)) after = $from.after(depth--);
    if (!$from.node(depth).canReplaceWith($from.indexAfter(depth), $from.indexAfter(depth), node.type)) return false;
    at = after;
    tr.insert(at, node);
  }
  const end = at + node.nodeSize;
  const $end = tr.doc.resolve(end);
  if (node.isAtom || node.type.name === "horizontalRule") {
    // Somewhere to go on writing.
    if (!$end.nodeAfter) tr.insert(end, schema.nodes.paragraph.create());
    tr.setSelection(Selection.near(tr.doc.resolve(end), 1));
  } else tr.setSelection(Selection.near(tr.doc.resolve(at + 1), 1));
  tr.scrollIntoView();
  return true;
};

/** The line at `pos` becomes this block. Where it cannot (the first line of a list item), it stays and the block goes below. */
export const placeOver = (node: Node, pos: number): Change => (state, tr) => {
  const $line = state.doc.resolve(pos);
  const line = $line.nodeAfter;
  if (!line?.isTextblock || startsItem(state.doc.resolve(pos + 1)) || !$line.parent.canReplaceWith($line.index(), $line.index() + 1, node.type)) return place(node)(state, tr);
  tr.replaceWith(pos, pos + line.nodeSize, node);
  const end = pos + node.nodeSize;
  if (!tr.doc.resolve(end).nodeAfter) tr.insert(end, state.schema.nodes.paragraph.create());
  tr.setSelection(Selection.near(tr.doc.resolve(end), 1)).scrollIntoView();
  return true;
};

export type Kind = "text" | "heading1" | "heading2" | "heading3" | "bullets" | "numbers" | "checklist" | "quote" | "callout" | "code" | "toggle";
/** What the block at the selection is; undefined: not the same for all that is selected. */
export function kindOf({ doc, selection }: EditorState): Kind | "other" | undefined {
  const found = new Set<Kind | "other">();
  const look = ($pos: ResolvedPos) => {
    const names = Array.from({ length: $pos.depth }, (_, index) => $pos.node($pos.depth - index)).map((node) => (node.type.name === "heading" ? `heading${node.attrs.level}` : node.type.name));
    const kinds: Record<string, Kind> = { heading1: "heading1", heading2: "heading2", heading3: "heading3", listItem: "bullets", taskItem: "checklist", blockquote: "quote", callout: "callout", codeBlock: "code", detailsSummary: "toggle" };
    const name = names.find((item) => kinds[item] || item === "detailsContent" || item === "tableCell" || item === "tableHeader");
    if (name === "listItem") found.add(names[names.indexOf(name) + 1] === "orderedList" ? "numbers" : "bullets");
    else found.add((name && kinds[name]) || "text");
  };
  if (selection instanceof NodeSelection && selection.node.isAtom && !selection.node.isInline) return "other";
  if (selection.empty) look(selection.$from);
  else
    doc.nodesBetween(selection.from, selection.to, (node, pos) => {
      if (node.isTextblock) look(doc.resolve(pos + 1));
      return !node.isTextblock && found.size < 2;
    });
  return found.size > 1 ? undefined : [...found][0];
}

/** Makes the selected lines another kind of block. The first keeps its ID, so links and cards still find it. */
export function turnInto(editor: Editor, kind: Kind): boolean {
  if (kindOf(editor.state) === kind) return true;
  const id = unitOfSelection(editor.state)?.node.attrs.blockId;
  const type = editor.schema.nodes;
  return run(editor, (chain) => {
    const bare = editor.isActive("detailsSummary") ? chain.unsetDetails() : chain.clearNodes();
    const steps: Record<Kind, () => ChainedCommands> = {
      text: () => bare,
      heading1: () => bare.setHeading({ level: 1 }),
      heading2: () => bare.setHeading({ level: 2 }),
      heading3: () => bare.setHeading({ level: 3 }),
      bullets: () => bare.toggleBulletList(),
      numbers: () => bare.toggleOrderedList(),
      checklist: () => bare.toggleTaskList(),
      quote: () => bare.setBlockquote(),
      callout: () => bare.wrapIn("callout"),
      code: () => bare.setCodeBlock(),
      toggle: () => bare.command(({ state, tr }) => fold(state, tr)),
    };
    return steps[kind]().command(({ tr }) => {
      const unit = unitAt(tr.doc, tr.selection.from);
      if (id && unit && unit.node.type !== type.paragraph && !hasId(tr.doc, id)) tr.setNodeAttribute(unit.pos, "blockId", id);
      else if (id && unit && !unit.node.attrs.blockId && !hasId(tr.doc, id)) tr.setNodeAttribute(unit.pos, "blockId", id);
      return true;
    });
  });
}
/** For a button or key that is pressed while its kind is on: a second time makes it text again. */
export const toggleKind = (editor: Editor, kind: Kind) => turnInto(editor, kindOf(editor.state) === kind ? "text" : kind);
function hasId(doc: Node, id: string) {
  let isThere = false;
  doc.descendants((node) => {
    isThere ||= node.attrs.blockId === id;
    return !isThere && !node.isTextblock;
  });
  return isThere;
}
/** The line becomes the title of a toggle. */
export const fold: Change = ({ schema }, tr) => {
  const { $from } = tr.selection;
  if (!$from.parent.isTextblock || startsItem($from) || !$from.node(-1).canReplaceWith($from.index(-1), $from.indexAfter(-1), schema.nodes.details)) return false;
  const { details, detailsSummary, detailsContent, paragraph } = schema.nodes;
  const offset = $from.parentOffset;
  const at = $from.before();
  tr.replaceWith(at, $from.after(), details.create({ blockId: $from.parent.attrs.blockId }, [detailsSummary.create(null, $from.parent.content), detailsContent.create(null, paragraph.create())]));
  tr.setSelection(TextSelection.create(tr.doc, at + 2 + offset));
  return true;
};

/** A colour of the palette on the selected text, or on the whole block; without a colour it goes. */
export const paint = (mark: "highlight" | "textStyle", color?: string, pos?: number): Change => (state, tr) => {
  const { selection, schema } = state;
  const range = pos === undefined && !selection.empty ? selection : span(state, pos);
  if (!range) return false;
  tr.removeMark(range.from, range.to, schema.marks[mark]);
  if (color) tr.addMark(range.from, range.to, schema.marks[mark].create({ color }));
  return true;
};

/** Delete in front of a list whose first item holds more than a line: the item comes out whole, before its own list would be left without a line. */
export const openList: Change = ({ doc, selection }, tr) => {
  const { $from, empty } = selection;
  if (!empty || !$from.depth || !$from.parent.isTextblock || $from.parentOffset < $from.parent.content.size) return false;
  const list = doc.resolve($from.after()).nodeAfter;
  if (!list || !LISTS.has(list.type.name) || list.firstChild!.childCount < 2) return false;
  const at = $from.after();
  const rest = list.content.cut(list.firstChild!.nodeSize);
  tr.replaceWith(at, at + list.nodeSize, rest.size ? list.firstChild!.content.addToEnd(list.copy(rest)) : list.firstChild!.content);
  return true;
};

/** What a pressed handle drags. For list items `list` is the list they come from, so that they can land outside of one. */
export type Lifted = { slice: Slice; move: boolean; list?: Node };
export function lifted({ doc }: Pick<EditorState, "doc">, range: { from: number; to: number }): Lifted {
  const { parent } = doc.resolve(range.from);
  return { slice: new Slice(doc.slice(range.from, range.to).content, 0, 0), move: true, list: LISTS.has(parent.type.name) ? parent : undefined };
}
/** List items dropped where there is no list: they come in one of their own kind. Elsewhere ProseMirror's own drop is right. */
export function dropItems({ slice, list }: Lifted, pos: number, isMove: boolean): Change {
  return ({ doc }, tr) => {
    const at = list && dropPoint(doc, pos, slice);
    if (!list || at === null || at === undefined || LISTS.has(doc.resolve(at).parent.type.name)) return false;
    if (isMove) tr.deleteSelection();
    const target = tr.mapping.map(at);
    tr.insert(target, list.type.create({ ...list.attrs, blockId: null }, slice.content));
    tr.setSelection(Selection.near(tr.doc.resolve(target + 2)));
    return true;
  };
}

export type Group = "marks" | "style" | "lists" | "align" | "insert" | "table" | "divider";
/** Why a group of commands does nothing here (EDITOR §3): the key of the reason. */
export function whyNot({ selection }: EditorState, group: Group): string | undefined {
  const { $from } = selection;
  const inside = (name: string) => Array.from({ length: $from.depth + 1 }, (_, depth) => $from.node(depth).type.name).includes(name);
  if (selection instanceof NodeSelection && selection.node.isAtom) {
    if (group === "insert" || group === "table" || group === "divider") return;
    return group === "align" && selection.node.type.name === "image" ? undefined : "editor.why.block";
  }
  if ("$anchorCell" in selection && (group === "style" || group === "insert" || group === "table" || group === "divider")) return "editor.why.cells";
  if (inside("codeBlock")) return "editor.why.code";
  if (inside("detailsSummary") && group !== "marks") return "editor.why.toggle";
  if (inside("table") && (group === "table" || group === "divider")) return "editor.why.table";
}

