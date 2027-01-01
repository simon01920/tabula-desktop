// A table as a grid. Every command reads it, changes the list of its cells, and writes the rows that differ back in one step.
// Cells that stay are the same nodes, so only what changed goes into the shared document.
import { Fragment, type Node, type NodeType, type Schema } from "@tiptap/pm/model";
import { Selection, TextSelection, type EditorState, type Transaction } from "@tiptap/pm/state";
import { CellSelection, isInTable, selectedRect, TableMap, type Rect } from "@tiptap/pm/tables";
import { newId } from "../actions.ts";
import { isBlank, named, namesOf, placed, widthsOf, type Placed } from "./columns.ts";

type Change = (state: EditorState, tr: Transaction) => boolean;
export type Axis = "row" | "column";
/** Rows or columns from `from` up to, not with, `to`. Without one: what the selection touches. */
export type Lines = { from: number; to: number };
export const NARROWEST = 60;
export const WIDEST = 2_000;

type Sheet = {
  cells: Placed[];
  /** One for each row; its attributes count. */
  rows: readonly Node[];
  /** In pixels; 0: nobody has set one. */
  widths: number[];
  keys: string[];
};
const SIDES = { row: ["top", "bottom", "left", "right"], column: ["left", "right", "top", "bottom"] } as const;

export const isHeaderCell = (cell: Node) => cell.type.name === "tableHeader";

function read(table: Node): Sheet {
  const { width } = TableMap.get(table);
  const cells = placed(table);
  return { cells, rows: table.content.content, widths: widthsOf(cells, width), keys: namesOf(cells, width) };
}
/** The table with these cells. What is unchanged stays the very same node. */
function write(table: Node, { cells, rows, widths, keys }: Sheet): Node {
  const lines: Node[][] = rows.map(() => []);
  for (const { cell, left, right, top, bottom } of [...cells].sort((a, b) => a.top - b.top || a.left - b.left)) {
    const before = cell.attrs.colwidth as number[] | null;
    // The first row holds the widths: a resized table of 5,000 cells changes eight of them.
    const own = top ? (before?.length === right - left ? before : []) : widths.slice(left, right);
    const colwidth = own.some(Boolean) ? own : null;
    // Asked of every cell of the table, so nothing is made for those that stay.
    const isSame = cell.attrs.column === keys[left] && cell.attrs.colspan === right - left && cell.attrs.rowspan === bottom - top && (colwidth ? before?.length === own.length && own.every((width, index) => width === before[index]) : !before);
    lines[top].push(isSame ? cell : cell.type.create({ ...cell.attrs, colspan: right - left, rowspan: bottom - top, colwidth, column: keys[left], blockId: cell.attrs.blockId ?? newId() }, cell.content));
  }
  return table.copy(
    Fragment.from(rows.map((row, index) => {
      const line = lines[index];
      return row.childCount === line.length && line.every((cell, at) => cell === row.child(at)) ? row : row.copy(Fragment.from(line));
    })),
  );
}
const newRow = (schema: Schema) => schema.nodes.tableRow.create({ blockId: newId() });
const newCell = (type: NodeType, background: string | null = null) => type.create({ blockId: newId(), background }, type.schema.nodes.paragraph.create({ blockId: newId() }));

export type Place = { table: Node; /** Before its first row. */ start: number; rect: Rect };
export function placeOf(state: Pick<EditorState, "selection" | "doc">): Place | undefined {
  if (!isInTable(state as EditorState)) return;
  const { table, tableStart, top, left, right, bottom } = selectedRect(state as EditorState);
  return { table, start: tableStart, rect: { top, left, right, bottom } };
}
/** Grown until no merged cell is only partly in it. */
export function whole({ map, width, height }: TableMap, rect: Rect): Rect {
  const at = (row: number, column: number) => map[row * width + column];
  let { top, left, right, bottom } = rect;
  for (let isDone = false; !isDone; ) {
    isDone = true;
    for (let row = top; row < bottom; row++) {
      while (left > 0 && at(row, left) === at(row, left - 1)) [left, isDone] = [left - 1, false];
      while (right < width && at(row, right - 1) === at(row, right)) [right, isDone] = [right + 1, false];
    }
    for (let column = left; column < right; column++) {
      while (top > 0 && at(top, column) === at(top - 1, column)) [top, isDone] = [top - 1, false];
      while (bottom < height && at(bottom - 1, column) === at(bottom, column)) [bottom, isDone] = [bottom + 1, false];
    }
  }
  return { top, left, right, bottom };
}

