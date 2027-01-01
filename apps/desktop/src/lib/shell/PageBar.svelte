<script module lang="ts">
  import type { Snippet } from "svelte";
  /** As in Details.svelte: the page that leaves must not clear what the new one has put there. */
  let owner: Snippet | undefined;
</script>

<script lang="ts">
  import { shell } from "./shell.svelte";

  /** A page that has a place of its own (a note) shows it in the title bar, with its state. */
  let { place, state }: { place: Snippet; state: Snippet } = $props();
  $effect.pre(() => {
    const mine = (owner = place);
    shell.bar = { place, state };
    return () => {
      if (owner !== mine) return;
      owner = undefined;
      shell.bar = undefined;
    };
  });
</script>
