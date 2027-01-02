<script lang="ts">
  import type { TimetableRef } from "../bindings/TimetableRef";
  import { setActiveTimetable } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import { planner } from "./planner.svelte";

  /** The timetables of this school year, to make another one the active one. */
  let { timetables, onclose, ondone }: { timetables: TimetableRef[]; onclose: () => void; ondone: () => void } = $props();
  const id = $props.id();
  // svelte-ignore state_referenced_locally (only where it starts)
  let chosen = $state(timetables.find((item) => item.isActive)?.id);

  async function submit() {
    if (timetables.some((item) => item.id === chosen && item.isActive)) return true;
    const isDone = !!chosen && (await planner.act(() => setActiveTimetable(chosen!)));
    if (isDone) ondone();
    return isDone;
  }
</script>

<Dialog title={t("timetables.title")} confirm="timetables.activate" onsubmit={submit} {onclose}>
  <div role="radiogroup" aria-label={t("timetables.title")}>
    {#each timetables as item (item.id)}
      <label>
        <input type="radio" name="{id}-active" value={item.id} bind:group={chosen} data-first={item.isActive ? "" : undefined} />
        <span>
          <strong>{item.name}</strong>
          <small class="num">
            {#if item.isActive}<b lang={langOf("timetables.active")}>{t("timetables.active")}</b>, {/if}
            {[item.school, item.isFromSchool && t("timetables.fromSchool"), t("share.preview.lessons", item.lessonCount)].filter(Boolean).join(", ")}
          </small>
        </span>
      </label>
    {/each}
  </div>
</Dialog>

<style>
  label { display: flex; align-items: center; gap: 12px; padding: 9px 0; }
  label + label { border-top: 1px solid var(--line); }
  input { flex: none; width: 18px; height: 18px; margin: 0; accent-color: var(--ink); }
  span { display: grid; gap: 1px; min-width: 0; overflow-wrap: anywhere; }
  strong { font-weight: 600; }
  small { font-size: 12.5px; color: var(--pencil); }
  b { font-weight: 600; }
</style>
