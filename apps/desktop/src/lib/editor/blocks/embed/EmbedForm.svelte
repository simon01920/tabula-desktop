<script lang="ts">
  import { langOf, t } from "../../../i18n/index.svelte";
  import Button from "../../../ui/Button.svelte";
  import At from "../../At.svelte";
  import { addressOf } from "../../embed.ts";
  import type { Ask, Note } from "../../note.svelte.ts";
  import { LONGEST } from "../../schema.ts";
  import type { View } from "./change.ts";

  /** The address of a website or video. Enter embeds it, Escape leaves everything as it was. */
  let { note, ask }: { note: Note; ask: Extract<Ask, { kind: "embed" }> } = $props();
  const id = $props.id();
  let value = $state("");
  let problem = $state("");
  function save(view: View, isPointer: boolean) {
    if (note.locked) return;
    const href = addressOf(value);
    if (!href) return void (problem = value.length > LONGEST ? "editor.link.long" : "editor.embed.wrong");
    note.ask = undefined;
    note.embeds.put(href, view, isPointer);
  }
  /** A click has a pointer; Enter in the field and a key on the button have none. */
  const byPointer = (event: Event | null) => event instanceof MouseEvent && event.detail > 0;
</script>

<At box={ask.box} label={t("editor.kind.embed")} onclose={() => note.ask === ask && (note.ask = undefined)}>
  <form data-draft={value.trim() ? "" : undefined} onsubmit={(event) => (event.preventDefault(), save("frame", false))}>
    <label for={id} lang={langOf("editor.embed.address")}>{t("editor.embed.address")}</label>
    <input {id} data-first bind:value autocomplete="off" spellcheck="false" inputmode="url" placeholder="https://" aria-invalid={problem ? true : undefined} aria-describedby="{id}-hint" oninput={() => (problem = "")} />
    <p id="{id}-hint" class={{ problem }} role={problem ? "alert" : undefined} lang={langOf(problem || "editor.embed.hint")}>{t(problem || "editor.embed.hint")}</p>
    <div class="row">
      <Button lang={langOf("editor.embed.as.card")} onclick={(event: MouseEvent) => save("card", byPointer(event))}>{t("editor.embed.as.card")}</Button>
      <Button kind="primary" type="submit" lang={langOf("editor.embed.as.page")} onclick={(event: MouseEvent) => byPointer(event) && (event.preventDefault(), save("frame", true))}>{t("editor.embed.as.page")}</Button>
    </div>
  </form>
</At>

<style>
  form { width: min(326px, calc(100vw - 34px)); padding: 6px; display: grid; gap: 8px; }
  label { font-size: 13px; font-weight: 600; }
  input { width: 100%; height: 36px; padding: 0 11px; border: 1px solid var(--edge); border-radius: 10px; background: var(--card); color: var(--text); font: inherit; }
  input:focus-visible { outline-offset: 0; }
  [aria-invalid="true"] { border-color: var(--red); }
  p { font-size: 12px; color: var(--pencil); }
  .problem { color: var(--red); }
  .row { display: flex; justify-content: flex-end; gap: 8px; margin-top: 4px; }
</style>
