<script lang="ts">
  /* eslint-disable svelte/no-navigation-without-resolve -- `pageHref` answers resolved addresses */
  import { goto } from "$app/navigation";
  import type { PageView } from "../bindings/PageView";
  import { page as pageOfId } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import SubjectTile from "../ui/SubjectTile.svelte";
  import { pageHref } from "../views/pageActions.svelte";
  import type { Note } from "./note.svelte.ts";
  import { pageOf } from "./page-links.ts";

  /** The link itself: the note holds only the page's ID, its title and emblem are read live. */
  let { note, id }: { note: Note; id: string | null } = $props();
  const listed = $derived(pageOf(note.pages, id));
  /** What the list of pages does not have: one that was just made, one in the trash, one that is not there. */
  let other = $state.raw<{ page?: PageView; gone?: "deleted" | "missing" }>({});
  $effect(() => {
    if (!id || !note.pages || listed) return;
    pageOfId(id).then(
      ({ page, isDeleted }) => (other = isDeleted ? { gone: "deleted" } : { page }),
      () => (other = { gone: "missing" }),
    );
  });
  const page = $derived(listed ?? other.page);
  /** A chip without an ID is a valid one too: it names no page. */
  const gone = $derived(!id ? "missing" : !listed && other.gone);
  const subject = $derived(note.subjects.find((item) => item.id === page?.subjectId));
  const name = $derived(gone ? t(`editor.pagelink.${gone}`) : page ? page.title.trim() || t("editor.untitled") : "…");

  /** By the page's own spelling of its ID, which the sidebar and the page compare with. */
  const href = $derived(page && pageHref(page.id));
  function open(event: MouseEvent) {
    event.preventDefault();
    if (href) void goto(href);
  }
</script>

{#if gone}
  <span class="note-chip gone" lang={langOf(`editor.pagelink.${gone}`)}><Icon name="page" size={14} /><s>{name}</s></span>
{:else}
  <a class="note-chip" {href} tabindex="-1" draggable="false" onclick={open}>{#if subject}<SubjectTile {subject} size={14} />{:else}<Icon name="page" size={14} />{/if}<span>{name}</span></a>
{/if}
