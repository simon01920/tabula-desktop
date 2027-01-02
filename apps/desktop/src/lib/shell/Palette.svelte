<script lang="ts">
  /* eslint-disable svelte/no-navigation-without-resolve -- `pageHref` and `hitHref` answer resolved addresses */
  import { goto } from "$app/navigation";
  import { resolve } from "$app/paths";
  import type { PageView } from "../bindings/PageView";
  import type { Segment } from "../bindings/Segment";
  import type { SubjectView } from "../bindings/SubjectView";
  import { pages } from "../commands";
  import { focusMode, setFocusMode } from "../formats/focus.svelte";
  import { paper } from "../formats/paper.svelte.ts";
  import { exportAs, formatName, formats, printNote } from "../formats/ui.ts";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { finding, groupKeys, hitHref, kinds, places } from "../views/finding.svelte";
  import Marked from "../views/Marked.svelte";
  import { newPage, pageHref } from "../views/pageActions.svelte";
  import { groupHits, isExact } from "../views/pages.ts";
  import { shell } from "./shell.svelte";

  /** Ctrl+K (DESIGN_SYSTEM §8.2). Comes and goes without motion: it is used from the keyboard. */
  let query = $state("");
  /** What the arrows or the pointer chose; without it the best one. */
  let picked = $state<number>();
  let recent = $state.raw<PageView[]>([]);
  pages({ kind: "recent" }).then(({ pages }) => (recent = pages.slice(0, 7)), () => {});
  const found = finding(() => query);
  const where = places();
  const uid = $props.id();
  /** Each kind has its own places, so that many notes never push the subject out. */
  const MOST = { subject: 3, page: 8, task: 3, exam: 3 };

  type Option = { key: string; icon: IconName; title: Segment[]; line?: Segment[]; place?: string; subject?: SubjectView; isExact?: boolean; isCommand?: boolean; run: () => unknown };
  const plain = (text: string): Segment[] => [{ text, isMatch: false }];
  /** The index has not answered what stands in the field: its hits are those of the word before, and none is offered. */
  const isPending = $derived(!!query.trim() && found.of !== query.trim() && !found.error);
  const groups = $derived.by((): { label: string; options: Option[] }[] => {
    const make: Option = { key: "new", icon: "newPage", title: plain(t("nav.newPage")), isCommand: true, run: () => newPage() };
    const note = focusMode.note;
    const commands: Option[] = [make];
    if (note) commands.push(
      ...formats.map((format): Option => ({ key: `export-${format.id}`, icon: "page", title: plain(t("formats.export.as", formatName(format))), isCommand: true, run: () => { note.editor?.commands.focus(); return exportAs(note, format); } })),
      { key: "print", icon: "print", title: plain(t("formats.print")), isCommand: true, run: () => { note.editor?.commands.focus(); return printNote(note); } },
      { key: "paper", icon: "settings", title: plain(t("formats.paper.open")), isCommand: true, run: () => (paper.isAsked = true) },
      { key: "focus", icon: "sidebar", title: plain(t("editor.focus")), isCommand: true, run: () => { setFocusMode(!focusMode.isOn); note.editor?.commands.focus(); } },
    );
    const asked = query.trim();
    if (!asked) {
      const options = recent.map((page) => ({ key: page.id, icon: "page" as const, title: plain(page.title.trim() || t("editor.untitled")), place: where.of({ kind: "page", id: page.id }), run: () => goto(pageHref(page.id)) }));
      return [...(options.length ? [{ label: "today.recent", options }] : []), { label: "pages.group.commands", options: commands }];
    }
    const hits = found.of === asked && !found.error ? groupHits(found.hits ?? [], asked) : [];
    const kindsOf = hits.map(({ kind, hits }) => ({
      kind,
      label: groupKeys[kind],
      options: hits.slice(0, MOST[kind]).map((hit): Option => ({ key: hit.kind + hit.id, icon: kinds[hit.kind], title: hit.title.length ? hit.title : plain(t("editor.untitled")), line: hit.excerpt, place: where.of(hit), subject: where.emblem(hit), isExact: isExact(hit, asked), run: () => goto(hitHref(hit)) })),
    }));
    const all: Option = { key: "all", icon: "search", title: plain(t("pages.search.all", asked)), isCommand: true, run: () => goto(resolve(`/search?q=${encodeURIComponent(asked)}`)) };
    // Subjects and commands first, then notes and the rest.
    return [...kindsOf.filter((group) => group.kind === "subject"), { label: "pages.group.commands", options: [all, ...commands] }, ...kindsOf.filter((group) => group.kind !== "subject")];
  });
  const options = $derived(groups.flatMap((group) => group.options));
  /** An exact title, else the first thing found, else the first command. */
  const best = $derived(Math.max(0, options.findIndex((option) => option.isExact) >= 0 ? options.findIndex((option) => option.isExact) : options.findIndex((option) => !option.isCommand)));
  const at = $derived(Math.min(picked ?? best, options.length - 1));

  const close = () => (shell.palette = false);
  function choose(option?: Option) {
    if (!option) return;
    close();
    option.run();
  }
  function onkeydown(event: KeyboardEvent) {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step) picked = (at + step + options.length) % options.length;
    else if (event.key === "Enter" && !event.isComposing) {
      if (!isPending) choose(options[at]);
    } else if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") close();
    else return;
    event.preventDefault();
    if (step) document.getElementById(`${uid}-${picked}`)?.scrollIntoView({ block: "nearest" });
  }
