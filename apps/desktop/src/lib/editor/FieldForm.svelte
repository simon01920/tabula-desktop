<script lang="ts">
  import { tick } from "svelte";
  import katex from "katex";
  import "katex/contrib/mhchem";
  import { getLocale, langOf, t } from "../i18n/index.svelte";
  import { remember, remembered } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import { apply, place, run } from "./actions.ts";
  import At from "./At.svelte";
  import { around, type Edit, groups, insertPiece, insertSymbol, nextStop, type Piece, structures } from "./formula-input.ts";
  import type { Ask, Note } from "./note.svelte.ts";
  import { openAddress } from "./open.ts";
  import { safeLink } from "./paste.ts";
  import { LONGEST, mathOptions } from "./schema.ts";
  import VisualField from "./VisualField.svelte";

  /** The address of a link, or a formula. Enter saves, Escape leaves everything as it was. */
  let { note, ask }: { note: Note; ask: Extract<Ask, { kind: "link" | "formula" }> } = $props();
  const id = $props.id();
  // svelte-ignore state_referenced_locally (one form for one question)
  const [editor, first] = [note.editor!, ask.kind === "link" ? ask.href : ask.latex];
  let value = $state(first);
  // svelte-ignore state_referenced_locally
  let isInline = $state(ask.kind === "formula" && ask.inline);
  let problem = $state("");
  /** How the formula is written. Both tabs write the same `value`; the visual one only when something is changed in it. */
  let tab = $state<"visual" | "latex">(remembered("formula") === "latex" ? "latex" : "visual");
  let visual = $state<VisualField>();
  let isUpright = $state(false);
  const language = $derived(note.page.spellLanguage);
  let isLatexOnly = $state(false);
  let current = $state<string>();

  function close() {
    note.ask = undefined;
    editor.commands.focus(undefined, { scrollIntoView: false });
  }
  function save(event: Event) {
    event.preventDefault();
    event.stopPropagation(); // Enter would add a row to a matrix
    if (note.locked) return;
    if (ask.kind === "link") {
      const text = value.trim();
      if (!text) return unlink();
      // "example.org" is meant as an address of the web.
      const href = safeLink(/^[a-z][\w+.-]*:/i.test(text) ? text : /^[^\s/@]+@[^\s/@]+$/.test(text) ? `mailto:${text}` : `https://${text}`);
      if (!href) return void (problem = text.length > LONGEST ? "editor.link.long" : "editor.link.wrong");
      close();
      run(editor, (chain) => (editor.state.selection.empty && !editor.isActive("link") ? chain.insertContent({ type: "text", text, marks: [{ type: "link", attrs: { href } }] }) : chain.extendMarkRange("link").setLink({ href })));
      return;
    }
    const latex = value.trim();
    if (!latex) return void (problem = "editor.formula.empty");
    if (latex.length > LONGEST) return void (problem = "editor.formula.long");
    const { at } = ask;
    close();
    if (at !== undefined) return void apply(editor, (_, tr) => !!tr.setNodeAttribute(at, "latex", latex));
    const node = editor.schema.nodes[isInline ? "inlineMath" : "blockMath"].create({ latex });
    apply(editor, isInline ? (_, tr) => !!tr.replaceSelectionWith(node, false) : place(node));
  }
  /** The keyboard's way to Ctrl+click. */
  function follow() {
    const href = safeLink(first);
    close();
    if (href) void openAddress(href);
  }
  function unlink() {
    close();
    run(editor, (chain) => chain.extendMarkRange("link").unsetLink());
  }
  const preview = (holder: HTMLElement) => {
    try {
      katex.render(value, holder, { ...mathOptions, displayMode: !isInline });
    } catch {
      holder.textContent = ""; // not finished, or wrong: the line under it says so
    }
  };
  const isBroken = $derived.by(() => {
    if (ask.kind !== "formula") return false;
    try {
      return !katex.renderToString(value, { ...mathOptions });
    } catch {
      return true;
    }
  });

  let field = $state<HTMLTextAreaElement>();
  let caret = $state(0);
  let group = $state<keyof typeof groups>("basic");
  /** The field's text in parts, every other one marked: the command and braces of the piece around the caret. */
  const parts = $derived.by(() => {
    const cuts = [0, ...around(value, caret).flat(), value.length];
    return cuts.slice(1).map((end, i) => value.slice(cuts[i], end));
  });
  /** A last line of its own, so the field has room when the text ends in one. */
  const end = "\n\u200b";
  /** Writes as typing would, so that Ctrl+Z in the field takes a button's piece back. */
  function write(change: (edit: Edit) => Edit) {
    if (!field) return;
    const before = { text: field.value, from: field.selectionStart, to: field.selectionEnd };
    const next = change(before);
    if (next.text.length > LONGEST) return void (problem = "editor.formula.long");
    field.focus();
    field.setSelectionRange(before.from, before.to);
    document.execCommand("insertText", false, next.text.slice(before.from, next.text.length - (before.text.length - before.to)));
    field.setSelectionRange(next.from, next.to);
    caret = next.from;
  }
  const addPiece = (piece: Piece & { name: string }) => {
    if (!visual) write((edit) => insertPiece(edit, piece));
    // MathLive keeps `\ce{}` as one piece that cannot be typed into, so here chemistry is a way to write letters.
    else if (piece.name === "chemistry") visual.write((isUpright = !isUpright));
    else visual.insertPiece(piece);
  };
  const addSymbol = (tex: string) => (visual ? visual.insertSymbol(tex) : write((edit) => insertSymbol(edit, tex)));
  function pick(next: typeof tab) {
    [tab, problem, isLatexOnly, isUpright] = [next, "", false, false];
    remember("formula", next);
  }
  function refuse() {
    [tab, isLatexOnly] = ["latex", true];
    void tick().then(() => field?.focus());
  }
  function onTab(event: KeyboardEvent) {
    if (event.key !== "Tab" || event.ctrlKey || event.altKey || event.metaKey || !field) return;
    const stop = nextStop(value, field.selectionStart, event.shiftKey);
    if (stop === undefined) return;
    event.preventDefault();
    field.setSelectionRange(stop, stop);
  }
  /** One Tab stop for a row of buttons; the arrows, Home and End move inside. */
  const roving = (bar: HTMLElement) => {
    const all = [...bar.querySelectorAll("button")];
    const only = (on: EventTarget | null) => all.forEach((button) => (button.tabIndex = button === on ? 0 : -1));
    only(all[0]);
    bar.addEventListener("focusin", (event) => only(event.target));
    bar.onkeydown = (event) => {
      const here = all.indexOf(document.activeElement as HTMLButtonElement);
      const to = { ArrowRight: here + 1, ArrowLeft: here - 1, Home: 0, End: all.length - 1 }[event.key];
      if (to === undefined) return;
      event.preventDefault();
      all[(to + all.length) % all.length].focus();
    };
  };
  /** A click on a button must not take the caret out of the field. */
  const keep = (event: Event) => event.preventDefault();
  const icon = (tex: string) => (holder: HTMLElement) => katex.render(tex, holder, { ...mathOptions, output: "html" });
  // svelte-ignore state_referenced_locally
  const done = ask.kind === "formula" && ask.at === undefined ? "editor.tab.insert" : "edit.save";
  const label = $derived(ask.kind === "link" ? "editor.link.address" : "editor.formula.source");
