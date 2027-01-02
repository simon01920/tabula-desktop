<script lang="ts">
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import { tick, untrack } from "svelte";
  import type { Today } from "../bindings/Today";
  import { absences, library, pages } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";
  import ListRow from "../ui/ListRow.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { load } from "../views/load.svelte";
  import { arrows } from "../views/nav";
  import { asked, newPage, pageHref, trashPage } from "../views/pageActions.svelte";
  import { command, newPageCommand, pageItems, subjectCommands } from "../views/menus";
  import { named, offer } from "../ui/offers";
  import PageMenu from "../views/PageMenu.svelte";
  import { treeRows, type TreeRow } from "../views/pages.ts";
  import { workspaceMark } from "../views/logic";
  import { subjectsThatFit, type Countdown } from "./countdown";
  import LessonCountdown from "./LessonCountdown.svelte";
  import Dot from "../ui/Dot.svelte";
  import UpdateFoot from "../updates/UpdateFoot.svelte";
  import { updates } from "../updates/updates.svelte";
  import { shell } from "./shell.svelte";

  let { today, countdown }: { today?: Today; countdown?: Countdown } = $props();
  const all = load(library, 60_000);
  const active = $derived(all.data?.timetables.find((item) => item.id === all.data?.activeTimetableId));
  const subjects = $derived(all.data?.subjects.filter((item) => item.timetableId === active?.id).map((item) => item.subject) ?? []);
  const others = $derived(all.data?.timetables.filter((item) => item.id !== active?.id) ?? []);
  const due = $derived(today ? today.tasksDueToday.length + today.overdueCount : 0);
  const soon = (what: string) => resolve("/soon/[what]", { what });
  const absent = load(absences, 60_000);
  const links: { href: string; icon: IconName; key: string }[] = $derived([
    { href: resolve("/"), icon: "today", key: "shell.tab.today" },
    { href: resolve("/timetable"), icon: "timetable", key: "shell.tab.timetable" },
    { href: resolve("/tasks"), icon: "tasks", key: "tasks.title" },
    { href: resolve("/exams"), icon: "exams", key: "exams.title" },
    // As on mobile: only when absences are tracked.
    ...(absent.data?.summary?.trackingEnabled ? [{ href: resolve("/absences"), icon: "absences" as const, key: "settings.absences.title" }] : []),
    { href: resolve("/notes"), icon: "notes", key: "nav.allNotes" },
  ]);
  const here = (href: string) => page.url.pathname === href;

  // The countdown row takes 48 px of the list; the subjects fold so that Starred and Years stay in view.
  let list = $state(0);
  let above = $state(0);
  let below = $state(0);
  let middle = $state(0);
  /** Then it ends in the fade, as without the countdown: no row is cut in half by the line. */
  const overflows = $derived(above + middle + below + 8 > list);
  let subjectList = $state<HTMLElement>();
  let busy = $state(false);
  // svelte-ignore state_referenced_locally (only where it starts)
  let folds = $state(!!countdown);
  $effect(() => {
    // Nothing moves under the pointer or the focus.
    if (!busy) folds = !!countdown;
  });
  const shown = $derived.by(() => {
    const fit = folds && !shell.unfolded && list ? subjectsThatFit(subjects.length, list - above - below - 8) : subjects.length;
    const first = subjects.slice(0, fit);
    // The subject that is open, or that of the open page, is always shown (DESIGN_SYSTEM §8.20).
    const current = page.route.id === "/page/[id]" ? notes.find((item) => item.id === page.params.id)?.subjectId : page.route.id === "/subject/[id]" ? page.params.id : undefined;
    const open = subjects.findIndex((subject) => subject.id === current);
    return open >= fit ? [...first.slice(0, -1), subjects[open]] : first;
  });
  const library_ = load(() => pages({ kind: "library" }), 30_000);
  const notes = $derived(library_.data?.pages ?? []);
  const starred = $derived(notes.filter((item) => item.isStarred));
  const rows = $derived(treeRows(shown, notes, shell.tree));
  const title = (text: string) => text.trim() || t("editor.untitled");

  // Where the student is shows in the tree. Once per place: what is closed afterwards stays closed.
  let revealed = "";
  $effect(() => {
    const id = page.route.id === "/page/[id]" ? page.params.id : undefined;
    const here = notes.find((item) => item.id === id);
    const place = here && [here.id, here.parentPageId, here.subjectId].join();
    if (!here || revealed === place) return;
    revealed = place!;
    void tick().then(() => subjectList?.querySelector(`[data-row="${here.id}"]`)?.scrollIntoView({ block: "nearest" }));
    untrack(() => {
      for (let item: typeof here | undefined = here; item; item = notes.find((other) => other.id === item!.parentPageId)) {
        if (item.parentPageId) shell.setOpen(item.parentPageId, true);
        else if (item.subjectId) shell.setOpen(item.subjectId, true);
      }
    });
  });

  function ontreekey(event: KeyboardEvent, row: TreeRow) {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const node = event.currentTarget as HTMLElement;
    const all = [...node.closest("[role=tree]")!.querySelectorAll<HTMLElement>("[role=treeitem]")];
    if (event.key === "Home") all[0]?.focus();
    else if (event.key === "End") all.at(-1)?.focus();
    else if (event.key === "ArrowRight" && row.hasChildren) {
      if (row.isOpen) all[all.indexOf(node) + 1]?.focus();
      else shell.setOpen(row.id, true);
    } else if (event.key === "ArrowLeft") {
      if (row.isOpen) shell.setOpen(row.id, false);
      else if (row.parent) all.find((item) => item.dataset.row === row.parent)?.focus();
    } else if (event.key === "F2" && row.page) asked.value = { kind: "rename", page: row.page, all: notes };
    else if (event.key === "Delete" && row.page) trashPage(row.page, notes);
    else return;
    event.preventDefault();
  }
  async function unfold() {
    const at = shown.length;
    shell.unfolded = true;
    await tick();
    subjectList?.querySelectorAll<HTMLElement>('a[href*="/subject/"]')[at]?.focus();
  }
