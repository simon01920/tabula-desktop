<script lang="ts">
  import type { PageView } from "../bindings/PageView";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Commands from "../ui/Commands.svelte";
  import Popover from "../ui/Popover.svelte";
  import { pageCommands } from "./menus";

  /** `quiet`: in the sidebar, where the keys of the tree lead to it (the menu key), not Tab. */
  let { page, all, quiet = false, onstar }: { page: PageView; all: PageView[]; quiet?: boolean; onstar?: () => void } = $props();
  const name = $derived(t("pages.actions", page.title.trim() || t("editor.untitled")));
</script>

<Popover label={name} role="menu" at="below-end" width={232}>
  {#snippet trigger(attributes)}
    <Button kind="icon" icon="more" label={name} lang={langOf("pages.actions")} data-menu tabindex={quiet ? -1 : undefined} {...attributes} />
  {/snippet}
  {#snippet children(close)}<Commands commands={pageCommands(page, all, onstar)} {close} />{/snippet}
</Popover>
