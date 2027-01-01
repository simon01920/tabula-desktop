// What is asked of the open notes before the app ends: by Quit.svelte when the student quits, and by the updater before an installation
// (UPDATES.md §5.3, `beforeUpdate`). A note that is not stored reports itself: its form has `data-draft` (updates/drafts.ts).

export type OpenNote = {
  /** Ends a running composition, closes the batch and waits until all is acknowledged. False: something is not stored. */
  settle(): Promise<boolean>;
  /** While frozen nothing changes the document, wherever it comes from; afterwards the selection is the same. */
  freeze(isFrozen: boolean): void;
  readonly page: { title: string };
};
const open = new Set<OpenNote>();
/** Who holds the notes still. Quitting and an update can overlap, and neither lets go for the other. */
type Holder = "quit" | "update";
const holders = new Set<Holder>();

/** For as long as the note is open. Returns the function that ends it. */
export function guard(note: OpenNote): () => void {
  open.add(note);
  if (holders.size) note.freeze(true);
  return () => void open.delete(note);
}
export const settleNotes = async (): Promise<boolean> => (await Promise.all([...open].map((note) => note.settle()))).every(Boolean);
export function freezeNotes(holder: Holder, isHeld: boolean) {
  const wasFrozen = holders.size > 0;
  if (isHeld) holders.add(holder);
  else holders.delete(holder);
  if (wasFrozen !== holders.size > 0) for (const note of open) note.freeze(!wasFrozen);
}
/**
 * For `register` of updates/drafts.ts. The updater has taken the page out of the student's hands and left the field, but the last word of an
 * input method reaches the document only about 20 ms after that: freezing at once would throw it away and still call the note stored.
 */
export const beforeUpdate = (isLeaving: () => boolean) => ({
  async settle() {
    await new Promise((later) => setTimeout(later, 60));
    // Late, or given up meanwhile: then nobody would let the notes go again.
    if (!(await settleNotes()) || !isLeaving()) return;
    freezeNotes("update", true);
    await settleNotes();
  },
  /** Its form says so already; twice would be two notes. */
  isUnsaved: () => false,
});
/** Only after `settleNotes` was false: the titles of the notes that are open, to say which. */
export const openTitles = () => [...open].map((note) => note.page.title);

/** What Quit.svelte does with the answers. `ask`: the student decides, about the notes with these titles. */
type Ways = { answer: (answer: "heard" | "asking" | "quit" | "stay") => unknown; ask: (titles: string[]) => void };

/** Quitting (src-tauri/src/quit.rs): only when all is stored, or when the student says so. */
export class Leaving {
  #round = 0;
  #ways: Ways;
  #patience: number;
  /** `patience`: storage that does not answer must not keep the student waiting. */
  constructor(ways: Ways, patience = 8_000) {
    this.#ways = ways;
    this.#patience = patience;
  }
  #settled() {
    let late: ReturnType<typeof setTimeout>;
    return Promise.race([settleNotes(), new Promise<boolean>((done) => (late = setTimeout(() => done(false), this.#patience)))]).finally(() => clearTimeout(late));
  }
  begin() {
    this.#ways.answer("heard");
    return this.again();
  }
  async again() {
    const mine = ++this.#round;
    // An answer that comes after the student has decided, or to an older question, counts for nothing.
    const isStored = await this.#settled();
    if (mine !== this.#round) return;
    if (isStored) {
      freezeNotes("quit", true); // typing ends: nothing may be written between the last answer and the end
      const isAll = await this.#settled();
      if (mine !== this.#round) return;
      if (isAll) return void this.#ways.answer("quit");
      freezeNotes("quit", false);
    }
    this.#ways.answer("asking");
    this.#ways.ask(openTitles());
  }
  stay() {
    this.#round++;
    freezeNotes("quit", false);
    this.#ways.answer("stay");
  }
}
