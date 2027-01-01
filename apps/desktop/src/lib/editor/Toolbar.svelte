<script lang="ts">
  import { langOf, t } from "../i18n/index.svelte";
  import { because } from "../ui/because";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { IconName } from "../ui/icons";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import { apply, kindOf, paint, run, toggleKind, turnInto, whyNot, type Group, type Kind } from "./actions.ts";
  import Colours from "./Colours.svelte";
  import { items, whyNotHere, type Item } from "./insert.ts";
  import type { Note } from "./note.svelte.ts";
  import { KEYS } from "./shortcuts.ts";
  import { placeOf } from "./table/grid.ts";

  /** DESIGN_SYSTEM §8.13. When it is narrow, Insert and then Lists go into "More"; nothing scrolls sideways. */
  let { note, locked }: { note: Note; /** Text key: why nothing can be changed. */ locked?: string } = $props();
  let width = $state(1_000);
  const room = $derived({ history: width >= 660, insert: width >= 560, lists: width >= 460 });

  const kind = $derived(note.read(({ state }) => kindOf(state)));
  const kinds: Kind[] = ["text", "heading1", "heading2", "heading3", "quote", "code"];
  const why = (group: Group) => {
    const reason = locked ?? note.read(({ state }) => whyNot(state, group));
    return reason && t(reason);
  };
  const whyItem = (item: Item) => {
    const reason = locked ?? note.read(({ state }) => whyNotHere(item, state, !!note.store.attach));
    return reason && t(reason);
  };
  type Mark = "bold" | "italic" | "underline" | "strike" | "code" | "superscript" | "subscript" | "highlight";
  const isOn = (name: Mark | "link") => note.read((editor) => editor.isActive(name)) ?? false;
  const mark = (name: Mark) => note.editor && run(note.editor, (chain) => chain.toggleMark(name));
  const clearAll = () => note.editor && run(note.editor, (chain) => ["bold", "italic", "underline", "strike", "code", "superscript", "subscript", "highlight", "textStyle"].reduce((all, name) => all.unsetMark(name), chain));
  const align = (value: string) => note.editor && run(note.editor, (chain) => (value === "left" ? chain.unsetTextAlign() : chain.setTextAlign(value)));
  const alignment = $derived(note.read((editor) => ["center", "right"].find((value) => editor.isActive({ textAlign: value })) ?? "left"));
  const shift = (isIn: boolean) => note.editor && run(note.editor, (chain) => { const item = note.editor!.isActive("taskItem") ? "taskItem" : "listItem"; return isIn ? chain.sinkListItem(item) : chain.liftListItem(item); });
  const canShift = (isIn: boolean) => note.read((editor) => ["taskItem", "listItem"].some((item) => (isIn ? editor.can().sinkListItem(item) : editor.can().liftListItem(item))));
  function colour(which: "textStyle" | "highlight", color?: string) {
    const { editor } = note;
    if (!editor) return;
    // Nothing selected: for what is typed next.
    if (editor.state.selection.empty) run(editor, (chain) => (color ? chain.setMark(which, { color }) : chain.unsetMark(which)));
    else apply(editor, paint(which, color));
  }

  /** In a table the table button opens the menu of the cells: there are merging, splitting, rows, columns and colours. */
  const inTable = $derived(!locked && (note.read(({ state }) => !!placeOf(state)) ?? false));
  const cells = (event: MouseEvent) => {
    const { left, right, top, bottom } = (event.currentTarget as HTMLElement).getBoundingClientRect();
    note.ask = { kind: "table", axis: "cells", lines: { from: 0, to: 0 }, box: { left, right, top, bottom } };
  };

  /** One tab stop; the arrows move inside, Escape goes back to the text. */
  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLElement }) {
    if ((event.target as Element).closest("[popover]")) return;
    const all = [...event.currentTarget.querySelectorAll<HTMLElement>("button")].filter((button) => !button.closest("[popover]") && button.checkVisibility());
    const here = all.indexOf(document.activeElement as HTMLElement);
    const to = { ArrowRight: here + 1, ArrowLeft: here - 1, Home: 0, End: all.length - 1 }[event.key];
    if (event.key === "Escape") note.editor?.commands.focus(undefined, { scrollIntoView: false });
    else if (to === undefined) return;
    else all[(to + all.length) % all.length].focus();
    event.preventDefault();
  }
  const oneStop = (bar: HTMLElement) => {
    const set = (on?: Element | null) => {
      const all = [...bar.querySelectorAll<HTMLElement>("button")].filter((button) => !button.closest("[popover]"));
      const chosen = all.find((button) => button === on) ?? all.find((button) => button.tabIndex === 0) ?? all[0];
      for (const button of all) button.tabIndex = button === chosen ? 0 : -1;
    };
    const observer = new MutationObserver(() => set());
    observer.observe(bar, { childList: true, subtree: true });
    const onIn = (event: FocusEvent) => !(event.target as Element).closest("[popover]") && set(event.target as Element);
    bar.addEventListener("focusin", onIn);
    set();
    return () => (observer.disconnect(), bar.removeEventListener("focusin", onIn));
  };
  /** A click must not take the selection away from the text. */
  const keep = (event: PointerEvent) => !(event.target as Element).closest("[popover]") && event.preventDefault();
