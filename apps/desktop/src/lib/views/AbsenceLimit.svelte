<script lang="ts">
  import { setSubjectAllowance } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { problemOf } from "./form.svelte";

  /** How many lessons of one subject and type may be missed. `own`: the subject has a limit of its own already. */
  let { name, subjectId, lessonType, allowance, own, onclose }: { name: string; subjectId: string; lessonType: string | null; allowance: number | null; own: boolean; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally (only where they start)
  let isOwn = $state(own);
  // svelte-ignore state_referenced_locally
  let text = $state(String(allowance ?? ""));
  let isWrong = $state(false);
  let refused = $state.raw<string>();

  async function save() {
    const limit = Number(text);
    isWrong = isOwn && !(/^\d+$/.test(text.trim()) && limit <= 999);
    return !isWrong && !(refused = await problemOf(() => setSubjectAllowance(subjectId, lessonType ?? undefined, isOwn ? limit : undefined)));
  }
</script>

<Dialog title="{t('absences.limit')}: {name}" confirm="edit.save" problem={refused} onsubmit={save} {onclose}>
  <Field label="absences.limit.from">
    {#snippet children(attributes)}
      <select {...attributes} data-first value={isOwn ? "own" : ""} onchange={(event) => (isOwn = event.currentTarget.value === "own")}>
        <option value="" lang={langOf("absences.limit.usual")}>{t("absences.limit.usual")}</option>
        <option value="own" lang={langOf("absences.limit.own")}>{t("absences.limit.own")}</option>
      </select>
    {/snippet}
  </Field>
  {#if isOwn}<Field label="absences.limit.number" error={isWrong ? "absences.limit.wrong" : undefined}>{#snippet children(attributes)}<input {...attributes} inputmode="numeric" autocomplete="off" bind:value={text} />{/snippet}</Field>{/if}
</Dialog>
