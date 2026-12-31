// The open note, as its toolbar, menus and panel see it.
import type { Editor } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";
import { apply, place, turnInto } from "./actions.ts";
import { endComposition, freeze, history, lock } from "./editor.ts";
import type { Item } from "./insert.ts";
import { selectedText } from "./keys.ts";
import { guard } from "./leaving.ts";
import type { NoteSession, SaveState } from "./session.ts";
import type { NoteStore, Page, RecoveredText, WriteRefusal } from "./store.ts";

export type Box = { left: number; right: number; top: number; bottom: number };
/** A small form or menu beside its place in the text. */
export type Ask =
  | { kind: "block"; pos: number; box: Box }
  | { kind: "link"; href: string; box: Box }
  /** `at`: the formula to change; without it a new one. */
  | { kind: "formula"; latex: string; inline: boolean; at?: number; box: Box }
  /** `line`: the place of the line that becomes the task; without it, the block goes under the selection. */
  | { kind: "homework"; title: string; line?: number; box: Box };

/** Notes whose page was left before everything was stored. They go on trying; the page that is opened again goes on with the same one. */
// eslint-disable-next-line svelte/prefer-svelte-reactivity -- nothing is drawn from it
const left = new Map<string, Note>();
export function takeLeft(id: string): Note | undefined {
  const note = left.get(id);
  left.delete(id);
  return note;
}
type Fact = "title" | "paper" | "isStarred";

export class Note {
  editor = $state.raw<Editor>();
  /** Raised once a frame while the document or the selection changes. */
  version = $state(0);
  page = $state.raw() as Page;
  #text = $state<SaveState>("saved");
  /** The page record is stored apart from the text. */
  #record = $state<SaveState>("saved");
  recovered = $state.raw<RecoveredText[]>([]);
  /** The app is about to be closed for an update (leaving.ts). */
  isFrozen = $state(false);
  /**
   * Has `data-draft` while something is not stored: that is how the updater finds it (updates/drafts.ts). Set at once, not with the next
   * drawing, because the updater asks once; and not a part of the page, which may be gone by then.
   */
  #form?: HTMLFormElement;
  #release = () => {};
  ask = $state.raw<Ask>();
  /** Shared content does not fit the schema: nothing written here would be stored (EDITOR §8 H15). */
  isUnfit = $state(false);
  /** Why nothing written here will ever be stored. What is on the screen stays, to be copied. */
  stopped = $state<WriteRefusal>();
  /** Why it was opened to read only. */
  reason = $state<string>();
  store: NoteStore;
  session?: NoteSession;
  #isDue = false;
  #changes = 0;
  #title?: ReturnType<typeof setTimeout>;
  /** What of the page record is not stored. */
  // eslint-disable-next-line svelte/prefer-svelte-reactivity -- nothing is drawn from it
  #owed = new Set<Fact>();

