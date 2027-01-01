<script lang="ts">
  import katex from "katex";
  import "katex/contrib/mhchem";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import { apply, place, run } from "./actions.ts";
  import At from "./At.svelte";
  import type { Ask, Note } from "./note.svelte.ts";
  import { openAddress } from "./open.ts";
  import { safeLink } from "./paste.ts";
  import { LONGEST, mathOptions } from "./schema.ts";

  /** The address of a link, or a formula. Enter saves, Escape leaves everything as it was. */
  let { note, ask }: { note: Note; ask: Extract<Ask, { kind: "link" | "formula" }> } = $props();
  const id = $props.id();
  // svelte-ignore state_referenced_locally (one form for one question)
  const [editor, first] = [note.editor!, ask.kind === "link" ? ask.href : ask.latex];
  let value = $state(first);
  // svelte-ignore state_referenced_locally
  let isInline = $state(ask.kind === "formula" && ask.inline);
  let problem = $state("");

  function close() {
    note.ask = undefined;
    editor.commands.focus(undefined, { scrollIntoView: false });
  }
  function save(event: Event) {
    event.preventDefault();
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
      holder.textContent = value; // not finished, or wrong
    }
  };
  const label = $derived(ask.kind === "link" ? "editor.link.address" : "editor.formula.source");
</script>

<At box={ask.box} label={t(ask.kind === "link" ? "editor.link" : "editor.kind.formula")} onclose={() => note.ask === ask && (note.ask = undefined)}>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions (Enter saves from the field, Shift+Enter is a new line) -->
  <form data-draft={value.trim() !== first ? "" : undefined} onsubmit={save} onkeydown={(event) => event.key === "Enter" && !event.shiftKey && !event.isComposing && save(event)}>
    <label for={id} lang={langOf(label)}>{t(label)}</label>
    {#if ask.kind === "link"}
      <input {id} data-first bind:value autocomplete="off" spellcheck="false" placeholder="https://" aria-invalid={problem ? true : undefined} aria-describedby={problem ? `${id}-problem` : undefined} oninput={() => (problem = "")} />
    {:else}
      <textarea {id} data-first bind:value rows="2" maxlength={LONGEST} spellcheck="false" placeholder="E = mc^2" aria-invalid={problem ? true : undefined} aria-describedby={problem ? `${id}-problem` : undefined} oninput={() => (problem = "")}></textarea>
      <div class="shown" aria-hidden="true" {@attach preview}></div>
    {/if}
    {#if problem}<p id="{id}-problem" role="alert" lang={langOf(problem)}>{t(problem)}</p>{/if}
    <div class="row">
      {#if ask.kind === "link" && first}<Button kind="quiet" lang={langOf("editor.link.remove")} onclick={unlink}>{t("editor.link.remove")}</Button><Button kind="quiet" lang={langOf("editor.link.open")} onclick={follow}>{t("editor.link.open")}</Button>{/if}
      {#if ask.kind === "formula" && ask.at === undefined}<label class="inline"><input type="checkbox" bind:checked={isInline} /><span lang={langOf("editor.formula.inline")}>{t("editor.formula.inline")}</span></label>{/if}
      <span class="grow"></span>
      <Button kind="primary" type="submit" lang={langOf("edit.save")}>{t("edit.save")}</Button>
    </div>
  </form>
</At>

<style>
  form { width: min(340px, calc(100vw - 40px)); padding: 6px 8px; display: grid; gap: 8px; }
  label { font-size: 13px; font-weight: 500; }
  input:not([type]), textarea { width: 100%; min-height: 36px; padding: 7px 11px; border: 1px solid var(--edge); border-radius: 10px; background: var(--card); color: var(--text); font: inherit; }
  textarea { font-family: ui-monospace, Consolas, Menlo, monospace; font-size: 13px; resize: vertical; }
  input:not([type]):focus-visible, textarea:focus-visible { outline-offset: 0; }
  [aria-invalid="true"] { border-color: var(--red); }
  p { color: var(--red); font-size: 12px; }
  .shown { min-height: 40px; padding: 8px 10px; border-radius: 12px; background: var(--nested); overflow: auto; }
  .row { display: flex; align-items: center; gap: 8px; }
  .inline { display: flex; align-items: center; gap: 7px; font-weight: 400; }
</style>
