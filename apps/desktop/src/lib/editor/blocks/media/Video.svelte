<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import type { Block } from "./block.svelte.ts";
  import FileMenu from "./FileMenu.svelte";
  import Grips from "./Grips.svelte";
  import { Playback } from "./playback.svelte.ts";
  import Track from "./Track.svelte";
  import { kindText, size } from "./words.ts";

  /** A video with its controls on the picture, resized like a picture, and a line with its name below. */
  let { block, oncannot }: { block: Block; oncannot: () => void } = $props();
  const video = new Playback();
  let frame = $state<HTMLElement>();
  let preview = $state<number | null>(null);
  let shape = $state<[number, number]>();
  let isResting = $state(false);
  let timer: ReturnType<typeof setTimeout>;

  const file = $derived(block.file!);
  const src = $derived(convertFileSrc(file.id, "tabula-file"));
  const width = $derived(preview ?? block.width);
  const ratio = $derived(shape ?? [file.pixelWidth ?? 16, file.pixelHeight ?? 9]);
  /** While it plays the bar goes after 2 s without the pointer. */
  function wake() {
    isResting = false;
    clearTimeout(timer);
    if (!video.isPaused) timer = setTimeout(() => (isResting = true), 2_000);
  }
  $effect(() => {
    void video.isPaused;
    wake();
    return () => clearTimeout(timer);
  });
  $effect(() => {
    block.onkey = (event) => {
      if (video.press(event.key)) wake();
      else if (event.key === "Enter") block.open();
      else if (event.key === "Tab" && !event.shiftKey) block.dom.querySelector<HTMLElement>(".controls button")?.focus();
      else return false;
      event.preventDefault();
      return true;
    };
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (only wakes the bar) -->
<div class={["frame", "video", { resting: isResting }]} bind:this={frame} onpointermove={wake} onfocusin={wake} style:width={width ? `${width}%` : "100%"} style:max-width={width ? undefined : `min(100%, ${(480 * ratio[0]) / ratio[1]}px)`} style:aspect-ratio="{ratio[0]} / {ratio[1]}">
  <video preload="metadata" playsinline {@attach video.attach(src)} bind:paused={video.isPaused} bind:currentTime={video.time} bind:duration={video.length} bind:muted={video.isMuted} onloadedmetadata={() => {
    const element = video.element as HTMLVideoElement;
    if (element.videoWidth) shape = [element.videoWidth, element.videoHeight];
  }} onerror={() => video.element?.getAttribute("src") && oncannot()} onclick={video.toggle}></video>
  {#if video.isPaused}
    <button type="button" class="bigplay" tabindex="-1" aria-hidden="true" data-ctl onclick={video.toggle}><Icon name="playFill" size={28} /></button>
  {/if}
  <div class="controls" data-ctl>
    <button type="button" data-ctl tabindex={block.selected ? 0 : -1} aria-label={t(video.isPaused ? "media.play" : "media.pause")} onclick={video.toggle}><Icon name={video.isPaused ? "playFill" : "pause"} /></button>
    <Track playback={video} isFocusable={block.selected} />
    <span class="time">{video.clock}</span>
    <button type="button" data-ctl tabindex={block.selected ? 0 : -1} aria-label={t(video.isMuted ? "media.unmute" : "media.mute")} onclick={() => (video.isMuted = !video.isMuted)}><Icon name={video.isMuted ? "muted" : "volume"} /></button>
    <button type="button" data-ctl tabindex={block.selected ? 0 : -1} aria-label={t("media.fullscreen")} onclick={() => void frame?.requestFullscreen()}><Icon name="fullScreen" /></button>
  </div>
  {#if block.editable && frame}
    <Grips {frame} align="left" width={block.width} isFocusable={block.selected} onpreview={(next) => (preview = next)} onsize={(next) => block.set({ width: next })} />
  {/if}
</div>
<div class="vline">
  <Icon name="film" />
  <span class="name"><bdi>{block.name}</bdi></span>
  <span class="line grow">{kindText(file.fileName)}, {size(file.byteCount)}</span>
  <button type="button" class="link" data-ctl tabindex={block.selected ? 0 : -1} onclick={block.open}>{t("media.open")} <Icon name="external" /></button>
  <FileMenu {block} hasSize isFocusable={block.selected} />
</div>
