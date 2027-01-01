<script lang="ts">
  import { t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import { because } from "../../../ui/because";
  import type { Block } from "./block.svelte.ts";
  import FileMenu from "./FileMenu.svelte";
  import Player from "./Player.svelte";
  import Sheet from "./Sheet.svelte";
  import { kindText, size } from "./words.ts";

  /** 66 high: sheet or play button, name, kind and size, Open and "⋯". */
  let { block, isSound, oncannot }: { block: Block; isSound: boolean; oncannot: () => void } = $props();
  let player = $state<Player>();

  const file = $derived(block.file);
  const waits = $derived(file !== undefined && (!file || file.isMissing));
  const line = $derived.by(() => {
    if (block.isFailed) return t("media.failed");
    if (waits) return file ? t("media.wait.size", size(file.byteCount)) : t("media.wait");
    return file ? `${kindText(file.fileName)}, ${size(file.byteCount)}` : "";
  });
  const pixels = $derived(((file?.pixelWidth ?? 0) * (file?.pixelHeight ?? 0)) / 1e6);
  $effect(() => {
    block.onkey = (event) => {
      if (isSound && player?.press(event.key)) {
        // Space and the arrows are the player's.
      } else if (event.key === "Enter") block.open();
      else if (event.key === "Tab" && !event.shiftKey) {
        const first = block.dom.querySelector<HTMLElement>("button[data-ctl], .menu-holder > button");
        if (!first) return false;
        first.focus();
      } else return false;
      event.preventDefault();
      return true;
    };
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (Enter does the same from the block) -->
<div class={["fcard", { sound: isSound }]} ondblclick={(event) => (event.target as Element).closest("[data-ctl]") || block.open()}>
  {#if isSound && file}
    <Player bind:this={player} {block} {oncannot}>
      <span class="name"><bdi>{block.name}</bdi> <span class="line">{line}</span></span>
    </Player>
  {:else}
    <Sheet name={file?.fileName ?? ""} isKept={waits} />
    <span class="about">
      <span class="name"><bdi>{block.name}</bdi></span>
      <span class="line">{line}</span>
    </span>
    {#if block.isFailed}
      <button type="button" class="link" data-ctl onclick={() => block.load()}>{t("editor.file.again")}</button>
    {:else if file}
      <button type="button" class="link" data-ctl tabindex={block.selected ? 0 : -1} {...because(waits ? t("media.wait.reason") : undefined)} onclick={block.open}>{t("media.open")} <Icon name="external" /></button>
    {/if}
  {/if}
  <FileMenu {block} isFocusable={block.selected} />
</div>
{#if file?.show === "tooLarge"}
  <p class="under"><Icon name="info" />{pixels > 100 ? t("media.toolarge.pixels", Math.round(pixels)) : t("media.toolarge.size", size(file.byteCount))}</p>
{/if}
