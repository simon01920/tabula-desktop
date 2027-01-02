<script lang="ts">
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import type { CalendarImport } from "../bindings/CalendarImport";
  import type { CreditsView } from "../bindings/CreditsView";
  import type { ExamInput } from "../bindings/ExamInput";
  import type { ExamView } from "../bindings/ExamView";
  import type { GradeInput } from "../bindings/GradeInput";
  import type { StudyPlanAnswer } from "../bindings/StudyPlanAnswer";
  import { exams, gradeForm, library, studyPlan, studySessions, tasks } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Details from "../shell/Details.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import Chip from "../ui/Chip.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Cover from "../ui/Cover.svelte";
  import Icon from "../ui/Icon.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import MenuItem from "../ui/MenuItem.svelte";
  import Month from "../ui/Month.svelte";
  import PlusTile from "../ui/PlusTile.svelte";
  import Popover from "../ui/Popover.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import SplitButton from "../ui/SplitButton.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { gradedExams } from "./asks";
  import { chooseCalendar } from "./calendar";
  import CalendarDialog from "./CalendarDialog.svelte";
  import DateTile from "./DateTile.svelte";
  import ExamDialog from "./ExamDialog.svelte";
  import ExamPage from "./ExamPage.svelte";
  import Failure from "./Failure.svelte";
  import { addDays, formatDate, formatDays, formatHundredths, formatTime, upperFirst } from "./format";
  import GradeDialog from "./GradeDialog.svelte";
  import { load } from "./load.svelte";
  import { command, examCommands, gradeAsk, taskCommands } from "./menus";
  import { area, offer } from "../ui/offers";
  import { newPage } from "./pageActions.svelte";
  import { arrows } from "./nav";
  import { planner } from "./planner.svelte";
  import StudyPlanDialog from "./StudyPlanDialog.svelte";
  import { dayText, roomText } from "./texts";

  const views = ["upcoming", "past", "grades"] as const;
  type View = (typeof views)[number];
  const asked = $derived(page.url.searchParams);
  const view = $derived(views.find((name) => name === asked.get("view")) ?? "upcoming");
  let period = $state<"term" | "schoolYear" | "all">("term");
  let subject = $state("");
  let creating = $state.raw<ExamInput>();

  let grading = $state.raw<{ id?: string; form: GradeInput; finishes?: boolean }>();
  let importing = $state.raw<CalendarImport>();
  const imported = (isNew: boolean, date?: string) => {
    if (isNew) void goto(resolve(date ? `/timetable?date=${date}` : "/timetable"));
  };
  let planning = $state.raw<{ exam: ExamView; first: StudyPlanAnswer; hasOpen: boolean }>();

  const answer = load(() => exams(period));
  // The first grade of an exam counts here.
  const graded = load(gradedExams, 300_000);
  const gradeOf = (exam: ExamView) => graded.data?.find((item) => item.form.examId === exam.id);
  const all = load(library, 60_000);
  const revision = load(() => tasks(undefined, "study"), 30_000);
  /** Empty until the day is known, and when it cannot be read. */
  const today = $derived(shell.day.data?.date ?? "");
  const data = $derived(answer.data);
  const timetableId = $derived(all.data?.activeTimetableId ?? null);
  const subjects = $derived(all.data?.subjects.filter((item) => item.timetableId === timetableId).map((item) => item.subject) ?? []);

  const ofSubject = (exam: ExamView) => !subject || exam.subject?.id === subject;
  const others = $derived(data ? [...data.periods, ...data.weeks].flatMap((group) => group.exams) : []);
  const next = $derived(data?.next && ofSubject(data.next) ? data.next : undefined);
  /** First what comes within two weeks, then by month; an exam period keeps its name. */
  const groups = $derived.by(() => {
    const found: Record<string, ExamView[]> = {};
    const put = (title: string, exam: ExamView) => (found[title] ??= []).push(exam);
    for (const item of data?.periods ?? []) {
      const title = `${item.name ?? t("exams.period.derived")}, ${t("today.timeRange", formatDate(region(), item.start, { day: "numeric", month: "short" }), formatDate(region(), item.end, { day: "numeric", month: "short" }))}`;
      for (const exam of item.exams.filter(ofSubject)) put(title, exam);
    }
    for (const exam of (data?.weeks ?? []).flatMap((item) => item.exams).filter(ofSubject)) {
      put(exam.daysUntil <= 14 ? t("exams.soon") : upperFirst(region(), formatDate(region(), exam.date, { month: "long" })), exam);
    }
    return Object.entries(found);
  });
  const past = $derived(data?.history.filter(ofSubject) ?? []);
  const averages = $derived(data?.grades.subjects.filter((item) => !subject || item.subject.id === subject) ?? []);
  const isWeighted = $derived(new Set(data?.grades.grades.map((grade) => grade.weightHundredths)).size > 1);
  const everything = $derived(data ? [...(data.next ? [data.next] : []), ...others, ...data.history] : []);
  const opened = $derived(everything.find((exam) => exam.id === asked.get("exam")));

  const sessions = $derived(
    planner.keep((revision.data?.groups ?? []).filter((group) => group.group !== "later" && group.group !== "noDate").flatMap((group) => group.tasks), (task) => task.kind === "study" && task.completedAt === null).slice(0, 5),
  );
  const marks = $derived(Object.fromEntries([...(data?.next ? [data.next] : []), ...others].map((exam) => [exam.date, { color: exam.subject?.color ?? "var(--edge)", text: exam.title }])));

  const time = (value: string) => formatTime(region(), value);
  const place = (exam: ExamView) => [exam.startTime && time(exam.startTime), exam.room && roomText(exam.room)].filter(Boolean);
  const link = (exam: ExamView) => `${resolve("/exams")}?exam=${exam.id}`;
  const open = (exam: ExamView) => goto(resolve(`/exams?exam=${exam.id}`));
  const creditsText = ({ hundredths, earned }: CreditsView) =>
    [hundredths % 100 ? t("grades.credits.decimal", formatHundredths(region(), hundredths)) : t("grades.credits", hundredths / 100), earned && t("grades.credits.earnedMark")].filter(Boolean).join(", ");
  const daysLeft = (exam: ExamView) => upperFirst(region(), formatDays(region(), exam.daysUntil));
  const blank = (date?: string): ExamInput => ({
    timetableId, subjectId: subject || null, title: "", kind: "written", date: date ?? (today && addDays(today, 7)),
    start: null, end: null, room: null, building: null, topics: [], notes: null,
  });
  /** An exam that has a grade already opens it: a second result would be dropped. */
  function addGrade(exam?: ExamView) {
    grading = gradeAsk(exam, exam && gradeOf(exam), today, subject || null);
  }
  const editGrade = (id: string) => gradeForm(id).then((form) => (grading = { id, form }), planner.fail);
  const plan = (exam: ExamView) =>
    Promise.all([studyPlan(exam.id), studySessions(exam.id)]).then(([first, { sessions }]) => (planning = { exam, first, hasOpen: sessions.some((task) => task.completedAt === null) }), planner.fail);
  const pickDay = (date: string) => {
    const exam = everything.find((item) => item.date === date && !item.completed);
    if (exam) open(exam);
    else creating = blank(date);
  };
  // "New" on a subject's page leads here.
  let isAsked = page.url.searchParams.has("new");
  $effect(() => {
    if (!isAsked || !today || !all.data) return;
    isAsked = false;
    creating = { ...blank(), subjectId: asked.get("subject") };
  });
