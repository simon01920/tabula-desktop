<script lang="ts">
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import type { Snippet } from "svelte";
  import { absences, appInfo } from "../lib/commands";
  import { getLocale, setLocale, t } from "../lib/i18n/index.svelte";
  import { languages, type Locale } from "../lib/i18n/core";
  import { load } from "../lib/views/load.svelte";

  let { children }: { children: Snippet } = $props();
  const absent = load(absences, 60_000);
  const info = load(appInfo, 3_600_000);
  const links = $derived([
    { path: "/", key: "shell.tab.today" },
    { path: "/timetable", key: "shell.tab.timetable" },
    { path: "/tasks", key: "tasks.title" },
    { path: "/exams", key: "exams.title" },
    // As on mobile: only when absences are tracked.
    ...(absent.data?.summary?.trackingEnabled ? [{ path: "/absences", key: "settings.absences.title" }] : []),
  ] as { path: "/" | "/timetable" | "/tasks" | "/exams" | "/absences"; key: string }[]);
  document.documentElement.lang = getLocale();
</script>

<nav>
  {#each links as link (link.path)}
    <a href={resolve(link.path)} aria-current={page.url.pathname === resolve(link.path) ? "page" : undefined}>{t(link.key)}</a>
  {/each}
  <label>
    <span class="hidden">{t("settings.language.title")}</span>
    <select value={getLocale()} onchange={(event) => setLocale(event.currentTarget.value as Locale)}>
      {#each Object.entries(languages) as [code, [name]] (code)}<option value={code} lang={code}>{name}</option>{/each}
    </select>
  </label>
  {#if info.data?.profile === "debug"}<small>{info.data.version} debug</small>{/if}
</nav>
<main>{@render children()}</main>
