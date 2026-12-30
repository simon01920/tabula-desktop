<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";

  /** `href` makes the whole card a link. */
  let { href, children, ...rest }: Omit<HTMLAttributes<HTMLElement>, "class"> & { href?: string; children: Snippet; [data: `data-${string}`]: unknown } = $props();
</script>

<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller resolves it -->
{#if href}<a {...rest} {href} class="card">{@render children()}</a>{:else}<section {...rest} class="card">{@render children()}</section>{/if}

<style>
  .card { display: block; background: var(--card); border-radius: 18px; box-shadow: 0 0 0 1px var(--line), var(--lift); }
  a.card:hover { box-shadow: 0 0 0 1px var(--line2), var(--pop); }
  @media (prefers-reduced-motion: no-preference) {
    a.card { transition: box-shadow 0.12s; }
  }
</style>
