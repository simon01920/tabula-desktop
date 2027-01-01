// What the editor does by itself: block IDs, keys, Markdown shortcuts, the hint on an empty line, code colours and the clipboard.
import { Extension, InputRule, type Editor } from "@tiptap/core";

declare module "@tiptap/core" {
  interface Storage {
    noteKeys: Pick<Hooks, "retask">;
  }
}
import { isChangeOrigin } from "@tiptap/extension-collaboration";
import { Fragment, Slice, type Node } from "@tiptap/pm/model";
import { AllSelection, NodeSelection, Plugin, PluginKey, TextSelection } from "@tiptap/pm/state";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";
import { apply, dropItems, fold, indentCode, isTyping, move, newId, openList, tabText, toggleKind, touched, turnInto, unitOfSelection, withIds, type Lifted } from "./actions.ts";
import { yUndoPluginKey } from "@tiptap/y-tiptap";
import { colours } from "./code.ts";
import { addressOf, embedOf } from "./embed.ts";
import { isTooMuch, pasteLarge } from "./large.ts";
import { sanitise } from "./paste.ts";
import { CALLOUTS, LONGEST, startsItem } from "./schema.ts";

/** May be empty in the schema, so that two devices emptying one cannot make the binding delete it (EDITOR_SCHEMA §2.1). */
const FILLED = new Set(["detailsContent", "cueNotes", "tableCell", "tableHeader"]);
const isHollow = (node: Node) => FILLED.has(node.type.name) && !node.childCount;

/**
 * What the student's own structural edit leaves in order: an empty line in every place that has none (a click or Tab into one too),
 * IDs for new blocks and other ones for copies, one place for each drawing. Never on opening, on a remote change or while typing: two devices would then write
 * different things (spike, defect 4).
 */
export const Order = Extension.create<Pick<Hooks, "say" | "quietly" | "restructured">>({
  name: "noteOrder",
  priority: 10_000,
  addOptions: () => ({ say: () => {}, quietly: (run) => run(), restructured: () => {} }),
  addProseMirrorPlugins() {
    const { say, quietly, restructured } = this.options;
    return [
      new Plugin({
        // tabula-notes reads 128 levels; a deeper note could only be read from then on.
        filterTransaction: (tr) => !tr.docChanged || isChangeOrigin(tr) || tr.selection.$from.depth <= 100,
        appendTransaction(transactions, _, { doc, tr, schema }) {
          const local = transactions.filter((item) => !isChangeOrigin(item) && !isChangeOrigin(item.getMeta("appendedTransaction") ?? item));
          if (local.every((item) => item.steps.every((step, index) => isTyping(step, item.docs[index])))) return null;
          queueMicrotask(restructured); // by then the shared document has it
          // Missing ones only where something changed: giving them to a whole old note at once took seconds.
          const { from, to } = touched(transactions);
          const ids = new Set<string>();
          const drawings = new Set<string>();
          const hollow: number[] = [];
          const doubled: { from: number; to: number }[] = [];
          doc.descendants((node, pos) => {
            if (!node.isBlock) return false;
            const id = node.attrs.blockId as string | null;
            if (id && !ids.has(id)) ids.add(id);
            else if (id || ("blockId" in node.attrs && pos <= to && pos + node.nodeSize >= from)) tr.setNodeAttribute(pos, "blockId", newId());
            if (isHollow(node)) hollow.push(pos + 1);
            // Two blocks would show, and later change, the same drawing (EDITOR_SCHEMA §4).
            if (node.type.name === "inkBlock") {
              if (drawings.has(node.attrs.inkId)) doubled.push({ from: pos, to: pos + node.nodeSize });
              else drawings.add(node.attrs.inkId);
            }
            return !node.isTextblock;
          });
          for (const pos of hollow) tr.insert(tr.mapping.map(pos), schema.nodes.paragraph.create({ blockId: newId() }));
          for (const range of doubled) tr.delete(tr.mapping.map(range.from), tr.mapping.map(range.to));
          if (doubled.length) say("editor.ink.copy");
          return tr.docChanged ? tr : null;
        },
        props: {
          handleClick(view, pos) {
            if (!view.editable || !isHollow(view.state.doc.resolve(pos).parent)) return false;
            const tr = view.state.tr.insert(pos, view.state.schema.nodes.paragraph.create({ blockId: newId() }));
            quietly(() => view.dispatch(tr.setSelection(TextSelection.create(tr.doc, pos + 1))));
            return true;
          },
        },
      }),
    ];
  },
});
/** Before Tab goes to a cell without a line: the caret needs one there. */
function fillNext({ state, view }: Editor, step: 1 | -1, quietly: Hooks["quietly"]) {
  const { $head } = state.selection;
  let depth = $head.depth;
  while (depth > 0 && !/^table(Cell|Header)$/.test($head.node(depth).type.name)) depth--;
  if (!depth) return;
  const cells: { node: Node; pos: number }[] = [];
  $head.node(depth - 2).descendants((node, pos) => {
    if (/^table(Cell|Header)$/.test(node.type.name)) cells.push({ node, pos: $head.start(depth - 2) + pos });
    return node.type.name === "tableRow";
  });
  const next = cells[cells.findIndex(({ pos }) => pos === $head.before(depth)) + step];
  if (next && isHollow(next.node)) quietly(() => view.dispatch(state.tr.insert(next.pos + 1, state.schema.nodes.paragraph.create({ blockId: newId() }))));
}

