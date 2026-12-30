<script lang="ts">
  import type { DayView } from "../bindings/DayView";
  import type { LessonView } from "../bindings/LessonView";
  import { library, timetableWeek, today } from "../commands";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Failure from "./Failure.svelte";
  import { addDays, formatDate, formatTime, stepDate } from "./format";
  import LessonButton from "./LessonButton.svelte";
  import LessonPanel from "./LessonPanel.svelte";
  import { load } from "./load.svelte";
  import { columns, dayCells, lanes, minutes, type Cell } from "./logic";
  import { arrows } from "./nav";

  const views = ["grid", "timeBlocks", "day", "tiles", "list"] as const;
  const stored = (key: string) => localStorage.getItem(`timetable.${key}`);
  let chosen = $state<(typeof views)[number]>(views.find((name) => name === stored("view")) ?? "grid");
  let turned = $state(stored("turned") === "yes");
  let date = $state<string>();
  let timetableId = $state<string>();
  let dayDate = $state<string>();
  let picked = $state.raw<LessonView>();
  let width = $state(1000);
  let windowWidth = $state(1000);

  const answer = load(() => timetableWeek(date, timetableId));
  const all = load(library, 60_000);
  const clock = load(today);
  const week = $derived(answer.data?.week);
  const cols = $derived(week ? columns(week) : []);
  // The one rule: the list below 600 px, or when fewer than three period columns of 64 px fit.
  const narrow = $derived(windowWidth < 600 || Math.floor((width - 90) / 64) < 3);
  const view = $derived(narrow && chosen === "grid" ? "list" : chosen);
  const day = $derived(
    week?.days.find((item) => item.date === dayDate) ?? week?.days.find((item) => item.isToday) ?? week?.days[0],
  );
  const hasLessons = $derived(week?.days.some((item) => item.lessons.length) ?? false);

  function choose(name: (typeof views)[number]) {
    chosen = name;
    localStorage.setItem("timetable.view", name);
  }
  function turn() {
    turned = !turned;
    localStorage.setItem("timetable.turned", turned ? "yes" : "no");
  }
  const move = (days: number) => (date = stepDate(date, clock.data?.date ?? week!.weekStart, days));
  const time = (value: string) => formatTime(region(), value);
  const weekday = (value: string) => formatDate(region(), value);
  const current = (lesson: LessonView) => lesson.id === week?.currentLessonId;
  const nowColumn = $derived.by(() => {
    for (const item of week?.days ?? []) {
      for (const cell of dayCells(item.lessons, cols)) if (cell.lessons.some(current)) return cell.col;
    }
    return -1;
  });
  const grid = $derived(week?.days.map((item) => ({ day: item, cells: dayCells(item.lessons, cols) })) ?? []);

  // Time blocks: one pixel scale for the whole week.
  const times = $derived(week?.days.flatMap((item) => item.lessons) ?? []);
  const first = $derived(Math.min(...times.map((lesson) => minutes(lesson.startTime))));
  const last = $derived(Math.max(...times.map((lesson) => minutes(lesson.endTime))));
  // rem per minute (2 px at the default size), so blocks grow with the text: a shortened 30 min lesson keeps its lines.
  const scale = 1 / 7;
  // The minute of the day now, read off any of today's lessons: the zone is the app's, not the browser's.
  const nowMinute = $derived.by(() => {
    const lesson = week?.days.find((item) => item.isToday)?.lessons[0];
    if (!lesson || !clock.data) return null;
    const minute = minutes(lesson.startTime) + (clock.data.now - lesson.start) / 60000;
    return minute >= first && minute <= last ? minute : null;
  });
</script>

<svelte:head><title>{t("shell.tab.timetable")} – Tabula</title></svelte:head>

<svelte:window bind:innerWidth={windowWidth} />

