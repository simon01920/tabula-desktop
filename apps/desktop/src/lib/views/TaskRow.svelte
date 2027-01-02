<script lang="ts">
  import type { TaskView } from "../bindings/TaskView";
  import { kindName, t } from "../i18n/index.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Icon from "../ui/Icon.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { planner } from "./planner.svelte";
  import { taskCommands } from "./menus";
  import { offer } from "../ui/offers";
  import { dueText } from "./texts";

  /** One task, as a row or (`card`) on the board. `at`: its place in its list. */
  let { task, today, at, cell, selected = false, card = false, bare = false, onpick, ondelete }: {
    task: TaskView; today: string; at: number; cell: string; selected?: boolean; card?: boolean;
    /** Without the subject, where the whole list is about one. */
    bare?: boolean;
    onpick: (task: TaskView) => void; ondelete: (task: TaskView) => void;
  } = $props();
  const isDone = $derived(planner.isDone(task));
  const isLate = $derived(task.group === "overdue" && !isDone);
  const due = $derived(task.completedAt === null ? dueText(task, today, card && task.group === "tomorrow") : dueText({ ...task, group: null }, today));

  function onkeydown(event: KeyboardEvent) {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === " ") planner.toggle(task, at);
    else if (event.key === "Delete" || event.key === "Backspace") ondelete(task);
    else return;
    event.preventDefault();
  }
</script>

{#snippet marks()}
  {#if task.kind === "study"}<span class="mark">{kindName("tasks.kind", task.kind)}</span>{/if}
  {#if task.subtasksTotal}<span class="mark num"><Icon name="list" size={14} /><span aria-hidden="true">{task.subtasksDone}/{task.subtasksTotal}</span><span class="hidden">{t("today.steps", task.subtasksDone, task.subtasksTotal)}</span></span>{/if}
  {#if task.repeats && !card}<span class="mark"><Icon name="repeat" size={14} /><span class="hidden">{t("a11y.task.repeats")}</span></span>{/if}
  {#if task.priority === "high" || task.priority === "urgent"}<span class="mark"><Icon name="priority" size={14} /><span class="hidden">{t("tasks.field.priority")}: {t(`tasks.priority.${task.priority}`)}</span></span>{/if}
{/snippet}

<li class={[card ? "card" : "row", { selected, done: isDone }]} {@attach offer(() => taskCommands(task, { at, ondelete }))}>
  <Checkbox label={task.title} checked={isDone} tabindex={-1} onchange={() => planner.toggle(task, at)} />
  <!-- Space completes, Delete deletes: docs/specs/SHORTCUTS.md §3. -->
  <button type="button" data-cell={cell} data-task={task.id} aria-current={selected ? "true" : undefined} aria-keyshortcuts="Space Delete" onclick={() => onpick(task)} {onkeydown}>
    {#if isDone}<span class="hidden">{t("tasks.section.completed")}: </span>{/if}
    {#if card}
      <span class="title">{task.title}</span>
      <span class="under">{#if task.subject}<SubjectTile subject={task.subject} size={16} /><span class="hidden">{task.subject.name}</span>{/if}<span class={["due num", { late: isLate }]}>{due}</span><span class="grow"></span>{@render marks()}</span>
    {:else}
      <span class="title cut">{task.title}</span>{@render marks()}<span class="grow"></span>
      {#if !bare}<span class="subject">{#if task.subject}<SubjectTile subject={task.subject} size={18} /><span class="cut">{task.subject.name}</span>{:else}<span class="q">{t("today.noSubject")}</span>{/if}</span>{/if}
      <span class={["due num", { late: isLate }]}>{due}</span>
    {/if}
  </button>
</li>

<style>
  .row { display: flex; align-items: center; min-height: 39px; padding-left: 12px; margin: 0 -12px; border-radius: 12px; }
  .row:hover { background: var(--hover); }
  .row.selected { background: var(--sel); }
  button { display: flex; flex: 1; align-items: center; gap: 11px; min-width: 0; min-height: 39px; padding: 0 12px 0 11px; border-radius: 12px; }
  button:focus-visible { outline-offset: -2px; }
  .title { font-weight: 500; }
  .row .title { flex: 0 1 auto; }
  .row .grow { min-width: 0; flex: 1 0 0; }
  .subject { width: 186px; display: flex; align-items: center; gap: 8px; font-size: 13px; flex: none; }
  .row .due { min-width: 80px; font-size: 13px; color: var(--pencil); text-align: right; flex: none; }
  .mark { display: flex; align-items: center; gap: 5px; font-size: 12px; color: var(--pencil); flex: none; }
  .row .late, .card .late { color: var(--red); font-weight: 500; }
  .selected :is(.due, .mark, .q) { color: var(--text); }
  .selected .late { color: var(--red); }
  .done .title { text-decoration: line-through; color: var(--pencil); }

  .card { display: flex; align-items: flex-start; gap: 0; background: var(--card); border-radius: 13px; padding: 10px 0 10px 11px; box-shadow: 0 0 0 1px var(--line), 0 1px 3px rgba(20, 30, 70, 0.06); }
  .card.selected { box-shadow: 0 0 0 2px var(--ink); }
  .card button { display: block; min-height: 0; padding: 0 11px 0 9px; margin: -10px 0; padding-block: 10px; border-radius: 0 13px 13px 0; }
  .card .title { display: block; line-height: 1.35; overflow-wrap: anywhere; }
  .under { display: flex; flex-wrap: wrap; align-items: center; gap: 3px 7px; font-size: 12px; color: var(--pencil); margin-top: 7px; min-height: 17px; }
  .card .due { white-space: nowrap; }
  .card .grow { min-width: 0; }

  @media (max-width: 1179px) { .subject { width: 150px; } }
  @media (max-width: 599px) {
    .row button { flex-wrap: wrap; gap: 2px 10px; padding-block: 6px; }
    .row .title { flex: 1 0 100%; white-space: normal; overflow-wrap: anywhere; }
    .row .grow { display: none; }
    .subject { width: auto; max-width: 100%; min-width: 0; flex: 0 1 auto; }
    .row .due { min-width: 0; }
  }
</style>
