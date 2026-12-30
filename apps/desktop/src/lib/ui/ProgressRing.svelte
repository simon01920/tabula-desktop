<script lang="ts">
  /** Only ever beside its number in words, so it is hidden from assistive technology. `quiet`: a break, not a lesson. */
  let { value, quiet = false, size = 16 }: { value: number; quiet?: boolean; size?: number } = $props();
</script>

<svg viewBox="0 0 24 24" width={size} height={size} aria-hidden="true">
  <circle cx="12" cy="12" r="9.5" />
  <circle class={quiet ? "quiet" : "done"} cx="12" cy="12" r="9.5" pathLength="100" stroke-dasharray="{Math.min(1, Math.max(0, value)) * 100} 100" />
</svg>

<style>
  svg { flex: none; fill: none; stroke-width: 3.6; stroke-linecap: round; transform: rotate(-90deg); }
  circle { stroke: var(--sel); }
  .done { stroke: var(--btn); }
  .quiet { stroke: var(--edge); }
</style>