</script>

{#snippet tool(icon: IconName, key: string, onclick: () => unknown, more: { on?: boolean; reason?: string; keys?: string } = {})}
  <Button kind="icon" {icon} label={more.keys ? `${t(key)} (${more.keys})` : t(key)} lang={langOf(key)} aria-pressed={more.on} reason={more.reason} {onclick} />
{/snippet}
{#snippet letter(name: "bold" | "italic" | "underline", sign: string)}
  <Button kind="icon" label="{t(`editor.mark.${name}`)} ({KEYS[name]})" lang={langOf(`editor.mark.${name}`)} aria-pressed={isOn(name)} reason={why("marks")} onclick={() => mark(name)}><span class={["letter", name, { on: isOn(name) }]}>{sign}</span></Button>
{/snippet}
{#snippet choice(close: () => void, icon: IconName | undefined, key: string, run: () => unknown, more: { checked?: boolean; keys?: string; reason?: string } = {})}
  <MenuItem {icon} {...more} lang={langOf(key)} onpick={() => { close(); run(); }}>{t(key)}</MenuItem>
{/snippet}

<!-- svelte-ignore a11y_interactive_supports_focus (one of its buttons is the tab stop) -->
<div class="place" bind:clientWidth={width}>
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="bar" role="toolbar" aria-label={t("editor.toolbar")} aria-orientation="horizontal" {onkeydown} onmousedown={keep as never} {@attach oneStop}>
    {#if room.history}
      {@render tool("undo", "edit.undo", () => note.editor?.commands.undo(), { keys: KEYS.undo, reason: locked ? t(locked) : note.past.canUndo ? undefined : t("editor.why.undo") })}
      {@render tool("redo", "edit.redo", () => note.editor?.commands.redo(), { keys: KEYS.redo, reason: locked ? t(locked) : note.past.canRedo ? undefined : t("editor.why.redo") })}
      <hr />
    {/if}
    <Popover label={t("editor.style")} role="menu" width={240}>
      {#snippet trigger(attributes)}
        {const reason = $derived(why("style"))}
        <button type="button" class="style" {...attributes} popovertarget={reason ? undefined : attributes.popovertarget} data-tip={t("editor.style")} {...because(reason)}>{t(locked ? "editor.style" : kind === undefined ? "editor.style.mixed" : kind === "other" ? "editor.style" : `editor.kind.${kind}`)}<Icon name="down" size={14} /></button>
      {/snippet}
      {#snippet children(close)}{#each kinds as name (name)}{@render choice(close, name, `editor.kind.${name}`, () => note.editor && turnInto(note.editor, name), { checked: kind === name, keys: (KEYS as Record<string, string>)[name] })}{/each}{/snippet}
    </Popover>
    <hr />
    {@render letter("bold", "B")}{@render letter("italic", "I")}{@render letter("underline", "U")}
    {#if room.lists}
      <hr />
      {#each ["bullets", "numbers", "checklist"] as const as name (name)}{@render tool(name, `editor.kind.${name}`, () => note.editor && toggleKind(note.editor, name), { on: kind === name, reason: why("lists"), keys: KEYS[name] })}{/each}
    {/if}
    {#if room.insert}
      <hr />
      {#if inTable}<Button kind="icon" icon="timetable" label={t("editor.table.menu")} lang={langOf("editor.table.menu")} aria-haspopup="menu" aria-pressed={true} onclick={cells} />
      {:else}{@render tool("timetable", "editor.kind.table", () => note.insert(items.table), { reason: whyItem(items.table) })}{/if}
      {@render tool("formula", "editor.kind.formula", () => note.insert(items.formula), { reason: whyItem(items.formula) })}
      {@render tool("link", "editor.link", note.link, { on: isOn("link"), reason: why("marks"), keys: KEYS.link })}
    {/if}
    <hr />
    {const noHomework = $derived(whyItem(items.homework))}
    <button type="button" class="school" data-tip={KEYS.homework} {...because(noHomework)} lang={langOf("editor.homework")} aria-label={t("editor.homework")} onclick={() => !noHomework && note.homework()}><Icon name="tasks" /><span>{t("editor.homework")}</span></button>
    <Popover label={t("nav.moreActions")} role="menu" at="below-end" width={268}>
      {#snippet trigger(attributes)}<Button kind="icon" icon="more" label={t("nav.moreActions")} lang={langOf("nav.moreActions")} {...attributes} />{/snippet}
      {#snippet children(close)}
        {const marks = $derived(why("marks"))}
        {#if !room.history}
          {@render choice(close, "undo", "edit.undo", () => note.editor?.commands.undo(), { keys: KEYS.undo, reason: locked ? t(locked) : note.past.canUndo ? undefined : t("editor.why.undo") })}
          {@render choice(close, "redo", "edit.redo", () => note.editor?.commands.redo(), { keys: KEYS.redo, reason: locked ? t(locked) : note.past.canRedo ? undefined : t("editor.why.redo") })}
          <hr class="line" />
        {/if}
        {#each ["strike", "code", "superscript", "subscript"] as const as name (name)}{@render choice(close, undefined, `editor.mark.${name}`, () => mark(name), { checked: isOn(name), reason: marks, keys: { strike: KEYS.strike, code: KEYS.inlineCode, superscript: undefined, subscript: undefined }[name] })}{/each}
        {@render choice(close, undefined, "editor.mark.clear", clearAll, { reason: marks })}
        {#if !marks}<Colours text={note.read((editor) => editor.getAttributes("textStyle").color)} highlight={note.read((editor) => editor.getAttributes("highlight").color)} onpick={(which, color) => { close(); colour(which, color); }} />{/if}
        <hr class="line" />
        {#if !room.lists}{#each ["bullets", "numbers", "checklist"] as const as name (name)}{@render choice(close, name, `editor.kind.${name}`, () => note.editor && toggleKind(note.editor, name), { checked: kind === name, reason: why("lists") })}{/each}{/if}
        {@render choice(close, undefined, "editor.indent", () => shift(true), { reason: why("lists") ?? (canShift(true) ? undefined : t("editor.why.list")) })}
        {@render choice(close, undefined, "editor.outdent", () => shift(false), { reason: why("lists") ?? (canShift(false) ? undefined : t("editor.why.list")) })}
        <hr class="line" />
        {#each ["left", "center", "right"] as value (value)}{@render choice(close, undefined, `editor.align.${value}`, () => align(value), { checked: alignment === value, reason: why("align") })}{/each}
        <hr class="line" />
        {#if !room.insert}
          {@render choice(close, "timetable", "editor.kind.table", () => note.insert(items.table), { reason: whyItem(items.table) })}
          {@render choice(close, "formula", "editor.kind.formula", () => note.insert(items.formula), { reason: whyItem(items.formula) })}
          {@render choice(close, "link", "editor.link", note.link, { reason: marks })}
        {/if}
        {#each [items.image, items.file, items.callout, items.divider] as item (item.id)}{@render choice(close, item.icon, `editor.kind.${item.id}`, () => note.insert(item), { reason: whyItem(item) })}{/each}
      {/snippet}
    </Popover>
  </div>
</div>

<style>
  .place { position: sticky; top: 0; z-index: 5; display: flex; justify-content: center; padding: 10px 10px 0; pointer-events: none; }
  .bar { pointer-events: auto; display: flex; align-items: center; gap: 1px; height: 40px; padding: 0 6px; border-radius: 14px; background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); box-shadow: 0 0 0 1px var(--line), var(--panel); }
  hr { border: 0; width: 1px; height: 18px; background: var(--line2); margin: 0 5px; }
  .line { width: auto; height: 1px; margin: 7px 10px; background: var(--line); }
  .style, .school { display: inline-flex; align-items: center; gap: 7px; height: 30px; padding: 0 10px; border-radius: 9px; font-weight: 500; white-space: nowrap; }
  .style:hover, .style[aria-expanded="true"], .school:hover { background: var(--hover); }
  .school { color: var(--ink); }
  [aria-disabled="true"] { color: var(--pencil); opacity: 0.6; }
  .letter { font-size: 15px; line-height: 1; color: var(--text); }
  .letter.on { color: inherit; }
  .bold { font-weight: 700; }
  .italic { font-style: italic; font-family: Georgia, serif; }
  .underline { text-decoration: underline; }
  @media (max-width: 599px) { .school span { display: none; } .bar { padding: 0 3px; } hr { margin: 0 2px; } }
</style>
