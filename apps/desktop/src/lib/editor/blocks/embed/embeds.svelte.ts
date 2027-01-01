// The embeds of one open note: what is being asked, and what is only known until the note is left.
import { Extension, type Editor } from "@tiptap/core";
import { NodeSelection, Plugin, PluginKey, Selection, type EditorState } from "@tiptap/pm/state";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import { embedCheck } from "../../../commands";
import { langOf, t } from "../../../i18n/index.svelte";
import { motionNow } from "../../../shell/motion.svelte";
import { planner } from "../../../views/planner.svelte";
import { apply, newId } from "../../actions.ts";
import { embedOf } from "../../embed.ts";
import { isShut } from "../../locks.ts";
import type { Ask, Box } from "../../note.svelte.ts";
import { find, lineAt, placeLine, quietly, replaceLine, set, type Line, type View } from "./change.ts";
import { look, type Reason } from "./look.ts";

type Note = { editor?: Editor; ask?: Ask; box: (pos?: number) => Box };
/** What the block on the screen can do for the keyboard, by its element. */
export const doors = new WeakMap<Node, () => boolean>();
const key = new PluginKey<Line[]>("embedLines");

export class Embeds {
  /** By `blockId`. */
  reasons = new SvelteMap<string, Reason>();
  checking = new SvelteSet<string>();
  /** For screen readers, from one place that is always there. */
  told = $state("");
  /** A block that unrolls out of its link. */
  landing?: string;
  #note: Note;
  /** The lines that are being asked about. Esc takes them out, and the answer then finds none. */
  #lines: Line[] = [];

