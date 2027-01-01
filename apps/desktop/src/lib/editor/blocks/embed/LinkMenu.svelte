<script lang="ts">
  import { langOf, t } from "../../../i18n/index.svelte";
  import Icon from "../../../ui/Icon.svelte";
  import type { IconName } from "../../../ui/icons";
  import At from "../../At.svelte";
  import type { Ask, Note } from "../../note.svelte.ts";
  import { lineAt, type View } from "./change.ts";

  /** Offered under an address that was just pasted. The caret stays in the text, and typing on keeps the link. */
  let { note, ask }: { note: Note; ask: Extract<Ask, { kind: "address" }> } = $props();
  const uid = $props.id();
  const rows: { id: string; icon: IconName; view?: View }[] = [
    { id: "page", icon: "window", view: "frame" },
    { id: "card", icon: "linkCard", view: "card" },
    { id: "link", icon: "link" },
  ];
  /** None before the first ↓: until then Enter begins a new line. */
  let at = $state(-1);
  const close = () => note.ask === ask && (note.ask = undefined);
  function choose(row: (typeof rows)[number], isPointer: boolean) {
    const { line } = ask; // gone when it is closed
    close();
    if (row.view) void note.embeds.make(line, row.view, isPointer);
  }
  function press(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === "ArrowDown") at = (at + 1) % rows.length;
    else if (event.key === "ArrowUp" && at >= 0) at = (at - 1 + rows.length) % rows.length;
    else if (event.key === "Enter" && at >= 0) choose(rows[at], false);
    else if (event.key === "Escape") close();
    else return;
    event.preventDefault();
    event.stopImmediatePropagation();
  }
  // svelte-ignore state_referenced_locally (one menu for one link)
  const { editor } = note;
  $effect(() => {
    const line = note.read(({ state }) => lineAt(state));
    if (line?.text !== ask.line.text || line.blockId !== ask.line.blockId) close();
  });
  $effect(() => {
    const dom = editor?.view.dom;
    if (!dom) return;
    dom.addEventListener("keydown", press, true);
    dom.addEventListener("blur", close);
    dom.setAttribute("aria-controls", `${uid}-list`);
    return () => {
      dom.removeEventListener("keydown", press, true);
      dom.removeEventListener("blur", close);
      dom.removeAttribute("aria-controls");
      dom.removeAttribute("aria-activedescendant");
    };
  });
  $effect(() => {
    if (at >= 0) editor?.view.dom.setAttribute("aria-activedescendant", `${uid}-${rows[at].id}`);
  });
</script>

<At box={ask.box} label={t("editor.embed.offer")} role="group" passive onclose={close}>
  <div class="rows" role="listbox" id="{uid}-list" aria-label={t("editor.embed.offer")}>
    {#each rows as row, index (row.id)}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus (the keys come through the editor) -->
      <div role="option" id="{uid}-{row.id}" class={["row", { on: index === at }]} aria-selected={index === at} onpointermove={() => (at = index)} onpointerdown={(event) => event.preventDefault()} onclick={() => choose(row, true)}>
        <span class="sign"><Icon name={row.icon} size={18} /></span>
        <span class="grow"><b lang={langOf(`editor.embed.as.${row.id}`)}>{t(`editor.embed.as.${row.id}`)}</b><small lang={langOf(`editor.embed.as.${row.id}.text`)}>{t(`editor.embed.as.${row.id}.text`)}</small></span>
        {#if !row.view}<Icon name="check" />{/if}
      </div>
    {/each}
  </div>
  <div class="foot" aria-hidden="true">{#each ["choose", "keep"] as name (name)}<span lang={langOf(`editor.embed.${name}`)}>{t(`editor.embed.${name}`)}</span>{/each}</div>
</At>

<style>
  .rows { width: min(282px, calc(100vw - 34px)); }
  .row { display: flex; align-items: center; gap: 11px; padding: 4px 9px 4px 5px; border-radius: 13px; line-height: 1.3; }
  .row > :global(svg) { color: var(--pencil); }
  .on { background: var(--sel); }
  .sign { width: 36px; height: 36px; border-radius: 10px; box-shadow: 0 0 0 1px var(--line2); background: var(--card); display: grid; place-items: center; flex: none; }
  b { display: block; font-weight: 500; }
  small { display: block; font-size: 12px; color: var(--pencil); }
  .on small { color: var(--text); }
  .foot { display: flex; gap: 16px; border-top: 1px solid var(--line); margin: 6px -8px -8px; padding: 7px 17px 9px; font-size: 12px; color: var(--pencil); }
</style>