/** Only the rows that differ are replaced: another device's change in the others has nothing to meet. */
function put(tr: Transaction, { table, start }: Place, next: Node) {
  const [old, now] = [table.content.content, next.content.content];
  let [first, last] = [0, 0];
  while (first < old.length && first < now.length && old[first] === now[first]) first++;
  while (last < old.length - first && last < now.length - first && old[old.length - 1 - last] === now[now.length - 1 - last]) last++;
  const size = (rows: readonly Node[]) => rows.reduce((all, row) => all + row.nodeSize, 0);
  if (first < old.length || first < now.length) tr.replaceWith(start + size(old.slice(0, first)), start + table.content.size - size(old.slice(old.length - last)), now.slice(first, now.length - last));
}
/** The caret at the end of the cell there, or the cells from there to `end` selected. */
function select(tr: Transaction, start: number, row: number, column: number, end?: [number, number]) {
  const map = TableMap.get(tr.doc.nodeAt(start - 1)!);
  const at = (row: number, column: number) => start + map.map[Math.min(row, map.height - 1) * map.width + Math.min(column, map.width - 1)];
  const from = at(row, column);
  if (end) tr.setSelection(CellSelection.create(tr.doc, from, at(...end)));
  else tr.setSelection(Selection.near(tr.doc.resolve(from + tr.doc.nodeAt(from)!.nodeSize - 1), -1));
  tr.scrollIntoView();
}
/** Gives the columns names where cells came without. In a step before the command: a row whose cells all changed could not be told from its neighbour. */
export const nameColumns: Change = (state, tr) => {
  const place = placeOf(state);
  const next = place && named(place.table);
  if (!next) return false;
  const kept = state.selection.getBookmark();
  put(tr, place, next);
  tr.setSelection(kept.resolve(tr.doc));
  return true;
};
/** A command: changes the sheet, and says where the caret goes. `true`: no cell has moved, so it stays. */
const change = (run: (sheet: Sheet, place: Place, schema: Schema) => { row: number; column: number; end?: [number, number] } | true | undefined): Change & { before: Change } => Object.assign(does(run), { before: nameColumns });
const does = (run: Parameters<typeof change>[0]): Change => (state, tr) => {
  const place = placeOf(state);
  if (!place) return false;
  const sheet = read(place.table);
  const to = run(sheet, place, state.schema);
  if (!to) return false;
  if (!sheet.cells.length || !sheet.rows.length) return removeTable(state, tr);
  const kept = state.selection.getBookmark();
  put(tr, place, write(place.table, sheet));
  if (to === true) tr.setSelection(kept.resolve(tr.doc));
  else select(tr, place.start, to.row, to.column, to.end);
  return true;
};
const linesOf = (axis: Axis, rect: Rect): Lines => ({ from: rect[SIDES[axis][0]], to: rect[SIDES[axis][1]] });

/** Whether the first row or column holds headers. The corner belongs to both. */
function hasHeader(cells: Placed[], axis: Axis): boolean {
  const [start, , cross] = SIDES[axis];
  const line = cells.filter((cell) => !cell[start]);
  const rest = line.filter((cell) => cell[cross]);
  return (rest.length ? rest : line).every(({ cell }) => isHeaderCell(cell));
}
export const isHeaderOn = (table: Node, axis: Axis) => hasHeader(placed(table), axis);

