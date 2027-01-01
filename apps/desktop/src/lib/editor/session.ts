// A note that is open for editing: key press → batch → stored → "Saved".
import * as Y from "yjs";
import type { EditAnswer } from "../bindings/EditAnswer";
import type { WriteRefusal } from "../bindings/WriteRefusal";
import { fromBase64, toBase64, type News, type NoteStore, type NoteTask, type OpenedNote, type Operation } from "./store.ts";

/** The root of the document. `tabula-notes` reads the same one. */
export const FIELD = "default";
/** The origin of everything that came from storage or another device; the rest is ours and has to be stored. */
const STORED = "stored";
/** The limits of one `write_note`: operations, and characters of base64 (16 MiB of bytes; well below it). */
const MOST = 32;
const LONGEST = 12_000_000;
/** Bytes of one operation, below the 8 MiB that `tabula-notes` takes. */
const LARGEST = 8_000_000;

/** Why trying again does not help. `invalid`: storage calls the request itself wrong. `pageDeleted` alone can still change: by a restore. */
export type Stop = WriteRefusal | "invalid";
/** After the task and its block were sent. `refused`: neither is stored, and the block has to be taken out again. */
export type TaskAnswer = { status: "stored"; answer?: EditAnswer } | { status: "refused"; answer?: EditAnswer };
/** `task`: this operation holds the block of a new task and goes with it, by itself. */
type Waiting = Operation & { task?: NoteTask & { takeOut: () => void; done: (answer: TaskAnswer) => void } };

/** `failed`: nothing is lost yet, and unless it is over it is tried again. */
export type SaveState = "saved" | "saving" | "failed";
export type Listener = { onstate?: (state: SaveState) => void; onnews?: (news: News) => void; onstop?: (reason: Stop) => void };

/** The block with this ID, in the shared document. */
export function blockOf(doc: Y.Doc, id: string): Y.XmlElement | undefined {
  for (const node of doc.getXmlFragment(FIELD).createTreeWalker((node) => node instanceof Y.XmlElement)) if ((node as Y.XmlElement).getAttribute("blockId") === id) return node as Y.XmlElement;
}

export class NoteSession {
  readonly doc = new Y.Doc();
  state: SaveState = "saved";
  #store: NoteStore;
  #page: string;
  /** Another one when the page is opened again before everything was stored (note.svelte.ts). */
  listener: Listener;
  #wait: number;
  #id: string;
  /** How many operations of this session are on the disk. */
  #stored = 0;
  #batch: Uint8Array[] = [];
  #size = 0;
  /** Not acknowledged yet, in order. A failed one is sent again as it is, under the same ID. */
  #waiting: Waiting[] = [];
  #isEdit = false;
  #isQuiet = false;
  /** Nothing is sent any more. What is not stored stays in the document, and the session stays "failed". */
  isOver = false;
  #timer?: ReturnType<typeof setTimeout>;
  #sending?: Promise<void>;
  #stop?: () => void;
  /** While it is not undefined, what comes from outside waits here. */
  #held?: News[];

  constructor(store: NoteStore, page: string, opened: Extract<OpenedNote, { status: "editor" }>, listener: Listener = {}, wait = 100) {
    this.#store = store;
    this.#page = page;
    this.listener = listener;
    this.#wait = wait;
    this.#id = opened.session;
    this.#take(opened.updates);
    // Also what the editor's binding writes by itself while a remote change is applied (spike, defect 9).
    this.doc.on("update", (update: Uint8Array, origin: unknown) => {
      if (origin !== STORED) this.#queue(update);
    });
    this.#stop = store.subscribe?.(page, (news) => this.receive(news));
  }

