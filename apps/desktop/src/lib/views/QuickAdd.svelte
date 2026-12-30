<script module lang="ts">
  import type { DueInput } from "../bindings/DueInput";
  /** What the student chose already; the rest is guessed from what they type. */
  export type Choice = { subjectId?: string | null; due?: DueInput; kind?: string };
</script>

<script lang="ts">
  import type { FieldError } from "../bindings/FieldError";
  import type { SubjectView } from "../bindings/SubjectView";
  import { createTask } from "../commands";
  import { kindName, langOf, t } from "../i18n/index.svelte";
  import { shell } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Chip from "../ui/Chip.svelte";
  import Icon from "../ui/Icon.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import Popover from "../ui/Popover.svelte";
  import DuePicker from "./DuePicker.svelte";
  import { addDays } from "./format";
  import { load } from "./load.svelte";
  import { guessSubject } from "./logic";
  import { nextLessons } from "./next";
  import { planner, problemKey, refusalKey } from "./planner.svelte";
  import SubjectPicker from "./SubjectPicker.svelte";

  let { subjects, timetableId, onadded }: { subjects: SubjectView[]; timetableId: string | null; onadded: (id: string) => void } = $props();
  let title = $state("");
  let picked = $state.raw<Choice>({});
  let isOpen = $state(false);
  let busy = false;
  let problems = $state.raw<string[]>([]);
  let input: HTMLInputElement;

  const today = $derived(shell.day.data?.date ?? "");
  const now = $derived(shell.day.data?.now ?? 0);
  const subjectId = $derived(picked.subjectId !== undefined ? picked.subjectId : (guessSubject(title, subjects)?.id ?? null));
  const next = load(async () => (subjectId && today ? (await nextLessons(subjectId, now, today)).length > 0 : false), 60_000);
  // As the mobile quick entry starts: homework for the next lesson; without a subject a to-do for tomorrow.
  const due = $derived<DueInput>(picked.due ?? (subjectId && next.data ? { kind: "nextLesson" } : today ? { kind: "date", date: addDays(today, 1) } : { kind: "none" }));
  const kind = $derived(picked.kind ?? (subjectId ? "homework" : "todo"));

  /** Opens the line, with these choices made. */
  export function open(choice: Choice = {}) {
    picked = { ...picked, ...choice };
    isOpen = true;
    input.focus();
    input.scrollIntoView({ block: "nearest" });
  }
  function close() {
    [title, picked, problems, isOpen] = ["", {}, [], false];
  }
  async function add(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    busy = true;
    const answer = await planner.save(() =>
      createTask({ title, kind, subjectId, timetableId: subjectId ? timetableId : null, due, priority: "normal", notes: null, subtasks: [], repeat: null }),
    );
    busy = false;
    if (answer?.status === "saved") {
      [title, picked, problems] = ["", {}, []];
      onadded(answer.id);
    } else if (answer?.status === "refused") problems = answer.fields.length ? answer.fields.map((item: FieldError) => problemKey(item.problem)) : [refusalKey(answer)];
    input.focus();
  }
  function onfocusout(event: FocusEvent & { currentTarget: HTMLElement }) {
    // Nothing typed and nothing chosen: back to one line. What was begun stays.
    if (!title && !Object.keys(picked).length && !event.currentTarget.contains(event.relatedTarget as Node | null)) close();
  }
  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape" || !isOpen || document.querySelector("[popover=auto]:popover-open")) return;
    event.stopPropagation();
    close();
    input.blur();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Escape puts the form away) -->
<form class={{ open: isOpen }} data-draft={title.trim() ? "" : undefined} onsubmit={add} {onfocusout} {onkeydown} onfocusin={() => (isOpen = true)}>
  <div class="line">
    <Icon name="plus" />
    <input bind:this={input} bind:value={title} aria-label={t("tasks.new")} placeholder={t("tasks.new")} lang={langOf("tasks.new")} autocomplete="off" aria-invalid={problems.length ? true : undefined} aria-describedby={problems.length ? "quick-problem" : undefined} />
  </div>
  {#if problems.length}<p id="quick-problem" role="alert"><Icon name="warning" size={14} />{problems.map((key) => t(key)).join(" ")}</p>{/if}
  {#if isOpen}
    <div class="chips">
      <SubjectPicker {subjects} value={subjectId} onpick={(id) => (picked = { ...picked, subjectId: id })} />
      <DuePicker {due} {subjectId} onpick={(choice) => (picked = { ...picked, due: choice })} />
      <Popover label={t("tasks.filter.type")} role="menu">
        {#snippet trigger(attributes)}<Chip icon="tasks" {...attributes} aria-label="{t('tasks.filter.type')}: {kindName('tasks.kind', kind)}">{kindName("tasks.kind", kind)}</Chip>{/snippet}
        {#snippet children(close)}{#each ["homework", "assignment", "todo"] as name (name)}<MenuItem checked={name === kind} onpick={() => { close(); picked = { ...picked, kind: name }; }}>{kindName("tasks.kind", name)}</MenuItem>{/each}{/snippet}
      </Popover>
      <span class="grow"></span>
      <Button kind="primary" type="submit" lang={langOf("tasks.add")}>{t("tasks.add")}</Button>
    </div>
  {/if}
</form>

<style>
  form { background: var(--card); border-radius: 18px; padding: 11px 11px 11px 15px; box-shadow: 0 0 0 1px var(--line), var(--lift); }
  .open { box-shadow: 0 0 0 2px var(--ink), var(--lift); }
  .line { display: flex; align-items: center; gap: 11px; color: var(--pencil); }
  .open .line { color: var(--ink); }
  input { border: 0; background: none; outline: 0; font-size: 15px; width: 100%; min-width: 0; color: var(--text); caret-color: var(--ink); }
  input::placeholder { color: var(--pencil); opacity: 1; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: 10px; padding-left: 27px; }
  p { display: flex; align-items: center; gap: 6px; margin: 6px 0 0 27px; font-size: 12px; color: var(--red); }
  @media (max-width: 599px) { .chips { padding-left: 0; } }
</style>
