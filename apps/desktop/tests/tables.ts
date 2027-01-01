// Helpers for the tests of tables: an editor on a document, tables as text, and two devices that change one note apart.
import { Fragment } from "@tiptap/pm/model";
import { CellSelection, TableMap } from "@tiptap/pm/tables";
import type { Editor } from "@tiptap/core";
import { prosemirrorToYDoc } from "@tiptap/y-tiptap";
import * as Y from "yjs";

const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { createEditor } = await import("../src/lib/editor/editor.ts");
const { withIds } = await import("../src/lib/editor/actions.ts");
const { FIELD } = await import("../src/lib/editor/session.ts");
const words = { words: (key: string) => key };
export const schema = schemaOf(blocks(words));
const { doc, paragraph, table, tableCell, tableHeader, tableRow } = schema.nodes;
const line = (text: string) => paragraph.create(null, text ? schema.text(text) : null);

/** A table by its words, a header row first; "A>2" and "B^3" are merged over 2 columns or 3 rows. Blocks have their IDs. */
export const tableOf = (rows: string[]) =>
  withIds(
    Fragment.from([
      table.create(null, rows.map((row, top) =>
        tableRow.create(null, row.split("|").filter((cell) => cell !== "-").map((cell) => {
          const [, text, columns, lines] = /^(.*?)(?:>(\d))?(?:\^(\d))?$/.exec(cell.trim())!;
          return (top ? tableCell : tableHeader).create({ colspan: Number(columns ?? 1), rowspan: Number(lines ?? 1) }, line(text));
        })),
      )),
      line("end"),
    ]),
  );
export const stateOf = (content: Fragment) => Y.encodeStateAsUpdate(prosemirrorToYDoc(doc.create(null, content), FIELD));
export function edit(shared: Y.Doc, more = {}) {
  return createEditor(shared, { ...words, page: "page", ...more }, { element: document.body.appendChild(document.createElement("div")) });
}
export function open(rows: string[] | Uint8Array, more = {}) {
  const shared = new Y.Doc();
  Y.applyUpdate(shared, rows instanceof Uint8Array ? rows : stateOf(tableOf(rows)));
  return edit(shared, more);
}
export const tables = (editor: Editor) => {
  const all: { node: ReturnType<typeof table.create>; pos: number }[] = [];
  editor.state.doc.descendants((node, pos) => (node.type.name === "table" && all.push({ node, pos }), !node.isTextblock));
  return all;
};
/** As `tableOf` reads it, headers with "#". A merged cell is written once; "-" where it goes on. */
export function shape(editor: Editor, which = 0): string[] {
  const { node } = tables(editor)[which] ?? {};
  if (!node) return [];
  const map = TableMap.get(node);
  const seen = new Set<number>();
  return Array.from({ length: map.height }, (_, row) =>
    Array.from({ length: map.width }, (_, column) => {
      const pos = map.map[row * map.width + column];
      if (seen.has(pos)) return "-";
      seen.add(pos);
      const cell = node.nodeAt(pos)!;
      if (!/^table/.test(cell.type.name)) return "MISSING";
      const { colspan, rowspan } = cell.attrs;
      return `${cell.type.name === "tableHeader" ? "#" : ""}${cell.textBetween(0, cell.content.size, "/")}${colspan > 1 ? `>${colspan}` : ""}${rowspan > 1 ? `^${rowspan}` : ""}`;
    }).join("|"),
  );
}
export const problems = (editor: Editor) => tables(editor).flatMap(({ node }) => (TableMap.get(node).problems ?? []).filter(({ type }) => type !== "colwidth mismatch"));
export function cellAt(editor: Editor, text: string) {
  let found = -1;
  editor.state.doc.descendants((node, pos) => {
    if (/^table(Cell|Header)$/.test(node.type.name) && node.textContent === text && found < 0) found = pos;
    return found < 0;
  });
  if (found < 0) throw new Error(`no cell "${text}"`);
  return found;
}
/** The caret at the end of the cell with this text, or the cells from there to `to`. */
export function go(editor: Editor, text: string, to?: string) {
  const at = cellAt(editor, text);
  if (to === undefined) editor.commands.setTextSelection(at + editor.state.doc.nodeAt(at)!.nodeSize - 2);
  else editor.view.dispatch(editor.state.tr.setSelection(CellSelection.create(editor.state.doc, at, cellAt(editor, to))));
}
/** As the browser's input reaches ProseMirror. */
export function type(editor: Editor, text: string) {
  for (const key of text) {
    const { from, to } = editor.state.selection;
    if (!editor.view.someProp("handleTextInput", (handle) => handle(editor.view, from, to, key, () => editor.state.tr.insertText(key, from, to)))) editor.view.dispatch(editor.state.tr.insertText(key, from, to));
  }
}
export function press(editor: Editor, key: string, more: KeyboardEventInit = {}) {
  const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more });
  editor.view.dom.dispatchEvent(event);
  return event.defaultPrevented;
}

export type Edit = (editor: Editor) => unknown;
/**
 * Two devices change one table apart and then get each other's change. `first`: which of them has the lower number, as that decides in
 * Yjs. Then both write a letter under the table, which stores what the editor has put right, and get that too.
 */
export function apart(rows: string[], a: Edit, b: Edit, first: "a" | "b" = "a") {
  const base = stateOf(tableOf(rows));
  const device = (number: number, change: Edit) => {
    const shared = new Y.Doc({ gc: false });
    shared.clientID = number;
    Y.applyUpdate(shared, base);
    const updates = [base];
    shared.on("update", (update: Uint8Array, origin: unknown) => void (origin !== "other" && updates.push(update)));
    const editor = edit(shared);
    change(editor);
    return { shared, editor, updates };
  };
  const [one, two] = [device(first === "a" ? 1 : 2, a), device(first === "a" ? 2 : 1, b)];
  const sides = { a: [...one.updates], b: [...two.updates] };
  const meet = () => {
    const [fromOne, fromTwo] = [one, two].map(({ shared }) => Y.encodeStateAsUpdate(shared));
    Y.applyUpdate(one.shared, fromTwo, "other");
    Y.applyUpdate(two.shared, fromOne, "other");
  };
  meet();
  const met = [shape(one.editor), shape(two.editor)];
  const write = ({ editor }: typeof one) => {
    let end = -1;
    editor.state.doc.forEach((node, pos) => void (node.textContent.startsWith("end") && (end = pos + 1)));
    editor.commands.setTextSelection(end + 3);
    type(editor, ".");
  };
  write(one);
  write(two);
  meet();
  const close = () => [one, two].forEach(({ editor }) => editor.destroy());
  return { one, two, met, sides, close };
}
