<script lang="ts">
  import { tick } from "svelte";
  import type { PageView } from "../bindings/PageView";
  import { focusMode, setFocusMode } from "../formats/focus.svelte";
  import { paper } from "../formats/paper.svelte.ts";
  import { exportAs, formatName, formats, printNote } from "../formats/ui.ts";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import { asked, newPage, toggleStar, trashPage } from "./pageActions.svelte";

  /** `quiet`: in the sidebar, where the keys of the tree lead to it (the menu key), not Tab. */
  let { page, all, quiet = false, onstar }: { page: PageView; all: PageView[]; quiet?: boolean; onstar?: () => void } = $props();
  const name = $derived(t("pages.actions", page.title.trim() || t("editor.untitled")));
  /** "Export as…" takes the menu's place with the formats; its own item stays and leads back. */
  let isExporting = $state(false);
  let list = $state<HTMLElement>();
  async function show(wanted: boolean) {
    isExporting = wanted;
    await tick();
    list?.querySelector<HTMLElement>(wanted ? "[data-format] button" : "[aria-haspopup]")?.focus();
  }
  function arrows(event: KeyboardEvent) {
    const on = event.target as Element;
    if (event.key === "ArrowRight" && on.matches("[aria-haspopup]")) void show(true);
    else if (event.key === "ArrowLeft" && isExporting) void show(false);
    else return;
    event.preventDefault();
  }
</script>

<Popover label={name} role="menu" at="below-end" width={232}>
  {#snippet trigger(attributes)}
    <Button kind="icon" icon="more" label={name} lang={langOf("pages.actions")} data-menu tabindex={quiet ? -1 : undefined} {...attributes} />
  {/snippet}
  {#snippet children(close)}
    {#snippet item(key: string, icon: "edit" | "star" | "plus" | "moveOn" | "trash" | "page" | "print" | "settings" | "sidebar", run: () => unknown, danger = false)}
      <MenuItem {icon} {danger} lang={langOf(key)} onpick={() => { close(); run(); }}>{t(key)}</MenuItem>
    {/snippet}
    <!-- svelte-ignore a11y_no_static_element_interactions (the keys of the items inside) -->
    <div class="items" bind:this={list} onkeydown={arrows} {@attach () => () => (isExporting = false)}>
      {#if !isExporting}
        {@render item("pages.rename", "edit", () => (asked.value = { kind: "rename", page, all }))}
        {@render item(page.isStarred ? "editor.unstar" : "editor.star", "star", onstar ?? (() => toggleStar(page)))}
        {@render item("pages.subpage", "plus", () => newPage({ subjectId: page.subjectId ?? undefined, parentPageId: page.id }))}
        {@render item("pages.move", "moveOn", () => (asked.value = { kind: "move", page, all }))}
      {/if}
      {#if focusMode.note?.page.id === page.id}
        {const note = $derived(focusMode.note)}
        <MenuItem icon="page" opens={isExporting} lang={langOf("formats.exportAs")} onpick={() => show(!isExporting)}>{t("formats.exportAs")}</MenuItem>
        {#if isExporting}
          {#each formats as format (format.id)}
            <div data-format><MenuItem lang={format.name.startsWith("formats.") ? langOf(format.name) : undefined} onpick={() => { close(); void exportAs(note, format); }}>{formatName(format)}</MenuItem></div>
          {/each}
        {:else}
          {@render item("formats.print", "print", () => printNote(note))}
          {@render item("formats.paper.open", "settings", () => (paper.isAsked = true))}
          {@render item("editor.focus", "sidebar", () => { setFocusMode(!focusMode.isOn); note.editor?.commands.focus(); })}
        {/if}
      {/if}
      {#if !isExporting}{@render item("pages.trash", "trash", () => trashPage(page, all), true)}{/if}
    </div>
  {/snippet}
</Popover>

<style>
  .items { display: contents; }
</style>
