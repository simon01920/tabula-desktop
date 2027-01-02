<script lang="ts">
  import { updateSeen } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { updates } from "../updates/updates.svelte";
  import { planner } from "../views/planner.svelte";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";

  /**
   * One for the whole window: what an edit did, and the way back; or once, that Tabula was updated. It waits while it is
   * pointed at or focused.
   */
  let held = $state(false);
  let visibility = $state<Document["visibilityState"]>();
  const toast = $derived(planner.toast);
  /** After an edit's toast, and only when somebody can see it. */
  const news = $derived(!toast && visibility === "visible" && updates.status?.updatedFrom ? updates.status : undefined);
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
  function away() {
    if (node.contains(document.activeElement)) back(() => {});
    updates.send(updateSeen);
  }
  $effect(() => {
    if (!news || held) return;
    const timer = setTimeout(away, 10_000);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    if (!toast && !news) held = false; // it went from under the pointer
    if (!toast || held || toast.stays) return; // `stays`: something runs, and replaces it
    const timer = setTimeout(() => planner.settle(), toast.undo || toast.redo || toast.isProblem || toast.isLong ? 8000 : 4000);
    return () => clearTimeout(timer);
  });
</script>

<svelte:document bind:visibilityState={visibility} />
<!-- svelte-ignore a11y_no_static_element_interactions (only waits) -->
<div class="place" bind:this={node} onpointerenter={() => (held = true)} onpointerleave={() => (held = false)} {onfocusin} onfocusout={() => (held = false)}>
  <div role="status">
    {#if toast}
      {#key toast}
        <div class="toast" data-region="toast" tabindex="-1">
          <span class={["sign", { problem: toast.isProblem }]}>{#if toast.stays}<i class="turning" aria-hidden="true"></i>{:else}<Icon name={toast.isProblem ? "warning" : "check"} />{/if}</span>
          <span class="text" lang={toast.lang}>{toast.text}</span>
          {#if toast.undo}<Button kind="quiet" lang={langOf("edit.undo")} onclick={() => back(() => planner.undo(toast.undo))}>{t("edit.undo")}</Button>{/if}
          {#if toast.redo}<Button kind="quiet" lang={langOf("edit.redo")} onclick={() => back(() => planner.redo())}>{t("edit.redo")}</Button>{/if}
        </div>
      {/key}
    {:else if news}
      {const key = $derived(news.updatedWhileClosed ? "updates.done.closed" : "updates.done")}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape closes it) -->
      <div class="toast news" role="group" aria-label={t("updates.news")} data-region="toast" tabindex="-1" onkeydown={(event) => event.key === "Escape" && (event.stopPropagation(), away())}>
        <span class="sign"><Icon name="fine" size={18} /></span>
        <span class="text num" lang={langOf(key)}>{t(key, news.current.version)}</span>
        <button type="button" class="link" lang={langOf("updates.news")} onclick={() => { away(); goto(resolve("/settings/[[what]]", { what: "changes" })); }}>{t("updates.news")}</button>
        <Button kind="icon" icon="close" label={t("updates.do.close")} onclick={away} />
      </div>
    {/if}
  </div>
</div>

<style>
  .place { position: fixed; left: var(--left); right: var(--right); bottom: 16px; z-index: 40; display: flex; justify-content: center; pointer-events: none; }
  .toast { display: flex; align-items: center; gap: 10px; min-height: 44px; max-width: min(420px, calc(100vw - 24px)); padding: 5px 16px; border-radius: 16px; background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); box-shadow: 0 0 0 1px var(--line), var(--pop); pointer-events: auto; }
  .toast:has(:global(button)) { padding-right: 6px; }
  .news { gap: 11px; max-width: calc(100vw - 24px); margin-bottom: 10px; padding: 8px 8px 8px 16px; border-radius: 18px; background: color-mix(in srgb, var(--card) 97%, transparent); font-weight: 500; }
  .news .sign { color: var(--ink); }
  .sign { color: var(--pencil); display: grid; }
  .problem { color: var(--red); }
  /* Something runs: no tick until it is done. */
  .turning { width: 14px; height: 14px; border-radius: 50%; border: 2px solid var(--sel); border-top-color: var(--btn); animation: turn 0.8s linear infinite; }
  @keyframes turn { to { transform: rotate(1turn); } }
  .text { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .toast:not(.news) :global(.button) { color: var(--ink); }
  .toast { animation: rise 0.16s var(--out); }
  @keyframes rise { from { opacity: 0; transform: translateY(8px); } }
</style>
