<script lang="ts">
  import type { SubjectInput } from "../bindings/SubjectInput";
  import { updateSubject } from "../commands";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { decimalSign } from "./format";
  import { EditForm, orNone } from "./form.svelte";

  let { id, opened, onclose }: { id: string; opened: SubjectInput; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally (the form keeps what it was opened with)
  const form = new EditForm<SubjectInput>(opened);
  const values = form.values;

  /** The mobile apps' "classic" palette; a colour chosen from it keeps the key of its name. */
  const palette = { red: "#E53935", orange: "#FB8C00", yellow: "#FDD835", green: "#43A047", teal: "#00897B", cyan: "#00ACC1", blue: "#1E88E5", indigo: "#3949AB", purple: "#8E24AA", pink: "#D81B60", brown: "#6D4C41", gray: "#757575" };
  const names = Object.keys(palette) as (keyof typeof palette)[];
  const isOwn = $derived(!names.some((name) => palette[name] === values.color.toUpperCase()));
  const emoji = $derived(values.symbol?.kind === "emoji" ? values.symbol.value : "");
  const preview = $derived({ id, name: values.name, shortName: values.shortName, color: values.color, emoji: emoji || null, symbol: null });

  // The form holds a point; the student sees and types the sign of the language.
  const sign = $derived(decimalSign(region()));
  const shown = (credits: string) => credits.replace(".", sign);

  function paint(color: string, name?: string) {
    values.color = color;
    values.colorName = name ? { kind: "key", value: `palette.classic.color.${name}` } : null;
  }
  /** One character as the student sees it: the last one typed. */
  function draw(field: HTMLInputElement) {
    const last = [...new Intl.Segmenter().segment(field.value.trim())].at(-1)?.segment ?? "";
    field.value = last;
    values.symbol = last ? { kind: "emoji", value: last } : null;
  }
</script>

<Dialog
  title={t("subject.edit")}
  confirm="edit.save"
  note={form.theirs && "edit.overtaken"}
  problem={form.problem("name", "shortName", "color", "symbol", "defaultTeacher", "defaultRoom", "credits")}
  onsubmit={() => form.save((before, after) => updateSubject(id, before, after))}
  {onclose}
>
  <div class="name">
    <SubjectTile subject={preview} size={46} />
    <Field label="subject.name" error={form.error("name")} now={form.now("name")?.value}>{#snippet children(attributes)}<input {...attributes} data-first bind:value={values.name} />{/snippet}</Field>
  </div>
  <div class="pair">
    <Field label="subject.short" error={form.error("shortName")} now={form.now("shortName") && (form.now("shortName")!.value ?? "")}>{#snippet children(attributes)}<input {...attributes} value={values.shortName ?? ""} oninput={(event) => (values.shortName = orNone(event.currentTarget.value))} />{/snippet}</Field>
    <Field label="subject.emoji" error={form.error("symbol")}>{#snippet children(attributes)}<input {...attributes} value={emoji} oninput={(event) => draw(event.currentTarget)} />{/snippet}</Field>
  </div>
  <Field label="subject.colour" group error={form.error("color")} now={form.now("color")?.value}>
    <div class="colours">
      {#each names as name (name)}
        <button type="button" style:--s={palette[name]} aria-label={t(`subject.colour.${name}`)} lang={langOf(`subject.colour.${name}`)} data-tip={t(`subject.colour.${name}`)} aria-pressed={palette[name] === values.color.toUpperCase()} onclick={() => paint(palette[name], name)}></button>
      {/each}
      <input type="color" class={{ own: isOwn }} aria-label={t("subject.colour.own")} lang={langOf("subject.colour.own")} data-tip={t("subject.colour.own")} value={values.color.toLowerCase()} oninput={(event) => paint(event.currentTarget.value.toUpperCase())} />
    </div>
  </Field>
  <div class="pair">
    <Field label="timetable.detail.field.teacher" error={form.error("defaultTeacher")} now={form.now("defaultTeacher") && (form.now("defaultTeacher")!.value ?? "")}>{#snippet children(attributes)}<input {...attributes} value={values.defaultTeacher ?? ""} oninput={(event) => (values.defaultTeacher = orNone(event.currentTarget.value))} />{/snippet}</Field>
    <Field label="timetable.detail.field.room" error={form.error("defaultRoom")} now={form.now("defaultRoom") && (form.now("defaultRoom")!.value ?? "")}>{#snippet children(attributes)}<input {...attributes} value={values.defaultRoom ?? ""} oninput={(event) => (values.defaultRoom = orNone(event.currentTarget.value))} />{/snippet}</Field>
  </div>
  <div class="pair">
    <Field label="editor.subject.credits" error={form.error("credits")} now={form.now("credits") && shown(form.now("credits")!.value)}>{#snippet children(attributes)}<input {...attributes} inputmode="decimal" autocomplete="off" value={shown(values.credits)} oninput={(event) => (values.credits = event.currentTarget.value.replace(sign, "."))} />{/snippet}</Field>
    {#if values.credits.trim()}<label class="earned"><input type="checkbox" bind:checked={values.creditsEarned} />{t("editor.subject.credits.earned")}</label>{/if}
  </div>
  <p class="q">{t("editor.subject.credits.footer")}</p>
</Dialog>

<style>
  .name { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 14px; align-items: end; }
  .pair { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 12px; align-items: start; }
  .earned { display: flex; gap: 8px; align-items: center; min-height: 36px; margin-top: calc(1lh + 6px); }
  p { font-size: 12px; }
  .colours { display: flex; flex-wrap: wrap; gap: 6px; }
  .colours > * { width: 24px; height: 24px; border-radius: 7px; background: var(--s); box-shadow: 0 0 0 1px var(--line2); }
  [aria-pressed="true"], .own { outline: 2px solid var(--ink); outline-offset: 2px; }
  input[type="color"] { padding: 0; border: 0; appearance: none; overflow: hidden; background: conic-gradient(#e53935, #fdd835, #43a047, #1e88e5, #8e24aa, #e53935); }
  input[type="color"]::-webkit-color-swatch-wrapper { padding: 0; }
  input[type="color"]::-webkit-color-swatch { border: 0; opacity: 0; }
  .own::-webkit-color-swatch { opacity: 1 !important; }
  .colours > :focus-visible { outline: 2px solid var(--ink); outline-offset: 4px; }
  @media (forced-colors: active) { .colours > * { forced-color-adjust: none; } }
</style>
