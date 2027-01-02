// The cue column: questions beside their notes, and hiding the notes to recall them (EDITOR §2, "Cue and notes").
// What is hidden is a way of looking: it lives in the editor's state only, never in the note, and undo does not know it.
import { Extension, type Editor } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";
import { NodeSelection, Plugin, PluginKey, Selection, TextSelection, type EditorState, type Transaction } from "@tiptap/pm/state";
import { GapCursor } from "@tiptap/pm/gapcursor";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";
import { apply, newId } from "../../actions.ts";

/** No entry: shown, and not being recalled. */
type Mark = "hidden" | "revealed";
export type Shown = { first: boolean; last: boolean; recall: boolean; mark?: Mark };
type Row = { pos: number; node: Node; key: string; run: number };

const keyOf = (node: Node): string => node.attrs.blockId ?? node.textContent;
function rowsOf(doc: Node): Row[] {
  const rows: Row[] = [];
  let run = 0;
  let isRunning = false;
  doc.forEach((node, pos) => {
    const isRow = node.type.name === "cueBlock";
    if (isRow && !isRunning) run++;
    if (isRow) rows.push({ pos, node, key: keyOf(node), run });
    isRunning = isRow;
  });
  return rows;
}
/** Nothing but the empty line. */
const isBlank = (notes: Node) => !notes.childCount || (notes.childCount === 1 && notes.child(0).type.name === "paragraph" && !notes.child(0).content.size);
/** The notes node of a row and the places around it. */
const notesOf = ({ pos, node }: { pos: number; node: Node }) => {
  const from = pos + 1 + node.child(0).nodeSize;
  return { from, to: from + node.child(1).nodeSize, node: node.child(1) };
};

type State = { marks: ReadonlyMap<string, Mark>; deco: DecorationSet };
const key = new PluginKey<State>("noteCue");
const hiddenRows = (state: EditorState) => rowsOf(state.doc).filter((row) => key.getState(state)!.marks.get(row.key) === "hidden");

/** The document without what is hidden: what may leave the app. */
function exposed(state: EditorState): Transaction {
  const { tr } = state;
  for (const row of hiddenRows(state).reverse()) {
    const { from, to } = notesOf(row);
    tr.delete(from + 1, to - 1);
  }
  return tr;
}
/** The words of the block at `pos`, for whoever is handed them (the drag by the handle). */
export const shownText = (state: EditorState, pos: number): string => {
  const tr = exposed(state);
  return tr.doc.nodeAt(tr.mapping.map(pos))?.textContent ?? "";
};

/** A row that joins a block that is being recalled follows it; an empty one stays open to be written in. */
function follow(doc: Node, marks: Map<string, Mark>) {
  const rows = rowsOf(doc);
  const recalled = new Set(rows.filter((row) => marks.has(row.key)).map((row) => row.run));
  for (const row of rows) if (recalled.has(row.run) && !marks.has(row.key)) marks.set(row.key, isBlank(row.node.child(1)) ? "revealed" : "hidden");
}

/** The eye button of one answer. */
export function flip(view: EditorView, pos: number) {
  const node = view.state.doc.nodeAt(pos);
  if (!node) return;
  const id = keyOf(node);
  view.dispatch(view.state.tr.setMeta(key, [[id, key.getState(view.state)!.marks.get(id) === "hidden" ? "revealed" : "hidden"]]));
}
/** "Hide notes" and "Show all", for all the rows that stand together with the one at `pos`. */
export function recall(view: EditorView, pos: number, isOn: boolean) {
  const rows = rowsOf(view.state.doc);
  const run = rows.find((row) => row.pos === pos)?.run;
  view.dispatch(view.state.tr.setMeta(key, rows.filter((row) => row.run === run).map((row) => [row.key, isOn ? "hidden" : undefined])));
}

