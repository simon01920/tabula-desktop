// Files on their way into a note (EDITOR §2.5, "How bytes arrive"). A block is put in only when its record is on the disk; until then a
// placeholder stands in its place, which is not a part of the document.
import { Extension, type Editor } from "@tiptap/core";
import type { Node, NodeType } from "@tiptap/pm/model";
import { NodeSelection, Plugin, PluginKey, Selection } from "@tiptap/pm/state";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";
import { yUndoPluginKey } from "@tiptap/y-tiptap";
import * as Y from "yjs";
import type { FileRefusal } from "../../../bindings/FileRefusal";
import type { FileView } from "../../../bindings/FileView";
import { newId } from "../../actions.ts";
import { toBase64, type FileStore } from "../../store.ts";
import { fitWidth, LARGEST, takesFiles } from "./logic.ts";

export const PIECE = 4 * 1024 * 1024;
export type Source = { name: string; size: number; file?: File; upload?: string; isFolder?: boolean };

/** One file of a drop, paste or choice. */
export class Job {
  readonly key = newId();
  copied = $state(0);
  state = $state<"waiting" | "copying" | "done" | "refused">("waiting");
  reason = $state<FileRefusal | "folder">();
  /** Of a picture that the page has in its hands: it is seen at once, in its final size. */
  dims = $state.raw<[number, number]>();
  preview?: string;
  result?: FileView;
  upload?: string;
  isGone = false;
  constructor(readonly source: Source) {
    this.upload = source.upload;
    if (source.isFolder) this.refuse("folder");
    else if (source.size > LARGEST) this.refuse("tooLarge");
  }
  refuse(reason: FileRefusal | "folder") {
    this.reason = reason;
    this.state = "refused";
  }
}

/** Where the files of one drop go: beside the block with this ID, else at this place. */
export type Spot = { blockId: string | null; pos: number; isAfter: boolean };
export class Group {
  readonly key = newId();
  jobs = $state.raw<Job[]>([]);
  pos: number;
  /** The placeholder. */
  dom?: HTMLElement;
  /** Not drawn until the shapes of its pictures are known, so that nothing changes size. */
  isShown = false;
  /** How wide the blocks may be here, measured before anything of theirs is drawn. */
  room = 0;
  /** When the place was first seen: the movement goes on from there. */
  since = 0;
  /** Of a drop: where the pointer let go. */
  from?: { x: number; y: number };
  /** False for a paste with the keys: it is there at once (§3.5). */
  moves = true;
  /** The one step of undo of all its files. */
  step?: { insertions: ReturnType<typeof Y.mergeDeleteSets>; deletions: ReturnType<typeof Y.mergeDeleteSets> };
  constructor(jobs: Job[], public spot: Spot, readonly isFile: boolean) {
    this.jobs = jobs;
    this.pos = spot.pos;
  }
}

/** The place between two blocks nearest to `pos` that may hold such a block, and on which side of that block. */
export function spotAt(doc: Node, pos: number, type: NodeType, isAfter: boolean): Spot {
  const here = doc.resolve(Math.min(pos, doc.content.size));
  const fits = (depth: number, index: number) => here.node(depth).canReplaceWith(index, index, type);
  const at = (node: Node, start: number): Spot => ({ blockId: (node.attrs.blockId as string | null) ?? null, pos: isAfter ? start + node.nodeSize : start, isAfter });
  // Between two blocks already: before the next one, or after the last.
  if (!here.parent.inlineContent && fits(here.depth, here.index())) {
    if (here.nodeAfter) return at(here.nodeAfter, here.pos);
    if (here.nodeBefore) return { ...at(here.nodeBefore, here.pos - here.nodeBefore.nodeSize), pos: here.pos, isAfter: true };
  }
  for (let depth = here.depth; depth > 0; depth--) {
    const index = here.index(depth - 1);
    // Never in front of the first line of a list item.
    const isFirstLine = !isAfter && index === 0 && /^(list|task)Item$/.test(here.node(depth - 1).type.name);
    if (!isFirstLine && fits(depth - 1, index + (isAfter ? 1 : 0))) return at(here.node(depth), here.before(depth));
  }
  return { blockId: null, pos: doc.content.size, isAfter: true };
}
function relocate(doc: Node, group: Group, mapped: number): number {
  const { blockId, isAfter } = group.spot;
  let found = -1;
  if (blockId) doc.descendants((node, pos) => (found < 0 && node.attrs.blockId === blockId && (found = isAfter ? pos + node.nodeSize : pos), found < 0 && !node.isTextblock));
  return found < 0 ? Math.min(mapped, doc.content.size) : found;
}