</script>

<svelte:head><title>{opened?.title ?? t("exams.title")} – Tabula</title></svelte:head>

{#snippet row(exam: ExamView, index: number)}
  <li {@attach offer(() => examCommands(exam))}>
    <a class="entry-row" href={resolve(`/exams?exam=${exam.id}`)} data-cell="{index},0,1,1">
      <DateTile date={exam.date} />
      {#if exam.subject}<SubjectTile subject={exam.subject} size={34} />{/if}
      <span class="grow">
        <span class="hidden">{dayText(exam.date, today)}, </span>
        <strong class="cut">{exam.title}</strong>
        <small class="num">{[exam.subject?.name, ...place(exam)].filter(Boolean).join(", ")}</small>
      </span>
      <span class="topics"><small class={{ cut: exam.topics.length }} lang={exam.topics.length ? undefined : langOf("exams.topics.none")}>{exam.topics.join(", ") || t("exams.topics.none")}</small></span>
      <b class="left num">{daysLeft(exam)}</b>
    </a>
  </li>
{/snippet}

{#if opened}
  {#key opened.id}<ExamPage exam={opened} {subjects} {timetableId} history={data?.history ?? []} {gradeOf} ongrade={addGrade} onplan={plan} />{/key}
{:else}
  <div class="pad" {@attach area(() => [command("exams.new", "plus", () => (creating = blank())), ...["written", "oral", "test"].map((kind) => ({ label: kindName("exams.kind", kind), run: () => (creating = { ...blank(), kind }) }))])}>
    <div class="page-top"><PlusTile label={t("exams.new")} lang={langOf("exams.new")} onclick={() => (creating = blank())} /><h1>{t("exams.title")}</h1></div>
    {#if answer.error ?? shell.day.error}<Failure error={(answer.error ?? shell.day.error)!} />{/if}
    <div class="page-tools">
      <Segmented
        tabs
        label={t("exams.title")}
        options={[
          { value: "upcoming", icon: "calendar", text: t("exams.segment.upcoming"), count: data ? others.length + (data.next ? 1 : 0) : 0 },
          { value: "past", icon: "check", text: t("exams.past"), lang: langOf("exams.past") },
          { value: "grades", icon: "sort", text: t("grades.title") },
        ]}
        value={view}
        onpick={(value: View) => goto(resolve(`/exams?view=${value}`), { reset: false })}
      />
      <span class="grow"></span>
      <div class="buttons">
        {#if view === "grades"}
          <Popover label={t("grades.period")} role="menu" at="below-end">
            {#snippet trigger(attributes)}<span class="period"><Chip icon="calendar" {...attributes} aria-label="{t('grades.period')}: {t(`grades.period.${period}`)}">{t(`grades.period.${period}`)}<Icon name="down" size={14} /></Chip></span>{/snippet}
            {#snippet children(close)}{#each ["term", "schoolYear", "all"] as const as name (name)}<MenuItem checked={name === period} onpick={() => { close(); period = name; }}>{t(`grades.period.${name}`)}</MenuItem>{/each}{/snippet}
          </Popover>
        {/if}
        <Popover label={t("exams.filter")} role="menu" at="below-end">
          {#snippet trigger(attributes)}<Button kind="icon" icon="filter" label={t("exams.filter")} lang={langOf("exams.filter")} aria-pressed={!!subject} {...attributes} />{/snippet}
          {#snippet children(close)}
            <MenuItem checked={!subject} onpick={() => { close(); subject = ""; }}>{t("tasks.filter.all")}</MenuItem>
            {#each subjects as item (item.id)}<MenuItem checked={item.id === subject} onpick={() => { close(); subject = item.id; }}>{item.name}</MenuItem>{/each}
          {/snippet}
        </Popover>
        <SplitButton onclick={() => (creating = blank())}>
          {#snippet menu(close)}{#each ["written", "oral", "test"] as kind (kind)}<MenuItem onpick={() => { close(); creating = { ...blank(), kind }; }}>{kindName("exams.kind", kind)}</MenuItem>{/each}<hr /><MenuItem icon="exams" lang={langOf("calendar.import")} onpick={() => { close(); chooseCalendar().then((found) => (importing = found)); }}>{t("calendar.import")}</MenuItem>{/snippet}
        </SplitButton>
      </div>
    </div>

    {#if data && view === "upcoming"}
      {#if next}
        <Card data-next>
          <div class="next" {@attach offer(() => examCommands(next!))}>
            <div class="about">
              <div class="head">
                {#if next.subject}<SubjectTile subject={next.subject} size={46} />{:else}<Icon name="exams" size={24} />{/if}
                <div class="grow"><h2>{next.title}</h2><p class="q num">{[formatDate(region(), next.date, { weekday: "short", day: "numeric", month: "long" }), ...place(next)].join(", ")}</p></div>
                <div class="big num"><b>{daysLeft(next)}</b><small>{t("exams.next.title")}</small></div>
              </div>
              <p class="which" lang={next.topics.length ? undefined : langOf("exams.topics.none")}>{next.topics.length ? `${t("exams.detail.topics")}: ${next.topics.join(", ")}` : t("exams.topics.none")}</p>
              <div class="actions">
                <Button kind="primary" lang={langOf("exams.open")} href={link(next)}>{t("exams.open")}</Button>
                <Button lang={langOf("exams.plan.make")} onclick={() => plan(next)}>{t("exams.plan.make")}</Button>
              </div>
            </div>
            {#if next.subject}<Cover subject={next.subject} flush onclick={() => newPage({ subjectId: next.subject!.id })} />{/if}
          </div>
        </Card>
      {/if}
      <div {@attach arrows}>
        {#each groups as [title, items], g (title)}
          <SectionLabel>{title}</SectionLabel>
          <ul>{#each items as exam, index (exam.id)}{@render row(exam, g * 1000 + index)}{/each}</ul>
        {/each}
      </div>
      {#if !next && !groups.length}
        <div class="empty"><Character {...states.examsNone} /><p>{t(everything.length ? "exams.empty.upcoming.title" : "exams.empty.detail")}</p><Button icon="plus" lang={langOf("exams.new")} onclick={() => (creating = blank())}>{t("exams.new")}</Button></div>
      {/if}
    {:else if data && view === "past"}
      <ul {@attach arrows}>
        {#each past as exam, index (exam.id)}
          {const result = $derived(gradeOf(exam)?.grade)}
          <li class="split" {@attach offer(() => examCommands(exam))}>
            <a class="entry-row" href={resolve(`/exams?exam=${exam.id}`)} data-cell="{index},0,1,1">
              {#if exam.subject}<SubjectTile subject={exam.subject} size={34} />{/if}
              <span class="grow"><strong class="cut">{exam.title}</strong><small>{exam.subject?.name ?? t("today.noSubject")}</small></span>
              <span class="when num">{formatDate(region(), exam.date)}</span>
            </a>
            <button type="button" class="grade" aria-label="{t(result ? 'grades.edit' : 'exams.addGrade')}: {exam.title}{result ? `, ${formatHundredths(region(), result.valueHundredths)}` : ''}" onclick={() => addGrade(exam)}>
              {#if result}<b class="num">{formatHundredths(region(), result.valueHundredths)}</b>{:else}<span class="link" lang={langOf("exams.addGrade")}>{t("exams.addGrade")}</span>{/if}
            </button>
          </li>
        {/each}
      </ul>
      {#if !past.length}<div class="empty"><Icon name="exams" size={24} /><p>{t("exams.empty.history.detail")}</p></div>{/if}
    {:else if data}
      {#if averages.length}
        <p class="rule" lang={langOf("grades.rule.weights")}>{t(isWeighted ? "grades.rule.weights" : "grades.rule.same")}</p>
        {#each averages as average (average.subject.id)}
          {const own = $derived(data.grades.grades.filter((grade) => grade.subject.id === average.subject.id))}
          <!-- The newest first, as the core gives them; the row opens to all of them. -->
          <details>
            <summary class="entry-row">
              <SubjectTile subject={average.subject} size={34} />
              <span class="grow"><strong class="cut">{average.subject.name}</strong>{#if average.credits}<small class="num">{creditsText(average.credits)}</small>{/if}</span>
              <span class="chips num">{#each own.slice(0, own.length > 4 ? 3 : 4) as grade (grade.id)}<i>{formatHundredths(region(), grade.valueHundredths)}</i>{/each}{#if own.length > 4}<span class="q">+{own.length - 3}</span>{/if}</span>
              <b class="left num">{formatHundredths(region(), average.averageHundredths, 2)}</b>
            </summary>
            <ul class="grades">
              {#each own as grade (grade.id)}
                <li {@attach offer(() => [command("grades.edit", "edit", () => editGrade(grade.id))])}><button type="button" onclick={() => editGrade(grade.id)}><b class="num">{formatHundredths(region(), grade.valueHundredths)}</b><span class="grow">{grade.title || t("grades.untitled")}</span><span class="q num">{t("grades.weight", formatHundredths(region(), grade.weightHundredths))}</span><span class="q num when">{formatDate(region(), grade.date)}</span></button></li>
              {/each}
            </ul>
          </details>
        {/each}
      {:else}<div class="empty"><Icon name="exams" size={24} /><p>{t(period === "all" ? "grades.empty.message" : "grades.empty.period")}</p></div>{/if}
      <div class="add"><Button icon="plus" kind="quiet" lang={langOf("exams.addGrade")} onclick={() => addGrade()}>{t("exams.addGrade")}</Button></div>
    {/if}
  </div>

  <Details>
    <h2 class="panel" lang={langOf("exams.revision.week")}>{t("exams.revision.week")}</h2>
    {#each sessions as task, index (task.id)}
      <div class={["session", { done: planner.isDone(task) }]} {@attach offer(() => taskCommands(task, { at: index, onopen: true }))}>
        <Checkbox label={task.title} checked={planner.isDone(task)} onchange={() => planner.toggle(task, index)} />
        <span class="grow"><a href="{resolve('/tasks')}?task={task.id}">{task.title}</a><small class="num">{[task.dueDate && dayText(task.dueDate, today, { weekday: "long" }), task.studyStart && task.dueTime && t("today.timeRange", time(task.studyStart), time(task.dueTime))].filter(Boolean).join(", ")}</small></span>
        {#if task.subject}<SubjectTile subject={task.subject} />{/if}
      </div>
    {:else}<p class="q" lang={langOf("exams.revision.none")}>{t("exams.revision.none")}</p>{/each}
    {#if today}<div class="month">
      <Month {today} {marks} onpick={pickDay}>
        {#snippet below(start)}
          <ul class="key">
            {#each [...(data?.next ? [data.next] : []), ...others].filter((exam) => exam.date.slice(0, 7) === start.slice(0, 7)) as exam (exam.id)}
              <li {@attach offer(() => examCommands(exam))}>{#if exam.subject}<SubjectTile subject={exam.subject} size={18} />{/if}<a class="cut" href={resolve(`/exams?exam=${exam.id}`)}>{exam.title}</a><span class="q num">{formatDate(region(), exam.date, { day: "numeric", month: "short" })}</span></li>
            {/each}
          </ul>
        {/snippet}
      </Month>
    </div>{/if}
    {#if data && data.grades.overallHundredths !== null}
      <h2 class="panel average" lang={langOf("grades.average")}>{t("grades.average")}</h2>
      <p class="mean num">{formatHundredths(region(), data.grades.overallHundredths, 2)}</p>
      <p class="q of" lang={langOf("grades.meanOf")}>{t("grades.meanOf", data.grades.subjects.length)}</p>
    {/if}
    {#if data?.grades.credits}
      {const credits = $derived(data.grades.credits)}
      {#if credits.averageHundredths !== null}
        <h2 class="panel average">{t("grades.credits.average")}</h2>
        <p class="mean num">{formatHundredths(region(), credits.averageHundredths, 2)}</p>
        {#if credits.leavesOut}<p class="q of">{t("grades.credits.leftOut")}</p>{/if}
      {/if}
      <h2 class="panel average">{t("grades.credits.earned")}</h2>
      <p class="mean num">{t("grades.credits.ofTotal", formatHundredths(region(), credits.earnedHundredths), formatHundredths(region(), credits.totalHundredths))}</p>
    {/if}
  </Details>
{/if}

{#if importing}<CalendarDialog opened={importing} onclose={() => (importing = undefined)} ondone={imported} />{/if}
{#if creating}<ExamDialog opened={creating} {subjects} {timetableId} onclose={() => (creating = undefined)} oncreated={(id) => goto(resolve(`/exams?exam=${id}`))} />{/if}
{#if grading}<GradeDialog id={grading.id} opened={grading.form} finishes={grading.finishes} {subjects} onclose={() => (grading = undefined)} />{/if}
{#if planning}<StudyPlanDialog exam={planning.exam} first={planning.first} hasOpen={planning.hasOpen} onclose={() => (planning = undefined)} />{/if}

<style>
  .period { margin-right: 6px; }
  hr { border: 0; border-top: 1px solid var(--line); margin: 7px 10px; }
  .pad :global([data-next]) { border-radius: 22px; margin-bottom: 8px; }
  .next { display: grid; grid-template-columns: minmax(0, 1.6fr) minmax(220px, 1fr); overflow: hidden; border-radius: 22px; height: 230px; }
  .about { padding: 20px 24px; display: flex; flex-direction: column; min-width: 0; }
  .head { display: flex; gap: 14px; align-items: center; }
  .head h2 { font-size: 21px; letter-spacing: -0.025em; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; }
  .big { text-align: right; line-height: 1.1; white-space: nowrap; }
  .big b { font-size: 28px; font-weight: 700; letter-spacing: -0.03em; display: block; }
  .big small { font-size: 12.5px; color: var(--pencil); }
  .which { margin-top: 20px; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: auto; }

  .topics { width: 168px; flex: none; min-width: 0; }
  .left { min-width: 62px; text-align: right; font-weight: 600; flex: none; white-space: nowrap; }
  .when { width: 86px; font-size: 13px; color: var(--pencil); flex: none; }
  .split { display: flex; align-items: center; }
  .split .entry-row { flex: 1; min-width: 0; width: auto; margin-right: 0; }
  .grade { width: 112px; flex: none; border-radius: 9px; }
  .grade b { width: max-content; min-width: 30px; padding: 0 6px; line-height: 30px; text-align: center; border-radius: 9px; background: var(--card); box-shadow: 0 0 0 1px var(--line2); display: block; font-weight: 650; font-size: 15px; }
  .grade:hover b { box-shadow: 0 0 0 1px var(--edge); }
  .rule { color: var(--pencil); font-size: 13px; margin: 0 0 14px; }
  summary { list-style: none; }
  .chips { display: flex; align-items: center; gap: 5px; width: 160px; flex: none; }
  .chips i { font-style: normal; min-width: 24px; padding: 0 5px; line-height: 24px; text-align: center; border-radius: 7px; background: var(--sel); font-size: 13px; font-weight: 500; }
  .grades { padding: 2px 0 12px 48px; }
  .grades button { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 14px; width: calc(100% + 20px); min-height: 32px; margin: 0 -10px; padding: 0 10px; border-radius: 10px; font-size: 13px; }
  .grades button:hover { background: var(--hover); }
  .grades b { min-width: 34px; font-weight: 600; }
  .grades .when { text-align: right; }
  .add { margin: 8px -10px 0; }
  .empty { display: grid; justify-items: center; gap: 10px; padding: 56px 16px; text-align: center; color: var(--pencil); }

  .panel { font-size: 16px; margin-bottom: 8px; }
  .session { display: flex; align-items: center; gap: 10px; padding: 6px 0; min-height: 36px; overflow-wrap: anywhere; }
  .session small { display: block; font-size: 12px; color: var(--pencil); }
  .session a:hover, .key a:hover { text-decoration: underline; text-underline-offset: 3px; }
  .done a { text-decoration: line-through; color: var(--pencil); }
  .month { margin-top: 18px; }
  .key { display: grid; gap: 6px; margin-top: 12px; font-size: 13px; }
  .key li { display: flex; gap: 9px; align-items: center; }
  .key span:last-child { margin-left: auto; flex: none; }
  .average { margin: 22px 0 4px; }
  .mean { font-size: 26px; font-weight: 700; letter-spacing: -0.03em; }
  .of { font-size: 13px; }

  @media (max-width: 1179px) { .next { height: 212px; } }
  @media (max-width: 760px) {
    .next { grid-template-columns: 1fr; height: auto; }
    .next > :global(.cover) { height: 150px; }
    .which { margin-bottom: 18px; }
    .topics { display: none; }
  }
  @media (max-width: 599px) { .head { flex-wrap: wrap; } .big { text-align: left; } .grade { width: auto; padding-left: 8px; } .chips { width: auto; } }
</style>
