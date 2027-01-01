<script lang="ts">
  import { t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import ProgressBar from "../../../ui/ProgressBar.svelte";
  import { fitWidth, ofText } from "./logic.ts";
  import Sheet from "./Sheet.svelte";
  import type { Group, Job, Uploads } from "./uploads.svelte.ts";
  import { size } from "./words.ts";
  import { getLocale } from "../../../i18n/index.svelte";
  import "./media.css";

  /** The places of files that are not blocks yet: copying, waiting, or refused. */
  let { group, uploads }: { group: Group; uploads: Uploads } = $props();

  /** The width its block will have. */
  function width(job: Job) {
    const [wide, high] = job.dims!;
    const percent = fitWidth(wide, high, group.room || group.dom?.clientWidth || 0);
    return percent ? `${percent}%` : `${wide}px`;
  }
  const reason = (job: Job) => (job.reason === "tooLarge" ? t("media.refused.size", size(job.source.size)) : t(`media.refused.${job.reason}`));
  const progress = (job: Job) => (job.state === "waiting" ? t("media.waiting") : t("media.copying", ...ofText(job.copied, job.source.size, getLocale())));
</script>

{#each group.jobs as job (job.key)}
  {#if job.preview && job.dims && job.state !== "refused"}
    <div class="frame" style:width={width(job)} style:aspect-ratio="{job.dims[0]} / {job.dims[1]}">
      <img src={job.preview} alt={job.source.name} />
      {#if job.state !== "done"}
        <div class="edge"><ProgressBar value={job.copied / job.source.size} label={progress(job)} /></div>
        <button type="button" class="ib stop" aria-label={t("media.cancel")} onclick={() => uploads.drop(group, job)}><Icon name="close" /></button>
      {/if}
    </div>
  {:else if job.state === "refused"}
    <div class="fcard refused">
      <Icon name="warning" size={22} />
      <span class="about"><span class="name"><bdi>{job.source.name}</bdi></span><span class="line">{reason(job)}</span></span>
      <button type="button" class="quiet" onclick={() => uploads.drop(group, job)}>{t("media.dismiss")}</button>
    </div>
  {:else}
    <div class="fcard">
      <Sheet name={job.source.name} isKept={job.state !== "done"} />
      <span class="about">
        <span class="name"><bdi>{job.source.name}</bdi></span>
        {#if job.state === "done"}
          <span class="line">{size(job.source.size)}</span>
        {:else}
          <span class="line">
            <span>{progress(job)}</span>
            {#if job.state === "copying"}<span class="grow"><ProgressBar value={job.copied / job.source.size} label={progress(job)} /></span>{/if}
          </span>
        {/if}
      </span>
      {#if job.state !== "done"}<button type="button" class="ib" aria-label={t("media.cancel")} onclick={() => uploads.drop(group, job)}><Icon name="close" /></button>{/if}
    </div>
  {/if}
{/each}
