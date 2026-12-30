<script lang="ts">
  import { resolve } from "$app/paths";
  import type { SubjectView } from "../bindings/SubjectView";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";
  import SubjectTile from "../ui/SubjectTile.svelte";

  /** A place that exists and has no screen yet: it says so, and leads back. */
  let { title, lang, line, text, about = "", icon = "page", subject }: {
    title: string; lang?: string; line?: string; text: string; about?: string; icon?: IconName; subject?: SubjectView;
  } = $props();
</script>

<svelte:head><title>{title} – Tabula</title></svelte:head>

<div class="pad">
  <div class="soon">
    {#if subject}<SubjectTile {subject} size={46} />{:else}<span class="q"><Icon name={icon} size={24} /></span>{/if}
    <h1 {lang}>{title}</h1>
    {#if line}<p>{line}</p>{/if}
    <p class="q" lang={langOf(text)}>{t(text, about)}</p>
    <div><Button href={resolve("/")} icon="today" lang={langOf("soon.back")}>{t("soon.back")}</Button></div>
  </div>
</div>

<style>
  .soon { display: flex; flex-direction: column; align-items: center; text-align: center; gap: 6px; padding-top: 16vh; }
  h1 { font-size: 27px; font-weight: 700; letter-spacing: -0.03em; line-height: 1.15; overflow-wrap: anywhere; max-width: 100%; margin-top: 6px; }
  div > div { margin-top: 12px; }
</style>
