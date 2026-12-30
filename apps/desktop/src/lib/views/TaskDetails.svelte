<script lang="ts">
  import type { SubjectView } from "../bindings/SubjectView";
  import type { TaskInput } from "../bindings/TaskInput";
  import type { TaskView } from "../bindings/TaskView";
  import { taskForm, updateTask } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Command from "../ui/Command.svelte";
  import Icon from "../ui/Icon.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { formatTime, upperFirst } from "./format";
  import { load } from "./load.svelte";
  import { planner } from "./planner.svelte";
  import TaskDialog from "./TaskDialog.svelte";
  import { dayText } from "./texts";

  /** The inspector's content for one task. */
  let { task, subjects, timetableId, ondelete, oncreated }: { task: TaskView; subjects: SubjectView[]; timetableId: string | null; ondelete: (task: TaskView) => void; oncreated: (id: string) => void } = $props();
  const id = $derived(task.id);
  const answer = load(async () => ({ id, form: await taskForm(id) }), 30_000);
  // For a moment after another task is picked the answer still belongs to the one before.
  const form = $derived(answer.data?.id === id ? answer.data.form : undefined);
  let editing = $state.raw<TaskInput>();

  const time = (value: string) => formatTime(region(), value);
  const due = $derived(
    task.dueDate
      ? [dayText(task.dueDate, shell.day.data?.date), task.dueTime && (task.studyStart ? t("today.timeRange", time(task.studyStart), time(task.dueTime)) : time(task.dueTime))].filter(Boolean).join(", ")
      : t("tasks.section.noDate"),
  );
  const change = (patch: Partial<TaskInput>) => form && planner.act(() => updateTask(id, form, { ...form, ...patch }));
  const tick = (index: number) => change({ subtasks: form!.subtasks.map((step, at) => (at === index ? { ...step, isDone: !step.isDone } : step)) });
</script>

<div class="top">
  <Checkbox label={t("tasks.markDone")} checked={planner.isDone(task)} onchange={() => planner.toggle(task)} />
  <h2 class={{ done: planner.isDone(task) }}>{task.title}</h2>
</div>
{#if task.subject}<div class="field"><SubjectTile subject={task.subject} size={16} /><span class="cut">{task.subject.name}</span></div>{/if}
<div class={["field num", { late: task.group === "overdue" }]}><Icon name={task.group === "overdue" ? "warning" : "calendar"} /><span>{due}</span></div>
<div class="field"><Icon name="tasks" /><span>{kindName("tasks.kind", task.kind)}</span></div>
{#if task.priority !== "normal"}<div class="field"><Icon name="priority" /><span>{t("tasks.field.priority")}: {kindName("tasks.priority", task.priority)}</span></div>{/if}
{#if task.repeats}<div class="field"><Icon name="repeat" /><span>{upperFirst(region(), t("a11y.task.repeats"))}</span></div>{/if}
{#if task.notes}
  <SectionLabel kind="panel">{t("timetable.detail.field.notes")}</SectionLabel>
  <p class="notes">{task.notes}</p>
{/if}
{#if form?.subtasks.length}
  <SectionLabel kind="panel" lang={langOf("tasks.steps")}>{t("tasks.steps")}</SectionLabel>
  {#each form.subtasks as step, index (step.id)}
    <label class="step"><Checkbox square label={step.title} checked={step.isDone} onchange={() => tick(index)} /><span class={{ done: step.isDone }}>{step.title}</span></label>
  {/each}
{/if}

<SectionLabel kind="panel" lang={langOf("tasks.actions")}>{t("tasks.actions")}</SectionLabel>
<Command icon="edit" lang={langOf("tasks.edit")} onclick={() => (editing = form)}>{t("tasks.edit")}</Command>
{#if task.subject && task.kind !== "study"}<Command icon="moveOn" lang={langOf("tasks.moveOn")} onclick={() => change({ due: { kind: "nextLesson" } })}>{t("tasks.moveOn")}</Command>{/if}
<Popover label={t("tasks.field.priority")} role="menu">
  {#snippet trigger(attributes)}<Command icon="priority" lang={langOf("tasks.setPriority")} {...attributes}>{t("tasks.setPriority")}</Command>{/snippet}
  {#snippet children(close)}{#each ["low", "normal", "high", "urgent"] as name (name)}<MenuItem checked={name === task.priority} onpick={() => { close(); change({ priority: name }); }}>{kindName("tasks.priority", name)}</MenuItem>{/each}{/snippet}
</Popover>
<Command icon="trash" danger lang={langOf("edit.delete")} onclick={() => ondelete(task)}>{t("edit.delete")}</Command>

{#if editing}<TaskDialog {id} opened={editing} {subjects} {timetableId} {oncreated} onclose={() => (editing = undefined)} />{/if}

<style>
  .top { display: flex; gap: 12px; align-items: flex-start; margin-bottom: 12px; }
  .top > :global(input) { margin-top: 2px; }
  h2 { font-size: 16px; overflow-wrap: anywhere; min-width: 0; }
  .field { display: flex; align-items: center; gap: 10px; min-height: 29px; }
  .field > :global(svg) { color: var(--pencil); }
  .late, .late > :global(svg) { color: var(--red); }
  .notes { white-space: pre-wrap; overflow-wrap: anywhere; }
  .step { display: flex; align-items: center; gap: 10px; padding: 6px 9px; margin: 0 -9px; border-radius: 12px; min-height: 36px; overflow-wrap: anywhere; }
  .step:hover { background: var(--hover); }
  .done { text-decoration: line-through; color: var(--pencil); }
</style>
