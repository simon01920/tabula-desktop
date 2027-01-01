// Which column a cell belongs to, and what a merge of two devices left of it.
//
// A row is a list of cells, so a row made here and a column made there meet in a row that is one cell short. Which one is missing says the
// attribute `column`: the same in all cells of a column. Without it a cell's place counts. (EDITOR_SCHEMA §2, EDITOR §5.5)
import { Fragment, Node as PMNode, type Attrs, type Node } from "@tiptap/pm/model";
import { TableMap, type Rect } from "@tiptap/pm/tables";
import { newId } from "../actions.ts";

export const columnKey = (cell: Node): string | undefined => (cell.attrs.column as string | null) ?? undefined;
/** Which cell a changed one was. */
const origins = new WeakMap<Node, Node>();
function changed(cell: Node, attrs: Attrs, content = cell.content): Node {
  const next = cell.type.create({ ...cell.attrs, ...attrs }, content);
  origins.set(next, origins.get(cell) ?? cell);
  return next;
}
const inColumn = (cell: Node, column: string) => changed(cell, { column });

export type Placed = Rect & { cell: Node };
/** Every cell with its place, row by row. */
export function placed(table: Node): Placed[] {
  const { map, width } = TableMap.get(table);
  const all: Placed[] = [];
  table.forEach((row, offset, top) => {
    let left = 0;
    row.forEach((cell, inRow) => {
      while (map[top * width + left] !== offset + 1 + inRow && left < width) left++;
      all.push({ cell, top, left, right: left + cell.attrs.colspan, bottom: top + cell.attrs.rowspan });
      left += cell.attrs.colspan;
    });
  });
  return all;
}
/** A new table: each column gets a name. Merged cells have that of their first column. */
export function withColumns(table: Node): Node {
  const keys = Array.from({ length: TableMap.get(table).width }, newId);
  const cells = placed(table);
  let at = 0;
  return eachCell(table, (cell) => inColumn(cell, keys[cells[at++].left] ?? newId()));
}
/**
 * The names of the columns. One that has none gets the ID of its first cell: two devices that need a name for it at once choose the same.
 */
export function namesOf(cells: readonly Placed[], width: number): string[] {
  const names: string[] = [];
  const found = votes(cells, width);
  for (const [column, name] of found.entries()) {
    const own = name ?? (cells.find(({ cell, left }) => left === column && cell.attrs.blockId)?.cell.attrs.blockId as string | undefined);
    names.push(own && !names.includes(own) && (own === name || !found.includes(own)) ? own : newId());
  }
  return names;
}
/**
 * What `named` gave, by the cell's ID. When two devices named the same cells, undo of a deletion brings them back without the name: Yjs takes
 * the other device's equal value for a conflict.
 */
const given = new Map<string, string>();
/** The same table, every cell with the name of its column. Undefined: they have them. */
export function named(table: Node): Node | undefined {
  const cells = placed(table);
  if (cells.every(({ cell }) => cell.attrs.column)) return;
  const names = namesOf(cells, TableMap.get(table).width);
  let at = 0;
  return eachCell(table, (cell) => {
    const { left } = cells[at++];
    if (cell.attrs.column || !names[left]) return cell;
    if (cell.attrs.blockId) given.set(cell.attrs.blockId, names[left]);
    return inColumn(cell, names[left]);
  });
}

/** Nothing in it but empty lines. */
export const isBlank = (cell: Node) => cell.content.content.every((node) => node.type.name === "paragraph" && !node.content.size);
const spans = ({ attrs }: Node) => attrs.colspan > 1 || attrs.rowspan > 1;

type Named = { cell: Node; key: string };
/** In front of the key of a column that has no name. */
const NAMELESS = "?";
/** Whether everything in `less` is in `more`, in its order: then `more` is the same words with something added. */
function holds(more: string, less: string): boolean {
  let at = 0;
  for (const letter of more) if (letter === less[at]) at++;
  return at === less.length;
}
/**
 * Two copies of one block: a cell that is written again (a header switched, cells merged) brings its blocks along, and both devices did it.
 * The one with more words stays. Where each has words that the other has not, the first stays, and lost-text recovery offers the others.
 */
