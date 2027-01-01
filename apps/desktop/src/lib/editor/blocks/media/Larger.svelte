<script lang="ts">
  import { t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import type { Block } from "./block.svelte.ts";

  /** The picture over the page sheet. The browser's modal dialog keeps Tab inside and closes on Esc. */
  let { block, src, caption, onclose }: { block: Block; src: string; caption: string; onclose: () => void } = $props();

  const open = (dialog: HTMLDialogElement) => {
    const sheet = block.dom.closest(".paper")?.getBoundingClientRect();
    // What is seen of the sheet: it may be longer than the window.
    const seen = block.dom.closest(".scroll")?.getBoundingClientRect();
    if (sheet && seen) {
      const top = Math.max(sheet.top, seen.top);
      Object.assign(dialog.style, { left: `${sheet.left}px`, top: `${top}px`, width: `${sheet.width}px`, height: `${Math.min(sheet.bottom, seen.bottom) - top}px` });
    }
    dialog.showModal();
    dialog.querySelector<HTMLElement>("[data-first]")?.focus();
  };
  function onkeydown(event: KeyboardEvent) {
    event.stopPropagation();
    // On another button Space presses that button.
    if (event.key !== " " || (event.target as Element).closest("button:not([data-first])")) return;
    event.preventDefault();
    (event.currentTarget as HTMLDialogElement).close();
  }
</script>

<dialog class="larger" data-ctl aria-label={t("media.larger.title")} {@attach open} {onclose} {onkeydown}>
  <div class="tools">
    <button type="button" class="ib" aria-label={t("media.save")} data-tip={t("media.save")} onclick={block.save}><Icon name="download" /></button>
    <button type="button" class="ib" aria-label={t("media.other")} data-tip={t("media.other")} onclick={block.open}><Icon name="external" /></button>
    <button type="button" class="ib" data-first aria-label={t("media.close")} data-tip={t("media.close")} onclick={(event) => event.currentTarget.closest("dialog")!.close()}><Icon name="close" /></button>
  </div>
  <img {src} alt={(block.node.attrs.alt as string | null) ?? ""} />
  {#if caption}<p>{caption}</p>{/if}
</dialog>
