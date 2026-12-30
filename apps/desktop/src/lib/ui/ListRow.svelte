<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAnchorAttributes, HTMLButtonAttributes } from "svelte/elements";

  type Props = Omit<HTMLButtonAttributes & HTMLAnchorAttributes, "class" | "type"> & {
    /** `nav`: the 28 px sidebar row. `entry`: a row of a page or of the inspector. */
    kind?: "nav" | "entry";
    href?: string;
    selected?: boolean;
    children: Snippet;
    [data: `data-${string}`]: unknown;
  };
  let { kind = "entry", href, selected = false, children, ...rest }: Props = $props();
</script>

{#if href}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller resolves it -->
  <a {...rest} {href} class={["row", kind, { selected }]}>{@render children()}</a>
{:else}
  <button type="button" {...rest} class={["row", kind, { selected }]}>{@render children()}</button>
{/if}

<style>
  .row { display: flex; align-items: center; width: 100%; color: inherit; text-align: left; }
  .row:hover { background: var(--hover); }
  .selected, .selected:hover { background: var(--sel); }
  .row:active { background: var(--pressed); }
  .row:focus-visible { outline-offset: -2px; }
  .row:disabled, .row[aria-disabled="true"] { color: var(--pencil); }
  .nav { gap: 10px; height: 28px; padding: 0 9px; border-radius: 10px; }
  .nav > :global(svg) { color: var(--pencil); width: 17px; height: 17px; }
  .nav.selected { font-weight: 600; }
  .nav.selected > :global(svg) { color: var(--text); }
  .entry { gap: 10px; padding: 6px 9px; margin: 0 -9px; width: calc(100% + 18px); border-radius: 12px; min-height: 36px; }
  .entry :global(small) { display: block; font-size: 12px; color: var(--pencil); }
  @media (prefers-reduced-motion: no-preference) { .row { transition: background-color 0.12s; } }
</style>
