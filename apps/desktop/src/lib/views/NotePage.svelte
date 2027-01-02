<script lang="ts">
  import { beforeNavigate } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { page as at } from "$app/state";
  import { untrack } from "svelte";
  import { exams, library, page as pageOfId, pages, timetableWeek } from "../commands";
  import type { Note } from "../editor/note.svelte.ts";
  import NoteEditor from "../editor/NoteEditor.svelte";
  import { languagesOf } from "../editor/spell.ts";
  import SpellLine from "../editor/SpellLine.svelte";
  import NotePanel from "../editor/NotePanel.svelte";
  import { embedCard } from "../editor/blocks/embed/view.svelte.ts";
  import { contentOf } from "../editor/editor.ts";
  import { pageOf } from "../editor/page-links.ts";
  import { render } from "../editor/reader.ts";
  import { blocks, foreign, schemaOf } from "../editor/schema.ts";
  import { NoteSession, type Listener } from "../editor/session.ts";
  import type { OpenedNote, Stored } from "../editor/store.ts";
  import Toolbar from "../editor/Toolbar.svelte";
  import "../formats/focus.css";
  import { focusMode, setFocusMode } from "../formats/focus.svelte";
  import { chromeKey } from "../formats/keys.ts";
  import PaperDialog from "../formats/PaperDialog.svelte";
  import { paper as sheet } from "../formats/paper.svelte.ts";
  import { printNote } from "../formats/ui.ts";
  import { getLocale, langOf, t } from "../i18n/index.svelte";
  import Details from "../shell/Details.svelte";
  import PageBar from "../shell/PageBar.svelte";
  import { because } from "../ui/because";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { load } from "./load.svelte";
  import { lessonIdOf } from "./logic";
  import { asked, justWritten, leavePage, pageHref, toggleStar } from "./pageActions.svelte";
  import PageMenu from "./PageMenu.svelte";
  import { pageCommands, subjectCommands } from "./menus";
  import { area, named, offer } from "../ui/offers";
  import { planner } from "./planner.svelte";
  import { dayText, periodText } from "./texts";

  /**
   * One note. `opened`: what storage said, unless the note has a session from before, with text that is not stored yet.
   * `onreopen`: something came in that this build cannot edit, so the page has to be asked for again.
   */
  let { note, opened, onreopen }: { note: Note; opened?: Exclude<OpenedNote, { status: "notFound" }>; onreopen: () => void } = $props();
  const { nodes, marks } = schemaOf(blocks({ words: t }));
  // svelte-ignore state_referenced_locally (the page starts anew for another note)
  const { store } = note;
  /** Undo belongs to the title or the text, never to the planner behind them (SHORTCUTS §2). */
  function keepUndo(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && !event.altKey && /^[zy]$/i.test(event.key)) event.stopPropagation();
  }
  /** While the text takes no changes it has no focus, and the key would arrive as if it was meant for the planner. */
  function keepShut(event: KeyboardEvent) {
    if (note.locked && event.target === document.body) keepUndo(event);
  }
  /**
   * In the capture phase, before the editor. Escape belongs first to what is open (dialog, menu, slash menu), then to the
   * toolbar (back to the text), then to focus mode. The editor still sees it: Escape, then Tab, leaves the text as before.
   */
  function chrome(event: KeyboardEvent) {
    const isOpen = () => !!document.querySelector("dialog[open], [popover]:popover-open:not([aria-hidden])"); // not a tooltip
    const inToolbar = () => !!document.querySelector("[role=toolbar]:focus-within");
    const action = chromeKey(event, { isFocusMode: focusMode.isOn, isMac: /Mac/.test(navigator.userAgent), isOpen, inToolbar });
    if (!action) return;
    if (action !== "leave") event.preventDefault();
    if (action === "leave") setFocusMode(false);
    else if (action === "toggle") setFocusMode(!focusMode.isOn);
    else if (action === "print") void printNote(note);
  }
  // It belongs to the open note: leaving the page ends it.
  $effect(() => {
    focusMode.note = note;
    return () => {
      if (focusMode.note === note) focusMode.note = undefined;
      setFocusMode(false);
    };
  });
  function discard() {
    note.discard();
    onreopen();
  }
  const { session, content, reason } = begin();
  function begin(): { session?: NoteSession; content?: Stored[]; reason?: string } {
    const listener: Listener = {
      onstate: (state) => {
        note.text = state;
        if (state === "saved" && note.stopped) note.stop({ stopped: undefined }); // the page was restored
      },
      onnews: async (news) => {
        if (news.isRecovered) void note.lookForRecovered();
        if (news.isReadOnly && (await note.session?.close())) onreopen();
      },
      onstop: (stopped) => note.stop({ stopped }),
    };
    if (note.session) {
      note.session.listener = listener;
      return { session: note.session };
    }
    if (!opened || opened.status === "closed") return { reason: "newer" };
    if (opened.status === "readOnly") return { reason: opened.reason, content: (opened.note?.content as Stored[] | undefined) ?? [] };
    const session = new NoteSession(store, note.page.id, opened, listener);
    // Rust looks at the numbers of the format. Should it let something pass, an editor would delete it for everybody (EDITOR §8 H1).
    const all = contentOf(session.doc);
    if (!foreign(all, { nodes, marks })) return { session };
    void session.close();
    return { reason: "newer", content: all };
  }
  // svelte-ignore state_referenced_locally
  [note.session, note.reason] = [session, reason];
  // svelte-ignore state_referenced_locally
  if (opened && opened.status !== "closed" && opened.recovered) void note.lookForRecovered();
  const locked = $derived(note.locked);
  const show = () => untrack(() => note.show());

  const all = load(library, 60_000);
  const subject = $derived(all.data?.subjects.find((item) => item.subject.id === note.page.subjectId)?.subject);
  const day = $derived(note.page.lesson?.date);
  const week = load(async () => (day ? (await timetableWeek(day)).week?.days.find((item) => item.date === day)?.lessons : undefined), 60_000);
  const lesson = $derived(week.data?.find((item) => lessonIdOf(item.id) === note.page.lesson?.lessonId));
  const coming = load(() => exams(), 60_000);
  const exam = $derived(note.page.examId && coming.data ? [coming.data.next, ...[...coming.data.periods, ...coming.data.weeks].flatMap((group) => group.exams), ...coming.data.history].find((item) => item?.id === note.page.examId) ?? undefined : undefined);
  const soon = $derived(t("editor.soon"));

  const notes = load(() => pages({ kind: "library" }), 30_000);
  // For the links in the text.
  $effect(() => {
    note.pages = notes.data?.pages;
    note.subjects = all.data?.subjects.map((item) => item.subject) ?? [];
  });
  const mine = $derived(notes.data?.pages.find((item) => item.id === note.page.id));
  /** What the menu acts on: the list's record with what this page knows already. */
  const record = $derived(mine && { ...mine, title: note.page.title, isStarred: note.page.isStarred, subjectId: note.page.subjectId });
  const move = () => record && (asked.value = { kind: "move", page: record, all: notes.data?.pages ?? [] });

  // Renamed, moved, starred or taken back from elsewhere: the page says so too. Nothing that is still unsent is overwritten.
  let seen = planner.version;
  $effect(() => {
    if (planner.version === seen) return;
    seen = planner.version;
    pageOfId(note.page.id).then(({ page, isDeleted }) => {
      // Undone or deleted under the open page: it takes nothing more, so it is left at once.
      if (isDeleted && !note.reason) return void leavePage(page.subjectId);
      if (note.saved === "saved") note.page = { ...note.page, title: page.title, isStarred: page.isStarred, subjectId: page.subjectId, spellLanguage: page.spellLanguage, spellLanguage2: page.spellLanguage2 };
    }, () => {});
  });
  // And the lists and the sidebar hear of what was changed here, once it is stored.
  let told_ = "";
  $effect(() => {
    const facts = JSON.stringify([note.page.title, note.page.isStarred]);
    if (note.saved !== "saved" || facts === told_) return;
    const isFirst = !told_;
    told_ = facts;
    if (!isFirst) untrack(() => { seen = ++planner.version; });
  });
  beforeNavigate(() => {
    if (note.editor && !note.editor.isDestroyed) justWritten.set(note.page.id, note.editor.getText({ blockSeparator: "\n" }).slice(0, 600));
  });
  /** A new page starts at its title. */
  const fresh = (field: HTMLTextAreaElement) => void (untrack(() => at.url.searchParams.has("new")) && field.focus());

  const rename = (event: Event & { currentTarget: HTMLTextAreaElement }) => note.rename(event.currentTarget.value.replace(/\s*\n\s*/g, " "));
  function fromTitle(event: KeyboardEvent & { currentTarget: HTMLTextAreaElement }) {
    if (event.isComposing) return;
    const isLast = event.currentTarget.selectionStart === event.currentTarget.value.length;
    if (event.key !== "Enter" && !(event.key === "ArrowDown" && isLast)) return;
    event.preventDefault();
    note.editor?.commands.focus("start");
  }

  // How wide the text runs is a matter of this computer, not of the note (EDITOR §6).
  let wide = $state(localStorage.getItem("note.wide") === "yes");
  function widen(value: boolean) {
    wide = value;
    localStorage.setItem("note.wide", value ? "yes" : "no");
  }
  /** "Saving" at once, "Saved" when it has been quiet for a moment: between two words nothing flickers. */
  let shown = $state<typeof note.saved>("saved");
  $effect(() => {
    const now = note.saved;
    if (now !== "saved") return void (shown = now);
    const quiet = setTimeout(() => (shown = "saved"), 500);
    return () => clearTimeout(quiet);
  });
  const told = $derived(shown === "failed" && note.session?.isOver && note.stopped ? "editor.save.over" : `editor.save.${shown}`);
  const paper = $derived(["cream", "tint", "dark"].includes(note.page.paper ?? "") ? note.page.paper! : "plain");
  const read = (holder: HTMLElement) => void (content && holder.append(render(content, { words: t, embed: embedCard, known: (name) => name in nodes })));
  /** Only the words of the links, and only those that changed: a text drawn anew would lose the selection. */
  const retitle = (holder: HTMLElement) => {
    for (const chip of holder.querySelectorAll<HTMLAnchorElement>("a[data-page]")) {
      const found = pageOf(note.pages, chip.dataset.page);
      if (!found) {
        chip.removeAttribute("href");
        continue;
      }
      const words = found.title.trim() || t("editor.untitled");
      if (chip.textContent !== words) chip.textContent = words;
      if (chip.getAttribute("href") !== pageHref(found.id)) chip.setAttribute("href", pageHref(found.id));
    }
  };
  const lang = $derived(languagesOf(note.page, getLocale())[0]);
  const title = $derived(note.page.title.trim() || t("editor.untitled"));
