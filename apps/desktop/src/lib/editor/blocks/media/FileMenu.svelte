<script lang="ts">
  import { t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import MenuItem from "../../../ui/MenuItem.svelte";
  import Popover from "../../../ui/Popover.svelte";
  import type { Block } from "./block.svelte.ts";
  import SizeItems from "./SizeItems.svelte";

  /** "⋯" of a picture (`onlarger`), a file, or a video (`hasSize`). */
  let { block, onlarger, hasSize = false, isFocusable = true }: { block: Block; onlarger?: () => void; hasSize?: boolean; isFocusable?: boolean } = $props();
  let isSizing = $state(false);
  const pick = (close: () => void, run: () => unknown) => () => (close(), void run());
  const waits = $derived(block.file && !block.file.isMissing ? undefined : t("media.wait.reason"));
</script>

<span class="menu-holder" data-ctl>
<Popover label={t("media.more")} role="menu" width={262}>
  {#snippet trigger(attrs)}<button type="button" class="ib" data-ctl tabindex={isFocusable ? 0 : -1} aria-label={t("media.more")} {...attrs} onclick={() => (isSizing = false)}><Icon name="more" /></button>{/snippet}
  {#snippet children(close)}
    {#if isSizing}
      <SizeItems {block} {close} />
    {:else}
      {#if onlarger}
        <MenuItem icon="fullScreen" onpick={pick(close, onlarger)}>{t("media.larger")}</MenuItem>
      {:else}
        <MenuItem icon="external" reason={waits} onpick={pick(close, block.open)}>{t("media.open")}</MenuItem>
      {/if}
      <MenuItem icon="folder" reason={waits} onpick={pick(close, block.show)}>{t("media.folder")}</MenuItem>
      {#if !onlarger}<MenuItem icon="download" reason={waits} onpick={pick(close, block.save)}>{t("media.save")}</MenuItem>{/if}
      {#if hasSize && block.editable}<MenuItem icon="image" opens={false} onpick={() => (isSizing = true)}>{t("media.size")}</MenuItem>{/if}
      {#if block.editable}
        <hr />
        {#if onlarger}
          <MenuItem icon="up" onpick={pick(close, () => block.addLine("above"))}>{t("editor.menu.above")}</MenuItem>
          <MenuItem icon="below" onpick={pick(close, () => block.addLine("below"))}>{t("editor.menu.below")}</MenuItem>
        {/if}
        <MenuItem icon="link" reason={t("editor.soon")} onpick={() => {}}>{t("editor.menu.link")}</MenuItem>
        <MenuItem icon="copy" onpick={pick(close, block.duplicate)}>{t("editor.menu.duplicate")}</MenuItem>
        <MenuItem icon="moveOn" reason={t("editor.soon")} onpick={() => {}}>{t("editor.menu.page")}</MenuItem>
        {#if !onlarger}
          <hr />
          <MenuItem icon="trash" danger onpick={pick(close, block.remove)}>{t("editor.menu.delete")}</MenuItem>
        {/if}
      {/if}
    {/if}
  {/snippet}
</Popover>
</span>

<style>
  .menu-holder { display: contents; }
</style>
