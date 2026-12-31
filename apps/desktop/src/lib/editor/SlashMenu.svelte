<script module lang="ts">
  import type { SuggestionProps } from "@tiptap/suggestion";
  import type { Item } from "./insert.ts";
  /** What the suggestion plugin says: the text after "/" and how to choose. */
  export type Slash = Pick<SuggestionProps<Item, Item>, "query" | "command" | "clientRect">;
</script>

<script lang="ts">
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import At from "./At.svelte";
  import { matching, slashGroups, whyNotHere } from "./insert.ts";
  import type { Note } from "./note.svelte.ts";

  /** The focus stays in the text: the editor passes the keys on, and names the chosen row to screen readers. */
  let { note, slash, onclose }: { note: Note; slash: Slash; onclose: () => void } = $props();
  const uid = $props.id();
  const nameOf = (item: Item) => t(`editor.kind.${item.id}`);
  const groups = $derived(slash.query ? [{ key: "", items: matching(slash.query, nameOf) }] : slashGroups);
  const all = $derived(groups.flatMap((group) => group.items));
  let at = $state(0);
  const chosen = $derived(all[Math.min(at, all.length - 1)] as Item | undefined);
  $effect(() => {
    void slash.query;
    at = 0;
  });
  const box = $derived.by(() => {
    void slash.query;
    const rect = slash.clientRect?.();
    return rect ? { left: rect.left, right: rect.right, top: rect.top, bottom: rect.bottom } : note.box();
  });
  const why = (item: Item) => note.read((editor) => whyNotHere(item, editor.state, !!note.store.attach));
  const line = $derived(note.read(({ state }) => state.selection.$from.parent.textContent.replace(/\/[^/]*$/, "").trim()));

  function choose(item: Item) {
    if (!why(item)) slash.command(item);
  }
  /** Whether the key was for the menu. */
  export function press(key: string): boolean {
    if (key === "Escape") return (onclose(), true);
    if (!all.length) return false;
    if (key === "ArrowDown") at = (at + 1) % all.length;
    else if (key === "ArrowUp") at = (at - 1 + all.length) % all.length;
    else if (key === "Enter" || key === "Tab") choose(chosen!);
    else return false;
    return true;
  }
  $effect(() => {
    const dom = note.editor?.view.dom;
    if (!dom) return;
    dom.setAttribute("aria-controls", `${uid}-list`);
    if (chosen) dom.setAttribute("aria-activedescendant", `${uid}-${chosen.id}`);
    else dom.removeAttribute("aria-activedescendant");
    document.getElementById(`${uid}-${chosen?.id}`)?.scrollIntoView({ block: "nearest" });
    return () => {
      dom.removeAttribute("aria-controls");
      dom.removeAttribute("aria-activedescendant");
    };
  });
</script>

<At {box} label={t("editor.slash")} role="group" passive bare {onclose}>
  <div class="both">
    <div class="panel">
      <div class="rows" role="listbox" id="{uid}-list" aria-label={t("editor.slash")}>
        {#each groups as group (group.key)}
          {#if group.key}<h3 lang={langOf(group.key)}>{t(group.key)}</h3>{/if}
          {#each group.items as item (item.id)}
            {const reason = $derived(why(item))}
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus (the keys come through the editor) -->
            <div role="option" id="{uid}-{item.id}" class={["row", { on: item === chosen }]} aria-selected={item === chosen} aria-disabled={reason ? true : undefined} onpointermove={() => (at = all.indexOf(item))} onpointerdown={(event) => event.preventDefault()} onclick={() => choose(item)}>
              <span class="sign"><Icon name={item.icon} size={18} /></span>
              <span class="grow"><b lang={langOf(`editor.kind.${item.id}`)}>{nameOf(item)}</b><small lang={langOf(reason ?? `editor.hint.${item.id}`)}>{t(reason ?? `editor.hint.${item.id}`)}</small></span>
              <span class="command">/{item.commands[0]}</span>
            </div>
          {/each}
        {:else}{/each}
        {#if !all.length}<p lang={langOf("editor.slash.none")}>{t("editor.slash.none", slash.query)}</p>{/if}
      </div>
      <div class="foot" aria-hidden="true">{#each ["move", "insert", "close"] as name (name)}<span lang={langOf(`editor.slash.${name}`)}>{t(`editor.slash.${name}`)}</span>{/each}</div>
    </div>
    {#if chosen?.id === "homework"}
      <div class="panel preview" aria-hidden="true">
        <div class="inside"><span class="task"><i></i><span><b>{line || t("editor.kind.homework")}</b><small>{t("today.header.nextLesson")}</small></span></span></div>
        <p lang={langOf("editor.preview.homework")}>{t("editor.preview.homework")}</p>
      </div>
    {/if}
  </div>
</At>

<style>
  .both { display: flex; align-items: flex-start; gap: 8px; }
  .panel { padding: 8px; background: var(--float); backdrop-filter: var(--blur); border: 1px solid var(--glint); border-radius: 20px; box-shadow: 0 0 0 1px var(--line), var(--pop); }
  .panel:first-child { width: min(344px, calc(100vw - 16px)); }
  .rows { max-height: min(340px, calc(100vh - 130px)); overflow: auto; scrollbar-width: none; }
  h3 { font-size: 12px; font-weight: 500; letter-spacing: 0; color: var(--pencil); padding: 6px 9px 4px; }
  .row { display: flex; align-items: center; gap: 11px; padding: 4px 9px 4px 5px; border-radius: 13px; line-height: 1.3; }
  .on { background: var(--sel); }
  .sign { width: 36px; height: 36px; border-radius: 10px; box-shadow: 0 0 0 1px var(--line2); background: var(--card); display: grid; place-items: center; flex: none; }
  b { display: block; font-weight: 500; }
  small, .command, .foot { font-size: 12px; color: var(--pencil); }
  small { display: block; }
  .on small, .on .command { color: var(--text); }
  .row[aria-disabled="true"] b, .row[aria-disabled="true"] .sign { color: var(--pencil); }
  .rows p { padding: 10px 9px; color: var(--pencil); overflow-wrap: anywhere; }
  .foot { display: flex; gap: 16px; border-top: 1px solid var(--line); margin: 6px -8px -8px; padding: 7px 17px 9px; }
  .preview { width: 204px; margin-top: 26px; padding: 10px; }
  .inside { background: var(--nested); border-radius: 12px; padding: 14px 11px; }
  .task { display: flex; align-items: center; gap: 9px; padding: 9px 10px; border-radius: 10px; font-size: 12px; background: var(--card); box-shadow: 0 0 0 1px var(--line2), var(--lift); }
  .task > span { min-width: 0; overflow-wrap: anywhere; }
  .task b { font-weight: 600; }
  .task small { font-size: 11px; }
  i { width: 14px; height: 14px; border-radius: 50%; border: 1.5px solid var(--edge); flex: none; }
  .preview p { font-size: 12px; margin: 9px 2px 1px; }
  @media (max-width: 760px) { .preview { display: none; } }
  @media (max-height: 700px) { .foot { display: none; } }
</style>
