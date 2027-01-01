<script lang="ts">
  import { t } from "../../../i18n/index.svelte";
  import MenuItem from "../../../ui/MenuItem.svelte";
  import type { Block } from "./block.svelte.ts";
  import { DRAWER, glide } from "./stage.ts";

  let { block, close }: { block: Block; close: () => void } = $props();
  const sizes = [[25, "quarter"], [50, "half"], [75, "three"], [100, "full"], [null, "natural"]] as const;
  function pick(percent: number | null) {
    const set = () => block.set({ width: percent });
    const frame = block.dom.querySelector<HTMLElement>(".frame");
    if (frame) glide(frame, set, 200, DRAWER);
    else set();
    block.back();
  }
</script>

{#each sizes as [percent, name] (name)}
  {#if !percent}<hr />{/if}
  <MenuItem icon={percent ? "sizeWidth" : "image"} checked={block.width === percent} keys={percent ? `${percent} %` : undefined} onpick={() => (close(), pick(percent))}>{t(`media.size.${name}`)}</MenuItem>
{/each}
