<script lang="ts">
  import { library, movePage, renamePage } from "../commands";
  import { t } from "../i18n/index.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Field from "../ui/Field.svelte";
  import { rescueFocus } from "./nav";
  import { asked, opened, settled } from "./pageActions.svelte";
  import { family, sortPages } from "./pages.ts";
  import { planner } from "./planner.svelte";

  const value = $derived(asked.value);
  let title = $state("");
  let subjectId = $state("");
  let parentId = $state("");
  let subjects = $state.raw<{ id: string; name: string }[]>([]);
  $effect(() => {
    if (!value) return;
    const { page } = value;
    [title, subjectId, parentId] = [page.title, page.subjectId ?? "", page.parentPageId ?? ""];
    library().then((found) => {
      subjects = found.subjects.filter((item) => item.timetableId === found.activeTimetableId || item.subject.id === page.subjectId).map((item) => item.subject);
    }, planner.fail);
  });
  /** Anything of the subject but the page itself and what is below it. */
  const parents = $derived.by(() => {
    if (!value) return [];
    const own = family(value.all, value.page.id);
    return sortPages(value.all.filter((page) => (page.subjectId ?? "") === subjectId && !own.has(page.id)), "title");
  });
  async function submit() {
    if (!value || !(await settled())) return false;
    const { kind, page } = value;
    const answer = await planner.page(() => (kind === "rename" ? renamePage(page.id, title) : movePage(page.id, subjectId || undefined, parentId || undefined)));
    // A page that moved out of the list takes the focus with it.
    if (kind === "move") rescueFocus(() => document.querySelector<HTMLElement>(`main [data-page="${page.id}"] a, nav [data-row="${page.id}"]`));
    return answer?.status === "saved";
  }
  const close = () => (asked.value = undefined);
</script>

{#if opened.value}
  {#key opened.value}<opened.value.is {...opened.value.props} onclose={() => (opened.value = undefined)} />{/key}
{/if}

{#if value?.kind === "rename"}
  <Dialog title={t("pages.rename")} confirm="edit.save" onsubmit={submit} onclose={close}>
    <Field label="editor.title">{#snippet children(field)}<input {...field} data-first maxlength="300" bind:value={title} />{/snippet}</Field>
  </Dialog>
{:else if value?.kind === "move"}
  <Dialog title={t("pages.move")} confirm="pages.move.confirm" onsubmit={submit} onclose={close}>
    <Field label="pages.move.subject">
      {#snippet children(field)}
        <select {...field} data-first bind:value={subjectId} onchange={() => (parentId = "")}>
          <option value="">{t("today.noSubject")}</option>
          {#each subjects as subject (subject.id)}<option value={subject.id}>{subject.name}</option>{/each}
        </select>
      {/snippet}
    </Field>
    <Field label="pages.move.parent">
      {#snippet children(field)}
        <select {...field} bind:value={parentId}>
          <option value="">{t("pages.move.top")}</option>
          {#each parents as page (page.id)}<option value={page.id}>{page.title.trim() || t("editor.untitled")}</option>{/each}
        </select>
      {/snippet}
    </Field>
  </Dialog>
{/if}
