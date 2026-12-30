<script lang="ts">
  import { resolve } from "$app/paths";
  import type { UpdateSecurity } from "../bindings/UpdateSecurity";
  import type { UpdateStatus } from "../bindings/UpdateStatus";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import { footOf, urgentAct } from "./logic";
  import { updates } from "./updates.svelte";

  /** Under the title bar until the update is installed. It takes its own place: the page moves down by `height`. */
  let { status, security, height = $bindable(0) }: { status: UpdateStatus; security: UpdateSecurity; height?: number } = $props();
  const act = $derived(urgentAct(status));
  const busy = $derived(act ? undefined : t(status.state === "checking" ? "updates.line.checking" : status.state === "downloading" ? "updates.foot.downloading" : (footOf(status)?.key ?? "updates.foot.needed")));
  $effect(() => () => (height = 0));
</script>

<div class="banner" role="region" aria-label={t("updates.banner.name")} tabindex="-1" data-region="banner" bind:offsetHeight={height}>
  <Icon name="shield" size={22} />
  <p class="grow">
    <b lang={langOf("updates.banner")}>{t("updates.banner")}</b>
    <span class="more" lang={langOf("updates.banner.text")}>{[t("updates.banner.text", security.minimum), status.error?.code === "offline" && t("updates.banner.offline")].filter(Boolean).join(" ")}</span>
  </p>
  <a class="link" lang={langOf("updates.link.fixed")} href={resolve("/settings/[[what]]", { what: "changes" })}>{t("updates.link.fixed")}</a>
  <Button kind="primary" reason={busy} lang={langOf("updates.do.now")} onclick={() => act && act !== "close" && updates.act(act)}>{t("updates.do.now")}</Button>
</div>

<style>
  .banner { position: absolute; left: 12px; right: 12px; top: 50px; z-index: 5; display: flex; align-items: center; gap: 14px; padding: 10px 12px 10px 16px; border-radius: 16px; background: var(--card); box-shadow: 0 0 0 2px var(--ink), var(--lift); }
  .banner > :global(svg) { color: var(--ink); }
  b { font-weight: 650; }
  .link { white-space: nowrap; }
  @media (max-width: 759px) { .banner { gap: 8px 12px; } }
  /* Little room: the page needs it more. The words stay for screen readers, and stand in the popover (UpdateFoot.svelte). */
  @media (max-width: 559px), (max-height: 399px) {
    .more { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  }
  @media (max-width: 439px) { .banner { padding: 6px 8px; } .banner > :global(svg), .link { display: none; } }
</style>
