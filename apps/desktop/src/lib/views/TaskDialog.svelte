<script lang="ts">
  import type { SubjectView } from "../bindings/SubjectView";
  import type { TaskInput } from "../bindings/TaskInput";
  import { createTask, updateTask } from "../commands";
  import { kindName, langOf, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import DuePicker from "./DuePicker.svelte";
  import { EditForm, orNone } from "./form.svelte";
  import { dueChoice } from "./texts";

  let { id, opened, subjects, timetableId, onclose, oncreated }: { id: string; opened: TaskInput; subjects: SubjectView[]; timetableId: string | null; onclose: () => void; oncreated: (id: string) => void } = $props();
  // svelte-ignore state_referenced_locally (the form keeps what it was opened with)
  const form = new EditForm<TaskInput>(opened);
  const values = form.values;
  const kinds = ["homework", "assignment", "todo"];
  // svelte-ignore state_referenced_locally
  if (!kinds.includes(opened.kind)) kinds.push(opened.kind);
  const nameOf = (subjectId: string | null) => subjects.find((item) => item.id === subjectId)?.name ?? t("today.noSubject");
  const steps = (values: TaskInput) => values.subtasks.map((item) => item.title).join(", ");

  async function save() {
    // It was deleted meanwhile: what was written is saved as a new task.
    if (form.isDeleted)
      return form.save(async (_, values) => {
        const answer = await createTask({ ...values, subtasks: values.subtasks.map((item) => ({ ...item, id: null })) });
        if (answer.status === "saved") oncreated(answer.id);
        return answer;
      });
    return form.save((before, after) => updateTask(id, before, after));
  }
</script>

<Dialog
  title={t("tasks.edit")}
  confirm={form.isDeleted ? "edit.saveAsNew" : "edit.save"}
  note={form.theirs && "edit.overtaken"}
  problem={form.problem("title", "subjectId", "due", "subtasks", "notes", "kind")}
  onsubmit={save}
  {onclose}
>
  <Field label="tasks.field.title" error={form.error("title")} now={form.now("title")?.value}>{#snippet children(attributes)}<input {...attributes} data-first bind:value={values.title} />{/snippet}</Field>
  <div class="pair">
    <Field label="tasks.filter.title" error={form.error("subjectId")} now={form.now("subjectId") && nameOf(form.now("subjectId")!.value)}>
      {#snippet children(attributes)}
        <select {...attributes} value={values.subjectId ?? ""} onchange={(event) => { values.subjectId = event.currentTarget.value || null; if (values.subjectId) values.timetableId = timetableId; }}>
          <option value="" lang={langOf("today.noSubject")}>{t("today.noSubject")}</option>
          {#each subjects as item (item.id)}<option value={item.id}>{item.name}</option>{/each}
        </select>
      {/snippet}
    </Field>
    <Field label="tasks.filter.type" now={form.now("kind") && kindName("tasks.kind", form.now("kind")!.value)}>
      {#snippet children(attributes)}<select {...attributes} bind:value={values.kind}>{#each kinds as name (name)}<option value={name}>{kindName("tasks.kind", name)}</option>{/each}</select>{/snippet}
    </Field>
    <Field label="tasks.due.choose" group error={form.error("due", "repeat")} now={form.now("due") && dueChoice(form.now("due")!.value, shell.day.data?.date ?? "")}>
      {#snippet children(attributes)}<DuePicker {...attributes} due={values.due} subjectId={values.subjectId} onpick={(due) => (values.due = due)} />{/snippet}
    </Field>
    <Field label="tasks.field.priority" now={form.now("priority") && kindName("tasks.priority", form.now("priority")!.value)}>
      {#snippet children(attributes)}<select {...attributes} bind:value={values.priority}>{#each ["low", "normal", "high", "urgent"] as name (name)}<option value={name}>{kindName("tasks.priority", name)}</option>{/each}</select>{/snippet}
    </Field>
  </div>
  <Field label="tasks.steps" group error={form.error("subtasks")} now={form.now("subtasks") && steps(form.theirs!)}>
    {#each values.subtasks as step, index (step)}
      <div class="step">
        <Checkbox square label={step.title || t("tasks.step")} bind:checked={step.isDone} />
        <input aria-label={t("tasks.step")} bind:value={step.title} />
        <Button kind="icon" icon="close" label={t("tasks.step.remove")} lang={langOf("tasks.step.remove")} onclick={() => values.subtasks.splice(index, 1)} />
      </div>
    {/each}
    <Button kind="quiet" icon="plus" lang={langOf("tasks.step.add")} onclick={(event) => { const field = (event.currentTarget as HTMLElement).parentElement!; values.subtasks.push({ id: null, title: "", isDone: false }); requestAnimationFrame(() => [...field.querySelectorAll<HTMLInputElement>(".step input:not([type=checkbox])")].at(-1)?.focus()); }}>{t("tasks.step.add")}</Button>
  </Field>
  <Field label="timetable.detail.field.notes" error={form.error("notes")} now={form.now("notes") && (form.now("notes")!.value ?? "")}>
    {#snippet children(attributes)}<textarea {...attributes} rows="3" value={values.notes ?? ""} oninput={(event) => (values.notes = orNone(event.currentTarget.value))}></textarea>{/snippet}
  </Field>
</Dialog>

<style>
  .pair { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 14px 12px; align-items: start; }
  .step { display: flex; align-items: center; gap: 10px; width: 100%; padding-left: 2px; }
</style>
