<script lang="ts">
  import { goto } from "$app/navigation";
  import { importMarkdown } from "../formats/ui.ts";
  import { resolve } from "$app/paths";
  import type { ExamView } from "../bindings/ExamView";
  import type { LessonView } from "../bindings/LessonView";
  import type { LibrarySubject } from "../bindings/LibrarySubject";
  import type { SubjectInput } from "../bindings/SubjectInput";
  import type { TaskView } from "../bindings/TaskView";
  import { deleteTask, exams, library, pages, subjectForm, tasks, timetableWeek } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Details from "../shell/Details.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Cover from "../ui/Cover.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";
  import ListRow from "../ui/ListRow.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import SplitButton from "../ui/SplitButton.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import Failure from "./Failure.svelte";
  import { addDays, formatDate, formatDays, formatDuration, formatTime } from "./format";
  import { load } from "./load.svelte";
  import { arrows } from "./nav";
  import { newPage, pageTexts } from "./pageActions.svelte";
  import PageList from "./PageList.svelte";
  import { sortPages } from "./pages.ts";
  import { planner } from "./planner.svelte";
  import SubjectDialog from "./SubjectDialog.svelte";
  import TaskRow from "./TaskRow.svelte";
  import { examCommands, lessonCommands, subjectCommands, taskCommands, command } from "./menus";
  import { area, offer } from "../ui/offers";
  import { dayText, periodText, roomText } from "./texts";

  let { found }: { found: LibrarySubject } = $props();
  const subject = $derived(found.subject);
  const id = $derived(subject.id);
  const today = $derived(shell.day.data?.date);
  const now = $derived(shell.day.data?.now ?? 0);

  // The lessons around today; "earlier" looks further back.
  let back = $state(4);
  const weeks = load(async () => {
    if (!today) return;
    const [from, until, timetable] = [back, 3, found.timetableId];
    const answers = await Promise.all(Array.from({ length: from + until }, (_, index) => timetableWeek(addDays(today, (index - from) * 7), timetable)));
    return answers.flatMap((answer) => answer.week?.days.flatMap((day) => day.lessons) ?? []);
  }, 60_000);
  const lessons = $derived(weeks.data?.filter((lesson) => lesson.subject.id === id) ?? []);
  const next = $derived(lessons.filter((lesson) => lesson.start > now && lesson.status !== "cancelled").slice(0, 2));
  const missed = $derived(lessons.filter((lesson) => lesson.badges.includes("absent")).toReversed().slice(0, 3));
  const types = $derived([...new Set(lessons.map((lesson) => lesson.lessonType).filter((type) => type !== null))]);

  const list = load(() => tasks(id), 30_000);
  const open = $derived(planner.keep(list.data?.groups.flatMap((group) => group.tasks) ?? [], (task) => task.completedAt === null && task.subject?.id === id));
  const coming = load(() => exams(), 60_000);
  const ahead = $derived.by(() => {
    if (!coming.data) return [];
    const all = [coming.data.next, ...[...coming.data.periods, ...coming.data.weeks].flatMap((group) => group.exams)];
    return all.filter((exam): exam is ExamView => exam?.subject?.id === id && !exam.completed).sort((a, b) => a.daysUntil - b.daysUntil);
  });
  const past = $derived(coming.data?.history.filter((exam) => exam.subject?.id === id) ?? []);
  const all = load(library, 60_000);
  // The same subject in another school year.
  const earlier = $derived(all.data?.subjects.filter((item) => item.timetableId !== found.timetableId && item.subject.name === subject.name) ?? []);

  let tab = $state("pages");
  let newestFirst = $state(true);
  const layouts = ["grid", "preview", "list"] as const;
  // svelte-ignore state_referenced_locally (the page starts anew for another subject)
  const place = "subject.view." + found.subject.id;
  let layout = $state(layouts.find((name) => name === localStorage.getItem(place)) ?? "grid");
  const tabs = $derived<{ value: string; text: string; lang?: string; icon: IconName; count?: number }[]>([
    { value: "pages", text: t("subject.pages"), lang: langOf("subject.pages"), icon: "list" },
    ...(types.length > 1 ? types.map((type) => ({ value: type, text: kindName("lessonType", type), icon: "lab" as const })) : []),
    { value: "homework", text: t("tasks.kind.homework"), icon: "tasks", count: open.filter((task) => !planner.isDone(task)).length },
    { value: "exams", text: t("exams.title"), icon: "exams", count: ahead.length },
    { value: "lessons", text: t("subject.lessons"), lang: langOf("subject.lessons"), icon: "timetable" },
  ]);
  const dated = $derived.by(() => {
    const some = tab === "pages" ? lessons.filter((lesson) => lesson.start <= now).slice(-6).concat(next.slice(0, 1)) : tab === "lessons" ? lessons : lessons.filter((lesson) => lesson.lessonType === tab);
    return newestFirst ? some.toReversed() : some;
  });

  const notes = load(() => pages({ kind: "library" }), 30_000);
  const texts = pageTexts();
  const own = $derived(sortPages(notes.data?.pages.filter((item) => item.subjectId === id) ?? [], "updated", !newestFirst));
  const create = () => newPage({ subjectId: id });

  let editing = $state.raw<SubjectInput>();
  const edit = () => subjectForm(id).then((form) => (editing = form), planner.fail);
  const remove = (task: TaskView) => planner.act(() => deleteTask(task.id));
  const openTask = (task: TaskView) => goto(resolve(`/tasks?task=${task.id}`));
  const longDate = (date: string) => formatDate(region(), date, { day: "numeric", month: "long", year: "numeric" });
  const asked = $derived(`new=homework&subject=${id}`);
  function stateOf(lesson: LessonView) {
    if (lesson.status === "cancelled") return t("lesson.status.cancelled");
    if (lesson.badges.includes("absent")) return t("lesson.badge.absent");
    if (lesson.start > now && lesson.id === next[0]?.id) return t("today.header.nextLesson");
    return lesson.status === "scheduled" ? "" : kindName("lesson.status", lesson.status);
  }
