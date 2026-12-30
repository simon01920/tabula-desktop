<script lang="ts">
  import { resolve } from "$app/paths";
  import type { ExamView } from "../bindings/ExamView";
  import type { LessonView } from "../bindings/LessonView";
  import type { TaskView } from "../bindings/TaskView";
  import { exams, lessonDetail, tasks, timetableWeek } from "../commands";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import { because } from "../ui/because";
  import Button from "../ui/Button.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Cover from "../ui/Cover.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";
  import ListRow from "../ui/ListRow.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import Failure from "./Failure.svelte";
  import { formatDate, formatDays, formatTime } from "./format";
  import { load } from "./load.svelte";
  import { roomText } from "./texts";

  /** The inspector's content for one lesson. `line` says when it is: "Next, in 35 min". */
  let { lesson, line }: { lesson: LessonView; line: string } = $props();
  const detail = load(() => lessonDetail(lesson.id, lesson.date, lesson.timetableId));
  const open = load(() => tasks(lesson.subject.id), 30_000);
  const coming = load(() => exams(), 60_000);
  const week = load(() => timetableWeek(lesson.date, lesson.timetableId), 60_000);

  // For a moment after another lesson is picked the answer still belongs to the one before.
  const mine = $derived(detail.data?.lesson.id === lesson.id ? detail.data : undefined);
  const shown = $derived(mine?.lesson ?? lesson);
  const homework = $derived.by(() => {
    const all: TaskView[] = [...(mine?.tasks ?? []), ...(open.data?.groups.flatMap((group) => group.tasks) ?? [])];
    return all
      .filter((task, index) => task.completedAt === null && task.subject?.id === lesson.subject.id && task.kind !== "study" && all.findIndex((other) => other.id === task.id) === index)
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
  const time = $derived(
    [
      t("today.timeRange", formatTime(region(), shown.startTime), formatTime(region(), shown.endTime)),
      shown.periodNumber !== null && t("timetable.detail.period", shown.periodNumber),
    ].filter(Boolean).join(", "),
  );
  const change = $derived(
    shown.status === "scheduled" ? "" : [kindName("lesson.status", shown.status), ...shown.changes.map((name) => kindName("schedule.change", name))].join(", "),
  );
  const due = (date: string, at: string | null) => [formatDate(region(), date), at && formatTime(region(), at)].filter(Boolean).join(", ");
</script>

{#snippet field(icon: IconName, value: string | null | undefined, kind = "")}
  {#if value}<div class={["field", kind]}><Icon name={icon} /><span class="grow">{value}</span></div>{/if}
{/snippet}

<div class="top">
  <SubjectTile subject={shown.subject} size={40} />
  <div class="grow"><h2>{shown.subject.name}</h2><span class="q num">{line}</span></div>
</div>
{#if detail.error}<Failure error={detail.error} />{/if}
{@render field(shown.status === "cancelled" ? "close" : "change", change, shown.status === "cancelled" ? "cancelled" : "changed")}
{#if mine?.isAbsent}{@render field("absences", t("lesson.badge.absent"))}{/if}
<div class="num">{@render field("clock", time)}</div>
{@render field("pin", [shown.room && roomText(shown.room), shown.building].filter(Boolean).join(", "))}
{@render field("user", shown.teacher)}
{@render field("repeat", days)}
{@render field("bring", mine?.bringList.length ? t("today.hero.bring", mine.bringList.join(", ")) : null)}
{@render field("page", mine?.notes)}

<div class="actions">
  <Button kind="primary" lang={langOf("today.openNotes")} href={resolve("/soon/[what]", { what: "notes" })}>{t("today.openNotes")}</Button>
  <Button lang={langOf("today.addHomework")} href={resolve("/soon/[what]", { what: "homework" })}>{t("today.addHomework")}</Button>
</div>

<SectionLabel kind="panel" lang={langOf("lesson.page")}>{t("lesson.page")}</SectionLabel>
<Cover subject={shown.subject} height={212} href={resolve("/soon/[what]", { what: "new" })} />

{#if homework.length}
  <SectionLabel kind="panel">{t("tasks.kind.homework")}</SectionLabel>
  {#each homework as task (task.id)}
    <div class="line">
      <Checkbox label={task.title} reason={t("soon.editing")} />
      <span class="grow">{task.title}{#if task.dueDate}<small class="num">{due(task.dueDate, task.dueTime)}</small>{/if}</span>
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
{#each [["change", "lesson.change"], ["absences", "lesson.absent"]] as [IconName, string][] as [icon, key] (key)}
  <button type="button" class="command" lang={langOf(key)} {...because(t("soon.editing"))}><Icon name={icon} />{t(key)}</button>
{/each}
<p class="q reason" lang={langOf("soon.editing")}>{t("soon.editing")}</p>

<style>
  .top { display: flex; gap: 12px; align-items: center; margin-bottom: 12px; }
  h2 { font-size: 16px; overflow-wrap: anywhere; }
  .field { display: flex; align-items: center; gap: 10px; min-height: 29px; overflow-wrap: anywhere; }
  .field > :global(svg), .command > :global(svg) { color: var(--pencil); }
  .changed, .changed > :global(svg) { color: var(--changed); }
  .cancelled, .cancelled > :global(svg) { color: var(--red); }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .line { display: flex; align-items: center; gap: 10px; padding: 6px 0; min-height: 36px; overflow-wrap: anywhere; }
  .line small { display: block; font-size: 12px; color: var(--pencil); }
  strong { font-weight: 600; }
  .command { display: flex; align-items: center; gap: 10px; width: calc(100% + 18px); height: 32px; margin: 0 -9px; padding: 0 9px; border-radius: 10px; color: var(--pencil); }
  .command:focus-visible { outline-offset: -2px; }
  .reason { font-size: 12px; margin-top: 4px; }
</style>