export type Hooks = {
  /** The page's ID: what was copied knows where it came from. */
  page: string;
  /** A line for the student: a text key. */
  say: (key: string) => void;
  /** Runs what is no edit of the student's: an empty line for the caret. */
  quietly: (run: () => void) => void;
  /** After the student's own structural edit: it is stored at once (ADR-0003). */
  restructured: () => void;
  /** The hint on the empty line with the caret. */
  hint: () => string;
  homework: () => void;
  link: () => void;
  /** Undo took out the block of a homework that was made here, or redo put it back: its task goes along. */
  retask: (task: string, isBack: boolean) => void;
  /** An address of the web goes to the system's browser. */
  open: (address: string) => void;
  /** A large paste has begun, and how much of it is done. */
  onpaste: (paste: { all: Promise<void> } | { done: number }) => void;
  /** The address of a website was pasted. */
  onaddress: () => void;
};

const isMac = () => /Mac/.test(navigator.userAgent);

/** docs/specs/SHORTCUTS.md §4; what Tiptap assigns differently is switched off in schema.ts. */
export const Keys = Extension.create<Hooks>({
  name: "noteKeys",
  priority: 1_100,
  addOptions: () => ({ page: "", say: () => {}, quietly: (run) => run(), restructured: () => {}, hint: () => "", homework: () => {}, link: () => {}, retask: () => {}, open: () => {}, onpaste: () => {}, onaddress: () => {} }),
  // For note.svelte.ts, which has the editor but not its options.
  addStorage() {
    return { retask: this.options.retask };
  },
  addKeyboardShortcuts() {
    const { editor, options } = this;
    const mac = isMac();
    const kind = (name: Parameters<typeof turnInto>[1]) => () => turnInto(editor, name);
    // A key that does nothing here must not reach the web view, which would take back what the document never saw, nor the planner
    // (SHORTCUTS §2).
    const back = (isRedo: boolean) => () => (isRedo ? editor.commands.redo() : editor.commands.undo(), true);
    const heading = (level: 1 | 2 | 3) => ({ [mac ? `Alt-Meta-${level}` : `Ctrl-Shift-${level}`]: kind(`heading${level}`) });
    return {
      ...heading(1),
      ...heading(2),
      ...heading(3),
      [mac ? "Alt-Meta-0" : "Ctrl-Shift-n"]: kind("text"),
      "Mod-Shift-7": () => toggleKind(editor, "numbers"),
      "Mod-Shift-8": () => toggleKind(editor, "bullets"),
      "Mod-Shift-9": () => toggleKind(editor, "checklist"),
      [mac ? "Ctrl-Meta-ArrowUp" : "Alt-Shift-ArrowUp"]: () => apply(editor, move(-1)) || true,
      [mac ? "Ctrl-Meta-ArrowDown" : "Alt-Shift-ArrowDown"]: () => apply(editor, move(1)) || true,
      Delete: () => apply(editor, openList),
      // On a selected website: opens it (SHORTCUTS §2).
      // In the title of an open toggle that has nothing in it: into it. Tiptap looks for its first line, finds none, and goes below.
      Enter() {
        const { state, view } = editor;
        const { $from, empty } = state.selection;
        if (state.selection instanceof NodeSelection && state.selection.node.type.name === "embedBlock") {
          const embed = embedOf(state.selection.node.attrs);
          if (embed) options.open(embed.href);
          return true;
        }
        if (!empty || $from.parent.type.name !== "detailsSummary" || !isHollow($from.node(-1).child(1)) || !(view.nodeDOM($from.after()) as HTMLElement | null)?.offsetParent) return false;
        const at = $from.after() + 1;
        const tr = state.tr.insert(at, state.schema.nodes.paragraph.create({ blockId: newId() }));
        view.dispatch(tr.setSelection(TextSelection.create(tr.doc, at + 1)).scrollIntoView());
        return true;
      },
      // Code comes before the list or table it may stand in. Then an empty cell gets its line, and the table's own Tab moves there.
      Tab: () => inCode(editor, true) || (fillNext(editor, 1, options.quietly), false),
      "Shift-Tab": () => inCode(editor, false) || (fillNext(editor, -1, options.quietly), false),
      "Mod-Shift-m": () => (options.homework(), true),
      "Mod-Shift-k": () => (options.link(), true),
      "Mod-z": back(false),
      "Mod-y": back(true),
      "Shift-Mod-z": back(true),
    };
  },
  addInputRules() {
    const { nodes } = this.editor.schema;
    return [
      new InputRule({
        find: /^>>\s$/,
        handler: ({ state, range }) => {
          if (startsItem(state.doc.resolve(range.from))) return null;
          state.tr.delete(range.from, range.to);
          fold(state, state.tr);
        },
      }),
      new InputRule({
        find: new RegExp(`^\\[!(${CALLOUTS.join("|")})\\]\\s$`),
        handler: ({ state, range, match }) => {
          const { tr } = state;
          const $from = tr.doc.resolve(range.from);
          if ($from.depth < 2 || $from.node(-1).type !== nodes.blockquote || $from.index(-1) > 0) return null;
          const quote = $from.before(-1);
          tr.delete(range.from, range.to).setNodeMarkup(quote, nodes.callout, { ...$from.node(-1).attrs, kind: match[1] });
        },
      }),
      new InputRule({
        // As Pandoc: no space inside the signs, so that "5 $ and 10 $" stays text.
        find: (text) => {
          const match = /(?:^|[^$\\\w])(\$([^\s$](?:[^$\n]*[^\s$\\])?)\$)$/.exec(text);
          return match && match[2].length <= LONGEST ? { index: match.index + match[0].length - match[1].length, text: match[1], data: { latex: match[2] } } : null;
        },
        handler: ({ state, range, match }) => {
          state.tr.replaceWith(range.from, range.to, nodes.inlineMath.create({ latex: match.data!.latex }));
        },
      }),
      new InputRule({
        find: /^\$\$\s$/,
        handler: ({ state, range }) => {
          const $from = state.tr.doc.resolve(range.from);
          if (startsItem($from) || !$from.node(-1).canReplaceWith($from.index(-1), $from.indexAfter(-1), nodes.blockMath) || range.to !== $from.end()) return null;
          const at = $from.before();
          state.tr.replaceWith(at, $from.after(), nodes.blockMath.create({ latex: "", blockId: $from.parent.attrs.blockId }));
          state.tr.setSelection(NodeSelection.create(state.tr.doc, at));
          const { editor } = this;
          const edit = editor.extensionManager.extensions.find(({ name }) => name === "blockMath")?.options.onClick;
          queueMicrotask(() => edit?.(editor.state.doc.nodeAt(at), at));
        },
      }),
    ];
  },
  addProseMirrorPlugins() {
    const { editor, options } = this;
    let isLeaving = false;
    return [
      new Plugin({
        props: {
          // Only the line with the caret is looked at, whatever the length of the note.
          decorations: ({ doc, selection }) => {
            const { $from, empty } = selection;
            if (!empty || $from.depth !== 1 || $from.parent.type.name !== "paragraph" || $from.parent.content.size) return null;
            return DecorationSet.create(doc, [Decoration.node($from.before(), $from.after(), { class: doc.childCount === 1 ? "hint only" : "hint", "data-hint": options.hint() })]);
          },
          handleDrop: (view, event, slice, isMove) => {
            // Much text from another app comes in as a paste does, under the block it was dropped on.
            const place = !isMove && !view.dragging && slice.size > 1_000 && view.posAtCoords({ left: event.clientX, top: event.clientY });
            if (place) {
              editor.commands.setTextSelection(place.pos);
              if (takeLarge(editor, slice, options)) return (event.preventDefault(), true);
            }
            const held = view.dragging as Lifted | null;
            const target = held?.list && view.posAtCoords({ left: event.clientX, top: event.clientY });
            if (!held || !target || !apply(editor, dropItems(held, target.pos, !!isMove))) return false;
            event.preventDefault();
            return true;
          },
          handleDOMEvents: {
            // Escape, then Tab leaves the editor: Tab alone never does while the caret is in the text (`TextTab`).
            keydown: (_, event) => {
              if (event.key === "Tab" && isLeaving) return true;
              isLeaving = event.key === "Escape" || (isLeaving && event.key === "Shift");
              return false;
            },
            blur: () => ((isLeaving = false), false),
          },
        },
      }),
      // A selected card is marked; so are all of them when all is selected.
      new Plugin({ props: { attributes: ({ selection }) => (selection instanceof AllSelection ? { class: "all" } : { class: "" }) } }),
      colours(),
      clipboard(editor, options),
    ];
  },
});

