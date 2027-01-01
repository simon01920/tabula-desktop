<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import Popover from "../../../ui/Popover.svelte";
  import type { Block } from "./block.svelte.ts";
  import FileMenu from "./FileMenu.svelte";
  import SizeItems from "./SizeItems.svelte";

  /** Only when the picture is selected (DESIGN_SYSTEM §8.26): above it, below when there is no room, else inside what is seen. */
  let { block, frame, align, onlarger, oncaption, isDescribing = $bindable() }: { block: Block; frame: HTMLElement; align: string; onlarger: () => void; oncaption: () => void; isDescribing: boolean } = $props();
  let bar = $state<HTMLElement>();
  let alt = $state("");

  function place() {
    if (!bar) return;
    // In a narrow column the words go first, so that "Remove" stays within reach.
    bar.classList.remove("tight");
    if (bar.offsetWidth > block.editor.view.dom.clientWidth) bar.classList.add("tight");
    const box = frame.getBoundingClientRect();
    const column = block.editor.view.dom.getBoundingClientRect();
    const area = block.dom.closest(".scroll")?.getBoundingClientRect() ?? new DOMRect(0, 0, innerWidth, innerHeight);
    const [width, height, top] = [bar.offsetWidth, bar.offsetHeight, area.top + 60];
    const left = align === "center" ? box.left + (box.width - width) / 2 : align === "right" ? box.right - width : box.left;
    let y = box.top - 13 - height;
    if (y < top) y = box.bottom + 13;
    if (y + height > area.bottom - 8) y = top + 12;
    bar.style.left = `${Math.max(8, Math.max(column.left, Math.min(left, column.right - width)))}px`;
    bar.style.top = `${y}px`;
    bar.style.visibility = box.bottom < top || box.top > area.bottom ? "hidden" : "";
  }
  const show = (element: HTMLElement) => {
    element.showPopover();
    const observer = new ResizeObserver(place);
    observer.observe(element);
    observer.observe(frame);
    document.addEventListener("scroll", place, true);
    stops(element).forEach((item, index) => (item.tabIndex = index ? -1 : 0));
    return () => {
      observer.disconnect();
      document.removeEventListener("scroll", place, true);
    };
  };
  $effect(() => {
    void [align, block.node];
    void tick().then(place);
  });
  const stops = (element: Element) => [...element.querySelectorAll("button")].filter((item) => item.closest("[popover]") === element);
  /** One stop for Tab; the arrows go along. */
  function onkeydown(event: KeyboardEvent) {
    if ((event.target as Element).closest("[popover]") !== bar) return;
    const all = stops(bar!);
    const here = all.indexOf(event.target as HTMLButtonElement);
    const to = event.key === "ArrowRight" ? (here + 1) % all.length : event.key === "ArrowLeft" ? (here - 1 + all.length) % all.length : event.key === "Home" ? 0 : event.key === "End" ? all.length - 1 : -1;
    if (to < 0) return;
    event.preventDefault();
    all.forEach((item, index) => (item.tabIndex = index === to ? 0 : -1));
    all[to].focus();
  }
  /** Stored however the popover is left, by Enter or by a click beside it; Esc throws it away. */
  let isThrown = false;
  const keeps = () => {
    isThrown = false;
    return () => {
      const next = alt.trim() || null;
      if (!isThrown && next !== (block.node.attrs.alt ?? null)) queueMicrotask(() => block.set({ alt: next }));
    };
  };
  function describe(event: SubmitEvent, close: () => void) {
    event.preventDefault();
    close();
    block.back();
  }
  const percent = $derived(block.width);
</script>

<svelte:window onresize={place} />

<div class="picture-bar" popover="manual" role="toolbar" aria-label={t("media.bar")} data-ctl tabindex="-1" bind:this={bar} {@attach show} {onkeydown} onmousedown={(event) => event.target instanceof HTMLInputElement || event.preventDefault()}>
  <span>
    <Popover label={t("media.describe.title")} width={330}>
      {#snippet trigger(attrs)}<button type="button" class="wb" aria-label={t("media.describe")} {...attrs} onclick={() => (alt = (block.node.attrs.alt as string | null) ?? "")}><Icon name="image" /><span>{t("media.describe")}</span></button>{/snippet}
      {#snippet children(close)}
        <form class="describe" onsubmit={(event) => describe(event, close)} {@attach keeps}>
          <label>{t("media.describe.title")}<input bind:value={alt} maxlength="4000" autocomplete="off" onkeydown={(event) => event.key === "Escape" && (isThrown = true)} /></label>
          <p>{t("media.describe.hint")}</p>
        </form>
      {/snippet}
    </Popover>
  </span>
  <button type="button" class="wb" aria-label={t("media.caption")} onclick={oncaption}><Icon name="caption" /><span>{t("media.caption")}</span></button>
  <hr />
  {#each ["left", "center", "right"] as const as side (side)}
    <button type="button" class="ib" aria-pressed={align === side} aria-label={t(`media.align.${side}`)} data-tip={t(`media.align.${side}`)} onclick={() => block.set({ textAlign: side === "left" ? null : side })}><Icon name={side === "left" ? "pictureLeft" : side === "center" ? "pictureCentre" : "pictureRight"} /></button>
  {/each}
  <span>
    <Popover label={t("media.size")} role="menu" width={214}>
      {#snippet trigger(attrs)}<button type="button" class="wb num" aria-label="{t('media.size')}: {percent ? `${percent} %` : t('media.size.natural')}" {...attrs}>{percent ? `${percent} %` : t("media.size.natural")}<Icon name="down" /></button>{/snippet}
      {#snippet children(close)}<SizeItems {block} {close} />{/snippet}
    </Popover>
  </span>
  <hr />
  {#if !block.node.attrs.aiMade}
    <button type="button" class="ib" aria-label={t("media.replace")} data-tip={t("media.replace")} onclick={block.replace}><Icon name="repeat" /></button>
  {/if}
  <button type="button" class="ib" aria-label={t("media.save")} data-tip={t("media.save")} onclick={block.save}><Icon name="download" /></button>
  <span><FileMenu {block} {onlarger} /></span>
  <hr />
  <button type="button" class="ib" aria-label={t("media.remove")} data-tip={t("media.remove")} onclick={block.remove}><Icon name="trash" /></button>
</div>
