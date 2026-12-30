<script lang="ts">
  import { region } from "../i18n/index.svelte";
  import { formatDate } from "./format";

  let { date }: { date: string } = $props();
</script>

<span class="num" aria-hidden="true"><b>{Number(date.slice(8))}</b><small>{formatDate(region(), date, { weekday: "short" })}</small></span>

<style>
  span { width: 54px; height: 54px; border-radius: 14px; background: var(--card); box-shadow: 0 0 0 1px var(--line); display: grid; place-content: center; text-align: center; flex: none; line-height: 1.15; }
  b { font-size: 18px; font-weight: 650; }
  small { font-size: 12px; color: var(--pencil); }
</style>
