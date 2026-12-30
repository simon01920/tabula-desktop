<script lang="ts">
  let { value, label }: { value: number; label: string } = $props();
  const percent = $derived(Math.round(Math.min(1, Math.max(0, value)) * 1000) / 10);
</script>

<div role="progressbar" aria-label={label} aria-valuenow={Math.round(percent)} aria-valuemin="0" aria-valuemax="100"><i style:width="{percent}%"></i></div>

<style>
  div { height: 6px; border-radius: 3px; background: var(--sel); overflow: hidden; }
  i { display: block; height: 100%; border-radius: 3px; background: var(--btn); }
  @media (forced-colors: active) { div { border: 1px solid; } i { background: Highlight; } }
</style>
