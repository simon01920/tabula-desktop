<script lang="ts">
  import "katex/dist/katex.min.css";
  import { Extension } from "@tiptap/core";
  import Suggestion, { exitSuggestion } from "@tiptap/suggestion";
  import { NodeSelection, TextSelection } from "@tiptap/pm/state";
  import { tick, untrack } from "svelte";
  import { getLocale, langOf, t } from "../i18n/index.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import { planner } from "../views/planner.svelte";
  import { deleteTask, spellCheck } from "../commands";
  import { clickedAddress } from "./embed.ts";
  import { openAddress } from "./open.ts";
  import { whyNot } from "./actions.ts";
  import Drop from "./blocks/media/Drop.svelte";
  import { Uploads } from "./blocks/media/uploads.svelte.ts";
  import { mediaExtension, mediaViews, recordsOf } from "./blocks/media/view.ts";
  import BlockMenu from "./BlockMenu.svelte";
  import { Embeds } from "./blocks/embed/embeds.svelte.ts";
  import EmbedForm from "./blocks/embed/EmbedForm.svelte";
  import LinkMenu from "./blocks/embed/LinkMenu.svelte";
  import { embedView } from "./blocks/embed/view.svelte.ts";
  import { views } from "./cards.ts";
  import "./editor.css";
  import { createEditor } from "./editor.ts";
  import FieldForm from "./FieldForm.svelte";
  import Handle from "./Handle.svelte";
  import HomeworkForm from "./HomeworkForm.svelte";
  import type { Item } from "./insert.ts";
  import type { Note } from "./note.svelte.ts";
  import type { NoteSession } from "./session.ts";
  import SlashMenu, { type Slash } from "./SlashMenu.svelte";
  import { languagesOf, Speller, spelling } from "./spell.ts";
  import Grips from "./table/Grips.svelte";
  import "./table/table.css";
  import TableMenu from "./table/TableMenu.svelte";

  /** The text of the note, with its menus. The session is there before the editor: nothing is ever written into an empty document. */
  let { note, session }: { note: Note; session: NoteSession } = $props();
  // svelte-ignore state_referenced_locally (an editor belongs to one note)
  note.embeds = new Embeds(note);
  let host = $state<HTMLElement>();
  let handle = $state<Handle>();
  let grips = $state<Grips>();
  let slash = $state.raw<Slash>();
  let menu = $state<SlashMenu>();

  /** Nothing at all in the note: one empty line. */
  const blank = $derived(note.read(({ state: { doc } }) => doc.childCount === 1 && doc.firstChild!.type.name === "paragraph" && !doc.firstChild!.content.size));

  const ROOM = { top: 64, bottom: 24, left: 0, right: 0 };
  /** The task goes and comes with its block. It comes back by taking back the deletion, as long as that was the planner's last edit. */
  let gone: { task: string; version: number } | undefined;
  async function retask(task: string, isBack: boolean) {
    if (isBack) {
      if (gone?.task === task && gone.version === planner.version) await planner.undo();
      gone = undefined;
    } else if (await planner.act(() => deleteTask(task))) gone = { task, version: planner.version };
  }
  const say = (key: string) => (planner.toast = { text: t(key), lang: langOf(key), isLong: true });
  /** "/" at the start of a line or after a space (EDITOR §2.1); never while a word is being composed. */
  const slashes = Extension.create({
    name: "slash",
    addProseMirrorPlugins() {
      const { editor } = this;
      return [
        Suggestion<Item, Item>({
          editor,
          char: "/",
          allow: ({ state }) => !editor.view.composing && !whyNot(state, "insert"),
          command: ({ range, props }) => {
            editor.chain().focus().deleteRange(range).run();
            note.insert(props, true);
          },
          render: () => ({
            onStart: ({ query, command, clientRect }) => (slash = { query, command, clientRect }),
            onUpdate: ({ query, command, clientRect }) => (slash = { query, command, clientRect }),
            onKeyDown: ({ event }) => !event.isComposing && (menu?.press(event.key) ?? false),
            onExit: () => (slash = undefined),
          }),
        }),
      ];
    },
  });

  // Untracked: a changed title or star must not make a new editor, which would forget the caret and the history.
  const mount = (element: HTMLElement) => untrack(() => {
    const uploads = (note.uploads = note.store.files && new Uploads(note.store.files, note.page.id));
    if (uploads) {
      uploads.onrefused = (reason) => say(`media.refused.${reason}`);
      uploads.onlost = (names) => (planner.toast = { text: t("media.lost", names.join(", ")), lang: langOf("media.lost"), isLong: true });
    }
    const speller = (note.speller = new Speller(languagesOf(note.page, getLocale()), spellCheck));
    speller.onstates = () => {
      const at = speller.states.findIndex((state) => state !== "checked");
      const found = at < 0 ? undefined : { state: speller.states[at], language: speller.languages[at] };
      if (found?.state !== note.unspelt?.state || found?.language !== note.unspelt?.language) note.unspelt = found;
    };
    const marks = spelling(speller, { onkey: () => openAt(note.editor!.state.selection.from, true) });
    note.respell = marks.again;
    const editor = createEditor(
      session.doc,
      {
        words: t,
        views: { ...views(), ...mediaViews(note), embedBlock: embedView(note) },
        open: openAddress,
        onformula: note.formula,
        page: note.page.id,
        say,
        quietly: session.quietly,
        restructured: () => void session.flush(),
        hint: () => t("editor.hint"),
        homework: note.homework,
        link: note.link,
        onpaste: note.onpaste,
        onaddress: note.embeds.offer,
        retask,
      },
      {
        element,
        extensions: [slashes, marks.extension, note.embeds.extension(), ...(uploads ? [mediaExtension(uploads, note)] : [])],
        // The toolbar floats over the first 50 px: the line with the caret stays below it.
        editorProps: { scrollMargin: ROOM, scrollThreshold: ROOM, attributes: { class: "note-text", role: "textbox", "aria-multiline": "true", "aria-label": t("editor.text"), spellcheck: "false", lang: speller.languages[0] ?? "" } },
        onTransaction: note.touch,
        onFocus: note.touch,
        onBlur: () => void session.flush(),
        onContentError: ({ editor }) => note.stop({ isUnfit: true }, editor),
      },
    );
    note.editor = editor;
    // Unseen until the records of its files are here, so that every block has its size in the first picture of it.
    const records = recordsOf(note);
    if (records) {
      element.style.opacity = "0";
      void Promise.race([records, new Promise((later) => setTimeout(later, 1_000))]).then(() => tick()).then(() => (element.style.opacity = ""));
    }
    if (note.stopped) note.stop({});
    if (note.isFrozen) note.freeze(true);
    return () => {
      uploads?.close();
      note.editor = undefined;
      note.ask = note.unspelt = undefined;
      note.respell = () => {};
      void note.rest.then(() => {
        uploads?.settle();
        editor.destroy();
      });
    };
  });
  // Own words, also when one is taken back. Asked again, and cheaply: only what is seen.
  let seen = planner.version;
  $effect(() => {
    if (planner.version === seen) return;
    seen = planner.version;
    note.respell();
  });
  // Chosen in the panel, taken back by Undo, or changed elsewhere.
  $effect(() => {
    const languages = languagesOf(note.page, getLocale());
    const { speller, editor } = note;
    if (!speller || !editor || languages.join() === speller.languages.join()) return;
    speller.speak(languages);
    editor.view.dom.lang = languages[0] ?? "";
    untrack(() => note.respell());
  });
  /** The menu for what is at a place, at the misspelt word if there is one. `onlyWord`: else none. */
  function openAt(pos: number, onlyWord = false) {
    const { editor } = note;
    if (!editor || note.locked) return;
    const found = note.misspelt(pos);
    if (!found) return onlyWord || grips?.open(pos) || handle?.open(pos);
    const { selection, doc, tr } = editor.state;
    // The other rows are about the block or the cells around the word, or about what is selected, if the word is in it.
    if (selection.from > found.word.to || selection.to < found.word.from) editor.view.dispatch(tr.setSelection(TextSelection.create(doc, found.word.to)));
    if (!grips?.open(pos)) handle?.open(pos);
    if (note.ask?.kind === "block") note.ask = { ...note.ask, ...found, isStart: true };
    else if (note.ask?.kind === "table") note.ask = { ...note.ask, ...found };
  }
  function contextMenu(event: MouseEvent) {
    const { editor } = note;
    if (!editor || note.locked || (event.target as Element).closest("input:not([type=checkbox]), textarea")) return;
    event.preventDefault();
    // From the keyboard it is about the caret.
    const at = event.button === 2 ? editor.view.posAtCoords({ left: event.clientX, top: event.clientY }) : null;
    const { selection } = editor.state;
    if (event.button !== 2 && selection instanceof NodeSelection && selection.node.type.name === "embedBlock") {
      const { left, right, top } = (editor.view.nodeDOM(selection.from) as HTMLElement).getBoundingClientRect();
      return void (note.ask = { kind: "block", pos: selection.from, box: { left, right, top, bottom: top + 32 } });
    }
    if (at || note.misspelt(selection.from)) openAt(at?.pos ?? selection.from);
    else if (!grips?.open()) handle?.open(selection.from);
  }
  /** A link is opened by a command of the app; the web view must not go there itself. */
  function guard(event: MouseEvent) {
    const address = clickedAddress(event, /Mac/.test(navigator.userAgent));
    if (address) void openAddress(address);
    if ((event.target as Element).closest("a[href]:not(.link)")) event.preventDefault();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events (the text inside has the keys) -->
<div class="host" bind:this={host} oncontextmenu={contextMenu} onclick={guard} onauxclick={guard}>
  <div {@attach mount}></div>
  <!-- Beside the document, never in it: nothing selects, copies, exports or prints it with the note. -->
  {#if blank && !note.locked}<div class="blank"><Character {...states.noteEmpty} /></div>{/if}
  {#if host && note.editor}<Drop {note} {host} />{/if}
  {#if host && note.editor && !note.locked}<Handle bind:this={handle} {note} {host} /><Grips bind:this={grips} {note} {host} />{/if}
</div>
{#if slash && note.editor}<SlashMenu bind:this={menu} {note} {slash} onclose={() => note.editor && exitSuggestion(note.editor.view)} />{/if}
<div class="hidden" role="status">{note.embeds.told}</div>
{#if note.ask}
  {#key note.ask}
    {#if note.ask.kind === "block"}<BlockMenu {note} ask={note.ask} />
    {:else if note.ask.kind === "embed"}<EmbedForm {note} ask={note.ask} />
    {:else if note.ask.kind === "address"}<LinkMenu {note} ask={note.ask} />
    {:else if note.ask.kind === "table"}<TableMenu {note} ask={note.ask} onresize={(column) => grips?.resize(column)} onblock={(pos) => handle?.open(pos)} />
    {:else if note.ask.kind === "homework"}<HomeworkForm {note} ask={note.ask} />
    {:else}<FieldForm {note} ask={note.ask} />{/if}
  {/key}
{/if}

<style>
  .host { position: relative; }
  /* Under the first line and its hint; clicks go through to the text. */
  .blank { position: absolute; top: 56px; inset-inline: 0; display: grid; justify-items: center; pointer-events: none; user-select: none; }
  @media print { .blank { display: none; } }
</style>
