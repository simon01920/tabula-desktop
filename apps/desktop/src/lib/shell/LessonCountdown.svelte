<script lang="ts">
  import { langOf, region, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import ProgressRing from "../ui/ProgressRing.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { formatDuration, formatTime } from "../views/format";
  import type { Countdown } from "./countdown";

  /** Information only: no hover, no focus, no click. `compact`: the ring in the title bar while the sidebar is closed. */
  let { now, compact = false }: { now: Countdown; compact?: boolean } = $props();
  const key = $derived(now.isBreak ? "countdown.untilNext" : "countdown.lesson");
  const label = $derived(t(key, now.minutes, now.lesson.subject.name, formatTime(region(), now.lesson.endTime)));
</script>

{#snippet minutes()}<span class={["minutes num", { last: now.isLast }]}>{formatDuration(region(), now.minutes * 60_000)}</span>{/snippet}

<div class={compact ? "compact" : "foot"} role="timer" data-foot={compact ? undefined : ""} aria-label={label} lang={langOf(key)}>
  <!-- Hidden: the name of the whole says it in one sentence. -->
  <div aria-hidden="true">
    {#if compact}
      <ProgressRing value={now.passed} quiet={now.isBreak} />
      {#if now.isBreak}<span class="word">{t("countdown.break")}</span>{/if}
      {@render minutes()}
    {:else}
      {#if now.isBreak}<span class="cup"><Icon name="cup" /></span>{:else}<SubjectTile subject={now.lesson.subject} size={18} />{/if}
      <div class="grow">
        <div class="line"><span class="name cut">{now.isBreak ? t("countdown.break") : now.lesson.subject.name}</span>{@render minutes()}</div>
        <div class="bar"><i class={{ quiet: now.isBreak }} style:width="{now.passed * 100}%"></i></div>
      </div>
    {/if}
  </div>
</div>

<style>
  .foot { flex: none; border-top: 1px solid var(--line); margin: 0 12px; padding: 9px 9px 11px; font-size: 13px; }
  .compact { flex: none; font-size: 13px; margin: 0 8px 0 5px; }
  .foot > div, .compact > div { display: flex; align-items: center; gap: 10px; white-space: nowrap; }
  .compact > div { gap: 7px; }
  .cup { width: 18px; height: 18px; display: grid; place-items: center; color: var(--pencil); flex: none; }
  .line { display: flex; gap: 8px; align-items: baseline; justify-content: space-between; margin-bottom: 5px; }
  .name, .word { font-weight: 500; }
  .minutes { color: var(--pencil); font-weight: 500; flex: none; }
  /* Past the edge by its own padding, so that neither the digits nor the row move. */
  .last { color: #000; font-weight: 650; padding: 1px 6px; margin: -1px -5px -1px 0; background: var(--marker) 0 0 / 100% 100% no-repeat; }
  .bar { height: 3px; border-radius: 2px; background: var(--sel); overflow: hidden; }
  i { display: block; height: 100%; background: var(--btn); border-radius: 2px; }
  .quiet { background: var(--edge); }
  @media (max-width: 599px) { .word { display: none; } }
  @media (forced-colors: active) { .bar { border: 1px solid; height: 5px; } i { background: Highlight; } .last { background: Mark; color: MarkText; } }
</style>
