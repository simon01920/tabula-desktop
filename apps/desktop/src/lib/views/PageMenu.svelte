<script lang="ts">
  import type { PageView } from "../bindings/PageView";
  import { focusMode, setFocusMode } from "../formats/focus.svelte";
  import { exportMarkdown } from "../formats/ui.ts";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import { asked, newPage, toggleStar, trashPage } from "./pageActions.svelte";

  /** `quiet`: in the sidebar, where the keys of the tree lead to it (the menu key), not Tab. */
  let { page, all, quiet = false, onstar }: { page: PageView; all: PageView[]; quiet?: boolean; onstar?: () => void } = $props();
  const name = $derived(t("pages.actions", page.title.trim() || t("editor.untitled")));
</script>

<Popover label={name} role="menu" at="below-end" width={232}>
  {#snippet trigger(attributes)}
    <Button kind="icon" icon="more" label={name} lang={langOf("pages.actions")} data-menu tabindex={quiet ? -1 : undefined} {...attributes} />
  {/snippet}
  {#snippet children(close)}
    {#snippet item(key: string, icon: "edit" | "star" | "plus" | "moveOn" | "trash" | "page" | "sidebar", run: () => unknown, danger = false)}
      <MenuItem {icon} {danger} lang={langOf(key)} onpick={() => { close(); run(); }}>{t(key)}</MenuItem>
    {/snippet}
    {@render item("pages.rename", "edit", () => (asked.value = { kind: "rename", page, all }))}
    {@render item(page.isStarred ? "editor.unstar" : "editor.star", "star", onstar ?? (() => toggleStar(page)))}
    {@render item("pages.subpage", "plus", () => newPage({ subjectId: page.subjectId ?? undefined, parentPageId: page.id }))}
    {@render item("pages.move", "moveOn", () => (asked.value = { kind: "move", page, all }))}
    {#if focusMode.note?.page.id === page.id}
      {const note = $derived(focusMode.note)}
      {@render item("formats.export", "page", () => exportMarkdown(note))}
      {@render item("editor.focus", "sidebar", () => { setFocusMode(!focusMode.isOn); note.editor?.commands.focus(); })}
    {/if}
    {@render item("pages.trash", "trash", () => trashPage(page, all), true)}
  {/snippet}
</Popover>
