<script lang="ts">
  import type { CommandError } from "../bindings/CommandError";
  import { has, translate } from "../i18n/core";
  import { getLocale, t } from "../i18n/index.svelte";

  let { error }: { error: CommandError } = $props();
</script>

<!-- By code: the message the command sends is English only. -->
<p role="alert" class="bad">⚠ {has(`error.${error.code}`) ? translate(getLocale(), `error.${error.code}`) : t("error.load")}</p>
