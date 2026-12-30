<script lang="ts">
  import { langOf, t } from "../i18n/index.svelte";
  import { planner } from "../views/planner.svelte";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";

  /** One for the whole window: what an edit did, and the way back. It waits while it is pointed at or focused. */
  let held = $state(false);
  const toast = $derived(planner.toast);
  /** Where the focus was before it came here: it goes back there, and the new toast is read out. */
  let from: HTMLElement | null = null;
  let node: HTMLElement;
  function onfocusin(event: FocusEvent) {
    held = true;
    const last = event.relatedTarget as HTMLElement | null;
    if (!node.contains(last)) from = last;
  }
  function back(command: () => unknown) {
    (from?.isConnected ? from : document.querySelector<HTMLElement>('[data-region="page"]'))?.focus();
    command();
  }
  $effect(() => {
    if (!toast) held = false; // it went from under the pointer
    if (!toast || held) return;
    const timer = setTimeout(() => planner.settle(), toast.undo || toast.redo || toast.isProblem || toast.isLong ? 8000 : 4000);
    return () => clearTimeout(timer);
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (only waits) -->
<div class="place" bind:this={node} onpointerenter={() => (held = true)} onpointerleave={() => (held = false)} {onfocusin} onfocusout={() => (held = false)}>
  <div role="status">
    {#if toast}
      {#key toast}
        <div class="toast" data-region="toast" tabindex="-1">
          <span class={["sign", { problem: toast.isProblem }]}><Icon name={toast.isProblem ? "warning" : "check"} /></span>
          <span class="text" lang={toast.lang}>{toast.text}</span>
          {#if toast.undo}<Button kind="quiet" lang={langOf("edit.undo")} onclick={() => back(() => planner.undo(toast.undo))}>{t("edit.undo")}</Button>{/if}
          {#if toast.redo}<Button kind="quiet" lang={langOf("edit.redo")} onclick={() => back(() => planner.redo())}>{t("edit.redo")}</Button>{/if}
        </div>
      {/key}
    {/if}
  </div>
</div>

<style>
  .place { position: fixed; left: var(--left); right: var(--right); bottom: 16px; z-index: 40; display: flex; justify-content: center; pointer-events: none; }
  .toast { display: flex; align-items: center; gap: 10px; min-height: 44px; max-width: min(420px, calc(100vw - 24px)); padding: 5px 16px; border-radius: 16px; background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); box-shadow: 0 0 0 1px var(--line), var(--pop); pointer-events: auto; }
  .toast:has(:global(button)) { padding-right: 6px; }
  .sign { color: var(--pencil); display: grid; }
  .problem { color: var(--red); }
  .text { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .toast :global(.button) { color: var(--ink); }
  @media (prefers-reduced-motion: no-preference) {
    .toast { animation: rise 0.16s var(--out); }
    @keyframes rise { from { opacity: 0; transform: translateY(8px); } }
  }
</style>
