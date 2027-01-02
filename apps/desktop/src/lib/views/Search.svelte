<script lang="ts">
  /* eslint-disable svelte/no-navigation-without-resolve -- `pageHref` and `hitHref` answer resolved addresses */
  import { replaceState } from "$app/navigation";
  import { page } from "$app/state";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import Failure from "./Failure.svelte";
  import Marked from "./Marked.svelte";
  import { arrows } from "./nav";
  import { hitCommands } from "./menus";
  import { offer } from "../ui/offers";
  import { finding, groupKeys, hitHref, kinds, places } from "./finding.svelte";
  import { groupHits } from "./pages.ts";
  import SubjectTile from "../ui/SubjectTile.svelte";

  let query = $state(page.url.searchParams.get("q") ?? "");
  const found = finding(() => query);
  const where = places();
  const groups = $derived(groupHits(found.hits ?? [], found.of));
  const order = $derived(groups.flatMap((group) => group.hits));
  /** Kept in the address, so that Back from a page comes to the same results. */
  function keep() {
    const url = new URL(page.url.href);
    url.searchParams.set("q", query);
    replaceState(url, {});
  }
</script>

<svelte:head><title>{t("nav.search")} – Tabula</title></svelte:head>

<div class="pad">
  <h1 lang={langOf("pages.search.title")}>{t("pages.search.title")}</h1>
  <div class="field">
    <Icon name="search" />
    <!-- svelte-ignore a11y_autofocus (the page is this field) -->
    <input type="search" autofocus bind:value={query} oninput={keep} maxlength="256" aria-label={t("pages.search.title")} placeholder={t("nav.search")} />
  </div>
  <p class="hidden" role="status">{found.hits && !found.isBusy ? t("pages.search.count", found.hits.length) : ""}</p>
  {#if found.error}<Failure error={found.error} />
  {:else if !query.trim()}
    <div class="empty"><Icon name="search" size={24} /><p lang={langOf("pages.search.hint")}>{t("pages.search.hint")}</p></div>
  {:else if !found.hits}
    <p class="q" lang={langOf("pages.search.busy")}>{t("pages.search.busy")}</p>
  {:else if !found.hits.length}
    <div class="empty"><Character {...states.notesNotFound} /><p lang={langOf("pages.search.none")}>{t("pages.search.none", found.of)}</p></div>
  {:else}
    <div {@attach arrows}>
      {#each groups as group (group.kind)}
        <h2 lang={langOf(groupKeys[group.kind])}>{t(groupKeys[group.kind])}</h2>
        <ul>
          {#each group.hits as hit (hit.id)}
            {const subject = $derived(where.emblem(hit))}
            <li {@attach offer(() => hitCommands(hit))}><a data-cell="{order.indexOf(hit)},0,1,1" href={hitHref(hit)} data-hit={hit.kind}>
              {#if subject}<SubjectTile {subject} size={18} />{:else}<Icon name={kinds[hit.kind]} size={18} />{/if}
              <span class="grow">
                <strong class="cut">{#if hit.title.length}<Marked parts={hit.title} />{:else}{t("editor.untitled")}{/if}</strong>
                <span class="line cut"><Marked parts={hit.excerpt} /></span>
              </span>
              <span class="place cut">{where.of(hit)}</span>
            </a></li>
          {/each}
        </ul>
      {/each}
    </div>
  {/if}
  {#if !found.isComplete && found.hits}<p class="q" lang={langOf("pages.search.partial")}>{t("pages.search.partial")}</p>{/if}
</div>

<style>
  h1 { font-size: 34px; font-weight: 700; letter-spacing: -0.035em; line-height: 1.15; margin: 6px 0 14px; }
  .field { display: flex; align-items: center; gap: 9px; height: 40px; padding: 0 12px; margin-bottom: 14px; border-radius: 12px; background: var(--card); box-shadow: 0 0 0 1px var(--edge); color: var(--pencil); }
  .field:focus-within { outline: 2px solid var(--ink); outline-offset: 2px; }
  input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; font: inherit; color: var(--text); }
  .empty { display: grid; justify-items: center; gap: 10px; padding: 12vh 0; color: var(--pencil); text-align: center; overflow-wrap: anywhere; }
  li a { display: flex; align-items: flex-start; gap: 11px; padding: 8px 12px; margin: 0 -12px; border-radius: 12px; }
  li a:hover { background: var(--hover); }
  li a:focus-visible { outline-offset: -2px; }
  li a > :global(svg) { color: var(--pencil); margin-top: 2px; flex: none; }
  .grow { min-width: 0; }
  h2 { font-size: 12px; font-weight: 500; letter-spacing: 0; color: var(--pencil); margin: 14px 0 2px; }
  .place { flex: 0 1 auto; max-width: 35%; font-size: 13px; color: var(--pencil); }
  strong, .line { display: block; font-weight: 600; }
  .line { font-weight: 400; font-size: 13px; color: var(--pencil); }
  @media (max-width: 599px) { h1 { font-size: 24px; } }
</style>
