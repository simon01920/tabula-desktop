<script lang="ts">
  /** One for the whole window. It shows the `data-tip` of what is pointed at or focused with the keyboard. */
  let node = $state<HTMLElement>();
  let timer: ReturnType<typeof setTimeout>;
  let hiddenAt = 0;
  let from: Element | null = null;

  function hide() {
    clearTimeout(timer);
    from = null;
    if (!node?.matches(":popover-open")) return;
    node.hidePopover();
    hiddenAt = Date.now();
  }
  function show(target: EventTarget | null, now: boolean) {
    const owner = target instanceof Element ? target.closest<HTMLElement>("[data-tip]") : null;
    if (owner === from || node?.contains(target as Node)) return; // it stays while the pointer is on it
    hide();
    if (!owner?.dataset.tip) return;
    from = owner;
    timer = setTimeout(() => {
      if (!node || !owner.isConnected) return;
      node.firstElementChild!.textContent = owner.dataset.tip!;
      node.showPopover();
      const box = owner.getBoundingClientRect();
      node.style.left = `${Math.max(6, Math.min(box.left + box.width / 2 - node.offsetWidth / 2, innerWidth - node.offsetWidth - 6))}px`;
      const below = box.bottom;
      node.style.top = `${below + node.offsetHeight < innerHeight ? below : box.top - node.offsetHeight}px`;
    }, now || Date.now() - hiddenAt < 300 ? 0 : 500);
  }
</script>

<svelte:document
  onpointerover={(event) => show(event.target, false)}
  onpointerdown={hide}
  onfocusin={(event) => (event.target as Element).matches(":focus-visible") && show(event.target, true)}
  onfocusout={hide}
  onkeydown={(event) => event.key === "Escape" && hide()}
/>

<!-- Hidden from assistive technology: the same words are the control's own name or description. -->
<div popover="manual" aria-hidden="true" bind:this={node}><span></span></div>

<style>
  div { position: fixed; inset: auto; margin: 0; border: 0; padding: 6px 0; background: none; overflow: visible; }
  span { display: block; padding: 5px 9px; border-radius: 10px; max-width: 280px; font-size: 12px; color: var(--text); background: var(--float); backdrop-filter: var(--blur); box-shadow: 0 0 0 1px var(--line), var(--pop); }
  @media (prefers-reduced-motion: no-preference) {
    div:popover-open { animation: tip 0.12s var(--out); }
    @keyframes tip { from { opacity: 0; } }
  }
</style>
