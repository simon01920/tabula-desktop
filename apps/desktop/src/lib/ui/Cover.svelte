<script lang="ts">
  import type { SubjectView } from "../bindings/SubjectView";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import SubjectTile from "./SubjectTile.svelte";

  /**
   * A page in its subject's cover. Until notes exist it is always the blank ruled page that offers a new one.
   * `flush` fills the end of the hero card.
   */
  let { subject, height, flush = false, href }: { subject: SubjectView; height?: number; flush?: boolean; href: string } = $props();
</script>

<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller resolves it -->
<a class={["cover", { flush }]} {href} style:--s={subject.color} style:height={height ? `${height}px` : undefined}>
  <span class="page">
    <strong lang={langOf("today.page.none")}>{t("today.page.none")}</strong>
    <span class="when"><SubjectTile {subject} size={16} /><span class="cut">{subject.name}</span></span>
    <span class="new" lang={langOf("nav.newPage")}><Icon name="plus" />{t("nav.newPage")}</span>
    <span class="ruled"></span>
  </span>
</a>

<style>
  .cover { display: block; border-radius: 18px; background: var(--s); padding: 7px 7px 0; overflow: hidden; position: relative; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22), var(--lift); }
  .cover:hover { box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22), var(--pop); }
  .flush, .flush:hover { border-radius: 0; height: 100%; padding: 16px 18px 0; box-shadow: none; }
  .page { display: flex; flex-direction: column; background: var(--card); border-radius: 12px 12px 0 0; height: 100%; padding: 16px 16px 0; overflow: hidden; position: relative; }
  .page::after { content: ""; position: absolute; inset: auto 0 0 0; height: 40px; background: linear-gradient(transparent, var(--card)); }
  strong { font-size: 17px; font-weight: 600; line-height: 1.25; letter-spacing: -0.02em; }
  .when { font-size: 12px; color: var(--pencil); display: flex; align-items: center; gap: 6px; margin-top: 5px; padding-bottom: 11px; border-bottom: 1px solid var(--line); }
  .new { display: flex; align-items: center; gap: 6px; height: 28px; color: var(--ink); font-weight: 500; flex: none; }
  .cover:hover .new { text-decoration: underline; }
  .ruled { flex: 1; background: repeating-linear-gradient(var(--line) 0 1px, transparent 1px 28px); }
  .cover:focus-visible { outline: 0; }
  .cover:focus-visible .page { outline: 2px solid var(--ink); outline-offset: -3px; }
  @media (prefers-reduced-motion: no-preference) { .cover { transition: box-shadow 0.12s; } }
</style>
