<script lang="ts">
  import type { PeriodView } from "../bindings/PeriodView";
  import type { SlotInput } from "../bindings/SlotInput";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Field from "../ui/Field.svelte";
  import { formatTime } from "./format";

  /** When a lesson is: one of the day's periods, or a time of its own. */
  let { slot = $bindable(), periods, error }: { slot: SlotInput | null; periods: PeriodView[]; error?: string } = $props();
  const choices = $derived(periods.filter((period) => period.kind === "lesson"));
  const own = $derived(slot?.kind === "time" ? slot : undefined);
  const chosen = $derived(slot?.kind === "period" ? slot.periodId : "");

  function choose(id: string) {
    const before = choices.find((period) => period.id === chosen);
    slot = id ? { kind: "period", periodId: id, span: slot?.kind === "period" ? slot.span : 1 } : { kind: "time", start: before?.startTime ?? "08:00", end: before?.endTime ?? "08:45" };
  }
</script>

{#if choices.length}
  <Field label="edit.field.time" error={slot?.kind === "time" ? undefined : error}>
    {#snippet children(attributes)}
      <select {...attributes} value={chosen} onchange={(event) => choose(event.currentTarget.value)}>
        {#each choices as period (period.id)}
          <option value={period.id}>{period.label ?? (period.number === null ? "" : t("timetable.detail.period", period.number))}, {t("today.timeRange", formatTime(region(), period.startTime), formatTime(region(), period.endTime))}</option>
        {/each}
        <option value="" lang={langOf("edit.time.other")}>{t("edit.time.other")}</option>
      </select>
    {/snippet}
  </Field>
{/if}
{#if own}
  <div class="pair">
    <Field label="edit.field.start">{#snippet children(attributes)}<input {...attributes} type="time" value={own.start} onchange={(event) => (slot = { ...own, start: event.currentTarget.value })} />{/snippet}</Field>
    <Field label="edit.field.end" {error}>{#snippet children(attributes)}<input {...attributes} type="time" value={own.end} onchange={(event) => (slot = { ...own, end: event.currentTarget.value })} />{/snippet}</Field>
  </div>
{/if}

<style>
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; align-items: start; }
</style>
