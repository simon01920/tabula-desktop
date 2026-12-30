<script module lang="ts">
  /** Where the student asked for a new lesson: the free cell, or only a day. */
  export type NewLesson = { weekday: number; cycleDay?: number; periodId?: string; start?: string; end?: string };
</script>

<script lang="ts">
  import type { LessonInput } from "../bindings/LessonInput";
  import type { PeriodView } from "../bindings/PeriodView";
  import type { RotationInput } from "../bindings/RotationInput";
  import { createLesson, library } from "../commands";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { formatDate } from "./format";
  import { EditForm, orNone } from "./form.svelte";
  import { load } from "./load.svelte";
  import SlotFields from "./SlotFields.svelte";
  import { rotationName } from "./texts";

  /** A new weekly lesson. */
  let { timetableId, periods, rotation, start, onclose }: { timetableId: string; periods: PeriodView[]; rotation?: RotationInput; start: NewLesson; onclose: () => void } = $props();
  const all = load(library, 60_000);
  const subjects = $derived(all.data?.subjects.filter((item) => item.timetableId === timetableId) ?? []);

  function first(): LessonInput {
    const choices = periods.filter((item) => item.kind === "lesson");
    const period = choices.find((item) => item.id === start.periodId) ?? (start.start ? undefined : choices[0]);
    return {
      subjectId: null,
      day: start.cycleDay ? { kind: "cycleDay", index: start.cycleDay } : { kind: "weekday", weekday: start.weekday },
      cycleWeeks: [],
      slot: period ? { kind: "period", periodId: period.id, span: 1 } : { kind: "time", start: start.start ?? "08:00", end: start.end ?? "08:45" },
      validity: { kind: "always" },
      room: null, building: null, teacher: null, lessonType: null, notes: null, bringList: [],
    };
  }
  const form = new EditForm<LessonInput>(first());
  const values = form.values;
  const subject = $derived(subjects.find((item) => item.subject.id === values.subjectId));
  const weekday = (day: number) => formatDate(region(), `2024-01-0${day}`, { weekday: "long" }); // 1 January 2024 was a Monday
</script>

<Dialog title={t("timetable.add")} confirm="timetable.add" problem={form.problem("subjectId", "slot", "day")} onsubmit={() => form.save((_, next) => createLesson(timetableId, next))} {onclose}>
  <Field label="tasks.filter.title" error={form.error("subjectId")}>
    {#snippet children(attributes)}
      <select {...attributes} data-first bind:value={values.subjectId}>
        <option value={null} lang={langOf("edit.choose")}>{t("edit.choose")}</option>
        {#each subjects as item (item.subject.id)}<option value={item.subject.id}>{item.subject.name}</option>{/each}
      </select>
    {/snippet}
  </Field>
  <div class="pair">
    <Field label="timetable.view.day" error={form.error("day")}>
      {#snippet children(attributes)}
        {#if rotation?.kind === "dayCycle"}
          <select {...attributes} value={String(values.day.kind === "cycleDay" ? values.day.index : 1)} onchange={(event) => (values.day = { kind: "cycleDay", index: Number(event.currentTarget.value) })}>
            {#each { length: rotation.length }, index (index)}<option value={String(index + 1)}>{rotationName({ kind: "day", index: index + 1, label: rotation.labels?.[index] ?? null })}</option>{/each}
          </select>
        {:else}
          <select {...attributes} value={String(values.day.kind === "weekday" ? values.day.weekday : 1)} onchange={(event) => (values.day = { kind: "weekday", weekday: Number(event.currentTarget.value) })}>
            {#each [1, 2, 3, 4, 5, 6, 7] as day (day)}<option value={String(day)}>{weekday(day)}</option>{/each}
          </select>
        {/if}
      {/snippet}
    </Field>
    {#if rotation?.kind === "weekCycle"}
      <Field label="timetable.view.timeBlocks">
        {#snippet children(attributes)}
          <select {...attributes} value={String(values.cycleWeeks[0] ?? "")} onchange={(event) => (values.cycleWeeks = event.currentTarget.value ? [Number(event.currentTarget.value)] : [])}>
            <option value="" lang={langOf("edit.everyWeek")}>{t("edit.everyWeek")}</option>
            {#each { length: rotation.length }, index (index)}<option value={String(index + 1)}>{rotationName({ kind: "week", index: index + 1, label: rotation.labels?.[index] ?? null })}</option>{/each}
          </select>
        {/snippet}
      </Field>
    {/if}
  </div>
  <SlotFields bind:slot={values.slot} {periods} error={form.error("slot")} />
  <div class="pair">
    <Field label="timetable.detail.field.room">{#snippet children(attributes)}<input {...attributes} placeholder={subject?.room} value={values.room ?? ""} oninput={(event) => (values.room = orNone(event.currentTarget.value))} />{/snippet}</Field>
    <Field label="timetable.detail.field.teacher">{#snippet children(attributes)}<input {...attributes} placeholder={subject?.teacher} value={values.teacher ?? ""} oninput={(event) => (values.teacher = orNone(event.currentTarget.value))} />{/snippet}</Field>
  </div>
</Dialog>

<style>
  .pair { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 12px; align-items: start; }
</style>
