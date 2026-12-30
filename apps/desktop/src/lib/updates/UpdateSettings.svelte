<script lang="ts">
  import { resolve } from "$app/paths";
  import type { Channel } from "../bindings/Channel";
  import type { UpdateOptions } from "../bindings/UpdateOptions";
  import { updateSetOptions } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import Icon from "../ui/Icon.svelte";
  import Mark from "../ui/Mark.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import Switch from "../ui/Switch.svelte";
  import Failure from "../views/Failure.svelte";
  import { lineOf, switchesOf } from "./logic";
  import Sign from "./Sign.svelte";
  import { updates } from "./updates.svelte";
  import { moment, size } from "./words";

  const status = $derived(updates.status);
  // "a minute ago" does not stay true.
  let now = $state(Date.now());
  $effect(() => {
    void status;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 60_000);
    return () => clearInterval(timer);
  });
  const line = $derived(status && lineOf(status, now, size, moment));
  /** Said here: only how a check goes. Downloads, results and failures are the frame's, once. */
  const said = $derived(status?.state === "checking" ? "updates.line.checking" : status?.state === "idle" && status.checkedByHand ? "updates.line.current" : undefined);
  const switches = $derived(status && switchesOf(status));
  const set = (change: Partial<UpdateOptions>) => status && updates.send(() => updateSetOptions({ ...status.options, ...change }));
  const channels = $derived((["stable", "beta"] as Channel[]).map((value) => ({ value, text: t(`updates.channel.${value}`), lang: langOf(`updates.channel.${value}`) })));
</script>

<svelte:head><title>{t("settings.updates")} – Tabula</title></svelte:head>

<div class="pad">
  <div class="settings">
    <a class="crumb" href={resolve("/settings/[[what]]", {})} lang={langOf("settings.title")}><Icon name="back" />{t("settings.title")}</a>
    <h1 lang={langOf("settings.updates")}>{t("settings.updates")}</h1>
    <p class="hidden" role="status" data-spoken="check">{said ? t(said) : ""}</p>
    {#if !status && updates.error}<Failure error={updates.error} />{/if}
    {#if status && line && switches}
      {const act = $derived(line.choice.act)}
      <Card>
        <div class="setting">
          <Mark size={44} />
          <span class="grow">
            <b class="num">Tabula {status.current.version}</b>
            <span class={["q num line", line.sign]}><span class="sign">{#if line.sign}<Sign sign={line.sign} size={15} />{/if}</span><span lang={langOf(line.text[0])}>{t(...line.text)}</span></span>
            {#if line.why}<span class="q" lang={langOf(line.why[0])}>{t(...line.why)}</span>{/if}
          </span>
          <Button kind={line.choice.isPrimary ? "primary" : "secondary"} aria-disabled={line.isWaiting || undefined} lang={langOf(line.choice.text)} onclick={() => !line.isWaiting && act !== "close" && updates.act(act)}>{t(line.choice.text)}</Button>
        </div>
        <div class="setting">
          <span class="grow"><b id="daily" lang={langOf("updates.daily")}>{t("updates.daily")}</b><span class="q" id="daily-text" lang={langOf(switches.daily.text)}>{t(switches.daily.text)}</span></span>
          <Switch isOn={switches.daily.isOn} labelledby="daily" describedby="daily-text" onclick={() => set({ dailyCheck: !status.options.dailyCheck })} />
        </div>
        <div class="setting">
          <span class="grow"><b id="automatic" lang={langOf("updates.automatic")}>{t("updates.automatic")}</b><span class="q" id="automatic-text" lang={langOf(switches.automatic.text)}>{t(switches.automatic.text)}</span></span>
          <Switch isOn={switches.automatic.isOn} isBlocked={switches.automatic.isBlocked} labelledby="automatic" describedby="automatic-text" onclick={() => set({ automatic: !status.options.automatic })} />
        </div>
        <div class="setting">
          <span class="grow"><b lang={langOf("updates.channel")}>{t("updates.channel")}</b><span class="q" lang={langOf("updates.channel.text")}>{t("updates.channel.text")}</span></span>
          <Segmented label={t("updates.channel")} options={channels} value={status.options.channel} onpick={(channel) => set({ channel })} />
        </div>
        <a class="setting" href={resolve("/settings/[[what]]", { what: "changes" })}>
          <span class="grow"><b lang={langOf("updates.news")}>{t("updates.news")}</b><span class="q num" lang={langOf("updates.news.text")}>{t("updates.news.text", status.current.version)}</span></span><Icon name="forward" />
        </a>
      </Card>
    {/if}
  </div>
</div>

<style>
  .line { display: flex; gap: 7px; align-items: center; }
  .sign { display: contents; }
  .fine :global(svg) { color: var(--ink); }
  .warning :global(svg) { color: var(--changed); }
</style>
