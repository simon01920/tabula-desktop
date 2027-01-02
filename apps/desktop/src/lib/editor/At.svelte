<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Box } from "./note.svelte.ts";

  /**
   * A menu or small form beside a place in the text: under it, or above when there is more room. It takes the focus and closes
   * on Escape or a click elsewhere, by the browser's own popover. `passive`: the focus stays in the text (the slash menu).
   */
  let { box, label, role = "dialog", passive = false, bare = false, end = false, beside = false, onclose, onkeydown, children }: {
    box: Box;
    label: string;
    role?: "dialog" | "menu" | "group";
    passive?: boolean;
    /** Without a panel of its own: the content has several. */
    bare?: boolean;
    /** Aligned with the end of the place. */
    end?: boolean;
    /** Where it would cover the place, it stands beside it. */
    beside?: boolean;
    onclose: () => void;
    onkeydown?: (event: KeyboardEvent) => void;
    children: Snippet;
  } = $props();
  let node = $state<HTMLElement>();
  /** Where the content has put the top, once it has grown. */
  let held: number | undefined;
  let isAside = false;
  let movedAt = -Infinity;
  /** The five rows of suggestions less the one that is waited on: what a menu beside a word can grow by. */
  const ROOM = 4 * 33;

  function settle() {
    if (!node) return;
    const { offsetWidth: width, offsetHeight: height } = node;
    const [below, above] = [innerHeight - box.bottom - 14, box.top - 60];
    const own = height > below && above > below ? box.top - height - 6 : Math.min(box.bottom + 6, innerHeight - height - 8);
    // Beside the place from the start where there is room: a menu that then grows upwards does not cover it.
    isAside = beside && (box.right + 8 + width < innerWidth || box.left - width - 8 >= 8);
    // Low enough to grow upwards, where the window is high enough for that.
    const start = isAside ? Math.max(own, Math.min(54 + ROOM, innerHeight - height - 8)) : own;
    const top = Math.max(54, held === undefined ? start : Math.min(held, innerHeight - height - 8));
    const isOver = isAside || (beside && top < box.bottom && top + height > box.top);
    const left = isOver ? (box.right + 8 + width < innerWidth ? box.right + 8 : box.left - width - 8) : end ? box.right - width : box.left;
    node.style.left = `${Math.max(8, Math.min(left, innerWidth - width - 8))}px`;
    node.style.top = `${top}px`;
  }
  const show = (element: HTMLElement) => {
    element.showPopover();
    if (!passive) (element.querySelector<HTMLElement>("[data-first]") ?? element.querySelector<HTMLElement>("button, input, textarea") ?? element).focus();
    const observer = new ResizeObserver(settle);
    observer.observe(element);
    // The content says by how much it grew: the rows below what grew stay where they are, as far as the window allows.
    element.addEventListener("rise", (event) => {
      const [by, was] = [(event as CustomEvent<number>).detail, element.offsetTop];
      if (isAside) held = was - by;
      settle();
      if (Math.abs(element.offsetTop - was + by) > 1) movedAt = performance.now();
    });
    // A click that was aimed before the rows moved would take the wrong one.
    element.addEventListener("click", (event) => event.detail && performance.now() - movedAt < 300 && (event.stopPropagation(), event.preventDefault()), true);
    return () => observer.disconnect();
  };
  $effect(settle);
</script>

<svelte:window onresize={onclose} />

<div popover={passive ? "manual" : "auto"} {role} aria-label={label} tabindex="-1" class={{ bare }} bind:this={node} {@attach show} ontoggle={(event) => event.target === node && event.newState === "closed" && onclose()} {onkeydown}>{@render children()}</div>

<style>
  div { position: fixed; inset: auto; margin: 0; padding: 8px; max-width: calc(100vw - 16px); max-height: calc(100vh - 62px); overflow: auto; color: var(--text); background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--pop); outline: 0; }
  .bare { padding: 0; background: none; backdrop-filter: none; border: 0; border-radius: 0; box-shadow: none; overflow: visible; }
  div:popover-open { animation: appear 0.12s var(--out); }
  @keyframes appear { from { opacity: 0; transform: translateY(-4px); } }
</style>
