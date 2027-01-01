<script lang="ts">
  import type { Segment } from "../bindings/Segment";
  /** A title or a line of a search hit, with its matches marked. */
  let { parts }: { parts: Segment[] } = $props();
</script>

{#each parts as part, index (index)}{#if part.isMatch}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}

<style>
  /* Not yellow: that means "now" (DESIGN_SYSTEM §5). */
  mark { background: var(--ink-soft); color: inherit; font-weight: 600; border-radius: 3px; }
</style>
