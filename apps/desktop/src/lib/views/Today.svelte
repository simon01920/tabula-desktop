<script lang="ts">
  import { resolve } from "$app/paths";
  import type { LessonView } from "../bindings/LessonView";
  import { lessonDetail, library, pages, timetableWeek } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Details from "../shell/Details.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Cover from "../ui/Cover.svelte";
  import Icon from "../ui/Icon.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import ListRow from "../ui/ListRow.svelte";
  import PlusTile from "../ui/PlusTile.svelte";
  import ProgressBar from "../ui/ProgressBar.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate, formatDays, formatDuration, formatTime, upperFirst } from "./format";
  import LessonDetails from "./LessonDetails.svelte";
  import LessonRows from "./LessonRows.svelte";
  import { load } from "./load.svelte";
  import { newPage, pageHref, pageTexts } from "./pageActions.svelte";
  import PageList from "./PageList.svelte";
  import { sortPages } from "./pages.ts";
  import { examCommands, newPageCommand, pageItems, subjectCommands, lessonCommands, taskCommands } from "./menus";
  import { area, offer } from "../ui/offers";
  import { planner } from "./planner.svelte";
  import { homeworkQuery, roomText, rotationName } from "./texts";

  const view = $derived(shell.day);
  const week = load(() => timetableWeek(), 30_000);
  const data = $derived(view.data);
  // Before and after school the hero says what to bring to the next lesson.
  const nextId = $derived(data?.state === "beforeSchool" || data?.state === "afterSchool" ? data.next?.id : undefined);
  const nextDate = $derived(nextId ? data!.next!.date : undefined);
  const bring = load(async () => (nextId && nextDate ? (await lessonDetail(nextId, nextDate)).bringList : []), 60_000);
  const lessons = $derived(week.data?.week?.days.find((day) => day.date === data?.date)?.lessons ?? []);
  const earlier = $derived(lessons.filter((lesson) => data && lesson.end <= data.now));
  const held = $derived(lessons.filter((lesson) => lesson.status !== "cancelled"));
  const due = $derived(data ? planner.keep(data.tasksDueToday, (task) => task.group === "today") : []);
  let allDue = $state(false);
  let picked = $state<string>();
  const hero = $derived(data?.current ?? data?.next ?? null);
  const selected = $derived(
    data ? ([data.current, data.next, ...data.restOfToday, ...earlier].find((lesson) => lesson?.id === picked) ?? data.next ?? data.current) : null,
  );
  const time = (value: string) => formatTime(region(), value);
  // One character on a screen: none beside the header where the day itself shows one.
  const greets = $derived(data && data.state !== "noTimetable" && !((data.state === "dayOff" || data.state === "holiday") && !data.restOfToday.length));
  const greeting = $derived(data?.isEvening ? states.greetingEvening : states.greetingDay);
  const longDate = (date: string) => upperFirst(region(), formatDate(region(), date, { weekday: "long", day: "numeric", month: "long" }));
  const lasting = (ms: number) => formatDuration(region(), ms);
  const headers = {
    noTimetable: "today.empty.noTimetable.title",
    beforeSchool: "today.header.first",
    inLesson: "today.header.now",
    break: "today.header.break",
    afterSchool: "today.header.dayOver",
    dayOff: "today.header.free",
    holiday: "today.header.holiday",
  };
  const meta = $derived(
    [data?.rotation && rotationName(data.rotation), held.length && t("today.lessons", held.length, time(held.reduce((a, b) => (a.end > b.end ? a : b)).endTime))]
      .filter(Boolean)
      .join(", "),
  );
  /** When a lesson is, in words: now, next, over, or its day. */
  function when(lesson: LessonView) {
    if (lesson.id === data!.current?.id) return [t("today.header.now"), t("widget.countdown.leftPhrase", lasting(data!.remainingMs ?? 0))].join(", ");
    if (lesson.date !== data!.date) return longDate(lesson.date);
    if (lesson.id === data!.next?.id && data!.untilNextMs !== null) return [t("today.header.next"), t("widget.countdown.inPhrase", lasting(data!.untilNextMs))].join(", ");
    return longDate(lesson.date);
  }
  function note(lesson: LessonView) {
    if (lesson.status !== "scheduled") return kindName("lesson.status", lesson.status);
    if (lesson.id === data!.next?.id && data!.untilNextMs !== null) return when(lesson);
    if (lesson.openTasks) return t("lesson.badge.tasks", lesson.openTasks);
    return lesson.periodNumber !== null ? t("timetable.detail.period", lesson.periodNumber) : (lesson.periodLabel ?? "");
  }
  const notes = load(() => pages({ kind: "library" }), 30_000);
  const texts = pageTexts();
  const everything = load(library, 60_000);
  const subjects = $derived(new Map(everything.data?.subjects.map((item) => [item.subject.id, item.subject])));
  const byEdit = $derived(sortPages(notes.data?.pages ?? [], "updated"));
  const recent = $derived(byEdit.slice(0, 5));
  const latest = (subjectId: string) => byEdit.find((item) => item.subjectId === subjectId);
  /** "Open notes" never makes a page (EDITOR §2): the subject's last one, else the subject. */
  const notesOf = (subjectId: string) => (latest(subjectId) ? pageHref(latest(subjectId)!.id) : resolve("/subject/[id]", { id: subjectId }));
  function pick(lesson: LessonView) {
    picked = lesson.id;
    if (!shell.inspectorOpen) shell.toggleInspector();
  }
