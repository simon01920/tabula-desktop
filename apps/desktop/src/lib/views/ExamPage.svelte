<script lang="ts">
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import type { ExamInput } from "../bindings/ExamInput";
  import type { ExamView } from "../bindings/ExamView";
  import type { SubjectView } from "../bindings/SubjectView";
  import type { GradeInput } from "../bindings/GradeInput";
  import type { GradeView } from "../bindings/GradeView";
  import type { TaskView } from "../bindings/TaskView";
  import { completeExam, deleteExam, deleteTask, examForm, reopenExam, studySessions } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Details from "../shell/Details.svelte";
  import Button from "../ui/Button.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Chip from "../ui/Chip.svelte";
  import Command from "../ui/Command.svelte";
  import Icon from "../ui/Icon.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import DateTile from "./DateTile.svelte";
  import ExamDialog from "./ExamDialog.svelte";
  import { formatDate, formatDays, formatHundredths, formatTime, upperFirst } from "./format";
  import { load } from "./load.svelte";
  import { examCommands, taskCommands } from "./menus";
  import { area, offer } from "../ui/offers";
  import { focusList } from "./nav";
  import { planner } from "./planner.svelte";
  import { roomText } from "./texts";

  let { exam, subjects, timetableId, history, gradeOf, ongrade, onplan }: {
    exam: ExamView; subjects: SubjectView[]; timetableId: string | null; history: ExamView[];
    gradeOf: (exam: ExamView) => { grade: GradeView; form: GradeInput } | undefined; ongrade: (exam: ExamView) => void; onplan: (exam: ExamView) => void;
  } = $props();
  const form = load(() => examForm(exam.id), 30_000);
  let editing = $state.raw<ExamInput>();
  let addTopic = $state(false);

  const time = (value: string) => formatTime(region(), value);
  const when = $derived(
    [formatDate(region(), exam.date, { weekday: "short", day: "numeric", month: "long" }), exam.startTime && (exam.endTime ? t("today.timeRange", time(exam.startTime), time(exam.endTime)) : time(exam.startTime))].filter(Boolean).join(", "),
  );
  const plan = load(() => studySessions(exam.id), 30_000);
  const result = $derived(gradeOf(exam)?.grade);
  const mark = (grade: GradeView) => formatHundredths(region(), grade.valueHundredths);
  const earlier = $derived(history.filter((item) => item.id !== exam.id && item.subject?.id === exam.subject?.id && item.date < exam.date).slice(0, 3));
  const isOver = $derived(exam.completed || exam.daysUntil < 0);

  function edit(topic = false) {
    addTopic = topic;
    editing = form.data;
  }
  /** The month where it changes: the tiles show only the day. */
  const monthOf = (index: number) => {
    const [date, before] = [plan.data?.sessions[index].dueDate, plan.data?.sessions[index - 1]?.dueDate];
    return date && date.slice(0, 7) !== before?.slice(0, 7) ? formatDate(region(), date, { day: "numeric", month: "long" }) : "";
  };
  const drop = (task: TaskView) => planner.act(() => deleteTask(task.id));
  async function remove() {
    if (!(await planner.act(() => deleteExam(exam.id)))) return;
    await goto(resolve("/exams"));
    focusList();
  }
</script>

