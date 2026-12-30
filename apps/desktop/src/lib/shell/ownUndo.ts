/**
 * Ctrl+Z belongs to a text field only while the field has something of its own to undo: the student typed into it, and what
 * it holds is still what they typed last. When the app changed or emptied it since, its history is gone, and Ctrl+Z takes
 * back the last edit of the planner.
 */
export class OwnUndo {
  #typed = new WeakMap<object, string | undefined>();
  typed(field: { value?: string }) {
    this.#typed.set(field, field.value);
  }
  has(field: { value?: string }) {
    return this.#typed.has(field) && this.#typed.get(field) === field.value;
  }
}
