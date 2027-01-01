<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAnchorAttributes, HTMLButtonAttributes } from "svelte/elements";
  import { because } from "./because";
  import Icon from "./Icon.svelte";
  import type { IconName } from "./icons";

  type Props = Omit<HTMLButtonAttributes & HTMLAnchorAttributes, "class" | "type" | "children"> & {
    kind?: "primary" | "secondary" | "quiet" | "icon";
    type?: "button" | "submit";
    icon?: IconName;
    /** Icon buttons have no text: this is their name, and their tooltip. */
    label?: string;
    /** Why the button does nothing yet. It stays reachable, so that the reason can be read. */
    reason?: string;
    href?: string;
    /** Destroys something: red with an outline, or filled as the button that confirms it. */
    danger?: boolean;
    children?: Snippet;
  };
  let { kind = "secondary", type = "button", icon, label, reason, href, danger = false, children, onclick, ...rest }: Props = $props();
</script>

{#snippet inside()}
  {#if icon}<Icon name={icon} />{/if}{@render children?.()}
{/snippet}

{#if href && !reason}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller resolves it -->
  <a {...rest} {href} class={["button", kind]} aria-label={label} data-tip={label}>{@render inside()}</a>
{:else}
  <button
    {...rest}
    {type}
    class={["button", kind, { danger }]}
    aria-label={label}
    data-tip={label}
    {...because(reason)}
    onclick={reason ? undefined : onclick}
  >{@render inside()}</button>
{/if}

<style>
  .button { display: inline-flex; align-items: center; justify-content: center; gap: 7px; height: 32px; padding: 0 14px; border-radius: 16px; font-weight: 500; background: var(--card); border: 1px solid var(--line2); white-space: nowrap; flex: none; }
  .button:hover { background: var(--nested); }
  .primary { background: var(--btn); border-color: transparent; color: var(--on-btn); font-weight: 600; box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22), 0 2px 8px rgba(50, 84, 223, 0.3); }
  .primary:hover { background: color-mix(in srgb, var(--btn) 88%, #000); }
  .quiet { background: none; border-color: transparent; color: var(--pencil); padding: 0 10px; }
  .quiet:hover { background: var(--hover); color: var(--text); }
  .icon { position: relative; width: 30px; height: 30px; padding: 0; border: 0; border-radius: 9px; background: none; color: var(--pencil); }
  .icon:hover { background: var(--hover); color: var(--text); }
  .icon[aria-pressed="true"], .icon[aria-expanded="true"] { color: var(--ink); background: var(--ink-soft); }
  .danger, .danger > :global(svg) { color: var(--red); }
  .primary.danger, .primary.danger:hover { background: var(--red); color: var(--card); box-shadow: none; }
  .button:disabled, .button[aria-disabled="true"] { color: var(--pencil); background: var(--nested); border-color: transparent; box-shadow: none; }
  .icon:disabled, .icon[aria-disabled="true"] { background: none; opacity: 0.45; }
  .button { transition: background-color 0.12s, box-shadow 0.12s, transform 0.16s var(--out); }
  :global(:root:not([data-motion="none"])) .button:active:not(:disabled, [aria-disabled="true"]) { transform: scale(0.97); }
</style>
