<script lang="ts">
  import { resolve } from "$app/paths";
  import type { ExamView } from "../bindings/ExamView";
  import type { LessonView } from "../bindings/LessonView";
  import type { TaskView } from "../bindings/TaskView";
  import { absences, createDayChange, dayChanges, deleteDayChange, exams, lessonDetail, lessonForm, library, pages, setAbsence, tasks, timetableWeek } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Command from "../ui/Command.svelte";
  import Cover from "../ui/Cover.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";
  import ListRow from "../ui/ListRow.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate, formatDays, formatTime } from "./format";
  import LessonChange from "./LessonChange.svelte";
  import { load } from "./load.svelte";
  import { newPage, pageHref } from "./pageActions.svelte";
  import { sortPages } from "./pages.ts";
  import { lessonIdOf } from "./logic";
  import { planner } from "./planner.svelte";
  import { homeworkQuery, periodText, roomText } from "./texts";

  /** The inspector's content for one lesson. `line` says when it is: "Next, in 35 min". `brief`: without its page and its days. */
  let { lesson, line, brief = false }: { lesson: LessonView; line: string; brief?: boolean } = $props();
  const detail = load(() => lessonDetail(lesson.id, lesson.date, lesson.timetableId));
  const open = load(() => tasks(lesson.subject.id), 30_000);
  const coming = load(() => exams(), 60_000);
  const notes = load(() => pages({ kind: "library" }), 30_000);
  /** The subject's page written into last: "Open notes" never makes one (EDITOR §2). */
  const last = $derived(sortPages(notes.data?.pages.filter((item) => item.subjectId === lesson.subject.id) ?? [], "updated")[0]);
  const week = load(() => timetableWeek(lesson.date, lesson.timetableId), 60_000);

  // For a moment after another lesson is picked the answer still belongs to the one before.
  const mine = $derived(detail.data?.lesson.id === lesson.id ? detail.data : undefined);
  const shown = $derived(mine?.lesson ?? lesson);
  const homework = $derived.by(() => {
    const undone: TaskView[] = [...(mine?.tasks ?? []), ...(open.data?.groups.flatMap((group) => group.tasks) ?? [])].filter((task) => task.completedAt === null);
    return planner.keep(undone, (task) => task.completedAt === null && task.subject?.id === lesson.subject.id)
      .filter((task, index, all) => task.subject?.id === lesson.subject.id && task.kind !== "study" && all.findIndex((other) => other.id === task.id) === index)
      .slice(0, 3);
  });
  const exam = $derived.by(() => {
    const all: (ExamView | null)[] = coming.data ? [coming.data.next, ...[...coming.data.periods, ...coming.data.weeks].flatMap((group) => group.exams)] : [];
    return all.filter((item) => item?.subject?.id === lesson.subject.id && !item.completed).sort((a, b) => a!.daysUntil - b!.daysUntil)[0];
  });
  const days = $derived(
    new Intl.ListFormat(region()).format(
      week.data?.week?.days.filter((day) => day.lessons.some((item) => item.subject.id === lesson.subject.id)).map((day) => formatDate(region(), day.date, { weekday: "long" })) ?? [],
    ),
  );
  const range = (start: string, end: string) => t("today.timeRange", formatTime(region(), start), formatTime(region(), end));

  // What is different on this day, and what is usual: the weekly lesson, else its subject's own room and teacher.
  const lessonId = $derived(lessonIdOf(lesson.id));
  const weekly = load(async () => (lessonId ? { id: lessonId, form: await lessonForm(lessonId) } : undefined), 60_000);
  const subjects = load(library, 60_000);
  const tracked = load(absences, 60_000);
  const own = load(() => dayChanges(lesson.timetableId), 60_000);
  const day = $derived(week.data?.week?.days.find((item) => item.date === lesson.date));
  const usual = $derived.by(() => {
    if (!weekly.data || weekly.data.id !== lessonId) return;
    const { room, teacher, slot, subjectId } = weekly.data.form;
    const subject = subjects.data?.subjects.find((item) => item.subject.id === subjectId);
    const periods = week.data?.week?.periods.filter((period) => period.kind === "lesson") ?? [];
    let time: string | null = null;
    if (slot?.kind === "time") time = range(slot.start, slot.end);
    else if (slot) {
      const at = periods.findIndex((period) => period.id === slot.periodId);
      if (at >= 0) time = range(periods[at].startTime, periods[Math.min(at + slot.span, periods.length) - 1].endTime);
    }
    return { room: room ?? subject?.room ?? null, teacher: teacher ?? subject?.teacher ?? null, time };
  });
  const time = $derived(range(shown.startTime, shown.endTime));
  const differs = (name: string) => shown.changes.includes(name);
  /** What has changed, and when it is a single thing, from what. */
  const notice = $derived.by(() => {
    if (shown.status === "cancelled") return [t(day?.isCancelled ? "timetable.day.cancelled" : "lesson.status.cancelled"), ""];
    if (shown.status === "added") return [t("lesson.status.added"), ""];
    const names = shown.changes.map((name) => kindName("schedule.change", name));
    if (!names.length) return;
    if (names.length > 1) return [t("lesson.changedDay"), names.join(", ")];
    const [now, before] = { timeChanged: [time, usual?.time], roomChanged: [shown.room && roomText(shown.room), usual?.room], teacherChanged: [shown.teacher, usual?.teacher] }[shown.changes[0]] ?? [];
    return [names[0], now && before ? t("lesson.instead", now, before) : ""];
  });
  const changes = $derived(own.data?.changes.filter(({ date, change }) => date === lesson.date && (change?.kind === "modifyLesson" || change?.kind === "cancelLesson") && change.lessonId === lessonId) ?? []);
  const cancels = $derived(changes.filter(({ change }) => change?.kind === "cancelLesson"));
  /** Of several changes the last one counts. */
  const modified = $derived(changes.map(({ id, change }) => (change?.kind === "modifyLesson" ? { id, patch: change.patch } : undefined)).findLast(Boolean));
  const begun = $derived(shown.start <= (shell.day.data?.now ?? 0));
  let changing = $state(false);

  /** Several changes of one lesson are several edits; the toast takes them back together. */
  async function takeAway(ids: string[], did: string) {
    for (const [index, id] of ids.entries()) if (!(await planner.act(() => deleteDayChange(id), { edits: index + 1, did }))) return;
  }
  const due = (date: string, at: string | null) => [formatDate(region(), date), at && formatTime(region(), at)].filter(Boolean).join(", ");
