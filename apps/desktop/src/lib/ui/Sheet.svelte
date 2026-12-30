<script lang="ts">
  import type { Snippet } from "svelte";

  /** The near-opaque sheet of paper that carries a grid or a note on the backdrop. */
  let { children }: { children: Snippet } = $props();
</script>

<div>{@render children()}</div>

<style>
  div { background: var(--paper); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--lift); padding: 8px 12px 12px; min-width: 0; }
</style>
