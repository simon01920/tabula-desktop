// The open note, as its toolbar, menus and panel see it.
import type { Editor } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";
import type { EditAnswer } from "../bindings/EditAnswer";
import type { PageView } from "../bindings/PageView";
import type { SubjectView } from "../bindings/SubjectView";
import type { TaskInput } from "../bindings/TaskInput";
import { apply, newId, place, placeOver, turnInto } from "./actions.ts";
import type { Line } from "./blocks/embed/change.ts";
import type { Embeds } from "./blocks/embed/embeds.svelte.ts";
import { endComposition, freeze, history, isOrphan, linkStep, lock, takeOut } from "./editor.ts";
import type { SpellState } from "../bindings/SpellState";
import type { Uploads } from "./blocks/media/uploads.svelte.ts";
import type { Item } from "./insert.ts";
import { selectedText } from "./keys.ts";
import { guard } from "./leaving.ts";
import { pageOf } from "./page-links.ts";
import { misspeltAt, type Speller, type Word } from "./spell.ts";
import type { NoteSession, SaveState, Stop } from "./session.ts";
import type { NoteStore, Page, RecoveredText } from "./store.ts";
import { withColumns } from "./table/columns.ts";
import type { Axis, Lines } from "./table/grid.ts";

export type Box = { left: number; right: number; top: number; bottom: number };
/** A small form or menu beside its place in the text. */
export type Ask =
  /** `word`: a misspelt one that the menu is about as well. */
  /** `isStart`: the menu begins there, as after a right click; else it ends with the place. */
  | { kind: "block"; pos: number; box: Box; isStart?: boolean; word?: Word }
  | { kind: "embed"; box: Box }
  /** A link to a page, from a command (`[[` has its own menu). */
  | { kind: "page"; box: Box }
  /** An address that was just pasted. */
  | { kind: "address"; line: Line; box: Box }
  /** `lines`: the rows or columns that the grip was for. `cells`: those that are selected. */
  | { kind: "table"; axis: Axis | "cells"; lines: Lines; box: Box; word?: Word }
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
/** Taken, but its page was left before it was shown. */
export const putBack = (note: Note) => void left.set(note.page.id, note);
/** `spellLanguage` stands for both languages: they are stored in one call. */
type Fact = "title" | "paper" | "isStarred" | "spellLanguage";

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
  #isDiscarded = false;
  ask = $state.raw<Ask>();
  /** The pages and subjects there are, for links; NotePage.svelte keeps them fresh. */
  pages = $state.raw<PageView[]>();
  subjects = $state.raw<SubjectView[]>([]);
  pageTitle = (id: string) => {
    const page = pageOf(this.pages, id);
    return page && (page.title.trim() || undefined);
  };
  /** Files on their way into the editor that is there. */
  uploads?: Uploads;
  /** Shared content does not fit the schema: nothing written here would be stored (EDITOR §8 H15). */
  isUnfit = $state(false);
  /** Why nothing written here will ever be stored. What is on the screen stays, to be copied. */
  stopped = $state<Stop>();
  /** How much of a large paste is done, 0 to 1. */
  paste = $state<number>();
  #pasting?: Promise<void>;
  /** Why it was opened to read only. */
  reason = $state<string>();
  store: NoteStore;
  session?: NoteSession;
  /** Set by NoteEditor.svelte, for as long as the page is there. */
  embeds!: Embeds;
  /** The same: the checker, and how the visible text is checked again. */
  speller?: Speller;
  respell = () => {};
  /** Why words may be unmarked although they are wrong: the first language that could not be asked. */
  unspelt = $state.raw<{ state: SpellState; language: string }>();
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
    if (this.isUnfit) return "editor.locked.unfit";
    if (this.stopped) return /^page/.test(this.stopped) || this.stopped === "readOnly" ? "editor.locked.gone" : "editor.locked.refused";
    return this.isFrozen ? "editor.locked.leaving" : this.paste === undefined ? undefined : "editor.paste.running";
  }
  /** The two that mean: this editor writes into nothing. */
  stop(why: { isUnfit?: boolean; stopped?: Stop }, editor = this.editor) {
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
    if (this.#isDiscarded) return;
    const { id } = this.page;
    left.set(id, this);
    while (!(await this.settle()) && left.get(id) === this) {
      // Nothing helps any more: it stays reported, and its page shows the text when it is opened again.
      if (this.session?.isOver) return;
      await new Promise((later) => setTimeout(later, 2_000));
    }
    if (left.get(id) !== this) return; // its page is there again
    left.delete(id);
    this.#end();
    await this.session?.close();
  }
  #end() {
    this.#release();
    this.#form?.remove();
    this.#form = undefined;
  }
  /** What is not stored is lost: the student has said so. */
  discard() {
    this.#isDiscarded = true;
    this.#end();
    this.session?.abandon();
  }
  #report() {
    this.#form?.toggleAttribute("data-draft", this.saved !== "saved" || !!this.#pasting);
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
  change(change: Partial<Pick<Page, Exclude<Fact, "spellLanguage">>> | Pick<Page, "spellLanguage" | "spellLanguage2">) {
    this.page = { ...this.page, ...change };
    for (const key of Object.keys(change)) if (key !== "spellLanguage2") this.#owed.add(key as Fact);
    return this.#send();
  }
  /** Also what has failed before. */
  async #send() {
    this.record = "saving";
    const mine = ++this.#changes;
    const { id, title, icon, paper, isStarred, spellLanguage, spellLanguage2 } = this.page;
    const ways = { title: () => this.store.renamePage(id, title), paper: () => this.store.decoratePage(id, icon ?? undefined, paper ?? undefined), isStarred: () => this.store.starPage(id, isStarred), spellLanguage: () => this.store.setPageLanguages(id, spellLanguage!, spellLanguage2 ?? undefined) };
    const sent = this.page;
    for (const key of [...this.#owed]) {
      const answer = await ways[key]().catch(() => undefined);
      if (answer?.status === "saved" && this.page[key] === sent[key] && (key !== "spellLanguage" || this.page.spellLanguage2 === sent.spellLanguage2)) this.#owed.delete(key);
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
    if (this.#pasting) await this.#pasting;
    if (this.editor?.view.composing) {
      this.#form?.toggleAttribute("data-draft", true); // the word is in nobody's hands yet
      await endComposition(this.editor);
      this.#report();
    }
    if (this.session?.isOver) return false;
    const [isStored] = await Promise.all([this.session?.settle() ?? true, this.keepTitle()]);
    return isStored && this.saved === "saved";
  };
  onpaste = (paste: { all: Promise<void> } | { done: number }) => {
    if ("done" in paste) return void (this.paste = paste.done);
    this.paste = 0;
    this.#pasting = paste.all.finally(() => {
      this.#pasting = this.paste = undefined;
      this.#report();
      this.touch();
    });
    this.#report();
  };
  /** Resolves when no paste is running: the editor must live as long. */
  get rest() {
    return Promise.resolve(this.#pasting);
  }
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
  /** The marked word there: what a menu needs to know of it. */
  misspelt(pos: number): { word: Word; box: Box } | undefined {
    const { view, state } = this.editor!;
    const word = misspeltAt(state, pos);
    if (!word) return;
    const end = view.coordsAtPos(word.to, -1);
    return { word, box: { ...this.box(word.from), right: end.right, bottom: end.bottom } };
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

  /**
   * The task and its block, both or neither. `line`: the place of the line that becomes the block. Undefined: neither was made, and the note
   * is as it was.
   */
  async makeHomework(form: TaskInput, line?: number): Promise<EditAnswer | undefined> {
    const { editor, session } = this;
    if (!editor || !session) return;
    const [taskId, blockId] = [newId(), newId()];
    const node = editor.schema.nodes.homeworkBlock.create({ taskId, blockId });
    const text = line === undefined ? undefined : (editor.state.doc.nodeAt(line)?.textContent ?? "");
    const insert = () => {
      const isIn = apply(editor, line === undefined ? place(node) : placeOver(node, line));
      if (isIn) linkStep(editor, taskId);
      return isIn;
    };
    const answer = await session.createTask({ taskId, pageId: this.page.id, blockId, form }, insert, () => takeOut(this.editor, session.doc, taskId, blockId, text));
    if (isOrphan(editor, taskId, answer?.status === "stored")) editor.storage.noteKeys.retask(taskId, false);
    const nothing: EditAnswer = { status: "saved", id: taskId, changed: [], warnings: [], history: { undo: null, redo: null } };
    return answer?.status === "stored" ? (answer.answer ?? nothing) : answer?.answer;
  }

  /** `isLine`: from the slash menu, about the line it was typed in. */
  insert(item: Item, isLine = false) {
    const { editor } = this;
    if (!editor) return;
    if (item.asks === "homework") return this.homework(isLine);
    if (item.asks === "formula") return void (this.ask = { kind: "formula", latex: "", inline: false, box: this.box() });
    if (item.asks === "embed") return void (this.ask = { kind: "embed", box: this.box() });
    if (item.asks === "page") return void (this.ask = { kind: "page", box: this.box() });
    if (item.asks) return this.pickFile(item.asks === "image");
    if (item.node?.type === "table") return void apply(editor, place(table(editor)));
    if (item.node) return void apply(editor, place(editor.schema.nodes[item.node.type].createAndFill(item.node.attrs)!));
    if (!item.kind) return;
    // From the panel it is a new block: the text that is there keeps its look.
    if (!isLine && editor.state.selection.$from.parent.content.size) apply(editor, place(editor.schema.nodes.paragraph.create()));
    turnInto(editor, item.kind);
    if (item.kind === "toggle") openToggle(editor);
  }
  /** `/image`, `/file`, Insert. */
  pickFile(isImage: boolean) {
    void this.uploads?.pick(isImage);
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
  return withColumns(table.create(null, [row(tableHeader), row(tableCell), row(tableCell)]));
}
/** A new one starts open: what it holds comes next. Open or closed is not in the document. */
function openToggle({ view, state }: Editor) {
  const { $from: at } = state.selection;
  const dom = at.depth > 1 && (view.nodeDOM(at.before(-1)) as HTMLElement | null);
  if (dom && !dom.classList.contains("is-open")) dom.querySelector<HTMLButtonElement>(":scope > button")?.click();
}
