<script lang="ts">
  import type { Snippet } from "svelte";
  import { shell } from "./shell.svelte";

  /** A page puts its details here; the shell shows them in the inspector, docked or as an overlay. */
  let { children }: { children: Snippet } = $props();
  $effect.pre(() => {
    const mine = children;
    shell.details = mine;
    return () => {
      if (shell.details === mine) shell.details = undefined;
    };
  });
</script>
