<script lang="ts">
  import { reminderStatus } from "../commands";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Popover from "../ui/Popover.svelte";
  import { formatDate, formatTime } from "../views/format";
  import { load } from "../views/load.svelte";

  const status = load(reminderStatus, 60_000);
  const key = $derived(
    status.data && !status.data.isOn ? "reminders.off" : status.error || status.data?.problem ? "reminders.problem" : "reminders.none",
  );
  const next = $derived(key === "reminders.none" ? status.data?.next : undefined);
</script>

<Popover label={t("reminders.title")} at="below-end" width={280}>
  {#snippet trigger(attributes)}<Button kind="icon" icon="bell" label={t("reminders.title")} lang={langOf("reminders.title")} {...attributes} />{/snippet}
  <div class="body">
    <h2 lang={langOf("reminders.title")}>{t("reminders.title")}</h2>
    {#if next}
      {#if next.title}<strong>{next.title}</strong>{/if}
      <span class="q num">{formatDate(region(), next.date, { weekday: "long", day: "numeric", month: "long" })}, {formatTime(region(), next.time)}</span>
    {:else}
      <p class="q" lang={langOf(key)}>{t(key)}</p>
    {/if}
  </div>
</Popover>

<style>
  .body { padding: 6px 8px 8px; }
  h2 { font-size: 15px; margin-bottom: 6px; }
  strong { display: block; font-weight: 500; }
  span { font-size: 12px; }
</style>
