<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";

  const own = getCurrentWindow();
  let maximised = $state(false);
  // The page's own resize event tells that the window has changed; no listener permission is needed.
  const look = () => own.isMaximized().then((is) => (maximised = is));
  look();
  const controls = $derived<{ icon: IconName; key: string; run: () => Promise<void>; close?: boolean }[]>([
    { icon: "minimise", key: "nav.window.minimize", run: () => own.minimize() },
    { icon: maximised ? "restore" : "maximise", key: maximised ? "nav.window.restore" : "nav.window.maximize", run: () => own.toggleMaximize() },
    { icon: "close", key: "timetable.legend.close", run: () => own.close(), close: true },
  ]);
</script>

<svelte:window onresize={look} />

<div data-window>
  {#each controls as control, index (index)}
    <button type="button" class={{ close: control.close }} aria-label={t(control.key)} lang={langOf(control.key)} data-tip={t(control.key)} onclick={control.run}>
      <Icon name={control.icon} size={14} stroke={1.4} />
    </button>
  {/each}
</div>

<style>
  /* As high as the bar: the corner of the screen closes a maximised window. */
  div { display: flex; margin-left: 6px; height: 100%; }
  button { width: 42px; height: 100%; display: grid; place-items: center; color: var(--pencil); }
  @media (max-width: 279px) { div { margin-left: 2px; } button { width: 32px; } }
  @media (max-width: 199px) { button:not(.close) { display: none; } }
  button:hover { background: var(--hover); color: var(--text); }
  button:active { background: var(--pressed); }
  button:focus-visible { outline-offset: -3px; }
  .close:hover { background: #c42b1c; color: #fff; }
  .close:active { background: #a52317; color: #fff; }
</style>
