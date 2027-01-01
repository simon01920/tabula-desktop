// The table block: how it is drawn, its keys, its selection, what is pasted into it, and how it is put right after another device's change.
import { Extension, type Editor } from "@tiptap/core";
import { isChangeOrigin } from "@tiptap/extension-collaboration";
import { Table } from "@tiptap/extension-table";
import { ySyncPluginKey } from "@tiptap/y-tiptap";
import * as Y from "yjs";
import type { Node, Slice } from "@tiptap/pm/model";
import { Plugin, Selection, TextSelection, type EditorState, type Transaction } from "@tiptap/pm/state";
import { __clipCells, __pastedCells, CellSelection, handlePaste as pasteText, isInTable, tableEditingKey, TableMap, type Rect } from "@tiptap/pm/tables";
import { Decoration, DecorationSet, type EditorView, type NodeView } from "@tiptap/pm/view";
import { apply, isTyping, newId, place, prepare, touched } from "../actions.ts";
import { dropped, isRagged, placed, repaired, withColumns } from "./columns.ts";
import { appendRow, asText, clearCells, copyOf, intoFirst, nameColumns, NARROWEST, placeOf, putCells, whole } from "./grid.ts";

/** Above this, rows are laid out one by one and only where they are seen; the columns are then equally wide until somebody sets them. */
export const LARGE = 400;

const drawn = new WeakMap<globalThis.Node, TableView>();
/** The widths are set as properties, which the content policy allows; an attribute `style` it refuses. */
export class TableView implements NodeView {
  dom = document.createElement("div");
  table = this.dom.appendChild(document.createElement("table"));
  columns = this.table.appendChild(document.createElement("colgroup"));
  contentDOM = this.table.appendChild(document.createElement("tbody"));
  node: Node;
  #first?: Node;
  #widths: readonly number[] = [];

  constructor(node: Node) {
    this.dom.className = "tableWrapper";
    drawn.set(this.dom, this);
    this.node = node;
    this.#draw();
  }
  update(node: Node) {
    if (node.type !== this.node.type) return false;
    this.node = node;
    this.#draw();
    return true;
  }
  /** Other widths than the document has: while an edge is dragged. */
  show(widths = this.#widths) {
    const all = widths.reduce((sum, width) => sum + (width || NARROWEST), 0);
    const isSet = widths.length > 0 && widths.every(Boolean);
    this.columns.replaceChildren(
      ...widths.map((width) => {
        const column = document.createElement("col");
        if (width) column.style.width = `${width}px`;
        return column;
      }),
    );
    const { style } = this.table;
    style.width = isSet ? `${all + 2}px` : ""; // with its own outline
    style.minWidth = isSet ? "" : `${all}px`;
    const isAny = widths.some(Boolean);
    if (isAny) style.setProperty("--columns", widths.map((width) => (width ? `${width}px` : `minmax(${NARROWEST}px, 1fr)`)).join(" "));
    else style.removeProperty("--columns");
    this.table.toggleAttribute("data-widths", isAny);
    this.table.toggleAttribute("data-set", isSet);
  }
  #draw() {
    const first = this.node.firstChild!;
    let cells = 0;
    let isPlain = true;
    this.node.forEach((row) => {
      cells += row.childCount;
      if (isPlain) row.forEach(({ attrs }) => void (isPlain &&= attrs.colspan === 1 && attrs.rowspan === 1));
    });
    this.table.toggleAttribute("data-large", cells > LARGE);
    this.table.toggleAttribute("data-rows", cells > LARGE && isPlain);
    if (first === this.#first) return;
    this.#first = first;
    this.#widths = first.content.content.flatMap(({ attrs }) => (attrs.colwidth as number[] | null) ?? Array.from({ length: attrs.colspan as number }, () => 0));
    this.show();
  }
  ignoreMutation({ target }: { target: globalThis.Node }) {
    return !this.contentDOM.contains(target);
  }
}

