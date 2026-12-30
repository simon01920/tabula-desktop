<script lang="ts">
  import { icons, type IconName } from "./icons";

  let { name, size = 16, stroke = 1.75 }: { name: IconName; size?: number; stroke?: number } = $props();
</script>

<!-- eslint-disable-next-line svelte/no-at-html-tags -- constants from icons.ts, never data -->
<svg viewBox="0 0 24 24" width={size} height={size} stroke-width={stroke} aria-hidden="true">{@html icons[name]}</svg>

<style>
  svg { flex: none; fill: none; stroke: currentColor; stroke-linecap: round; stroke-linejoin: round; }
</style>
