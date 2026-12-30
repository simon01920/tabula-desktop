<script lang="ts">
  import type { ExamView } from "../bindings/ExamView";
  import type { StudyOptionsInput } from "../bindings/StudyOptionsInput";
  import type { StudyPlanAnswer } from "../bindings/StudyPlanAnswer";
  import { setStudyPlan, studyPlan } from "../commands";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { formatDate, formatDuration, formatTime } from "./format";
  import { load } from "./load.svelte";
  import { problemOf } from "./form.svelte";

  /** Choices, and the sessions they give. Nothing is saved before "Use this plan". `hasOpen`: open sessions will be replaced. */
  let { exam, first, hasOpen, onclose }: { exam: ExamView; first: StudyPlanAnswer; hasOpen: boolean; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally (only where it starts)
  let options = $state<StudyOptionsInput>({ ...first.options });
  const plan = load(() => studyPlan(exam.id, $state.snapshot(options)), 60_000);
  const shown = $derived(plan.data ?? first);
  let refused = $state.raw<string>();
  const places = [["inFreePeriods", "exams.plan.free"], ["afterSchool", "exams.plan.after"], ["onDaysOff", "exams.plan.daysOff"]] as const;
</script>

<Dialog
  title={t("exams.plan.make")}
  confirm="exams.plan.use"
  problem={shown.sessions.length ? refused : "exams.plan.noRoom"}
  onsubmit={async () => shown.sessions.length > 0 && !(refused = await problemOf(() => setStudyPlan(exam.id, shown.sessions)))}
  {onclose}
>
  <div class="pair">
    <Field label="exams.plan.count">
      {#snippet children(attributes)}<select {...attributes} data-first value={String(options.sessions)} onchange={(event) => (options.sessions = Number(event.currentTarget.value))}>{#each { length: 20 }, index (index)}<option value={String(index + 1)}>{index + 1}</option>{/each}</select>{/snippet}
    </Field>
    <Field label="exams.plan.length">
      {#snippet children(attributes)}<select {...attributes} value={String(options.minutes)} onchange={(event) => (options.minutes = Number(event.currentTarget.value))}>{#each [...new Set([25, 45, 60, 90, first.options.minutes])].sort((a, b) => a - b) as minutes (minutes)}<option value={String(minutes)}>{formatDuration(region(), minutes * 60_000)}</option>{/each}</select>{/snippet}
    </Field>
    <Field label="exams.plan.latest">
      {#snippet children(attributes)}<input {...attributes} type="time" value={options.latestEnd} onchange={(event) => event.currentTarget.value && (options.latestEnd = event.currentTarget.value)} />{/snippet}
    </Field>
  </div>
  <Field label="exams.plan.when" group>
    {#each places as [key, text] (key)}<label class="place" lang={langOf(text)}><Checkbox square label={t(text)} bind:checked={options[key]} />{t(text)}</label>{/each}
  </Field>
  <Field label="exams.plan" group>
    <ul class="num">
      {#each shown.sessions as session (`${session.date}${session.start}`)}
        <li><span class="date">{formatDate(region(), session.date)}</span><span class="q">{t("today.timeRange", formatTime(region(), session.start), formatTime(region(), session.end))}</span><span class="grow cut">{session.topic ?? exam.title}</span></li>
      {/each}
    </ul>
  </Field>
  {#if shown.unplaced}<p class="q" lang={langOf("exams.plan.unplaced")}>{t("exams.plan.unplaced", shown.unplaced)}</p>{/if}
  {#if hasOpen}<p class="q" lang={langOf("exams.plan.replaces")}>{t("exams.plan.replaces")}</p>{/if}
</Dialog>

<style>
  .pair { display: grid; grid-template-columns: repeat(auto-fit, minmax(110px, 1fr)); gap: 12px; align-items: start; }
  .place { display: flex; align-items: center; gap: 10px; min-height: 28px; }
  ul { width: 100%; display: grid; gap: 2px; font-size: 13px; }
  li { display: flex; flex-wrap: wrap; gap: 2px 12px; min-height: 26px; align-items: center; }
  .date { min-width: 78px; font-weight: 500; }
</style>
