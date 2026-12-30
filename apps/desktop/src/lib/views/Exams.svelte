<script lang="ts">
  import type { ExamView } from "../bindings/ExamView";
  import { exams } from "../commands";
  import { kindName, region, t } from "../i18n/index.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate, formatHundredths, formatTime, inDays } from "./format";
  import { load } from "./load.svelte";
  import { arrows } from "./nav";
  import Panel from "./Panel.svelte";
  import Subject from "./Subject.svelte";

  let tab = $state<"upcoming" | "history" | "grades">("upcoming");
  let period = $state<"term" | "schoolYear" | "all">("term");
  let picked = $state.raw<ExamView>();
  const answer = load(() => exams(period));
  const data = $derived(answer.data);
  const upcoming = $derived([
    ...(data?.periods.map((item) => ({
      key: `p${item.start}`,
      title: `${item.name ?? t("exams.period.derived")} · ${formatDate(region(), item.start)} – ${formatDate(region(), item.end)}`,
      exams: item.exams,
    })) ?? []),
    ...(data?.weeks.map((item) => ({ key: `w${item.weekStart}`, title: t("exams.week.of", formatDate(region(), item.weekStart)), exams: item.exams })) ?? []),
  ].filter((group) => group.exams.length));
  const none = $derived(data && !data.next && !upcoming.length && !data.history.length);
  const when = (exam: ExamView) =>
    [formatDate(region(), exam.date), exam.startTime && formatTime(region(), exam.startTime), exam.room].filter(Boolean).join(" · ");
</script>

{#snippet row(exam: ExamView, index: number)}
  <li>
    <button class="row" data-cell="{index},0,1,1" onclick={() => (picked = exam)}>
      <span>★ {exam.title}</span>
      {#if exam.subject}<Subject subject={exam.subject} />{/if}
      <span class="num">{when(exam)}</span>
      <b class="num">{exam.completed ? `✓ ${t("exams.status.done")}` : inDays(region(), exam.daysUntil)}</b>
    </button>
  </li>
{/snippet}

<svelte:head><title>{t("exams.title")} – Tabula</title></svelte:head>

<h1>{t("exams.title")}</h1>
{#if answer.error}<Failure error={answer.error} />{/if}

<Segmented
  tabs
  label={t("exams.title")}
  options={(["upcoming", "history", "grades"] as const).map((value) => ({ value, text: t(value === "grades" ? "grades.title" : `exams.segment.${value}`) }))}
  value={tab}
  onpick={(value) => (tab = value)}
/>

{#if data && tab === "upcoming"}
  <div {@attach arrows}>
    {#if data.next}
      <section class="card hero">
        <h2>{t("exams.next.title")}</h2>
        <ul class="rows">{@render row(data.next, 0)}</ul>
      </section>
    {/if}
    {#each upcoming as group, g (group.key)}
      <section class="card">
        <h2>{group.title}</h2>
        <ul class="rows">
          {#each group.exams as exam, index (exam.id)}{@render row(exam, (g + 1) * 1000 + index)}{/each}
        </ul>
      </section>
    {/each}
    {#if none}<p class="empty">{t("exams.empty.detail")}</p>
    {:else if !data.next && !upcoming.length}<p class="empty">{t("exams.empty.upcoming.title")}</p>{/if}
  </div>
{:else if data && tab === "history"}
  <ul class="rows" {@attach arrows}>
    {#each data.history as exam, index (exam.id)}{@render row(exam, index)}{:else}
      <li class="empty">{t("exams.empty.history.detail")}</li>
    {/each}
  </ul>
{:else if data}
  <div class="bar">
    <label>
      {t("grades.period")}
      <select bind:value={period}>
        <option value="term">{t("grades.period.term")}</option>
        <option value="schoolYear">{t("grades.period.schoolYear")}</option>
        <option value="all">{t("grades.period.all")}</option>
      </select>
    </label>
  </div>
  {#if !data.grades.grades.length}
    <p class="empty">{period === "all" ? t("grades.empty.message") : t("grades.empty.period")}</p>
  {:else}
    {#if data.grades.overallHundredths !== null}
      <p class="card">{t("grades.overall")}: <b class="num big">{formatHundredths(region(), data.grades.overallHundredths)}</b></p>
    {/if}
    {#each data.grades.subjects as average (average.subject.id)}
      <section class="card">
        <h2>
          <Subject subject={average.subject} />
          <span class="num">{formatHundredths(region(), average.averageHundredths)}</span>
          <small>{t("grades.count", average.count)}</small>
        </h2>
        <ul class="rows">
          {#each data.grades.grades.filter((grade) => grade.subject.id === average.subject.id) as grade (grade.id)}
            <li class="row">
              <b class="num">{formatHundredths(region(), grade.valueHundredths)}</b>
              <span>{grade.title || t("grades.untitled")}</span>
              <span>{t("grades.weight", formatHundredths(region(), grade.weightHundredths))}</span>
              <span class="num">{formatDate(region(), grade.date)}</span>
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  {/if}
{/if}

{#if picked}
  <Panel title={picked.title} onclose={() => (picked = undefined)}>
    {#if picked.subject}<p><Subject subject={picked.subject} /></p>{/if}
    <p>{kindName("exams.kind", picked.kind)}</p>
    <p class="num">{when(picked)}{picked.endTime ? ` – ${formatTime(region(), picked.endTime)}` : ""}</p>
    {#if picked.building}<p>{t("timetable.detail.field.building")}: {picked.building}</p>{/if}
    {#if picked.topics.length}
      <h3>{t("exams.detail.topics")}</h3>
      <ul>{#each picked.topics as topic, index (index)}<li>{topic}</li>{/each}</ul>
    {/if}
  </Panel>
{/if}
