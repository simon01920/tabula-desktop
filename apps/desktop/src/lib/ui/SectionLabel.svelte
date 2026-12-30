<script lang="ts">
  import type { Snippet } from "svelte";

  /** `page`: a 15 px section title with an action at its end. `panel`: the quiet label in the inspector. */
  let { kind = "page", lang, children, action }: { kind?: "page" | "panel"; lang?: string; children: Snippet; action?: Snippet } = $props();
</script>

{#if kind === "page"}
  <div class="page"><h2 class="grow" {lang}>{@render children()}</h2>{@render action?.()}</div>
{:else}
  <h3 class="panel" {lang}>{@render children()}</h3>
{/if}

<style>
  .page { display: flex; align-items: center; gap: 8px; margin: 24px 0 8px; min-height: 26px; }
  .page h2 { font-size: 15px; }
  .panel { font-size: 12px; font-weight: 500; letter-spacing: 0; color: var(--pencil); margin: 18px 0 5px; }
</style>
