<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import Icon from "./Icon.svelte";
  import type { IconName } from "./icons";

  /** Without an icon the chip starts with a subject tile. `add` is the dashed one that offers a new value. */
  let { icon, add = false, children, ...rest }: Omit<HTMLButtonAttributes, "class" | "type"> & { icon?: IconName; add?: boolean; children: Snippet } = $props();
</script>

<button type="button" {...rest} class={["chip", { icon, add }]}>{#if icon}<Icon name={icon} />{/if}{@render children()}</button>

<style>
  .chip { display: inline-flex; align-items: center; gap: 7px; height: 28px; padding: 0 12px 0 6px; border-radius: 14px; border: 1px solid var(--line2); background: var(--card); font-size: 13px; white-space: nowrap; }
  .chip:hover { background: var(--nested); }
  .chip:active { background: var(--pressed); }
  .chip[aria-pressed="true"] { background: var(--ink-soft); color: var(--ink); border-color: transparent; }
  .chip:disabled { color: var(--pencil); background: var(--nested); border-color: transparent; }
  .icon { padding-left: 10px; }
  .add { border-style: dashed; color: var(--pencil); background: none; }
</style>