<div class="pad" {@attach area(() => examCommands(exam, false))}>
  <a class="crumb" href={resolve("/exams")}><Icon name="back" />{t("exams.title")}</a>
  <div class="top">{#if exam.subject}<SubjectTile subject={exam.subject} size={46} />{/if}<h1>{exam.title}</h1></div>
  <div class="facts">
    {#if exam.subject}<Chip href={resolve("/subject/[id]", { id: exam.subject.id })}><SubjectTile subject={exam.subject} size={18} />{exam.subject.name}</Chip>{/if}
    <Chip fact icon="calendar"><span class="num">{when}</span></Chip>
    {#if exam.room}<Chip fact icon="pin">{[roomText(exam.room), exam.building].filter(Boolean).join(", ")}</Chip>{/if}
    <Chip fact icon="edit">{kindName("exams.kind", exam.kind)}</Chip>
  </div>

  <div class="section"><h2>{t("exams.detail.topics")}</h2>{#if exam.topics.length}<span class="q num">{exam.topics.length}</span>{/if}<span class="grow"></span><Button kind="quiet" icon="plus" lang={langOf("exams.topic.add")} onclick={() => edit(true)}>{t("exams.topic.add")}</Button></div>
  {#each exam.topics as topic, index (index)}
    <div class="entry-row"><Checkbox label={topic} reason={t("soon.topics")} /><span class="grow"><strong>{topic}</strong></span></div>
  {:else}<p class="q" lang={langOf("exams.topics.none")}>{t("exams.topics.none")}</p>{/each}
  {#if exam.topics.length}<p class="q reason" lang={langOf("soon.topics")}>{t("soon.topics")}</p>{/if}

  <div class="section"><h2 lang={langOf("exams.plan")}>{t("exams.plan")}</h2><span class="grow"></span>{#if !isOver}<Button kind="quiet" icon="plus" lang={langOf("exams.plan.make")} onclick={() => onplan(exam)}>{t("exams.plan.make")}</Button>{/if}</div>
  {#each plan.data?.sessions ?? [] as task, index (task.id)}
    <div class={["entry-row", { done: planner.isDone(task) }]} {@attach offer(() => taskCommands(task, { at: index, onopen: true }))}>
      {#if task.dueDate}<DateTile date={task.dueDate} />{/if}
      <span class="grow"><strong>{task.title}</strong><small class="num">{#if task.dueDate && !monthOf(index)}<span class="hidden">{formatDate(region(), task.dueDate)}, </span>{/if}{[monthOf(index), task.studyStart && task.dueTime && t("today.timeRange", time(task.studyStart), time(task.dueTime))].filter(Boolean).join(", ")}</small></span>
      {#if planner.isDone(task)}<span class="tag">{t("exams.status.done")}</span>{/if}
      <Popover label="{t('nav.moreActions')}: {task.title}" role="menu" at="below-end">
        {#snippet trigger(attributes)}<Button kind="icon" icon="more" label="{t('nav.moreActions')}: {task.title}" {...attributes} />{/snippet}
        {#snippet children(close)}
          <MenuItem icon="check" onpick={() => { close(); planner.toggle(task, index); }}>{t(planner.isDone(task) ? "tasks.reopen" : "tasks.markDone")}</MenuItem>
          <MenuItem icon="tasks" onpick={() => { close(); goto(resolve(`/tasks?task=${task.id}`)); }}>{t("tasks.open")}</MenuItem>
          <MenuItem icon="trash" onpick={() => { close(); drop(task); }}>{t("edit.delete")}</MenuItem>
        {/snippet}
      </Popover>
    </div>
  {:else}<p class="q" lang={langOf("exams.plan.none")}>{t("exams.plan.none")}</p>{/each}

  {#if form.data?.notes}<div class="section"><h2>{t("timetable.detail.field.notes")}</h2></div><p class="notes">{form.data.notes}</p>{/if}
</div>

<Details>
  <p class="days num">{result ? mark(result) : isOver ? t(exam.completed ? "exams.status.done" : "exams.over") : upperFirst(region(), formatDays(region(), exam.daysUntil))}</p>
  <p class="q">{isOver ? when : t("today.hero.until", exam.title)}</p>
  {#if earlier.length && exam.subject}
    <SectionLabel kind="panel" lang={langOf("exams.earlier")}>{t("exams.earlier")}</SectionLabel>
    {#each earlier as item (item.id)}{const grade = $derived(gradeOf(item)?.grade)}<ListRow href="{resolve('/exams')}?exam={item.id}" {@attach offer(() => examCommands(item))}><Icon name="exams" /><span class="grow">{item.title}<small class="num">{formatDate(region(), item.date, { weekday: "short", day: "numeric", month: "long" })}</small></span>{#if grade}<strong class="num">{mark(grade)}</strong>{/if}</ListRow>{/each}
  {/if}
  <SectionLabel kind="panel" lang={langOf("tasks.actions")}>{t("tasks.actions")}</SectionLabel>
  <Command icon="edit" lang={langOf("exams.edit")} onclick={() => edit()}>{t("exams.edit")}</Command>
  {#if exam.completed}<Command icon="repeat" lang={langOf("tasks.reopen")} onclick={() => planner.act(() => reopenExam(exam.id))}>{t("tasks.reopen")}</Command>
  {:else}<Command icon="check" lang={langOf("tasks.markDone")} onclick={() => planner.act(() => completeExam(exam.id))}>{t("tasks.markDone")}</Command>{/if}
  <Command icon={result ? "edit" : "plus"} lang={langOf("exams.addGrade")} onclick={() => ongrade(exam)}>{t(result ? "grades.edit" : "exams.addGrade")}</Command>
  <Command icon="bell" reason={t("soon.reminder")} lang={langOf("exams.reminder")}>{t("exams.reminder")}</Command>
  <Command icon="trash" danger lang={langOf("exams.delete")} onclick={remove}>{t("exams.delete")}</Command>
</Details>
{#if editing}<ExamDialog id={exam.id} opened={editing} {subjects} {timetableId} {addTopic} onclose={() => (editing = undefined)} oncreated={(id) => goto(resolve(`/exams?exam=${id}`))} />{/if}

<style>
  .top { display: flex; align-items: center; gap: 14px; margin: 8px 0 14px; }
  h1 { font-size: 34px; font-weight: 700; letter-spacing: -0.035em; line-height: 1.15; overflow-wrap: anywhere; min-width: 0; }
  .section { display: flex; align-items: center; gap: 8px; margin: 24px 0 8px; min-height: 26px; }
  .section h2 { font-size: 15px; }
  .reason { font-size: 12px; margin-top: 4px; }
  .entry-row.done strong { text-decoration: line-through; color: var(--pencil); }
  .notes { white-space: pre-wrap; overflow-wrap: anywhere; }
  .days { font-size: 30px; font-weight: 700; letter-spacing: -0.03em; line-height: 1.2; }
  .days + p { margin-bottom: 12px; overflow-wrap: anywhere; }
  @media (max-width: 1179px) { h1 { font-size: 29px; } }
  @media (max-width: 599px) { h1 { font-size: 24px; } }
</style>