/** Empty lines of cells at `at`. A merged cell across that line grows; a header row or column goes on. */
function addLines(sheet: Sheet, axis: Axis, at: number, count: number, schema: Schema, width = 0) {
  const [start, end, crossStart, crossEnd] = SIDES[axis];
  const goesOn = hasHeader(sheet.cells, axis === "row" ? "column" : "row");
  const { tableHeader, tableCell } = schema.nodes;
  const length = axis === "row" ? sheet.keys.length : sheet.rows.length;
  const covered = new Set<number>();
  sheet.cells = sheet.cells.map((cell) => {
    if (cell[start] >= at) return { ...cell, [start]: cell[start] + count, [end]: cell[end] + count };
    if (cell[end] <= at) return cell;
    for (let index = cell[crossStart]; index < cell[crossEnd]; index++) covered.add(index);
    return { ...cell, [end]: cell[end] + count };
  });
  const added = Array.from({ length: count });
  if (axis === "row") sheet.rows = sheet.rows.toSpliced(at, 0, ...added.map(() => newRow(schema)));
  else {
    sheet.keys.splice(at, 0, ...added.map(newId));
    sheet.widths.splice(at, 0, ...added.map(() => width));
  }
  for (let line = at; line < at + count; line++) {
    for (let cross = 0; cross < length; cross++) {
      if (covered.has(cross)) continue;
      const [top, left] = axis === "row" ? [line, cross] : [cross, line];
      sheet.cells.push({ cell: newCell(goesOn && !cross ? tableHeader : tableCell), top, left, bottom: top + 1, right: left + 1 });
    }
  }
}
function dropLines(sheet: Sheet, axis: Axis, { from, to }: Lines) {
  const [start, end] = SIDES[axis];
  const after = (line: number) => (line <= from ? line : Math.max(line, to) - (to - from));
  sheet.cells = sheet.cells.map((cell) => ({ ...cell, [start]: after(cell[start]), [end]: after(cell[end]) })).filter((cell) => cell[start] < cell[end]);
  if (axis === "row") sheet.rows = sheet.rows.toSpliced(from, to - from);
  else for (const list of [sheet.keys, sheet.widths]) list.splice(from, to - from);
}

/** As many as are selected (EDITOR §5.3). */
export const insertLines = (axis: Axis, side: "before" | "after", lines?: Lines) =>
  change((sheet, { rect }, schema) => {
    const { from, to } = lines ?? linesOf(axis, rect);
    const at = side === "before" ? from : to;
    // Where every column has its width the new one takes its neighbour's: the others keep theirs, and the table grows.
    addLines(sheet, axis, at, to - from, schema, axis === "column" && sheet.widths.every(Boolean) ? sheet.widths[side === "before" ? from : to - 1] : 0);
    return axis === "row" ? { row: at, column: rect.left } : { row: rect.top, column: at };
  });
/** Tab in the last cell. */
export const appendRow = change((sheet, _, schema) => {
  const row = sheet.rows.length;
  addLines(sheet, "row", row, 1, schema);
  return { row, column: 0 };
});
/** Every row or column that is touched; merged cells across it shrink and keep what is in them. The last one takes the table along. */
export const deleteLines = (axis: Axis, lines?: Lines) =>
  change((sheet, { rect }) => {
    const range = lines ?? linesOf(axis, rect);
    dropLines(sheet, axis, range);
    return axis === "row" ? { row: range.from, column: rect.left } : { row: rect.top, column: range.from };
  });
/** Whether a merged cell reaches out of these rows or columns. */
export const isCrossed = (table: Node, axis: Axis, { from, to }: Lines) => {
  const [start, end] = SIDES[axis];
  return placed(table).some((cell) => cell[start] < to && cell[end] > from && (cell[start] < from || cell[end] > to));
};
export const duplicateLines = (axis: Axis, lines?: Lines) =>
  change((sheet, { rect, table }, schema) => {
    const range = lines ?? linesOf(axis, rect);
    if (isCrossed(table, axis, range)) return;
    const [start, end] = SIDES[axis];
    const count = range.to - range.from;
    const copies = sheet.cells.filter((cell) => cell[start] >= range.from && cell[end] <= range.to);
    const widths = sheet.widths.slice(range.from, range.to);
    addLines(sheet, axis, range.to, count, schema);
    if (axis === "column") sheet.widths.splice(range.to, count, ...widths);
    sheet.cells = sheet.cells.filter((cell) => cell[start] < range.to || cell[start] >= range.to + count);
    for (const { cell, ...at } of copies) sheet.cells.push({ ...at, [start]: at[start] + count, [end]: at[end] + count, cell: copyOf(cell) } as Placed);
    return axis === "row" ? { row: range.to, column: rect.left } : { row: rect.top, column: range.to };
  });
/** With IDs of its own. */
export function copyOf(node: Node): Node {
  if (!node.isBlock) return node;
  return node.type.create("blockId" in node.attrs ? { ...node.attrs, blockId: newId() } : node.attrs, Fragment.from(node.content.content.map(copyOf)), node.marks);
}

export const isWithin = (cell: Rect, area: Rect) => cell.top >= area.top && cell.left >= area.left && cell.right <= area.right && cell.bottom <= area.bottom;
const meets = (cell: Rect, area: Rect) => cell.top < area.bottom && cell.bottom > area.top && cell.left < area.right && cell.right > area.left;