function decorate(doc: Node, marks: ReadonlyMap<string, Mark>, words: (key: string) => string): DecorationSet {
  const rows = rowsOf(doc);
  const recalled = new Set(rows.filter((row) => marks.has(row.key)).map((row) => row.run));
  return DecorationSet.create(doc, rows.flatMap((row, index) => {
    const { pos, node } = row;
    const shown: Shown = { first: rows[index - 1]?.run !== row.run, last: rows[index + 1]?.run !== row.run, recall: recalled.has(row.run), mark: marks.get(row.key) };
    const notes = notesOf(row);
    const part = (from: number, to: number, name: string, isEmpty: boolean, more = "") =>
      Decoration.node(from, to, { role: "group", "aria-label": words(name), class: [more, isEmpty ? "cue-empty" : ""].join(" ").trim(), ...(isEmpty ? { "data-hint": words(name) } : {}) });
    return [
      Decoration.node(pos, pos + node.nodeSize, {}, shown),
      part(pos + 1, notes.from, "editor.cue.question", !node.child(0).content.size),
      part(notes.from, notes.to, "editor.cue.answer", isBlank(notes.node), shown.mark === "hidden" ? "cue-hidden" : ""),
    ];
  }));
}

/** The caret to the nearest text from `pos` on, in the direction `dir`. */
const goTo = (tr: Transaction, pos: number, dir: 1 | -1) => tr.setSelection(Selection.findFrom(tr.doc.resolve(pos), dir, true) ?? Selection.near(tr.doc.resolve(pos))).scrollIntoView();

/** A new row after `pos`, the caret in its question. */
const addRow = (pos: number) => ({ schema }: EditorState, tr: Transaction) => {
  tr.insert(pos, schema.nodes.cueBlock.createAndFill({ blockId: newId() })!);
  goTo(tr, pos + 1, 1);
  return true;
};
/** An empty row becomes an empty line: the way out. */
const leave = (pos: number, node: Node) => ({ schema }: EditorState, tr: Transaction) => {
  tr.replaceWith(pos, pos + node.nodeSize, schema.nodes.paragraph.create({ blockId: newId() }));
  goTo(tr, pos + 1, 1);
  return true;
};

/** Where the caret is, if in a question or directly in a line of its notes. In a list, table or code there, the keys are theirs. */
function at({ selection, doc }: EditorState) {
  const { $from, empty } = selection;
  if (!empty || $from.parent.type.spec.code) return;
  const isPrompt = $from.parent.type.name === "cuePrompt";
  if (!isPrompt && !($from.depth === 3 && $from.node(2).type.name === "cueNotes")) return;
  const [row, pos] = [$from.node(1), $from.before(1)];
  const $pos = doc.resolve(pos);
  const index = $pos.index();
  const beside = (step: 1 | -1) => {
    const node = doc.maybeChild(index + step);
    return node?.type.name === "cueBlock" ? { node, pos: step < 0 ? pos - node.nodeSize : pos + row.nodeSize } : undefined;
  };
  const isBare = !row.child(0).content.size && isBlank(row.child(1));
  return { $from, isPrompt, row, pos, beside, isBare };
}

function press(editor: Editor, name: "Enter" | "Tab" | "Shift-Tab" | "Backspace"): boolean {
  const here = at(editor.state);
  if (!here) return false;
  const { $from, isPrompt, row, pos, beside, isBare } = here;
  const marks = key.getState(editor.state)!.marks;
  const move = (to: number, dir: 1 | -1) => (editor.view.dispatch(goTo(editor.state.tr, to, dir)), true);
  const after = pos + row.nodeSize;
  const onwards = () => {
    const next = beside(1);
    return next ? move(next.pos + 1, 1) : apply(editor, addRow(after));
  };
  const promptEnd = (rowPos: number, node: Node) => move(rowPos + node.child(0).nodeSize, -1);
  if (isPrompt) {
    if (name === "Backspace") return isBare && apply(editor, leave(pos, row));
    if (name === "Shift-Tab") {
      const before = beside(-1);
      if (!before) return false;
      return marks.get(keyOf(before.node)) === "hidden" ? promptEnd(before.pos, before.node) : move(before.pos + before.node.nodeSize - 2, -1);
    }
    if (name === "Enter" && isBare) return apply(editor, leave(pos, row));
    // A hidden answer is not given away by a key that only passes by.
    if (marks.get(keyOf(row)) === "hidden") return onwards();
    const notes = notesOf({ pos, node: row });
    if (!notes.node.childCount) return apply(editor, ({ schema }, tr) => (goTo(tr.insert(notes.from + 1, schema.nodes.paragraph.create({ blockId: newId() })), notes.from + 1, 1), true));
    return move(notes.from + 1, 1);
  }
  const isLast = $from.index(2) === $from.node(2).childCount - 1;
  if (name === "Backspace") return !$from.parentOffset && isBlank($from.node(2)) && promptEnd(pos, row);
  if (name === "Shift-Tab") return !$from.nodeBefore?.text?.endsWith("\t") && promptEnd(pos, row);
  if (name === "Tab") return isLast && $from.parentOffset === $from.parent.content.size && onwards();
  if (name !== "Enter" || !isLast || $from.parent.type.name !== "paragraph" || $from.parent.content.size) return false;
  if (isBare) return apply(editor, leave(pos, row));
  if ($from.node(2).childCount < 2) return false;
  return apply(editor, (state, tr) => (tr.delete($from.before(), $from.after()), addRow(tr.mapping.map(after))(state, tr)));
}

