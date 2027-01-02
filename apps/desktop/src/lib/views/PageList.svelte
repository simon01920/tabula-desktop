<script lang="ts">
  /* eslint-disable svelte/no-navigation-without-resolve -- `pageHref` and `hitHref` answer resolved addresses */
  import type { PageView } from "../bindings/PageView";
  import type { SubjectView } from "../bindings/SubjectView";
  import { langOf, region, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Cover from "../ui/Cover.svelte";
  import Icon from "../ui/Icon.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { shell } from "../shell/shell.svelte";
  import { arrows } from "./nav";
  import { dayText } from "./texts";
  import { asked, pageHref, toggleStar, trashPage } from "./pageActions.svelte";
  import PageMenu from "./PageMenu.svelte";
  import { pageItems } from "./menus";
  import { offer } from "../ui/offers";
  import { edited, firstLine } from "./pages.ts";

  /**
   * Pages as rows or as cards, in the order given. `all`: every page, for their actions. `subjects`: names them in each row;
   * the page of one subject leaves it out.
   */
  let { pages, all, layout, texts, subjects, bare = false, library = false }: { pages: PageView[]; all: PageView[]; layout: "grid" | "preview" | "list"; texts: Map<string, string>; subjects?: Map<string, SubjectView>; bare?: boolean; library?: boolean } = $props();
  /** The plain dated row of a subject's page has the full date (DESIGN_SYSTEM §8.8). */
  const date = (ms: number) => new Intl.DateTimeFormat(region(), { day: "numeric", month: "long", year: "numeric" }).format(ms);
  /** Elsewhere "Yesterday", "Fri 9 Oct", and the year only when it is another one. */
  const short = (ms: number) => {
    const day = new Date(ms).toLocaleDateString("sv");
    const today = shell.day.data?.date;
    return dayText(day, today, { weekday: "short", day: "numeric", month: "short", year: today?.slice(0, 4) === day.slice(0, 4) ? undefined : "numeric" });
  };
  const title = (page: PageView) => page.title.trim() || t("editor.untitled");
  function onkeydown(event: KeyboardEvent, page: PageView) {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.key === "F2") asked.value = { kind: "rename", page, all };
    else if (event.key === "Delete" || event.key === "Backspace") trashPage(page, all);
    else return;
    event.preventDefault();
  }
</script>

<ul class={[layout, { library }]} data-flow={layout === "list" ? undefined : true} {@attach arrows}>
  {#each pages as page, index (page.id)}
    {const subject = $derived(page.subjectId ? subjects?.get(page.subjectId) : undefined)}
    <li data-page={page.id} {@attach offer(() => pageItems(page, all))}>
      {#if layout === "list" && library}
        <a class="row" data-cell="{index},0,1,1" href={pageHref(page.id)} onkeydown={(event) => onkeydown(event, page)}>
          <span class="name">
            <span class="head">{#if subject}<SubjectTile {subject} size={18} />{:else}<Icon name="page" size={18} />{/if}<strong class="cut">{title(page)}</strong></span>
            <span class="text cut">{(texts.get(page.id) ?? "").replace(/\s+/g, " ")}</span>
          </span>
          <time class="num" datetime={new Date(edited(page)).toISOString()}>{short(edited(page))}</time>
          <time class="num made" datetime={new Date(page.createdAt).toISOString()}>{short(page.createdAt)}</time>
        </a>
      {:else if layout === "list"}
        <a class="row" data-cell="{index},0,1,1" href={pageHref(page.id)} onkeydown={(event) => onkeydown(event, page)}>
          {#if subject && !bare}<SubjectTile {subject} size={18} />{:else}<Icon name="page" size={18} />{/if}
          <strong class="cut">{title(page)}</strong>
          <span class="text cut">{firstLine(texts.get(page.id))}</span>
          <span class="grow"></span>
          {#if subject && !bare}<span class="text cut name">{subject.name}</span>{/if}
          <time class="num" datetime={new Date(edited(page)).toISOString()}>{date(edited(page))}</time>
        </a>
      {:else}
        <Cover {subject} plain={layout === "grid"} height={286} href={pageHref(page.id)} title={title(page)} when={short(edited(page))} paper={page.paper} text={texts.get(page.id)} cell="{index},0,1,1" onkeydown={(event) => onkeydown(event, page)} />
      {/if}
      <div class="tools">
        <Button kind="icon" icon="star" label={t(page.isStarred ? "editor.unstar" : "editor.star")} lang={langOf("editor.star")} aria-pressed={page.isStarred} onclick={() => toggleStar(page)} />
        <PageMenu {page} {all} />
      </div>
    </li>
  {/each}
</ul>

<style>
  .grid, .preview { display: grid; grid-template-columns: repeat(auto-fill, minmax(236px, 1fr)); gap: 20px; }
  .preview { gap: 16px; }
  li { position: relative; min-width: 0; }
  .list li { display: flex; align-items: center; gap: 4px; }
  .row { display: flex; flex: 1; align-items: center; gap: 11px; min-width: 0; min-height: 38px; padding: 0 12px; margin: 0 0 0 -12px; border-radius: 12px; }
  .row:hover { background: var(--hover); }
  .row:focus-visible { outline-offset: -2px; }
  .row > :global(svg) { color: var(--pencil); flex: none; }
  .row strong { font-weight: 600; flex: 0 1 auto; max-width: 45%; }
  .text { color: var(--pencil); min-width: 0; }
  .name { flex: 0 1 auto; max-width: 20%; }
  time { color: var(--pencil); min-width: 96px; text-align: right; flex: none; }
  /* The library row and the columns under its header (Notes.svelte): 62 high, two dates of 100. */
  .library .row { display: grid; grid-template-columns: minmax(0, 1fr) 100px 100px; gap: 12px; height: 62px; padding: 0 14px; margin: 0; border-radius: 16px; }
  .library .name { display: block; max-width: none; color: inherit; }
  .library .head { display: flex; align-items: center; gap: 7px; }
  .library .head > :global(svg) { color: var(--pencil); flex: none; }
  .library strong { font-size: 15px; max-width: none; }
  .library .text { display: block; font-size: 13px; }
  .library time { text-align: left; min-width: 0; font-size: 13px; }
  @media (max-width: 1179px) { .library .row { grid-template-columns: minmax(0, 1fr) 100px; } .library .made { display: none; } }
  @media (max-width: 599px) { .library .row { grid-template-columns: minmax(0, 1fr); } .library time { display: none; } .library .row .text { display: block; } }
  .tools { display: flex; gap: 2px; flex: none; }
  .grid .tools, .preview .tools { position: absolute; top: 14px; right: 14px; background: var(--card); border-radius: 11px; box-shadow: 0 0 0 1px var(--line); opacity: 0; }
  .grid li:hover .tools, .preview li:hover .tools, .tools:focus-within, li:focus-within .tools { opacity: 1; }
  @media (hover: none) { .grid .tools, .preview .tools { opacity: 1; } }
  @media (max-width: 859px) { .row .text { display: none; } }
  @media (max-width: 599px) { time { display: none; } }
</style>
