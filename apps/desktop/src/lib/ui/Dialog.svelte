<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";

  /**
   * A short form. The browser's own modal dialog keeps Tab inside, makes the window behind inert, and gives Escape and
   * the focus back. `onsubmit` says whether it was saved: then the dialog closes itself.
   */
  let { title, confirm, danger = false, wide = false, problem, note, onsubmit, onclose, children, extra }: {
    title: string;
    /** The key of the main button's text. Without it there is no such button. */
    confirm?: string;
    /** The action cannot be taken back (DESIGN_SYSTEM §8.5). */
    danger?: boolean;
    /** For rows with their own controls. */
    wide?: boolean;
    /** The key of what stands in the way, when it belongs to no field. */
    problem?: string;
    /** The key of a notice above the fields. */
    note?: string;
    onsubmit: () => Promise<boolean>;
    onclose: () => void;
    children: Snippet;
    /** At the start of the button row. */
    extra?: Snippet<[() => void]>;
  } = $props();
  const id = $props.id();
  let node: HTMLDialogElement;
  let busy = $state(false);
  /** Something was typed or chosen: an update asks before it closes the app (updates/drafts.ts). */
  let isDraft = $state(false);
  const touch = (event: Event) => {
    if (event.type !== "click" || (event.target as Element).closest("button")) isDraft = true;
  };

  const open = (dialog: HTMLDialogElement) => {
    node = dialog;
    dialog.showModal();
    dialog.querySelector<HTMLElement>("[data-first]")?.focus();
  };
  async function submit(event?: Event) {
    event?.preventDefault();
    if (busy) return;
    busy = true;
    const isSaved = await onsubmit();
    busy = false;
    if (isSaved) return node.close();
    await tick();
    node.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus();
  }
</script>

<dialog class={{ wide }} aria-labelledby={id} {onclose} {@attach open}>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions (Ctrl+Enter sends the form from any of its fields) -->
  <form novalidate data-draft={isDraft ? "" : undefined} onsubmit={submit} onkeydown={(event) => event.key === "Enter" && (event.ctrlKey || event.metaKey) && submit(event)}>
    <h2 {id}>{title}</h2>
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions (only notes that a control was used) -->
    <div class="body" oninput={touch} onchange={touch} onclick={touch}>
    {#if note}<p class="note" role="status" lang={langOf(note)}><Icon name="change" /><span>{t(note)}</span></p>{/if}
    <div class="fields">{@render children()}</div>
    </div>
    {#if problem}<p class="problem" role="alert" lang={langOf(problem)}><Icon name="warning" />{t(problem)}</p>{/if}
    <div class="buttons">
      {@render extra?.(() => node.close())}
      <span class="grow"></span>
      <Button lang={langOf("edit.cancel")} onclick={() => node.close()}>{t("edit.cancel")}</Button>
      {#if confirm}<Button kind="primary" {danger} type="submit" lang={langOf(confirm)} aria-busy={busy}>{t(confirm)}</Button>{/if}
    </div>
  </form>
</dialog>

<style>
  dialog { width: 440px; max-width: calc(100vw - 24px); max-height: calc(100vh - 24px); margin: auto; padding: 0; overflow: hidden; color: var(--text); background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 24px; box-shadow: 0 0 0 1px var(--line), var(--pop); }
  .wide { width: 620px; }
  dialog::backdrop { background: var(--scrim); }
  /* The fields scroll, the buttons stay in view. */
  form { --side: 24px; display: flex; flex-direction: column; max-height: calc(100vh - 26px); padding: var(--side) 0; }
  form > :not(.body) { margin-inline: var(--side); }
  .body { flex: 0 1 auto; min-height: 0; overflow: auto; scrollbar-width: thin; scrollbar-color: var(--line2) transparent; padding: 4px var(--side); }
  h2 { font-size: 17px; letter-spacing: -0.02em; margin-bottom: 12px; overflow-wrap: anywhere; }
  .fields { display: grid; gap: 14px; }
  .note { display: flex; gap: 10px; padding: 10px 12px; margin-bottom: 14px; border-radius: 14px; background: var(--card); box-shadow: 0 0 0 1px var(--line); }
  .note > :global(svg) { color: var(--changed); margin-top: 2px; }
  .problem { display: flex; align-items: center; gap: 8px; margin-top: 14px; color: var(--red); }
  .buttons { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 18px; }
  @media (max-width: 599px) { form { --side: 18px; } }
  @media (max-height: 420px) { form { padding-block: 14px; } .buttons { margin-top: 10px; } }
  dialog { animation: appear 0.12s var(--out); }
  @keyframes appear { from { opacity: 0; transform: translateY(4px); } }
</style>
