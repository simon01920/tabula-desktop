<script lang="ts">
  import { langOf, t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import { keepPaper, MARGINS, paper, SIZES, type Sheet } from "./paper.svelte.ts";

  let size = $state(paper.size);
  let margin = $state(paper.margin);
  const sizes = Object.keys(SIZES) as Sheet["size"][];
  const margins = Object.keys(MARGINS) as Sheet["margin"][];
  const option = <T extends string>(family: string, value: T) => ({ value, text: t(`formats.paper.${family}.${value}`), lang: langOf(`formats.paper.${family}.${value}`) });
  async function submit() {
    keepPaper({ size, margin });
    return true;
  }
</script>

<Dialog title={t("formats.paper")} confirm="edit.save" onsubmit={submit} onclose={() => (paper.isAsked = false)}>
  <Field label="formats.paper.size" group><Segmented label={t("formats.paper.size")} options={sizes.map((value) => option("size", value))} value={size} onpick={(value) => (size = value)} /></Field>
  <Field label="formats.paper.margin" group><Segmented label={t("formats.paper.margin")} options={margins.map((value) => option("margin", value))} value={margin} onpick={(value) => (margin = value)} /></Field>
</Dialog>