function once(table: Node): Node {
  const blocks = new Map<string, Node[]>();
  for (const { cell } of placed(table)) for (const block of cell.content.content) if (block.attrs.blockId) blocks.set(block.attrs.blockId, [...(blocks.get(block.attrs.blockId) ?? []), block]);
  const kept = new Map<string, Node>();
  for (const [id, copies] of blocks) if (copies.length > 1) kept.set(id, copies.reduce((best, block) => (block.textContent.length > best.textContent.length && holds(block.textContent, best.textContent) ? block : best)));
  if (!kept.size) return table;
  const seen = new Set<string>();
  return eachCell(table, (cell) => {
    const own = cell.content.content.filter((block) => {
      const id = block.attrs.blockId as string;
      if (!kept.has(id)) return true;
      if (seen.has(id) || !kept.get(id)!.eq(block)) return false;
      return !!seen.add(id);
    });
    return own.length === cell.childCount ? cell : changed(cell, {}, Fragment.from(own));
  });
}
/** What two devices put in one place. Nothing that somebody wrote may go. */
function together(cells: Node[]): Node {
  const filled = cells.filter((cell, index) => !isBlank(cell) && !cells.slice(0, index).some((other) => other.content.eq(cell.content)));
  const [first, ...others] = filled;
  return others.length ? changed(first, {}, others.reduce((content, cell) => content.append(cell.content), first.content)) : (first ?? cells[0]);
}
/** The key that most cells of a column have. */
export function votes(cells: readonly Placed[], width: number): (string | undefined)[] {
  const all = Array.from({ length: width }, () => new Map<string, number>());
  for (const { cell, left } of cells) {
    const key = columnKey(cell);
    if (key) all[left].set(key, (all[left].get(key) ?? 0) + 1);
  }
  return all.map((votes) => [...votes].sort((a, b) => b[1] - a[1])[0]?.[0]);
}
/** Every row is full, and yet a cell stands in the column of others: merged here, a column added there. */
function isMixed(table: Node): boolean {
  const cells = placed(table);
  const keys = votes(cells, TableMap.get(table).width);
  const own = keys.filter(Boolean);
  return new Set(own).size < own.length || cells.some(({ cell, left }) => columnKey(cell) && columnKey(cell) !== keys[left] && keys.includes(columnKey(cell)));
}
/**
 * The same cells, each in its column, and empty ones where a row has none. A merged cell covers what was merged into it, as far as no
 * other cell with something in it stands there now. The result depends on nothing but the table, so two devices arrive at the same, and
 * both writing it down does no harm: the second copy is recognised by its column. Undefined: nothing to do, or the cells do not say enough;
 * then `fixTables` evens the rows out at their ends.
 */