/** One outline around all selected cells. */
function outline({ selection, doc }: EditorState) {
  if (!(selection instanceof CellSelection)) return null;
  const { $anchorCell, $headCell } = selection;
  const [table, start] = [$anchorCell.node(-1), $anchorCell.start(-1)];
  const map = TableMap.get(table);
  const rect = map.rectBetween($anchorCell.pos - start, $headCell.pos - start);
  const names = new Map<number, Set<string>>();
  for (let row = rect.top; row < rect.bottom; row++) {
    for (let column = rect.left; column < rect.right; column++) {
      const pos = map.map[row * map.width + column];
      const all = names.get(pos) ?? new Set(["selectedCell"]);
      names.set(pos, all);
      if (row === rect.top) all.add("at-top");
      if (row === rect.bottom - 1) all.add("at-bottom");
      if (column === rect.left) all.add("at-start");
      if (column === rect.right - 1) all.add("at-end");
    }
  }
  return DecorationSet.create(doc, [...names].map(([pos, all]) => Decoration.node(start + pos, start + pos + table.nodeAt(pos)!.nodeSize, { class: [...all].join(" ") })));
}
/** Merged cells that are partly selected are selected whole. */
function wholeSelection(selection: Selection, doc: Node): CellSelection | undefined {
  if (!(selection instanceof CellSelection)) return;
  const { $anchorCell, $headCell } = selection;
  const start = $anchorCell.start(-1);
  const map = TableMap.get($anchorCell.node(-1));
  const rect = map.rectBetween($anchorCell.pos - start, $headCell.pos - start);
  const all = whole(map, rect);
  if ((Object.keys(rect) as (keyof Rect)[]).every((side) => all[side] === rect[side])) return;
  const [anchor, head] = [map.findCell($anchorCell.pos - start), map.findCell($headCell.pos - start)];
  const [isDown, isForward] = [anchor.top <= head.top, anchor.left <= head.left];
  const at = (isLast: boolean, isEnd: boolean) => start + map.map[(isLast ? all.bottom - 1 : all.top) * map.width + (isEnd ? all.right - 1 : all.left)];
  return CellSelection.create(doc, at(!isDown, !isForward), at(isDown, isForward));
}

function tablesIn(transactions: readonly Transaction[], doc: Node) {
  const { from, to } = touched(transactions);
  const found: { pos: number; table: Node }[] = [];
  if (to < 0) return found;
  doc.nodesBetween(Math.max(0, from), Math.min(doc.content.size, to), (node, pos) => {
    if (node.type.name === "table") found.push({ pos, table: node });
    return !node.isTextblock;
  });
  return found;
}
/** After a change that another device made, or undo: every cell back in its column. The selection stays in the cell it was in. */
function settle(transactions: readonly Transaction[], { doc, tr, selection }: EditorState): Transaction | undefined {
  const found = tablesIn(transactions, doc);
  let isChanged = false;
  const held = [selection.anchor, selection.head].map((at) => {
    const $at = doc.resolve(at);
    for (let depth = $at.depth; depth > 0; depth--) if (/^table(Cell|Header)$/.test($at.node(depth).type.name)) return { cell: $at.node(depth), offset: at - $at.before(depth), at };
    return { at };
  });
  for (const { pos, table } of found.reverse()) {
    const next = repaired(table);
    if (!next) continue;
    isChanged = true;
    tr.replaceWith(pos + 1, pos + table.nodeSize - 1, next.content);
    next.descendants((cell, inTable) => {
      for (const end of held) if (end.cell === cell) Object.assign(end, { found: pos + 1 + inTable + end.offset! });
      return cell.type.name === "tableRow";
    });
  }
  if (!isChanged) return;
  if (selection instanceof TextSelection) {
    const [anchor, head] = held.map((end) => tr.doc.resolve("found" in end ? (end.found as number) : tr.mapping.map(end.at)));
    tr.setSelection(TextSelection.between(anchor, head));
  }
  return tr.setMeta("addToHistory", false);
}

