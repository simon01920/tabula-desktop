<script lang="ts">
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import { saveDrafts } from "./drafts";
  import { updates } from "./updates.svelte";

  /** Before an installation, when a form holds something unsaved (not drawn: docs/specs/UPDATES.md §5.3). */
  let node = $state<HTMLDialogElement>();
  $effect(() => {
    if (updates.question && !node?.open) node?.showModal();
    else if (!updates.question) node?.close();
  });
  async function save() {
    node?.close(); // the form behind must be reachable to be sent
    updates.preparation.choose((await saveDrafts()) ? "saved" : "keep");
  }
</script>

<dialog bind:this={node} aria-labelledby="unsaved" aria-describedby="unsaved-text" oncancel={(event) => { event.preventDefault(); updates.preparation.choose("keep"); }}>
  <h2 id="unsaved" lang={langOf("updates.unsaved")}>{t("updates.unsaved")}</h2>
  <p class="q" id="unsaved-text" lang={langOf("updates.unsaved.text")}>{t("updates.unsaved.text")}</p>
  <div class="buttons">
    <Button lang={langOf("updates.unsaved.keep")} onclick={() => updates.preparation.choose("keep")}>{t("updates.unsaved.keep")}</Button>
    <Button lang={langOf("updates.unsaved.discard")} onclick={() => updates.preparation.choose("drop")}>{t("updates.unsaved.discard")}</Button>
    <Button kind="primary" lang={langOf("edit.save")} onclick={save}>{t("edit.save")}</Button>
  </div>
</dialog>

<style>
  dialog { width: 440px; max-width: calc(100vw - 24px); max-height: calc(100vh - 24px); margin: auto; padding: 24px; overflow: auto; color: var(--text); background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 24px; box-shadow: 0 0 0 1px var(--line), var(--pop); }
  dialog::backdrop { background: var(--scrim); }
  h2 { font-size: 17px; letter-spacing: -0.02em; margin-bottom: 8px; }
  .buttons { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; margin-top: 18px; }
</style>
