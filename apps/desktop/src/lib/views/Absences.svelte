<script lang="ts">
  import type { AbsenceGroupView } from "../bindings/AbsenceGroupView";
  import { absences } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate } from "./format";
  import { load } from "./load.svelte";
  import Subject from "./Subject.svelte";

  const answer = load(absences);
  const summary = $derived(answer.data?.summary);
  const line = (group: AbsenceGroupView) =>
    group.level === "exceeded"
      ? `⚠ ${t("absences.line.over", group.count, group.allowance!, group.difference!)}`
      : group.level === "reached"
        ? `⚠ ${t("absences.line.reached", group.count, group.allowance!)}`
        : group.level === "under"
          ? t("absences.line.used", group.allowance!, group.count, group.difference!)
          : t("absences.line.count", group.count);
</script>

<svelte:head><title>{t("settings.absences.title")} – Tabula</title></svelte:head>

<h1>{t("settings.absences.title")}</h1>
{#if answer.error}<Failure error={answer.error} />{/if}

{#if answer.data && !summary?.trackingEnabled}
  <p class="empty">{t("onboarding.absences.off")}</p>
{:else if summary && !summary.groups.length}
  <p class="empty" lang={langOf("absences.empty.none")}>{t("absences.empty.none")}</p>
{:else if summary}
  <p>
    {t("absences.period.footer", t("absences.period.range", formatDate(region(), summary.periodStart, { dateStyle: "medium" }), formatDate(region(), summary.periodEnd, { dateStyle: "medium" })))}
    · {t("absences.line.missed", summary.total)}
  </p>
  <ul class="rows">
    {#each summary.groups as group (`${group.subject?.id}${group.lessonType}`)}
      <li class="row">
        {#if group.subject}<Subject subject={group.subject} />{/if}
        {#if group.lessonType}<span>{kindName("lessonType", group.lessonType)}</span>{/if}
        <span class={["num", { bad: group.level === "exceeded" }]}>{line(group)}</span>
      </li>
    {/each}
  </ul>
  {#if summary.untracked}<p lang={langOf("absences.untracked")}>{t("absences.untracked", summary.untracked)}</p>{/if}
  {#if summary.cancelledCount}<p lang={langOf("absences.cancelled")}>{t("absences.cancelled", summary.cancelledCount)}</p>{/if}
{/if}