/** Everything goes into the first cell in reading order; only empty cells leave nothing (EDITOR §5.2). */
export const mergeCells = change((sheet, { rect }) => {
  const inside = sheet.cells.filter((cell) => isWithin(cell, rect));
  const [first, ...others] = inside;
  if (!others.length) return;
  const filled = inside.filter(({ cell }) => !isBlank(cell)).flatMap(({ cell }) => cell.content.content);
  const cell = first.cell.copy(filled.length ? Fragment.from(filled) : first.cell.content);
  sheet.cells = [...sheet.cells.filter((item) => !inside.includes(item)), { ...rect, cell }];
  return { row: rect.top, column: rect.left };
});
/** Into the cells of the grid. Its text stays in the first. */
function divide(sheet: Sheet, item: Placed, isKept: (at: Rect) => boolean = () => true) {
  const rest: Placed[] = [];
  for (let top = item.top; top < item.bottom; top++) {
    for (let left = item.left; left < item.right; left++) {
      const at = { top, left, bottom: top + 1, right: left + 1 };
      const { cell } = item;
      if (isKept(at)) rest.push({ ...at, cell: top === item.top && left === item.left ? cell : newCell(cell.type, cell.attrs.background) });
    }
  }
  sheet.cells = [...sheet.cells.filter((other) => other !== item), ...rest];
}
export const splitCells = change((sheet, { rect }) => {
  const merged = sheet.cells.filter((cell) => isWithin(cell, rect) && (cell.right - cell.left > 1 || cell.bottom - cell.top > 1));
  if (!merged.length) return;
  for (const item of merged) divide(sheet, item);
  return { row: rect.top, column: rect.left };
});

/** The first row or column: headers or not. */
export const toggleHeader = (axis: Axis) =>
  change((sheet, _, { nodes }) => {
    const isOn = { row: hasHeader(sheet.cells, "row"), column: hasHeader(sheet.cells, "column") };
    // In a table of one row or column the corner says nothing about the other kind.
    if (axis === "row" ? sheet.rows.length === 1 : sheet.keys.length === 1) isOn[axis === "row" ? "column" : "row"] = false;
    isOn[axis] = !isOn[axis];
    const [start] = SIDES[axis];
    sheet.cells = sheet.cells.map((item) => {
      if (item[start]) return item;
      const type = (isOn.row && !item.top) || (isOn.column && !item.left) ? nodes.tableHeader : nodes.tableCell;
      return type === item.cell.type ? item : { ...item, cell: type.create(item.cell.attrs, item.cell.content) };
    });
    return true;
  });
/** A colour of the palette by name; without one it goes. */
export const paintCells = (background: string | null, area?: Partial<Rect>) =>
  change((sheet, { rect }) => {
    const all = { ...rect, ...area };
    sheet.cells = sheet.cells.map((item) => (meets(item, all) ? { ...item, cell: item.cell.type.create({ ...item.cell.attrs, background }, item.cell.content) } : item));
    return true;
  });
export const setWidths = (widths: readonly number[]) =>
  change((sheet) => {
    sheet.widths = sheet.widths.map((old, index) => (widths[index] ? Math.round(Math.min(WIDEST, Math.max(NARROWEST, widths[index]))) : old));
    return true;
  });

/** What is in the cells goes; the cells stay (EDITOR §5.2). A single line is emptied and not replaced: what another device types there stays. */
export const clearCells = (area?: Partial<Rect>): Change => (state, tr) => {
  const place = placeOf(state);
  if (!place) return false;
  const all = { ...place.rect, ...area };
  const map = TableMap.get(place.table);
  const mapFrom = tr.mapping.maps.length;
  for (const pos of map.cellsInRect(all)) {
    const cell = place.table.nodeAt(pos)!;
    const from = tr.mapping.slice(mapFrom).map(place.start + pos + 1);
    const only = cell.childCount === 1 && cell.firstChild!.type.name === "paragraph";
    if (only && cell.firstChild!.content.size) tr.delete(from + 1, from + 1 + cell.firstChild!.content.size);
    else if (!only) tr.replaceWith(from, from + cell.content.size, state.schema.nodes.paragraph.create({ blockId: newId() }));
  }
  select(tr, place.start, all.top, all.left, [all.bottom - 1, all.right - 1]);
  return true;
};
export const removeTable: Change = (state, tr) => {
  const place = placeOf(state);
  if (!place) return false;
  const [from, to] = [place.start - 1, place.start + place.table.nodeSize - 1];
  // A place that must not be empty gets an empty line.
  if (state.doc.resolve(from).parent.childCount === 1) tr.replaceWith(from, to, state.schema.nodes.paragraph.create({ blockId: newId() }));
  else tr.delete(from, to);
  tr.setSelection(Selection.near(tr.doc.resolve(Math.min(from, tr.doc.content.size)))).scrollIntoView();
  return true;
};
/** A whole row or column, or with neither the whole table. */
export const selectLines = (axis?: Axis, lines?: Lines): Change => (state, tr) => {
  const place = placeOf(state);
  if (!place) return false;
  const { width, height } = TableMap.get(place.table);
  const { from, to } = axis ? (lines ?? linesOf(axis, place.rect)) : { from: 0, to: height };
  if (axis === "column") select(tr, place.start, 0, from, [height - 1, to - 1]);
  else select(tr, place.start, from, 0, [to - 1, width - 1]);
  return true;
};

