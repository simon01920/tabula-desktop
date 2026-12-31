<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import { because } from "./because";
  import type { IconName } from "./icons";

  /**
   * `checked` makes it one of a group; it is then marked with a tick, not with colour alone. `keys`: its shortcut, as text.
   * `opens`: whether the submenu that it leads to is open. `reason`: why it does nothing now; it stays reachable.
   */
  let { icon, checked, lang, keys, opens, danger = false, reason, onpick, children }: { icon?: IconName; checked?: boolean; lang?: string; keys?: string; opens?: boolean; danger?: boolean; reason?: string; onpick: () => void; children: Snippet } = $props();
</script>

<button type="button" role={checked === undefined ? "menuitem" : "menuitemradio"} aria-checked={checked} aria-haspopup={opens === undefined ? undefined : "menu"} aria-expanded={opens} tabindex="-1" {lang} class={{ danger }} {...because(reason)} onclick={reason ? undefined : onpick}>
  {#if icon}<Icon name={icon} />{/if}<span class="grow">{@render children()}</span>{#if keys}<kbd aria-hidden="true">{keys}</kbd>{/if}{#if checked}<Icon name="check" />{/if}{#if opens !== undefined}<Icon name="forward" />{/if}
</button>

<style>
  button { display: flex; align-items: center; gap: 10px; width: 100%; min-height: 33px; padding: 4px 11px; border-radius: 11px; }
  button:hover, button:focus-visible, button[aria-expanded="true"] { background: var(--sel); }
  button:focus-visible { outline-offset: -2px; }
  button:active { background: var(--pressed); }
  button :global(svg) { color: var(--pencil); }
  button[aria-disabled="true"] { color: var(--pencil); }
  @media (forced-colors: active) { button[aria-disabled="true"] { color: GrayText; } }
  .danger, .danger :global(svg) { color: var(--red); }
  kbd { font: inherit; font-size: 12px; color: var(--pencil); white-space: nowrap; }
</style>
