<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../i18n/index.svelte";

  let { title, onclose, children }: { title: string; onclose: () => void; children: Snippet } = $props();
  // A modal dialog gives Esc, a focus trap and focus back to the opener.
  const open = (node: HTMLDialogElement) => {
    node.showModal();
  };
</script>

<dialog class="panel" aria-label={title} {onclose} {@attach open}>
  <form method="dialog">
    <button>✕ {t("timetable.legend.close")}</button>
  </form>
  <h2>{title}</h2>
  {@render children()}
</dialog>
