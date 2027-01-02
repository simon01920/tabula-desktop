<script lang="ts">
  import { resolve } from "$app/paths";
  import type { LessonView } from "../bindings/LessonView";
  import type { WeekView } from "../bindings/WeekView";
  import { tasks } from "../commands";
  import { langOf, region, t } from "../i18n/index.svelte";
  import { formatDate, formatTime } from "./format";
  import LessonTile from "./LessonTile.svelte";
  import { load } from "./load.svelte";
  import { lanes, minutes } from "./logic";
  import MoreLessons from "./MoreLessons.svelte";
  import { arrows } from "./nav";
  import { taskCommands } from "./menus";
  import { offer } from "../ui/offers";

  /** The week by the clock: an hour axis, what is due above it, and the line of the present moment. */
  let { week, now, picked, onlyWeek, onpick }: { week: WeekView; now: number; picked?: string; onlyWeek: (lesson: LessonView) => string | undefined; onpick: (lesson: LessonView) => void } = $props();

  const list = load(() => tasks(), 30_000);
  const open = $derived(list.data?.groups.flatMap((group) => group.tasks).filter((task) => task.kind !== "study") ?? []);
  const lessons = $derived(week.days.flatMap((day) => day.lessons));
  // From a little before the first lesson or period to a little after the last.
  const spans = $derived([...week.periods, ...lessons]);
  const start = $derived(spans.length ? Math.min(...spans.map((item) => minutes(item.startTime))) - 15 : 8 * 60);
  const end = $derived(spans.length ? Math.max(...spans.map((item) => minutes(item.endTime))) + 10 : 16 * 60);
  /** Pixels for a minute: the shortest lesson still holds a line of text. */
  const scale = $derived(Math.min(4, Math.max(1.075, ...lessons.map((lesson) => 20 / Math.max(1, minutes(lesson.endTime) - minutes(lesson.startTime))))));
  const hours = $derived(Array.from({ length: Math.floor(end / 60) - Math.ceil(start / 60) + 1 }, (_, index) => Math.ceil(start / 60) + index));
  const at = (minute: number) => `${((minute - start) / (end - start)) * 100}%`;
  const clock = (minute: number) => `${String(Math.floor(minute / 60) % 24).padStart(2, "0")}:${String(minute % 60).padStart(2, "0")}`;
  /** The minute of the day now, read off a lesson: the zone is the app's, not the browser's. */
  const nowMinute = $derived.by(() => {
    // shortcut: read off a lesson of another day, it is an hour off in the week of a clock change; upgrade when the core gives the local time.
    const lesson = week.days.find((day) => day.isToday)?.lessons[0] ?? lessons[0];
    if (!lesson || !now || !week.days.some((day) => day.isToday)) return null;
    const minute = Math.floor(minutes(lesson.startTime) + (now - lesson.start) / 60_000);
    const today = ((minute % 1440) + 1440) % 1440;
    return today > start && today < end ? today : null;
  });
  /** Two lanes at most. The first lesson of the second lane carries the rest of its group. */
  const blocks = (list: LessonView[]) => {
    const all = lanes(list);
    return all.filter((item) => item.lane < 2).map((item) => {
      const others = all.filter((other) => other.group === item.group);
      const isFirst = others.find((other) => other.lane === 1) === item;
      return { ...item, of: Math.min(item.of, 2), rest: isFirst ? others.filter((other) => other.lane > 1).map((other) => other.lesson) : [] };
    });
  };
</script>

