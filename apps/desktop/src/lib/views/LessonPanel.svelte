<script lang="ts">
  import type { LessonView } from "../bindings/LessonView";
  import { lessonDetail } from "../commands";
  import { kindName, region, t } from "../i18n/index.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate, formatTime } from "./format";
  import { load } from "./load.svelte";
  import Panel from "./Panel.svelte";

  let { lesson, onclose }: { lesson: LessonView; onclose: () => void } = $props();
  const detail = load(() => lessonDetail(lesson.id, lesson.date, lesson.timetableId));
  const shown = $derived(detail.data?.lesson ?? lesson);
  const fields = $derived<[string, string | null][]>([
    ["timetable.detail.field.room", shown.room],
    ["timetable.detail.field.building", shown.building],
    ["timetable.detail.field.teacher", shown.teacher],
    ["timetable.detail.field.lessonType", shown.lessonType && kindName("lessonType", shown.lessonType)],
    ["timetable.detail.field.notes", detail.data?.notes ?? null],
    ["timetable.detail.field.bringList", detail.data?.bringList.join(", ") || null],
  ]);
</script>

<Panel title={shown.subject.name} {onclose}>
  <p class="num">
    {formatDate(region(), shown.date, { weekday: "long", day: "numeric", month: "long" })}<br />
    {formatTime(region(), shown.startTime)}–{formatTime(region(), shown.endTime)}
    {#if shown.periodNumber !== null}· {t("timetable.detail.period", shown.periodNumber)}{/if}
  </p>
  {#if shown.status !== "scheduled"}
    <p class={shown.status === "cancelled" ? "bad" : "changed"}>
      {shown.status === "cancelled" ? "✕" : "⇄"}
      {kindName("lesson.status", shown.status)}
      {#if shown.changes.length}: {shown.changes.map((change) => kindName("schedule.change", change)).join(", ")}{/if}
    </p>
  {/if}
  {#if detail.data?.isAbsent}<p class="bad">⊘ {t("lesson.badge.absent")}</p>{/if}
  <dl>
    {#each fields.filter(([, value]) => value) as [key, value] (key)}
      <dt>{t(key)}</dt>
      <dd>{value}</dd>
    {/each}
  </dl>
  {#if detail.error}<Failure error={detail.error} />{/if}
  {#if detail.data?.tasks.length}
    <h3>{t("timetable.detail.tasks")}</h3>
    <ul>
      {#each detail.data.tasks as task (task.id)}
        <li class={{ done: task.completedAt !== null }}>{task.completedAt === null ? "○" : "✓"} {task.title}</li>
      {/each}
    </ul>
  {/if}
  {#if detail.data?.exams.length}
    <h3>{t("exams.title")}</h3>
    <ul>
      {#each detail.data.exams as exam (exam.id)}<li>★ {exam.title}</li>{/each}
    </ul>
  {/if}
</Panel>
