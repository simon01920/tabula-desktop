<script lang="ts">
  import type { Snippet } from "svelte";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "./Icon.svelte";

  /**
   * A label, its control, and what is wrong with it. `now`: what is stored by now, when the form was overtaken.
   * The control takes the attributes it is given; several controls (`group`) share one label.
   */
  let { label, error, now, group = false, children }: {
    /** Text keys, both. */
    label: string;
    error?: string;
    now?: string;
    group?: boolean;
    children: Snippet<[{ id: string; "aria-invalid"?: true; "aria-describedby"?: string }]>;
  } = $props();
  const id = $props.id();
  const notes = $derived([error && `${id}-error`, now !== undefined && `${id}-now`].filter(Boolean).join(" ") || undefined);
</script>

<div class="field" role={group ? "group" : undefined} aria-labelledby={group ? `${id}-label` : undefined}>
  {#if group}<span class="label" id="{id}-label" lang={langOf(label)}>{t(label)}</span>
  {:else}<label class="label" for={id} lang={langOf(label)}>{t(label)}</label>{/if}
  {@render children({ id, "aria-invalid": error ? true : undefined, "aria-describedby": notes })}
  {#if error}<p class="error" id="{id}-error" lang={langOf(error)}><Icon name="warning" size={14} />{t(error)}</p>{/if}
  {#if now !== undefined}<p class="q" id="{id}-now" lang={langOf("edit.now")}>{t("edit.now", now || "–")}</p>{/if}
</div>

<style>
  .field { display: grid; justify-items: start; gap: 6px; min-width: 0; }
  .label { font-weight: 500; }
  .field :global(:is(input:not([type="checkbox"], [type="color"]), select, textarea)) { width: 100%; min-width: 0; height: 36px; padding: 0 10px; border-radius: 10px; border: 1px solid var(--edge); background: var(--card); font: inherit; color: inherit; }
  .field :global(textarea:not([type="checkbox"])) { height: auto; min-height: 64px; padding: 7px 10px; resize: vertical; }
  .field :global([aria-invalid="true"]) { border-color: var(--red); }
  p { font-size: 12px; overflow-wrap: anywhere; }
  .error { display: flex; align-items: center; gap: 6px; color: var(--red); }
</style>
