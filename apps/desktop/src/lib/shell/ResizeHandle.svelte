<script lang="ts">
  // SPDX-License-Identifier: MIT AND (AGPL-3.0-only OR MPL-2.0)
  // Adapted from AFFiNE/BlockSuite, packages/frontend/component/src/components/resize-panel/resize-panel.tsx, commit 216fe12f27018d6eb1b35776bf8a5cb0d03cadb6
  // Copyright (c) 2022-present TOEVERYTHING PTE. LTD. and its affiliates. (MIT)
  // Our changes (2026-12-30): React to Svelte 5, pointer capture, a separator role, arrow keys, double-click for the default. They may be used under AGPL-3.0-only or MPL-2.0.
  let { label, width, min, max, onresize }: { label: string; width: number; min: number; max: number; onresize: (width?: number) => void } = $props();
  let from = $state<{ x: number; width: number }>();

  function onpointerdown(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    from = { x: event.clientX, width };
  }
  function onpointermove(event: PointerEvent) {
    if (from) onresize(Math.min(max, Math.max(min, from.width + event.clientX - from.x)));
  }
  function onkeydown(event: KeyboardEvent) {
    const next = { ArrowLeft: width - 16, ArrowRight: width + 16, Home: min, End: max }[event.key];
    if (next === undefined || event.altKey) return;
    event.preventDefault();
    onresize(next);
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (a focusable separator is a widget) -->
<div
  class={{ dragging: from }}
  role="separator"
  aria-orientation="vertical"
  aria-label={label}
  aria-valuenow={width}
  aria-valuemin={min}
  aria-valuemax={max}
  tabindex="0"
  {onpointerdown}
  {onpointermove}
  onpointerup={() => (from = undefined)}
  onpointercancel={() => (from = undefined)}
  ondblclick={() => onresize()}
  {onkeydown}
></div>

<style>
  div { position: absolute; left: calc(var(--side-w) - 4px); top: 58px; bottom: 12px; width: 8px; z-index: 5; cursor: col-resize; touch-action: none; }
  div::after { content: ""; position: absolute; inset: 0 3px; border-radius: 2px; background: transparent; }
  div:hover::after { background: var(--line2); }
  .dragging::after, .dragging:hover::after { inset: 0 2px; background: var(--ink); }
  @media (prefers-reduced-motion: no-preference) { div::after { transition: background-color 0.12s; } }
</style>
