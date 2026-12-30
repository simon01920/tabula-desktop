<script lang="ts">
  import { resolve } from "$app/paths";
  import type { LessonView } from "../bindings/LessonView";
  import type { RotationView } from "../bindings/RotationView";
  import { lessonDetail, timetableWeek, today } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate, formatDuration, formatTime, inDays } from "./format";
  import LessonPanel from "./LessonPanel.svelte";
  import { load } from "./load.svelte";
  import { arrows } from "./nav";
  import Subject from "./Subject.svelte";

  const view = load(today, 5_000);
  const week = load(() => timetableWeek(), 30_000);
  const data = $derived(view.data);
  // Before and after school the hero says what to bring to the next lesson.
  const nextId = $derived(data?.state === "beforeSchool" || data?.state === "afterSchool" ? data.next?.id : undefined);
  const nextDate = $derived(nextId ? data!.next!.date : undefined);
  const bring = load(async () => (nextId && nextDate ? (await lessonDetail(nextId, nextDate)).bringList : []), 60_000);
  const earlier = $derived(
    week.data?.week?.days.find((day) => day.date === data?.date)?.lessons.filter((lesson) => data && lesson.end <= data.now) ?? [],
  );
  let allDue = $state(false);
  let picked = $state.raw<LessonView>();
  const hero = $derived(data?.current ?? data?.next ?? null);
  const time = (value: string) => formatTime(region(), value);
  const place = (lesson: LessonView) => [lesson.room, lesson.teacher].filter(Boolean).join(" · ");
  const rotationName = ({ kind, index, label }: RotationView) =>
    kind === "day"
      ? (label ?? t("timetable.cycle.numberedDay", index))
      : label
        ? t("timetable.cycle.namedWeek", label)
        : t("timetable.cycle.numberedWeek", index);
  const headers = {
    noTimetable: "today.empty.noTimetable.title",
    beforeSchool: "today.header.first",
    inLesson: "today.header.now",
    break: "today.header.break",
    afterSchool: "today.header.dayOver",
    dayOff: "today.header.free",
    holiday: "today.header.holiday",
  };
</script>

