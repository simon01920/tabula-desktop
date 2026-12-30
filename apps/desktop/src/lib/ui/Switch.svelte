<script lang="ts">
  /** On or off, at once. `isBlocked`: it stays reachable, and the text it is described by says why. */
  let { isOn, isBlocked = false, labelledby, describedby, onclick }: { isOn: boolean; isBlocked?: boolean; labelledby: string; describedby?: string; onclick: () => void } = $props();
</script>

<button type="button" role="switch" aria-checked={isOn} aria-disabled={isBlocked || undefined} aria-labelledby={labelledby} aria-describedby={describedby} onclick={isBlocked ? undefined : onclick}></button>

<style>
  button { width: 40px; height: 24px; min-height: 0; border-radius: 12px; background: var(--btn); position: relative; flex: none; }
  button::after { content: ""; position: absolute; left: 19px; top: 3px; width: 18px; height: 18px; border-radius: 50%; background: #fff; }
  button[aria-checked="false"] { background: var(--edge); }
  button[aria-checked="false"]::after { left: 3px; }
  button[aria-disabled="true"] { opacity: 0.45; }
  @media (prefers-reduced-motion: no-preference) { button { transition: background-color 0.12s; } button::after { transition: left 0.12s var(--out); } }
  @media (forced-colors: active) { button { border: 1px solid; background: Canvas; } button::after { background: ButtonText; } button[aria-checked="true"] { background: Highlight; } }
</style>
