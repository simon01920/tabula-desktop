// `image` and `fileAttachment` in the editor. Each is a component of its own.
import type { NodeViewRenderer } from "@tiptap/core";
import { mount, unmount } from "svelte";
import type { Note } from "../../note.svelte.ts";
import { Block, know } from "./block.svelte.ts";
import Media from "./Media.svelte";
import Pending from "./Pending.svelte";
import { stage } from "./stage.ts";
import { mediaUploads, type Group, type Uploads } from "./uploads.svelte.ts";

/** What the plugin of the uploads gives the keys of a selected block to. */
export type MediaDom = HTMLElement & { mediaKey?: (event: KeyboardEvent) => boolean };

export { recordsOf } from "./block.svelte.ts";

export function mediaViews(note: Note): Record<"image" | "fileAttachment", NodeViewRenderer> {
  const view: NodeViewRenderer = ({ node, getPos }) => {
    const dom: MediaDom = document.createElement("div");
    dom.className = node.type.name === "image" ? "picture media" : "file media";
    const block = new Block(note, node, dom, getPos);
    dom.mediaKey = (event) => !!block.onkey?.(event);
    // Now, not in the component's first effect: the editor waits for it before it shows the note.
    void block.load();
    const app = mount(Media, { target: dom, props: { block } });
    return {
      dom,
      selectNode: () => (dom.classList.add("ProseMirror-selectednode"), (block.selected = true)),
      deselectNode: () => (dom.classList.remove("ProseMirror-selectednode"), (block.selected = false)),
      update(next) {
        if (next.type !== node.type) return false;
        block.node = next;
        return true;
      },
      // What is done on a control is the control's; dragging the block stays the editor's.
      stopEvent: (event) => !/^(drag|drop)/.test(event.type) && !!(event.target as Element).closest?.("[data-ctl]"),
      ignoreMutation: () => true,
      destroy: () => void unmount(app),
    };
  };
  return { image: view, fileAttachment: view };
}

export function mediaExtension(uploads: Uploads, note: Note) {
  uploads.stage = stage((file) => know(note, file));
  return mediaUploads(uploads, (group: Group, dom: HTMLElement) => {
    const app = mount(Pending, { target: dom, props: { group, uploads } });
    return () => void unmount(app);
  });
}
