<script lang="ts">
  import { resolve } from "$app/paths";
  import type { TaskInput } from "../bindings/TaskInput";
  import { taskForm, tasks } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Icon from "../ui/Icon.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { daysBetween, formatDate, formatTime, inDays } from "../views/format";
  import { load } from "../views/load.svelte";
  import { planner } from "../views/planner.svelte";

  /** The task itself, read live: the note holds nothing but its ID. */
  let { id }: { id: string | null } = $props();
  const answer = load(async () => {
    const { groups, completed } = await tasks();
    const task = [...groups.flatMap((group) => group.tasks), ...completed].find((item) => item.id === id);
    if (task || !id) return { task };
    // In neither list: an older finished one still has its form, a deleted one does not.
    const form: TaskInput | undefined = await taskForm(id).catch((error) => (error.code === "notFound" ? undefined : Promise.reject(error)));
    return { form };
  }, 60_000);
  const task = $derived(answer.data?.task);
  const title = $derived(task?.title ?? answer.data?.form?.title);
  // A new task is stored a moment after its block is shown: not "deleted" at once.
  let isLate = $state(false);
  $effect(() => {
    const timer = setTimeout(() => (isLate = true), 600);
    return () => clearTimeout(timer);
  });
  /** In the middle of a sentence: without a capital. */
  function day(date: string) {
    const today = shell.day.data?.date;
    const days = today ? daysBetween(today, date) : NaN;
    return Math.abs(days) <= 1 ? inDays(region(), days) : formatDate(region(), date, { weekday: "long", day: "numeric", month: "long" });
  }
  const line = $derived.by(() => {
    if (!task) return "";
    const kind = kindName("tasks.kind", task.kind);
    if (!task.dueDate) return kind;
    return t("editor.homework.line", kind, [day(task.dueDate), task.dueTime && formatTime(region(), task.dueTime)].filter(Boolean).join(", "));
  });
</script>

{#if title !== undefined}
  {#if task}<Checkbox label={task.title} checked={planner.isDone(task)} onchange={() => planner.toggle(task)} />{:else}<Icon name="tasks" size={18} />{/if}
  <div class="words">
    <span class={["name", { done: task && planner.isDone(task) }]}>{title}</span>
    {#if task}<span class="line">{#if task.subject}<SubjectTile subject={task.subject} size={16} />{/if}<span class={{ late: task.group === "overdue" && !planner.isDone(task) }} lang={langOf("editor.homework.line")}>{line}</span></span>{/if}
  </div>
  <a class="link" href="{resolve('/tasks')}?task={id}" lang={langOf("editor.homework.open")}>{t("editor.homework.open")}</a>
{:else}
  <Icon name="tasks" size={18} />
  <div class="words">
    {#if answer.error}<span class="name">{t("store.problem.other.title")}</span>
    {:else if answer.data && isLate}<span class="name" lang={langOf("editor.homework.gone")}>{t("editor.homework.gone")}</span>
    {:else}<span class="name" lang={langOf("editor.block.homeworkBlock")}>{t("editor.block.homeworkBlock")}</span>{/if}
  </div>
{/if}
