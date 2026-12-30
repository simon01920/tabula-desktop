<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import type { IconName } from "./icons";

  /** `checked` makes it one of a group; it is then marked with a tick, not with colour alone. */
  let { icon, checked, lang, onpick, children }: { icon?: IconName; checked?: boolean; lang?: string; onpick: () => void; children: Snippet } = $props();
</script>

<button type="button" role={checked === undefined ? "menuitem" : "menuitemradio"} aria-checked={checked} tabindex="-1" {lang} onclick={onpick}>
  {#if icon}<Icon name={icon} />{/if}<span class="grow">{@render children()}</span>{#if checked}<Icon name="check" />{/if}
</button>

<style>
  button { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 33px; padding: 4px 11px; border-radius: 11px; }
  button:hover, button:focus-visible { background: var(--sel); }
  button:focus-visible { outline-offset: -2px; }
  button:active { background: var(--pressed); }
  button :global(svg) { color: var(--pencil); }
</style>
