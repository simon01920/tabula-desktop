<script lang="ts">
  import { tick, type Snippet } from "svelte";

  /**
   * A menu (`role="menu"`: arrow keys, Home, End, first letter) or a small dialog (Tab stays inside).
   * The browser's own popover gives the top layer, Escape, closing on an outside click and focus back to the opener.
   * `above`: a selector for what it stands above, when that is not the opener. `calm`: the focus starts on the popover
   * itself, not on its first button, and comes back there when the content changes under it.
   */
  let { label, lang, role = "dialog", at = "below", width, above, calm = false, trigger, children }: {
    label: string;
    /** For a label that is an English stand-in. */
    lang?: string;
    role?: "menu" | "dialog";
    at?: "below" | "below-end" | "above";
    width?: number;
    above?: string;
    calm?: boolean;
    /** Spread the attributes on a button. Without one it opens by `openAt` only. */
    trigger?: Snippet<[{ popovertarget: string; "aria-haspopup": "menu" | "dialog"; "aria-expanded": boolean }]>;
    children: Snippet<[() => void]>;
  } = $props();
  const id = $props.id();
  let node = $state<HTMLElement>();
  let open = $state(false);

  /** The place of the pointer, for a menu without a button. */
  let point: { x: number; y: number } | undefined;
  export function openAt(x: number, y: number) {
    point = { x, y };
    node?.showPopover();
  }
  export const hide = () => node?.hidePopover();

  const stops = () => [...node!.querySelectorAll<HTMLElement>(role === "menu" ? '[role^="menuitem"]' : 'a[href], button:not([tabindex="-1"]), input, select, textarea, summary')].filter((item) => !item.matches(":disabled"));
  const close = () => node?.hidePopover();
  function place() {
    const from = (above ? document.querySelector(above) : document.querySelector(`[popovertarget="${id}"]`))?.getBoundingClientRect();
    if (!node) return;
    if (point) {
      // Turned to the other side of the pointer where it would not fit.
      const { x, y } = point;
      node.style.left = `${Math.max(8, x + node.offsetWidth > innerWidth - 8 ? x - node.offsetWidth : x)}px`;
      node.style.top = `${Math.max(8, y + node.offsetHeight > innerHeight - 8 ? Math.min(y - node.offsetHeight, innerHeight - node.offsetHeight - 8) : y)}px`;
      return;
    }
    if (!from) return;
    const left = at === "below-end" ? from.right - node.offsetWidth : from.left;
    node.style.left = `${Math.max(8, Math.min(left, innerWidth - node.offsetWidth - 8))}px`;
    const top = at === "above" ? from.top - node.offsetHeight - (above ? 11 : 6) : from.bottom + 6;
    node.style.top = `${Math.max(8, Math.min(top, innerHeight - node.offsetHeight - 8))}px`;
  }
  async function ontoggle(event: ToggleEvent) {
    open = event.newState === "open";
    if (!open) return;
    await tick(); // the content is only there while it is open
    place();
    (calm ? node : stops()[0])?.focus({ preventScroll: true });
  }
  /** The button that had the focus is gone, and the size may be another. */
  const settle = (inner: HTMLElement) => {
    if (!calm) return;
    const observer = new MutationObserver(() => {
      place();
      if (document.activeElement === document.body) node?.focus({ preventScroll: true });
    });
    observer.observe(inner, { childList: true, subtree: true, characterData: true, attributeFilter: ["open"] });
    return () => observer.disconnect();
  };
  function onkeydown(event: KeyboardEvent) {
    const all = stops();
    const here = all.indexOf(document.activeElement as HTMLElement);
    let to = -1;
    if (role === "menu") {
      if (event.key === "ArrowDown") to = (here + 1) % all.length;
      else if (event.key === "ArrowUp") to = (here - 1 + all.length) % all.length;
      else if (event.key === "Home") to = 0;
      else if (event.key === "End") to = all.length - 1;
      else if (event.key === "Tab") return close();
      else if (event.key.length === 1 && event.key !== " " && !event.ctrlKey && !event.altKey && !event.metaKey) {
        const starts = (item: HTMLElement) => item.textContent.trim().toLowerCase().startsWith(event.key.toLowerCase());
        to = all.findIndex((item, index) => index > here && starts(item));
        if (to < 0) to = all.findIndex(starts);
      }
    } else if (event.key === "Tab" && all.length) {
      if (event.shiftKey && here <= 0) to = all.length - 1;
      else if (!event.shiftKey && here === all.length - 1) to = 0;
    }
    if (to < 0) return;
    event.preventDefault();
    all[to]?.focus();
  }
</script>

<svelte:window onresize={() => open && place()} />

{@render trigger?.({ popovertarget: id, "aria-haspopup": role, "aria-expanded": open })}
<div {id} popover="auto" {role} {lang} aria-label={label} tabindex="-1" class={[at, { calm }]} bind:this={node} style:width={width ? `${width}px` : undefined} {ontoggle} {onkeydown}>
  {#if open}{#if calm}<span {@attach settle}>{@render children(close)}</span>{:else}{@render children(close)}{/if}{/if}
</div>

<style>
  div { position: fixed; inset: auto; margin: 0; padding: 8px; min-width: min(200px, calc(100vw - 16px)); max-width: calc(100vw - 16px); max-height: calc(100vh - 16px); overflow: auto; color: var(--text); background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--pop); outline: 0; }
  .calm { padding: 16px; background: color-mix(in srgb, var(--card) 97%, transparent); }
  .calm:focus-visible { outline: 2px solid var(--ink); outline-offset: -2px; }
  span { display: contents; }
  div:popover-open { --from: -4px; animation: appear 0.12s var(--out); }
  .above:popover-open { --from: 4px; }
  @keyframes appear { from { opacity: 0; transform: translateY(var(--from)); } }
</style>