  constructor(store: NoteStore, page: Page) {
    this.store = store;
    this.page = page;
  }
  /** "Saved" only when both have been acknowledged. */
  get saved(): SaveState {
    const both = [this.#text, this.#record];
    return both.includes("failed") ? "failed" : both.includes("saving") ? "saving" : "saved";
  }
  /** Text key: why nothing can be changed now. */
  get locked(): string | undefined {
    if (this.reason) return `editor.locked.${this.reason}`;
    return this.isUnfit ? "editor.locked.unfit" : this.stopped ? "editor.locked.gone" : this.isFrozen ? "editor.locked.leaving" : undefined;
  }
  /** The two that mean: this editor writes into nothing. */
  stop(why: { isUnfit?: boolean; stopped?: WriteRefusal }, editor = this.editor) {
    this.isUnfit = why.isUnfit ?? this.isUnfit;
    this.stopped = "stopped" in why ? why.stopped : this.stopped;
    if (editor) lock(editor, this.isUnfit || !!this.stopped);
  }
  /** For as long as its page is there. Returns what to do when it goes. */
  show(): () => void {
    if (!this.#form) {
      this.#form = document.body.appendChild(document.createElement("form"));
      this.#form.hidden = true;
      this.#form.onsubmit = (event) => (event.preventDefault(), void this.settle());
      this.#release = guard(this);
      this.#report();
    }
    return () => void this.#leave();
  }
  async #leave() {
    const { id } = this.page;
    left.set(id, this);
    while (!(await this.settle()) && this.stopped !== "pageMissing" && left.get(id) === this) await new Promise((later) => setTimeout(later, 2_000));
    if (left.get(id) !== this) return; // its page is there again
    left.delete(id);
    this.#release();
    this.#form?.remove();
    this.#form = undefined;
    await this.session?.close();
  }
  #report() {
    this.#form?.toggleAttribute("data-draft", this.saved !== "saved");
  }
  set text(state: SaveState) {
    this.#text = state;
    this.#report();
  }
  set record(state: SaveState) {
    this.#record = state;
    this.#report();
  }
  touch = () => {
    if (this.#isDue) return;
    this.#isDue = true;
    requestAnimationFrame(() => {
      this.#isDue = false;
      this.version++;
    });
  };
  /** Reads the editor anew whenever it has changed. */
  read<T>(ask: (editor: Editor) => T): T | undefined {
    void this.version;
    return this.editor && !this.editor.isDestroyed ? ask(this.editor) : undefined;
  }
  get past() {
    return this.read(history) ?? { canUndo: false, canRedo: false };
  }

  /** Shown at once. What could not be stored stays on the screen, marked as not saved. */
  change(change: Partial<Pick<Page, Fact>>) {
    this.page = { ...this.page, ...change };
    for (const key of Object.keys(change) as Fact[]) this.#owed.add(key);
    return this.#send();
  }
  /** Also what has failed before. */
  async #send() {
    this.record = "saving";
    const mine = ++this.#changes;
    const { id, title, icon, paper, isStarred } = this.page;
    const ways = { title: () => this.store.renamePage(id, title), paper: () => this.store.decoratePage(id, icon ?? undefined, paper ?? undefined), isStarred: () => this.store.starPage(id, isStarred) };
    const sent = this.page;
    for (const key of [...this.#owed]) {
      const answer = await ways[key]().catch(() => undefined);
      if (answer?.status === "saved" && this.page[key] === sent[key]) this.#owed.delete(key);
    }
    if (mine === this.#changes) this.record = this.#title ? "saving" : this.#owed.size ? "failed" : "saved";
  }
  /** While it is typed, not at every letter. */
  rename(title: string) {
    this.page = { ...this.page, title };
    this.record = "saving";
    clearTimeout(this.#title);
    this.#title = setTimeout(() => this.keepTitle(), 500);
  }
  keepTitle = async () => {
    if (this.#title) this.#owed.add("title");
    clearTimeout(this.#title);
    this.#title = undefined;
    if (this.#owed.size) await this.#send();
  };

  /** For leaving.ts. */
  settle = async (): Promise<boolean> => {
    if (this.editor?.view.composing) {
      this.#form?.toggleAttribute("data-draft", true); // the word is in nobody's hands yet
      await endComposition(this.editor);
      this.#report();
    }
    const [isStored] = await Promise.all([this.session?.settle() ?? true, this.keepTitle()]);
    return isStored && this.saved === "saved";
  };
  freeze = (isFrozen: boolean) => {
    this.isFrozen = isFrozen;
    if (this.editor && this.session) freeze(this.editor, this.session, isFrozen);
    else this.session?.hold(isFrozen);
  };

  /** Where the caret, or the block at `pos`, is in the window. */
  box(pos?: number): Box {
    const { view, state } = this.editor!;
    const { left, top, bottom } = view.coordsAtPos(pos ?? state.selection.to);
    return { left, right: left, top, bottom };
  }
  link = () => {
    if (!this.editor) return;
    this.ask = { kind: "link", href: (this.editor.getAttributes("link").href as string | undefined) ?? "", box: this.box() };
  };
  formula = (node: Node, pos: number) => {
    this.ask = { kind: "formula", latex: node.attrs.latex, inline: node.isInline, at: pos, box: this.box(pos) };
  };
  /** From the selection, which stays as it is; from the slash menu the line itself (EDITOR §2, "Creating a homework block"). */
  homework = (isLine = false) => {
    if (!this.editor) return;
    const { $from: at } = this.editor.state.selection;
    const title = isLine ? at.parent.textContent.trim() : selectedText(this.editor);
    this.ask = { kind: "homework", title: title.slice(0, 500), line: isLine ? at.before() : undefined, box: this.box() };
  };

  /** `isLine`: from the slash menu, about the line it was typed in. */
  insert(item: Item, isLine = false) {
    const { editor } = this;
    if (!editor) return;
    if (item.asks === "homework") return this.homework(isLine);
    if (item.asks === "formula") return void (this.ask = { kind: "formula", latex: "", inline: false, box: this.box() });
    if (item.asks) return this.pickFile(item.asks === "image");
    if (item.node?.type === "table") return void apply(editor, place(table(editor)));
    if (item.node) return void apply(editor, place(editor.schema.nodes[item.node.type].create(item.node.attrs)));
    if (!item.kind) return;
    // From the panel it is a new block: the text that is there keeps its look.
    if (!isLine && editor.state.selection.$from.parent.content.size) apply(editor, place(editor.schema.nodes.paragraph.create()));
    turnInto(editor, item.kind);
    if (item.kind === "toggle") openToggle(editor);
  }
  pickFile(isImage: boolean) {
    const field = document.createElement("input");
    field.type = "file";
    if (isImage) field.accept = "image/*";
    field.onchange = async () => {
      const [file] = field.files ?? [];
      if (!file || !this.store.attach) return;
      const attachmentId = await this.store.attach(this.page.id, file);
      if (this.editor) apply(this.editor, place(this.editor.schema.nodes[isImage ? "image" : "fileAttachment"].create({ attachmentId })));
    };
    field.click();
  }
  /** Puts what a merge swallowed under the caret, then says that it is dealt with, but only once it is stored. */
  async bringBack(item: RecoveredText) {
    const { editor, session } = this;
    if (!editor || !session) return;
    const type = !item.text && editor.schema.nodes[item.block]?.isAtom ? editor.schema.nodes[item.block] : undefined;
    const known = Object.fromEntries(Object.entries(item.attributes).filter(([key]) => key !== "blockId" && key in (type?.spec.attrs ?? {})));
    const { paragraph } = editor.schema.nodes;
    const node = type ? type.create(known) : paragraph.create(null, item.text ? editor.schema.text(item.text) : null);
    if (!apply(editor, place(node))) return;
    if (await session.settle()) await this.settleText(item, true);
  }
  async settleText({ number }: RecoveredText, isInserted: boolean) {
    // If that fails it is offered again the next time: better twice than never.
    await this.store.settleRecoveredText(this.page.id, number, isInserted).catch(() => {});
    this.recovered = this.recovered.filter((item) => item.number !== number);
  }
  async lookForRecovered() {
    this.recovered = (await this.store.recoveredTexts(this.page.id).catch(() => undefined))?.texts ?? this.recovered;
  }
}

function table({ schema }: Editor): Node {
  const { table, tableRow, tableCell, tableHeader, paragraph } = schema.nodes;
  const row = (type: typeof tableCell) => tableRow.create(null, Array.from({ length: 3 }, () => type.create(null, paragraph.create())));
  return table.create(null, [row(tableHeader), row(tableCell), row(tableCell)]);
}
/** A new one starts open: what it holds comes next. Open or closed is not in the document. */
function openToggle({ view, state }: Editor) {
  const { $from: at } = state.selection;
  const dom = at.depth > 1 && (view.nodeDOM(at.before(-1)) as HTMLElement | null);
  if (dom && !dom.classList.contains("is-open")) dom.querySelector<HTMLButtonElement>(":scope > button")?.click();
}
