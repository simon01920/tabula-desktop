<script lang="ts">
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import SearchField from "../ui/SearchField.svelte";
  import type { Countdown } from "./countdown";
  import LessonCountdown from "./LessonCountdown.svelte";
  import Reminders from "./Reminders.svelte";
  import Dot from "../ui/Dot.svelte";
  import { updates } from "../updates/updates.svelte";
  import { shell } from "./shell.svelte";
  import WindowControls from "./WindowControls.svelte";

  /** `mac`: the system draws its own three buttons at the left, so ours are left out and the bar keeps their place free. */
  let { mac, countdown }: { mac: boolean; countdown?: Countdown } = $props();
  /** While the sidebar is closed, its button says that an update asks for something. */
  const asking = $derived(!shell.sidebarOpen && updates.foot?.isAsking ? t(updates.foot.key) : "");
</script>

<!-- "deep": every spot of the bar that is not a control moves the window. -->
<header class={{ mac, placed: !!shell.bar }} data-tauri-drag-region="deep">
  <div>
    <Button kind="icon" icon="sidebar" label={asking ? `${t("nav.sidebar")}, ${asking}` : t("nav.sidebar")} lang={langOf("nav.sidebar")} data-toggle="sidebar" aria-keyshortcuts={mac ? "Control+Meta+S" : "Alt+Shift+S"} onclick={() => shell.toggleSidebar()}>{#if asking}<Dot corner />{/if}</Button>
    {#if countdown && !shell.sidebarOpen}<span class="countdown"><LessonCountdown now={countdown} compact /></span>{/if}
    <Button kind="icon" icon="back" label={t("nav.back")} lang={langOf("nav.back")} data-bar="history" disabled={!shell.canGoBack} aria-keyshortcuts={mac ? "Meta+[" : "Alt+ArrowLeft"} onclick={() => history.back()} />
    <Button kind="icon" icon="forward" label={t("nav.forward")} lang={langOf("nav.forward")} data-bar="history" disabled={!shell.canGoForward} aria-keyshortcuts={mac ? "Meta+]" : "Alt+ArrowRight"} onclick={() => history.forward()} />
  </div>
  <div class="middle">{#if shell.bar}{@render shell.bar.place()}{:else}<SearchField text={t("nav.search")} lang={langOf("nav.search")} keys={mac ? "⌘ K" : "Ctrl K"} aria-keyshortcuts={mac ? "Meta+K" : "Control+K"} onclick={() => goto(resolve("/soon/[what]", { what: "search" }))} />{/if}</div>
  <div>
    {@render shell.bar?.state()}
    <Reminders />
    {#if shell.details}
      <Button kind="icon" icon="inspector" label={t("nav.details")} lang={langOf("nav.details")} data-toggle="inspector" aria-pressed={shell.inspectorOpen} aria-keyshortcuts={mac ? "Alt+Meta+I" : "Alt+Shift+I"} onclick={() => shell.toggleInspector()} />
    {/if}
    {#if !mac}<WindowControls />{/if}
  </div>
</header>

<style>
  /* After the page in the document, so that Tab reaches the content first. */
  header { grid-area: 1 / 1 / 2 / -1; display: grid; grid-template-columns: minmax(0, 1fr) minmax(200px, 440px) minmax(0, 1fr); align-items: center; gap: 12px; padding-left: 12px; position: relative; z-index: 30; height: 50px; user-select: none; }
  .mac { padding-left: 78px; padding-right: 12px; }
  div { display: flex; align-items: center; gap: 2px; min-width: 0; height: 100%; }
  div:last-child { justify-content: flex-end; }
  /* Where a page is may take more room than the search field, and gives it back first. */
  @media (min-width: 860px) { header.placed { grid-template-columns: minmax(max-content, 1fr) fit-content(620px) minmax(max-content, 1fr); } }
  @media (max-width: 1179px) { header { grid-template-columns: minmax(0, 1fr) minmax(180px, 330px) minmax(0, 1fr); } }
  @media (max-width: 859px) { header { grid-template-columns: auto minmax(0, 1fr) auto; } }
  @media (max-width: 599px) { header { gap: 6px; } .middle { justify-content: flex-end; } }
  /* Zoomed in, the bar keeps what has no other way: the sidebar, the reminders, the details and the window's own buttons. */
  @media (max-width: 439px) { header { padding-left: 6px; } header :global([data-bar="history"]) { display: none; } }
  @media (max-width: 379px) { .countdown { display: none; } }
  @media (max-width: 279px) { header { grid-template-columns: auto minmax(0, 1fr); gap: 0; } .middle { display: none; } }
  @media (max-width: 199px) { header > div:last-child > :global(:not([data-window])) { display: none; } }
</style>
