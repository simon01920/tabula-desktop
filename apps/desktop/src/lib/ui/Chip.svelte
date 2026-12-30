<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAnchorAttributes, HTMLButtonAttributes } from "svelte/elements";
  import Icon from "./Icon.svelte";
  import type { IconName } from "./icons";

  /** Without an icon the chip starts with a subject tile. `add` is the dashed one that offers a new value; `fact` only says something. */
  let { icon, add = false, fact = false, href, children, ...rest }: Omit<HTMLButtonAttributes & HTMLAnchorAttributes, "class" | "type"> & { icon?: IconName; add?: boolean; fact?: boolean; href?: string; children: Snippet } = $props();
</script>

{#snippet inside()}{#if icon}<Icon name={icon} />{/if}{@render children()}{/snippet}

<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller resolves it -->
{#if href}<a {...rest} {href} class={["chip", { icon }]}>{@render inside()}</a>
{:else if fact}<span class={["chip", "fact", { icon }]}>{@render inside()}</span>
{:else}<button type="button" {...rest} class={["chip", { icon, add }]}>{@render inside()}</button>{/if}

<style>
  .chip { display: inline-flex; align-items: center; gap: 7px; height: 28px; padding: 0 12px 0 6px; border-radius: 14px; border: 1px solid var(--line2); background: var(--card); font-size: 13px; white-space: nowrap; }
  .chip:hover { background: var(--nested); }
  .fact:hover { background: var(--card); }
  .chip:active:not(.fact) { background: var(--pressed); }
  .chip[aria-pressed="true"] { background: var(--ink-soft); color: var(--ink); border-color: transparent; }
  .chip:disabled { color: var(--pencil); background: var(--nested); border-color: transparent; }
  .icon { padding-left: 10px; }
  .add { border-style: dashed; color: var(--pencil); background: none; }
</style>
