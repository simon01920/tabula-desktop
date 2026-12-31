<script lang="ts">
  import type { DueInput } from "../bindings/DueInput";
  import { createTask, library } from "../commands";
  import { kindName, langOf, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Chip from "../ui/Chip.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import DuePicker from "../views/DuePicker.svelte";
  import { addDays } from "../views/format";
  import { load } from "../views/load.svelte";
  import { nextLessons } from "../views/next";
  import { planner, problemKey, refusalKey } from "../views/planner.svelte";
  import SubjectPicker from "../views/SubjectPicker.svelte";
  import { apply, place, placeOver } from "./actions.ts";
  import At from "./At.svelte";
  import type { Ask, Note } from "./note.svelte.ts";

  /** What the task will be, before it is made (EDITOR §2). Escape changes nothing, neither in the note nor in Tasks. */
  let { note, ask }: { note: Note; ask: Extract<Ask, { kind: "homework" }> } = $props();
  // svelte-ignore state_referenced_locally (one form for one question)
  const editor = note.editor!;
  // svelte-ignore state_referenced_locally
  let title = $state(ask.title);
  // svelte-ignore state_referenced_locally
  let subjectId = $state(note.page.subjectId);
  let picked = $state.raw<DueInput>();
  let kind = $state("homework");
  let problems = $state.raw<string[]>([]);
  let busy = false;

  const all = load(library, 60_000);
  const own = $derived(all.data?.subjects.find((item) => item.subject.id === subjectId));
  const subjects = $derived(all.data?.subjects.filter((item) => item.timetableId === (own?.timetableId ?? all.data?.activeTimetableId)).map((item) => item.subject) ?? []);
  const today = $derived(shell.day.data?.date ?? "");
  const next = load(async () => !!subjectId && !!today && (await nextLessons(subjectId, shell.day.data?.now ?? 0, today)).length > 0, 60_000);
  const due = $derived<DueInput>(picked ?? (subjectId && next.data ? { kind: "nextLesson" } : today ? { kind: "date", date: addDays(today, 1) } : { kind: "none" }));

  function close() {
    note.ask = undefined;
    editor.commands.focus(undefined, { scrollIntoView: false });
  }
  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy || note.locked) return;
    busy = true;
    const answer = await planner.save(() => createTask({ title, kind, subjectId, timetableId: subjectId ? (own?.timetableId ?? null) : null, due, priority: "normal", notes: null, subtasks: [], repeat: null }));
    busy = false;
    if (answer?.status === "refused") return void (problems = answer.fields.length ? answer.fields.map((item) => problemKey(item.problem)) : [refusalKey(answer)]);
    if (answer?.status !== "saved") return;
    // shortcut: two writes; when the app ends between them the task is there without its block. One command must do both, see the report.
    const node = editor.schema.nodes.homeworkBlock.create({ taskId: answer.id });
    const { line } = ask;
    close();
    apply(editor, line === undefined ? place(node) : placeOver(node, line));
  }
</script>

<At box={ask.box} label={t("editor.homework")} onclose={() => note.ask === ask && (note.ask = undefined)}>
  <form data-draft={title.trim() ? "" : undefined} onsubmit={save}>
    <input data-first bind:value={title} aria-label={t("tasks.field.title")} placeholder={t("tasks.field.title")} autocomplete="off" aria-invalid={problems.length ? true : undefined} oninput={() => (problems = [])} />
    {#if problems.length}<p role="alert">{problems.map((key) => t(key)).join(" ")}</p>{/if}
    <div class="row">
      <SubjectPicker {subjects} value={subjectId} onpick={(id) => (subjectId = id)} />
      <DuePicker {due} {subjectId} onpick={(choice) => (picked = choice)} />
      <Popover label={t("tasks.filter.type")} role="menu">
        {#snippet trigger(attributes)}<Chip icon="tasks" {...attributes} aria-label="{t('tasks.filter.type')}: {kindName('tasks.kind', kind)}">{kindName("tasks.kind", kind)}</Chip>{/snippet}
        {#snippet children(close)}{#each ["homework", "assignment", "todo"] as name (name)}<MenuItem checked={name === kind} onpick={() => { close(); kind = name; }}>{kindName("tasks.kind", name)}</MenuItem>{/each}{/snippet}
      </Popover>
      <span class="grow"></span>
      <Button kind="primary" type="submit" lang={langOf("tasks.add")}>{t("tasks.add")}</Button>
    </div>
  </form>
</At>

<style>
  form { width: min(540px, calc(100vw - 40px)); padding: 6px 8px; display: grid; gap: 10px; }
  input { width: 100%; height: 36px; padding: 0 11px; border: 1px solid var(--edge); border-radius: 10px; background: var(--card); font-weight: 600; }
  input:focus-visible { outline-offset: 0; }
  input[aria-invalid] { border-color: var(--red); }
  p { color: var(--red); font-size: 12px; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
</style>
