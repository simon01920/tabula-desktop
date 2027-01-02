<script lang="ts">
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import At from "./At.svelte";
  import type { Box, Note } from "./note.svelte.ts";
  import { linkable } from "./page-links.ts";

  /**
   * The pages a note can link to. After `[[` the words are typed in the note and the focus stays there (`query`); from a
   * command the menu has its own field.
   */
  let { note, box, query, replaces = false, onpick, onclose }: {
    note: Note;
    box: Box;
    query?: string;
    /** Words are selected: they will give way to the title. */
    replaces?: boolean;
    onpick: (pick: { id?: string; title: string }) => void;
    onclose: () => void;
  } = $props();
  const uid = $props.id();
  let typed = $state("");
  const passive = $derived(query !== undefined);
  const asked = $derived((query ?? typed).trim().slice(0, 300));
  const pages = $derived(linkable(note.pages ?? [], note.page.id, asked, asked ? 7 : 8));
  const rows = $derived([
    ...pages.map((page) => ({ id: page.id as string | undefined, title: page.title.trim() || t("editor.untitled"), subject: note.subjects.find((item) => item.id === page.subjectId) })),
    ...(asked ? [{ id: undefined, title: asked, subject: undefined }] : []),
  ]);
  let picked = $state<number>();
  $effect(() => {
    void asked;
    picked = undefined;
  });
  // After `[[`, text that no page has stays text: Enter is the line's, until the arrows choose the new page.
  const at = $derived(picked ?? (pages.length || !passive ? 0 : -1));

  function choose(index: number) {
    const row = rows[index];
    if (row) onpick({ id: row.id, title: row.title });
  }
  /** Whether the key was for the menu. */
  export function press(key: string): boolean {
    if (key === "Escape") return (onclose(), true);
    if (!rows.length) return false;
    if (key === "ArrowDown") picked = (at + 1) % rows.length;
    else if (key === "ArrowUp") picked = (Math.max(at, 0) - 1 + rows.length) % rows.length;
    else if ((key === "Enter" || key === "Tab") && at >= 0) choose(at);
    else return false;
    document.getElementById(`${uid}-${picked}`)?.scrollIntoView({ block: "nearest" });
    return true;
  }
  $effect(() => {
    const dom = passive ? note.editor?.view.dom : undefined;
    if (!dom) return;
    dom.setAttribute("aria-controls", `${uid}-list`);
    if (at >= 0) dom.setAttribute("aria-activedescendant", `${uid}-${at}`);
    else dom.removeAttribute("aria-activedescendant");
    return () => {
      dom.removeAttribute("aria-controls");
      dom.removeAttribute("aria-activedescendant");
    };
  });
</script>

<At {box} label={t("editor.kind.pageLink")} role={passive ? "group" : "dialog"} {passive} {onclose}>
  <div class="panel">
    {#if !passive}
      <!-- svelte-ignore a11y_autofocus (a menu for typing) -->
      <input data-first autofocus role="combobox" aria-expanded="true" aria-controls="{uid}-list" aria-activedescendant={at >= 0 && rows.length ? `${uid}-${at}` : undefined} aria-label={t("editor.pagelink.field")} placeholder={t("editor.pagelink.field")} maxlength="300" autocomplete="off" bind:value={typed} onkeydown={(event) => !event.isComposing && event.key !== "Escape" && event.key !== "Tab" && press(event.key) && event.preventDefault()} />
    {/if}
    {#if replaces}<p lang={langOf("editor.pagelink.replaces")}>{t("editor.pagelink.replaces")}</p>{/if}
    {#if asked && !pages.length}<p role="status" lang={langOf("editor.pagelink.none")}>{t("editor.pagelink.none", asked)}</p>{/if}
    <div class="rows" role="listbox" id="{uid}-list" aria-label={t("editor.kind.pageLink")}>
      {#each rows as row, index (row.id ?? "new")}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus (the keys come through the editor or the field) -->
        <div role="option" id="{uid}-{index}" class={["row", { on: index === at }]} aria-selected={index === at} onpointermove={() => (picked = index)} onpointerdown={(event) => event.preventDefault()} onclick={() => choose(index)}>
          {#if row.subject}<SubjectTile subject={row.subject} size={18} />{:else}<Icon name={row.id ? "page" : "newPage"} size={18} />{/if}
          {#if row.id}
            <span class="title">{row.title}</span>{#if row.subject}<small>{row.subject.name}</small>{/if}
          {:else}
            <span class="title" lang={langOf("editor.pagelink.new")}>{t("editor.pagelink.new", row.title)}</span>
          {/if}
        </div>
      {/each}
    </div>
  </div>
</At>

<style>
  .panel { width: min(328px, calc(100vw - 34px)); }
  input { width: 100%; height: 36px; padding: 0 11px; margin-bottom: 6px; border: 1px solid var(--edge); border-radius: 10px; background: var(--card); color: var(--text); font: inherit; }
  input:focus-visible { outline-offset: 0; }
  p { font-size: 12px; color: var(--pencil); padding: 4px 11px; overflow-wrap: anywhere; }
  .rows { max-height: min(300px, calc(100vh - 160px)); overflow: auto; scrollbar-width: none; }
  .row { display: flex; align-items: center; gap: 10px; min-height: 33px; padding: 0 11px; border-radius: 11px; }
  .row > :global(svg) { color: var(--pencil); flex: none; }
  .on { background: var(--sel); }
  .title { flex: 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  small { font-size: 12px; color: var(--pencil); max-width: 35%; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .on small { color: var(--text); }
</style>