{#snippet rows(lessons: LessonView[])}
  <ul class="rows" {@attach arrows}>
    {#each lessons as lesson, index (lesson.id)}
      <li>
        <button class="row" data-cell="{index},0,1,1" onclick={() => (picked = lesson)}>
          <span class="num">{time(lesson.startTime)}</span>
          <Subject subject={lesson.subject} />
          <span>{lesson.room ?? ""}</span>
          {#if lesson.status !== "scheduled"}
            <span class={lesson.status === "cancelled" ? "bad" : "changed"}>
              {lesson.status === "cancelled" ? "✕" : "⇄"}
              {kindName("lesson.status", lesson.status)}
            </span>
          {/if}
        </button>
      </li>
    {/each}
  </ul>
{/snippet}

<svelte:head><title>{t("shell.tab.today")} – Tabula</title></svelte:head>

<h1>
  {t("shell.tab.today")}
  {#if data}
    <small>
      {formatDate(region(), data.date, { weekday: "long", day: "numeric", month: "long" })}
      {#if data.rotation}· {rotationName(data.rotation)}{/if}
    </small>
  {/if}
</h1>

{#if view.error}<Failure error={view.error} />{/if}

<!-- Speaks only when the state or the lesson changes; the minutes in the card stay silent. -->
<p class="hidden" role="status" lang={data && langOf(headers[data.state as keyof typeof headers])}>{data && data.state !== "noTimetable" ? `${t(headers[data.state])}: ${hero?.subject.name ?? ""}` : ""}</p>

{#if data?.state === "noTimetable"}
  <p class="empty">{t("today.empty.noTimetable.message")}</p>
{:else if data}
  <div class="columns">
    <section class="card hero" data-state={data.state}>
      <p class="kicker">
        {#if data.state === "inLesson"}<span class="now">{t("now.marker")}</span>{:else}<span lang={langOf(headers[data.state])}>{t(headers[data.state])}</span>{/if}
        {#if data.state === "inLesson" && data.current}{t("today.hero.until", time(data.current.endTime))}{/if}
      </p>
      {#if data.holidayName}<p><b>{data.holidayName}</b></p>{/if}
      {#if hero}
        {#if data.state === "afterSchool" || data.state === "dayOff" || data.state === "holiday"}
          <p>{t("today.header.nextLesson")}: {formatDate(region(), hero.date, { weekday: "long", day: "numeric", month: "long" })}</p>
        {/if}
        <button class="heroLesson" onclick={() => (picked = hero)}>
          <Subject subject={hero.subject} />
          {#if data.state !== "inLesson"}<span class="num">{time(hero.startTime)}</span>{/if}
        </button>
        {#if place(hero)}<p>{place(hero)}</p>{/if}
      {:else}
        <p>{t("today.header.nothingAhead")}</p>
      {/if}
      {#if data.state === "inLesson" && data.remainingMs !== null}
        <progress max="1" value={data.progress ?? 0} aria-label={t("today.header.timeLeft")}></progress>
        <p class="num big">{t("widget.countdown.leftPhrase", formatDuration(region(), data.remainingMs))}</p>
        {#if data.next}
          <p>{t("today.header.next")}: {time(data.next.startTime)} · {data.next.subject.name} · {data.next.room ?? ""}</p>
        {/if}
      {:else if (data.state === "beforeSchool" || data.state === "break") && data.untilNextMs !== null}
        <p class="num big">{t("widget.countdown.inPhrase", formatDuration(region(), data.untilNextMs))}</p>
      {/if}
      {#if bring.data?.length}<p>{t("today.hero.bring", bring.data.join(", "))}</p>{/if}
    </section>

    <section class="card">
      <h2>{t("today.section.dueToday")}</h2>
      {#if data.overdueCount}
        <p>
          <a class="bad" href="{resolve('/tasks')}?group=overdue">⚠ {t("today.tasks.overdueRow", data.overdueCount)} ›</a>
        </p>
      {/if}
      <ul class="rows">
        {#each data.tasksDueToday.slice(0, allDue ? undefined : 5) as task (task.id)}
          <li class="row">
            <span>○ {task.title}</span>
            {#if task.subject}<Subject subject={task.subject} />{/if}
            {#if task.dueTime}
              <span class="num">{task.studyStart ? `${time(task.studyStart)}–` : ""}{time(task.dueTime)}</span>
            {/if}
          </li>
        {:else}
          <li lang={langOf("today.due.none")}>{t("today.due.none")}</li>
        {/each}
      </ul>
      {#if data.tasksDueToday.length > 5 && !allDue}
        <button lang={langOf("today.due.all")} onclick={() => (allDue = true)}>{t("today.due.all", data.tasksDueToday.length)}</button>
      {/if}
      {#if data.nextExam && data.nextExam.daysUntil <= 14}
        <h2>{t("today.section.nextExam")}</h2>
        <p>
          <a href={resolve("/exams")}>★ {data.nextExam.title}</a> · {data.nextExam.subject?.name ?? ""} ·
          {inDays(region(), data.nextExam.daysUntil)}
        </p>
      {/if}
    </section>

    <section class="card">
      <h2>{t("today.section.restOfToday")}</h2>
      {#if data.restOfToday.length}{@render rows(data.restOfToday)}{:else}<p>{t(data.state === "dayOff" || data.state === "holiday" ? "today.header.free" : "today.header.dayOver")}</p>{/if}
      {#if earlier.length}
        <h2>{t("today.section.earlier")}</h2>
        {@render rows(earlier)}
      {/if}
    </section>
  </div>
{/if}

{#if picked}<LessonPanel lesson={picked} onclose={() => (picked = undefined)} />{/if}