  constructor(note: Note) {
    this.#note = note;
  }
  #tell(text: string) {
    this.told = t(text);
  }
  /** After an address was pasted: a small menu under it. Nothing is asked of the site. */
  offer = () => {
    const line = this.#note.editor && lineAt(this.#note.editor.state);
    if (line) this.#note.ask = { kind: "address", line, box: { ...this.#note.box(), ...this.#start(line.pos + 1) } };
  };
  #start(pos: number) {
    const { left } = this.#note.box(pos);
    return { left, right: left };
  }
  /** The link becomes a block, once the site has answered. `isPointer`: then it may move. */
  async make(line: Line, wish: View, isPointer = false) {
    const { editor } = this.#note;
    if (!editor) return;
    this.#show([...this.#lines.filter((item) => item.text !== line.text || item.blockId !== line.blockId), line]);
    this.#tell("editor.embed.checking");
    const { view, title, reason } = await look(line.href, wish, embedCheck);
    if (!this.#lines.includes(line) || editor.isDestroyed) return;
    this.#show(this.#lines.filter((item) => item !== line));
    const blockId = newId();
    if (isPointer && view === "frame" && motionNow() !== "none") this.landing = blockId;
    if (reason) this.reasons.set(blockId, reason);
    const isMade = !isShut(editor) && find(editor.state, line) !== undefined && quietly(editor, replaceLine(line, { url: line.href, view, title, blockId }));
    this.told = isMade && reason ? t(`editor.embed.${reason}`) : "";
  }
  /** From the panel: a new line with the link first, so that it goes on as after pasting. */
  put(href: string, wish: View, isPointer: boolean) {
    const { editor } = this.#note;
    const line = { blockId: newId(), href, text: href };
    if (editor && apply(editor, placeLine(href, line.blockId))) void this.make(line, wish, isPointer);
  }
  /** True: something was being asked. */
  cancel(): boolean {
    if (!this.#lines.length) return false;
    this.#show([]);
    this.told = "";
    return true;
  }
  #show(lines: Line[]) {
    this.#lines = lines;
    const { editor } = this.#note;
    if (editor && !editor.isDestroyed) editor.view.dispatch(editor.state.tr.setMeta(key, lines).setMeta("addToHistory", false));
  }

  /** Where the block is now. */
  #place(blockId: string) {
    let found: number | undefined;
    this.#note.editor?.state.doc.descendants((node, pos) => (node.type.name === "embedBlock" && node.attrs.blockId === blockId && (found = pos), found === undefined && !node.isTextblock));
    return found;
  }
  /** Asks again, and writes what has changed. `isTitle`: for the title only. */
  async #again(pos: number, isTitle: boolean) {
    const { editor } = this.#note;
    const node = editor?.state.doc.nodeAt(pos);
    const embed = node && embedOf(node.attrs);
    const blockId = (node?.attrs.blockId as string | null) ?? newId();
    if (!editor || !embed || this.checking.has(blockId)) return;
    if (!node.attrs.blockId) quietly(editor, set(pos, { blockId })); // that is how it is found again
    this.checking.add(blockId);
    this.#tell("editor.embed.checking");
    const seen = await look(embed.href, isTitle ? "card" : "frame", embedCheck);
    this.checking.delete(blockId);
    const at = editor.isDestroyed ? undefined : this.#place(blockId);
    // Another address may have come in meanwhile.
    if (at === undefined || isShut(editor) || embedOf(editor.state.doc.nodeAt(at)!.attrs)?.href !== embed.href) return void (this.told = "");
    const title = seen.title ?? node.attrs.title;
    if (isTitle) {
      if (!seen.title) planner.toast = { text: t("editor.embed.untitled"), lang: langOf("editor.embed.untitled") };
      quietly(editor, set(at, { title }));
      return void (this.told = "");
    }
    // Nobody answered, and the student asks for the page: then it is tried.
    const isCard = seen.reason === "refused" || seen.reason === "local";
    if (isCard) this.reasons.set(blockId, seen.reason!);
    else this.reasons.delete(blockId);
    quietly(editor, set(at, { view: isCard ? "card" : "frame", title }));
    this.told = isCard ? t(`editor.embed.${seen.reason}`) : "";
  }
  showPage = (pos: number) => this.#again(pos, false);
  refresh = (pos: number) => this.#again(pos, true);

  /** The sign behind a link that is being asked about, and the keys of a selected block. */
  extension() {
    const cancel = () => this.cancel();
    return Extension.create({
      name: "embeds",
      priority: 1_200,
      addKeyboardShortcuts() {
        const { editor } = this;
        return {
          Escape: cancel,
          Enter: () => {
            const { selection } = editor.state;
            const dom = selection instanceof NodeSelection && selection.node.type.name === "embedBlock" && editor.view.nodeDOM(selection.from);
            return !!dom && (doors.get(dom)?.() ?? false);
          },
        };
      },
      addProseMirrorPlugins: () => [
        new Plugin<Line[]>({
          key,
          state: { init: () => [], apply: (tr, lines) => (tr.getMeta(key) as Line[] | undefined) ?? lines },
          props: {
            // A letter does not replace a website. Only Delete, a menu or a paste takes the block away.
            handleTextInput: ({ state }) => isSelected(state),
            handleDOMEvents: {
              // What an input method begins would be written over the block: it begins behind it.
              keydown: (view, event) => (isSelected(view.state) && (event.isComposing || /^(Dead|Process|Unidentified)$/.test(event.key)) && goBehind(view), false),
              compositionstart: (view) => (isSelected(view.state) && goBehind(view), false),
            },
            decorations(state) {
              const lines = key.getState(state) ?? [];
              if (!lines.length) return null;
              const all = lines.map((line) => ({ line, at: find(state, line) })).filter(({ at }) => at !== undefined);
              return DecorationSet.create(state.doc, all.map(({ line, at }) => Decoration.widget(at! + 1 + state.doc.nodeAt(at!)!.content.size, sign, { side: 1, key: `checking ${line.href}`, marks: [] })));
            },
          },
        }),
      ],
    });
  }
}
const isSelected = ({ selection }: EditorState) => selection instanceof NodeSelection && selection.node.type.name === "embedBlock";
const goBehind = ({ state, dispatch }: EditorView) => dispatch(state.tr.setSelection(Selection.near(state.doc.resolve(state.selection.to), 1)));
function sign() {
  const holder = document.createElement("span");
  holder.className = "checking";
  holder.contentEditable = "false";
  holder.append(Object.assign(document.createElement("i"), { className: "spinner" }), t("editor.embed.checking"));
  holder.lang = langOf("editor.embed.checking") ?? "";
  return holder;
}