</script>

{#snippet link(href: string, icon: IconName, key: string)}
  <ListRow kind="nav" {href} selected={here(href)} aria-current={here(href) ? "page" : undefined}>
    <Icon name={icon} /><span class="grow cut" lang={langOf(key)}>{t(key)}</span>
    {#if key === "tasks.title" && due}<span class="count num"><span aria-hidden="true">{due}</span><span class="hidden">{t("lesson.badge.tasks", due)}</span></span>{/if}
  </ListRow>
{/snippet}

<nav {@attach offer(() => [newPageCommand()])} class={{ floats: shell.sidebarFloats }} aria-label={t("nav.workspace")} data-region="sidebar" data-sveltekit-reset="false" onpointerenter={() => (busy = true)} onpointerleave={() => (busy = false)} onfocusin={() => (busy = true)} onfocusout={() => (busy = false)}>
  <Popover label={t("nav.workspace")} role="menu" width={240}>
    {#snippet trigger(attributes)}
      <button type="button" class="workspace" {...attributes}>
        <span class="mark" aria-hidden="true">{active ? workspaceMark(active) : "T"}</span>
        <span class="cut">{active?.name ?? "Tabula"}</span><Icon name="down" size={14} />
      </button>
    {/snippet}
    {#snippet children(close)}
      {#if active}<MenuItem checked onpick={close}>{active.name}</MenuItem>{/if}
      {#each others as item (item.id)}<MenuItem checked={false} onpick={() => { close(); goto(resolve("/soon/[what]", { what: "years" })); }}>{item.name}</MenuItem>{/each}
      <MenuItem icon="clock" lang={langOf("nav.years.none")} onpick={() => { close(); goto(resolve("/soon/[what]", { what: "years" })); }}>{t("nav.years.none")}</MenuItem>
    {/snippet}
  </Popover>

  <div class={["scroll", { ends: countdown && !overflows }]} bind:clientHeight={list}>
    <div bind:offsetHeight={above}>
      <ListRow kind="nav" lang={langOf("nav.newPage")} aria-keyshortcuts="Control+N" onclick={() => newPage()}><Icon name="newPage" /><span class="grow cut">{t("nav.newPage")}</span></ListRow>
      <div class="gap"></div>
      {#each links as item (item.href)}{@render link(item.href, item.icon, item.key)}{/each}

      <h2 lang={langOf("nav.subjects")}>{t("nav.subjects")}</h2>
    </div>
    <div bind:this={subjectList} bind:offsetHeight={middle}>
      <div role="tree" aria-label={t("nav.subjects")} {@attach arrows}>
        {#each rows as row, index (row.id)}
          {const href = $derived(row.subject ? resolve("/subject/[id]", { id: row.id }) : pageHref(row.id))}
          <div class={["node", { sub: row.page }]} role="none" {@attach offer(() => (row.page ? pageItems(row.page, notes) : subjectCommands(row.subject!)))}>
            <ListRow kind="nav" {href} selected={here(href)} aria-current={here(href) ? "page" : undefined} role="treeitem" aria-level={row.level} aria-expanded={row.hasChildren ? row.isOpen : undefined} data-row={row.id} data-cell="{index},0,1,1" onkeydown={(event: KeyboardEvent) => ontreekey(event, row)}>
              {#if row.subject}<SubjectTile subject={row.subject} size={18} /><span class="cut grow">{row.subject.name}</span>
              {:else}<span class="indent" style:width="{(row.level - 2) * 14 + 18}px"></span><span class="cut grow">{title(row.page.title)}</span>{/if}
            </ListRow>
            {#if row.hasChildren}
              <button type="button" class={["caret", { open: row.isOpen }]} tabindex="-1" aria-hidden="true" data-caret onclick={() => shell.setOpen(row.id, !row.isOpen)}><Icon name="forward" size={16} /></button>
            {/if}
            {#if row.page}<span class="menu"><PageMenu page={row.page} all={notes} quiet /></span>{/if}
          </div>
        {/each}
      </div>
      {#if shown.length < subjects.length}
        <ListRow kind="nav" lang={langOf("nav.more")} onclick={unfold}><Icon name="more" /><span class="grow">{t("nav.more", subjects.length - shown.length)}</span></ListRow>
      {/if}
    </div>

    <div bind:offsetHeight={below}>
      {#if starred.length}
        <h2 lang={langOf("nav.starred")}>{t("nav.starred")}</h2>
        {#each starred as item (item.id)}
          {const subject = $derived(subjects.find((other) => other.id === item.subjectId))}
          <ListRow kind="nav" href={pageHref(item.id)} {@attach offer(() => pageItems(item, notes))}>
            {#if subject}<SubjectTile {subject} size={18} />{:else}<Icon name="page" />{/if}<span class="cut grow">{title(item.title)}</span>
          </ListRow>
        {/each}
      {/if}

      <h2 lang={langOf("nav.years")}>{t("nav.years")}</h2>
      {#each others as item (item.id)}
        <ListRow kind="nav" href={soon("years")} {@attach offer(() => named(item.name, [command("media.open", "clock", () => goto(resolve("/soon/[what]", { what: "years" })))]))}><span class="year" aria-hidden="true">{workspaceMark(item).slice(0, 1)}</span><span class="cut grow">{item.name}</span></ListRow>
      {:else}
        {@render link(soon("years"), "clock", "nav.years.none")}
      {/each}
    </div>
  </div>

  {#if countdown}<LessonCountdown now={countdown} />{/if}
  <div class="foot" data-foot>
    <Button kind="icon" icon="settings" id="settings" label={updates.foot?.isAsking ? `${t("settings.title")}, ${t(updates.foot.key)}` : t("settings.title")} lang={langOf("settings.title")} href={resolve("/settings/[[what]]", {})} aria-current={page.url.pathname.startsWith("/settings") ? "page" : undefined} aria-keyshortcuts="Control+,">{#if updates.foot?.isAsking}<Dot corner />{/if}</Button>
    <Button kind="icon" icon="trash" label={t("nav.trash")} lang={langOf("nav.trash")} href={resolve("/trash")} aria-current={here(resolve("/trash")) ? "page" : undefined} />
    <UpdateFoot><span class="saved cut" lang={langOf("nav.saved")}>{t("nav.saved")}</span></UpdateFoot>
  </div>
</nav>

<style>
  nav { grid-area: 2 / 1; display: flex; flex-direction: column; min-height: 0; min-width: 0; overflow: hidden; user-select: none; }
  .workspace { display: flex; align-items: center; gap: 9px; margin: 2px 10px 2px; padding: 5px 9px; border-radius: 10px; font-weight: 600; }
  .workspace:hover { background: var(--hover); }
  .workspace[aria-expanded="true"] { background: var(--sel); }
  .workspace:active { background: var(--pressed); }
  .workspace > :global(svg) { color: var(--pencil); }
  .mark { width: 24px; height: 24px; border-radius: 7px; background: var(--btn); color: var(--on-btn); display: grid; place-items: center; font-weight: 700; font-size: 10px; flex: none; }
  .scroll { overflow: auto; padding: 0 10px 28px; flex: 1; scrollbar-width: none; mask-image: linear-gradient(#000 calc(100% - 28px), transparent); scroll-padding-bottom: 32px; }
  /* Above the countdown a list that fits ends at the line, without the fade. */
  .ends { mask-image: none; padding-bottom: 8px; scroll-padding-bottom: 8px; }
  h2 { font-size: 13px; font-weight: 650; letter-spacing: 0; padding: 13px 9px 5px; }
  .gap { height: 9px; }
  .node { position: relative; }
  .sub > :global(.row) { color: var(--pencil); }
  .sub > :global(.row:hover), .sub > :global(.row.selected) { color: var(--text); }
  .indent { flex: none; }
  .caret, .menu { position: absolute; top: 0; right: 2px; height: 28px; display: grid; place-items: center; opacity: 0; }
  .caret { width: 24px; color: var(--pencil); }
  .caret > :global(svg) { transition: transform 0.12s var(--out); }
  .caret.open > :global(svg) { transform: rotate(90deg); }
  .node:hover > .caret, .node:focus-within > .caret, .caret.open { opacity: 1; }
  .sub > .caret { left: 8px; right: auto; }
  .menu > :global(.button) { width: 26px; height: 26px; }
  .node:hover > .menu, .menu:focus-within, .node:focus-within > .menu, .menu:has(:global([aria-expanded="true"])) { opacity: 1; }
  @media (hover: none) { .caret, .menu { opacity: 1; } }
  .count { font-size: 12px; color: var(--pencil); font-weight: 500; }
  .year { width: 18px; height: 18px; border-radius: 5px; background: var(--sel); display: grid; place-items: center; font-size: 10px; font-weight: 700; color: var(--pencil); }
  .foot { border-top: 1px solid var(--line); margin: 0 12px; padding: 7px 0 9px; display: flex; align-items: center; gap: 4px; font-size: 12px; color: var(--pencil); }
  .saved { padding-right: 8px; margin-left: auto; }
  .floats { grid-area: auto; position: fixed; left: 10px; top: var(--top); bottom: 10px; width: 252px; max-width: calc(100vw - 20px); z-index: 30; background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--pop); padding-top: 6px; }
  .floats { animation: enter 0.2s var(--drawer); }
  @keyframes enter { from { transform: translateX(-100%); } }
</style>
