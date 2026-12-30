/** The forms that hold something the student has not saved yet: Dialog.svelte and QuickAdd.svelte mark them. */
export const drafts = () => [...document.querySelectorAll<HTMLFormElement>("form[data-draft]")];
/** Sends them. Whether all were saved; one that was refused stays open and says why. */
export async function saveDrafts() {
  for (const form of drafts()) {
    form.requestSubmit();
    for (let i = 0; form.isConnected && form.dataset.draft !== undefined; i++) {
      if (i > 30 || form.querySelector("[role=alert], [aria-invalid=true]")) return false;
      await new Promise((done) => setTimeout(done, 100));
    }
  }
  return true;
}
