<script lang="ts">
  import type { LessonView } from "../bindings/LessonView";
  import { kindName, region, t } from "../i18n/index.svelte";
  import { formatDate, formatTime } from "./format";
  import { shortCode, symbolOf, textOn } from "./logic";

  let {
    lesson,
    current = false,
    cell,
    full = false,
    onpick,
  }: { lesson: LessonView; current?: boolean; cell: string; full?: boolean; onpick: (lesson: LessonView) => void } = $props();

  const marks = { cancelled: "✕", absent: "⊘", exam: "★", tasks: "✓", change: "⇄" };
  // One corner badge: the first, as the core orders them (cancelled > absent > exam > tasks > change).
  const badge = $derived(lesson.badges[0]);
  const badgeText = (name: string) =>
    name === "tasks" ? t("lesson.badge.tasks", lesson.openTasks) : t(name === "exam" || name === "absent" ? `lesson.badge.${name}` : name === "cancelled" ? "lesson.status.cancelled" : "lesson.status.modified");
  const label = $derived(
    [
      formatDate(region(), lesson.date, { weekday: "long" }),
      lesson.periodNumber !== null ? t("timetable.detail.period", lesson.periodNumber) : formatTime(region(), lesson.startTime),
      lesson.subject.name,
      lesson.room && `${t("timetable.detail.field.room")} ${lesson.room}`,
      current && t("now.marker"),
      lesson.status !== "scheduled" && kindName("lesson.status", lesson.status),
      ...lesson.badges.filter((name) => name !== "cancelled" && name !== "change").map(badgeText),
    ]
      .filter(Boolean)
      .join(", "),
  );
</script>

<button
  class={["lesson", { current, cancelled: lesson.status === "cancelled" }]}
  style:background={lesson.subject.color}
  style:color={textOn(lesson.subject.color)}
  data-cell={cell}
  aria-label={label}
  aria-current={current ? "time" : undefined}
  title={label}
  onclick={() => onpick(lesson)}
>
  <span class="name"><span class="symbol">{symbolOf(lesson.subject)} </span><b>{full ? lesson.subject.name : shortCode(lesson.subject)}</b></span>
  {#if full}<span class="num">{formatTime(region(), lesson.startTime)}–{formatTime(region(), lesson.endTime)}</span>{/if}
  {#if lesson.room}<span class="extra">{lesson.room}</span>{/if}
  {#if lesson.teacher}<span class="extra teacher">{lesson.teacher}</span>{/if}
  {#if badge}<span class="badge" data-badge={badge}>{marks[badge]}</span>{/if}
</button>
