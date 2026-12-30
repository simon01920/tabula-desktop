<script lang="ts">
  import { resolve } from "$app/paths";
  import type { Snippet } from "svelte";
  import { prefersReducedMotion } from "svelte/motion";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import Popover from "../ui/Popover.svelte";
  import ProgressBar from "../ui/ProgressBar.svelte";
  import { noticeOf, steps, type Choice, type Words } from "./logic";
  import Sign from "./Sign.svelte";
  import { updates } from "./updates.svelte";
  import { about, size } from "./words";

  /** The words at the foot of the sidebar and what opens above them. `children`: what stands there without an update. */
  let { children }: { children: Snippet } = $props();
  const status = $derived(updates.status);
  const foot = $derived(updates.foot);
  const notice = $derived(status && noticeOf(status, about(status.offer), size));
  const version = $derived(status?.offer?.version ?? status?.security?.minimum);

  function choose({ act }: Choice, close: () => void) {
    if (act === "close" || act === "later" || act === "page") close();
    if (act !== "close") updates.act(act);
  }
</script>

{#snippet words([key, ...args]: Words)}<span lang={langOf(key)}>{t(key, ...args)}</span>{/snippet}

{#if foot}
  <Popover label={status?.security || !notice ? t("updates.banner.name") : t(...notice.title)} above="nav [data-foot]" at="above" width={332} calm>
    {#snippet trigger(attributes)}
      <button type="button" class={["line", foot.sign]} {...attributes} lang={langOf(foot.key)} aria-label={[t(foot.key), version && `Tabula ${version}`].filter(Boolean).join(", ")}>
        <span class="words"><Sign sign={foot.sign} /><span class="cut">{t(foot.key)}</span></span>
        {#if foot.progress !== undefined}<span class="bar"><i style:width="{steps(foot.progress, prefersReducedMotion.current) * 100}%"></i></span>{/if}
      </button>
    {/snippet}
    {#snippet children(close)}
      {#if notice && status}
        <div class="notice">
          <h2>{@render words(notice.title)}</h2>
          {#if notice.text}<p class="q num under">{@render words(notice.text)}</p>{/if}
          {#if status.security && notice.link === "fixed"}<p class="q short" lang={langOf("updates.banner.text")}>{t("updates.banner.text", status.security.minimum)}</p>{/if}
          {#if notice.hasNotes && status.offer?.lines.length}
            <ul lang={status.offer.linesLanguage}>{#each status.offer.lines.slice(0, 3) as line, index (index)}<li>{line}</li>{/each}</ul>
          {/if}
          {#if notice.progress !== undefined}
            <ProgressBar label={t("updates.foot.downloading")} value={steps(notice.progress, prefersReducedMotion.current)} />
            <p class="num share"><span class="q" lang={langOf("updates.working")}>{t("updates.working")}</span><b>{Math.floor(notice.progress * 100)} %</b></p>
          {/if}
          {#if notice.link === "means"}
            {#key version}<details><summary class="link" lang={langOf("updates.link.means")}>{t("updates.link.means")}</summary><p class="q" lang={langOf("updates.text.means")}>{t("updates.text.means")}</p></details>{/key}
          {:else if notice.link}
            <a class="link" lang={langOf(`updates.link.${notice.link}`)} href={resolve("/settings/[[what]]", { what: "changes" })} onclick={close}>{t(`updates.link.${notice.link}`)}</a>
          {/if}
          {#if notice.why}<p class="q">{@render words(notice.why)}</p>{/if}
          {#if notice.setback}<p class="setback">{@render words(notice.setback)}</p>{/if}
          {#if notice.isSaved}<p class="q saved"><Icon name="check" size={14} />{@render words(["updates.saved"])}</p>{/if}
          <div class="buttons">
            {#each notice.choices as choice (choice.text)}<Button kind={choice.isPrimary ? "primary" : "secondary"} lang={langOf(choice.text)} onclick={() => choose(choice, close)}>{t(choice.text)}</Button>{/each}
          </div>
        </div>
      {/if}
    {/snippet}
  </Popover>
{:else}{@render children()}{/if}

<style>
  .line { margin-left: auto; border-radius: 9px; padding: 4px 7px; color: var(--text); font-size: 12px; font-weight: 500; min-width: 0; min-height: 0; max-width: 100%; }
  .line:hover { background: var(--hover); }
  .line[aria-expanded="true"] { background: var(--sel); }
  .line:active { background: var(--pressed); }
  .words { display: flex; align-items: center; gap: 6px; min-width: 0; line-height: 18px; }
  .words > :global(svg) { color: var(--pencil); }
  .shield .words > :global(svg) { color: var(--ink); }
  .bar { display: block; height: 2px; margin-top: 2px; border-radius: 2px; background: var(--sel); overflow: hidden; }
  .bar i { display: block; height: 100%; border-radius: 2px; background: var(--btn); }
  .notice { display: grid; gap: 10px; font-size: 14px; overflow-wrap: anywhere; }
  h2 { font-size: 16px; font-weight: 650; }
  .under { margin-top: -6px; }
  /* Only where the banner has no room for it. */
  .short { display: none; }
  @media (max-width: 559px), (max-height: 399px) { .short { display: block; } }
  ul { display: grid; gap: 5px; }
  li { padding-left: 15px; position: relative; }
  li::before { content: ""; position: absolute; left: 3px; top: 8px; width: 4px; height: 4px; border-radius: 50%; background: var(--edge); }
  .link { justify-self: start; }
  summary { list-style: none; width: max-content; max-width: 100%; }
  details p { margin-top: 6px; }
  .share { display: flex; justify-content: space-between; }
  .share b { font-weight: 600; }
  .saved { display: flex; gap: 7px; align-items: center; font-size: 13px; }
  .setback { color: var(--changed); }
  .buttons { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; margin-top: 4px; }
  @media (forced-colors: active) { .bar { border: 1px solid; height: 4px; } .bar i { background: Highlight; } }
</style>
