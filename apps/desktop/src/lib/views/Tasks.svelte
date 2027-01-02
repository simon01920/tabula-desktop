<script lang="ts">
  import { page } from "$app/state";
  import { tick } from "svelte";
  import type { DueInput } from "../bindings/DueInput";
  import type { Group } from "../bindings/Group";
  import type { SubjectView } from "../bindings/SubjectView";
  import type { TaskView } from "../bindings/TaskView";
  import { deleteTask, library, tasks } from "../commands";
  import { kindName, langOf, t } from "../i18n/index.svelte";
  import Details from "../shell/Details.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import type { IconName } from "../ui/icons";
  import MenuItem from "../ui/MenuItem.svelte";
  import PlusTile from "../ui/PlusTile.svelte";
  import Popover from "../ui/Popover.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import SplitButton from "../ui/SplitButton.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import Failure from "./Failure.svelte";
  import { addDays } from "./format";
  import { load } from "./load.svelte";
  import { plain } from "./logic";
  import { arrows } from "./nav";
  import { planner } from "./planner.svelte";
  import QuickAdd, { type Choice } from "./QuickAdd.svelte";
  import TaskDetails from "./TaskDetails.svelte";
  import TaskRow from "./TaskRow.svelte";
  import { command } from "./menus";
  import { area } from "../ui/offers";

  type View = "due" | "board" | "subject" | "done";
  type Order = "due" | "priority" | "title";
  const views: View[] = ["due", "board", "subject", "done"];
  let view = $state<View>(views.find((name) => name === localStorage.getItem("tasks.view")) ?? "due");
  let order = $state<Order>("due");
  let subject = $state("");
  let kind = $state("");
  let words = $state("");
  let picked = $state(page.url.searchParams.get("task") ?? undefined);
  let quick = $state<QuickAdd>();

  const list = load(() => tasks(subject || undefined, kind || undefined));
  const all = load(library, 60_000);
  const timetableId = $derived(all.data?.activeTimetableId ?? null);
  const subjects = $derived(all.data?.subjects.filter((item) => item.timetableId === timetableId).map((item) => item.subject) ?? []);
  const today = $derived(shell.day.data?.date ?? "");
  const isFiltered = $derived(!!(subject || kind || words.trim()));

  const weights = ["urgent", "high", "normal", "low"];
  function sorted(items: TaskView[]) {
    const found = words.trim() ? items.filter((task) => plain(task.title).includes(plain(words.trim()))) : items;
    if (order === "due") return found; // as the core sorts them
    return found.toSorted((a, b) => (order === "title" ? a.title.localeCompare(b.title) : weights.indexOf(a.priority) - weights.indexOf(b.priority)));
  }
  type Section = { key: string; name: string; tone?: "late" | "today"; subject?: SubjectView | null; tasks: TaskView[]; due?: DueInput };
  const names: Group[] = ["overdue", "today", "tomorrow", "thisWeek", "later", "noDate"];
  const section = (key: string, name: string, items: TaskView[], more: Partial<Section> = {}): Section => ({ key, name, tasks: sorted(items), ...more });
  const groups = $derived(
    names.map((name) =>
      section(name, name === "tomorrow" ? t("tasks.due.tomorrow") : t(`tasks.section.${name}`), planner.keep(list.data?.groups.find((group) => group.group === name)?.tasks ?? [], (task) => task.group === name && fits(task)), {
        tone: name === "overdue" ? "late" : name === "today" ? "today" : undefined,
      }),
    ),
  );
  const fits = (task: TaskView) => (!subject || task.subject?.id === subject) && (!kind || task.kind === kind);
  const of = (...wanted: Group[]) => wanted.flatMap((name) => groups[names.indexOf(name)].tasks);
  const sections = $derived.by((): Section[] => {
    if (view === "due") return groups.filter((group) => group.tasks.length);
    if (view === "board") {
      const day = (days: number): DueInput => (today ? { kind: "date", date: addDays(today, days) } : { kind: "none" });
      return [
        { ...groups[0] },
        { ...groups[1], due: day(0) },
        { ...groups[3], tasks: of("tomorrow", "thisWeek"), due: day(1) },
        { ...groups[4], tasks: of("later", "noDate"), due: day(7) },
      ];
    }
    if (view === "done") return [section("completed", t("tasks.section.completed"), planner.keep(list.data?.completed ?? [], (task) => task.completedAt !== null && fits(task)))].filter((group) => group.tasks.length);
    const open = of(...names);
    return [...subjects, null]
      .map((item) => ({ key: item?.id ?? "none", name: item?.name ?? t("today.noSubject"), subject: item, tasks: open.filter((task) => (item ? task.subject?.id === item.id : !subjects.some((other) => other.id === task.subject?.id))) }))
      .filter((group) => group.tasks.length);
  });
  const shown = $derived(sections.flatMap((group) => group.tasks));
  const selected = $derived(shown.find((task) => task.id === picked) ?? shown[0]);

  function choose(next: View) {
    view = next;
    localStorage.setItem("tasks.view", next);
  }
  function pick(task: TaskView) {
    picked = task.id;
    if (!shell.inspectorOpen) shell.toggleInspector();
  }
  /** The focus moves to the neighbour first, so that it is not lost with the row. */
  async function remove(task: TaskView) {
    const rows = [...document.querySelectorAll<HTMLElement>("[data-task]")];
    const at = rows.findIndex((row) => row.dataset.task === task.id);
    const neighbour = rows[at + 1] ?? rows[at - 1];
    // Also from the inspector: its Delete would now stand for the next task.
    if (neighbour) neighbour.focus();
    else quick?.open();
    if (task.id === selected?.id) picked = neighbour?.dataset.task;
    if (!(await planner.act(() => deleteTask(task.id)))) picked = task.id;
  }
  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "n" || event.ctrlKey || event.altKey || event.metaKey) return;
    event.preventDefault();
    quick?.open();
  }
  const kinds = ["homework", "assignment", "todo"];
  const makes = () => [command("tasks.new", "plus", () => quick?.open()), ...kinds.map((name) => ({ label: kindName("tasks.kind", name), run: () => quick?.open({ kind: name }) }))];
  function clear() {
    [subject, kind, words] = ["", "", ""];
  }

  // "Add homework" elsewhere leads here with the lesson it was asked for.
  const asked = new URLSearchParams(page.url.search);
  const arrive = () => {
    if (!asked.has("new")) return;
    const [date, lessonId] = [asked.get("date"), asked.get("lesson")];
    const due: DueInput | undefined = date ? (lessonId ? { kind: "lesson", lessonId, date } : { kind: "date", date }) : undefined;
    const choice: Choice = { kind: asked.get("new") || "homework", ...(asked.get("subject") && { subjectId: asked.get("subject") }), ...(due && { due }) };
    tick().then(() => quick?.open(choice));
  };
  // Today's overdue link lands on that group.
  const landing = (node: HTMLElement) => {
    if (node.dataset.group === asked.get("group")) node.focus();
  };
  const tabs: Record<View, [IconName, string]> = { due: ["list", "tasks.view.due"], board: ["board", "tasks.view.board"], subject: ["cards", "tasks.view.subject"], done: ["check", "tasks.view.done"] };