const touchesHidden = (state: EditorState) => {
  const { from, to, empty } = state.selection;
  return !empty && hiddenRows(state).some((row) => from < notesOf(row).to && to > notesOf(row).from);
};

export const Cue = Extension.create<{ words: (key: string) => string; say: (key: string) => void }>({
  name: "noteCue",
  priority: 1_150, // ahead of noteKeys, whose Tab would put a tab into the text
  addOptions: () => ({ words: (name: string) => name, say: () => {} }),
  addKeyboardShortcuts() {
    return Object.fromEntries((["Enter", "Tab", "Shift-Tab", "Backspace"] as const).map((name) => [name, () => press(this.editor, name)]));
  },
  addProseMirrorPlugins() {
    const { words, say } = this.options;
    /** Cutting or dragging would take away what it does not hand over: refused. */
    const keep = (view: EditorView, event: Event) => {
      if (!touchesHidden(view.state)) return false;
      event.preventDefault();
      say("editor.cue.cut");
      return true;
    };
    return [
      new Plugin<State>({
        key,
        state: {
          init: (_, { doc }) => ({ marks: new Map(), deco: decorate(doc, new Map(), words) }),
          apply(tr, old) {
            const changes = tr.getMeta(key) as [string, Mark | undefined][] | undefined;
            if (!changes && !tr.docChanged) return old;
            const marks = new Map(old.marks);
            for (const [id, mark] of changes ?? []) if (mark) marks.set(id, mark);
            else marks.delete(id);
            if (tr.docChanged) follow(tr.doc, marks);
            return { marks, deco: decorate(tr.doc, marks, words) };
          },
        },
        // The caret is never in what cannot be seen.
        appendTransaction(transactions, old, state) {
          const { selection } = state;
          if (!transactions.some((tr) => tr.selectionSet || tr.docChanged || tr.getMeta(key))) return null;
          // The place between two rows shows no caret, and typing there would split the sheet: on to the next text.
          if (selection instanceof GapCursor && selection.$head.nodeBefore?.type.name === "cueBlock" && selection.$head.nodeAfter?.type.name === "cueBlock") return goTo(state.tr, selection.head, old.selection.head < selection.head ? 1 : -1);
          if (!selection.empty && !(selection instanceof TextSelection || selection instanceof NodeSelection)) return null;
          const row = hiddenRows(state).find((item) => {
            const { from, to } = notesOf(item);
            return selection.from > from && selection.to < to;
          });
          if (!row) return null;
          const { from, to } = notesOf(row);
          const isOnwards = !transactions.some((tr) => tr.getMeta(key)) && old.selection.head <= from && Selection.findFrom(state.doc.resolve(to), 1, true);
          return goTo(state.tr, isOnwards ? to : from, isOnwards ? 1 : -1);
        },
        props: {
          decorations: (state) => key.getState(state)!.deco,
          // Copying takes everything else, and says so. (Dragging comes this way too, and is refused above.)
          transformCopied: (slice, view) => {
            if (!touchesHidden(view.state)) return slice;
            const tr = exposed(view.state);
            return view.state.selection.map(tr.doc, tr.mapping).content();
          },
          // Tiptap's own reads the document, hidden answers and all. Never empty: an empty text would let it.
          clipboardTextSerializer: (slice, view) => (touchesHidden(view.state) ? slice.content.textBetween(0, slice.content.size, "\n\n") || " " : ""),
          handleDOMEvents: { copy: (view) => (touchesHidden(view.state) && say("editor.cue.copy"), false), cut: keep, dragstart: keep },
        },
      }),
    ];
  },
});
