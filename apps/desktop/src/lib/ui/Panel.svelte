<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";

  /** Glass: only for what floats above the backdrop. Content cards stay opaque. `float` is for overlays, over any content. */
  let { float = false, children, ...rest }: Omit<HTMLAttributes<HTMLElement>, "class"> & { float?: boolean; children: Snippet } = $props();
</script>

<div {...rest} class={["glass", { float }]}>{@render children()}</div>

<style>
  .glass { background: var(--side); backdrop-filter: var(--blur); border: 1px solid var(--glint); box-shadow: 0 0 0 1px var(--line), var(--panel); border-radius: 20px; height: 100%; overflow: auto; scrollbar-width: none; }
  .float { background: var(--float); }
</style>
