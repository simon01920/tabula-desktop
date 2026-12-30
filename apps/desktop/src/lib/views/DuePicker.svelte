<script lang="ts">
  import type { DueInput } from "../bindings/DueInput";
  import { langOf, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Chip from "../ui/Chip.svelte";
  import Command from "../ui/Command.svelte";
  import Month from "../ui/Month.svelte";
  import Popover from "../ui/Popover.svelte";
  import { addDays } from "./format";
  import { load } from "./load.svelte";
  import { nextLessons } from "./next";
  import { dueChoice } from "./texts";

  /** When a task is due: the subject's next lesson, a day, a time, or no date. */
  let { due, subjectId, onpick, ...rest }: { due: DueInput; subjectId: string | null; onpick: (due: DueInput) => void; id?: string; "aria-invalid"?: true; "aria-describedby"?: string } = $props();
  const today = $derived(shell.day.data?.date ?? "");
  const now = $derived(shell.day.data?.now ?? 0);
  const next = load(async () => {
    const [lesson] = subjectId && today ? await nextLessons(subjectId, now, today) : [];
    return lesson?.date;
  }, 60_000);
  const date = $derived("date" in due ? due.date : due.kind === "nextLesson" ? next.data : undefined);
  const time = $derived(due.kind === "dateTime" ? due.time : "");
  const pickDate = (day: string) => onpick(time ? { kind: "dateTime", date: day, time } : { kind: "date", date: day });
</script>

<Popover label={t("tasks.due.choose")} width={286}>
  {#snippet trigger(attributes)}<Chip icon="calendar" {...rest} {...attributes} aria-label="{t('tasks.due.choose')}: {dueChoice(due, today, next.data)}">{dueChoice(due, today, next.data)}</Chip>{/snippet}
  {#snippet children(close)}
    <div class="body">
      {#if next.data}<Command icon="moveOn" onclick={() => { onpick({ kind: "nextLesson" }); close(); }}>{dueChoice({ kind: "nextLesson" }, today, next.data)}</Command>{/if}
      {#if today}<Command icon="calendar" onclick={() => { pickDate(addDays(today, 1)); close(); }}>{t("tasks.due.tomorrow")}</Command>{/if}
      <Command icon="close" onclick={() => { onpick({ kind: "none" }); close(); }}>{t("tasks.section.noDate")}</Command>
      {#if today}<div class="month"><Month {today} selected={date} onpick={(day) => { pickDate(day); close(); }} /></div>{/if}
      <label class="time">
        <span lang={langOf("tasks.due.time")}>{t("tasks.due.time")}</span>
        <input type="time" value={time} disabled={!date} onchange={(event) => date && onpick(event.currentTarget.value ? { kind: "dateTime", date, time: event.currentTarget.value } : { kind: "date", date })} />
      </label>
    </div>
  {/snippet}
</Popover>

<style>
  .body { padding: 4px 12px 8px; font-size: 14px; }
  .month { margin-top: 6px; padding-top: 8px; border-top: 1px solid var(--line); }
  .time { display: flex; align-items: center; justify-content: space-between; margin-top: 10px; font-weight: 500; }
  input { height: 32px; padding: 0 8px; border-radius: 10px; border: 1px solid var(--edge); background: var(--card); }
  input:disabled { color: var(--pencil); background: var(--nested); border-color: transparent; }
</style>
