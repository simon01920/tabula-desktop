<script lang="ts">
  import type { LessonView } from "../bindings/LessonView";
  import { langOf, region, t } from "../i18n/index.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import { formatTime } from "./format";

  /** "+2" for the lessons that do not fit beside two others. */
  let { lessons, cell, onpick }: { lessons: LessonView[]; cell: string; onpick: (lesson: LessonView) => void } = $props();
</script>

<Popover label={t("nav.more", lessons.length)} role="menu">
  {#snippet trigger(attributes)}<button type="button" class="num" data-cell={cell} aria-label={t("nav.more", lessons.length)} lang={langOf("nav.more")} {...attributes}>+{lessons.length}</button>{/snippet}
  {#snippet children(close)}
    {#each lessons as lesson (lesson.id)}
      <MenuItem onpick={() => { close(); onpick(lesson); }}>{[lesson.subject.name, formatTime(region(), lesson.startTime), lesson.room].filter(Boolean).join(", ")}</MenuItem>
    {/each}
  {/snippet}
</Popover>

<style>
  button { flex: none; min-width: 26px; min-height: 24px; padding: 0 5px; border-radius: 9px; font-size: 12px; font-weight: 600; text-align: center; background: var(--nested); box-shadow: 0 0 0 1px var(--line2); }
  button:hover { background: var(--sel); }
</style>
