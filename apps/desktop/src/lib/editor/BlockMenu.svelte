<script lang="ts">
  import { langOf, t } from "../i18n/index.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import type { IconName } from "../ui/icons";
  import { planner } from "../views/planner.svelte";
  import { addLine, apply, duplicate, kindOf, move, paint, remove, span, turnInto, unitAt, type Kind } from "./actions.ts";
  import At from "./At.svelte";
  import Colours from "./Colours.svelte";
  import { copy, erase as take, HEIGHT, lineAt, set, unmake } from "./blocks/embed/change.ts";
  import { embedOf } from "./embed.ts";
  import type { Ask, Note } from "./note.svelte.ts";
  import SpellRows from "./SpellRows.svelte";
  import { openAddress } from "./open.ts";
  import { CALLOUTS, LANGUAGES } from "./schema.ts";
  import { KEYS } from "./shortcuts.ts";
  import { insertLines, mergeCells, placeOf, splitCells, whyNotMerge, whyNotSplit } from "./table/grid.ts";

  let { note, ask }: { note: Note; ask: Extract<Ask, { kind: "block" }> } = $props();
  // svelte-ignore state_referenced_locally (it closes when either changes)
  const { editor, pos } = { editor: note.editor!, pos: ask.pos };
  const here = editor.state.doc.nodeAt(pos);
  /** An embed has a menu of its own, also inside a callout, which is moved and deleted as a whole. */
  const site = here?.type.name === "embedBlock" ? here : undefined;
  const embed = site && embedOf(site.attrs);
  const isPage = !!embed && !embed.isLocal && site.attrs.view === "frame";
  const unit = site ? { pos, node: site } : unitAt(editor.state.doc, pos)!;
  /** A line with nothing but the address of a website. */
  const line = site ? undefined : lineAt(editor.state, pos);
  const kind = kindOf(editor.state);
  const isText = !unit.node.isAtom && unit.node.type.name !== "table" && unit.node.type.name !== "cueBlock";
  const inner = unit.node.type.name === "callout" ? "callout" : unit.node.type.name === "codeBlock" ? "language" : undefined;
  /** In a table the two "insert" are about its rows, and cells can be merged from here too. */
  const isInTable = !!placeOf(editor.state);
  let sub = $state<"kind" | "colour" | "callout" | "language">();
  let panels: HTMLElement;

  const close = () => {
    note.ask = undefined;
    editor.commands.focus(undefined, { scrollIntoView: false });
  };
  const act = (run: () => unknown) => {
    close();
    run();
  };
  const range = () => span(editor.state, pos);
  function erase() {
    const cut = range();
    const isTask = cut && JSON.stringify(editor.state.doc.slice(cut.from, cut.to).toJSON()).includes('"homeworkBlock"');
    apply(editor, remove(pos));
    // The task is not the block (EDITOR §2, "Shared rules for school blocks").
    if (isTask) planner.toast = { text: t("editor.homework.kept"), lang: langOf("editor.homework.kept") };
  }
  /** From the height that is shown. */
  function resize(step: number) {
    const box = (editor.view.nodeDOM(pos) as HTMLElement).querySelector<HTMLElement>(".box");
    const most = Math.min(HEIGHT.most, parseFloat(box?.style.maxHeight ?? "") || HEIGHT.most);
    if (box) apply(editor, set(pos, { height: Math.min(most, Math.max(HEIGHT.least, box.offsetHeight + step)) }));
  }
  const forms = ["page", "card", "link"] as const;
  const form = site ? (isPage ? "page" : "card") : line ? "link" : undefined;
  function become(name: (typeof forms)[number]) {
    if (name === form) return;
    if (line) void note.embeds.make(line, name === "page" ? "frame" : "card", true);
    else if (name === "page") void note.embeds.showPage(pos);
    else if (name === "card") apply(editor, set(pos, { view: "card" }));
    else apply(editor, unmake(pos, embed!.href, embed!.title === embed!.host ? embed!.href : embed!.title));
  }
  const attribute = (key: string, value: string | null) => act(() => apply(editor, (_, tr) => !!tr.setNodeAttribute(pos, key, value)));
  const kinds: Kind[] = ["text", "heading1", "heading2", "heading3", "bullets", "numbers", "checklist", "toggle", "quote", "callout", "code"];

  const stops = (panel: Element | null | undefined) => [...(panel?.querySelectorAll<HTMLElement>('[role^="menuitem"]') ?? [])];
  async function open(name: typeof sub) {
    sub = name;
    await Promise.resolve();
    requestAnimationFrame(() => stops(panels.querySelector("[data-sub]"))[0]?.focus());
  }
  function leave() {
    const from = sub;
    sub = undefined;
    panels.querySelector<HTMLElement>(`[data-opens="${from}"] button`)?.focus();
  }
  function onkeydown(event: KeyboardEvent) {
    const panel = (event.target as Element).closest("[data-panel]");
    const all = stops(panel);
    const here = all.indexOf(document.activeElement as HTMLElement);
    const isSub = panel?.hasAttribute("data-sub");
    const opens = (document.activeElement?.closest("[data-opens]") as HTMLElement | null)?.dataset.opens as typeof sub;
    let to = -1;
    if (event.key === "ArrowDown") to = (here + 1) % all.length;
    else if (event.key === "ArrowUp") to = (here - 1 + all.length) % all.length;
    else if (event.key === "Home") to = 0;
    else if (event.key === "End") to = all.length - 1;
    else if (event.key === "ArrowRight" && opens) void open(opens);
    else if (event.key === "ArrowRight" && sub === "colour" && isSub) to = (here + 1) % all.length;
    else if (event.key === "ArrowLeft" && isSub) leave();
    else if (event.key === "Escape" && isSub) leave();
    // The browser would give the focus back to the handle; it belongs in the text.
    else if (event.key === "Tab" || event.key === "Escape") close();
    else if (event.key.length === 1 && event.key !== " " && !event.ctrlKey && !event.altKey && !event.metaKey) {
      const starts = (item: HTMLElement) => item.textContent.trim().toLowerCase().startsWith(event.key.toLowerCase());
      to = all.findIndex((item, index) => index > here && starts(item));
      if (to < 0) to = all.findIndex(starts);
    } else return;
    event.preventDefault();
    event.stopPropagation();
    all[to]?.focus();
  }
