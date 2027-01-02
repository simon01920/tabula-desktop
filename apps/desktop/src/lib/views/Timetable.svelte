<script lang="ts">
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import type { CalendarImport } from "../bindings/CalendarImport";
  import type { DayView } from "../bindings/DayView";
  import type { LessonView } from "../bindings/LessonView";
  import { lessonForm, library, timetableForm, timetableWeek } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Details from "../shell/Details.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Month from "../ui/Month.svelte";
  import PlusTile from "../ui/PlusTile.svelte";
  import Popover from "../ui/Popover.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import { chooseCalendar } from "./calendar";
  import CalendarDialog from "./CalendarDialog.svelte";
  import Failure from "./Failure.svelte";
  import { daysBetween, formatDate, formatRange, formatTime, stepDate } from "./format";
  import LessonDetails from "./LessonDetails.svelte";
  import LessonDialog, { type NewLesson } from "./LessonDialog.svelte";
  import LessonRows from "./LessonRows.svelte";
  import LessonTile from "./LessonTile.svelte";
  import { load } from "./load.svelte";
  import { columns, dayCells, lessonIdOf, weeksTo, type Cell } from "./logic";
  import MoreLessons from "./MoreLessons.svelte";
  import { arrows } from "./nav";
  import { command } from "./menus";
  import { area, offer } from "../ui/offers";
  import { dayText, periodText, rotationName } from "./texts";
  import TimetablesDialog from "./TimetablesDialog.svelte";
  import WeekByTime from "./WeekByTime.svelte";

  const views = ["grid", "timeBlocks", "day", "list"] as const;
  const stored = (key: string) => localStorage.getItem(`timetable.${key}`);
  let chosen = $state<(typeof views)[number]>(views.find((name) => name === stored("view")) ?? "grid");
  // A lesson elsewhere leads here: its week, with the lesson chosen.
  let date = $state(page.url.searchParams.get("date") ?? undefined);
  let timetableId = $state<string>();
  let dayDate = $state<string>();
  let picked = $state(page.url.searchParams.get("lesson") ?? undefined);
  let adding = $state.raw<NewLesson>();
  let importing = $state.raw<CalendarImport>();
  let choosing = $state(false);
  let width = $state(1000);

  const answer = load(() => timetableWeek(date, timetableId));
  const all = load(library, 60_000);
  /** Of this school year; the archived ones are of earlier years. */
  const ofYear = $derived(all.data?.timetables.filter((item) => !item.isArchived) ?? []);
  const week = $derived(answer.data?.week);
  const now = $derived(shell.day.data?.now ?? 0);
  const today = $derived(shell.day.data?.date);
  const cols = $derived(week ? columns(week) : []);
  // The one rule: the list below 600 px, or when fewer than three period columns of 64 px fit.
  const narrow = $derived(shell.width < 600 || Math.floor((width - 52) / 68) < 3);
  const view = $derived(narrow && chosen === "grid" ? "list" : chosen);
  const day = $derived(week?.days.find((item) => item.date === dayDate) ?? week?.days.find((item) => item.isToday) ?? week?.days[0]);
  const lessons = $derived(week?.days.flatMap((item) => item.lessons) ?? []);
  const selected = $derived(lessons.find((lesson) => lesson.id === picked));

  // The weeks of the cycle, and the lessons that are taught in only one of them.
  const id = $derived(week?.timetable.id);
  const form = load(async () => (id ? timetableForm(id) : undefined), 60_000);
  const cycle = $derived(form.data?.rotation.kind === "weekCycle" ? form.data.rotation : undefined);
  const weekName = (index: number) => cycle?.labels?.[index - 1] ?? String(index);
  const alternating = $derived(cycle && week?.rotation ? [...new Set(lessons.map((lesson) => lessonIdOf(lesson.id)).filter(Boolean))].join() : "");
  const single = load(async () => {
    if (!alternating) return; // not an empty set: that would count as the answer
    const ids = alternating.split(",");
    const forms = await Promise.all(ids.map((lesson) => lessonForm(lesson)));
    return new Set(ids.filter((_, index) => forms[index].cycleWeeks.length === 1));
  }, 3_600_000);
  const onlyWeek = (lesson: LessonView) => (cycle && week?.rotation && single.data?.has(lessonIdOf(lesson.id) ?? "") ? weekName(week.rotation.index) : undefined);

  const signs = $derived({
    now: lessons.some((lesson) => lesson.id === week?.currentLessonId),
    tasks: lessons.some((lesson) => lesson.badges[0] === "tasks"),
    exam: lessons.some((lesson) => lesson.badges[0] === "exam"),
    change: lessons.some((lesson) => lesson.badges[0] === "change" && lesson.status !== "added"),
    cancelled: lessons.some((lesson) => lesson.badges[0] === "cancelled"),
    absent: lessons.some((lesson) => lesson.badges[0] === "absent"),
    added: lessons.some((lesson) => lesson.badges[0] === "change" && lesson.status === "added"),
    week: lessons.some((lesson) => !lesson.badges.length && onlyWeek(lesson)),
  });

  function choose(name: (typeof views)[number]) {
    chosen = name;
    localStorage.setItem("timetable.view", name);
  }
  const move = (days: number) => (date = stepDate(date, today ?? week!.weekStart, days));
  function chooseWeek(index: number) {
    if (!week?.rotation || !cycle || !today) return;
    const ahead = Math.floor((daysBetween(today, week.weekStart) + 6) / 7);
    const weeks = weeksTo(index, week.rotation.index, cycle.length, ahead);
    if (weeks) date = stepDate(week.weekStart, today, weeks * 7);
  }
  function pick(lesson: LessonView) {
    picked = lesson.id;
    if (!shell.inspectorOpen) shell.toggleInspector();
  }
  function goTo(next: string) {
    date = next;
    dayDate = next;
  }
  const importCalendar = () => chooseCalendar().then((found) => (importing = found));
  function imported(isNew: boolean, from?: string) {
    if (!isNew) return void goto(resolve("/exams"));
    [timetableId, date, dayDate] = [undefined, from, from];
  }
  const time = (value: string) => formatTime(region(), value);
  const addLesson = (start: NewLesson) => [command("timetable.add", "plus", () => (adding = start))];
  const current = (lesson: LessonView) => lesson.id === week?.currentLessonId;
  const grid = $derived(week?.days.map((item) => ({ day: item, cells: dayCells(item.lessons, cols) })) ?? []);
  const nowColumn = $derived(grid.flatMap((row) => row.cells).find((cell) => cell.lessons.some(current))?.col ?? -1);
  const changed = (item: DayView) => item.isCancelled || item.lessons.some((lesson) => lesson.status !== "scheduled");
  const note = (lesson: LessonView) =>
    [
      current(lesson) && t("today.header.now"),
      lesson.status !== "scheduled" && kindName("lesson.status", lesson.status),
      periodText(lesson),
      lesson.openTasks > 0 && t("lesson.badge.tasks", lesson.openTasks),
      lesson.badges.includes("exam") && t("lesson.badge.exam"),
      lesson.badges.includes("absent") && t("lesson.badge.absent"),
    ].filter(Boolean).join(", ");
