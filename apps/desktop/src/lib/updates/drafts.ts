/**
 * An editor that saves by itself, for as long as it is open. Before Tabula closes for an update it is asked to finish; from then on
 * until "isLeaving" of the updates is false again it accepts no change from any source.
 */
export type Editor = {
  /** Ends a running composition, closes its batch and resolves when Rust has everything. A failure shows in `isUnsaved`. */
  settle: () => Promise<unknown>;
  isUnsaved: () => boolean;
};
const editors = new Set<Editor>();
/** Gives a function that takes it out again. */
export function register(editor: Editor) {
  editors.add(editor);
  return () => void editors.delete(editor);
}

/** Resolves when every editor has saved, or after `limit` milliseconds: `drafts` then tells what is not. */
export async function settled(limit: number) {
  if (!editors.size) return;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise((done) => (timer = setTimeout(done, Math.max(0, limit))));
  await Promise.race([Promise.allSettled([...editors].map(async (editor) => editor.settle())), late]);
  clearTimeout(timer);
}

// Not in the picture of a page that leaves (Frame.svelte).
const forms = () => [...document.querySelectorAll<HTMLFormElement>("form[data-draft]:not(.outgoing form)")];
const unsaved = () =>
  [...editors].filter((editor) => {
    try {
      return editor.isUnsaved();
    } catch {
      return true; // it cannot tell: better one question too many than something lost
    }
  });
/** What the student has not saved yet: forms, which Dialog.svelte and QuickAdd.svelte mark, and editors. */
export const drafts = (): object[] => [...forms(), ...unsaved()];

/** Saves them. Whether all were saved; a form that was refused stays open and says why. */
export async function saveDrafts() {
  for (const form of forms()) {
    form.requestSubmit();
    for (let i = 0; form.isConnected && form.dataset.draft !== undefined; i++) {
      if (i > 30 || form.querySelector("[role=alert], [aria-invalid=true]")) return false;
      await new Promise((done) => setTimeout(done, 100));
    }
  }
  await settled(10_000);
  return !unsaved().length;
}
