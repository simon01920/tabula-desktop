<script lang="ts">
  import type { LessonPatchInput } from "../bindings/LessonPatchInput";
  import type { LessonView } from "../bindings/LessonView";
  import type { PeriodView } from "../bindings/PeriodView";
  import type { SlotInput } from "../bindings/SlotInput";
  import { createDayChange, updateDayChange } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { EditForm, orNone } from "./form.svelte";
  import SlotFields from "./SlotFields.svelte";
  import { dayText } from "./texts";

  /** Another time, room or teacher on one day. An emptied field means "as usual". */
  let { lesson, lessonId, periods, usual, before, onclose }: {
    /** The change that this day has already: it is changed, not added to. */
    before?: { id: string; patch: LessonPatchInput }; lesson: LessonView; lessonId: string; periods: PeriodView[]; usual?: { room: string | null; teacher: string | null }; onclose: () => void } = $props();

  type Change = { slot: SlotInput | null; room: string; teacher: string };
  function shown(): Change {
    const { periodId, span, startTime, endTime, room, teacher } = lesson;
    const isPeriod = periods.some((period) => period.id === periodId);
    return { slot: isPeriod ? { kind: "period", periodId: periodId!, span } : { kind: "time", start: startTime, end: endTime }, room: room ?? "", teacher: teacher ?? "" };
  }
  const form = new EditForm<Change>(shown());
  const values = form.values;

  function send(opened: Change, next: Change) {
    const own = before?.patch ?? { slot: null, room: null, teacher: null, subjectId: null, building: null, lessonType: null, notes: null, bringList: null };
    const patch: LessonPatchInput = {
      ...own,
      slot: JSON.stringify(opened.slot) === JSON.stringify(next.slot) ? own.slot : next.slot,
      room: opened.room === next.room ? own.room : (orNone(next.room) ?? usual?.room ?? null),
      teacher: opened.teacher === next.teacher ? own.teacher : (orNone(next.teacher) ?? usual?.teacher ?? null),
    };
    const change = { kind: "modifyLesson" as const, lessonId, patch };
    return before ? updateDayChange(before.id, lesson.date, change) : createDayChange(lesson.timetableId, lesson.date, change);
  }
</script>

<Dialog title={lesson.subject.name} confirm="edit.save" problem={form.problem("slot", "room", "teacher")} onsubmit={() => form.save(send)} {onclose}>
  <p class="q" lang={langOf("lesson.change.only")}>{t("lesson.change.only", dayText(lesson.date))}</p>
  <SlotFields bind:slot={values.slot} {periods} error={form.error("slot")} />
  <Field label="timetable.detail.field.room" error={form.error("room")}>{#snippet children(attributes)}<input {...attributes} data-first placeholder={usual?.room} bind:value={values.room} />{/snippet}</Field>
  <Field label="timetable.detail.field.teacher" error={form.error("teacher")}>{#snippet children(attributes)}<input {...attributes} placeholder={usual?.teacher} bind:value={values.teacher} />{/snippet}</Field>
</Dialog>

<style>
  p { margin-top: -12px; }
</style>
