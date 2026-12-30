<script lang="ts">
  import type { AbsenceSettingsInput } from "../bindings/AbsenceSettingsInput";
  import { updateAbsenceSettings } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { EditForm } from "./form.svelte";

  /** What counts as an absence, over which dates, and the usual limit. `from`, `to`: the dates that count now. */
  let { opened, from, to, onclose }: { opened: AbsenceSettingsInput; from: string; to: string; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally (the form keeps what it was opened with)
  const form = new EditForm<AbsenceSettingsInput>(opened);
  const values = form.values;
  // svelte-ignore state_referenced_locally
  let limit = $state(String(opened.defaultAllowance ?? ""));
  let isWrong = $state(false);
  const period = $derived(values.period);
  // One term by name, or a choice of a newer app version, stays as it is until another is chosen.
  // svelte-ignore state_referenced_locally
  const kept = opened.period.kind === "term" || opened.period.kind === "unknown" ? opened.period : undefined;

  function choose(kind: string) {
    if (kind === "currentTerm" || kind === "schoolYear") values.period = { kind };
    else if (kind === "range") values.period = { kind, start: from, end: to };
    else if (kept) values.period = kept;
  }
  async function save() {
    isWrong = values.mode !== "overall" && !!limit.trim() && !(/^\d+$/.test(limit.trim()) && Number(limit) <= 999);
    if (isWrong) return false;
    if (values.mode !== "overall") values.defaultAllowance = limit.trim() ? Number(limit) : null;
    return form.save(updateAbsenceSettings);
  }
</script>

<Dialog title={t("absences.settings")} confirm="edit.save" note={form.theirs && "edit.overtaken"} problem={form.problem("defaultAllowance", "period")} onsubmit={save} {onclose}>
  {#if values.mode !== "overall"}<Field label="absences.limit" error={isWrong ? "absences.limit.wrong" : form.error("defaultAllowance")}>{#snippet children(attributes)}<input {...attributes} data-first inputmode="numeric" autocomplete="off" placeholder={t("absences.state.noLimit")} bind:value={limit} />{/snippet}</Field>{/if}
  <Field label="absences.mode">
    {#snippet children(attributes)}
      <select {...attributes} data-first={values.mode === "overall" ? "" : undefined} bind:value={values.mode}>
        <option value="perCourse" lang={langOf("absences.mode.perCourse")}>{t("absences.mode.perCourse")}</option>
        <option value="overall" lang={langOf("absences.mode.overall")}>{t("absences.mode.overall")}</option>
        {#if !["perCourse", "overall"].includes(opened.mode)}<option value={opened.mode}>{opened.mode}</option>{/if}
      </select>
    {/snippet}
  </Field>
  <Field label="grades.period" error={period.kind === "range" ? undefined : form.error("period")}>
    {#snippet children(attributes)}
      <select {...attributes} value={period.kind} onchange={(event) => choose(event.currentTarget.value)}>
        <option value="currentTerm">{t("grades.period.term")}</option>
        <option value="schoolYear">{t("grades.period.schoolYear")}</option>
        <option value="range" lang={langOf("absences.period.own")}>{t("absences.period.own")}</option>
        {#if kept}<option value={kept.kind} lang={langOf("absences.period.kept")}>{t("absences.period.kept")}</option>{/if}
      </select>
    {/snippet}
  </Field>
  {#if period.kind === "range"}
    <div class="pair">
      <Field label="edit.field.start">{#snippet children(attributes)}<input {...attributes} type="date" bind:value={period.start} />{/snippet}</Field>
      <Field label="edit.field.end" error={form.error("period")}>{#snippet children(attributes)}<input {...attributes} type="date" bind:value={period.end} />{/snippet}</Field>
    </div>
  {/if}
</Dialog>

<style>
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; align-items: start; }
</style>