/** Puts cells in from the first selected one on. The table grows as it must; a merged cell that reaches in from outside is split first. */
export const putCells = (rows: readonly (readonly Node[])[]): Change =>
  change((sheet, { rect }, schema) => {
    const taken = new Set<string>();
    const added: Placed[] = [];
    let [bottom, right] = [rect.top + rows.length, rect.left + 1];
    rows.forEach((row, index) => {
      const top = rect.top + index;
      let left = rect.left;
      for (const cell of row) {
        while (taken.has(`${top} ${left}`)) left++;
        const at = { top, left, bottom: top + cell.attrs.rowspan, right: left + cell.attrs.colspan };
        for (let row = at.top; row < at.bottom; row++) for (let column = at.left; column < at.right; column++) taken.add(`${row} ${column}`);
        added.push({ ...at, cell });
        [bottom, right, left] = [Math.max(bottom, at.bottom), Math.max(right, at.right), at.right];
      }
    });
    if (bottom > sheet.rows.length) addLines(sheet, "row", sheet.rows.length, bottom - sheet.rows.length, schema);
    if (right > sheet.keys.length) addLines(sheet, "column", sheet.keys.length, right - sheet.keys.length, schema);
    const isFree = (at: Rect) => !taken.has(`${at.top} ${at.left}`);
    const headers = new Map<string, NodeType>();
    for (const item of sheet.cells.filter((cell) => meets(cell, { top: rect.top, left: rect.left, bottom, right }))) {
      headers.set(`${item.top} ${item.left}`, item.cell.type);
      divide(sheet, item, isFree);
    }
    // A cell takes the look of its place: headers stay in the header row, and come from there as ordinary cells.
    for (const { cell, ...at } of added) sheet.cells.push({ ...at, cell: (headers.get(`${at.top} ${at.left}`) ?? schema.nodes.tableCell).create({ ...cell.attrs, colwidth: null }, cell.content) });
    return { row: rect.top, column: rect.left, end: [bottom - 1, right - 1] };
  });
/** The selected cells, for other programs: a tab between two, a line for each row. */
export function asText({ selection }: EditorState): string | undefined {
  if (!(selection instanceof CellSelection)) return;
  const lines = new Map<number, string[]>();
  selection.forEachCell((cell, pos) => {
    const row = selection.$anchorCell.doc.resolve(pos).index(-1);
    lines.set(row, [...(lines.get(row) ?? []), cell.textBetween(0, cell.content.size, " ", " ").replace(/\s+/g, " ")]);
  });
  return [...lines.values()].map((line) => line.join("\t")).join("\n");
}
/** Typing on selected cells is about the first one: its text is selected. */
export function intoFirst({ selection, doc }: EditorState): TextSelection | undefined {
  if (!(selection instanceof CellSelection)) return;
  const pos = Math.min(selection.$anchorCell.pos, selection.$headCell.pos);
  const range = TextSelection.between(doc.resolve(pos + 1), doc.resolve(pos + doc.nodeAt(pos)!.nodeSize - 1));
  return range instanceof TextSelection ? range : undefined;
}
/** Text keys: why the two commands do nothing now. */
export const whyNotMerge = ({ selection }: EditorState) => (selection.ranges.length > 1 ? undefined : "editor.table.why.merge");
export function whyNotSplit(state: EditorState): string | undefined {
  const place = placeOf(state);
  return place && placed(place.table).some((cell) => isWithin(cell, place.rect) && (cell.right - cell.left > 1 || cell.bottom - cell.top > 1)) ? undefined : "editor.table.why.split";
}