</script>

<svelte:head><title>{t("shell.tab.timetable")} – Tabula</title></svelte:head>

{#snippet dayHead(item: DayView)}
  <span class={["day", { today: item.isToday }]}>
    {formatDate(region(), item.date, { weekday: "short" })}<small class="num">{Number(item.date.slice(8))}</small>
    {#if item.rotation?.kind === "day"}<small>{rotationName(item.rotation)}</small>{/if}
    {#if changed(item)}<em data-tip={t("timetable.day.changed")}><Icon name="change" /><span class="hidden">{t("timetable.day.changed")}</span></em>{/if}
  </span>
{/snippet}

{#snippet periodHead(index: number)}
  <b class={["num", { now: index === nowColumn }]}>{cols[index].label ?? cols[index].number ?? time(cols[index].startTime)}</b>
  {#if cols[index].label ?? cols[index].number}<span class="num">{time(cols[index].startTime)}</span>{/if}
{/snippet}

{#snippet tile(lesson: LessonView, cell: string, low = false)}
  <LessonTile {lesson} {now} {low} {cell} current={current(lesson)} selected={lesson.id === picked} week={onlyWeek(lesson)} onpick={pick} />
{/snippet}

{#snippet stack(cell: Cell, spot: string, on: DayView)}
  {#if cell.lessons.length === 1}{@render tile(cell.lessons[0], `${spot},0`)}
  {:else if cell.lessons.length}
    <!-- Two share the cell; the rest waits behind the last one. -->
    <div class="stack">
      <div>{@render tile(cell.lessons[0], `${spot},0`, true)}</div>
      <div>
        {@render tile(cell.lessons[1], `${spot},1`, true)}
        {#if cell.lessons.length > 2}<MoreLessons lessons={cell.lessons.slice(2)} cell="{spot},2" onpick={pick} />{/if}
      </div>
    </div>
  {:else}
    {const col = $derived(cols[cell.col])}
    <button
      type="button"
      class="free"
      data-cell={spot}
      aria-label={[formatDate(region(), on.date, { weekday: "long" }), col.number === null ? time(col.startTime) : t("timetable.detail.period", col.number), t("timetable.list.free"), t("timetable.add")].join(", ")}
      onclick={() => (adding = { weekday: on.weekday, cycleDay: on.rotation?.kind === "day" ? on.rotation.index : undefined, periodId: col.id, start: col.startTime, end: col.endTime })}
      {@attach offer(() => addLesson({ weekday: on.weekday, cycleDay: on.rotation?.kind === "day" ? on.rotation.index : undefined, periodId: col.id, start: col.startTime, end: col.endTime }))}
    ><Icon name="plus" /></button>
  {/if}
{/snippet}

<div class="page" {@attach area(() => (week ? addLesson({ weekday: day?.weekday ?? 1, cycleDay: day?.rotation?.kind === "day" ? day.rotation.index : undefined }) : []))}>
  <div class="top">
    <PlusTile label={t("timetable.add")} lang={langOf("timetable.add")} aria-disabled={!week} onclick={() => week && (adding = { weekday: day?.weekday ?? 1, cycleDay: day?.rotation?.kind === "day" ? day.rotation.index : undefined })} />
    <h1 aria-live="polite">{week ? formatRange(region(), week.days[0]?.date ?? week.weekStart, week.days.at(-1)?.date ?? week.weekStart) : t("shell.tab.timetable")}</h1>
    {#if week}
      <span class="grow"></span>
      <div class="steps">
        <Button kind="icon" icon="back" label={t("timetable.week.previous")} onclick={() => move(-7)} />
        <Button onclick={() => { date = undefined; dayDate = undefined; }}>{t("timetable.week.today")}</Button>
        <Button kind="icon" icon="forward" label={t("timetable.week.next")} onclick={() => move(7)} />
      </div>
      {#if cycle && week.rotation && cycle.length <= 4}
        <Segmented
          label={t("timetable.view.timeBlocks")}
          options={Array.from({ length: cycle.length }, (_, index) => ({ value: String(index + 1), text: rotationName({ kind: "week", index: index + 1, label: cycle.labels?.[index] ?? null }) }))}
          value={String(week.rotation.index)}
          onpick={(value) => chooseWeek(Number(value))}
        />
      {:else if week.rotation}<span class="q">{rotationName(week.rotation)}</span>{/if}
      <div class="views">
        <Segmented
          label={t("timetable.options.view")}
          options={[{ value: "grid", text: t("timetable.periods"), lang: langOf("timetable.periods") }, { value: "timeBlocks", text: t("timetable.times"), lang: langOf("timetable.times") }]}
          value={chosen === "grid" || chosen === "timeBlocks" ? chosen : undefined}
          onpick={choose}
        />
        <Popover label={t("nav.moreActions")} role="menu" at="below-end">
          {#snippet trigger(attributes)}<Button kind="icon" icon="more" label={t("nav.moreActions")} lang={langOf("nav.moreActions")} {...attributes} />{/snippet}
          {#snippet children(close)}
            {#each ["day", "list"] as const as name (name)}
              <MenuItem checked={chosen === name} lang={langOf(`timetable.view.${name}`)} onpick={() => { close(); choose(name); }}>{t(`timetable.view.${name}`)}</MenuItem>
            {/each}
            <hr />
            <MenuItem icon="timetable" lang={langOf("calendar.import")} onpick={() => { close(); importCalendar(); }}>{t("calendar.import")}</MenuItem>
            {#if (all.data?.timetables.length ?? 0) > 1}
              <hr />
              {#each all.data!.timetables as item (item.id)}<MenuItem checked={item.id === week.timetable.id} onpick={() => { close(); timetableId = item.id; }}>{item.name}</MenuItem>{/each}
              {#if ofYear.length > 1}<MenuItem icon="timetable" lang={langOf("timetables.open")} onpick={() => { close(); choosing = true; }}>{t("timetables.open")}</MenuItem>{/if}
            {/if}
          {/snippet}
        </Popover>
      </div>
    {/if}
  </div>
  {#if answer.error}<Failure error={answer.error} />{/if}

  {#if answer.data && !week}
    <div class="blank"><span class="q"><Icon name="timetable" size={24} /></span><p class="q">{t("timetable.empty.noTimetable.message")}</p><Button lang={langOf("calendar.import")} onclick={importCalendar}>{t("calendar.import")}</Button></div>
  {:else if week}
    {#if !lessons.length && !week.days.some((item) => item.holidayName)}<p class="q none">{t("timetable.empty.noLessons.title")}</p>{/if}
    <div class={["sheet", { grid: view === "grid", rows: view === "day" || view === "list" }]} style:--rows={week.days.length} style:--columns={cols.length}>
      <div class="wide" bind:clientWidth={width}>
        {#if view === "grid"}
          <table {@attach arrows}>
            <caption class="hidden">{t("shell.tab.timetable")}</caption>
            <colgroup><col class="first" /><col span={cols.length} /></colgroup>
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
                  {#if row.day.holidayName && !row.day.lessons.length}
                    <td colspan={cols.length}><p class="holiday">{row.day.holidayName}</p></td>
                  {:else}
                    {#each row.cells as cell (cell.col)}<td colspan={cell.span}>{@render stack(cell, `${r},${cell.col},1,${cell.span}`, row.day)}</td>{/each}
                  {/if}
                </tr>
              {/each}
            </tbody>
          </table>
        {:else if view === "timeBlocks"}
          <WeekByTime {week} {now} {picked} {onlyWeek} onpick={pick} />
        {:else}
          {#if view === "day" && day}
            <Segmented label={t("timetable.view.day")} options={week.days.map((item) => ({ value: item.date, text: formatDate(region(), item.date, { weekday: "short", day: "numeric" }) }))} value={day.date} onpick={(value) => (dayDate = value)} />
          {/if}
          {#each view === "day" && day ? [day] : week.days as item (item.date)}
            <section>
              <h2 class={{ today: item.isToday }}>{dayText(item.date, today)}</h2>
              {#if item.lessons.length}<LessonRows lessons={item.lessons} selected={picked} now={week.currentLessonId} {note} onpick={pick} />
              {:else}<p class="q">{item.holidayName ?? t("timetable.day.noLessons")}</p>{/if}
            </section>
          {/each}
        {/if}
      </div>
      {#if view === "grid" && Object.values(signs).some(Boolean)}
        <div class="legend">
          {#if signs.now}<span><i class="ring"></i>{t("today.header.now")}</span>{/if}
          {#if signs.tasks}<span lang={langOf("timetable.sign.tasks")}><Icon name="tasks" size={14} />{t("timetable.sign.tasks")}</span>{/if}
          {#if signs.exam}<span><Icon name="exams" size={14} />{t("lesson.badge.exam")}</span>{/if}
          {#if signs.change}<span><Icon name="change" size={14} />{t("lesson.status.modified")}</span>{/if}
          {#if signs.cancelled}<span><Icon name="close" size={14} />{t("lesson.status.cancelled")}</span>{/if}
          {#if signs.absent}<span><Icon name="absences" size={14} />{t("lesson.badge.absent")}</span>{/if}
          {#if signs.added}<span><Icon name="plus" size={14} />{t("lesson.status.added")}</span>{/if}
          {#if signs.week && week.rotation}<span lang={langOf("timetable.sign.onlyWeek")}><b class="letter">{weekName(week.rotation.index)}</b>{t("timetable.sign.onlyWeek", weekName(week.rotation.index))}</span>{/if}
        </div>
      {/if}
    </div>
  {/if}
</div>

{#if importing}<CalendarDialog opened={importing} onclose={() => (importing = undefined)} ondone={imported} />{/if}
{#if choosing}<TimetablesDialog timetables={ofYear} onclose={() => (choosing = false)} ondone={() => (timetableId = undefined)} />{/if}
{#if week}
  <Details>
    {#if selected}<LessonDetails lesson={selected} brief line={dayText(selected.date)} />
    {:else}<h2 class="title">{week.rotation ? rotationName(week.rotation) : week.timetable.name}</h2><p class="q hint" lang={langOf("timetable.pick")}>{t("timetable.pick")}</p>{/if}
    {#if today}<div class="month"><Month {today} from={week.days[0]?.date} to={week.days.at(-1)?.date} onpick={goTo} /></div>{/if}
  </Details>
  {#if adding}<LessonDialog timetableId={week.timetable.id} periods={week.periods} rotation={form.data?.rotation} start={adding} onclose={() => (adding = undefined)} />{/if}
{/if}

<style>
  /* The scroller keeps 8 px at the right for its bar. */
  .page { padding: 8px 14px 16px 22px; max-width: 1300px; margin: 0 auto; height: 100%; min-height: 520px; display: flex; flex-direction: column; }
  .top { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin: 6px 0 12px; }
  h1 { font-size: 28px; font-weight: 700; letter-spacing: -0.03em; line-height: 1.15; margin-left: 4px; white-space: nowrap; }
  .steps, .views { display: flex; align-items: center; }
  .views { gap: 10px; }
  .sheet { background: var(--paper); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--lift); padding: 8px 0 12px; flex: 1; min-height: 0; display: flex; flex-direction: column; }
  /* The drawing lets the legend sink a little into the sheet's lower padding, so that five days fit a window of 900 px. */
  .sheet.grid { padding-bottom: 3px; }
  .wide { flex: 1; min-height: 0; overflow: auto; padding: 0 12px; scrollbar-width: thin; scrollbar-color: var(--line2) transparent; display: flex; flex-direction: column; }
  .rows .wide { display: block; padding: 6px 20px; }

  table { --tile: clamp(68px, calc((100vh - 250px) / var(--rows)), 132px); flex: none; table-layout: fixed; border-collapse: separate; border-spacing: 4px; margin: 0 -4px; width: calc(100% + 8px); min-width: calc(var(--columns) * 68px + 56px); }
  thead td, thead th { padding: 0 0 3px; height: 42px; vertical-align: bottom; font-weight: 400; font-size: 12px; color: var(--pencil); line-height: 1.35; text-align: center; }
  th b { display: block; width: max-content; max-width: 100%; margin: 0 auto; font-weight: 600; font-size: 15px; color: var(--text); line-height: 1.3; }
  th b.now { color: #000; letter-spacing: 0; font-weight: 700; padding: 3px 10px; }
  .first { width: 48px; }
  tbody td { padding: 0; }
  tbody th { position: sticky; left: 0; z-index: 1; padding: 0; background: var(--paper); font-weight: 400; font-size: 12px; color: var(--pencil); }
  .day { display: flex; flex-direction: column; align-items: center; justify-content: center; border-radius: 12px; font-weight: 600; font-size: 14px; color: var(--text); gap: 1px; line-height: 1.45; }
  tbody .day { height: var(--tile); }
  .day small { font-weight: 400; color: var(--pencil); font-size: 12px; }
  .day em { color: var(--changed); margin-top: 4px; line-height: 0; }
  .day.today { background: var(--ink-soft); color: var(--ink); }
  .day.today small { color: inherit; }
  .stack { display: grid; gap: 4px; }
  .stack > div { --half: calc((var(--tile) - 4px) / 2); display: flex; align-items: center; gap: 4px; height: var(--half); min-width: 0; }
  .free, .holiday { width: 100%; height: var(--tile); border-radius: 11px; background: var(--hover); color: var(--pencil); display: grid; place-items: center; }
  .holiday { font-weight: 500; }
  .free > :global(svg) { opacity: 0; }
  .free:hover > :global(svg), .free:focus-visible > :global(svg) { opacity: 1; }
  .free:hover { outline: 1.5px dashed var(--edge); outline-offset: -2px; }
  .free:focus-visible { outline: 2px solid var(--ink); outline-offset: -2px; }

  .legend { display: flex; flex-wrap: wrap; gap: 6px 18px; margin: 8px 12px 0; font-size: 12px; color: var(--pencil); align-items: center; }
  .legend span { display: flex; align-items: center; gap: 6px; }
  .ring { width: 14px; height: 14px; border-radius: 4px; background: #8a8a90; box-shadow: 0 0 0 1.5px #000, inset 0 0 0 2px var(--hl); }
  .letter { font-size: 11px; font-weight: 700; border: 1.5px solid; border-radius: 5px; padding: 0 5px; line-height: 17px; }

  section h2 { font-size: 15px; margin: 14px 0 6px; }
  h2.today { color: var(--ink); }
  .none { margin-bottom: 10px; }
  .blank { display: grid; justify-items: center; gap: 8px; padding-top: 16vh; text-align: center; }
  hr { border: 0; border-top: 1px solid var(--line); margin: 7px 10px; }
  .title { font-size: 16px; }
  .hint { margin-top: 2px; }
  .month { margin-top: 14px; padding-top: 10px; border-top: 1px solid var(--line); }

  @media (max-width: 1179px) { .page { padding: 4px 6px 12px 14px; } .top { gap: 10px 6px; } .views { gap: 4px; } }
  @media (max-width: 599px) {
    .page { height: auto; min-height: 0; }
    h1 { font-size: 22px; flex: 1; white-space: normal; }
    .top > .grow { display: none; }
    .rows .wide { padding: 0 14px; }
  }
</style>