const key = new PluginKey("mediaUploads");

/** What only a window can do: measuring, moving, and keeping the records at hand (stage.ts). */
export type Stage = {
  measure: (job: Job) => Promise<void>;
  /** Runs a change of the page; what it moves glides to its new place. */
  move: (view: EditorView, run: () => void) => void;
  /** The coming in of a new place or block. */
  land: (element: HTMLElement, group: Group) => void;
  know: (file: FileView) => void;
};

export class Uploads {
  groups: Group[] = [];
  editor?: Editor;
  /** For a screen reader: "Copied" and refusals, never the progress. */
  onsay: (what: "copied" | "refused", job: Job) => void = () => {};
  stage: Stage = { measure: async () => {}, move: (_, run) => run(), land: () => {}, know: () => {} };
  /** Files that were copied and could not be put into the note any more. */
  onlost: (names: string[]) => void = () => {};
  /** A finished file waits because the editor is shut. */
  isWaiting = false;
  /** A refusal of the dialog itself, which has no file to stand for it. */
  onrefused: (reason: FileRefusal) => void = () => {};
  constructor(private files: FileStore, private page: string) {}

  #redraw() {
    const { editor } = this;
    if (editor && !editor.isDestroyed) editor.view.dispatch(editor.state.tr.setMeta(key, true).setMeta("addToHistory", false));
  }

  /** At `spot`, else where the selection is. */
  async add(sources: Source[], spot?: Spot, isFile = false, how: { from?: { x: number; y: number }; moves?: boolean } = {}) {
    const { editor } = this;
    if (!editor || !sources.length) return;
    const { doc, selection, schema } = editor.state;
    const type = schema.nodes[isFile ? "fileAttachment" : "image"];
    // On an empty line it takes the line's place, else it goes under the block of the caret.
    const isEmptyLine = selection.empty && selection.$from.parent.type.name === "paragraph" && !selection.$from.parent.content.size;
    const group = new Group(sources.map((source) => new Job(source)), spot ?? spotAt(doc, selection.from, type, !isEmptyLine), isFile);
    Object.assign(group, how);
    group.room = roomAt(editor.view, group.pos);
    this.groups.push(group);
    if (!isFile) await Promise.all(group.jobs.filter((job) => job.state === "waiting").map((job) => this.stage.measure(job)));
    this.#show(group);
    for (const job of group.jobs) if (job.state === "refused") this.onsay("refused", job);
    for (const job of [...group.jobs]) {
      if (job.state !== "waiting" || job.isGone) continue;
      await this.#copy(job);
      if (job.isGone) continue;
      this.onsay(job.reason ? "refused" : "copied", job);
      // At once: what is finished is in the note, whatever the student does while the next one is copied.
      this.#put(group);
    }
    this.#put(group);
  }

  #show(group: Group) {
    const { editor } = this;
    group.isShown = true;
    if (!editor || editor.isDestroyed || !this.groups.includes(group)) return;
    if (!group.moves) return this.#redraw();
    this.stage.move(editor.view, () => this.#redraw());
    if (group.dom) this.stage.land(group.dom, group);
  }

  async #copy(job: Job) {
    job.state = "copying";
    const { file } = job.source;
    try {
      if (file) {
        const begun = await this.files.beginUpload(this.page, job.source.name);
        if (begun.status === "refused") return job.refuse(begun.reason);
        job.upload = begun.upload;
        for (let at = 0; at < file.size && !job.isGone; ) {
          const piece = toBase64(new Uint8Array(await file.slice(at, at + PIECE).arrayBuffer()));
          let answer = await this.files.uploadPiece(job.upload, at, piece);
          if (answer.status === "refused" && answer.reason === "wrongPlace") answer = await this.files.uploadProgress(job.upload);
          if (answer.status === "refused") return job.refuse(answer.reason);
          if (answer.bytes <= at) return job.refuse("uploadEnded");
          job.copied = at = answer.bytes;
        }
      }
      if (job.isGone) return void this.files.cancelUpload(job.upload!);
      // A file of the dialog is copied by this call; ask how far it is meanwhile.
      const asking = file ? undefined : setInterval(() => void this.files.uploadProgress(job.upload!).then((answer) => answer.status === "copied" && (job.copied = answer.bytes), () => {}), 200);
      const added = await this.files.finishUpload(job.upload!).finally(() => clearInterval(asking));
      if (added.status === "refused") return job.refuse(added.reason);
      job.result = added.file;
      job.state = "done";
    } catch {
      if (job.upload) void this.files.cancelUpload(job.upload).catch(() => {});
      job.refuse("unreadable");
    }
  }

  /**
   * The finished files become blocks. A job leaves the list only when the document has its block: a shut editor refuses the
   * change, and then the files wait for `retry`.
   */
  #put(group: Group) {
    const { editor } = this;
    if (!this.groups.includes(group) || !editor || editor.isDestroyed) return;
    const done = group.jobs.filter((job) => job.state === "done");
    if (!done.length) return this.#tidy(group);
    const { state, view } = editor;
    const column = group.room || group.dom?.clientWidth || view.dom.clientWidth;
    const nodes = done.map(({ result }) => {
      this.stage.know(result!);
      const type = state.schema.nodes[!group.isFile && (result!.show === "picture" || result!.show === "tooLarge") ? "image" : "fileAttachment"];
      const width = type.name === "image" && result!.show === "picture" ? fitWidth(result!.pixelWidth, result!.pixelHeight, column) : null;
      return type.create({ attachmentId: result!.id, blockId: newId(), width });
    });
    const { tr } = state;
    let at = group.pos;
    const line = tr.doc.nodeAt(at);
    const isEmptyLine = !group.spot.isAfter && line?.type.name === "paragraph" && !line.content.size;
    const holds = () => {
      const room = tr.doc.resolve(at);
      return nodes.every((node) => room.parent.canReplaceWith(room.index(), room.index(), node.type));
    };
    // A file that cannot stand here, in a table cell say, goes after whatever holds the place.
    while (!holds() && tr.doc.resolve(at).depth) at = tr.doc.resolve(at).after();
    const hadCaret = isEmptyLine && state.selection.from === at + 1;
    tr.insert(at, nodes);
    const end = at + nodes.reduce((sum, node) => sum + node.nodeSize, 0);
    // The empty line that was asked at becomes the place to go on writing, under the blocks.
    if (!tr.doc.resolve(end).nodeAfter) tr.insert(end, state.schema.nodes.paragraph.create({ blockId: newId() }));
    if (hadCaret) tr.setSelection(Selection.near(tr.doc.resolve(end), 1));
    const manager = yUndoPluginKey.getState(state)?.undoManager;
    const apply = () => {
      manager?.stopCapturing();
      view.dispatch(tr);
      manager?.stopCapturing();
      if (view.state.doc === state.doc) return;
      join(manager?.undoStack, group);
      group.spot = { blockId: nodes.at(-1)!.attrs.blockId, pos: end, isAfter: true };
      group.pos = end;
      group.jobs = group.jobs.filter((job) => !done.includes(job));
      for (const job of done) if (job.preview) URL.revokeObjectURL(job.preview);
      this.#tidy(group);
    };
    if (group.moves) this.stage.move(view, apply);
    else apply();
    if (view.state.doc === state.doc) return void (this.isWaiting = true);
    if (!group.moves) return;
    let pos = at;
    for (const [index, node] of nodes.entries()) {
      const dom = view.nodeDOM(pos);
      // A picture that had only a card until now comes in as itself.
      if (node.type.name === "image" && !done[index].dims) group.since = 0;
      if (dom instanceof HTMLElement) this.stage.land(dom, group);
      pos += node.nodeSize;
    }
  }

  #tidy(group: Group) {
    if (!group.jobs.length) this.groups = this.groups.filter((item) => item !== group);
    this.#redraw();
  }

  /** The editor takes changes again. */
  retry() {
    this.isWaiting = false;
    for (const group of [...this.groups]) this.#put(group);
  }

  /** Cancel, or Dismiss. */
  drop(group: Group, job: Job) {
    job.isGone = true;
    if (job.upload && job.state !== "done") void this.files.cancelUpload(job.upload).catch(() => {});
    if (job.preview) URL.revokeObjectURL(job.preview);
    group.jobs = group.jobs.filter((item) => item !== job);
    this.#tidy(group);
  }

  /** The note is left: what is finished goes into it, the rest is cancelled. */
  close() {
    for (const group of [...this.groups]) {
      this.#put(group);
      for (const job of group.jobs) if (job.state !== "done") this.drop(group, job);
    }
  }
  /** Before the editor is destroyed: the last try, and the names of what did not get in. */
  settle() {
    this.retry();
    const lost = this.groups.flatMap((group) => group.jobs.map((job) => job.source.name));
    for (const group of [...this.groups]) for (const job of group.jobs) this.drop(group, job);
    if (lost.length) this.onlost(lost);
  }

  /** `/image`, `/file`, Insert: Rust shows the dialog. */
  async pick(onlyPictures: boolean) {
    const answer = await this.files.pickFiles(this.page, onlyPictures).catch(() => ({ status: "refused" as const, reason: "unreadable" as const }));
    if (answer.status === "refused") return this.onrefused(answer.reason);
    await this.add(answer.files.map((file) => ({ name: file.fileName, size: file.byteCount, upload: file.upload })), undefined, !onlyPictures);
  }
}