</script>

<svelte:document onselectionchange={() => field && (caret = field.selectionStart)} />

<At box={ask.box} label={t(ask.kind === "link" ? "editor.link" : "editor.kind.formula")} onclose={() => note.ask === ask && (note.ask = undefined)}>
  <!-- Enter saves from the field, Shift+Enter is a new line. -->
  <form data-draft={value.trim() !== first ? "" : undefined} onsubmit={save} onkeydowncapture={(event) => event.key === "Enter" && !event.shiftKey && !event.isComposing && !(event.target as Element).closest("button") && save(event)} class={{ formula: ask.kind === "formula" }}>
    {#if ask.kind === "link"}
      <label for={id} lang={langOf(label)}>{t(label)}</label>
      <input {id} data-first bind:value autocomplete="off" spellcheck="false" placeholder="https://" aria-invalid={problem ? true : undefined} aria-describedby={problem ? `${id}-problem` : undefined} oninput={() => (problem = "")} />
    {:else}
      <div class="top">
        <b class="head" lang={langOf("editor.kind.formula")}>{t("editor.kind.formula")}</b>
        <Segmented tabs panel="{id}-panel" label={t("editor.formula.view")} value={tab} onpick={pick} options={[{ value: "visual", text: t("editor.formula.visual"), lang: langOf("editor.formula.visual") }, { value: "latex", text: "LaTeX" }]} />
      </div>
      <div class="tools" role="toolbar" aria-label={t("editor.formula.structures")} lang={langOf("editor.formula.structures")} {@attach roving}>
        {#each structures as piece (piece.name)}
          {const key = $derived(`editor.formula.${piece.name}`)}
          <button type="button" class={{ on: tab === "visual" && current === piece.name }} aria-label={t(key)} title={t(key)} lang={langOf(key)} onpointerdown={keep} aria-pressed={tab === "visual" && piece.name === "chemistry" ? isUpright : undefined} onclick={() => addPiece(piece)}><span aria-hidden="true" {@attach icon(piece.icon)}></span></button>
        {/each}
      </div>
      <fieldset class="groups">
        <legend class="hidden" lang={langOf("editor.formula.symbols")}>{t("editor.formula.symbols")}</legend>
        {#each Object.keys(groups) as name (name)}
          {const key = $derived(`editor.formula.group.${name}`)}
          <label lang={langOf(key)}><input class="hidden" type="radio" name="{id}-group" value={name} bind:group />{t(key)}</label>
        {/each}
      </fieldset>
      {#key group}
        <div class="symbols" role="toolbar" aria-label={t(`editor.formula.group.${group}`)} lang={langOf(`editor.formula.group.${group}`)} {@attach roving}>
          {#each groups[group] as [shown, name, tex] (tex)}
            {const key = $derived(`editor.formula.symbol.${name}`)}
            {const called = $derived(name ? t(key) : tex.slice(1))}
            <button type="button" aria-label={called} title={called} lang={name ? langOf(key) : "en"} onpointerdown={keep} onclick={() => addSymbol(tex)}>{shown}</button>
          {/each}
        </div>
      {/key}
      <div class="panel" role="tabpanel" id="{id}-panel" aria-labelledby="{id}-panel-{tab}">
        {#if tab === "visual"}
          <VisualField bind:this={visual} latex={value} label={t("editor.formula.field")} lang={langOf("editor.formula.field")} language={language && language !== "none" ? language : getLocale()} {isUpright} onpiece={(name) => (current = name)} onchange={(latex) => latex !== value && ([value, problem] = [latex, ""])} onblock={(why) => (problem = why)} onrefuse={refuse} />
          <p class="hint" lang={langOf("editor.formula.keys")}>{#each t("editor.formula.keys").split("`") as part, i (i)}{#if i % 2}<kbd>{part}</kbd>{:else}{part}{/if}{/each}</p>
          <p class="hint" aria-live="polite" lang={langOf("editor.formula.unfit")}>{isBroken && value ? t("editor.formula.unfit") : ""}</p>
        {:else}
          <label for={id} class="hidden" lang={langOf(label)}>{t(label)}</label>
          <div class="source">
            <div class="marks" aria-hidden="true">{#each parts as part, i (i)}{#if i % 2}<mark>{part}</mark>{:else}{part}{/if}{/each}{end}</div>
            <textarea {id} data-first bind:value bind:this={field} maxlength={LONGEST} spellcheck="false" placeholder="E = mc^2" aria-invalid={problem ? true : undefined} aria-describedby={problem ? `${id}-problem` : undefined} oninput={() => (problem = "")} onkeydown={onTab}></textarea>
          </div>
          <div class="shown">
            <small lang={langOf("editor.formula.preview")}>{t("editor.formula.preview")}</small>
            <div aria-hidden="true" {@attach preview}></div>
            <p aria-live="polite" lang={langOf("editor.formula.unshown")}>{isBroken ? t("editor.formula.unshown") : ""}</p>
          </div>
          <small class="hint" lang={langOf("editor.formula.hint")}>{t("editor.formula.hint")}</small>
          {#if isLatexOnly}<p class="hint" role="alert" lang={langOf("editor.formula.latexOnly")}>{t("editor.formula.latexOnly")}</p>{/if}
        {/if}
      </div>
    {/if}
    {#if problem}<p id="{id}-problem" role="alert" lang={langOf(problem)}>{t(problem)}</p>{/if}
    <div class="row">
      {#if ask.kind === "link" && first}<Button kind="quiet" lang={langOf("editor.link.remove")} onclick={unlink}>{t("editor.link.remove")}</Button><Button kind="quiet" lang={langOf("editor.link.open")} onclick={follow}>{t("editor.link.open")}</Button>{/if}
      {#if ask.kind === "formula" && ask.at === undefined}<label class="inline"><input type="checkbox" bind:checked={isInline} /><span lang={langOf("editor.formula.inline")}>{t("editor.formula.inline")}</span></label>{/if}
      <span class="grow"></span>
      {#if ask.kind === "formula"}<Button kind="quiet" lang={langOf("edit.cancel")} onclick={close}>{t("edit.cancel")}</Button>{/if}
      <Button kind="primary" type="submit" lang={langOf(done)}>{t(done)}</Button>
    </div>
  </form>
</At>

<style>
  form { width: min(340px, calc(100vw - 40px)); padding: 6px 8px; display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; }
  .formula { width: min(540px, calc(100vw - 40px)); }
  label, .head { font-size: 13px; font-weight: 500; }
  .head { font-size: 14px; font-weight: 600; }
  .top { display: flex; align-items: center; justify-content: space-between; gap: 10px; font-size: 13px; }
  .panel { display: grid; grid-template-columns: minmax(0, 1fr); gap: 8px; }
  input:not([type]), textarea, .marks { width: 100%; min-height: 36px; padding: 7px 11px; border: 1px solid var(--edge); border-radius: 10px; background: var(--card); color: var(--text); font: inherit; }
  input:not([type]):focus-visible, textarea:focus-visible { outline-offset: 0; }
  [aria-invalid="true"] { border-color: var(--red); }
  p { color: var(--red); font-size: 12px; }
  .tools, .symbols { display: flex; flex-wrap: wrap; gap: 5px; }
  .tools { padding-bottom: 8px; border-bottom: 1px solid var(--line); }
  .tools button, .symbols button { border: 0; border-radius: 8px; background: var(--nested); color: var(--text); display: grid; place-items: center; font: 16px/1 "Cambria Math", "STIX Two Math", Cambria, serif; }
  .tools button { min-width: 36px; height: 36px; padding: 0 6px; font-size: 11px; }
  .symbols button { width: 30px; height: 30px; }
  .tools .on, .tools [aria-pressed="true"] { outline: 1.5px solid var(--btn); }
  .tools button:hover, .symbols button:hover, .tools .on, .tools [aria-pressed="true"] { background: var(--ink-soft); color: var(--ink); }
  .groups { display: flex; flex-wrap: wrap; gap: 2px 14px; margin: 0; padding: 0; border: 0; }
  .groups label { min-height: 24px; display: flex; align-items: center; font-size: 12.5px; font-weight: 400; color: var(--pencil); border-block: 2px solid transparent; cursor: pointer; }
  .groups label:has(:checked) { color: var(--ink); font-weight: 600; border-bottom-color: var(--btn); }
  .groups label:has(:focus-visible) { outline: 2px solid var(--btn); outline-offset: 2px; }
  /* The marks lie behind the field with the same metrics; they give it its height, so neither ever scrolls. */
  .source { display: grid; grid-template-columns: minmax(0, 1fr); }
  .source > * { grid-area: 1 / 1; font-family: ui-monospace, Consolas, Menlo, monospace; font-size: 13px; line-height: 1.6; white-space: pre-wrap; overflow-wrap: break-word; }
  .marks { min-height: 60px; color: transparent; border-color: transparent; }
  mark { padding: 0; font: inherit; color: transparent; background: var(--ink-soft); border-radius: 3px; box-shadow: 0 0 0 1px var(--btn); }
  textarea { position: relative; height: 100%; resize: none; overflow: hidden; background: transparent; }
  .shown { min-height: 70px; padding: 6px 10px 8px; border-radius: 12px; background: var(--nested); overflow: auto; }
  .shown small, .hint { font-size: 11px; color: var(--pencil); }
  .hint { font-size: 12.5px; }
  .hint:empty { display: none; }
  kbd { font: inherit; font-size: 11.5px; line-height: 1; padding: 2px 5px; border: 1px solid var(--line2); border-radius: 5px; background: var(--card); color: var(--text); }
  .shown p { color: var(--pencil); font-size: 12.5px; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .inline { display: flex; align-items: center; gap: 7px; font-weight: 400; }
</style>