</script>

<svelte:head><title>{subject.name} – Tabula</title></svelte:head>

{#snippet lessonRows()}
  <ul {@attach arrows}>
    {#each dated as lesson, index (lesson.id)}
      {const note = $derived(stateOf(lesson))}
      <li {@attach offer(() => lessonCommands(lesson))}><a class={["row", { cancelled: lesson.status === "cancelled" }]} data-cell="{index},0,1,1" href={resolve(`/timetable?date=${lesson.date}&lesson=${encodeURIComponent(lesson.id)}`)}>
        <Icon name={lesson.badges.includes("absent") ? "absences" : lesson.status === "cancelled" ? "close" : "clock"} size={18} />
        <strong class="cut">{[dayText(lesson.date, today, { weekday: "long" }), periodText(lesson) || formatTime(region(), lesson.startTime)].join(", ")}</strong>
        {#if note}<span class="tag">{note}</span>{/if}
        <span class="grow"></span>
        <time class="num" datetime={lesson.date}>{longDate(lesson.date)}</time>
      </a></li>
    {/each}
  </ul>
{/snippet}

{#snippet examRows(items: ExamView[])}
  {#each items as exam (exam.id)}
    <a class="row" href="{resolve('/exams')}?exam={exam.id}" {@attach offer(() => examCommands(exam))}>
      <Icon name="exams" size={18} /><strong class="cut">{exam.title}</strong>
      <span class="tag">{exam.daysUntil >= 0 && !exam.completed ? formatDays(region(), exam.daysUntil) : t("exams.status.done")}</span>
      <span class="grow"></span><time class="num" datetime={exam.date}>{longDate(exam.date)}</time>
    </a>
  {/each}
{/snippet}

<div class="pad" {@attach area(() => subjectCommands(id, false))}>
  <div class="top" {@attach offer(() => subjectCommands(id, false))}>
    <SubjectTile {subject} size={46} />
    <h1>{subject.name}</h1>
    <Button kind="icon" icon="edit" label={t("subject.edit")} lang={langOf("subject.edit")} onclick={edit} />
    <p>{#if found.teacher}<span>{found.teacher}</span>{/if}{#if found.room}<span>{roomText(found.room)}</span>{/if}</p>
  </div>
  <div class="page-tools subject">
    <Segmented tabs label={subject.name} options={tabs} value={tab} onpick={(value) => (tab = value)} />
    <span class="grow"></span>
    <div class="buttons">
      {#if tab !== "homework" && tab !== "exams"}<Button kind="icon" icon="sort" label={t(newestFirst ? "list.oldestFirst" : "list.newestFirst")} lang={langOf("list.newestFirst")} onclick={() => (newestFirst = !newestFirst)} />{/if}
      {#if tab === "pages"}
        <Segmented
          icons
          label={t("subject.layout")}
          options={[{ value: "grid", icon: "cards", text: t("timetable.view.grid") }, { value: "preview", icon: "preview", text: t("subject.layout.preview"), lang: langOf("subject.layout.preview") }, { value: "list", icon: "list", text: t("timetable.view.list"), lang: langOf("timetable.view.list") }]}
          value={layout}
          onpick={(value) => { layout = value; localStorage.setItem(place, value); }}
        />
      {/if}
      <SplitButton onclick={create}>
        {#snippet menu(close)}
          <MenuItem icon="page" lang={langOf("nav.newPage")} onpick={() => { close(); create(); }}>{t("nav.newPage")}</MenuItem>
          <MenuItem icon="page" lang={langOf("formats.import")} onpick={() => { close(); importMarkdown(id); }}>{t("formats.import")}</MenuItem>
          <MenuItem icon="tasks" onpick={() => { close(); goto(resolve(`/tasks?${asked}`)); }}>{t("tasks.kind.homework")}</MenuItem>
          <MenuItem icon="exams" onpick={() => { close(); goto(resolve(`/exams?new=exam&subject=${id}`)); }}>{t("lesson.badge.exam")}</MenuItem>
        {/snippet}
      </SplitButton>
    </div>
  </div>
  {#if weeks.error ?? list.error ?? coming.error ?? shell.day.error}<Failure error={(weeks.error ?? list.error ?? coming.error ?? shell.day.error)!} />{/if}

  {#if tab === "homework"}
    <ul class="tasks" {@attach arrows}>
      {#each open as task, index (task.id)}<TaskRow {task} today={today ?? ""} at={index} cell="{index},0,1,1" bare onpick={openTask} ondelete={remove} />{/each}
    </ul>
    {#if !open.length && list.data}<p class="q none" lang={langOf("subject.homework.none")}>{t("subject.homework.none")}</p>{/if}
    <a class="row add" href={resolve(`/tasks?${asked}`)} lang={langOf("today.addHomework")}><Icon name="plus" size={18} />{t("today.addHomework")}</a>
  {:else if tab === "exams"}
    {@render examRows(ahead)}
    {#if !ahead.length && coming.data}<p class="q none">{t("exams.empty.upcoming.title")}</p>{/if}
    {#if past.length}<SectionLabel>{t("exams.segment.history")}</SectionLabel>{@render examRows(past)}{/if}
  {:else if tab === "pages"}
    {#if notes.error}<Failure error={notes.error} />{/if}
    {#if own.length}
      <PageList pages={own} all={notes.data?.pages ?? []} {layout} texts={texts.current} subjects={new Map([[id, subject]])} bare />
    {:else if !notes.data}
      {#if !notes.error}<div class="loading" aria-busy="true"><span></span><span></span><span></span></div>{/if}
    {:else if layout === "list"}
      <p class="row blank"><Icon name="page" size={18} /><span class="cut" lang={langOf("today.page.none")}>{t("today.page.none")}</span></p>
    {:else}
      <div class={layout}><Cover {subject} height={layout === "grid" ? 286 : 318} onclick={create} /></div>
    {/if}
    {#if layout === "list" || own.length}
      <button type="button" class="row add" lang={langOf("nav.newPage")} onclick={create}><Icon name="plus" size={18} />{t("nav.newPage")}</button>
    {/if}
    {#if dated.length && notes.data && !own.length}
      <SectionLabel lang={langOf("subject.lessons")}>{t("subject.lessons")}{#snippet action()}<button type="button" class="link" lang={langOf("subject.lessons.all")} onclick={() => (tab = "lessons")}>{t("subject.lessons.all")}</button>{/snippet}</SectionLabel>
      {@render lessonRows()}
    {/if}
  {:else}
    {@render lessonRows()}
    {#if !dated.length && weeks.data}<p class="q none">{t("timetable.empty.noLessons.title")}</p>{/if}
    <div class="more"><Button kind="quiet" icon="clock" lang={langOf("subject.lessons.earlier")} onclick={() => (back += 4)}>{t("subject.lessons.earlier")}</Button></div>
  {/if}

  {#if earlier.length && tab === "pages"}
    <SectionLabel lang={langOf("nav.years.none")}>{t("nav.years.none")}</SectionLabel>
    {#each earlier as item (item.subject.id)}
      <a class="row" href={resolve("/subject/[id]", { id: item.subject.id })}><Icon name="year" size={18} /><strong class="cut">{item.subject.name}</strong><span class="grow"></span><span class="q">{all.data?.timetables.find((timetable) => timetable.id === item.timetableId)?.name}</span></a>
    {/each}
  {/if}
</div>

<Details>
  <h2 lang={langOf("subject.atSchool")}>{t("subject.atSchool")}</h2>
  <SectionLabel kind="panel" lang={langOf("subject.lessons")}>{t("subject.lessons")}</SectionLabel>
  {#each next as lesson, index (lesson.id)}
    <div class="line" {@attach offer(() => lessonCommands(lesson, [command("subject.prepare", "page", create)]))}>
      <Icon name={index ? "calendar" : "clock"} />
      <span class="grow">{[dayText(lesson.date, today, lesson.start - now < 6 * 86_400_000 ? { weekday: "long" } : undefined), periodText(lesson)].filter(Boolean).join(", ")}<small class="num">{index ? t("today.page.none") : [formatTime(region(), lesson.startTime), lesson.room && roomText(lesson.room)].filter(Boolean).join(", ")}</small></span>
      {#if !index && lesson.start - now < 86_400_000}<span class="tag num">{t("widget.countdown.inPhrase", formatDuration(region(), lesson.start - now))}</span>
      {:else}<button type="button" class="link" lang={langOf("subject.prepare")} onclick={create}>{t("subject.prepare")}</button>{/if}
    </div>
  {:else}
    {#if weeks.data}<p class="q">{t("today.header.nothingAhead")}</p>{/if}
  {/each}
  {#each missed as lesson (lesson.id)}
    <div class="line" {@attach offer(() => lessonCommands(lesson, [command("absences.catchUp", "page", create)]))}><Icon name="absences" /><span class="grow">{dayText(lesson.date, today)}<small lang={langOf("subject.absent")}>{t("subject.absent")}</small></span><button type="button" class="link" lang={langOf("absences.catchUp")} onclick={create}>{t("absences.catchUp")}</button></div>
  {/each}
  {#if open.length}
    <SectionLabel kind="panel">{t("tasks.kind.homework")}</SectionLabel>
    {#each open.slice(0, 4) as task, index (task.id)}
      <div class={["line", { done: planner.isDone(task) }]} {@attach offer(() => taskCommands(task, { at: index, onopen: true }))}>
        <Checkbox label={task.title} checked={planner.isDone(task)} onchange={() => planner.toggle(task, index)} />
        <span class="grow"><a href="{resolve('/tasks')}?task={task.id}">{task.title}</a>{#if task.dueDate}<small class={["num", { late: task.group === "overdue" }]}>{dayText(task.dueDate, today)}</small>{/if}</span>
      </div>
    {/each}
  {/if}
  {#if ahead[0]}
    <SectionLabel kind="panel">{t("lesson.badge.exam")}</SectionLabel>
    <ListRow href="{resolve('/exams')}?exam={ahead[0].id}" {@attach offer(() => examCommands(ahead[0]))}>
      <span class="exam">
        <span class="first"><span>{ahead[0].title}</span><span class="num">{formatDays(region(), ahead[0].daysUntil)}</span></span>
        <small class="num">{[dayText(ahead[0].date), ahead[0].startTime && formatTime(region(), ahead[0].startTime)].filter(Boolean).join(", ")}</small>
        {#if ahead[0].topics.length}<span class="topics">{t("exams.detail.topics")}: {ahead[0].topics.join(", ")}</span>{/if}
      </span>
    </ListRow>
  {/if}
</Details>
{#if editing}<SubjectDialog {id} opened={editing} onclose={() => (editing = undefined)} />{/if}

<style>
  .top { display: flex; align-items: center; gap: 14px; margin: 6px 0 14px; }
  h1 { font-size: 34px; font-weight: 700; letter-spacing: -0.035em; line-height: 1.15; overflow-wrap: anywhere; min-width: 0; }
  .top > :global(.icon) { margin-left: -6px; }
  .top p { color: var(--pencil); margin-left: auto; display: flex; gap: 16px; align-self: flex-end; padding-bottom: 5px; white-space: nowrap; }
  .subject { padding: 2px 0; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(206px, 1fr)); gap: 20px; }
  .preview { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; }

  .row { display: flex; align-items: center; gap: 11px; min-height: 38px; padding: 0 12px; margin: 0 -12px; border-radius: 12px; }
  .row:hover { background: var(--hover); }
  .row:focus-visible { outline-offset: -2px; }
  .row > :global(svg) { color: var(--pencil); }
  .row strong { font-weight: 600; }
  .row time { color: var(--pencil); min-width: 96px; text-align: right; flex: none; }
  .row.cancelled strong { text-decoration: line-through; color: var(--pencil); }
  .add, .blank { color: var(--pencil); }
  .add { width: calc(100% + 24px); text-align: left; }
  .loading { display: grid; gap: 8px; }
  .loading span { height: 38px; border-radius: 12px; background: var(--nested); }
  .blank:hover { background: none; }
  .none { padding: 8px 0; }
  .more { margin: 6px -10px 0; }

  h2 { font-size: 16px; }
  .line { display: flex; align-items: center; gap: 10px; padding: 6px 0; min-height: 36px; overflow-wrap: anywhere; }
  .line > :global(svg) { color: var(--pencil); }
  .line a:hover { text-decoration: underline; text-underline-offset: 3px; }
  small { display: block; font-size: 12px; color: var(--pencil); }
  .late { color: var(--red); }
  .done a { text-decoration: line-through; color: var(--pencil); }
  .exam { display: block; width: 100%; background: var(--card); border-radius: 18px; box-shadow: 0 0 0 1px var(--line), var(--lift); padding: 14px 15px; }
  .first { display: flex; justify-content: space-between; gap: 10px; font-weight: 600; }
  .topics { display: block; margin-top: 8px; font-size: 13px; }
  .preview :global(.cover), .grid :global(.cover) { min-width: 0; }

  @media (max-width: 1179px) { .top p { display: none; } }
  @media (max-width: 859px) { .preview { grid-template-columns: 1fr 1fr; } }
  @media (max-width: 599px) { h1 { font-size: 24px; } .preview { grid-template-columns: 1fr; } }
</style>
