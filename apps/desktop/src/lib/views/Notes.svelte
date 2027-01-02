<script lang="ts">
  import { library, pages } from "../commands";
  import { getLocale, langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import Card from "../ui/Card.svelte";
  import Icon from "../ui/Icon.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import PlusTile from "../ui/PlusTile.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import Failure from "./Failure.svelte";
  import { load } from "./load.svelte";
  import { newPage, pageTexts } from "./pageActions.svelte";
  import PageList from "./PageList.svelte";
  import { newPageCommand } from "./menus";
  import { area } from "../ui/offers";
  import { sortPages, type Sort } from "./pages.ts";

  const notes = load(() => pages({ kind: "library" }), 30_000);
  const texts = pageTexts();
  const all = load(library, 60_000);
  const subjects = $derived(new Map(all.data?.subjects.map((item) => [item.subject.id, item.subject])));

  const layouts = ["grid", "preview", "list"] as const;
  const sorts = ["updated", "created", "title"] as const;
  let layout = $state(layouts.find((name) => name === localStorage.getItem("notes.view")) ?? "preview");
  let sort = $state<Sort>(sorts.find((name) => name === localStorage.getItem("notes.sort")) ?? "updated");
  let isReversed = $state(false);
  const sorted = $derived(sortPages(notes.data?.pages ?? [], sort, isReversed, getLocale()));
  /** A second click on the sorted column turns the order (DESIGN_SYSTEM §8.8). */
  function sortBy(value: Sort) {
    isReversed = value === sort && !isReversed;
    sort = value;
    localStorage.setItem("notes.sort", value);
  }
  const columns: [Sort, string][] = [["title", "pages.column.name"], ["updated", "pages.sort.updated"], ["created", "pages.sort.created"]];
</script>

<svelte:head><title>{t("nav.allNotes")} – Tabula</title></svelte:head>

<div class="pad" {@attach area(() => [newPageCommand()])}>
  <div class="head">
    <PlusTile label={t("nav.newPage")} lang={langOf("nav.newPage")} onclick={() => newPage()} />
    <h1 lang={langOf("nav.allNotes")}>{t("nav.allNotes")}</h1>
    <span class="grow"></span>
    {#if layout !== "list"}
      <Popover label={t("pages.sort")} role="menu" at="below-end">
        {#snippet trigger(attributes)}<Button kind="icon" icon="sort" label={t("pages.sort")} lang={langOf("pages.sort")} {...attributes} />{/snippet}
        {#snippet children(close)}
          {#each sorts as value (value)}
            <MenuItem checked={sort === value} lang={langOf(`pages.sort.${value}`)} onpick={() => { close(); if (sort !== value) sortBy(value); }}>{t(`pages.sort.${value}`)}</MenuItem>
          {/each}
          <MenuItem icon="sort" lang={langOf("pages.sort.reverse")} onpick={() => { close(); isReversed = !isReversed; }}>{t("pages.sort.reverse")}</MenuItem>
        {/snippet}
      </Popover>
    {/if}
    <Segmented
      icons
      label={t("subject.layout")}
      options={[{ value: "grid", icon: "cards", text: t("timetable.view.grid") }, { value: "preview", icon: "preview", text: t("subject.layout.preview"), lang: langOf("subject.layout.preview") }, { value: "list", icon: "list", text: t("timetable.view.list"), lang: langOf("timetable.view.list") }]}
      value={layout}
      onpick={(value) => { layout = value; localStorage.setItem("notes.view", value); }}
    />
  </div>
  {#if notes.error}<Failure error={notes.error} />{/if}
  {#if sorted.length}
    {#if layout === "list"}
      <div class="head-row" role="group" aria-label={t("pages.sort")}>
        {#each columns as [value, key] (value)}
          <button type="button" class={[value, { on: sort === value }]} aria-pressed={sort === value} lang={langOf(key)} onclick={() => sortBy(value)}>{t(key)}{#if sort === value}<span class={{ up: isReversed }} aria-hidden="true"><Icon name="down" size={14} /></span>{/if}</button>
        {/each}
      </div>
    {/if}
    <PageList pages={sorted} all={notes.data?.pages ?? []} {layout} texts={texts.current} {subjects} library />
  {:else if notes.data}
    <Card>
      <div class="empty">
        <Character {...states.notesNone} />
        <p class="q" lang={langOf("today.recent.none")}>{t("today.recent.none")}</p>
        <Button icon="plus" lang={langOf("nav.newPage")} onclick={() => newPage()}>{t("nav.newPage")}</Button>
      </div>
    </Card>
  {:else if !notes.error}
    <div class="loading" aria-busy="true"><span></span><span></span><span></span></div>
  {/if}
</div>

<style>
  .head { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; margin: 6px 0 18px; }
  h1 { font-size: 32px; font-weight: 700; letter-spacing: -0.03em; line-height: 1.15; }
  /* The columns of the rows below; at the right the room of their two buttons. */
  .head-row { display: grid; grid-template-columns: minmax(0, 1fr) 100px 100px; gap: 12px; height: 38px; padding: 0 78px 0 14px; margin-bottom: 8px; border-bottom: 1px solid var(--line); }
  .head-row button { display: flex; align-items: center; gap: 6px; min-width: 0; color: var(--pencil); }
  .head-row .on { color: var(--text); font-weight: 500; }
  .head-row button:hover { color: var(--text); }
  .up { transform: rotate(180deg); }
  @media (max-width: 1179px) { .head-row { grid-template-columns: minmax(0, 1fr) 100px; } .head-row .created { display: none; } }
  @media (max-width: 599px) { .head-row { grid-template-columns: minmax(0, 1fr) auto auto; } .head-row .created { display: flex; } }
  .empty { display: grid; justify-items: center; gap: 10px; padding: 28px 16px; text-align: center; }
  .loading { display: grid; gap: 8px; }
  .loading span { height: 62px; border-radius: 16px; background: var(--nested); }
  @media (max-width: 599px) { h1 { font-size: 24px; } }
</style>
