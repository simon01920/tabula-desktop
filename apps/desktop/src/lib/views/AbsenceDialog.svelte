<script lang="ts">
  import { setAbsence, timetableWeek } from "../commands";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { formatTime } from "./format";
  import { EditForm } from "./form.svelte";
  import { load } from "./load.svelte";
  import { lessonIdOf } from "./logic";
  import { periodText } from "./texts";

  /** A lesson that was missed: its day, then one of the lessons of that day that have begun. */
  let { today, now, onclose }: { today: string; now: number; onclose: () => void } = $props();
  type Missed = { date: string; lessonId: string };
  // svelte-ignore state_referenced_locally (only where it starts)
  const form = new EditForm<Missed>({ date: today, lessonId: "" });
  const values = form.values;
  const week = load(async () => (values.date ? (await timetableWeek(values.date)).week : null), 60_000);
  const begun = $derived(week.data?.days.find((day) => day.date === values.date)?.lessons.filter((lesson) => lessonIdOf(lesson.id) && lesson.status !== "cancelled" && lesson.start <= now) ?? []);
  const lessons = $derived(begun.filter((lesson) => !lesson.badges.includes("absent")));
  let isMissing = $state(false);

  async function save() {
    isMissing = !lessons.some((lesson) => lessonIdOf(lesson.id) === values.lessonId);
    return !isMissing && form.save((_, { lessonId, date }) => setAbsence(lessonId, date, true));
  }
</script>

<Dialog title={t("absences.add")} confirm="absences.add" problem={form.problem("date")} onsubmit={save} {onclose}>
  <Field label="exams.date" error={form.error("date")}>{#snippet children(attributes)}<input {...attributes} data-first type="date" max={today} bind:value={values.date} />{/snippet}</Field>
  <Field label="absences.lesson" error={isMissing ? "absences.choose" : undefined}>
    {#snippet children(attributes)}
      <select {...attributes} bind:value={values.lessonId}>
        <option value="" lang={langOf("edit.choose")}>{t(lessons.length ? "edit.choose" : begun.length ? "absences.allMarked" : "absences.noLessons")}</option>
        {#each lessons as lesson (lesson.id)}<option value={lessonIdOf(lesson.id)}>{[periodText(lesson), formatTime(region(), lesson.startTime), lesson.subject.name].filter(Boolean).join(", ")}</option>{/each}
      </select>
    {/snippet}
  </Field>
</Dialog>