/** The width inside whatever holds the place: the text column, or a table cell. */
function roomAt(view: EditorView, pos: number): number {
  const node = view.domAtPos(pos).node;
  if (!(node instanceof HTMLElement)) return 0;
  const { paddingLeft, paddingRight } = getComputedStyle(node);
  return node.clientWidth - (parseFloat(paddingLeft) || 0) - (parseFloat(paddingRight) || 0);
}

/** The newest step of undo becomes part of the batch's step, also when the student has typed in between. */
function join(stack: NonNullable<Group["step"]>[] | undefined, group: Group) {
  const top = stack?.at(-1);
  if (!stack || !top) return;
  const { step } = group;
  if (!step || step === top || !stack.includes(step)) return void (group.step = top);
  step.insertions = Y.mergeDeleteSets([step.insertions, top.insertions]);
  step.deletions = Y.mergeDeleteSets([step.deletions, top.deletions]);
  stack.pop();
}

/** The files of a paste or a drop. A folder says so now; its entry is gone after the event. */
export function sourcesOf(data: DataTransfer): Source[] {
  const items = [...data.items].filter((item) => item.kind === "file");
  const folders = items.map((item) => !!item.webkitGetAsEntry?.()?.isDirectory);
  return [...data.files].map((file, at) => ({ name: file.name, size: file.size, file, isFolder: folders[at] }));
}