const inCode = (editor: Editor, isIn: boolean) => {
  const { $from, $to } = editor.state.selection;
  return !!$from.parent.type.spec.code && $from.sameParent($to) && apply(editor, indentCode(isIn));
};
/**
 * The last to be asked about Tab: where no list, table or code has taken it, it is a tab in the text. So the focus never leaves the text while
 * the caret blinks there; Escape, then Tab does that. A selected block is no caret: its own controls have the key.
 */
export const TextTab = Extension.create({
  name: "textTab",
  priority: 1,
  addKeyboardShortcuts() {
    const press = (isIn: boolean) => () => {
      const { selection } = this.editor.state;
      if (!(selection instanceof TextSelection || selection instanceof AllSelection)) return false;
      const { $from } = selection;
      // The first item of a list has nothing to go under; several chosen items neither: no tab characters in a list.
      const isItem = Array.from({ length: $from.depth }, (_, depth) => $from.node(depth).type.name).some((name) => /^(list|task)Item$/.test(name));
      return isItem || apply(this.editor, tabText(isIn));
    };
    return { Tab: press(true), "Shift-Tab": press(false) };
  },
});

/** Without its IDs; the records that school blocks and files point to stay the same ones. */
const withoutIds = (value: unknown): unknown =>
  Array.isArray(value) ? value.map(withoutIds) : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).map(([key, item]) => [key, key === "blockId" || key === "column" ? null : withoutIds(item)])) : value;

