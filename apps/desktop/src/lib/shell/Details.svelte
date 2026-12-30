<script module lang="ts">
  import type { Snippet } from "svelte";
  /** Not state: while an effect is cleaned up, state still reads as it was before, so the page that left would clear the new one's details. */
  let owner: Snippet | undefined;
</script>

<script lang="ts">
  import { shell } from "./shell.svelte";

  /** A page puts its details here; the shell shows them in the inspector, docked or as an overlay. */
  let { children }: { children: Snippet } = $props();
  $effect.pre(() => {
    const mine = children;
    owner = shell.details = mine;
    return () => {
      if (owner === mine) owner = shell.details = undefined;
    };
  });
</script>