/** The placeholders, and a paste of files. `render` draws a group; it returns what to undo when it goes. */
export const mediaUploads = (uploads: Uploads, render: (group: Group, dom: HTMLElement) => () => void) =>
  Extension.create({
    name: "mediaUploads",
    priority: 1_200,
    addProseMirrorPlugins() {
      uploads.editor = this.editor;
      const gone = new WeakMap<Element, () => void>();
      return [
        new Plugin({
          key,
          // Also run when only `editable` changes: then a lock has ended.
          view: () => ({ update: (view) => void (view.editable && uploads.isWaiting && queueMicrotask(() => uploads.retry())) }),
          state: {
            init: () => 0,
            apply(tr, version, _, { doc }) {
              if (tr.docChanged) for (const group of uploads.groups) group.pos = relocate(doc, group, tr.mapping.map(group.pos));
              return tr.getMeta(key) ? version + 1 : version;
            },
          },
          props: {
            decorations: ({ doc }) =>
              DecorationSet.create(
                doc,
                uploads.groups.filter((group) => group.isShown).map((group) =>
                  Decoration.widget(
                    group.pos,
                    () => {
                      const dom = document.createElement("div");
                      dom.className = "pending";
                      dom.contentEditable = "false";
                      group.dom = dom;
                      gone.set(dom, render(group, dom));
                      return dom;
                    },
                    { key: group.key, side: -1, stopEvent: () => true, ignoreSelection: true, destroy: (dom) => gone.get(dom as Element)?.() },
                  ),
                ),
              ),
            handleKeyDown: (view, event) => {
              const { selection } = view.state;
              if (!(selection instanceof NodeSelection) || event.ctrlKey || event.metaKey || event.altKey) return false;
              return !!(view.nodeDOM(selection.from) as { mediaKey?: (event: KeyboardEvent) => boolean } | null)?.mediaKey?.(event);
            },
            handleDOMEvents: {
              paste: (view: EditorView, event: ClipboardEvent) => {
                const data = event.clipboardData;
                if (!view.editable || !data || !takesFiles(data.files.length, data.getData("text/html"))) return false;
                event.preventDefault();
                const { selection } = view.state;
                // Over a selected block the paste goes after it.
                void uploads.add(sourcesOf(data), selection instanceof NodeSelection ? spotAt(view.state.doc, selection.to, view.state.schema.nodes.image, true) : undefined, false, { moves: false });
                return true;
              },
            },
          },
        }),
      ];
    },
  });
