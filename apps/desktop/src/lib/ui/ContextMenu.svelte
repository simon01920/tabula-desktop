<script lang="ts">
  import { beforeNavigate } from "$app/navigation";
  import { langOf, t } from "../i18n/index.svelte";
  import { planner } from "../views/planner.svelte";
  import Commands from "./Commands.svelte";
  import { answer, isTextField, listed, type Command } from "./offers";
  import Popover from "./Popover.svelte";

  /** The one handler of the window: the web view's own menu is never shown. */
  let popover = $state<Popover>();
  let commands = $state.raw<Command[]>([]);
  let asked = 0;
  let thing = $state<string>();
  // A menu that is still being asked for, or open, belongs to the view that is left.
  beforeNavigate(() => {
    asked++;
    popover?.hide();
  });

  async function oncontextmenu(event: MouseEvent) {
    const turn = ++asked;
    // The note's text, and what lies in it, have menus of their own.
    if (event.defaultPrevented) return popover?.hide();
    const target = event.target as Element;
    if (isTextField(target)) return;
    event.preventDefault();
    const get = answer(target, document.querySelector("dialog[open]"));
    if (!get) return popover?.hide();
    // From the keyboard there is no pointer: the menu stands at the element.
    const box = target.getBoundingClientRect();
    const at = event.button === 2 ? { x: event.clientX, y: event.clientY } : { x: box.left + Math.min(24, box.width / 2), y: Math.min(box.bottom, innerHeight - 8) + 4 };
    try {
      const some = await get();
      const found = listed(some);
      // Nothing that works is no menu: the thing's own tooltip says why.
      if (turn !== asked || found.every((item) => item.reason)) return;
      popover?.hide();
      [commands, thing] = [found, some.of];
      popover?.openAt(at.x, at.y);
    } catch (error) {
      planner.fail(error as Parameters<typeof planner.fail>[0]);
    }
  }
</script>

<svelte:window {oncontextmenu} />

<Popover bind:this={popover} label={thing ? t("pages.actions", thing) : t("tasks.actions")} lang={langOf(thing ? "pages.actions" : "tasks.actions")} role="menu" width={232}>
  {#snippet children(close)}<Commands {commands} {close} />{/snippet}
</Popover>
