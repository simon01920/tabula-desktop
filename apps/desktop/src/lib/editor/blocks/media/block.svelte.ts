// One picture or file block: its record, and what can be done with it. The components only draw.
import type { Node } from "@tiptap/pm/model";
import { yUndoPluginKey } from "@tiptap/y-tiptap";
import type { FileRefusal } from "../../../bindings/FileRefusal";
import type { FileView } from "../../../bindings/FileView";
import { getLocale, langOf, t } from "../../../i18n/index.svelte";
import { planner } from "../../../views/planner.svelte";
import { addLine, apply, duplicate, remove } from "../../actions.ts";
import type { Note } from "../../note.svelte.ts";
import { claim, percentOf } from "./logic.ts";

/** The records of one note: what is known, and the blocks that ask in this turn, all in one call. */
type Shelf = { known: Map<string, FileView>; asking: Set<Block>; due?: Promise<void> };
const shelves = new WeakMap<Note, Shelf>();
function shelfOf(note: Note): Shelf {
  let shelf = shelves.get(note);
  if (!shelf) shelves.set(note, (shelf = { known: new Map(), asking: new Set() }));
  return shelf;
}
export const know = (note: Note, file: FileView) => void shelfOf(note).known.set(file.id, file);
/** Resolves when the blocks that are asking now have their records. */
export const recordsOf = (note: Note) => shelves.get(note)?.due;

async function read(note: Note, shelf: Shelf) {
  const blocks = [...shelf.asking];
  shelf.asking.clear();
  shelf.due = undefined;
  const editable = !note.locked;
  const ids = blocks.map((block) => block.id);
  try {
    const found = await claim(note.store.files!, note.page.id, [...new Set(ids)], editable);
    const files = new Map([...new Set(ids)].map((id, at) => [id, found[at] ?? null]));
    blocks.forEach((block, at) => block.id === ids[at] && block.take(files.get(ids[at])!));
  } catch {
    for (const block of blocks) block.isFailed = true;
  }
}

export class Block {
  node = $state.raw() as Node;
  selected = $state(false);
  /** Undefined while it is read; null: no record. */
  file = $state.raw<FileView | null>();
  isFailed = $state(false);
  /** What was said about the working copy: the files beside a discarded one. */
  beside = $state.raw<string[]>([]);
  /** The block's keys, set by its component (SHORTCUTS §4). True: taken. */
  onkey?: (event: KeyboardEvent) => boolean;

  constructor(readonly note: Note, node: Node, readonly dom: HTMLElement, readonly getPos: () => number | undefined) {
    this.node = node;
    // A block whose record is at hand has its size from the first frame.
    this.file = shelfOf(note).known.get(this.id);
  }
  get editor() {
    return this.note.editor!;
  }
  get isImage() {
    return this.node.type.name === "image";
  }
  get id() {
    return (this.node.attrs.attachmentId as string | null) ?? "";
  }
  get width() {
    return percentOf(this.node.attrs.width);
  }
  get editable() {
    return !this.note.locked;
  }
  get name() {
    return this.file?.fileName ?? (this.isImage ? (this.node.attrs.alt as string) || t("editor.block.image") : t("editor.block.fileAttachment"));
  }

  load(): Promise<void> {
    this.isFailed = false;
    const shelf = shelfOf(this.note);
    if (!this.note.store.files || !this.id) return Promise.resolve(void (this.file = null));
    this.file = shelf.known.get(this.id) ?? (this.file?.id === this.id ? this.file : undefined);
    shelf.asking.add(this);
    return (shelf.due ??= Promise.resolve().then(() => read(this.note, shelf)));
  }
  take(file: FileView | null) {
    const id = this.id;
    this.file = file;
    if (!file) return;
    know(this.note, file);
    // The page's own record of a file that came from another one. No step of undo: the block shows the same.
    const pos = this.getPos();
    if (file.id !== id && this.editable && pos !== undefined) this.editor.view.dispatch(this.editor.state.tr.setNodeAttribute(pos, "attachmentId", file.id).setMeta("addToHistory", false));
  }

  /** One step of undo, without moving the caret or the focus. */
  set(attrs: Record<string, unknown>) {
    const pos = this.getPos();
    if (pos === undefined || !this.editable) return;
    const manager = yUndoPluginKey.getState(this.editor.state)?.undoManager;
    const { tr } = this.editor.state;
    for (const [key, value] of Object.entries(attrs)) tr.setNodeAttribute(pos, key, value);
    manager?.stopCapturing();
    this.editor.view.dispatch(tr);
    manager?.stopCapturing();
  }
  /** Back to the block itself: Esc. */
  back() {
    const pos = this.getPos();
    if (pos !== undefined) this.editor.chain().focus(undefined, { scrollIntoView: false }).setNodeSelection(pos).run();
  }
  remove = () => {
    const pos = this.getPos();
    if (pos !== undefined && this.editable) {
      this.back();
      apply(this.editor, remove(pos));
    }
  };
  duplicate = () => {
    this.back();
    apply(this.editor, duplicate(this.getPos()));
  };
  addLine = (side: "above" | "below") => {
    this.back();
    apply(this.editor, addLine(side, this.getPos()));
  };

  say(key: string, ...args: (string | number)[]) {
    planner.toast = { text: t(key, ...args), lang: langOf(key), isLong: true };
  }
  refuse(reason: FileRefusal) {
    this.say(`media.refused.${reason}`);
  }
  async #ask<A extends { status: string }>(run: (page: string, id: string) => Promise<A>): Promise<Exclude<A, { status: "refused" }> | undefined> {
    try {
      const answer = (await run(this.note.page.id, this.file?.id ?? this.id)) as A & { reason?: FileRefusal };
      if (answer.status !== "refused") return answer as Exclude<A, { status: "refused" }>;
      this.refuse(answer.reason!);
    } catch {
      this.say("media.failed");
    }
  }
  open = () => {
    const files = this.note.store.files!;
    if (!this.file?.isMissing) void this.#ask((page, id) => files.openFile(page, id, getLocale()));
  };
  show = () => void this.#ask(this.note.store.files!.showFile);
  save = async () => {
    const answer = await this.#ask(this.note.store.files!.saveFile);
    if (answer?.status === "done") this.say("media.saved");
  };
  /** The new content is a new file; the block names it in one step, and the old one stays for undo and history. */
  keep = async () => {
    const answer = await this.#ask(this.note.store.files!.keepNewVersion);
    if (answer?.status !== "added") return;
    know(this.note, answer.file);
    this.file = answer.file;
    this.set({ attachmentId: answer.file.id });
  };
  discard = async () => {
    const answer = await this.#ask(this.note.store.files!.discardNewVersion);
    if (answer?.status !== "discarded") return;
    this.beside = answer.beside;
    await this.load();
  };
  /** Another picture in the same block (EDITOR §2.5). The old one stays when anything fails or is cancelled. */
  replace = async () => {
    const files = this.note.store.files!;
    const page = this.note.page.id;
    try {
      const picked = await files.pickFiles(page, true);
      if (picked.status === "refused") return this.refuse(picked.reason);
      const [first, ...others] = picked.files;
      for (const other of others) void files.cancelUpload(other.upload);
      if (!first) return;
      const added = await files.finishUpload(first.upload);
      if (added.status === "refused") return this.refuse(added.reason);
      if (added.file.show !== "picture") return this.say(added.file.show === "tooLarge" ? "media.replace.large" : "media.replace.kind");
      know(this.note, added.file);
      this.set({ attachmentId: added.file.id });
    } catch {
      this.say("media.failed");
    }
  };
}
