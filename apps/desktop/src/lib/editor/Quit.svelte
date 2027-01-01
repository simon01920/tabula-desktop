<script lang="ts">
  import { answerQuit } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import { register } from "../updates/drafts";
  import { updates } from "../updates/updates.svelte";
  import { beforeUpdate, freezeNotes, Leaving } from "./leaving.ts";

  /** Asks when something cannot be stored; the rest is in leaving.ts. Not drawn: as Unsaved.svelte. */
  let node = $state<HTMLDialogElement>();
  let titles = $state.raw<string[]>([]);
  const leaving = new Leaving({
    answer: (answer) => answerQuit(answer).catch(() => {}),
    ask(open) {
      titles = open;
      if (!node?.open) node?.showModal();
    },
  });
  function stay() {
    node?.close();
    leaving.stay();
  }
  const asked = () => void leaving.begin();
  // Here because it lives as long as the app. The updater asks the notes, and lets go of them when nothing is installed after all.
  $effect(() => register(beforeUpdate(() => updates.isLeaving)));
  $effect(() => {
    if (!updates.isLeaving) freezeNotes("update", false);
  });
  $effect(() => {
    addEventListener("quit-asked", asked);
    return () => removeEventListener("quit-asked", asked);
  });
</script>

<dialog bind:this={node} aria-labelledby="quit" aria-describedby="quit-text" oncancel={(event) => { event.preventDefault(); stay(); }}>
  <h2 id="quit" lang={langOf("editor.quit")}>{t("editor.quit")}</h2>
  <p class="q" id="quit-text" lang={langOf("editor.quit.text")}>{t("editor.quit.text")}</p>
  <ul>{#each titles as title, index (index)}<li>{title.trim() || t("editor.untitled")}</li>{/each}</ul>
  <div class="buttons">
    <Button lang={langOf("editor.quit.stay")} onclick={stay}>{t("editor.quit.stay")}</Button>
    <Button lang={langOf("editor.quit.anyway")} onclick={() => answerQuit("quit").catch(() => {})}>{t("editor.quit.anyway")}</Button>
    <Button kind="primary" lang={langOf("editor.file.again")} onclick={() => { node?.close(); void leaving.again(); }}>{t("editor.file.again")}</Button>
  </div>
</dialog>

<style>
  dialog { width: 440px; max-width: calc(100vw - 24px); max-height: calc(100vh - 24px); margin: auto; padding: 24px; overflow: auto; color: var(--text); background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 24px; box-shadow: 0 0 0 1px var(--line), var(--pop); }
  dialog::backdrop { background: var(--scrim); }
  h2 { font-size: 17px; letter-spacing: -0.02em; margin-bottom: 8px; }
  ul { margin: 10px 0 0 18px; font-weight: 600; overflow-wrap: anywhere; }
  .buttons { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; margin-top: 18px; }
</style>
