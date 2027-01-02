<script lang="ts">
  import type { CalendarImport } from "../bindings/CalendarImport";
  import type { CalendarPreview } from "../bindings/CalendarPreview";
  import type { CalendarNotice } from "../bindings/CalendarNotice";
  import type { CalendarSingle } from "../bindings/CalendarSingle";
  import type { CalendarTime } from "../bindings/CalendarTime";
  import { importCalendar, previewCalendar } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Icon from "../ui/Icon.svelte";
  import { formatDate, formatTime } from "./format";
  import { load } from "./load.svelte";
  import { planner } from "./planner.svelte";

  /**
   * What a calendar file holds: the events that take place once, each to be ticked and to be an exam or a single lesson, and the
   * weekly lessons. `ondone`: whether a new timetable was made, and the date to show of it.
   */
  let { opened, onclose, ondone }: { opened: CalendarImport; onclose: () => void; ondone: (isNew: boolean, date?: string) => void } = $props();
  const id = $props.id();

  type Row = { isIn: boolean; kind: string; /** Absent: the subject that the title names. */ subject?: string };
  // svelte-ignore state_referenced_locally (only where it starts)
  const rows = $state<Row[]>(opened.singles.map((single) => ({ isIn: true, kind: single.suggestion })));
  const choices = () => rows.map(({ isIn, kind, subject }) => ({ choice: isIn ? kind : "leaveOut", subject: subject ?? null }));
  const answer = load(() => previewCalendar(opened.id, choices()), 3_600_000);
  /** Of the moment of saving: a click can be faster than the last answer. */
  let latest = $state.raw<CalendarPreview>();
  const preview = $derived(latest ?? answer.data ?? opened.preview);

  /** A term can have hundreds; the rest waits behind a button. */
  const MOST = 20;
  let isWhole = $state(false);
  const shown = $derived(isWhole ? opened.singles : opened.singles.slice(0, MOST));
  const today = $derived(shell.day.data?.date ?? "");

  const list = (parts: (string | false | null | undefined)[]) => parts.filter(Boolean).join(", ");
  const range = (start: string, end: string) => t("today.timeRange", start, end);
  const day = (date: string, options: Intl.DateTimeFormatOptions = {}) => formatDate(region(), date, { day: "numeric", month: "short", ...options, ...(date.slice(0, 4) !== today.slice(0, 4) && { year: "numeric" }) });
  const times = (start: string, end: string) => range(formatTime(region(), start), formatTime(region(), end));
  const when = (single: CalendarSingle) => list([day(single.date, { weekday: "short" }), single.start && single.end ? times(single.start, single.end) : t("calendar.allDay"), single.lessonType && kindName("lessonType", single.lessonType), single.room]);
  // 1 January 2024 was a Monday.
  const weekly = (time: CalendarTime) =>
    list([
      `${formatDate(region(), `2024-01-0${time.weekday}`, { weekday: "short" })} ${times(time.start, time.end)}`,
      time.lessonType && kindName("lessonType", time.lessonType),
      time.room,
      time.cycleWeek !== null && t("timetable.cycle.numberedWeek", time.cycleWeek),
      time.from === time.to ? day(time.from) : range(day(time.from), day(time.to)),
    ]);
  const told = ({ kind, count, zone, start, end }: CalendarNotice) => {
    const key = `import.calendar.notice.${kind}`;
    return { text: t(key, ...(count !== null ? [count] : zone !== null ? [zone] : start && end ? [day(start), day(end)] : [])), lang: langOf(key) };
  };
  const counted = (lessons: number, exams: number) => list([(lessons > 0 || !exams) && t("share.preview.lessons", lessons), exams > 0 && t("import.calendar.single.examCount", exams)]);
  const where = $derived(!preview.isNew ? "calendar.into" : preview.earlier !== null ? "calendar.new" : "calendar.new.first");
  const leftOut = $derived(rows.filter((row) => !row.isIn).length);

  const problem = $derived(
    preview.isTooLarge ? "calendar.refused.tooLarge"
    : !preview.lessonCount && !preview.examCount ? "calendar.nothing"
    : !preview.isNew && preview.alreadyThere === preview.examCount ? "calendar.allThere"
    : undefined,
  );
  let failed = $state(false);
  /** The week of today when it has lessons, else the next one that has. */
  function firstDate() {
    const all = preview.subjects.flatMap((subject) => subject.times);
    if (all.some(({ from, to }) => from <= today && today <= to)) return;
    return all.map(({ from }) => from).filter((date) => date > today).sort()[0] ?? all.map(({ to }) => to).sort().at(-1);
  }
  async function submit() {
    const wanted = choices();
    latest = await previewCalendar(opened.id, wanted).catch(planner.fail) ?? undefined;
    if (!latest || problem) return (latest = undefined), false;
    const { isNew, lessonCount, examCount, alreadyThere } = latest;
    const date = isNew ? firstDate() : undefined;
    const saved = await planner.save(() => importCalendar(opened.id, wanted));
    failed = saved?.status !== "saved";
    if (failed) return (latest = undefined), false;
    planner.toast = { ...planner.toast, text: t("calendar.done", counted(lessonCount, examCount - alreadyThere)), lang: langOf("calendar.done") };
    ondone(isNew, date);
    return true;
  }
</script>