</script>

{#snippet row(icon: IconName, key: string, run: () => unknown, more: { keys?: string; danger?: boolean; reason?: string } = {})}
  <MenuItem {icon} {...more} reason={more.reason && t(more.reason)} lang={langOf(key)} onpick={() => act(run)}>{t(key)}</MenuItem>
{/snippet}
{#snippet into(icon: IconName, key: string, name: NonNullable<typeof sub>)}
  <!-- svelte-ignore a11y_no_static_element_interactions (the row inside has the keys) -->
  <div data-opens={name} onpointerenter={() => (sub = name)}><MenuItem {icon} opens={sub === name} lang={langOf(key)} onpick={() => open(name)}>{t(key)}</MenuItem></div>
{/snippet}

<At box={ask.box} label={t("editor.menu")} role="group" bare end={!ask.isStart} beside={!!ask.word} onclose={() => note.ask === ask && (note.ask = undefined)} {onkeydown}>
  <div class="both" bind:this={panels}>
    <div class="panel" role="menu" aria-label={t("editor.menu")} data-panel>
      {#if ask.word}<SpellRows {note} word={ask.word} {act} /><hr />{/if}
      {#if site}
        {#if embed}
          {@render row("out", "editor.embed.browser", () => openAddress(embed.href))}
          {@render row("link", "editor.embed.address.copy", () => navigator.clipboard.writeText(embed.href).catch(() => {}))}
          {@render row("refresh", "editor.embed.refresh", () => note.embeds.refresh(pos), { reason: embed.isLocal ? "editor.embed.local" : undefined })}
          <hr />
          {#if isPage}
            {@render row("minimise", "editor.embed.smaller", () => resize(-HEIGHT.step), { keys: "−80 px" })}
            {@render row("plus", "editor.embed.larger", () => resize(HEIGHT.step), { keys: "+80 px" })}
            {@render row("height", "editor.embed.auto", () => apply(editor, set(pos, { height: null })))}
          {:else}
            {@render row("window", "editor.embed.asPage", () => become("page"), { reason: embed.isLocal ? "editor.embed.local" : undefined })}
          {/if}
          <hr />
          {@render into("turnInto", "editor.menu.turnInto", "kind")}
        {:else}
          {@render row("link", "editor.embed.copy", () => navigator.clipboard.writeText(String(site.attrs.url ?? "")).catch(() => {}))}
        {/if}
        {@render row("copy", "editor.menu.duplicate", () => apply(editor, copy(pos)))}
        {@render row("moveOn", "editor.menu.page", () => {}, { reason: "editor.soon" })}
        <hr />
        {@render row("trash", "editor.menu.delete", () => apply(editor, take(pos)), { danger: true })}
      {:else}
      {#if isText}{@render into("turnInto", "editor.menu.turnInto", "kind")}{/if}
      {#if inner}{@render into(inner === "callout" ? "callout" : "code", `editor.menu.${inner}`, inner)}{/if}
      {#if !unit.node.isAtom}{@render into("colour", "editor.menu.colour", "colour")}<hr />{/if}
      {@render row("tasks", "editor.homework", () => note.homework(), { keys: KEYS.homework })}
      {@render row("flashcards", "editor.menu.flashcard", () => {}, { reason: "editor.soon" })}
      <hr />
      {#if isInTable}
        {@render row("merge", "editor.table.merge", () => apply(editor, mergeCells), { reason: whyNotMerge(editor.state) })}
        {@render row("split", "editor.table.split", () => apply(editor, splitCells), { reason: whyNotSplit(editor.state) })}
        {@render row("up", "editor.table.rowAbove", () => apply(editor, insertLines("row", "before")))}
        {@render row("below", "editor.table.rowBelow", () => apply(editor, insertLines("row", "after")))}
      {:else}
        {@render row("up", "editor.menu.above", () => apply(editor, addLine("above", pos)))}
        {@render row("below", "editor.menu.below", () => apply(editor, addLine("below", pos)))}
      {/if}
      <hr />
      {@render row("up", "editor.menu.up", () => apply(editor, move(-1)), { keys: KEYS.up })}
      {@render row("below", "editor.menu.down", () => apply(editor, move(1)), { keys: KEYS.down })}
      {@render row("link", "editor.menu.link", () => {}, { reason: "editor.soon" })}
      {@render row("copy", "editor.menu.duplicate", () => apply(editor, duplicate(pos)))}
      {@render row("moveOn", "editor.menu.page", () => {}, { reason: "editor.soon" })}
      <hr />
      {@render row("trash", "editor.menu.delete", erase, { danger: true })}
      {/if}
    </div>
    {#if sub}
      <div class="panel side" role="menu" aria-label={t(sub === "kind" ? "editor.menu.turnInto" : `editor.menu.${sub}`)} data-panel data-sub>
        {#if sub === "kind"}
          {#if form}
            {#each forms as name (name)}<MenuItem icon={name === "page" ? "window" : name === "card" ? "linkCard" : "link"} checked={name === form} lang={langOf(`editor.embed.as.${name}`)} onpick={() => act(() => become(name))}>{t(`editor.embed.as.${name}`)}</MenuItem>{/each}
            {#if !site}<hr />{/if}
          {/if}
          {#if !site}{#each kinds as name (name)}<MenuItem icon={name} checked={name === kind} lang={langOf(`editor.kind.${name}`)} onpick={() => act(() => turnInto(editor, name))}>{t(`editor.kind.${name}`)}</MenuItem>{/each}{/if}
        {:else if sub === "colour"}
          <Colours onpick={(mark, color) => act(() => apply(editor, paint(mark, color, pos)))} />
        {:else if sub === "callout"}
          {#each CALLOUTS as name (name)}<MenuItem checked={name === unit.node.attrs.kind} lang={langOf(`editor.callout.${name}`)} onpick={() => attribute("kind", name)}>{t(`editor.callout.${name}`)}</MenuItem>{/each}
        {:else}
          <MenuItem checked={!unit.node.attrs.language} lang={langOf("editor.language.none")} onpick={() => attribute("language", null)}>{t("editor.language.none")}</MenuItem>
          {#each LANGUAGES as [name, label] (name)}<MenuItem checked={name === unit.node.attrs.language} onpick={() => attribute("language", name)}>{label}</MenuItem>{/each}
        {/if}
      </div>
    {/if}
  </div>
</At>

<style>
  /* The submenu stands to the left, as drawn: the menu itself hangs from the end of the block. */
  .both { display: flex; flex-direction: row-reverse; align-items: flex-start; gap: 8px; }
  .panel { width: 262px; max-height: calc(100vh - 66px); overflow: auto; scrollbar-width: none; padding: 8px; background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--pop); }
  .side { width: 196px; }
  hr { border: 0; border-top: 1px solid var(--line); margin: 7px 10px; }
  @media (max-width: 520px) { .both { flex-direction: column; } }
</style>
