<script lang="ts">
  import { resolve } from "$app/paths";
  import { updateNotes } from "../commands";
  import { getLocale, langOf, region, t } from "../i18n/index.svelte";
  import Card from "../ui/Card.svelte";
  import Icon from "../ui/Icon.svelte";
  import Failure from "../views/Failure.svelte";
  import { load } from "../views/load.svelte";
  import { updates } from "./updates.svelte";

  /** What changed in this version, in earlier ones, and in the one that waits. Not drawn: the rows are the settings' own. */
  const notes = load(() => {
    void updates.status?.offer; // a new version brings new notes
    return updateNotes(getLocale());
  }, 3_600_000);
  const day = (at: number) => new Intl.DateTimeFormat(region(), { day: "numeric", month: "long", year: "numeric" }).format(at);
</script>

<svelte:head><title>{t("updates.news")} – Tabula</title></svelte:head>

<div class="pad">
  <div class="settings">
    <a class="crumb" href={resolve("/settings/[[what]]", { what: "updates" })} lang={langOf("settings.updates")}><Icon name="back" />{t("settings.updates")}</a>
    <h1 lang={langOf("updates.news")}>{t("updates.news")}</h1>
    {#if notes.error}<Failure error={notes.error} />{/if}
    {#if notes.data?.length}
      <Card>
        {#each notes.data as entry (entry.version)}
          <div class="setting">
            <div class="grow">
              <h2 class="num">Tabula {entry.version}</h2>
              <p class="q num">{day(entry.publishedAt)}</p>
              <ul lang={entry.language}>{#each entry.lines as line, index (index)}<li>{line}</li>{/each}</ul>
            </div>
          </div>
        {/each}
      </Card>
    {:else if notes.data}<p class="q" lang={langOf("updates.news.none")}>{t("updates.news.none")}</p>{/if}
  </div>
</div>

<style>
  h2 { font-size: 15px; }
  ul { display: grid; gap: 5px; margin-top: 8px; }
  li { padding-left: 15px; position: relative; overflow-wrap: anywhere; }
  li::before { content: ""; position: absolute; left: 3px; top: 8px; width: 4px; height: 4px; border-radius: 50%; background: var(--edge); }
</style>
