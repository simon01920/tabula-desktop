<script lang="ts">
  import type { Snippet } from "svelte";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import Popover from "./Popover.svelte";

  /** "New" for the usual thing, and a menu with the other kinds. */
  let { onclick, menu }: { onclick: () => void; menu: Snippet<[() => void]> } = $props();
</script>

<Popover label={t("edit.new.kinds")} role="menu" at="below-end">
  {#snippet trigger(attributes)}
    <span class="split">
      <button type="button" lang={langOf("edit.new")} {onclick}>{t("edit.new")}</button>
      <button type="button" class="more" aria-label={t("edit.new.kinds")} lang={langOf("edit.new.kinds")} data-tip={t("edit.new.kinds")} {...attributes}><Icon name="down" /></button>
    </span>
  {/snippet}
  {#snippet children(close)}{@render menu(close)}{/snippet}
</Popover>

<style>
  .split { display: inline-flex; flex: none; height: 32px; border-radius: 16px; background: var(--btn); color: var(--on-btn); font-weight: 600; margin-left: 6px; box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22), 0 2px 8px rgba(50, 84, 223, 0.3); }
  button { display: grid; place-items: center; padding: 0 11px 0 15px; border-radius: 16px 0 0 16px; }
  .more { padding: 0 9px 0 6px; border-radius: 0 16px 16px 0; border-left: 1px solid rgba(255, 255, 255, 0.28); }
  button:hover { background: rgba(0, 0, 0, 0.1); }
  button:active { background: rgba(0, 0, 0, 0.2); }
</style>