</script>

<svelte:head><title>{t("shell.tab.today")} – Tabula</title></svelte:head>

<div class="pad" {@attach area(() => [newPageCommand()])}>
  <div class="head">
    <PlusTile onclick={() => newPage()} label={t("nav.newPage")} lang={langOf("nav.newPage")} />
    <h1>{data ? longDate(data.date) : t("shell.tab.today")}</h1>
    {#if meta}<p class="meta num" lang={langOf("today.lessons")}>{meta}</p>{/if}
    {#if greets}<span class={["greeting", { alone: !meta }]}><Character {...greeting} size={64} still /></span>{/if}
  </div>
  {#if view.error}<Failure error={view.error} />{/if}

  {#if data?.state === "noTimetable"}
    <Card><div class="blank"><Character {...states.firstStart} /><h2>{t("today.empty.noTimetable.title")}</h2><p class="q">{t("today.empty.noTimetable.message")}</p></div></Card>
  {:else if data}
    <Card data-state={data.state} aria-label={t(headers[data.state])}>
      <div class={["hero", { plain: !hero }]} {@attach offer(() => (hero ? lessonCommands(hero) : [newPageCommand()]))}>
        <div class="left">
          <p class="until num">
            {#if data.state === "inLesson" && data.current}
              <span class="now">{t("now.marker")}</span><span>{t("today.hero.until", time(data.current.endTime))}</span>
            {:else}
              <span lang={langOf(headers[data.state])}>{data.holidayName ?? t(headers[data.state])}</span>
            {/if}
          </p>
          {#if hero}
            <div class="title">
              <SubjectTile subject={hero.subject} size={46} />
              <div class="grow">
                <h2><button type="button" onclick={() => pick(hero)}>{hero.subject.name}</button></h2>
                <p class="where">
                  {#if hero.room}<span>{roomText(hero.room)}</span>{/if}
                  {#if hero.teacher}<span class="cut">{hero.teacher}</span>{/if}
                  {#if hero.periodNumber !== null}<span class="period">{t("timetable.detail.period", hero.periodNumber)}</span>{/if}
                </p>
              </div>
            </div>
            {#if bring.data?.length}<p class="bring q">{t("today.hero.bring", bring.data.join(", "))}</p>{/if}
            <div class="clock num">
              <p>
                <strong>
                  {#if data.state === "inLesson"}{upperFirst(region(), t("widget.countdown.leftPhrase", lasting(data.remainingMs ?? 0)))}
                  {:else if hero.date === data.date && data.untilNextMs !== null}{upperFirst(region(), t("widget.countdown.inPhrase", lasting(data.untilNextMs)))}
                  {:else}{longDate(hero.date)}{/if}
                </strong>
                <span class="q" lang={langOf("today.timeRange")}>{t("today.timeRange", time(hero.startTime), time(hero.endTime))}</span>
              </p>
              {#if data.state === "inLesson"}<ProgressBar value={data.progress ?? 0} label={t("today.header.timeLeft")} />{/if}
            </div>
            <div class="actions">
              <Button kind="primary" lang={langOf("today.openNotes")} href={notesOf(hero.subject.id)}>{t("today.openNotes")}</Button>
              <Button icon="tasks" lang={langOf("today.addHomework")} href="{resolve('/tasks')}{homeworkQuery(hero, data.now)}">{t("today.addHomework")}</Button>
            </div>
          {:else}
            <p class="q">{t("today.header.nothingAhead")}</p>
          {/if}
        </div>
        {#if hero}<div class="cover" {@attach offer(() => (latest(hero.subject.id) ? pageItems(latest(hero.subject.id)!, notes.data?.pages ?? []) : subjectCommands(hero.subject.id)))}>{#if latest(hero.subject.id)}{const last = $derived(latest(hero.subject.id)!)}<Cover subject={hero.subject} flush href={pageHref(last.id)} title={last.title.trim() || t("editor.untitled")} text={texts.current.get(last.id)} paper={last.paper} />{:else}<Cover subject={hero.subject} flush onclick={() => newPage({ subjectId: hero.subject.id })} />{/if}</div>{/if}
      </div>
    </Card>

    <div class="columns">
      <section class="rest">
        <SectionLabel>{t("today.section.restOfToday")}{#snippet action()}<a class="link" href={resolve("/timetable")}>{t("shell.tab.timetable")}</a>{/snippet}</SectionLabel>
        {#if data.restOfToday.length}<LessonRows lessons={data.restOfToday} selected={selected?.id} {note} onpick={pick} />
        {:else if data.state === "dayOff" || data.state === "holiday"}<div class="free"><Character {...states.todayNoLessons} /><p class="q">{t("today.header.free")}</p></div>
        {:else}<p class="q">{t("today.header.dayOver")}</p>{/if}
        {#if earlier.length}
          <details><summary><Icon name="forward" />{t("today.section.earlier")}</summary><LessonRows lessons={earlier} selected={selected?.id} {note} onpick={pick} /></details>
        {/if}
      </section>
      <section class="due">
        <SectionLabel>{t("today.section.dueToday")}{#snippet action()}<a class="link" lang={langOf("today.allTasks")} href={resolve("/tasks")}>{t("today.allTasks")}</a>{/snippet}</SectionLabel>
        <ul>
          {#each due.slice(0, allDue ? undefined : 5) as task, index (task.id)}
            <li class={["task", { done: planner.isDone(task) }]} {@attach offer(() => taskCommands(task, { at: index, onopen: true }))}>
              <Checkbox label={task.title} checked={planner.isDone(task)} onchange={() => planner.toggle(task, index)} />
              <span class="grow">
                <a href="{resolve('/tasks')}?task={task.id}">{task.title}</a>
                <small class="num">
                  {[
                    task.dueTime && (task.studyStart ? t("today.timeRange", time(task.studyStart), time(task.dueTime)) : time(task.dueTime)),
                    task.subtasksTotal && t("today.steps", task.subtasksDone, task.subtasksTotal),
                    task.subject?.name ?? t("today.noSubject"),
                  ].filter(Boolean).join(", ")}
                </small>
              </span>
              {#if task.subject}<SubjectTile subject={task.subject} />{/if}
            </li>
          {:else}
            <li class="q none" lang={langOf("today.due.none")}>{t("today.due.none")}</li>
          {/each}
        </ul>
        {#if due.length > 5 && !allDue}
          <Button kind="quiet" lang={langOf("today.due.all")} onclick={() => (allDue = true)}>{t("today.due.all", due.length)}</Button>
        {/if}
        {#if data.overdueCount}
          <div class="overdue"><ListRow href="{resolve('/tasks')}?group=overdue"><span class="sign"><Icon name="warning" /></span><span class="grow">{t("today.tasks.overdueRow", data.overdueCount)}</span><Icon name="forward" /></ListRow></div>
        {/if}
        {#if data.nextExam && data.nextExam.daysUntil <= 14}
          {const exam = $derived(data.nextExam)}
          <div class="next"><SectionLabel>{t("today.section.nextExam")}</SectionLabel></div>
          <Card href={resolve("/exams")} {@attach offer(() => examCommands(exam))}>
            <div class="exam">
              {#if exam.subject}<SubjectTile subject={exam.subject} size={32} />{:else}<Icon name="exams" size={20} />{/if}
              <span class="grow"><strong>{exam.title}</strong><small class="num">{[formatDate(region(), exam.date, { weekday: "short", day: "numeric", month: "long" }), exam.startTime && time(exam.startTime)].filter(Boolean).join(", ")}</small></span>
              <strong class="num">{formatDays(region(), exam.daysUntil)}</strong>
            </div>
          </Card>
        {/if}
      </section>
    </div>

    <SectionLabel lang={langOf("today.recent")}>{t("today.recent")}{#snippet action()}<a class="link" lang={langOf("nav.allNotes")} href={resolve("/notes")}>{t("nav.allNotes")}</a>{/snippet}</SectionLabel>
    {#if recent.length}
      <PageList pages={recent} all={notes.data?.pages ?? []} layout="list" texts={texts.current} {subjects} />
    {:else}
      <Card>
        <div class="blank">
          <span class="q"><Icon name="notes" size={24} /></span>
          <p class="q" lang={langOf("today.recent.none")}>{t("today.recent.none")}</p>
          <Button icon="plus" lang={langOf("nav.newPage")} onclick={() => newPage()}>{t("nav.newPage")}</Button>
        </div>
      </Card>
    {/if}
  {/if}
</div>

{#if data && selected}
  <Details><LessonDetails lesson={selected} line={when(selected)} /></Details>
{/if}

<style>
  .free { display: grid; justify-items: center; gap: 10px; padding: 16px; text-align: center; }
  .head { display: flex; align-items: center; gap: 14px; margin: 6px 0 16px; container: today-head / inline-size; }
  h1 { font-size: 32px; font-weight: 700; letter-spacing: -0.03em; line-height: 1.15; }
  .meta { color: var(--pencil); margin-left: auto; align-self: flex-end; padding-bottom: 4px; text-align: right; }

  /* 64 px counted as 36, less than the row: it reaches into the row's margins, so that the lessons stay where they are. */
  .greeting { display: grid; margin-block: -14px; }
  .alone { margin-left: auto; }
  /* Narrower, and a long date beside the fox would break the facts into more lines than without it. */
  @container today-head (max-width: 799px) { .greeting { display: none; } }
  .hero { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(240px, 1fr); overflow: hidden; height: 262px; border-radius: 22px; }
  .plain { grid-template-columns: 1fr; height: auto; }
  .pad > :global([data-state]) { border-radius: 22px; }
  .left { padding: 22px 24px; display: flex; flex-direction: column; min-width: 0; }
  .cover { min-width: 0; overflow: hidden; }
  .until { display: flex; align-items: center; gap: 10px; font-weight: 500; min-height: 22px; }
  .title { display: flex; gap: 14px; align-items: center; margin-top: 16px; }
  .title h2 { font-size: 21px; letter-spacing: -0.025em; }
  .title button { font: inherit; letter-spacing: inherit; border-radius: 6px; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .title button:hover { text-decoration: underline; text-decoration-thickness: 1px; text-underline-offset: 3px; }
  .where { display: flex; gap: 16px; color: var(--pencil); margin-top: 2px; white-space: nowrap; }
  .bring { margin-top: 8px; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 1; line-clamp: 1; overflow: hidden; }
  .clock { margin-top: auto; }
  .clock p { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; margin-bottom: 7px; }
  .clock strong { font-size: 17px; font-weight: 600; }
  .clock p > span { white-space: nowrap; }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 18px; }

  .columns { display: grid; grid-template-columns: minmax(0, 1.5fr) minmax(240px, 1fr); gap: 0 28px; }
  .columns > section { min-width: 0; }
  small { display: block; font-size: 12px; color: var(--pencil); font-weight: 400; }
  details { margin-top: 4px; }
  summary { display: inline-flex; align-items: center; gap: 6px; color: var(--pencil); font-size: 13px; height: 26px; list-style: none; border-radius: 8px; }
  summary:hover { color: var(--text); }
  details[open] > summary > :global(svg) { transform: rotate(90deg); }

  .task { display: flex; align-items: center; gap: 10px; padding: 6px 0; min-height: 36px; overflow-wrap: anywhere; }
  .task a:hover { text-decoration: underline; text-underline-offset: 3px; }
  .task.done a { text-decoration: line-through; color: var(--pencil); }
  .none { padding: 6px 0; }
  .overdue { color: var(--red); }
  .sign { width: 18px; display: grid; place-items: center; }
  .next > :global(div) { margin-top: 12px; }
  .exam { display: flex; gap: 12px; align-items: center; padding: 12px 14px; }
  .exam strong { font-weight: 600; }
  .exam > strong { white-space: nowrap; }
  .blank { display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; gap: 8px; min-height: 154px; padding: 16px; }
  .blank h2 { font-size: 17px; }

  @media (max-width: 1179px) {
    h1 { font-size: 27px; }
    .hero { height: 236px; }
    .title h2 { font-size: 18px; }
    .period { display: none; }
    .left { padding: 18px 20px; }
    .actions { margin-top: 14px; }
  }
  @media (max-width: 760px) {
    .hero { grid-template-columns: 1fr; height: auto; }
    .cover { height: 170px; }
    .clock { margin-top: 22px; }
    .columns { grid-template-columns: 1fr; }
    /* One column in the order of the phone: now, due, rest of the day. */
    .due { order: -1; }
  }
  @media (max-width: 599px) {
    .head { flex-wrap: wrap; gap: 8px 12px; }
    h1 { font-size: 22px; flex: 1; }
    .meta { width: 100%; text-align: left; padding: 0; }
  }
</style>