</script>

<svelte:head><title>{t("tasks.title")} – Tabula</title></svelte:head>

{#snippet head(group: Section)}
  {#if group.subject !== undefined}
    {#if group.subject}<SubjectTile subject={group.subject} size={20} />{/if}<span>{group.name}</span>
  {:else}
    <span class={["pill", group.tone]}>{#if group.tone === "late"}<Icon name="warning" size={14} />{:else}<i></i>{/if}{group.name}</span>
  {/if}
  <span class={["count num", group.tone]}>{group.tasks.filter((task) => view === "done" || !planner.isDone(task)).length}</span>
{/snippet}

<div class="pad" {@attach arrive} {@attach area(makes)}>
  <div class="page-top"><PlusTile label={t("tasks.new")} lang={langOf("tasks.new")} onclick={() => quick?.open()} /><h1>{t("tasks.title")}</h1></div>
  {#if list.error ?? shell.day.error}<Failure error={(list.error ?? shell.day.error)!} />{/if}

  <div class="page-tools">
    <Segmented tabs label={t("timetable.options.view")} options={views.map((value) => ({ value, icon: tabs[value][0], text: t(tabs[value][1]), lang: langOf(tabs[value][1]) }))} value={view} onpick={choose} />
    <span class="grow"></span>
    <div class="buttons">
      <Popover label={t("list.sort")} role="menu" at="below-end">
        {#snippet trigger(attributes)}<Button kind="icon" icon="sort" label={t("list.sort")} lang={langOf("list.sort")} {...attributes} />{/snippet}
        {#snippet children(close)}
          {#each [["due", "tasks.view.due"], ["priority", "tasks.field.priority"], ["title", "tasks.field.title"]] as [Order, string][] as [value, key] (value)}<MenuItem checked={order === value} lang={langOf(key)} onpick={() => { close(); order = value; }}>{t(key)}</MenuItem>{/each}
        {/snippet}
      </Popover>
      <Popover label={t("list.filter")} at="below-end" width={260}>
        {#snippet trigger(attributes)}<Button kind="icon" icon="filter" label={t("list.filter")} lang={langOf("list.filter")} aria-pressed={!!(subject || kind)} {...attributes} />{/snippet}
        <div class="filter">
          <label>{t("tasks.filter.title")}<select bind:value={subject}><option value="">{t("tasks.filter.all")}</option>{#each subjects as item (item.id)}<option value={item.id}>{item.name}</option>{/each}</select></label>
          <label>{t("tasks.filter.type")}<select bind:value={kind}><option value="">{t("tasks.filter.type.all")}</option>{#each ["homework", "assignment", "todo", "study"] as name (name)}<option value={name}>{kindName("tasks.kind", name)}</option>{/each}</select></label>
        </div>
      </Popover>
      <Popover label={t("tasks.search")} at="below-end" width={260}>
        {#snippet trigger(attributes)}<Button kind="icon" icon="search" label={t("tasks.search")} lang={langOf("tasks.search")} aria-pressed={!!words.trim()} {...attributes} />{/snippet}
        <div class="filter"><input type="search" aria-label={t("tasks.search")} placeholder={t("tasks.search")} bind:value={words} /></div>
      </Popover>
      <SplitButton onclick={() => quick?.open()}>
        {#snippet menu(close)}{#each ["homework", "assignment", "todo"] as name (name)}<MenuItem onpick={() => { close(); quick?.open({ kind: name }); }}>{kindName("tasks.kind", name)}</MenuItem>{/each}{/snippet}
      </SplitButton>
    </div>
  </div>

  <QuickAdd bind:this={quick} {subjects} {timetableId} onadded={(id) => (picked = id)} />

  {#if list.data}
    <!-- svelte-ignore a11y_no_static_element_interactions (N adds a task while the list has the focus) -->
    <div class={view === "board" ? "board" : "list"} {onkeydown} {@attach arrows}>
      {#if view === "board" ? isFiltered && !shown.length : !sections.length}
        <div class="empty">
          {#if isFiltered}<Character {...states.tasksNotFound} />{:else if view === "done"}<Icon name="tasks" size={24} />{:else}<Character {...states.tasksNothing} />{/if}
          {#if isFiltered}<p lang={langOf("tasks.none")}>{t("tasks.none")}</p><Button lang={langOf("tasks.filter.clear")} onclick={clear}>{t("tasks.filter.clear")}</Button>
          {:else}<p>{view !== "done" && list.data.completed.length ? t("tasks.empty.allDone.title") : t("tasks.empty.detail")}</p>{/if}
        </div>
      {:else}
        {#each sections as group, g (group.key)}
          <section class={group.tone}>
            <h2 tabindex="-1" data-group={group.key} {@attach landing}>{@render head(group)}</h2>
            <ul>
              {#each group.tasks as task, index (task.id)}
                <TaskRow {task} {today} at={index} card={view === "board"} bare={view === "subject"} selected={task.id === selected?.id} cell={view === "board" ? `${index},${g},1,1` : `${g * 1000 + index},0,1,1`} onpick={pick} ondelete={remove} />
              {/each}
            </ul>
            {#if group.due}<Button kind="quiet" icon="plus" lang={langOf("tasks.add")} onclick={() => quick?.open({ due: group.due })}>{t("tasks.add")}</Button>{/if}
          </section>
        {/each}
      {/if}
    </div>
  {/if}
</div>

{#if selected}<Details><TaskDetails task={selected} {subjects} {timetableId} ondelete={remove} oncreated={(id) => (picked = id)} /></Details>{/if}

<style>
  .filter { display: grid; gap: 12px; padding: 8px; }
  .filter label { display: grid; gap: 6px; font-weight: 500; }
  .filter :is(select, input) { width: 100%; height: 36px; padding: 0 10px; border-radius: 10px; border: 1px solid var(--edge); background: var(--card); font-weight: 400; }

  h2 { display: flex; align-items: center; gap: 8px; font-size: 14px; letter-spacing: 0; line-height: 1.45; }
  h2:focus-visible { border-radius: 12px; }
  .list h2 { margin: 16px 0 4px; }
  .pill { display: inline-flex; align-items: center; gap: 6px; font-size: 13px; font-weight: 600; border-radius: 12px; padding: 0 11px 0 9px; line-height: 24px; background: var(--sel); }
  .pill i { width: 8px; height: 8px; border-radius: 50%; background: var(--edge); }
  .pill.late { background: color-mix(in srgb, var(--red) 12%, transparent); color: var(--red); }
  .pill.today { background: var(--ink-soft); color: var(--ink); }
  .pill.today i { background: var(--ink); }
  .count { font-size: 13px; color: var(--pencil); font-weight: 500; }
  .count.late { color: var(--red); }
  .count.today { color: var(--ink); }

  .board { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; margin-top: 18px; align-items: start; }
  .board section { border-radius: 18px; padding: 9px; background: var(--hover); display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; }
  .board section.late { background: color-mix(in srgb, var(--red) 7%, transparent); }
  .board section.today { background: color-mix(in srgb, var(--ink) 8%, transparent); }
  .board ul { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; }
  .board ul:empty { display: none; }
  .board section > :global(.button) { justify-content: flex-start; height: 30px; }
  .empty { grid-column: 1 / -1; display: grid; justify-items: center; gap: 10px; padding: 56px 16px; text-align: center; color: var(--pencil); }

  @media (max-width: 859px) { .board { grid-template-columns: repeat(4, 220px); overflow-x: auto; margin-inline: -4px; padding: 4px; scrollbar-width: thin; } }
  @media (max-width: 599px) { .board { grid-template-columns: minmax(0, 1fr); overflow: visible; } }
</style>
