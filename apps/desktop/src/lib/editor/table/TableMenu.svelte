<script lang="ts">
  import { langOf, t } from "../../i18n/index.svelte";
  import type { IconName } from "../../ui/icons";
  import MenuItem from "../../ui/MenuItem.svelte";
  import { apply } from "../actions.ts";
  import At from "../At.svelte";
  import type { Ask, Note } from "../note.svelte.ts";
  import SpellRows from "../SpellRows.svelte";
  import { PALETTE } from "../schema.ts";
  import { placed } from "./columns.ts";
  import { columnWidths } from "./extension.ts";
  import { clearCells, deleteLines, duplicateLines, insertLines, isCrossed, isHeaderOn, mergeCells, paintCells, placeOf, removeTable, selectLines, setWidths, splitCells, toggleHeader, whyNotMerge, whyNotSplit, type Axis } from "./grid.ts";

  /** The commands of a row, of a column, or of the selected cells (DESIGN_SYSTEM §8.11). `onresize`: the edge of this column takes the keys. `onblock`: the menu of the table as a block. */
  let { note, ask, onresize, onblock }: { note: Note; ask: Extract<Ask, { kind: "table" }>; onresize: (column: number) => void; onblock: (pos: number) => void } = $props();
  // svelte-ignore state_referenced_locally (it closes when either changes)
  const { editor, axis, lines } = { editor: note.editor!, axis: ask.axis, lines: ask.lines };
  const place = placeOf(editor.state)!;
  const { rect, table, start } = place;
  const rows = axis === "row" ? lines : { from: rect.top, to: rect.bottom };
  const columns = axis === "column" ? lines : { from: rect.left, to: rect.right };
  /** What colour, and clearing, are about. */
  const area = axis === "row" ? { top: rows.from, bottom: rows.to, left: 0, right: Infinity } : axis === "column" ? { left: columns.from, right: columns.to, top: 0, bottom: Infinity } : rect;
  const cells = placed(table);
  const isHeader = { row: isHeaderOn(table, "row"), column: isHeaderOn(table, "column") };
  const bounds = { ...area, bottom: Math.min(area.bottom, table.childCount), right: Math.min(area.right, Math.max(...cells.map(({ right }) => right))) };
  const all = { top: 0, left: 0, bottom: table.childCount, right: Math.max(...cells.map(({ right }) => right)) };
  /** What can be coloured from here, each in one step. */
  const paints = [
    ...(axis === "cells" ? [{ key: "cellColour", area: bounds }] : []),
    ...(axis === "column" ? [] : [{ key: "rowColour", area: { ...all, top: rows.from, bottom: rows.to } }]),
    ...(axis === "row" ? [] : [{ key: "columnColour", area: { ...all, left: columns.from, right: columns.to } }]),
    ...(isHeader.row ? [{ key: "headerColour", area: { ...all, bottom: 1 } }] : []),
    { key: "tableColour", area: all },
  ];
  const isPainted = (area: typeof all, colour: string | null) => cells.every((cell) => cell.top >= area.bottom || cell.bottom <= area.top || cell.left >= area.right || cell.right <= area.left || (cell.cell.attrs.background ?? null) === colour);
  const [whyMerge, whySplit] = [whyNotMerge(editor.state), whyNotSplit(editor.state)];
  let sub = $state<"colour" | Axis>();
  let panels: HTMLElement;

  const leave = () => {
    note.ask = undefined;
    editor.commands.focus(undefined, { scrollIntoView: false });
  };
  const act = (run: () => unknown) => {
    leave();
    run();
  };
  const does = (change: Parameters<typeof apply>[1]) => () => apply(editor, change);
  /** Those that are selected, or all when it is only one. */
  function even() {
    const widths = columnWidths(editor.view, start - 1);
    const [from, to] = columns.to - columns.from > 1 ? [columns.from, columns.to] : [0, widths.length];
    const each = Math.floor(widths.slice(from, to).reduce((sum, width) => sum + width, 0) / (to - from));
    apply(editor, setWidths(widths.map((width, index) => (index >= from && index < to ? each : width))));
  }

  const stops = (panel: Element | null | undefined) => [...(panel?.querySelectorAll<HTMLElement>('[role^="menuitem"]') ?? [])];
  async function open(name: typeof sub) {
    sub = name;
    await Promise.resolve();
    requestAnimationFrame(() => stops(panels.querySelector("[data-sub]"))[0]?.focus());
  }
  function back() {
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
    else if ((event.key === "ArrowLeft" || event.key === "Escape") && isSub) back();
    else if (event.key === "Tab" || event.key === "Escape") leave();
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

{#snippet row(icon: IconName, key: string, run: () => unknown, more: { danger?: boolean; reason?: string; switched?: boolean } = {})}
  <MenuItem {icon} {...more} reason={more.reason && t(more.reason)} lang={langOf(key)} onpick={() => act(run)}>{t(key)}</MenuItem>
{/snippet}
{#snippet into(icon: IconName, key: string, name: NonNullable<typeof sub>)}
  <!-- svelte-ignore a11y_no_static_element_interactions (the row inside has the keys) -->
  <div data-opens={name} onpointerenter={() => (sub = name)}><MenuItem {icon} opens={sub === name} lang={langOf(key)} onpick={() => open(name)}>{t(key)}</MenuItem></div>
{/snippet}
{#snippet merging()}
  {@render row("merge", "editor.table.merge", does(mergeCells), { reason: whyMerge })}
  {@render row("split", "editor.table.split", does(splitCells), { reason: whySplit })}
{/snippet}
{#snippet rowCommands(isSub: boolean)}
  {@render row("timetable", "editor.table.headerRow", does(toggleHeader("row")), { switched: isHeader.row })}
  {#if !isSub}{@render into("colour", "editor.table.rowColour", "colour")}{/if}
  <hr />
  {@render row("up", "editor.table.rowAbove", does(insertLines("row", "before", rows)))}
  {@render row("below", "editor.table.rowBelow", does(insertLines("row", "after", rows)))}
  {@render row("copy", "editor.table.duplicateRow", does(duplicateLines("row", rows)), { reason: isCrossed(table, "row", rows) ? "editor.table.why.crossed" : undefined })}
  <hr />
  {#if isSub}{@render row("select", "editor.table.selectRow", does(selectLines("row", rows)))}{:else}{@render row("close", "editor.table.clear", does(clearCells(bounds)))}{/if}
  {@render row("trash", "editor.table.deleteRow", does(deleteLines("row", rows)), { danger: true })}
{/snippet}
{#snippet columnCommands(isSub: boolean)}
  {@render row("timetable", "editor.table.headerColumn", does(toggleHeader("column")), { switched: isHeader.column })}
  {#if !isSub}{@render into("colour", "editor.table.columnColour", "colour")}{/if}
  <hr />
  {@render row("columnBefore", "editor.table.columnLeft", does(insertLines("column", "before", columns)))}
  {@render row("columnAfter", "editor.table.columnRight", does(insertLines("column", "after", columns)))}
  {@render row("copy", "editor.table.duplicateColumn", does(duplicateLines("column", columns)), { reason: isCrossed(table, "column", columns) ? "editor.table.why.crossed" : undefined })}
  <hr />
  {@render row("width", "editor.table.width", () => onresize(columns.to - 1))}
  {@render row("columns", "editor.table.equal", even)}
  <hr />
  {#if isSub}{@render row("select", "editor.table.selectColumn", does(selectLines("column", columns)))}{:else}{@render row("close", "editor.table.clear", does(clearCells(bounds)))}{/if}
  {@render row("trash", "editor.table.deleteColumn", does(deleteLines("column", columns)), { danger: true })}
{/snippet}

<At box={ask.box} label={t("editor.table.menu")} role="group" bare beside={!!ask.word} onclose={() => note.ask === ask && (note.ask = undefined)} {onkeydown}>
  <div class="both" bind:this={panels}>
    <div class="panel" role="menu" aria-label={t("editor.table.menu")} data-panel>
      {#if ask.word}<SpellRows {note} word={ask.word} {act} /><hr />{/if}
      {#if axis === "row"}{@render rowCommands(false)}<hr />{@render merging()}
      {:else if axis === "column"}{@render columnCommands(false)}<hr />{@render merging()}
      {:else}
        {@render merging()}
        {@render into("colour", "editor.table.cellColour", "colour")}
        {@render row("close", "editor.table.clear", does(clearCells()))}
        <hr />
        {@render into("rows", "editor.table.rowMenu", "row")}
        {@render into("columns", "editor.table.columnMenu", "column")}
        {@render row("select", "editor.table.selectTable", does(selectLines()))}
        <hr />
        <MenuItem icon="handle" lang={langOf("editor.table.block")} onpick={() => { note.ask = undefined; onblock(start - 1); }}>{t("editor.table.block")}</MenuItem>
        {@render row("trash", "editor.table.delete", does(removeTable), { danger: true })}
      {/if}
    </div>
    {#if sub}
      <div class="panel side" role="menu" aria-label={t(sub === "colour" ? "editor.table.cellColour" : `editor.table.${sub}Menu`)} data-panel data-sub>
        {#if sub === "row"}{@render rowCommands(true)}
        {:else if sub === "column"}{@render columnCommands(true)}
        {:else}
          {#each paints as { key, area } (key)}
            <div class="colours" role="group" aria-label={t(`editor.table.${key}`)}>
              <h3 lang={langOf(`editor.table.${key}`)}>{t(`editor.table.${key}`)}</h3>
              {#each [null, ...PALETTE] as colour (colour)}
                {const name = $derived(t(colour ? `editor.colour.${colour}` : "editor.colour.none"))}
                <button type="button" role="menuitemradio" aria-checked={isPainted(area, colour)} aria-label="{t(`editor.table.${key}`)}: {name}" data-tip={name} tabindex="-1" onclick={() => act(does(paintCells(colour, area)))}><mark data-color={colour}>A</mark></button>
              {/each}
            </div>
          {/each}
        {/if}
      </div>
    {/if}
  </div>
</At>

<style>
  .both { display: flex; align-items: flex-start; gap: 8px; }
  .panel { width: 236px; max-height: calc(100vh - 66px); overflow: auto; scrollbar-width: none; padding: 8px; background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--pop); }
  .side { width: 236px; }
  hr { border: 0; border-top: 1px solid var(--line); margin: 7px 10px; }
  .colours { display: grid; grid-template-columns: repeat(8, 1fr); gap: 2px; padding-bottom: 6px; }
  .colours h3 { grid-column: 1 / -1; font-size: 12px; font-weight: 500; letter-spacing: 0; color: var(--pencil); padding: 6px 6px 2px; }
  .colours button { height: 28px; display: grid; place-items: center; border-radius: 10px; font-weight: 600; }
  .colours button:hover, .colours button:focus-visible { background: var(--sel); }
  .colours button[aria-checked="true"] { box-shadow: 0 0 0 2px var(--ink); }
  mark { padding: 1px 6px; border-radius: 5px; }
  mark:not([data-color]) { background: none; }
  @media (max-width: 520px) { .both { flex-direction: column; } }
</style>
