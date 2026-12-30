<script lang="ts">
  import type { ExamInput } from "../bindings/ExamInput";
  import type { SubjectView } from "../bindings/SubjectView";
  import { createExam, updateExam } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { formatDate, formatTime } from "./format";
  import { EditForm, orNone } from "./form.svelte";

  /** A new exam, or with \`id\` an existing one. \`oncreated\` is told the new exam's ID. */
  let { id, opened, subjects, timetableId, addTopic = false, onclose, oncreated }: {
    id?: string; opened: ExamInput; subjects: SubjectView[]; timetableId: string | null; addTopic?: boolean; onclose: () => void; oncreated: (id: string) => void;
  } = $props();
  // svelte-ignore state_referenced_locally (the form keeps what it was opened with)
  const form = new EditForm<ExamInput>(opened);
  const values = form.values;
  // svelte-ignore state_referenced_locally
  if (addTopic) values.topics.push("");
  const kinds = ["written", "oral", "test", "quiz", "practical", "midterm", "final"];
  // svelte-ignore state_referenced_locally
  if (!kinds.includes(opened.kind)) kinds.push(opened.kind);
  const isNew = $derived(!id || form.isDeleted);
  const now = <K extends keyof ExamInput>(field: K, show: (value: NonNullable<ExamInput[K]>) => string = String) => {
    const stored = form.now(field);
    return stored && (stored.value === null ? "" : show(stored.value as NonNullable<ExamInput[K]>));
  };

  function save() {
    // An empty topic is not one. The end counts only with a start.
    const tidy = (after: ExamInput): ExamInput => ({ ...after, topics: after.topics.filter((topic) => topic.trim()) });
    return form.save(async (before, after) => {
      if (!isNew) return updateExam(id!, before, tidy(after));
      const answer = await createExam(tidy(after));
      if (answer.status === "saved") oncreated(answer.id);
      return answer;
    });
  }
  function addLine(event: MouseEvent) {
    const field = (event.currentTarget as HTMLElement).parentElement!;
    values.topics.push("");
    requestAnimationFrame(() => [...field.querySelectorAll("input")].at(-1)?.focus());
  }
</script>

<Dialog
  title={t(id ? "exams.edit" : "exams.new")}
  confirm={form.isDeleted ? "edit.saveAsNew" : id ? "edit.save" : "exams.add"}
  note={form.theirs && "edit.overtaken"}
  problem={form.problem("title", "subjectId", "kind", "date", "start", "end", "room", "topics", "notes")}
  onsubmit={save}
  {onclose}
>
  <Field label="tasks.field.title" error={form.error("title")} now={now("title")}>{#snippet children(attributes)}<input {...attributes} data-first={addTopic ? undefined : ""} bind:value={values.title} />{/snippet}</Field>
  <div class="pair">
    <Field label="tasks.filter.title" error={form.error("subjectId")} now={now("subjectId", (value) => subjects.find((item) => item.id === value)?.name ?? "")}>
      {#snippet children(attributes)}
        <select {...attributes} value={values.subjectId ?? ""} onchange={(event) => { values.subjectId = event.currentTarget.value || null; if (values.subjectId) values.timetableId = timetableId; }}>
          <option value="" lang={langOf("today.noSubject")}>{t("today.noSubject")}</option>
          {#each subjects as item (item.id)}<option value={item.id}>{item.name}</option>{/each}
        </select>
      {/snippet}
    </Field>
    <Field label="tasks.filter.type" now={now("kind", (value) => kindName("exams.kind", value))}>
      {#snippet children(attributes)}<select {...attributes} bind:value={values.kind}>{#each kinds as name (name)}<option value={name}>{kindName("exams.kind", name)}</option>{/each}</select>{/snippet}
    </Field>
  </div>
  <Field label="exams.date" error={form.error("date")} now={now("date", (value) => formatDate(region(), value))}>{#snippet children(attributes)}<input {...attributes} type="date" bind:value={values.date} />{/snippet}</Field>
  <div class="pair">
    <Field label="edit.field.start" error={form.error("start")} now={now("start", (value) => formatTime(region(), value))}>{#snippet children(attributes)}<input {...attributes} type="time" value={values.start ?? ""} onchange={(event) => (values.start = orNone(event.currentTarget.value))} />{/snippet}</Field>
    <Field label="edit.field.end" error={form.error("end")} now={now("end", (value) => formatTime(region(), value))}>{#snippet children(attributes)}<input {...attributes} type="time" disabled={!values.start} value={values.end ?? ""} onchange={(event) => (values.end = orNone(event.currentTarget.value))} />{/snippet}</Field>
  </div>
  <Field label="timetable.detail.field.room" error={form.error("room")} now={now("room")}>{#snippet children(attributes)}<input {...attributes} value={values.room ?? ""} oninput={(event) => (values.room = orNone(event.currentTarget.value))} />{/snippet}</Field>
  <Field label="exams.detail.topics" group error={form.error("topics")} now={now("topics", (value) => value.join(", "))}>
    {#each { length: values.topics.length }, index (index)}
      <div class="line">
        <input aria-label={t("exams.topic")} data-first={addTopic && index === values.topics.length - 1 ? "" : undefined} bind:value={values.topics[index]} />
        <Button kind="icon" icon="close" label={t("exams.topic.remove")} lang={langOf("exams.topic.remove")} onclick={() => values.topics.splice(index, 1)} />
      </div>
    {/each}
    <Button kind="quiet" icon="plus" lang={langOf("exams.topic.add")} onclick={addLine}>{t("exams.topic.add")}</Button>
  </Field>
  <Field label="timetable.detail.field.notes" error={form.error("notes")} now={now("notes")}>
    {#snippet children(attributes)}<textarea {...attributes} rows="3" value={values.notes ?? ""} oninput={(event) => (values.notes = orNone(event.currentTarget.value))}></textarea>{/snippet}
  </Field>
</Dialog>

<style>
  .pair { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 14px 12px; align-items: start; }
  .line { display: flex; align-items: center; gap: 6px; width: 100%; }
</style>
