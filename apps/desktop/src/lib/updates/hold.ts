// While the app is about to close nothing may be written into it (docs/specs/UPDATES.md §5.3). Without Svelte, for the tests.

type Field = { blur?: () => void; focus?: () => void; isConnected: boolean };
type Page = { activeElement: unknown; body: unknown; querySelectorAll: (selector: string) => Iterable<{ inert: boolean }> };

/** Takes the page out of the student's hands, and gives it back as it was. */
export class Hold {
  #page: Page;
  #field?: Field;
  #dialogs?: { inert: boolean }[];

  constructor(page: Page) {
    this.#page = page;
  }
  get isHeld() {
    return !!this.#dialogs;
  }
  take() {
    if (this.#dialogs) return;
    // Leaving the field also ends what an input method was composing; its last word then counts as typed.
    this.#field = this.#page.activeElement as Field | undefined;
    this.#field?.blur?.();
    this.#dialogs = [];
    this.cover();
  }
  /** Also for a dialog that opens while the page is held, as the late answer to an earlier click. */
  cover() {
    if (!this.#dialogs) return;
    // An open dialog is not reached by `inert` on the page behind it, nor are input methods and screen readers by refused keys.
    for (const dialog of this.#page.querySelectorAll("dialog[open]")) {
      if (dialog.inert) continue;
      dialog.inert = true;
      this.#dialogs.push(dialog);
    }
  }
  /** After the page itself is no longer inert. */
  give() {
    for (const dialog of this.#dialogs ?? []) dialog.inert = false;
    this.#dialogs = undefined;
    const isFree = this.#page.activeElement === this.#page.body;
    if (isFree && this.#field?.isConnected) this.#field.focus?.();
    this.#field = undefined;
  }
}
