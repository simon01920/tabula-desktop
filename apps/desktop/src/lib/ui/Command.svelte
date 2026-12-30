<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import { because } from "./because";
  import Icon from "./Icon.svelte";
  import type { IconName } from "./icons";

  /** An action row of the inspector. `reason`: why it cannot be used now. */
  let { icon, danger = false, reason, onclick, children, ...rest }: Omit<HTMLButtonAttributes, "class" | "type"> & { icon: IconName; danger?: boolean; reason?: string; children: Snippet } = $props();
</script>

<button type="button" {...rest} class={{ danger }} {...because(reason)} onclick={reason ? undefined : onclick}><Icon name={icon} /><span class="grow">{@render children()}</span></button>

<style>
  button { display: flex; align-items: center; gap: 10px; width: calc(100% + 18px); min-height: 32px; margin: 0 -9px; padding: 4px 9px; border-radius: 10px; }
  button:hover { background: var(--hover); }
  button:active { background: var(--pressed); }
  button:focus-visible { outline-offset: -2px; }
  button > :global(svg) { color: var(--pencil); }
  .danger, .danger > :global(svg) { color: var(--red); }
  button[aria-disabled="true"] { color: var(--pencil); background: none; }
</style>
