<script lang="ts">
  import type { GradeInput } from "../bindings/GradeInput";
  import type { SubjectView } from "../bindings/SubjectView";
  import { completeExam, createGrade, deleteGrade, updateGrade } from "../commands";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { formatDate } from "./format";
  import { EditForm } from "./form.svelte";
  import { planner } from "./planner.svelte";

  /** A new grade, or with `id` an existing one. The first result of an exam also marks the exam done, in one step. */
  let { id, opened, subjects, finishes = false, onclose }: {
    id?: string; opened: GradeInput; subjects: SubjectView[];
    /** The exam is still open: the grade marks it done. */
    finishes?: boolean; onclose: () => void;
  } = $props();
  // svelte-ignore state_referenced_locally (the form keeps what it was opened with)
  const form = new EditForm<GradeInput>(opened);
  const values = form.values;
  const now = (field: "title" | "value" | "weight") => form.now(field)?.value;
  const send = (before: GradeInput, after: GradeInput) => (id && !form.isDeleted ? updateGrade(id, before, after) : after.examId ? completeExam(after.examId, after) : createGrade(after));
</script>

<Dialog
  title={t(id ? "grades.edit" : "exams.addGrade")}
  confirm={form.isDeleted ? "edit.saveAsNew" : id ? "edit.save" : "exams.addGrade"}
  note={form.theirs && "edit.overtaken"}
  problem={form.problem("subjectId", "title", "value", "weight", "date")}
  onsubmit={() => form.save(send, id ? undefined : finishes ? "edit.done.exam.graded" : "edit.done.grade.create")}
  {onclose}
>
  <div class="pair">
    <Field label="grades.value" error={form.error("value")} now={now("value")}>{#snippet children(attributes)}<input {...attributes} data-first inputmode="decimal" autocomplete="off" bind:value={values.value} />{/snippet}</Field>
    <Field label="grades.weightLabel" error={form.error("weight")} now={now("weight")}>{#snippet children(attributes)}<input {...attributes} inputmode="decimal" autocomplete="off" bind:value={values.weight} />{/snippet}</Field>
  </div>
  <Field label="tasks.filter.title" error={form.error("subjectId")} now={form.now("subjectId") && subjects.find((item) => item.id === form.now("subjectId")!.value)?.name}>
    {#snippet children(attributes)}
      <select {...attributes} bind:value={values.subjectId}>
        <option value={null} lang={langOf("edit.choose")}>{t("edit.choose")}</option>
        {#each subjects as item (item.id)}<option value={item.id}>{item.name}</option>{/each}
      </select>
    {/snippet}
  </Field>
  <Field label="tasks.field.title" error={form.error("title")} now={now("title")}>{#snippet children(attributes)}<input {...attributes} bind:value={values.title} />{/snippet}</Field>
  <Field label="exams.date" error={form.error("date")} now={form.now("date") && formatDate(region(), form.now("date")!.value)}>{#snippet children(attributes)}<input {...attributes} type="date" bind:value={values.date} />{/snippet}</Field>
  {#snippet extra(close)}
    {#if id && !form.isDeleted}<Button kind="quiet" icon="trash" lang={langOf("edit.delete")} onclick={async () => { if (await planner.act(() => deleteGrade(id))) close(); }}>{t("edit.delete")}</Button>{/if}
  {/snippet}
</Dialog>

<style>
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; align-items: start; }
</style>
