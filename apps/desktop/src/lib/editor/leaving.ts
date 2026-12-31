// What the updater asks of the editor before the app is closed and started again (UPDATES.md §5.3). It imports nothing, and nothing of the
// updates is imported here: whoever wires the two calls `settleNotes` when the preparation begins, before `drafts()` is asked, and
// `freezeNotes` whenever `updates.isLeaving` changes. A note that is not stored reports itself: its form has `data-draft` (updates/drafts.ts).

export type OpenNote = {
  /** Ends a running composition, closes the batch and waits until all is acknowledged. False: something is not stored. */
  settle(): Promise<boolean>;
  /** While frozen nothing changes the document, wherever it comes from; afterwards the selection is the same. */
  freeze(isFrozen: boolean): void;
};
const open = new Set<OpenNote>();
let isFrozen = false;

/** For as long as the note is open. Returns the function that ends it. */
export function guard(note: OpenNote): () => void {
  open.add(note);
  if (isFrozen) note.freeze(true);
  return () => void open.delete(note);
}
export const settleNotes = async (): Promise<boolean> => (await Promise.all([...open].map((note) => note.settle()))).every(Boolean);
export function freezeNotes(isLeaving: boolean) {
  if (isLeaving === isFrozen) return;
  isFrozen = isLeaving;
  for (const note of open) note.freeze(isLeaving);
}
