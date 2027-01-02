<script lang="ts">
  import { resolve } from "$app/paths";
  import type { ExamView } from "../bindings/ExamView";
  import type { SubjectView } from "../bindings/SubjectView";
  import { library, pageBacklinks, tasks } from "../commands";
  import { focusMode, setFocusMode } from "../formats/focus.svelte";
  import { exportMarkdown, printNote } from "../formats/ui.ts";
  import { langOf, region, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Command from "../ui/Command.svelte";
  import Icon from "../ui/Icon.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { formatDays } from "../views/format";
  import { load } from "../views/load.svelte";
  import { pageHref } from "../views/pageActions.svelte";
  import { planner } from "../views/planner.svelte";
  import { dayText } from "../views/texts";
  import { kindOf, turnInto, whyNot, type Kind } from "./actions.ts";
  import { panelGroups, whyNotHere, type Item } from "./insert.ts";
  import LanguageRow from "./LanguageRow.svelte";
  import type { Note } from "./note.svelte.ts";
  import { because } from "../ui/because";

  let { note, subject, exam, wide, onwide, locked }: { note: Note; subject?: SubjectView; exam?: ExamView; wide: boolean; onwide: (wide: boolean) => void; locked?: string } = $props();
  const tabs = ["insert", "format", "style", "info"] as const;
  let tab = $state<(typeof tabs)[number]>("insert");
  const uid = $props.id();

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const at = (tabs.indexOf(tab) + step + tabs.length) % tabs.length;
    tab = tabs[at];
    event.currentTarget.querySelectorAll("button")[at].focus();
  }
  const why = (item: Item) => {
    const reason = locked ?? note.read(({ state }) => whyNotHere(item, state, !!note.store.files));
    return reason && t(reason);
  };
  const kind = $derived(note.read(({ state }) => kindOf(state)));
  const styles: Kind[] = ["text", "heading1", "heading2", "heading3", "quote"];
  const lists: Kind[] = ["bullets", "numbers", "checklist"];
  const papers = ["plain", "cream", "tint", "dark"];
  const paper = $derived(papers.includes(note.page.paper ?? "") ? note.page.paper : "plain");

  // Only while it is looked at: it reads the whole note.
  const outline = $derived(tab === "info" ? (note.read(({ state }) => {
    const headings: { text: string; pos: number; level: number }[] = [];
    const taskIds: string[] = [];
    state.doc.descendants((node, pos) => {
      if (node.type.name === "heading" && node.textContent.trim()) headings.push({ text: node.textContent, pos, level: node.attrs.level });
      if (node.type.name === "homeworkBlock") taskIds.push(node.attrs.taskId);
      return !node.isTextblock;
    });
    return { headings, taskIds };
  }) ?? { headings: [], taskIds: [] }) : { headings: [], taskIds: [] });
  const all = load(() => tasks(), 60_000);
  const homework = $derived([...(all.data?.groups.flatMap((group) => group.tasks) ?? []), ...(all.data?.completed ?? [])].filter((task) => outline.taskIds.includes(task.id)));
  // Only while it is looked at. Another note's links arrive a few seconds after it was stored.
  const links = load(async () => (tab === "info" ? Promise.all([pageBacklinks(note.page.id), library()]) : undefined), 5_000);
  const linked = $derived(links.data?.[0].pages);
  const subjects = $derived(new Map(links.data?.[1].subjects.map(({ subject }) => [subject.id, subject])));
  const FIRST = 20;
  let isAll = $state(false);
  function go(pos: number) {
    const editor = note.editor!;
    editor.commands.setTextSelection(pos + 1);
    editor.view.focus();
    (editor.view.nodeDOM(pos) as HTMLElement | null)?.scrollIntoView({ block: "start" });
  }
</script>

