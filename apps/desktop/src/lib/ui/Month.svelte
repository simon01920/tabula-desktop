<script lang="ts">
  import type { Snippet } from "svelte";
  import { langOf, region, t } from "../i18n/index.svelte";
  import { addDays, formatDate, upperFirst } from "../views/format";
  import { monthDays } from "../views/logic";
  import Button from "./Button.svelte";

  /**
   * A month to choose a day from. `from` to `to` is the week that is shown elsewhere on the page. `marks`: a stroke in a
   * subject's colour under a day, with what it stands for; `below` is given the first day of the month that is shown.
   */
  let { today, selected, from = "", to = "", marks = {}, onpick, below }: {
    today: string; selected?: string; from?: string; to?: string; marks?: Record<string, { color: string; text: string }>; onpick: (date: string) => void; below?: Snippet<[string]>;
  } = $props();
  // Follows the chosen day, until another month is turned to.
  let start = $derived(`${(selected ?? (from || today)).slice(0, 8)}01`);
  let node: HTMLElement;
  const days = $derived(monthDays(start));
  const stop = $derived([selected, today, start].find((date) => date?.startsWith(start.slice(0, 7))));
  const turn = (months: number) => (start = `${addDays(start, months < 0 ? -1 : 31).slice(0, 8)}01`);

  function onkeydown(event: KeyboardEvent) {
    const date = (event.target as HTMLElement).dataset.date;
    const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7, PageUp: -28, PageDown: 28 }[event.key];
    if (!date || !step || event.altKey || event.ctrlKey || event.metaKey) return;
    event.preventDefault();
    const next = addDays(date, step);
    if (!days.includes(next)) start = `${next.slice(0, 8)}01`;
    requestAnimationFrame(() => node.querySelector<HTMLElement>(`[data-date="${next}"]`)?.focus());
  }
</script>

<div class="head">
  <strong class="grow" aria-live="polite">{upperFirst(region(), formatDate(region(), start, { month: "long", year: "numeric" }))}</strong>
  <Button kind="icon" icon="back" label={t("month.previous")} lang={langOf("month.previous")} onclick={() => turn(-1)} />
  <Button kind="icon" icon="forward" label={t("month.next")} lang={langOf("month.next")} onclick={() => turn(1)} />
</div>
<!-- svelte-ignore a11y_no_static_element_interactions (the arrows move between its buttons) -->
<div class="days num" bind:this={node} {onkeydown}>
  {#each days.slice(0, 7) as date (date)}<small aria-hidden="true">{upperFirst(region(), formatDate(region(), date, { weekday: "short" })).slice(0, 2)}</small>{/each}
  {#each days as date (date)}
    <button
      type="button"
      class={{ other: date.slice(0, 7) !== start.slice(0, 7), week: date >= from && date <= to, today: date === today, chosen: date === selected }}
      data-date={date}
      tabindex={date === stop ? 0 : -1}
      aria-label={[formatDate(region(), date, { weekday: "long", day: "numeric", month: "long", year: "numeric" }), marks[date]?.text].filter(Boolean).join(", ")}
      aria-current={date === today ? "date" : undefined}
      aria-pressed={date === selected}
      onclick={() => onpick(date)}>{Number(date.slice(8))}{#if marks[date]}<i style:--s={marks[date].color}></i>{/if}</button>
  {/each}
</div>
{@render below?.(start)}

<style>
  .head { display: flex; align-items: center; margin-bottom: 2px; }
  strong { font-weight: 600; }
  .days { display: grid; grid-template-columns: repeat(7, 1fr); text-align: center; row-gap: 1px; }
  small { font-size: 11px; color: var(--pencil); line-height: 20px; }
  button { position: relative; line-height: 25px; font-size: 13px; text-align: center; }
  i { position: absolute; left: 50%; bottom: -1px; width: 14px; height: 4px; margin-left: -7px; border-radius: 2px; background: var(--s); }
  button:hover { background: var(--hover); border-radius: 9px; }
  button:focus-visible { outline-offset: -2px; border-radius: 9px; }
  .other { color: var(--pencil); }
  .week, .week:hover { background: var(--sel); border-radius: 0; }
  .week.other { color: var(--text); }
  .chosen { box-shadow: inset 0 0 0 2px var(--ink); border-radius: 9px; }
  .today, .today:hover { background: var(--btn); color: var(--on-btn); border-radius: 9px; font-weight: 600; }
  @media (forced-colors: active) { i { background: CanvasText; } .today { outline: 2px solid Highlight; } }
</style>
