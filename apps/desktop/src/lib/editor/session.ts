// A note that is open for editing: key press → batch → stored → "Saved".
import * as Y from "yjs";
import { fromBase64, toBase64, type News, type NoteStore, type OpenedNote, type Operation, type WriteRefusal } from "./store.ts";

/** The root of the document. `tabula-notes` reads the same one. */
export const FIELD = "default";
/** The origin of everything that came from storage or another device; the rest is ours and has to be stored. */
const STORED = "stored";
/** The limits of one `write_note`: operations, and characters of base64 (16 MiB of bytes; well below it). */
const MOST = 32;
const LONGEST = 12_000_000;
/** Bytes of one operation, below the 8 MiB that `tabula-notes` takes. */
const LARGEST = 8_000_000;

/** `failed`: nothing is lost yet, and it is tried again. */
export type SaveState = "saved" | "saving" | "failed";
export type Listener = { onstate?: (state: SaveState) => void; onnews?: (news: News) => void; /** Trying again does not help. */ onstop?: (reason: WriteRefusal) => void };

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
  #waiting: Operation[] = [];
  #isEdit = false;
  #isQuiet = false;
  /** The page is gone for good, and with it the place for what is not stored. */
  #isGone = false;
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
    this.#timer ??= setTimeout(() => this.flush(), this.#wait);
  }
  #closeBatch() {
    clearTimeout(this.#timer);
    this.#timer = undefined;
    if (!this.#batch.length) return;
    // Updates of one session follow each other, so merging them leaves no gap.
    this.#waiting.push({ id: crypto.randomUUID(), update: toBase64(this.#batch.length === 1 ? this.#batch[0] : Y.mergeUpdates(this.#batch)), isEdit: this.#isEdit });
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
    this.#closeBatch();
    return (this.#sending ??= this.#drain().finally(() => (this.#sending = undefined)));
  }
  async #drain() {
    let isRenewed = false;
    while (this.#waiting.length) {
      let size = 0;
      const some = this.#waiting.slice(0, MOST).filter(({ update }, index) => (size += update.length) <= LONGEST || !index);
      const answer = await this.#store.writeNote(this.#id, this.#stored, some).catch(() => undefined);
      if (answer?.status === "stored") {
        this.#waiting.splice(0, Math.max(0, answer.stored - this.#stored));
        this.#stored = answer.stored;
        continue;
      }
      let reason = answer?.reason;
      // Rust has begun anew, or the two disagree about what was sent. Once: a second time it would not help either.
      if (reason && /^(sessionEnded|gap|idReused|malformed)$/.test(reason) && !isRenewed) {
        const stop = await this.#renew().catch(() => reason);
        if (!stop) {
          isRenewed = true;
          continue;
        }
        reason = stop;
      }
      this.#isGone = reason === "pageMissing";
      this.#set("failed");
      if (reason === "pageMissing" || reason === "readOnly" || reason === "pageDeleted") this.listener.onstop?.(reason);
      if (!this.#isGone) this.#timer ??= setTimeout(() => this.flush(), Math.max(1_000, this.#wait));
      return;
    }
    // Typed while it was being stored: that has its own timer.
    this.#set(this.#batch.length ? "saving" : "saved");
  }
  /** A new session: the document takes in what is stored, and one operation holds all that is not. */
  async #renew(): Promise<WriteRefusal | undefined> {
    const opened = await this.#store.openNote(this.#page);
    if (opened.status !== "editor") return opened.status === "notFound" ? "pageMissing" : "readOnly";
    const there = new Y.Doc();
    for (const update of opened.updates) Y.applyUpdate(there, fromBase64(update));
    this.#take(opened.updates);
    // The batch that has begun since is in the document too, so it is in here.
    [this.#batch, this.#size] = [[], 0];
    clearTimeout(this.#timer);
    this.#timer = undefined;
    const isEdit = this.#isEdit || this.#waiting.some((item) => item.isEdit);
    this.#isEdit = false;
    this.#waiting = [{ id: crypto.randomUUID(), update: toBase64(Y.encodeStateAsUpdate(this.doc, Y.encodeStateVector(there))), isEdit }];
    there.destroy();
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
      if (this.state === "failed") return false;
    }
    return true;
  }
  /** Whether everything was stored. When not, the session goes on trying, and `close` can be called again. */
  async close(): Promise<boolean> {
    const isStored = await this.settle();
    if (!isStored && !this.#isGone) return false;
    clearTimeout(this.#timer);
    this.#stop?.();
    this.doc.destroy();
    this.#store.closeNote(this.#id).catch(() => {}); // also writes the last `lastEditedAt`
    return isStored;
  }
}
