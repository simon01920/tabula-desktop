<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../../../i18n/index.svelte";
  import Dialog from "../../../ui/Dialog.svelte";
  import type { Block } from "./block.svelte.ts";
  import FileCard from "./FileCard.svelte";
  import Picture from "./Picture.svelte";
  import Video from "./Video.svelte";
  import "./media.css";

  /** One block: which of the three it is, and what is said under it about its working copy. */
  let { block }: { block: Block } = $props();
  /** A player that cannot play the file shows the card. */
  let cannot = $state(false);

  const id = $derived(block.id);
  // The first record is asked for by the view, at once.
  let asked = untrack(() => block.id);
  $effect(() => {
    if (id === asked) return;
    asked = id;
    untrack(() => {
      cannot = false;
      void block.load();
    });
  });
  let isDiscarding = $state(false);
  const file = $derived(block.file);
  const kind = $derived.by(() => {
    if (block.isImage) return file?.show === "tooLarge" || file?.show === "card" ? "card" : "picture";
    if (cannot || !file || file.isMissing || (file.show !== "video" && file.show !== "sound")) return "card";
    return document.createElement(file.show === "video" ? "video" : "audio").canPlayType(file.mimeType) ? file.show : "card";
  });
  $effect(() => {
    const alt = block.node.attrs.alt as string | null;
    const label = block.isImage ? (alt ? t("media.picture", alt) : t("media.picture.none")) : t(`media.group.${kind === "video" || kind === "sound" ? kind : "file"}`, block.name);
    block.dom.setAttribute("role", "group");
    block.dom.setAttribute("aria-label", label);
  });
  /** Tab from the last handle in a table goes on to the next cell. */
  function onkeydown(event: KeyboardEvent) {
    // A menu, a form or the larger picture has its own keys.
    if ((event.target as Element).closest("[popover]:not(.picture-bar), dialog")) return;
    if (event.key === "Escape") block.back();
    else if (event.key === "Tab" && !event.shiftKey && block.editor.isActive("table")) {
      const controls = [...block.dom.querySelectorAll<HTMLElement>(":is(button, input)[data-ctl]:not([tabindex='-1']), .menu-holder > button:not([tabindex='-1'])")];
      if (controls.at(-1) !== event.target) return;
      block.back();
      block.editor.commands.goToNextCell();
    } else return;
    event.preventDefault();
    event.stopPropagation();
  }
</script>

<!-- A new version may have been saved in another program while the window was away. -->
<svelte:window onfocus={() => block.file?.fileName && void block.load()} />

<!-- svelte-ignore a11y_no_static_element_interactions (the keys of the controls inside) -->
<div {onkeydown}>
  {#if kind === "picture"}
    <Picture {block} />
  {:else if kind === "video"}
    <Video {block} oncannot={() => (cannot = true)} />
  {:else}
    <FileCard {block} isSound={kind === "sound"} oncannot={() => (cannot = true)} />
  {/if}
  {#if file?.hasNewVersion && block.editable}
    <p class="under" role="status">
      <span>{t("media.changed")}</span>
      <button type="button" class="link" data-ctl onclick={block.keep}>{t("media.keep")}</button>
      <button type="button" class="link" data-ctl onclick={() => (isDiscarding = true)}>{t("media.discard")}</button>
    </p>
  {/if}
  {#if isDiscarding}
    <div data-ctl>
      <Dialog title={t("media.discard.title", block.name)} confirm="media.discard" onsubmit={async () => (await block.discard(), true)} onclose={() => (isDiscarding = false)}>
        <p>{t("media.discard.line")}</p>
      </Dialog>
    </div>
  {/if}
  {#if block.beside.length}
    <p class="under" role="status">
      <span>{t("media.discarded", block.beside.join(", "))}</span>
      <button type="button" class="link" data-ctl onclick={block.show}>{t("media.folder")}</button>
    </p>
  {/if}
</div>