export function repaired(table: Node): Node | undefined {
  const isPlain = !table.content.content.some((row) => row.content.content.some(spans));
  const clean = once(table);
  const next = (isPlain || isRagged(clean) || isMixed(clean) ? inOrder(clean, isPlain) : undefined) ?? clean;
  const out = isRagged(next) ? eachCell(next, ({ attrs }) => (attrs.colwidth && attrs.colwidth.length !== attrs.colspan ? { colwidth: null } : undefined)) : evened(next);
  if (out === table) return;
  table.forEach((row, _, top) => {
    const before = row.content.content;
    if (out.child(top) === row) return;
    const kept = inTurn(out.child(top).content.content.map((cell) => before.indexOf(origins.get(cell) ?? cell)).filter((index) => index >= 0));
    before.forEach((cell, index) => void (kept.has(index) || dropped.add(cell)));
  });
  return out;
}
/** As many of these numbers as possible that already stand in ascending order. */
function inTurn(numbers: number[]): Set<number> {
  const best: number[][] = [];
  for (const [at, number] of numbers.entries()) best.push([...numbers.slice(0, at).reduce<number[]>((longest, other, index) => (other < number && best[index].length > longest.length ? best[index] : longest), []), number]);
  return new Set(best.reduce((longest, row) => (row.length > longest.length ? row : longest), []));
}
/** Cells that a repair left out or put elsewhere in their row: the shared document has to lose just these, see `Repairs`. */
export const dropped = new WeakSet<Node>();
export const isRagged = (table: Node) => !!TableMap.get(table).problems?.some(({ type }) => type !== "colwidth mismatch");
/** What is not changed stays the same node. */
function eachCell(table: Node, run: (cell: Node, row: number, index: number) => Node | Attrs | undefined): Node {
  const rows = table.content.content.map((row, top) => {
    const cells = row.content.content.map((cell, index) => {
      const next = run(cell, top, index) ?? cell;
      return next instanceof PMNode ? next : changed(cell, next);
    });
    return cells.every((cell, index) => cell === row.child(index)) ? row : row.copy(Fragment.from(cells));
  });
  return rows.every((row, index) => row === table.child(index)) ? table : table.copy(Fragment.from(rows));
}
/** The widths stand in the first row; the others may have some from before. One that no longer fits its cell would make `fixTables` fail. */
function evened(table: Node): Node {
  const cells = placed(table);
  const widths = widthsOf(cells, TableMap.get(table).width);
  let at = 0;
  return eachCell(table, ({ attrs: { colwidth, colspan } }) => {
    const { top, left, right } = cells[at++];
    const own = top ? (colwidth?.length === colspan ? colwidth : []) : widths.slice(left, right);
    if (JSON.stringify(own.some(Boolean) ? own : null) !== JSON.stringify(colwidth ?? null)) return { colwidth: own.some(Boolean) ? own : null };
  });
}
/** In pixels; 0: nobody has set one. */
export function widthsOf(cells: readonly Placed[], width: number): number[] {
  const widths = Array.from({ length: width }, () => 0);
  for (const { cell, left } of cells) if (cell.attrs.colwidth?.length === cell.attrs.colspan) cell.attrs.colwidth.forEach((width: number, index: number) => (widths[left + index] ||= width));
  return widths;
}

