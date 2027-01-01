// Focus mode (docs/specs/EDITOR.md §2.1): the chrome steps back around the open note. The look is in focus.css.
import { langOf, t } from "../i18n/index.svelte";
import { motionNow } from "../shell/motion.svelte";
import { planner } from "../views/planner.svelte";

export const focusMode = $state({ isOn: false });

export function setFocusMode(isOn: boolean) {
  if (isOn === focusMode.isOn) return;
  focusMode.isOn = isOn;
  const root = document.documentElement;
  // The room of the side panels stays: the text does not move.
  if (isOn) {
    // Started from the panel, which goes: the keyboard goes to the text.
    if (document.activeElement?.closest('[data-region="sidebar"], [data-region="inspector"], header [data-toggle], header [data-bar]')) document.querySelector<HTMLElement>(".ProseMirror")?.focus();
    root.dataset.focus = motionNow() === "none" ? "still" : "moving";
  } else delete root.dataset.focus;
  planner.toast = isOn ? { text: t("formats.focus.on"), lang: langOf("formats.focus.on") } : undefined;
}
