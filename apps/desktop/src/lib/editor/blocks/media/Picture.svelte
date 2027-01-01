<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { tick } from "svelte";
  import { t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import { captionOf } from "../../embed.ts";
  import type { Block } from "./block.svelte.ts";
  import Grips from "./Grips.svelte";
  import Larger from "./Larger.svelte";
  import PictureBar from "./PictureBar.svelte";

  let { block }: { block: Block } = $props();
  let frame = $state<HTMLElement>();
  let preview = $state<number | null>(null);
  let isBroken = $state(false);
  let natural = $state<[number, number]>();
  let isLarger = $state(false);
  let isDescribing = $state(false);
  let caption = $state<string>();

  const file = $derived(block.file);
  const src = $derived(file && !file.isMissing ? convertFileSrc(file.id, "tabula-file") : undefined);
  $effect(() => {
    void src;
    isBroken = false;
    natural = undefined;
  });
  const align = $derived((block.node.attrs.textAlign as string | null) ?? "left");
  const text = $derived(captionOf(block.node.attrs.caption));
  /** From the record, so that the place is there before the picture; without that, from the picture itself, else 16:9. */
  const dims = $derived<[number, number] | undefined>(file?.pixelWidth && file.pixelHeight ? [file.pixelWidth, file.pixelHeight] : natural);
  const width = $derived(preview ?? block.width);
  const look = $derived(block.isFailed || (file !== undefined && (!file || file.isMissing)) ? "waiting" : isBroken ? "broken" : src ? "shown" : "loading");

  async function write() {
    if (!block.editable) return;
    caption = text;
    await tick();
    block.dom.querySelector<HTMLInputElement>("input.caption-field")?.focus();
  }
  function keep() {
    if (caption === undefined) return;
    const next = captionOf(caption) || null;
    caption = undefined;
    if (next !== (block.node.attrs.caption ?? null)) block.set({ caption: next });
  }
  function onfield(event: KeyboardEvent) {
    if (event.isComposing || (event.key !== "Enter" && event.key !== "Escape")) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") caption = undefined;
    else keep();
    block.back();
  }
  const larger = () => look === "shown" && (isLarger = true);
  $effect(() => {
    block.onkey = (event) => {
      if (event.key === " ") larger();
      else if (event.key === "Enter" || (event.key === "Tab" && !event.shiftKey)) {
        const first = block.dom.querySelector<HTMLElement>(".picture-bar button, .grip");
        if (!first) return false;
        first.focus();
      } else return false;
      event.preventDefault();
      return true;
    };
  });
</script>

<figure data-align={align}>
  {#if block.selected && block.editable && frame}
    <PictureBar {block} {frame} {align} onlarger={larger} oncaption={write} bind:isDescribing />
  {/if}
  <!-- svelte-ignore a11y_no_static_element_interactions (Space does the same from the block) -->
  <div class={["frame", look]} bind:this={frame} ondblclick={larger} style:width={width ? `${width}%` : dims ? `${dims[0]}px` : "100%"} style:aspect-ratio={dims ? `${dims[0]} / ${dims[1]}` : look === "shown" && natural ? undefined : "16 / 9"}>
    {#if look === "shown"}
      <img {src} alt={(block.node.attrs.alt as string | null) ?? ""} loading="lazy" draggable="false" onload={(event) => (natural = [(event.currentTarget as HTMLImageElement).naturalWidth, (event.currentTarget as HTMLImageElement).naturalHeight])} onerror={() => (isBroken = true)} />
    {:else if look === "loading"}
      <span class="spinner late" aria-hidden="true"></span>
    {:else if look === "waiting"}
      <Icon name="offline" size={22} />
      <strong>{t("media.wait")}</strong>
      <span>{t("media.wait.picture")}</span>
    {:else}
      <Icon name="noPicture" size={22} />
      <strong>{t("media.broken")}</strong>
      <span>{t("media.broken.line")}</span>
      <button type="button" class="pill" data-ctl onclick={block.open}>{t("media.open")} <Icon name="external" /></button>
    {/if}
    {#if block.editable && frame}
      <Grips {frame} {align} width={block.width} isFocusable={block.selected} onpreview={(next) => (preview = next)} onsize={(next) => block.set({ width: next })} />
    {/if}
  </div>
  {#if text || caption !== undefined}
    <figcaption class={{ empty: !text }} style:width={width ? `${width}%` : dims ? `${dims[0]}px` : "100%"}>
      <span class={{ unseen: caption !== undefined }}>{text}</span>
      {#if caption !== undefined}
        <input class="caption-field" data-ctl bind:value={caption} maxlength="500" placeholder={t("media.caption.add")} aria-label={t("media.caption")} onkeydown={onfield} onblur={keep} />
      {/if}
    </figcaption>
  {/if}
</figure>
{#if isLarger && file}
  <Larger {block} src={src!} caption={text} onclose={() => ((isLarger = false), block.back())} />
{/if}