</script>

<dialog aria-label={t("nav.search")} onclose={close} onpointerdown={(event) => event.target === event.currentTarget && close()} {@attach (node) => (node as HTMLDialogElement).showModal()}>
  <div class="field">
    <Icon name="search" />
    <!-- svelte-ignore a11y_autofocus (a dialog for typing) -->
    <input autofocus role="combobox" aria-expanded="true" aria-controls="{uid}-list" aria-activedescendant="{uid}-{at}" aria-label={t("nav.search")} placeholder={t("nav.search")} maxlength="256" bind:value={query} oninput={() => (picked = undefined)} {onkeydown} />
  </div>
  {#if found.error}<p class="label" role="alert" lang={langOf("error.searchUnavailable")}>{t("error.searchUnavailable")}</p>
  {:else if isPending}<p class="label" role="status" lang={langOf("pages.search.busy")}>{t("pages.search.busy")}</p>
  {:else if query.trim() && !found.hits?.length}<p class="label" role="status" lang={langOf("pages.search.none")}>{t("pages.search.none", found.of)}</p>{/if}
  <div class="list" id="{uid}-list" role="listbox" aria-label={t("nav.search")}>
    {#each groups as group (group.label)}
      <div role="group" aria-label={t(group.label)}>
        <div class="label" aria-hidden="true" lang={langOf(group.label)}>{t(group.label)}</div>
        {#each group.options as option (option.key)}
          {const index = $derived(options.indexOf(option))}
          <!-- svelte-ignore a11y_click_events_have_key_events (the field has the keys) -->
          <div class="option" id="{uid}-{index}" role="option" tabindex="-1" aria-selected={index === at} onclick={() => choose(option)} onpointermove={() => (picked = index)}>
            {#if option.subject}<SubjectTile subject={option.subject} size={18} />{:else}<Icon name={option.icon} size={18} />{/if}
            <span class="cut title"><Marked parts={option.title} /></span>
            <span class="cut line">{#if option.line}<Marked parts={option.line} />{/if}</span>
            {#if option.place}<span class="cut place">{option.place}</span>{/if}
          </div>
        {/each}
      </div>
    {/each}
  </div>
</dialog>

<style>
  dialog { width: 560px; max-width: calc(100vw - 24px); max-height: min(440px, calc(100vh - 70px)); margin: 52px auto auto; padding: 8px; display: flex; flex-direction: column; overflow: hidden; color: var(--text); background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--pop); }
  dialog::backdrop { background: transparent; }
  .field { display: flex; align-items: center; gap: 9px; height: 44px; padding: 0 11px; flex: none; color: var(--pencil); border-bottom: 1px solid var(--line); }
  input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; font: inherit; color: var(--text); }
  /* The field is the only stop; the line under it shows where the typing goes. */
  .field:focus-within { border-bottom: 2px solid var(--ink); }
  .label { font-size: 12px; font-weight: 500; color: var(--pencil); padding: 8px 11px 2px; overflow-wrap: anywhere; }
  .list { overflow: auto; min-height: 0; scrollbar-width: thin; }
  .option { display: flex; align-items: center; gap: 10px; min-height: 40px; padding: 0 11px; border-radius: 11px; }
  .option[aria-selected="true"] { background: var(--sel); }
  .option > :global(svg) { color: var(--pencil); flex: none; }
  .title { flex: 0 1 auto; max-width: 60%; }
  .line { flex: 1; min-width: 0; font-size: 12px; color: var(--pencil); }
  .place { flex: 0 1 auto; max-width: 30%; font-size: 12px; color: var(--pencil); }
  .option[aria-selected="true"] > .line, .option[aria-selected="true"] > .place { color: var(--text); }
</style>
