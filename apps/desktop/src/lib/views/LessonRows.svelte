<script lang="ts">
  import type { LessonView } from "../bindings/LessonView";
  import { region } from "../i18n/index.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { formatTime } from "./format";
  import { arrows } from "./nav";
  import { lessonCommands } from "./menus";
  import { offer } from "../ui/offers";

  /** The lessons of one day as rows. `note`: the line under the name. `now`: the lesson that is on. */
  let { lessons, selected, now, note, onpick }: { lessons: LessonView[]; selected?: string; now?: string | null; note: (lesson: LessonView) => string; onpick: (lesson: LessonView) => void } = $props();
  const time = (value: string) => formatTime(region(), value);
</script>

<ul {@attach arrows}>
  {#each lessons as lesson, index (lesson.id)}
    {const on = $derived(lesson.id === selected)}
    <li>
      <button type="button" class={["lesson", { on, cancelled: lesson.status === "cancelled" }]} data-cell="{index},0,1,1" data-lesson={lesson.id} aria-current={on ? "true" : undefined} onclick={() => onpick(lesson)} {@attach offer(() => lessonCommands(lesson))}>
        <span class="time num">{time(lesson.startTime)}<small>{time(lesson.endTime)}</small></span>
        <SubjectTile subject={lesson.subject} size={32} />
        <span class="grow"><strong class="cut">{lesson.subject.name}</strong><small class={["cut", lesson.status, { current: lesson.id === now }]}>{note(lesson)}</small></span>
        <span class="room">{lesson.room ?? ""}</span>
      </button>
    </li>
  {/each}
</ul>

<style>
  .lesson { display: flex; align-items: center; gap: 12px; padding: 7px 12px; margin: 0 -12px; width: calc(100% + 24px); border-radius: 14px; }
  .lesson:hover { background: var(--hover); }
  .lesson:active { background: var(--pressed); }
  .lesson:focus-visible { outline-offset: -2px; }
  .lesson.on { background: var(--sel); }
  small { display: block; font-size: 12px; color: var(--pencil); font-weight: 400; }
  strong { font-weight: 600; display: block; }
  .time { width: 44px; font-weight: 500; white-space: nowrap; }
  .room { color: var(--pencil); }
  .modified, .added { color: var(--changed); }
  small.cancelled { color: var(--red); }
  small.current { color: var(--ink); font-weight: 600; }
  .lesson.on small, .lesson.on .room { color: var(--text); }
  .lesson.cancelled strong, .lesson.cancelled .time, .lesson.cancelled .room { text-decoration: line-through; }
</style>
