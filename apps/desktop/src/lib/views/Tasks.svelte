<script lang="ts">
  import { page } from "$app/state";
  import type { TaskView } from "../bindings/TaskView";
  import { library, tasks } from "../commands";
  import { getLocale, kindName, region, t } from "../i18n/index.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate, formatTime } from "./format";
  import { load } from "./load.svelte";
  import { arrows } from "./nav";
  import Panel from "./Panel.svelte";
  import Subject from "./Subject.svelte";

  let subject = $state("");
  let kind = $state("");
  let showDone = $state(false);
  let picked = $state.raw<TaskView>();
  const list = load(() => tasks(subject || undefined, kind || undefined));
  const all = load(library, 60_000);
  const subjects = $derived(
    all.data?.subjects.filter((item) => item.timetableId === all.data?.activeTimetableId).map((item) => item.subject) ?? [],
  );
  const filtered = $derived(!!(subject || kind));
  const due = (task: TaskView) =>
    !task.dueDate
      ? ""
      : [
          formatDate(region(), task.dueDate),
          task.dueTime && (task.studyStart ? `${formatTime(region(), task.studyStart)}–` : "") + formatTime(region(), task.dueTime),
        ]
          .filter(Boolean)
          .join(", ");
  // Today's overdue link lands on that group.
  const landing = (node: HTMLElement) => {
    if (node.dataset.group === page.url.searchParams.get("group")) node.focus();
  };
  // The catalogue has it mid-sentence, for screen readers.
  const repeats = () => t("a11y.task.repeats").replace(/^./u, (first) => first.toLocaleUpperCase(getLocale()));
</script>

{#snippet rows(items: TaskView[], offset: number, overdue: boolean)}
  <ul class="rows">
    {#each items as task, index (task.id)}
      <li>
        <button class="row" data-cell="{offset + index},0,1,1" onclick={() => (picked = task)}>
          <span class={{ done: task.completedAt !== null }}>{task.completedAt === null ? "○" : "✓"} {task.title}</span>
          {#if task.subject}<Subject subject={task.subject} />{/if}
          <span>{kindName("tasks.kind", task.kind)}</span>
          {#if task.subtasksTotal}<span class="num">{task.subtasksDone}/{task.subtasksTotal}</span>{/if}
          {#if task.repeats}<span title={repeats()}>↻</span>{/if}
          <span class={["num", { bad: overdue }]}>{overdue ? "⚠ " : ""}{due(task)}</span>
        </button>
      </li>
    {/each}
  </ul>
{/snippet}

<svelte:head><title>{t("tasks.title")} – Tabula</title></svelte:head>

<h1>{t("tasks.title")}</h1>
{#if list.error}<Failure error={list.error} />{/if}

<div class="bar">
  <label>
    {t("tasks.filter.title")}
    <select bind:value={subject}>
      <option value="">{t("tasks.filter.all")}</option>
      {#each subjects as item (item.id)}<option value={item.id}>{item.name}</option>{/each}
    </select>
  </label>
  <label>
    {t("tasks.filter.type")}
    <select bind:value={kind}>
      <option value="">{t("tasks.filter.type.all")}</option>
      {#each ["homework", "assignment", "todo", "study"] as name (name)}
        <option value={name}>{t(`tasks.kind.${name}`)}</option>
      {/each}
    </select>
  </label>
  <label><input type="checkbox" bind:checked={showDone} /> {t("tasks.filter.showCompleted")}</label>
</div>

{#if list.data}
  <div {@attach arrows}>
    {#each list.data.groups as group, g (group.group)}
      <section class="card">
        <h2 tabindex="-1" data-group={group.group} class={{ bad: group.group === "overdue" }} {@attach landing}>
          {t(group.group === "tomorrow" ? "tasks.due.tomorrow" : `tasks.section.${group.group}`)} <span class="num">({group.count})</span>
        </h2>
        {@render rows(group.tasks, g * 1000, group.group === "overdue")}
      </section>
    {:else}
      <p class="empty">
        {#if filtered}{t("tasks.empty.filtered.title")}
        {:else if list.data.completed.length}{t("tasks.empty.allDone.title")}
        {:else}{t("tasks.empty.detail")}{/if}
      </p>
    {/each}
    {#if showDone && list.data.completed.length}
      <section class="card">
        <h2>{t("tasks.section.completed")} <span class="num">({list.data.completed.length})</span></h2>
        {@render rows(list.data.completed, 100_000, false)}
      </section>
    {/if}
  </div>
{/if}

{#if picked}
  <Panel title={picked.title} onclose={() => (picked = undefined)}>
    {#if picked.subject}<p><Subject subject={picked.subject} /></p>{/if}
    <p>{kindName("tasks.kind", picked.kind)}</p>
    {#if picked.dueDate}<p class="num">{due(picked)}</p>{/if}
    {#if picked.priority !== "normal" && picked.priority !== "none"}<p>{t("tasks.field.priority")}: {kindName("tasks.priority", picked.priority)}</p>{/if}
    {#if picked.subtasksTotal}<p>{t("a11y.task.subtasks", picked.subtasksDone, picked.subtasksTotal)}</p>{/if}
    {#if picked.repeats}<p>↻ {repeats()}</p>{/if}
    {#if picked.notes}<p>{picked.notes}</p>{/if}
  </Panel>
{/if}