</script>

<svelte:window onkeydowncapture={(event) => (keepShut(event), chrome(event))} />
<svelte:head><title>{title} – Tabula</title></svelte:head>

<PageBar>
  {#snippet place()}
    <nav class="crumbs" aria-label={t("editor.location")}>
      {#if subject}<a href={resolve("/subject/[id]", { id: subject.id })} {@attach offer(() => subjectCommands(subject!))}><SubjectTile {subject} size={18} /><span class="cut">{subject.name}</span></a><span class="slash" aria-hidden="true">/</span>{/if}
      <span aria-current="page"><span class="cut">{title}</span></span>
    </nav>
  {/snippet}
  {#snippet state()}
    {#if session}
      <span class={["state", { failed: shown === "failed" }]} data-saved={shown} role={shown === "failed" ? "alert" : undefined} data-tip={t(told)}><Icon name={shown === "failed" ? "warning" : shown === "saving" ? "change" : "check"} /><span lang={langOf(told)}>{t(told)}</span></span>
      <Button kind="icon" icon="star" label={t(note.page.isStarred ? "editor.unstar" : "editor.star")} lang={langOf("editor.star")} aria-pressed={note.page.isStarred} reason={locked && t(locked)} onclick={() => note.change({ isStarred: !note.page.isStarred })} />
      {#if record}<PageMenu page={record} all={notes.data?.pages ?? []} onstar={() => (locked ? toggleStar(record) : note.change({ isStarred: !record.isStarred }))} />{/if}
    {/if}
  {/snippet}
</PageBar>

<div {@attach show} {@attach area(() => (record ? named(title, pageCommands(record, notes.data?.pages ?? [], () => (locked ? toggleStar(record!) : note.change({ isStarred: !record!.isStarred })))) : []))} class={["paper", paper]} data-paper={paper} style:--s={subject?.color ?? "var(--btn)"}>
  <div class="scroll">
    <Toolbar {note} {locked} />
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions (only keeps keys of the fields inside) -->
    <article class={{ wide }} onkeydown={keepUndo}>
      <!-- svelte-ignore a11y_missing_content (the field in it is the heading's text) -->
      <h1 {lang}><textarea rows="1" value={note.page.title} placeholder={t("editor.untitled")} aria-label={t("editor.title")} spellcheck="false" maxlength="300" {@attach fresh} readonly={!!locked} oninput={rename} onblur={note.keepTitle} onkeydown={fromTitle}></textarea></h1>
      <div class="chips">
        <button type="button" class={{ none: !subject }} aria-haspopup="dialog" aria-label="{t('pages.move')}: {subject?.name ?? t('today.noSubject')}" onclick={move}>{#if subject}<SubjectTile {subject} size={18} />{:else}<Icon name="notes" />{/if}<span class="cut">{subject?.name ?? t("today.noSubject")}</span><Icon name="down" size={14} /></button>
        {#if note.page.lesson}<a href="{resolve('/timetable')}?date={note.page.lesson.date}{lesson ? `&lesson=${encodeURIComponent(lesson.id)}` : ''}"><Icon name="clock" /><span class="cut">{[dayText(note.page.lesson.date, undefined, { weekday: "short", day: "numeric", month: "short" }), lesson && periodText(lesson)].filter(Boolean).join(", ")}</span></a>{/if}
        {#if exam}<a href="{resolve('/exams')}?exam={exam.id}"><Icon name="exams" /><span class="cut">{exam.title}, {dayText(exam.date, undefined, { day: "numeric", month: "short" })}</span></a>{/if}
        <button type="button" class="add" {...because(soon)} lang={langOf("editor.link")}><Icon name="plus" />{t("editor.link")}</button>
      </div>
      {#if locked}
        <div class="notice" role="status">
          <Icon name="info" /><span class="grow" lang={langOf(locked)}>{t(locked)}</span>
          {#if note.paste !== undefined}<progress aria-label={t(locked)} value={note.paste}></progress>{/if}
          {#if note.stopped && note.stopped !== "pageDeleted" && note.stopped !== "pageMissing"}<Button lang={langOf("editor.locked.discard")} onclick={discard}>{t("editor.locked.discard")}</Button>{/if}
        </div>
      {/if}
      {#if note.recovered.length}
        <section class="notice lost" aria-label={t("editor.recovered")}>
          <Icon name="info" />
          <div class="grow">
            <strong lang={langOf("editor.recovered")}>{t("editor.recovered")}</strong>
            <p lang={langOf("editor.recovered.text")}>{t("editor.recovered.text")}</p>
            {#each note.recovered as item (item.number)}
              <div class="found">
                <span class="grow">{item.text || (nodes[item.block] ? t(`editor.block.${item.block}`) : item.context)}{#if item.isIncomplete}<small lang={langOf("editor.recovered.incomplete")}>{t("editor.recovered.incomplete")}</small>{/if}</span>
                {#if !locked}<Button lang={langOf("editor.recovered.insert")} onclick={() => note.bringBack(item)}>{t("editor.recovered.insert")}</Button>
                <Button kind="quiet" lang={langOf("editor.recovered.dismiss")} onclick={() => note.settleText(item, false)}>{t("editor.recovered.dismiss")}</Button>{/if}
              </div>
            {/each}
          </div>
        </section>
      {/if}
      {#if session}<NoteEditor {note} {session} />{:else}<div class="note-text read" {lang} {@attach read} {@attach retitle}></div>{/if}
    </article>
  </div>
  {#if note.unspelt && !locked}<SpellLine {note} unspelt={note.unspelt} />{/if}
</div>

<Details><NotePanel {note} {subject} {exam} {wide} onwide={widen} {locked} /></Details>
{#if sheet.isAsked}<PaperDialog />{/if}

<style>
  .crumbs { display: flex; align-items: center; justify-content: center; gap: 2px; min-width: 0; width: 100%; }
  .crumbs a, .crumbs [aria-current] { display: flex; align-items: center; gap: 7px; padding: 4px 9px; border-radius: 14px; min-width: 0; }
  .crumbs a:hover { background: var(--hover); }
  .slash { color: var(--pencil); }
  .state { display: flex; align-items: center; gap: 5px; margin-right: 8px; font-size: 13px; color: var(--pencil); white-space: nowrap; }
  .failed { color: var(--red); font-weight: 600; }
  @media (max-width: 1179px) { .state:not(.failed) span { display: none; } }
  @media (max-width: 599px) { .crumbs a span, .slash { display: none; } }

  /* The frame's own scroller keeps 8 px free at the right. */
  .paper { display: flex; flex-direction: column; height: calc(100% - 12px); margin: 0 6px 12px 4px; border-radius: 26px; background: var(--paper); box-shadow: 0 0 0 1px var(--line), var(--panel); overflow: hidden; color: var(--text); }
  .cream { background: var(--cream); }
  .tint { background: color-mix(in srgb, var(--s) 17%, var(--card)); }
  .dark { background: color-mix(in srgb, var(--s) 26%, #0c0c10); }
  /* As much at the left as the scrollbar takes at the right. */
  .scroll { flex: 1; min-height: 0; overflow: hidden auto; scrollbar-gutter: stable; padding-left: 8px; scroll-padding: 64px 0 24px; }
  .scroll::-webkit-scrollbar { width: 8px; }
  .scroll::-webkit-scrollbar-thumb { border-radius: 4px; background: transparent; }
  .scroll:hover::-webkit-scrollbar-thumb { background: var(--line2); }
  article { max-width: 704px; margin: 0 auto; padding: 24px 32px 0; }
  .wide { max-width: none; padding-inline: 64px; }
  h1 { padding-bottom: 12px; }
  textarea { display: block; width: 100%; padding: 0; border: 0; outline: 0; background: none; color: inherit; resize: none; overflow: hidden; field-sizing: content; font: 700 36px/1.2 var(--sans); letter-spacing: -0.035em; caret-color: var(--ink); }
  textarea::placeholder { color: var(--pencil); opacity: 1; }
  textarea:focus-visible { outline: 0; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 16px; padding: 10px 0; border: solid var(--line); border-width: 1px 0; }
  .chips > * { display: inline-flex; align-items: center; gap: 7px; height: 30px; max-width: 100%; padding: 0 12px 0 7px; border-radius: 9px; background: var(--nested); font-size: 13px; white-space: nowrap; }
  .chips > :hover { background: var(--sel); }
  .chips :global(svg) { color: var(--pencil); }
  .chips .add { background: none; border: 1px dashed var(--line2); color: var(--pencil); }
  .notice { display: flex; gap: 11px; margin-bottom: 14px; padding: 11px 15px; border-radius: 14px; background: var(--card); box-shadow: 0 0 0 1px var(--line2); }
  progress { width: 120px; align-self: center; accent-color: var(--btn); }
  .notice > :global(svg) { color: var(--ink); margin-top: 2px; }
  .lost p { color: var(--pencil); font-size: 13px; }
  .found { display: flex; align-items: center; gap: 8px; margin-top: 9px; padding-top: 9px; border-top: 1px solid var(--line); overflow-wrap: anywhere; }
  small { display: block; font-size: 12px; color: var(--pencil); }
  @media (max-width: 1179px) {
    .paper { height: calc(100% - 10px); margin: 0 2px 10px 2px; }
    article, .wide { padding: 12px 54px 0; }
    h1 { padding-bottom: 8px; }
    textarea { font-size: 29px; }
    .chips { margin-bottom: 8px; padding: 7px 0; }
  }
  @media (max-width: 599px) { article, .wide { padding: 12px 16px 0 28px; } .paper { border-radius: 18px; } }
</style>
