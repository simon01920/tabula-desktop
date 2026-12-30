<script lang="ts">
  import { tick, type Snippet } from "svelte";

  /**
   * A menu (`role="menu"`: arrow keys, Home, End, first letter) or a small dialog (Tab stays inside).
   * The browser's own popover gives the top layer, Escape, closing on an outside click and focus back to the opener.
   */
  let { label, role = "dialog", at = "below", width, trigger, children }: {
    label: string;
    role?: "menu" | "dialog";
    at?: "below" | "below-end" | "above";
    width?: number;
    /** Spread the attributes on a button. */
    trigger: Snippet<[{ popovertarget: string; "aria-haspopup": "menu" | "dialog"; "aria-expanded": boolean }]>;
    children: Snippet<[() => void]>;
  } = $props();
  const id = $props.id();
  let node = $state<HTMLElement>();
  let open = $state(false);

  const stops = () => [...node!.querySelectorAll<HTMLElement>(role === "menu" ? '[role^="menuitem"]' : 'a[href], button:not([tabindex="-1"]), input, select, textarea')].filter((item) => !item.matches(":disabled"));
  const close = () => node?.hidePopover();
  function place() {
    const from = document.querySelector(`[popovertarget="${id}"]`)?.getBoundingClientRect();
    if (!node || !from) return;
    const left = at === "below-end" ? from.right - node.offsetWidth : from.left;
    node.style.left = `${Math.max(8, Math.min(left, innerWidth - node.offsetWidth - 8))}px`;
    const top = at === "above" ? from.top - node.offsetHeight - 6 : from.bottom + 6;
    node.style.top = `${Math.max(8, Math.min(top, innerHeight - node.offsetHeight - 8))}px`;
  }
  async function ontoggle(event: ToggleEvent) {
    open = event.newState === "open";
    if (!open) return;
    await tick(); // the content is only there while it is open
    place();
    stops()[0]?.focus({ preventScroll: true });
  }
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

{@render trigger({ popovertarget: id, "aria-haspopup": role, "aria-expanded": open })}
<div {id} popover="auto" {role} aria-label={label} tabindex="-1" class={at} bind:this={node} style:width={width ? `${width}px` : undefined} {ontoggle} {onkeydown}>
  {#if open}{@render children(close)}{/if}
</div>

<style>
  div { position: fixed; inset: auto; margin: 0; padding: 8px; min-width: min(200px, calc(100vw - 16px)); max-width: calc(100vw - 16px); max-height: calc(100vh - 16px); overflow: auto; color: var(--text); background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--pop); outline: 0; }
  @media (prefers-reduced-motion: no-preference) {
    div:popover-open { --from: -4px; animation: appear 0.12s var(--out); }
    .above:popover-open { --from: 4px; }
    @keyframes appear { from { opacity: 0; transform: translateY(var(--from)); } }
  }
</style>
