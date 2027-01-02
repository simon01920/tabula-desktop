// One row of the cue column. The question and the notes are ProseMirror's; the buttons around them are only for looking.
import type { NodeViewRenderer } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";
import type { Decoration } from "@tiptap/pm/view";
import { langOf, t } from "../../../i18n/index.svelte";
import { motionNow } from "../../../shell/motion.svelte";
import { flip, recall, type Shown } from "./cue.ts";
import "./cue.css";

const make = (tag: string, name: string) => Object.assign(document.createElement(tag), { className: name });
function say(element: HTMLElement, key: string) {
  element.textContent = t(key);
  element.lang = langOf(key) ?? "";
  if (!element.lang) element.removeAttribute("lang");
}

export const cueView: NodeViewRenderer = ({ node, view, getPos, decorations }) => {
  const dom = make("div", "cue");
  const bar = make("div", "cue-bar");
  const grid = make("div", "cue-grid");
  const contentDOM = make("div", "cue-parts");
  const eye = make("button", "cue-eye") as HTMLButtonElement;
  dom.setAttribute("role", "group");
  dom.setAttribute("aria-label", t("editor.block.cueBlock"));
  bar.setAttribute("role", "group");
  bar.setAttribute("aria-label", t("editor.cue.group"));
  const press = (button: HTMLButtonElement, run: (pos: number) => void) => {
    button.type = "button";
    // The focus stays where it was.
    button.onmousedown = (event) => event.preventDefault();
    button.onclick = () => {
      const pos = getPos();
      if (pos !== undefined) run(pos);
    };
  };
  const [all, hide] = (["editor.cue.all", "editor.cue.hide"] as const).map((key, index) => {
    const button = make("button", "") as HTMLButtonElement;
    say(button, key);
    press(button, (pos) => recall(view, pos, index === 1));
    bar.append(button);
    return button;
  });
  press(eye, (pos) => flip(view, pos));
  bar.contentEditable = "false";
  eye.contentEditable = "false";
  grid.append(contentDOM, eye);
  dom.append(bar, grid);

  let mark: Shown["mark"];
  const draw = (row: Node, decorations: readonly Decoration[]) => {
    const shown = decorations.map((item) => item.spec as Partial<Shown>).find((spec) => "first" in spec) as Shown | undefined;
    if (!shown) return;
    dom.classList.toggle("cue-first", shown.first);
    dom.classList.toggle("cue-last", shown.last);
    bar.hidden = !shown.first;
    all.setAttribute("aria-pressed", String(!shown.recall));
    hide.setAttribute("aria-pressed", String(shown.recall));
    eye.hidden = !shown.mark;
    dom.dataset.answer = shown.mark ?? "";
    if (shown.mark) {
      const key = shown.mark === "hidden" ? "editor.cue.show" : "editor.cue.close";
      say(eye, key);
      eye.setAttribute("aria-label", t(`${key}.to`, row.child(0).textContent || t("editor.cue.question")));
    }
    if (mark === "hidden" && shown.mark !== "hidden") {
      const duration = { default: 200, faster: 120, none: 0 }[motionNow()];
      if (duration) contentDOM.querySelector(".cue-notes")?.animate([{ opacity: 0 }, { opacity: 1 }], { duration, easing: "ease" });
    }
    mark = shown.mark;
  };
  // The notes are not in the page yet; their class comes from the same decorations.
  draw(node, decorations);

  return {
    dom,
    contentDOM,
    stopEvent: (event) => !!(event.target as Element).closest?.("button"),
    ignoreMutation: (mutation) => mutation.type !== "selection" && !contentDOM.contains(mutation.target),
    update(next, decorations) {
      if (next.type !== node.type) return false;
      draw(next, decorations);
      return true;
    },
  };
};
