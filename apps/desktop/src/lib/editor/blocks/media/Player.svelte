<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import type { Snippet } from "svelte";
  import { t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import type { Block } from "./block.svelte.ts";
  import { timeText } from "./logic.ts";
  import { Playback } from "./playback.svelte.ts";
  import Track from "./Track.svelte";

  /** A sound inside its card. */
  let { block, oncannot, children }: { block: Block; oncannot: () => void; children: Snippet } = $props();
  const sound = new Playback();
  const src = $derived(convertFileSrc(block.file!.id, "tabula-file"));
  export const press = (key: string) => sound.press(key);
  const SPEEDS = [1, 1.25, 1.5, 2, 0.75];
</script>

<audio preload="metadata" {@attach sound.attach(src)} bind:paused={sound.isPaused} bind:currentTime={sound.time} bind:duration={sound.length} bind:playbackRate={sound.rate} onerror={() => sound.element?.getAttribute("src") && oncannot()}></audio>
<button type="button" class="round" data-ctl tabindex={block.selected ? 0 : -1} aria-label={t(sound.isPaused ? "media.play" : "media.pause")} onclick={sound.toggle}><Icon name={sound.isPaused ? "playFill" : "pause"} size={18} /></button>
<span class="about">
  {@render children()}
  <span class="row">
    <span class="time">{timeText(sound.time)}</span>
    <Track playback={sound} isFocusable={block.selected} />
    <span class="time">{timeText(sound.length)}</span>
  </span>
</span>
<button type="button" class="speed" data-ctl tabindex={block.selected ? 0 : -1} aria-label="{t('media.speed')} {sound.rate}×" onclick={() => (sound.rate = SPEEDS[(SPEEDS.indexOf(sound.rate) + 1) % SPEEDS.length])}>{sound.rate}×</button>
