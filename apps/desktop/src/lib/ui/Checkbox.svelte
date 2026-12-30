<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import { because } from "./because";

  /** `reason`: why it cannot be ticked yet; it stays reachable, so that the reason can be read. */
  let { label, square = false, checked = $bindable(false), reason, ...rest }: Omit<HTMLInputAttributes, "class" | "type"> & { label: string; square?: boolean; checked?: boolean; reason?: string } = $props();
</script>

<input
  type="checkbox"
  {...rest}
  class={{ square }}
  bind:checked
  aria-label={label}
  {...because(reason)}
  onclick={reason ? (event) => event.preventDefault() : undefined}
/>

<style>
  input { appearance: none; width: 18px; height: 18px; border-radius: 50%; border: 1.5px solid var(--edge); flex: none; display: grid; place-items: center; margin: 0; }
  input:hover { border-color: var(--ink); background: var(--ink-soft); }
  input[aria-disabled="true"]:hover { border-color: var(--edge); background: none; }
  /* The box is 18 px; what can be hit is 28 px. */
  input { position: relative; }
  input::before { content: ""; position: absolute; inset: -6px; }
  .square { border-radius: 5px; }
  input:checked { background: var(--btn); border-color: var(--btn); }
  input:checked::after { content: ""; width: 9px; height: 5px; border: solid var(--on-btn); border-width: 0 0 2px 2px; transform: rotate(-45deg) translate(0.5px, -1px); }
  input:disabled { opacity: 0.45; }
  @media (prefers-reduced-motion: no-preference) {
    input { transition: transform 0.16s var(--out); }
    input:active:not(:disabled, [aria-disabled="true"]) { transform: scale(0.95); }
  }
</style>