/** What was copied last in this window. Its HTML carries only the ticket, so no ID leaves the app and none comes in with foreign HTML. */
let kept: { ticket: string; page: string; isCut: boolean; slice: unknown } | undefined;

/** The same content without these blocks; `flat`: what is in the cells of a table stays. */
function without(content: Fragment, name: string, flat = false): Fragment {
  const nodes: Node[] = [];
  content.forEach((node) => {
    if (node.type.name !== name) nodes.push(node.isTextblock || node.isAtom ? node : node.copy(without(node.content, name, flat)));
    else if (flat) node.descendants((item) => (/^table(Cell|Header)$/.test(item.type.name) ? (item.content.forEach((inner) => void nodes.push(inner)), false) : true));
  });
  return Fragment.from(nodes);
}
const contains = (content: Fragment, name: string) => {
  let isThere = false;
  content.descendants((node) => !(isThere ||= node.type.name === name));
  return isThere;
};

const LONG_ADDRESS = new RegExp(`<a\\s[^>]*href\\s*=\\s*(["']?)https?:[^"'\\s>]{${LONGEST}}`, "i");

/** False: it can go in as usual. */
function takeLarge(editor: Editor, slice: Slice, { say, onpaste }: Pick<Hooks, "say" | "onpaste">): boolean {
  const answer = pasteLarge(editor, slice, (done) => onpaste({ done }));
  if (typeof answer === "object" && "refused" in answer) say(`editor.paste.${answer.refused}`);
  else if (answer !== "small") onpaste({ all: answer });
  return answer !== "small";
}