</script>

{#snippet field(icon: IconName, value: string | null | undefined, before?: string | null | false)}
  {#if value}<div class="field"><Icon name={icon} /><span class="grow">{value}{#if before && before !== value}<s><span class="hidden">{t("lesson.usually")} </span>{before}</s>{/if}</span></div>{/if}
{/snippet}

<div class="top">
  <SubjectTile subject={shown.subject} size={40} />
  <div class="grow"><h2>{shown.subject.name}</h2><span class="q num">{line}</span></div>
</div>
{#if detail.error}<Failure error={detail.error} />{/if}
{#if notice}
  <div class={["notice", { cancelled: shown.status === "cancelled" }]}>
    <Icon name={shown.status === "cancelled" ? "close" : shown.status === "added" ? "plus" : "change"} />
    <div class="grow"><b>{notice[0]}</b>{notice[1]}</div>
  </div>
{/if}
{#if mine?.isAbsent}{@render field("absences", t("lesson.badge.absent"))}{/if}
<div class="num">{@render field("clock", [time, periodText(shown)].filter(Boolean).join(", "), differs("timeChanged") && usual?.time)}</div>
{@render field("pin", [shown.room && roomText(shown.room), shown.building].filter(Boolean).join(", "), differs("roomChanged") && usual?.room)}
{@render field("user", shown.teacher, differs("teacherChanged") && usual?.teacher)}
{@render field("repeat", brief ? "" : days)}
{@render field("bring", mine?.bringList.length ? t("today.hero.bring", mine.bringList.join(", ")) : null)}
{@render field("page", mine?.notes)}

<div class="actions">
  <Button kind="primary" lang={langOf("today.openNotes")} href={last ? pageHref(last.id) : resolve("/subject/[id]", { id: shown.subject.id })}>{t("today.openNotes")}</Button>
  <Button lang={langOf("today.addHomework")} href="{resolve('/tasks')}{homeworkQuery(shown, shell.day.data?.now ?? 0)}">{t("today.addHomework")}</Button>
</div>

{#if !brief}
  <SectionLabel kind="panel" lang={langOf("lesson.page")}>{t("lesson.page")}</SectionLabel>
  <!-- No command links a page to a lesson yet, so none is shown as this one's. -->
  <Cover subject={shown.subject} height={212} onclick={() => newPage({ subjectId: shown.subject.id })} />
{/if}

{#if homework.length}
  <SectionLabel kind="panel">{t("tasks.kind.homework")}</SectionLabel>
  {#each homework as task, index (task.id)}
    <div class={["line", { done: planner.isDone(task) }]}>
      <Checkbox label={task.title} checked={planner.isDone(task)} onchange={() => planner.toggle(task, index)} />
      <span class="grow"><a href="{resolve('/tasks')}?task={task.id}">{task.title}</a>{#if task.dueDate}<small class="num">{due(task.dueDate, task.dueTime)}</small>{/if}</span>
    </div>
  {/each}
{/if}
{#if exam}
  <SectionLabel kind="panel">{t("lesson.badge.exam")}</SectionLabel>
  <ListRow href={resolve("/exams")}>
    <Icon name="exams" /><span class="grow">{exam.title}<small class="num">{due(exam.date, exam.startTime)}</small></span>
    <strong class="num">{formatDays(region(), exam.daysUntil)}</strong>
  </ListRow>
{/if}

<SectionLabel kind="panel" lang={langOf("lesson.only")}>{t("lesson.only")}</SectionLabel>
{#if lessonId}
  {#if shown.status !== "cancelled"}
    <Command icon="change" lang={langOf("lesson.change")} onclick={() => (changing = true)}>{t(changes.length ? "lesson.change.edit" : "lesson.change")}</Command>
    <Command icon="close" lang={langOf("lesson.cancel")} onclick={() => planner.act(() => createDayChange(lesson.timetableId, lesson.date, { kind: "cancelLesson", lessonId }), { did: "edit.done.lesson.cancelled" })}>{t("lesson.cancel")}</Command>
    {#if changes.length}<Command icon="repeat" lang={langOf("lesson.usual")} onclick={() => takeAway(changes.map(({ id }) => id), "edit.done.dayChange.delete")}>{t("lesson.usual")}</Command>{/if}
  {:else if cancels.length}
    <Command icon="repeat" lang={langOf("lesson.restore")} onclick={() => takeAway(cancels.map(({ id }) => id), "edit.done.lesson.restored")}>{t("lesson.restore")}</Command>
  {/if}
  {#if mine?.isAbsent}
    <Command icon="absences" lang={langOf("lesson.present")} onclick={() => planner.act(() => setAbsence(lessonId, lesson.date, false))}>{t("lesson.present")}</Command>
  {:else if shown.status !== "cancelled"}
    <Command icon="absences" lang={langOf("lesson.absent")} reason={tracked.data && !tracked.data.summary?.trackingEnabled ? t("onboarding.absences.off") : begun ? undefined : t("edit.problem.notStarted")} onclick={() => planner.act(() => setAbsence(lessonId, lesson.date, true))}>{t("lesson.absent")}</Command>
  {/if}
{:else}
  <Command icon="trash" danger lang={langOf("lesson.remove")} onclick={() => takeAway([lesson.id.replace("override:", "")], "edit.done.lesson.extraRemoved")}>{t("lesson.remove")}</Command>
{/if}
{#if changing && lessonId}<LessonChange lesson={shown} {lessonId} periods={day?.periods ?? []} {usual} before={modified} onclose={() => (changing = false)} />{/if}

<style>
  .top { display: flex; gap: 12px; align-items: center; margin-bottom: 12px; }
  h2 { font-size: 16px; overflow-wrap: anywhere; }
  .field { display: flex; align-items: center; gap: 10px; min-height: 29px; overflow-wrap: anywhere; }
  .field > :global(svg), s { color: var(--pencil); }
  s { margin-left: 0.3em; white-space: nowrap; }
  .notice { display: flex; gap: 10px; padding: 10px 12px; margin-bottom: 8px; border-radius: 14px; background: var(--card); box-shadow: 0 0 0 1px var(--line); overflow-wrap: anywhere; }
  .notice > :global(svg) { color: var(--changed); margin-top: 2px; }
  .notice.cancelled > :global(svg) { color: var(--red); }
  .notice b { font-weight: 600; display: block; }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .line { display: flex; align-items: center; gap: 10px; padding: 6px 0; min-height: 36px; overflow-wrap: anywhere; }
  .line small { display: block; font-size: 12px; color: var(--pencil); }
  .line a:hover { text-decoration: underline; text-underline-offset: 3px; }
  .done a { text-decoration: line-through; color: var(--pencil); }
  strong { font-weight: 600; }
</style>
