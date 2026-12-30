<script lang="ts">
  import type { HTMLButtonAttributes } from "svelte/elements";
  import Icon from "./Icon.svelte";

  /** Looks like a field, opens the search: the typing happens there. */
  let { text, lang, keys, ...rest }: Omit<HTMLButtonAttributes, "class" | "type"> & { text: string; keys?: string } = $props();
</script>

<button type="button" {...rest}><Icon name="search" /><span class="grow cut" {lang}>{text}</span>{#if keys}<kbd>{keys}</kbd>{/if}</button>

<style>
  button { display: flex; align-items: center; gap: 9px; height: 34px; width: 100%; padding: 0 7px 0 12px; border-radius: 12px; background: var(--pill); box-shadow: 0 0 0 1px var(--line); color: var(--pencil); white-space: nowrap; }
  button:hover { box-shadow: 0 0 0 1px var(--line2); }
  button:active { background: var(--nested); }
  kbd { font: inherit; font-size: 11px; font-weight: 500; color: var(--text); background: var(--sel); border-radius: 6px; padding: 2px 6px; min-width: 20px; text-align: center; line-height: 16px; }
  @media (max-width: 599px) {
    button { width: 34px; padding: 0 9px; }
    span, kbd { position: absolute; clip-path: inset(50%); }
  }
</style>