<h1>{t("shell.tab.timetable")}{#if week} <small>{week.timetable.emoji ?? ""} {week.timetable.name}</small>{/if}</h1>

{#if answer.error}<Failure error={answer.error} />{/if}

{#snippet dayHead(item: DayView)}
  <span class={{ today: item.isToday }}>{weekday(item.date)}{item.isToday ? ` · ${t("timetable.list.todayTag")}` : ""}</span>
  {#if item.rotation?.kind === "day"}<small>{item.rotation.label ?? t("timetable.cycle.numberedDay", item.rotation.index)}</small>{/if}
  {#if item.holidayName}<small>{item.holidayName}</small>{:else if item.isCancelled}
    <small class="bad">✕ {t("timetable.day.cancelled")}</small>
  {/if}
{/snippet}

{#snippet stack(cell: Cell, spot: string, on: string)}
  {#if cell.lessons.length}
    <div class="stack">
      {#each cell.lessons as lesson, lane (lesson.id)}
        <LessonButton {lesson} current={current(lesson)} cell="{spot},{lane}" onpick={(it) => (picked = it)} />
      {/each}
    </div>
  {:else}
    <!-- Nothing to do here yet, so not a button; still a stop for the arrows. -->
    <div class="free" data-cell={spot}>
      <span class="hidden">
        {formatDate(region(), on, { weekday: "long" })},
        {cols[cell.col].number === null ? time(cols[cell.col].startTime) : t("timetable.detail.period", cols[cell.col].number!)},
        {t("timetable.list.free")}
      </span>
    </div>
  {/if}
{/snippet}

{#snippet periodHead(index: number)}
  <span class={{ now: index === nowColumn }}>{cols[index].label ?? cols[index].number ?? time(cols[index].startTime)}</span>
  {#if cols[index].label ?? cols[index].number}<small class="num">{time(cols[index].startTime)}</small>{/if}
{/snippet}

{#snippet blocks(list: LessonView[], column: number)}
  {#each lanes(list) as item, row (item.lesson.id)}
    <div
      class="block"
      style:top="{(minutes(item.lesson.startTime) - first) * scale}rem"
      style:height="{(minutes(item.lesson.endTime) - minutes(item.lesson.startTime)) * scale}rem"
      style:left="{(item.lane / item.of) * 100}%"
      style:width="{100 / item.of}%"
    >
      <LessonButton lesson={item.lesson} current={current(item.lesson)} cell="{row},{column},1,1" onpick={(it) => (picked = it)} />
    </div>
  {/each}
{/snippet}

{#if answer.data && !week}
  <p class="empty">{t("timetable.empty.noTimetable.message")}</p>
{:else if week}
  <div class="bar">
    <button aria-label={t("timetable.week.previous")} title={t("timetable.week.previous")} onclick={() => move(-7)}>‹</button>
    <button onclick={() => { date = undefined; dayDate = undefined; }}>{t("timetable.week.today")}</button>
    <button aria-label={t("timetable.week.next")} title={t("timetable.week.next")} onclick={() => move(7)}>›</button>
    <span class="num" aria-live="polite">
      {t("timetable.week.range", formatDate(region(), week.weekStart, { day: "numeric", month: "short" }), formatDate(region(), addDays(week.weekStart, 6), { day: "numeric", month: "short", year: "numeric" }))}
      {#if week.rotation}· <b>{week.rotation.label ? t("timetable.cycle.namedWeek", week.rotation.label) : t("timetable.cycle.numberedWeek", week.rotation.index)}</b>{/if}
    </span>
    {#if (all.data?.timetables.length ?? 0) > 1}
      <select aria-label={t("shell.tab.timetable")} value={week.timetable.id} onchange={(event) => (timetableId = event.currentTarget.value)}>
        {#each all.data!.timetables as item (item.id)}<option value={item.id}>{item.name}</option>{/each}
      </select>
    {/if}
    <div class="segment" role="group" aria-label={t("timetable.options.view")}>
      {#each views as name (name)}
        <button lang={langOf(`timetable.view.${name}`)} aria-pressed={chosen === name} onclick={() => choose(name)}>{t(`timetable.view.${name}`)}</button>
      {/each}
    </div>
    {#if view === "grid"}<button aria-pressed={turned} onclick={turn}>⇅ {t("settings.gridLayout.periodsAsRows")}</button>{/if}
  </div>

  {#if !hasLessons && !week.days.some((item) => item.holidayName)}<p class="empty">{t("timetable.empty.noLessons.title")}</p>{/if}

  <div class="timetable" bind:clientWidth={width} {@attach arrows}>
    {#if view === "grid" && !turned}
      <table class="grid days">
        <thead>
          <tr>
            <td></td>
            {#each cols as col, index (col.startTime)}<th scope="col">{@render periodHead(index)}</th>{/each}
          </tr>
        </thead>
        <tbody>
          {#each grid as row, r (row.day.date)}
            <tr>
              <th scope="row">{@render dayHead(row.day)}</th>
              {#each row.cells as cell (cell.col)}
                <td colspan={cell.span}>{@render stack(cell, `${r},${cell.col},1,${cell.span}`, row.day.date)}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    {:else if view === "grid"}
      <table class="grid periods">
        <thead>
          <tr>
            <td></td>
            {#each grid as row (row.day.date)}<th scope="col">{@render dayHead(row.day)}</th>{/each}
          </tr>
        </thead>
        <tbody>
          {#each cols as col, index (col.startTime)}
            <tr>
              <th scope="row">{@render periodHead(index)}</th>
              {#each grid as column, c (column.day.date)}
                {#each column.cells.filter((cell) => cell.col === index) as cell (cell.col)}
                  <td rowspan={cell.span}>{@render stack(cell, `${index},${c},${cell.span},1`, column.day.date)}</td>
                {/each}
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    {:else if view === "timeBlocks"}
      <div class="week">
        {#each week.days as item, column (item.date)}
          <section>
            <h2>{@render dayHead(item)}</h2>
            <div class="track" style:height="{hasLessons ? (last - first) * scale : 0}rem">
              {@render blocks(item.lessons, column)}
              {#if item.isToday && nowMinute !== null}
                <div class="nowline" style:top="{(nowMinute - first) * scale}rem"></div>
              {/if}
            </div>
          </section>
        {/each}
      </div>
    {:else if view === "day" && day}
      <div class="bar">
        {#each week.days as item (item.date)}
          <button aria-pressed={item.date === day.date} onclick={() => (dayDate = item.date)}>{weekday(item.date)}</button>
        {/each}
      </div>
      <h2>{@render dayHead(day)}</h2>
      <ul class="rows">
        {#each day.lessons as lesson, index (lesson.id)}
          <li><LessonButton {lesson} full current={current(lesson)} cell="{index},0,1,1" onpick={(it) => (picked = it)} /></li>
        {:else}
          <li>{t("timetable.day.noLessons")}</li>
        {/each}
      </ul>
    {:else}
      <div class={view === "tiles" ? "tiles" : "list"}>
        {#each week.days as item, column (item.date)}
          <section>
            <h2>{@render dayHead(item)}</h2>
            <ul class="rows">
              {#each item.lessons as lesson, index (lesson.id)}
                <li>
                  <LessonButton
                    {lesson}
                    full
                    current={current(lesson)}
                    cell={view === "tiles" ? `${index},${column},1,1` : `${column * 100 + index},0,1,1`}
                    onpick={(it) => (picked = it)}
                  />
                </li>
              {:else}
                <li>{t("timetable.day.noLessons")}</li>
              {/each}
            </ul>
          </section>
        {/each}
      </div>
    {/if}
  </div>

  <details class="legend">
    <summary>{t("timetable.legend.title")}</summary>
    <ul>
      <li>✕ {t("lesson.status.cancelled")}</li>
      <li>⊘ {t("lesson.badge.absent")}</li>
      <li>★ {t("lesson.badge.exam")}</li>
      <li>✓ {t("timetable.legend.tasks")}</li>
      <li>⇄ {t("lesson.status.modified")}, {t("lesson.status.added")}</li>
    </ul>
  </details>
{/if}

{#if picked}<LessonPanel lesson={picked} onclose={() => (picked = undefined)} />{/if}
