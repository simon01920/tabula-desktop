<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import { because } from "./because";
  import type { IconName } from "./icons";

  /**
   * `checked` makes it one of a group; it is then marked with a tick, not with colour alone. `keys`: its shortcut, as text.
   * `switched`: a switch of its own, on or off. `opens`: whether the submenu that it leads to is open. `reason`: why it does nothing now; it stays reachable. `tip`: the whole text of a row that is cut.
   */
  let { icon, checked, switched, lang, keys, opens, danger = false, reason, tip, onpick, children }: { icon?: IconName; checked?: boolean; switched?: boolean; lang?: string; keys?: string; opens?: boolean; danger?: boolean; reason?: string; tip?: string; onpick: () => void; children: Snippet } = $props();
</script>

<button type="button" role={switched !== undefined ? "menuitemcheckbox" : checked === undefined ? "menuitem" : "menuitemradio"} aria-checked={switched ?? checked} aria-haspopup={opens === undefined ? undefined : "menu"} aria-expanded={opens} tabindex="-1" {lang} class={{ danger }} data-tip={tip} {...because(reason)} onclick={reason ? undefined : onpick}>
  {#if icon}<Icon name={icon} />{/if}<span class="grow">{@render children()}</span>{#if keys}<kbd aria-hidden="true">{keys}</kbd>{/if}{#if checked}<Icon name="check" />{/if}{#if switched !== undefined}<span class={["switch", { on: switched }]}></span>{/if}{#if opens !== undefined}<Icon name="forward" />{/if}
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
  .switch { flex: none; width: 28px; height: 17px; border-radius: 9px; background: var(--edge); position: relative; }
  .switch::after { content: ""; position: absolute; left: 2px; top: 2px; width: 13px; height: 13px; border-radius: 50%; background: #fff; }
  .switch.on { background: var(--btn); }
  .switch.on::after { left: 13px; }
  @media (forced-colors: active) { .switch { border: 1px solid; } .switch::after { background: ButtonText; } .switch.on { background: Highlight; } }
</style>
