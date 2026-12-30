<script lang="ts">
  import Dot from "../ui/Dot.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { Sign } from "./logic";

  let { sign, size = 14 }: { sign: Sign; size?: number } = $props();
</script>

{#if sign === "dot"}<Dot />{:else if sign === "spin"}<i aria-hidden="true"></i>{:else}<Icon name={sign} {size} />{/if}

<style>
  i { width: 14px; height: 14px; border-radius: 50%; border: 2px solid var(--sel); border-top-color: var(--btn); flex: none; }
  @media (prefers-reduced-motion: no-preference) { i { animation: turn 0.8s linear infinite; } @keyframes turn { to { transform: rotate(1turn); } } }
</style>
