<script lang="ts">
  import type { LessonView } from "../bindings/LessonView";
  import { kindName, langOf, region, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";
  import { formatDate, formatTime } from "./format";
  import { shortCode, symbolOf, textOn } from "./logic";
  import { periodText, roomText } from "./texts";
  import { lessonCommands } from "./menus";
  import { offer } from "../ui/offers";

  /**
   * A lesson in the grid, or with `event` in the week by the clock. `low`: two lessons share the cell.
   * `week`: the letter or number of the only week it is taught in.
   */
  let { lesson, now, current = false, selected = false, event = false, low = false, week, cell, onpick }: {
    lesson: LessonView; now: number; current?: boolean; selected?: boolean; event?: boolean; low?: boolean; week?: string; cell: string; onpick: (lesson: LessonView) => void;
  } = $props();

  const signs = { cancelled: ["close", "lesson.status.cancelled"], absent: ["absences", "lesson.badge.absent"], exam: ["exams", "lesson.badge.exam"], tasks: ["tasks", "timetable.sign.tasks"], change: ["change", "lesson.status.modified"], added: ["plus", "lesson.status.added"] } as const satisfies Record<string, [IconName, string]>;
  // One badge: the first, as the core orders them. An extra lesson is a change with its own sign.
  const badge = $derived(lesson.badges[0] === "change" && lesson.status === "added" ? "added" : lesson.badges[0]);
  const isCancelled = $derived(lesson.status === "cancelled");
  const time = $derived(formatTime(region(), lesson.startTime));
  const label = $derived(
    [
      lesson.subject.name,
      formatDate(region(), lesson.date, { weekday: "long" }),
      periodText(lesson) || time,
      lesson.room && roomText(lesson.room),
      current && t("now.marker"),
      lesson.status !== "scheduled" && kindName("lesson.status", lesson.status),
      ...lesson.changes.map((name) => kindName("schedule.change", name)),
      ...lesson.badges.filter((name) => name !== "cancelled" && name !== "change").map((name) => (name === "tasks" ? t("lesson.badge.tasks", lesson.openTasks) : t(signs[name][1]))),
      week && t("timetable.sign.onlyWeek", week),
    ].filter(Boolean).join(", "),
  );
</script>

<button
  type="button"
  class={["lesson", { event, low, current, selected, cancelled: isCancelled, past: isCancelled || lesson.end <= now }]}
  style:--s={lesson.subject.color}
  style:--t={textOn(lesson.subject.color)}
  data-cell={cell}
  data-lesson={lesson.id}
  aria-label={label}
  aria-current={current ? "time" : undefined}
  aria-pressed={selected}
  onclick={() => onpick(lesson)}
  {@attach offer(() => lessonCommands(lesson))}
>
  <span class="lines">
    {#if event}
      <span class="title cut">{lesson.subject.name}</span>
      <span class="place cut num">{[time, lesson.room].filter(Boolean).join(", ")}</span>
    {:else}
      <span class="head"><span class="emoji">{symbolOf(lesson.subject)}</span></span>
      <span class="code">{shortCode(lesson.subject)}</span>
      <span class="place cut">{lesson.room ?? ""}</span>
      <span class="teacher cut">{lesson.teacher ?? ""}</span>
    {/if}
  </span>
  {#if badge}<span class={["badge", badge]} lang={langOf(signs[badge][1])}><Icon name={signs[badge][0]} size={12} stroke={2.2} /></span>
  {:else if week}<span class="week">{week}</span>{/if}
</button>

<style>
  .lesson { --f: color-mix(in srgb, var(--s) 22%, var(--card)); --c: color-mix(in srgb, var(--s) 34%, var(--toward)); --e: var(--s); position: relative; display: block; width: 100%; height: var(--tile, 100%); container-type: size; border-radius: 11px; background: var(--f); color: var(--c); overflow: hidden; }
  .lesson::before { content: ""; position: absolute; left: 0; top: 0; bottom: 0; width: 4px; background: var(--e); }
  :global([data-theme="dark"]) .lesson { --f: color-mix(in srgb, var(--s) 27%, var(--card)); --c: color-mix(in srgb, var(--s) 38%, var(--toward)); }
  .lines { display: flex; flex-direction: column; height: 100%; padding: 8px 4px 7px 11px; }
  /* Never squeezed: what does not fit whole is left out, by the height of the tile. */
  .lines > * { flex: none; }
  .head { height: 22px; }
  .emoji { font-size: 16px; line-height: 1.2; font-family: "Segoe UI Emoji", "Apple Color Emoji", sans-serif; }
  .code { font-weight: 700; font-size: 15px; margin-top: auto; }
  .place, .teacher { font-size: 12px; line-height: 1.35; max-width: 100%; }
  .lesson:hover:not(.current) { box-shadow: inset 0 0 0 1.5px color-mix(in srgb, currentColor 40%, transparent); }
  .lesson.past { --f: color-mix(in srgb, var(--s) 9%, var(--card)); --c: var(--pencil); --e: color-mix(in srgb, var(--s) 45%, var(--card)); }
  .past .emoji { opacity: 0.6; }
  .cancelled { outline: 1.5px dashed var(--line2); outline-offset: -1.5px; }
  .cancelled :is(.code, .place, .teacher, .title) { text-decoration: line-through; }
  .lesson.current { --f: var(--s); --c: var(--t); box-shadow: 0 0 0 2px #000, inset 0 0 0 3px var(--hl); }
  .current::before { display: none; }
  .selected, .lesson:focus-visible { outline: 2px solid var(--ink); outline-offset: 1.5px; }
  .badge { position: absolute; top: 6px; right: 6px; width: 21px; height: 21px; border-radius: 50%; background: var(--card); color: var(--text); display: grid; place-items: center; box-shadow: 0 0 0 1px var(--line); }
  .badge.cancelled, .badge.absent { color: var(--red); outline: 0; }
  .badge.change { color: var(--changed); }
  .week { position: absolute; top: 8px; right: 7px; font-size: 11px; font-weight: 700; border: 1.5px solid; border-radius: 5px; padding: 0 5px; line-height: 17px; }

  .event { height: 100%; border-radius: 9px; }
  .event .lines { padding: 6px 26px 4px 12px; }
  .event .title { font-weight: 600; font-size: 13px; line-height: 1.35; max-width: 100%; }
  .event .badge, .event .week { top: min(7px, 50cqh - 10.5px); right: 4px; }
  /* Two in one cell: only what tells them apart. */
  .low { height: 100%; flex: 1; min-width: 0; }
  .low .lines { justify-content: center; padding: 0 4px 0 9px; }
  .low .head, .low .teacher, .low .place { display: none; }
  .low .code { margin: 0; font-size: 13px; }
  .low .badge, .low .week { top: 50%; right: 4px; transform: translateY(-50%); }

  @media (max-width: 1179px) {
    .lines { padding: 6px 6px 5px 10px; }
    .head { height: 20px; }
    .teacher { display: none; }
    .code { font-size: 14px; }
    .badge { top: 4px; right: 8px; }
    .week { top: 6px; right: 9px; }
  }
  @container (max-height: 91px) { .teacher { display: none; } }
  @container (max-height: 67px) { .lesson:not(.event) .place { display: none; } }
  @container (max-height: 51px) { .head { display: none; } }
  @container (max-height: 43px) { .event .place { display: none; } }
  @container (max-height: 27px) { .event .lines { padding-block: 0; justify-content: center; } }
  @media (forced-colors: active) { .lesson { forced-color-adjust: none; outline: 1px solid CanvasText; } .selected { outline: 3px solid Highlight; } }
</style>