{#snippet button(item: Item, onclick: () => void, on?: boolean)}
  {const reason = $derived(why(item))}
  <button type="button" class={["item", { school: item.id === "homework" || item.id === "exam" || item.id === "flashcards" }]} aria-pressed={on} {...because(reason)} onclick={reason ? undefined : onclick}><Icon name={item.icon} /><span class="grow" lang={langOf(`editor.kind.${item.id}`)}>{t(`editor.kind.${item.id}`)}</span></button>
{/snippet}
{#snippet style(name: Kind)}
  {const reason = $derived(locked ?? note.read(({ state }) => whyNot(state, lists.includes(name) ? "lists" : "style")))}
  <button type="button" class="item" aria-pressed={kind === name} {...because(reason && t(reason))} onclick={reason ? undefined : () => note.editor && turnInto(note.editor, name)}><Icon name={name} /><span class="grow" lang={langOf(`editor.kind.${name}`)}>{t(`editor.kind.${name}`)}</span>{#if kind === name}<Icon name="check" />{/if}</button>
{/snippet}

<div class="tabs" role="tablist" tabindex="-1" aria-label={t("nav.detailsPanel")} {onkeydown}>
  {#each tabs as name (name)}<button type="button" role="tab" id="{uid}-{name}" aria-selected={tab === name} aria-controls="{uid}-panel" tabindex={tab === name ? 0 : -1} lang={langOf(`editor.tab.${name}`)} onclick={() => (tab = name)}>{t(`editor.tab.${name}`)}</button>{/each}
</div>

<div role="tabpanel" id="{uid}-panel" aria-labelledby="{uid}-{tab}">
  {#if tab === "insert"}
    <p class="hint" lang={langOf("editor.insert.hint")}>{t("editor.insert.hint")}</p>
    {#each panelGroups as group (group.key)}
      {#if group.key}<h3 lang={langOf(group.key)}>{t(group.key)}</h3>{/if}
      {#each group.items as item (item.id)}{@render button(item, () => note.insert(item))}{/each}
    {/each}
  {:else if tab === "format"}
    <h3 class="first" lang={langOf("editor.style")}>{t("editor.style")}</h3>
    {#each styles as name (name)}{@render style(name)}{/each}
    <h3 lang={langOf("editor.lists")}>{t("editor.lists")}</h3>
    {#each lists as name (name)}{@render style(name)}{/each}
  {:else if tab === "style"}
    <h3 class="first" lang={langOf("editor.paper")}>{t("editor.paper")}</h3>
    <div class="papers" role="radiogroup" aria-label={t("editor.paper")} style:--s={subject?.color ?? "var(--btn)"}>
      {#each papers as name (name)}<button type="button" role="radio" class={name} aria-checked={paper === name} lang={langOf(`editor.paper.${name}`)} {...because(locked && t(locked))} onclick={locked ? undefined : () => note.change({ paper: name })}>{t(`editor.paper.${name}`)}</button>{/each}
    </div>
    <h3 lang={langOf("editor.width")}>{t("editor.width")}</h3>
    {#each [false, true] as value (value)}<button type="button" class="item" aria-pressed={wide === value} onclick={() => onwide(value)}><Icon name={value ? "maximise" : "minimise"} /><span class="grow" lang={langOf(value ? "editor.width.full" : "editor.width.reading")}>{t(value ? "editor.width.full" : "editor.width.reading")}</span>{#if wide === value}<Icon name="check" />{/if}</button>{/each}
  {:else}
    {#if note.page.lesson}
      <SectionLabel kind="panel" lang={langOf("editor.info.lesson")}>{t("editor.info.lesson")}</SectionLabel>
      <ListRow href="{resolve('/timetable')}?date={note.page.lesson.date}">{#if subject}<SubjectTile {subject} size={32} />{:else}<Icon name="clock" />{/if}<span class="grow">{dayText(note.page.lesson.date, shell.day.data?.date)}</span></ListRow>
    {/if}
    {#if homework.length}
      <SectionLabel kind="panel" lang={langOf("editor.info.homework")}>{t("editor.info.homework")}</SectionLabel>
      {#each homework as task (task.id)}
        <div class="task"><Checkbox label={task.title} checked={planner.isDone(task)} onchange={() => planner.toggle(task)} /><a class={{ done: planner.isDone(task) }} href="{resolve('/tasks')}?task={task.id}">{task.title}{#if task.dueDate}<small>{dayText(task.dueDate, shell.day.data?.date)}</small>{/if}</a></div>
      {/each}
    {/if}
    {#if exam}
      <SectionLabel kind="panel">{t("lesson.badge.exam")}</SectionLabel>
      <ListRow href="{resolve('/exams')}?exam={exam.id}"><Icon name="exams" /><span class="grow">{exam.title}<small>{dayText(exam.date)}</small></span><strong class="num">{formatDays(region(), exam.daysUntil)}</strong></ListRow>
    {/if}
    <SectionLabel kind="panel" lang={langOf("spell.language")}>{t("spell.language")}</SectionLabel>
    <LanguageRow {note} {locked} />
    <SectionLabel kind="panel" lang={langOf("editor.info.outline")}>{t("editor.info.outline")}</SectionLabel>
    {#each outline.headings as heading (heading.pos)}<ListRow onclick={() => go(heading.pos)}><span class="cut" style:padding-left="{(heading.level - Math.min(...outline.headings.map((item) => item.level))) * 12}px">{heading.text}</span></ListRow>{:else}<p class="q" lang={langOf("editor.info.outline.none")}>{t("editor.info.outline.none")}</p>{/each}
    <SectionLabel kind="panel" lang={langOf("editor.info.linked")}>{t("editor.info.linked")}</SectionLabel>
    {#if linked}
      {#each isAll ? linked : linked.slice(0, FIRST) as { page, count, excerpt } (page.id)}
        {const from = $derived(page.subjectId ? subjects.get(page.subjectId) : undefined)}
        <!-- The right-click menu of a page goes on this row (another step). -->
        <ListRow href={pageHref(page.id)} data-backlink={page.id}>{#if from}<SubjectTile subject={from} size={32} />{:else}<Icon name="page" />{/if}<span class="grow from"><span class="cut">{page.title.trim() || t("editor.untitled")}</span>{#if from}<small class="cut">{from.name}</small>{/if}{#if excerpt}<small class="around">{excerpt}</small>{/if}</span>{#if count > 1}<small class="num">{count}×</small>{/if}</ListRow>
      {:else}
        <p class="q" lang={langOf("editor.info.linked.none")}>{t("editor.info.linked.none")}</p>
      {/each}
      {#if !isAll && linked.length > FIRST}<Button kind="quiet" lang={langOf("today.due.all")} onclick={() => (isAll = true)}>{t("today.due.all", linked.length)}</Button>{/if}
    {/if}
    <SectionLabel kind="panel" lang={langOf("tasks.actions")}>{t("tasks.actions")}</SectionLabel>
    <Command icon="sidebar" aria-keyshortcuts={/Mac/.test(navigator.userAgent) ? "Meta+Shift+F" : "Control+Shift+F"} aria-pressed={focusMode.isOn} lang={langOf("editor.focus")} onclick={() => setFocusMode(!focusMode.isOn)}>{t("editor.focus")}</Command>
    <Command icon="print" aria-keyshortcuts={/Mac/.test(navigator.userAgent) ? "Meta+P" : "Control+P"} reason={note.editor ? undefined : locked && t(locked)} lang={langOf("formats.print")} onclick={() => printNote(note)}>{t("formats.print")}</Command>
    <Command icon="page" reason={note.editor ? undefined : locked && t(locked)} lang={langOf("formats.export")} onclick={() => exportMarkdown(note)}>{t("formats.export")}</Command>
  {/if}
</div>

<style>
  .tabs { display: flex; gap: 16px; border-bottom: 1px solid var(--line); padding: 2px 2px 11px; margin-bottom: 12px; font-size: 15px; }
  .tabs button { color: var(--pencil); font-weight: 500; white-space: nowrap; }
  .tabs button[aria-selected="true"] { color: var(--text); font-weight: 650; }
  h3 { font-size: 14px; font-weight: 650; letter-spacing: 0; margin: 16px 2px 8px; }
  .first { margin-top: 4px; }
  .hint { font-size: 12.5px; color: var(--pencil); margin: 0 2px 11px; }
  .item { display: flex; align-items: center; gap: 11px; width: 100%; min-height: 37px; padding: 4px 12px; border-radius: 12px; background: var(--pill); box-shadow: 0 0 0 1px var(--line); margin-bottom: 6px; font-weight: 500; }
  .item:hover { box-shadow: 0 0 0 1px var(--line2), var(--lift); }
  .item[aria-pressed="true"] { box-shadow: 0 0 0 2px var(--ink); }
  .item[aria-disabled="true"] { color: var(--pencil); box-shadow: 0 0 0 1px var(--line); }
  .item :global(svg) { color: var(--pencil); }
  .school > :global(svg) { color: var(--ink); }
  .papers { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .papers button { height: 84px; border-radius: 14px; box-shadow: 0 0 0 1px var(--line2); padding: 10px 12px; font-weight: 600; display: flex; align-items: flex-end; overflow-wrap: anywhere; }
  .papers button[aria-checked="true"] { box-shadow: 0 0 0 2px var(--ink); }
  .plain { background: var(--card); }
  .cream { background: var(--cream); }
  .tint { background: color-mix(in srgb, var(--s) 17%, var(--card)); }
  .dark { background: color-mix(in srgb, var(--s) 26%, #0c0c10); color: #fff; }
  .task { display: flex; gap: 10px; padding: 6px 0; overflow-wrap: anywhere; }
  .done { text-decoration: line-through; color: var(--pencil); }
  small { display: block; font-size: 12px; color: var(--pencil); }
  .from { min-width: 0; }
  .from > span { display: block; }
  /* Two lines of the text around the link. */
  .from .around { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; }
</style>