  #take(updates: string[]) {
    this.doc.transact(() => {
      for (const update of updates) Y.applyUpdate(this.doc, fromBase64(update), STORED);
    }, STORED);
  }
  #set(state: SaveState) {
    if (state === this.state) return;
    this.state = state;
    this.listener.onstate?.(state);
  }
  #queue(update: Uint8Array) {
    if (this.#size + update.length > LARGEST) this.#closeBatch();
    this.#size += update.length;
    this.#batch.push(update);
    this.#isEdit ||= !this.#isQuiet;
    if (this.state === "saved") this.#set("saving");
    if (!this.isOver) this.#timer ??= setTimeout(() => this.flush(), this.#wait);
  }
  #closeBatch(task?: Waiting["task"]) {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    if (!this.#batch.length) return;
    // Updates of one session follow each other, so merging them leaves no gap.
    this.#waiting.push({ id: crypto.randomUUID(), update: toBase64(this.#batch.length === 1 ? this.#batch[0] : Y.mergeUpdates(this.#batch)), isEdit: this.#isEdit, task });
    [this.#batch, this.#size, this.#isEdit] = [[], 0, false];
  }
  /** What `run` changes is stored, but is no edit of the student's. */
  quietly = (run: () => void) => {
    this.#isQuiet = true;
    try {
      run();
    } finally {
      this.#isQuiet = false;
    }
  };
  /** Sends everything. Resolves when it is stored, or when it could not be this time. */
  flush(): Promise<void> {
    if (this.isOver) return Promise.resolve();
    this.#closeBatch();
    return (this.#sending ??= this.#drain().finally(() => (this.#sending = undefined)));
  }
  /**
   * `insert` puts in the block of a new task. The two are stored together or not at all; without an answer they are sent again, and the
   * task is made once. `takeOut` takes the block out again when it is refused. Undefined: `insert` did nothing, or nothing can be stored
   * now.
   */
  createTask(task: NoteTask, insert: () => boolean, takeOut: () => void): Promise<TaskAnswer> | undefined {
    if (this.isOver || this.#held) return;
    this.#closeBatch(); // what was typed before is no part of it
    if (!insert() || !this.#batch.length) return;
    return new Promise((done) => {
      this.#closeBatch({ ...task, takeOut, done });
      void this.flush();
    });
  }
  #send(some: Waiting[]) {
    const [{ task, ...first }] = some;
    const operations = some.map(({ id, update, isEdit }) => ({ id, update, isEdit }));
    if (!task) return this.#store.writeNote(this.#id, this.#stored, operations);
    const { taskId, pageId, blockId, form } = task;
    return this.#store.createNoteTask(this.#id, this.#stored, first, { taskId, pageId, blockId, form });
  }
  async #drain() {
    let isRenewed = false;
    while (this.#waiting.length) {
      let size = 0;
      const [first] = this.#waiting;
      const alone = this.#waiting.findIndex((item) => item.task);
      const most = first.task ? 1 : alone < 0 ? MOST : Math.min(alone, MOST);
      const some = this.#waiting.slice(0, most).filter(({ update }, index) => (size += update.length) <= LONGEST || !index);
      const answer = await this.#send(some).catch((error: { code?: string } | undefined) => ({ status: "failed" as const, code: error?.code }));
      if (answer.status === "stored") {
        this.#waiting.splice(0, Math.max(0, answer.stored - this.#stored));
        this.#stored = answer.stored;
        if ("task" in answer) first.task?.done({ status: "stored", answer: { status: "saved", ...answer.task } });
        continue;
      }
      const giveUp = (answer?: EditAnswer) => {
        const { task } = first;
        first.task = undefined;
        task?.takeOut();
        this.#closeBatch(); // the bytes of both still go, in one call: Yjs has used up their numbers
        task?.done({ status: "refused", answer });
      };
      if (answer.status === "taskRefused") {
        giveUp(answer.answer);
        continue;
      }
      let reason: Stop | undefined = answer.status === "refused" ? answer.reason : answer.code === "invalidArgument" || answer.code === "notFound" ? "invalid" : undefined;
      if (first.task && (reason === "invalid" || reason === "idReused")) {
        giveUp();
        continue;
      }
      // Rust has begun anew: that can always happen again. Or the two disagree about what was sent: then trying a second time does not help.
      const isEnded = reason === "sessionEnded" || reason === "gap";
      const isApart = isEnded || reason === "idReused" || reason === "malformed";
      // Not while held: the document would take in what the editor must not show yet.
      if (isApart && !isRenewed && !this.#held) {
        const stop = await this.#renew(isEnded).catch(() => "again" as const);
        if (!stop) {
          isRenewed = true;
          continue;
        }
        reason = stop === "again" ? undefined : stop;
      }
      const mayChange = reason === "pageDeleted" || reason === "sessionEnded" || reason === "gap" || (isApart && !!this.#held);
      this.isOver = !!reason && !mayChange;
      this.#set("failed");
      if (this.isOver) for (const item of this.#waiting) item.task?.done({ status: "refused" });
      if (this.isOver || reason === "pageDeleted") this.listener.onstop?.(reason!);
      if (!this.isOver) this.#timer ??= setTimeout(() => this.flush(), Math.max(1_000, this.#wait));
      return;
    }
    // Typed while it was being stored: that has its own timer.
    this.#set(this.#batch.length ? "saving" : "saved");
  }
  /**
   * A new session: the document takes in what is stored. `asTheyAre`: what waits goes again under its own IDs, by which storage knows what
   * it has already. Else one operation holds all that is not stored, and a homework among it is taken out: it has to go by itself.
   */
  async #renew(asTheyAre: boolean): Promise<WriteRefusal | undefined> {
    const opened = await this.#store.openNote(this.#page);
    if (opened.status !== "editor") return opened.status === "notFound" ? "pageMissing" : "readOnly";
    this.#take(opened.updates);
    if (!asTheyAre) {
      const there = new Y.Doc();
      for (const update of opened.updates) Y.applyUpdate(there, fromBase64(update));
      for (const { task } of this.#waiting) {
        if (!task) continue;
        const isThere = !!blockOf(there, task.blockId); // then its task is too, and only the answer got lost
        if (!isThere) task.takeOut();
        task.done(isThere ? { status: "stored" } : { status: "refused" });
      }
      // The batch that has begun since is in the document too, so it is in here.
      const isEdit = this.#isEdit || this.#waiting.some((item) => item.isEdit);
      [this.#batch, this.#size, this.#isEdit] = [[], 0, false];
      clearTimeout(this.#timer);
      this.#timer = undefined;
      this.#waiting = [{ id: crypto.randomUUID(), update: toBase64(Y.encodeStateAsUpdate(this.doc, Y.encodeStateVector(there))), isEdit }];
      there.destroy();
    }
    this.#store.closeNote(this.#id).catch(() => {});
    [this.#id, this.#stored] = [opened.session, 0];
  }
  /** The batch is closed first: what is typed later was written with this in sight. */
  receive(news: News) {
    if (this.#held) return void this.#held.push(news);
    if (news.updates.length) {
      this.#closeBatch();
      this.#take(news.updates);
      if (this.#waiting.length) void this.flush();
    }
    this.listener.onnews?.(news);
  }
  /** While held, nothing from outside changes the document; afterwards it comes in, in its order. */
  hold(isHeld: boolean) {
    if (isHeld) return void (this.#held ??= []);
    const waiting = this.#held ?? [];
    this.#held = undefined;
    for (const news of waiting) this.receive(news);
  }
  /** Until everything is acknowledged. False when something could not be stored. */
  async settle(): Promise<boolean> {
    while (this.#batch.length || this.#waiting.length) {
      await this.flush();
      if (this.state === "failed" || this.isOver) return false;
    }
    return true;
  }
  /** Whether everything was stored. When not, the session goes on trying, and `close` can be called again. */
  async close(): Promise<boolean> {
    if (!(await this.settle())) return false;
    this.abandon();
    return true;
  }
  /** Also when something is not stored: that is lost then. */
  abandon() {
    clearTimeout(this.#timer);
    this.#stop?.();
    this.isOver = true;
    this.doc.destroy();
    this.#store.closeNote(this.#id).catch(() => {}); // also writes the last `lastEditedAt`
  }
}