function inOrder(table: Node, isPlain: boolean): Node | undefined {
  if (table.childCount < 2) return;
  const rows = table.content.content.map((row) => row.content.content.map((cell): Named => ({ cell, key: columnKey(cell) ?? given.get(cell.attrs.blockId) ?? "" })));
  const count = new Map<string, number>();
  for (const row of rows) for (const key of new Set(row.map(({ key }) => key))) count.set(key, (count.get(key) ?? 0) + 1);
  const signs = new Map<string, { row: Named[]; times: number }>();
  const filled = rows.filter((row) => row.length);
  const whole = filled.filter((row) => !row.some(({ cell }) => spans(cell)));
  for (const row of whole.length ? whole : filled) {
    const sign = row.map(({ key }) => key).join();
    signs.set(sign, { row, times: (signs.get(sign)?.times ?? 0) + 1 });
  }
  // Rows under a merged cell are short, so there the longest tells more than the most frequent.
  const [usual, ...unusual] = [...signs.values()].sort((a, b) => (isPlain ? b.times - a.times || b.row.length - a.row.length : b.row.length - a.row.length || b.times - a.times));
  if (!usual) return;
  // A row that has no column in common with any other, or cells without a name: then their place counts.
  const places = placed(table);
  usual.row.forEach((item, index) => (item.key ||= `${NAMELESS}${index}`));
  for (const row of rows) {
    const isStrange = row !== usual.row && !row.some(({ key }) => count.get(key)! > 1);
    for (const item of row) if (isStrange || !item.key) item.key = usual.row[places.find(({ cell }) => cell === item.cell)!.left]?.key ?? item.key;
  }
  // One cell that names no column, in the place of one that is missing there: it is that one.
  for (const { row } of unusual) {
    if (row.length !== usual.row.length) continue;
    const own = new Set(row.map(({ key }) => key));
    row.forEach((item, index) => {
      if (count.get(item.key) === 1 && !own.has(usual.row[index].key)) item.key = usual.row[index].key;
    });
  }
  // A column deleted here, while one row was added there: nobody wrote into it, so it goes.
  const isLeft = ({ cell, key }: Named) => isPlain && rows.length > 2 && count.get(key) === 1 && !usual.row.some((item) => item.key === key) && isBlank(cell);

  // The order of most rows; what only another row has goes behind its neighbour there.
  const order: string[] = [];
  for (const row of [usual.row, ...unusual.map(({ row }) => row), ...rows]) {
    let before = -1;
    for (const item of row) {
      if (isLeft(item)) continue;
      if (!order.includes(item.key)) order.splice(before + 1, 0, item.key);
      before = order.indexOf(item.key);
    }
  }
  const { tableHeader, tableCell } = table.type.schema.nodes;
  const isHeader = (cells: readonly Node[]) => cells.length > 0 && cells.every(({ type }) => type === tableHeader);
  const isRowOn = isHeader(rows[0].slice(1).map(({ cell }) => cell));
  const isColumnOn = isHeader(rows.slice(1).flatMap((row) => row.filter(({ key }) => key === order[0]).map(({ cell }) => cell)));
  const gap = (top: number, column: number) => ((top === 0 && isRowOn) || (column === 0 && isColumnOn) ? tableHeader : tableCell).create();

  /** By row and column. `null`: a merged cell covers it. */
  const grid = rows.map((row) => order.map((key): Node | null | undefined => {
    const cells = row.filter((item) => item.key === key).map(({ cell }) => cell);
    return cells.length ? together(cells) : undefined;
  }));
  if (!isPlain) {
    /** How far a cell reaches: over as many gaps as were merged into it, and empty cells between them. */
    const reach = (most: number, length: number, from: number, at: (index: number) => (Node | null | undefined)[]) => {
      let end = from;
      for (let [index, gaps] = [from, 1]; index < length && gaps < most; index++) {
        const there = at(index);
        if (there.some((cell) => cell === null || (cell && (spans(cell) || !isBlank(cell))))) break;
        if (there.includes(undefined)) [end, gaps] = [index + 1, gaps + 1];
      }
      return end;
    };
    for (const [top, row] of grid.entries()) {
      for (const [left, cell] of row.entries()) {
        if (!cell || !spans(cell)) continue;
        const right = reach(cell.attrs.colspan, order.length, left + 1, (column) => [row[column]]);
        const bottom = reach(cell.attrs.rowspan, rows.length, top + 1, (line) => grid[line].slice(left, right));
        for (let line = top; line < bottom; line++) grid[line].fill(null, left, right);
        const isSame = right - left === cell.attrs.colspan && bottom - top === cell.attrs.rowspan;
        row[left] = isSame ? cell : changed(cell, { colspan: right - left, rowspan: bottom - top, colwidth: null });
      }
    }
  }
  const out = grid.map((cells, top) => cells.flatMap((cell, column) => (cell === null ? [] : [{ cell: cell ?? gap(top, column), key: order[column] }])));
  const isSame = out.every((cells, top) => cells.length === table.child(top).childCount && cells.every(({ cell }, index) => cell === table.child(top).child(index)));
  if (isSame) return;
  // From now on every cell names its column, or the next merge would read the table in another way.
  return table.copy(Fragment.from(out.map((cells, top) => {
    const row = table.child(top);
    const next = cells.map(({ cell, key }) => (cell.attrs.column === key || key.startsWith(NAMELESS) ? cell : inColumn(cell, key)));
    return next.length === row.childCount && next.every((cell, index) => cell === row.child(index)) ? row : row.copy(Fragment.from(next));
  })));
}
