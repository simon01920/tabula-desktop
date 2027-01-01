<script lang="ts">
  import type { SubjectView } from "../bindings/SubjectView";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import SubjectTile from "./SubjectTile.svelte";

  /**
   * A page in its subject's cover; `plain` is the white card of the grid. With a `title` it is a page, without one the
   * blank ruled page that offers a new one (`onclick`). `flush` fills the end of the hero card.
   */
  let { subject, height, flush = false, plain = false, href, onclick, title, when, text, paper, cell, onkeydown }: {
    subject?: SubjectView;
    height?: number;
    flush?: boolean;
    plain?: boolean;
    href?: string;
    onclick?: () => void;
    title?: string;
    when?: string;
    text?: string;
    /** The look of the sheet; one that is not known is plain. */
    paper?: string | null;
    cell?: string;
    onkeydown?: (event: KeyboardEvent) => void;
  } = $props();
</script>

{#snippet inside()}
  <span class={["page", paper]}>
    {#if title === undefined}<strong lang={langOf("today.page.none")}>{t("today.page.none")}</strong>{:else}<strong class="cut">{title}</strong>{/if}
    <span class="when">{#if subject}<SubjectTile {subject} size={16} />{/if}<span class="cut">{when ?? subject?.name}</span></span>
    {#if title === undefined}
      <span class="new" lang={langOf("nav.newPage")}><Icon name="plus" />{t("nav.newPage")}</span>
      <span class="ruled"></span>
    {:else}<span class="text">{text}</span>{/if}
  </span>
{/snippet}

{#if href}
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller resolves it -->
  <a class={["cover", { flush, plain }]} {href} data-cell={cell} {onkeydown} style:--s={subject?.color ?? "var(--line2)"} style:height={height ? `${height}px` : undefined}>{@render inside()}</a>
{:else}
  <button type="button" class={["cover", { flush, plain }]} {onclick} style:--s={subject?.color ?? "var(--line2)"} style:height={height ? `${height}px` : undefined}>{@render inside()}</button>
{/if}

<style>
  .cover { display: block; width: 100%; text-align: left; color: inherit; border-radius: 18px; background: var(--s); padding: 7px 7px 0; overflow: hidden; position: relative; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22), var(--lift); }
  .cover:hover { box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22), var(--pop); }
  .flush, .flush:hover { border-radius: 0; height: 100%; padding: 16px 18px 0; box-shadow: none; }
  .plain, .plain:hover { background: var(--card); padding: 0; box-shadow: 0 0 0 1px var(--line), var(--lift); }
  .plain:hover { box-shadow: 0 0 0 1px var(--line2), var(--pop); }
  .page { display: flex; flex-direction: column; --bg: var(--card); background: var(--bg); border-radius: 12px 12px 0 0; height: 100%; padding: 16px 16px 0; overflow: hidden; position: relative; }
  .page::after { content: ""; position: absolute; inset: auto 0 0 0; height: 40px; background: linear-gradient(transparent, var(--bg)); }
  /* The paper of the page, as on its sheet (DESIGN_SYSTEM §4). */
  .cream { --bg: var(--cream); }
  .tint { --bg: color-mix(in srgb, var(--s) 17%, var(--card)); }
  .dark { --bg: color-mix(in srgb, var(--s) 26%, #0c0c10); color: #f4f3f1; --pencil: #d2d0ce; --line: rgba(255, 255, 255, 0.16); }
  strong { font-size: 17px; font-weight: 600; line-height: 1.25; letter-spacing: -0.02em; flex: none; }
  .when { font-size: 12px; color: var(--pencil); display: flex; align-items: center; gap: 6px; margin-top: 5px; padding-bottom: 11px; border-bottom: 1px solid var(--line); flex: none; }
  .new { display: flex; align-items: center; gap: 6px; height: 28px; color: var(--ink); font-weight: 500; flex: none; }
  .cover:hover .new { text-decoration: underline; }
  .ruled { flex: 1; background: repeating-linear-gradient(var(--line) 0 1px, transparent 1px 28px); }
  .text { flex: 1; min-height: 0; overflow: hidden; padding-top: 11px; font-size: 12px; line-height: 1.55; color: var(--pencil); white-space: pre-line; overflow-wrap: anywhere; }
  .cover:focus-visible { outline: 0; }
  .cover:focus-visible .page { outline: 2px solid var(--ink); outline-offset: -3px; }
  .cover { transition: box-shadow 0.12s; }
</style>