/** In a table: cell by cell. Outside: cells that were copied without their table get one. */
function paste(state: EditorState, slice: Slice): Transaction | undefined {
  const cells = __pastedCells(slice);
  const { tr, selection } = state;
  const at = placeOf(state);
  if (!cells) return;
  const blank = (rows: readonly { content: readonly Node[] }[]) => rows.map(({ content }) => [...content]);
  if (!at) {
    const { table, tableRow } = state.schema.nodes;
    if (slice.content.childCount === 1 && slice.content.firstChild!.type === table && !slice.openStart && !slice.openEnd) return;
    const made = withColumns(table.create({ blockId: newId() }, blank(cells.rows).map((row) => tableRow.create({ blockId: newId() }, row))));
    return place(made)(state, tr) ? tr : undefined;
  }
  const { rect } = at;
  const [width, height] = [rect.right - rect.left, rect.bottom - rect.top];
  const isMany = selection instanceof CellSelection && selection.$anchorCell.pos !== selection.$headCell.pos;
  // Into a larger selection as often as it takes, as in a spreadsheet.
  const isRepeated = isMany && cells.width <= width && cells.height <= height;
  const rows = isRepeated ? blank(__clipCells(cells, width, height).rows).map((row) => row.map(copyOf)) : blank(cells.rows);
  return putCells(rows)(state, tr) ? tr : undefined;
}

function editing(editor: Editor, base: Plugin): Plugin {
  const { props, appendTransaction } = base.spec;
  const isCells = (state: EditorState) => state.selection instanceof CellSelection;
  return new Plugin({
    ...base.spec,
    props: {
      ...props,
      decorations: outline,
      handleKeyDown(view, event) {
        if (isCells(view.state) && !event.isComposing) {
          if (/^(Backspace|Delete)$/.test(event.key)) return (apply(editor, clearCells()), true);
          // A word that is about to be composed needs a place for its letters, and so does a new line.
          const into = /^(Enter|Escape|Process)$/.test(event.key) && intoFirst(view.state);
          if (into) {
            view.dispatch(view.state.tr.setSelection(event.key === "Process" ? into : Selection.near(into.$to, -1)));
            return event.key !== "Process";
          }
        }
        // At the edge of the table there is nothing further to select; the web view would drop what is selected.
        return (props!.handleKeyDown!.call(this, view, event) ?? false) || (event.shiftKey && /^Arrow/.test(event.key) && isCells(view.state));
      },
      handleTextInput(view, _, __, text) {
        const first = intoFirst(view.state);
        if (!first) return false;
        const { tr } = view.state;
        view.dispatch(tr.setSelection(first).deleteSelection().insertText(text).scrollIntoView());
        return true;
      },
      handlePaste(view, event, slice) {
        if (isInTable(view.state) && __pastedCells(slice)) prepare(view, nameColumns);
        const tr = paste(view.state, slice);
        if (tr) view.dispatch(tr.scrollIntoView());
        return !!tr || (isCells(view.state) && pasteText(view, event, slice));
      },
      clipboardTextSerializer: (slice, view) => (slice.content.firstChild?.type.name.startsWith("table") && asText(view.state)) || "",
    },
    appendTransaction(transactions, old, state) {
      const isRemote = transactions.some((item) => item.docChanged && isChangeOrigin(item));
      const isTyped = !isRemote && transactions.every((item) => item.steps.every((step, index) => isTyping(step, item.docs[index])));
      const isBroken = !isTyped && tablesIn(transactions, state.doc).some(({ table }) => isRagged(table));
      // Without `old` it only looks at the selection: widths that differ between rows are no fault here.
      const tr = (isRemote || isBroken ? settle(transactions, state) : undefined) ?? appendTransaction!.call(this, transactions, isBroken ? old : state, state) ?? undefined;
      if (tr && isRemote) isRepaired.add((ySyncPluginKey.getState(state) as { binding: object }).binding);
      const selection = wholeSelection((tr ?? state).selection, (tr ?? state).doc);
      return selection ? (tr ?? state.tr).setSelection(selection) : tr;
    },
  });
}

/** In a list in a cell Tab moves the item first (EDITOR §5.2); only when it can go no further does it change the cell. */
function shiftItem(editor: Editor, isIn: boolean): boolean {
  const { $from } = editor.state.selection;
  for (let depth = $from.depth; depth > 1; depth--) {
    const { name } = $from.node(depth).type;
    if (/^table/.test(name)) return false;
    if (!/^(list|task)Item$/.test(name)) continue;
    if (isIn) return editor.commands.sinkListItem(name);
    return /^(list|task)Item$/.test($from.node(depth - 2).type.name) && editor.commands.liftListItem(name);
  }
  return false;
}

