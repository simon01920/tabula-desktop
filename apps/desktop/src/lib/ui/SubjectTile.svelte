<script lang="ts">
  import type { SubjectView } from "../bindings/SubjectView";
  import { shortCode, symbolOf, textOn } from "../views/logic";

  let { subject, size = 20 }: { subject: SubjectView; size?: number } = $props();
  const symbol = $derived(symbolOf(subject));
</script>

<!-- Colour is never the only sign: the name always stands beside the tile. -->
<span class={["tile", { code: !symbol }]} style:--s={subject.color} style:--z="{size}px" style:color={textOn(subject.color)} aria-hidden="true">
  {symbol || shortCode(subject)}
</span>

<style>
  .tile { width: var(--z); height: var(--z); border-radius: calc(var(--z) * 0.28); background: var(--s); display: inline-grid; place-items: center; flex: none; font-size: calc(var(--z) * 0.58); line-height: 1; overflow: hidden; font-family: "Segoe UI Emoji", "Apple Color Emoji", "Noto Color Emoji", sans-serif; }
  @media (forced-colors: active) { .tile { forced-color-adjust: none; outline: 1px solid CanvasText; } }
  .code { font: 700 calc(var(--z) * 0.38) / 1 Inter, "Segoe UI", system-ui, sans-serif; }
</style>
