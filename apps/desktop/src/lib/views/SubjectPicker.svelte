<script lang="ts">
  import type { SubjectView } from "../bindings/SubjectView";
  import { langOf, t } from "../i18n/index.svelte";
  import Chip from "../ui/Chip.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";

  let { subjects, value, onpick }: { subjects: SubjectView[]; value: string | null; onpick: (id: string | null) => void } = $props();
  const chosen = $derived(subjects.find((subject) => subject.id === value));
</script>

<Popover label={t("tasks.filter.title")} role="menu">
  {#snippet trigger(attributes)}
    <Chip add={!chosen} icon={chosen ? undefined : "plus"} {...attributes} aria-label="{t('tasks.filter.title')}: {chosen?.name ?? t('today.noSubject')}">{#if chosen}<SubjectTile subject={chosen} size={18} />{chosen.name}{:else}{t("tasks.filter.title")}{/if}</Chip>
  {/snippet}
  {#snippet children(close)}
    {#each subjects as subject (subject.id)}<MenuItem checked={subject.id === value} onpick={() => { close(); onpick(subject.id); }}><span class="item"><SubjectTile {subject} size={18} />{subject.name}</span></MenuItem>{/each}
    <MenuItem checked={!chosen} lang={langOf("today.noSubject")} onpick={() => { close(); onpick(null); }}>{t("today.noSubject")}</MenuItem>
  {/snippet}
</Popover>

<style>
  .item { display: flex; align-items: center; gap: 10px; }
</style>
