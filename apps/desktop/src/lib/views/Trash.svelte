<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import type { ChangedFileView } from "../bindings/ChangedFileView";
  import type { DeletedPage } from "../bindings/DeletedPage";
  import { changedFiles, deletedPages, library, purgePage, restorePage, showFile } from "../commands";
  import { has } from "../i18n/core";
  import { langOf, region, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Icon from "../ui/Icon.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import Failure from "./Failure.svelte";
  import { load } from "./load.svelte";
  import { rescueFocus } from "./nav";
  import { command } from "./menus";
  import { named, offer } from "../ui/offers";
  import { planner } from "./planner.svelte";

  /** As the storage has it (DATA_MODEL §6). */
  const DAYS = 30;
  const trash = load(deletedPages, 30_000);
  const all = load(library, 60_000);
  const subjects = $derived(new Map(all.data?.subjects.map((item) => [item.subject.id, item.subject])));
  const date = (ms: number) => new Intl.DateTimeFormat(region(), { day: "numeric", month: "long", year: "numeric" }).format(ms);
  const title = (page: DeletedPage) => page.title.trim() || t("editor.untitled");
  const left = (page: DeletedPage) => Math.max(0, DAYS - Math.floor(((shell.day.data?.now ?? page.deletedAt) - page.deletedAt) / 86_400_000));
  const about = (file: ChangedFileView) => (file.change === null ? "pages.purge.held" : "pages.purge.changed");

  /** The page that is about to go for good, and the files of it that were changed elsewhere. */
  let asked = $state.raw<{ page: DeletedPage; files: ChangedFileView[] }>();
  /** Why a page stays, beside it until it goes. */
  let stays = $state.raw<Record<string, { key: string; name?: string }>>({});
  const stay = (id: string, key: string, name?: string) => (stays = { ...stays, [id]: { key, name } });

  // A page whose days are over and is still here was left by the automatic delete: asked once why, as that reads its notes.
  const looked = new SvelteSet<string>();
  $effect(() => {
    for (const page of trash.data?.pages ?? []) {
      if (left(page) || looked.has(page.id)) continue;
      looked.add(page.id);
      changedFiles(page.id).then(([file]) => file && stay(page.id, file.change === null ? "pages.purge.held" : "pages.trash.kept", file.fileName), () => {});
    }
  });

  /** The rows that stay take the focus of the one that went (Frame.svelte, `keepFocus`). */
  const restore = (page: DeletedPage) => planner.page(() => restorePage(page.id));
  const ask = (page: DeletedPage) => changedFiles(page.id).then((files) => (asked = { page, files }), planner.fail);
  async function purge() {
    const { page, files } = asked!;
    const ids = trash.data?.pages.map((item) => item.id) ?? [];
    const next = ids[ids.indexOf(page.id) + 1] ?? ids[ids.indexOf(page.id) - 1];
    try {
      // Not planner.page: nothing takes a purge back, so no Undo may be offered for it.
      const answer = await purgePage(page.id, files.map((file) => file.change!));
      // Changed again meanwhile: the dialog stays and asks about what there is now.
      if (answer.status === "unconfirmed") {
        asked = { page, files: answer.files };
        return false;
      }
      if (answer.status === "refused") {
        const key = `pages.purge.refused.${answer.reason}`;
        stay(page.id, has(key) ? key : "pages.purge.refused");
      } else {
        planner.purged(answer.history);
        planner.toast = { text: t("pages.purged"), lang: langOf("pages.purged") };
        rescueFocus(() => document.querySelector<HTMLElement>(`main [data-page="${next}"] button`));
      }
    } catch (error) {
      planner.fail(error as Parameters<typeof planner.fail>[0]);
    }
    planner.version++;
    return true;
  }
</script>

<svelte:head><title>{t("nav.trash")} – Tabula</title></svelte:head>

<div class="pad">
  <h1 lang={langOf("nav.trash")}>{t("nav.trash")}</h1>
  <p class="q" lang={langOf("pages.trash.hint")}>{t("pages.trash.hint")}</p>
  {#if trash.error}<Failure error={trash.error} />{/if}
  {#if trash.data?.pages.length}
    <ul>
      {#each trash.data.pages as page (page.id)}
        {const subject = $derived(page.subjectId ? subjects.get(page.subjectId) : undefined)}
        <li data-page={page.id} {@attach offer(() => named(title(page), [command("pages.restore", "undo", () => restore(page)), command("pages.purge", "trash", () => ask(page), { danger: true })]))}>
          {#if subject}<SubjectTile {subject} size={18} />{:else}<Icon name="page" size={18} />{/if}
          <span class="grow">
            <strong class="cut">{title(page)}</strong>
            <small class="num">{[subject?.name, t("pages.trash.deleted", date(page.deletedAt)), left(page) ? t("pages.trash.left", left(page)) : "", page.subpages ? t("pages.trash.subpages", page.subpages) : ""].filter(Boolean).join(" · ")}</small>
            {#if stays[page.id]}
              <small class="stays" role="status" lang={langOf(stays[page.id].key)}><Icon name="warning" size={14} />{t(stays[page.id].key, stays[page.id].name ?? "")}</small>
            {/if}
          </span>
          <span class="acts">
            <Button icon="undo" lang={langOf("pages.restore")} aria-label="{t('pages.restore')}: {title(page)}" onclick={() => restore(page)}>{t("pages.restore")}</Button>
            <Button danger icon="trash" lang={langOf("pages.purge")} aria-label="{t('pages.purge')}: {title(page)}" data-tip={t("pages.purge")} onclick={() => ask(page)}><span class="word">{t("pages.purge")}</span></Button>
          </span>
        </li>
      {/each}
    </ul>
  {:else if trash.data}
    <div class="empty"><Character {...states.trashEmpty} /><p lang={langOf("pages.trash.none")}>{t("pages.trash.none")}</p></div>
  {:else if !trash.error}
    <div class="loading" aria-busy="true"><span></span><span></span></div>
  {/if}
</div>

{#if asked}
  <Dialog title={t("pages.purge.title", title(asked.page))} confirm={asked.files.some((file) => file.change === null) ? undefined : "pages.purge"} danger onsubmit={purge} onclose={() => (asked = undefined)}>
    <p lang={langOf("pages.purge.text")}>{t("pages.purge.text")}</p>
    {#if asked.page.subpages}<p>{t("pages.purge.subpages", asked.page.subpages)}</p>{/if}
    {#if asked.page.backups}<p>{t("pages.purge.backups", asked.page.backups)}</p>{/if}
    {#each asked.files as file (file.id)}
      <div class="file" lang={langOf(about(file))}>
        <Icon name="warning" />
        <p class="grow">{t(about(file), file.fileName)}</p>
        {#if file.change !== null}<Button icon="file" aria-label="{t('pages.purge.show')}: {file.fileName}" lang={langOf("pages.purge.show")} onclick={() => showFile(file.pageId, file.id).catch(planner.fail)}>{t("pages.purge.show")}</Button>{/if}
      </div>
    {/each}
  </Dialog>
{/if}

<style>
  h1 { font-size: 34px; font-weight: 700; letter-spacing: -0.035em; line-height: 1.15; margin: 6px 0 8px; }
  ul { margin-top: 14px; }
  li { display: flex; align-items: center; gap: 11px; padding: 8px 0; border-bottom: 1px solid var(--line); }
  li > :global(svg) { color: var(--pencil); flex: none; }
  .grow { min-width: 0; }
  strong { display: block; font-weight: 600; }
  small { display: block; font-size: 12px; color: var(--pencil); overflow-wrap: anywhere; }
  .stays { color: var(--text); }
  .stays > :global(svg) { color: var(--red); vertical-align: -2px; margin-right: 5px; }
  .acts { display: flex; gap: 8px; flex: none; }
  .file { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 10px; overflow-wrap: anywhere; }
  .file > :global(svg) { color: var(--red); margin-top: 2px; }
  .file p { min-width: 200px; }
  .empty { display: grid; justify-items: center; gap: 10px; padding: 12vh 0; color: var(--pencil); text-align: center; }
  .loading { display: grid; gap: 8px; margin-top: 14px; }
  .loading span { height: 52px; border-radius: 12px; background: var(--nested); }
  /* Narrow: the words give way, the names stay for a screen reader and the tooltip. */
  @media (max-width: 599px) {
    h1 { font-size: 24px; }
    .word { position: absolute; clip-path: inset(50%); }
    .acts :global(.button) { padding: 0 9px; gap: 0; }
    .acts :global(.button:first-child) { gap: 7px; padding: 0 12px; }
  }
</style>
