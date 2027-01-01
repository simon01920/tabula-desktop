<script lang="ts">
  import { t } from "../../../i18n/index.svelte";
  import type { Playback } from "./playback.svelte.ts";

  let { playback, isFocusable }: { playback: Playback; isFocusable: boolean } = $props();
  /** What is played is filled; a property of the element, which the CSP allows. */
  const fill = (element: HTMLElement) => void element.style.setProperty("--played", `${playback.length ? (100 * playback.time) / playback.length : 0}%`);
</script>

<input type="range" class="track" data-ctl tabindex={isFocusable ? 0 : -1} min="0" max={playback.length || 1} step="1" value={playback.time} aria-label={t("media.position")} aria-valuetext={playback.clock} oninput={(event) => playback.seek(Number(event.currentTarget.value))} {@attach fill} />