<Dialog title={t("calendar.title")} wide confirm={preview.isNew ? "calendar.add" : "calendar.addExams"} problem={problem ?? (failed ? "calendar.failed" : undefined)} onsubmit={submit} {onclose}>
  <div class="sum">
    <h3>{preview.name}</h3>
    <p class="num" aria-live="polite">{list([counted(preview.lessonCount, preview.examCount), leftOut > 0 && t("calendar.leftOut", leftOut)])}</p>
    <p class="q" lang={langOf(where)}>{t(where, preview.earlier ?? preview.name)}</p>
  </div>

  {#if opened.singles.length}
    <section aria-labelledby="{id}-once">
      <h3 id="{id}-once" lang={langOf("calendar.once")}>{t("calendar.once")}</h3>
      <p class="q" lang={langOf("calendar.once.hint")}>{t("calendar.once.hint")}</p>
      <ul>
        {#each shown as single, index (index)}
          {const row = $derived(rows[index])}
          <!-- After a change of the lessons the keys can be others; then the preview says which one is meant. -->
          {const key = $derived(row.subject === "" || preview.choices.some((choice) => choice.key === row.subject) ? row.subject : preview.examSubjects[index])}
          <li class={{ out: !row.isIn }}>
            <label>
              <Checkbox square label={`${single.title}, ${when(single)}`} bind:checked={row.isIn} data-first={index === 0 ? "" : undefined} />
              <span class="what"><strong>{single.title}</strong><small class="num">{when(single)}</small></span>
            </label>
            <span class="how">
              <select aria-label="{t('calendar.as')}: {single.title}" lang={langOf("calendar.as")} disabled={!row.isIn} bind:value={row.kind}>
                <option value="exam">{t("calendar.as.exam")}</option>
                {#if single.start}<option value="lesson">{t("calendar.as.lesson")}</option>{/if}
              </select>
              {#if row.isIn && row.kind === "exam" && preview.choices.length}
                <!-- A subject whose lessons were all left out is gone from the list, and the exam has none. -->
                <select aria-label="{t('tasks.filter.title')}: {single.title}" value={preview.choices.some((choice) => choice.key === key) ? key : ""} onchange={(event) => (row.subject = event.currentTarget.value)}>
                  <option value="">{t("today.noSubject")}</option>
                  {#each preview.choices as choice (choice.key)}<option value={choice.key}>{choice.name}</option>{/each}
                </select>
              {/if}
            </span>
          </li>
        {/each}
      </ul>
      {#if !isWhole && opened.singles.length > MOST}<Button kind="quiet" lang={langOf("calendar.showAll")} onclick={() => (isWhole = true)}>{t("calendar.showAll", opened.singles.length)}</Button>{/if}
    </section>
  {/if}

  {#if opened.notices.length || preview.conflicts || preview.alreadyThere}
    <section aria-labelledby="{id}-know">
      <h3 id="{id}-know" lang={langOf("calendar.know")}>{t("calendar.know")}</h3>
      <ul class="notes">
        {#if preview.conflicts}<li><Icon name="warning" /><span>{t("share.preview.conflicts", preview.conflicts)}</span></li>{/if}
        {#if preview.alreadyThere}<li><Icon name="info" /><span>{t("import.calendar.single.alreadyThere", preview.alreadyThere)}</span></li>{/if}
        {#each opened.notices as notice (notice.kind)}
          {const line = $derived(told(notice))}
          <li><Icon name="info" /><span lang={line.lang}>{line.text}</span></li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if preview.isNew && preview.subjects.length}
    <section aria-labelledby="{id}-lessons">
      <h3 id="{id}-lessons" lang={langOf("calendar.lessons")}>{t("calendar.lessons")}</h3>
      <ul>
        {#each preview.subjects as subject (subject.name)}
          <li class="subject">
            <i style:background={subject.color}></i>
            <span class="what"><strong>{subject.name}</strong>{#each subject.times as time, index (index)}<small class="num">{weekly(time)}</small>{/each}</span>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
</Dialog>

<style>
  h3 { font-size: 14px; }
  .sum h3 { font-size: 16px; overflow-wrap: anywhere; }
  .q { font-size: 13px; }
  section { display: grid; gap: 4px; padding-top: 14px; border-top: 1px solid var(--line); justify-items: start; }
  ul { width: 100%; }
  li { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; padding: 7px 0; }
  li + li { border-top: 1px solid var(--line); }
  label { display: flex; align-items: center; gap: 12px; flex: 1 1 240px; min-width: 0; min-height: 32px; }
  .what { display: grid; gap: 1px; min-width: 0; overflow-wrap: anywhere; }
  strong { font-weight: 600; }
  small { font-size: 12.5px; color: var(--pencil); }
  .how { display: flex; flex-wrap: wrap; gap: 6px; }
  select { height: 32px; max-width: 200px; padding: 0 8px; border-radius: 10px; border: 1px solid var(--edge); background: var(--card); font: inherit; color: inherit; }
  select:first-child { min-width: 126px; }
  select:disabled { opacity: 0.5; }
  .out strong { color: var(--pencil); text-decoration: line-through; }
  .notes li { flex-wrap: nowrap; align-items: start; padding: 3px 0; border: 0; gap: 9px; font-size: 13px; }
  .notes li > :global(svg) { margin-top: 1px; color: var(--pencil); }
  .subject { flex-wrap: nowrap; align-items: start; }
  i { flex: none; width: 12px; height: 12px; margin-top: 4px; border-radius: 4px; box-shadow: 0 0 0 1px var(--line2); }
  @media (forced-colors: active) { i { forced-color-adjust: none; } }
  @media (max-width: 599px) { .how { padding-left: 30px; } }
</style>
