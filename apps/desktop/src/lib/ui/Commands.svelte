<script lang="ts">
  import { tick } from "svelte";
  import MenuItem from "./MenuItem.svelte";
  import type { Command } from "./offers";

  /** The rows of a menu made from a list of commands. One with `sub` takes the menu's place; its own row leads back. */
  let { commands, close }: { commands: Command[]; close: () => void } = $props();
  let opened = $state<string>();
  let node = $state<HTMLElement>();
  const inside = $derived(commands.find((item) => item.label === opened)?.sub);

  async function show(label: string | undefined) {
    const from = opened;
    opened = label;
    await tick();
    const rows = [...node!.querySelectorAll<HTMLElement>(label ? "[data-sub] button" : "[aria-haspopup]")];
    (rows.find((row) => !label && row.textContent.trim() === from) ?? rows[0])?.focus();
  }
  function arrows(event: KeyboardEvent) {
    const on = event.target as Element;
    if (event.key === "ArrowRight" && on.matches("[aria-haspopup]")) void show(on.textContent.trim());
    else if (event.key === "ArrowLeft" && opened) void show(undefined);
    else return;
    event.preventDefault();
  }
</script>

{#snippet row(item: Command)}
  <MenuItem icon={item.icon} lang={item.lang} keys={item.keys} danger={item.danger} checked={item.checked} reason={item.reason} opens={item.sub && opened === item.label} onpick={() => { if (item.sub) return void show(opened ? undefined : item.label); close(); item.run?.(); }}>{item.label}</MenuItem>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions (the keys of the items inside) -->
<div bind:this={node} onkeydown={arrows} {@attach () => () => (opened = undefined)}>
  {#each commands as item (item)}
    {#if !inside || item.label === opened}{@render row(item)}{/if}
  {/each}
  {#each inside ?? [] as item (item)}<div data-sub>{@render row(item)}</div>{/each}
</div>

<style>
  div { display: contents; }
</style>
