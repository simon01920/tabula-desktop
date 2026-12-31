<script lang="ts">
  import { langOf, t } from "../i18n/index.svelte";
  import { PALETTE } from "./schema.ts";

  /** The palette twice: for the letters and for what is behind them. Names, so that it follows the theme. */
  let { text, highlight, onpick }: { text?: string; highlight?: string; onpick: (mark: "textStyle" | "highlight", color?: string) => void } = $props();
</script>

{#each [["textStyle", "editor.colour.text", text], ["highlight", "editor.colour.highlight", highlight]] as const as [mark, key, now] (mark)}
  <div role="group" aria-label={t(key)}>
    <h3 lang={langOf(key)}>{t(key)}</h3>
    {#each [undefined, ...PALETTE] as color (color)}
      {const name = $derived(t(color ? `editor.colour.${color}` : "editor.colour.none"))}
      <button type="button" role="menuitemradio" aria-checked={(now ?? undefined) === color} aria-label="{t(key)}: {name}" data-tip={name} tabindex="-1" onclick={() => onpick(mark, color)}>
        {#if mark === "highlight"}<mark data-color={color}>A</mark>{:else}<span data-color={color}>A</span>{/if}
      </button>
    {/each}
  </div>
{/each}

<style>
  div { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; padding: 0 3px 6px; }
  h3 { grid-column: 1 / -1; font-size: 12px; font-weight: 500; letter-spacing: 0; color: var(--pencil); padding: 6px 6px 2px; }
  button { height: 34px; display: grid; place-items: center; border-radius: 10px; font-weight: 600; }
  button:hover, button:focus-visible { background: var(--sel); }
  button[aria-checked="true"] { box-shadow: 0 0 0 2px var(--ink); }
  mark, span { padding: 1px 7px; border-radius: 5px; }
  mark:not([data-color]) { background: none; }
</style>
