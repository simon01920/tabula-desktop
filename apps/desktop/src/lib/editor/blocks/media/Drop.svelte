<script lang="ts">
  import { t } from "../../../i18n/index.svelte";
  import type { Note } from "../../note.svelte.ts";
  import { sourcesOf, spotAt, type Spot } from "./uploads.svelte.ts";

  /** Files over the page sheet: a line where they will land, a ring around the sheet, and the drop itself (DESIGN_SYSTEM §8.26). */
  let { note, host }: { note: Note; host: HTMLElement } = $props();
  let line = $state.raw<{ label: string }>();
  let node = $state<HTMLElement>();
  let said = $state("");
  // "Copied" and a refusal are said politely; the progress is not.
  $effect(() => {
    if (note.uploads) note.uploads.onsay = (what, job) => (said = what === "copied" ? `${job.source.name}: ${t("media.copied")}` : `${job.source.name}: ${t(`media.refused.${job.reason}`, "")}`);
  });

  /** Between two blocks, by the half of the block that is under the pointer. */
  function target(event: DragEvent): { spot: Spot; left: number; top: number; width: number } | undefined {
    const { editor } = note;
    if (!editor || note.locked || !note.uploads) return;
    const { view, state } = editor;
    const column = view.dom.getBoundingClientRect();
    const blocks = [...view.dom.children].filter((item) => item.getClientRects().length && !item.matches(".pending"));
    const found = view.posAtCoords({ left: Math.min(Math.max(event.clientX, column.left + 20), column.right - 20), top: event.clientY });
    const type = state.schema.nodes.image;
    // Above or below everything: the ends.
    const last = blocks.at(-1)?.getBoundingClientRect();
    const pos = found ? (found.inside >= 0 ? found.inside : found.pos) : last && event.clientY > last.bottom ? state.doc.content.size : 0;
    const before = spotAt(state.doc, pos, type, false);
    const dom = view.nodeDOM(before.pos);
    const box = dom instanceof HTMLElement ? dom.getBoundingClientRect() : (last ?? column);
    const isAfter = event.clientY > box.top + box.height / 2;
    return { spot: isAfter ? spotAt(state.doc, pos, type, true) : before, left: column.left, width: column.width, top: isAfter ? box.bottom + 5 : box.top - 5 };
  }
  function label(data: DataTransfer) {
    const items = [...data.items].filter((item) => item.kind === "file");
    if (items.length > 1) return t("media.lands.files", items.length);
    return t(items[0]?.type.startsWith("image/") ? "media.lands.picture" : "media.lands.file");
  }
  const listen = (element: HTMLElement) => {
    const sheet = (element.closest(".paper") ?? element) as HTMLElement;
    const leave = () => {
      line = undefined;
      sheet.classList.remove("dropping");
    };
    function over(event: DragEvent) {
      if (!event.dataTransfer?.types.includes("Files")) return;
      // Neither the editor's own drop line nor the window, which refuses files elsewhere.
      event.preventDefault();
      event.stopPropagation();
      const to = target(event);
      event.dataTransfer.dropEffect = to ? "copy" : "none";
      if (!to) return leave();
      sheet.classList.add("dropping");
      line = { label: label(event.dataTransfer) };
      node?.showPopover();
      if (node) Object.assign(node.style, { left: `${to.left}px`, top: `${to.top - 14}px`, width: `${to.width}px` });
    }
    function drop(event: DragEvent) {
      if (!event.dataTransfer?.types.includes("Files")) return;
      event.preventDefault();
      event.stopPropagation();
      const to = target(event);
      leave();
      if (to) void note.uploads!.add(sourcesOf(event.dataTransfer), to.spot, false, { from: { x: event.clientX, y: event.clientY } });
    }
    const out = (event: DragEvent) => sheet.contains(event.relatedTarget as Node | null) || leave();
    sheet.addEventListener("dragenter", over, true);
    sheet.addEventListener("dragover", over, true);
    sheet.addEventListener("drop", drop, true);
    sheet.addEventListener("dragleave", out);
    return () => {
      leave();
      sheet.removeEventListener("dragenter", over, true);
      sheet.removeEventListener("dragover", over, true);
      sheet.removeEventListener("drop", drop, true);
      sheet.removeEventListener("dragleave", out);
    };
  };
  $effect(() => listen(host));
  $effect(() => {
    if (!line && node?.matches(":popover-open")) node.hidePopover();
  });
</script>

<span class="said" role="status">{said}</span>
<div class="dropline" popover="manual" aria-hidden="true" bind:this={node}>
  <i class="ring"></i><i class="bar"></i><span>{line?.label}</span>
</div>

<style>
  .said { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
</style>