/**
 * A repair is on the screen first and goes into the shared document with the next thing that happens here. The binding pairs cells by their
 * place when a row has few left, and would then write the words of one cell into the one that was dropped; two devices doing so doubled
 * them. So the dropped ones go first, and by themselves.
 */
const Repairs = Extension.create({
  name: "tableRepairs",
  priority: 1_500, // before the binding (1,000)
  addProseMirrorPlugins: () => [
    new Plugin({
      view: () => ({
        update({ state }) {
          const { binding, doc, type } = ySyncPluginKey.getState(state) as { binding: { mapping: Map<unknown, unknown>; mux: (run: () => void) => void }; doc: Y.Doc; type: Y.XmlFragment };
          if (!isRepaired.has(binding)) return;
          // Not while the other device's change is still coming in: then this does nothing, and the next time does it.
          binding.mux(() => {
            isRepaired.delete(binding);
            doc.transact((transaction) => {
              transaction.meta.set("addToHistory", false);
              for (const row of [...type.createTreeWalker((node) => node instanceof Y.XmlElement && node.nodeName === "tableRow")] as Y.XmlElement[]) {
                for (let index = row.length - 1; index >= 0; index--) {
                  const cell = binding.mapping.get(row.get(index));
                  if (cell && dropped.has(cell as Node)) row.delete(index);
                }
              }
            }, ySyncPluginKey);
          });
        },
      }),
    }),
  ],
});
/** The bindings of editors whose screen is ahead of their document by a repair. */
const isRepaired = new WeakSet<object>();

export const NoteTable = Table.extend({
  addExtensions: () => [Repairs],
  addNodeView: () => ({ node }) => new TableView(node),
  addKeyboardShortcuts() {
    return {
      Tab: () => isInTable(this.editor.state) && (shiftItem(this.editor, true) || this.editor.commands.goToNextCell() || apply(this.editor, appendRow)),
      "Shift-Tab": () => isInTable(this.editor.state) && (shiftItem(this.editor, false) || this.editor.commands.goToPreviousCell() || true),
    };
  },
  addProseMirrorPlugins() {
    return this.parent!().map((plugin) => (plugin.spec.key === tableEditingKey ? editing(this.editor, plugin) : plugin));
  },
}).configure({ resizable: false });

/** What draws the table at `pos`. */
export const drawnBy = (view: EditorView, pos: number) => drawn.get(view.nodeDOM(pos) as globalThis.Node);
/** Of every column, as it is on the screen now. */
export function columnWidths(view: EditorView, pos: number): number[] {
  const table = view.state.doc.nodeAt(pos);
  if (table?.type.name !== "table") return [];
  const widths = Array.from({ length: TableMap.get(table).width }, () => 0);
  let offset = pos + 2;
  const merged: { left: number; right: number; width: number }[] = [];
  const cells = placed(table);
  for (const [index, { cell, left, right }] of cells.entries()) {
    if (!widths.slice(left, right).every(Boolean)) {
      const width = (view.nodeDOM(offset) as HTMLElement | null)?.offsetWidth ?? 0;
      if (right - left === 1) widths[left] = width;
      else merged.push({ left, right, width });
      if (widths.every(Boolean)) break;
    }
    offset += cell.nodeSize + 2 * ((cells[index + 1]?.top ?? 0) - cells[index].top);
  }
  // A column that no cell has for itself shares the rest of a merged one.
  for (const { left, right, width } of merged) {
    const open = widths.slice(left, right).filter((width) => !width).length;
    const rest = width - widths.slice(left, right).reduce((sum, width) => sum + width, 0);
    for (let at = left; at < right; at++) widths[at] ||= Math.max(NARROWEST, Math.round(rest / open));
  }
  // Rounded one by one they can be a little more than the table, which would then get a scroll bar.
  const more = widths.reduce((sum, width) => sum + width, 0) + 2 - Math.floor(drawnBy(view, pos)?.table.getBoundingClientRect().width ?? 0);
  if (more > 0 && more <= widths.length) widths[widths.indexOf(Math.max(...widths))] -= more;
  return widths;
}