<div class="week" style:--days={week.days.length} style:--height="{Math.max(500, Math.round((end - start) * scale))}px">
  <div class="heads">
    <span></span>
    {#each week.days as day (day.date)}
      <h2 class={{ today: day.isToday }}>{formatDate(region(), day.date, { weekday: "short" })} <span class="num">{Number(day.date.slice(8))}</span>{#if day.holidayName}<small class="cut">{day.holidayName}</small>{/if}</h2>
    {/each}
  </div>
  <div class="dues">
    <small lang={langOf("timetable.due")}>{t("timetable.due")}</small>
    {#each week.days as day (day.date)}
      {const due = $derived(open.filter((task) => task.dueDate === day.date))}
      <div>
        {#each due.slice(0, 1) as task (task.id)}
          <a class="due" {@attach offer(() => taskCommands(task, { onopen: true }))} style:--s={task.subject?.color ?? "var(--edge)"} href="{resolve('/tasks')}?task={task.id}" aria-label={[task.title, task.subject?.name].filter(Boolean).join(", ")}><span class="cut">{task.title}</span></a>
        {/each}
        {#if due.length > 1}<a class="rest num" href={resolve("/tasks")} aria-label={t("nav.more", due.length - 1)} lang={langOf("nav.more")}>+{due.length - 1}</a>{/if}
      </div>
    {/each}
  </div>
  <div class="hours" {@attach arrows}>
    <div class="axis num" aria-hidden="true">{#each hours as hour (hour)}<small style:top={at(hour * 60)}>{formatTime(region(), clock(hour * 60))}</small>{/each}</div>
    {#each hours as hour (hour)}<hr style:top={at(hour * 60)} />{/each}
    {#each week.days as day, column (day.date)}
      <section aria-label={formatDate(region(), day.date, { weekday: "long", day: "numeric", month: "long" })}>
        {#if day.isToday && nowMinute !== null}<i style:top={at(nowMinute)}></i>{/if}
        {#each blocks(day.lessons) as { lesson, lane, of, rest }, row (lesson.id)}
          <div
            class="block"
            style:top={at(minutes(lesson.startTime))}
            style:height="{((minutes(lesson.endTime) - minutes(lesson.startTime)) / (end - start)) * 100}%"
            style:left="{(lane / of) * 100}%"
            style:width="{100 / of}%"
          >
            <LessonTile {lesson} {now} event current={lesson.id === week.currentLessonId} selected={lesson.id === picked} week={onlyWeek(lesson)} cell="{row * 2},{column},1,1" {onpick} />
            {#if rest.length}<div class="more"><MoreLessons lessons={rest} cell="{row * 2 + 1},{column},1,1" {onpick} /></div>{/if}
          </div>
        {/each}
      </section>
    {/each}
    {#if nowMinute !== null}<div class="line" style:top={at(nowMinute)}><b class="num">{formatTime(region(), clock(nowMinute))}</b></div>{/if}
  </div>
</div>

<style>
  .week { flex: 1; display: flex; flex-direction: column; min-width: calc(var(--days) * 90px + 50px); }
  .heads, .dues, .hours { display: grid; grid-template-columns: 50px repeat(var(--days), minmax(0, 1fr)); flex: none; }
  h2 { font-weight: 500; font-size: 15px; letter-spacing: 0; line-height: 1.45; text-align: center; color: var(--pencil); padding: 4px 0 8px; min-width: 0; }
  h2 small { display: block; font-size: 12px; font-weight: 400; }
  .today { color: var(--text); font-weight: 600; }
  .today .num { background: var(--btn); color: var(--on-btn); border-radius: 8px; padding: 2px 7px; margin-left: 2px; }
  .dues { border: solid var(--line); border-width: 1px 0; padding: 5px 0; align-items: center; min-height: 34px; }
  small { font-size: 12px; color: var(--pencil); }
  .dues > div { padding: 0 3px; min-width: 0; display: flex; gap: 3px; }
  .due { flex: 1; min-width: 0; display: flex; font-size: 12px; font-weight: 600; line-height: 22px; padding: 0 8px 0 11px; border-radius: 7px; position: relative; overflow: hidden; background: color-mix(in srgb, var(--s) 22%, var(--card)); color: color-mix(in srgb, var(--s) 34%, var(--toward)); }
  .due::before { content: ""; position: absolute; left: 0; top: 0; bottom: 0; width: 4px; background: var(--s); }
  .due:hover { box-shadow: inset 0 0 0 1.5px color-mix(in srgb, currentColor 40%, transparent); }
  .due:focus-visible { outline-offset: 1px; }
  .rest { flex: none; font-size: 12px; font-weight: 600; line-height: 22px; padding: 0 6px; border-radius: 7px; background: var(--nested); }
  .hours { flex: 1 0 var(--height); position: relative; }
  hr { position: absolute; left: 50px; right: 0; margin: 0; border: 0; border-top: 1px solid var(--line); }
  .axis { position: relative; }
  .axis small { position: absolute; transform: translateY(-50%); }
  section { position: relative; border-left: 1px solid var(--line); z-index: 1; }
  .block { position: absolute; padding: 0 4px 0 3px; }
  .more { position: absolute; right: 8px; bottom: 4px; }
  .line { position: absolute; left: 0; right: 0; border-top: 1.5px solid var(--red); pointer-events: none; }
  .line b { position: absolute; left: 0; top: -11px; font-size: 12px; line-height: 20px; font-weight: 700; background: var(--red); color: var(--card); border-radius: 7px; padding: 0 6px; }
  i { position: absolute; left: -5px; width: 10px; height: 10px; margin-top: -5px; border-radius: 50%; background: var(--red); box-shadow: 0 0 0 2px var(--card); z-index: 4; pointer-events: none; }
</style>
