// The block in the editor and in a note that is only read: one component, so that both look alike.
import type { NodeViewRenderer } from "@tiptap/core";
import { mount, unmount } from "svelte";
import type { Note } from "../../note.svelte.ts";
import Embed from "./Embed.svelte";
import { doors } from "./embeds.svelte.ts";

/** What is set on the document's side. `pos` and `note`: only in the editor; without them it is a card that opens the browser. */
export type Shown = { attrs: Record<string, unknown>; isSelected: boolean; note?: Note; pos?: () => number | undefined };

export function embedCard(attrs: Record<string, unknown>): HTMLElement {
  const dom = Object.assign(document.createElement("div"), { className: "embed" });
  // Never taken out again: without a note it listens to nothing outside itself.
  mount(Embed, { target: dom, props: { shown: { attrs, isSelected: false } } });
  return dom;
}

export const embedView = (note: Note): NodeViewRenderer => ({ node, getPos }) => {
  const dom = Object.assign(document.createElement("div"), { className: "embed" });
  const shown = $state<Shown>({ attrs: node.attrs, isSelected: false, note, pos: getPos });
  const app = mount(Embed, { target: dom, props: { shown } });
  doors.set(dom, () => app.enter());
  const select = (isSelected: boolean) => {
    shown.isSelected = isSelected;
    dom.classList.toggle("ProseMirror-selectednode", isSelected);
    dom.draggable = isSelected;
  };
  return {
    dom,
    ignoreMutation: () => true,
    // The frame must not load again because a title came in. Another block gets a view of its own.
    update(next) {
      if (next.type !== node.type || (shown.attrs.blockId && next.attrs.blockId !== shown.attrs.blockId)) return false;
      shown.attrs = next.attrs;
      return true;
    },
    selectNode: () => select(true),
    deselectNode: () => select(false),
    // Drags are the note's, and a press selects the block; the rest belongs to the buttons in it.
    stopEvent: (event) => !/^(dr[ao]|mousedown$)/.test(event.type) || !!(event.target as Element).closest?.("[data-own], iframe"),
    destroy: () => void unmount(app),
  };
};
