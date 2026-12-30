<script lang="ts">
  import type { HTMLAnchorAttributes, HTMLButtonAttributes } from "svelte/elements";
  import Icon from "./Icon.svelte";

  /** Beside a page's title: it creates the main thing of the page. */
  let { label, href, ...rest }: Omit<HTMLButtonAttributes & HTMLAnchorAttributes, "class" | "type"> & { label: string; href?: string } = $props();
</script>

{#snippet disc()}<span><Icon name="plus" size={14} stroke={2.6} /></span>{/snippet}

<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller resolves it -->
{#if href}<a {...rest} class="plus" {href} aria-label={label} data-tip={label}>{@render disc()}</a>
{:else}<button type="button" {...rest} class="plus" aria-label={label} data-tip={label}>{@render disc()}</button>{/if}

<style>
  .plus { width: 44px; height: 44px; border-radius: 14px; background: var(--pill); box-shadow: 0 0 0 1px var(--line), var(--lift); display: grid; place-items: center; flex: none; }
  .plus:hover { box-shadow: 0 0 0 1px var(--line2), var(--lift); }
  span { width: 22px; height: 22px; border-radius: 50%; background: var(--text); color: var(--card); display: grid; place-items: center; }
</style>