function clipboard(editor: Editor, { page, say, onpaste, onaddress }: Pick<Hooks, "page" | "say" | "onpaste" | "onaddress">) {
  let copied: Slice | undefined;
  let own: unknown;
  /** After ProseMirror has filled the clipboard: its own hint for pasting holds the attributes of the blocks around, IDs too. */
  function tidy(data: DataTransfer | null, isCut = false) {
    const html = data?.getData("text/html");
    if (!html || !copied) return;
    kept = { ticket: crypto.randomUUID(), page, isCut, slice: withoutIds(copied.toJSON()) };
    copied = undefined;
    const holder = document.implementation.createHTMLDocument("").createElement("div");
    holder.innerHTML = html;
    for (const element of holder.querySelectorAll("[data-pm-slice]")) element.removeAttribute("data-pm-slice");
    holder.firstElementChild?.setAttribute("data-tabula", kept.ticket);
    data!.setData("text/html", holder.innerHTML);
  }
  const ownStep = () => yUndoPluginKey.getState(editor.state)?.undoManager.stopCapturing();
  const onCopy = (event: ClipboardEvent) => tidy(event.clipboardData, event.type === "cut");
  const onDrag = (event: DragEvent) => tidy(event.dataTransfer);
  return new Plugin({
    key: new PluginKey("noteClipboard"),
    view: ({ dom }: EditorView) => {
      dom.addEventListener("copy", onCopy);
      dom.addEventListener("cut", onCopy);
      dom.addEventListener("dragstart", onDrag);
      return {
        destroy() {
          dom.removeEventListener("copy", onCopy);
          dom.removeEventListener("cut", onCopy);
          dom.removeEventListener("dragstart", onDrag);
        },
      };
    },
    props: {
      transformCopied: (slice) => (copied = slice),
      transformPastedText: (text) => text.toWellFormed(),
      handleDOMEvents: {
        paste: (_, event) => isTooMuch(event.clipboardData) && (event.preventDefault(), say("editor.paste.large"), true),
      },
      handlePaste(_, __, slice) {
        if (takeLarge(editor, slice, { say, onpaste })) return true;
        // One paste = one undo (EDITOR §4), apart from the typing before and after it.
        ownStep();
        queueMicrotask(ownStep);
        if (addressOf(slice.content.textBetween(0, slice.content.size, " "))) queueMicrotask(onaddress);
        return false;
      },
      transformPastedHTML(html) {
        own = kept && html.includes(`data-tabula="${kept.ticket}"`) ? kept.slice : undefined;
        const clean = sanitise(html);
        if (!own && LONG_ADDRESS.test(html)) say("editor.link.long"); // its text stays
        return clean;
      },
      transformPasted(slice, view, isPlain) {
        const { $from } = view.state.selection;
        const isOwn = !!own && !isPlain && !$from.parent.type.spec.code;
        if (isOwn) slice = Slice.fromJSON(view.state.schema, own as Parameters<typeof Slice.fromJSON>[1]);
        own = undefined;
        // A drawing is a part of its own page. There it may come back once; Order takes away a second one.
        if (isOwn && kept && kept.page !== page && contains(slice.content, "inkBlock")) {
          slice = Slice.maxOpen(without(slice.content, "inkBlock"));
          say(kept.isCut ? "editor.ink.cut" : "editor.ink.copy");
        }
        // No table in a table. A table alone is pasted cell by cell.
        const isInTable = Array.from({ length: $from.depth }, (_, depth) => $from.node(depth).type.name).includes("table");
        const isTable = slice.content.childCount === 1 && /^table/.test(slice.content.firstChild!.type.name);
        if (isInTable && !isTable && contains(slice.content, "table")) slice = Slice.maxOpen(without(slice.content, "table", true));
        return new Slice(withIds(slice.content), slice.openStart, slice.openEnd);
      },
    },
  });
}

/** The text a command starts from: the selection, else nothing. */
export const selectedText = ({ state }: Editor) => state.doc.textBetween(state.selection.from, state.selection.to, " ").trim();
/** Selects the whole line, for a menu that was opened from the handle. */
export function enter(editor: Editor, pos: number, node: Node) {
  const { doc, tr } = editor.state;
  const isIn = unitOfSelection(editor.state)?.pos === pos || (!editor.state.selection.empty && editor.state.selection.from <= pos && editor.state.selection.to >= pos + node.nodeSize);
  if (isIn) return;
  editor.view.dispatch(tr.setSelection(node.isAtom ? NodeSelection.create(doc, pos) : TextSelection.near(doc.resolve(pos + 1))).setMeta("addToHistory", false));
}
