// A note that must not be edited here (EDITOR §8 H1, ADR-0003): drawn straight from what Rust read. No editor and no Yjs document, so
// there is nothing that could write.
import katex from "katex";
import { captionOf } from "./embed.ts";
import { mathOptions, nameOf } from "./schema.ts";
import type { Stored } from "./store.ts";

type Options = { /** The card of a website. */ embed: (attrs: Record<string, unknown>) => HTMLElement; words: (key: string) => string; /** Node names this build knows. */ known: (name: string) => boolean };
const TAGS: Record<string, string> = { paragraph: "p", bulletList: "ul", orderedList: "ol", listItem: "li", blockquote: "blockquote", horizontalRule: "hr", hardBreak: "br", details: "details", detailsSummary: "summary", detailsContent: "div", tableRow: "tr", tableHeader: "th", tableCell: "td" };
const MARKS: Record<string, string> = { bold: "strong", italic: "em", underline: "u", strike: "s", code: "code", superscript: "sup", subscript: "sub", highlight: "mark", textStyle: "span", link: "span" };

export function render(content: Stored[], options: Options): DocumentFragment {
  const all = document.createDocumentFragment();
  for (const node of content) all.append(draw(node, options, 0));
  return all;
}
const plain = (node: Stored): string => ("type" in node ? node.content.map(plain).join(node.content.some((item) => "type" in item) ? "\n" : "") : (node.text ?? ""));
const make = (tag: string, name = "", ...children: (Node | string)[]) => {
  const element = document.createElement(tag);
  if (name) element.className = name;
  element.append(...children);
  return element;
};

function draw(node: Stored, options: Options, depth: number): Node {
  if (!("type" in node)) {
    let element: Node = document.createTextNode(node.text ?? "");
    for (const [name, attrs] of Object.entries(node.marks)) {
      const tag = MARKS[nameOf(name)];
      if (!tag) continue;
      const mark = make(tag, "", element);
      const color = (attrs as { color?: unknown } | null)?.color;
      if (typeof color === "string") mark.dataset.color = color;
      element = mark;
    }
    return element;
  }
  const { type, attrs } = node;
  // Deeper than anything a person writes: what is left is shown as words.
  const inside = depth > 60 ? [document.createTextNode(plain(node))] : node.content.map((item) => draw(item, options, depth + 1));
  if (type === "heading") return make(`h${[1, 2, 3].includes(Number(attrs.level)) ? attrs.level : 1}`, "", ...inside);
  if (type === "codeBlock") return make("pre", "", make("code", "", ...inside));
  if (type === "table") return make("table", "", make("tbody", "", ...inside));
  if (type === "taskList") {
    const list = make("ul", "", ...inside);
    list.dataset.type = "taskList";
    return list;
  }
  if (type === "taskItem") {
    const box = document.createElement("input");
    Object.assign(box, { type: "checkbox", checked: attrs.checked === true, disabled: true });
    const item = make("li", "", make("label", "", box), make("div", "", ...inside));
    item.dataset.checked = String(attrs.checked === true);
    return item;
  }
  if (type === "callout") return make("div", "callout", make("div", "body", ...inside));
  if (type === "inlineMath" || type === "blockMath") {
    const holder = make(type === "blockMath" ? "div" : "span");
    try {
      katex.render(String(attrs.latex ?? ""), holder, { ...mathOptions, displayMode: type === "blockMath" });
    } catch {
      holder.textContent = String(attrs.latex);
    }
    return holder;
  }
  if (type === "cueBlock") return make("div", "cue cue-first cue-last", make("div", "cue-grid", ...inside));
  if (type === "cuePrompt" || type === "cueNotes") return make("div", type === "cuePrompt" ? "cue-prompt" : "cue-notes", ...inside);
  if (TAGS[type]) {
    const element = make(TAGS[type], "", ...inside);
    for (const span of ["colspan", "rowspan"]) if (Number(attrs[span]) > 1 && type.startsWith("table")) element.setAttribute(span, String(Math.min(1_000, Number(attrs[span]))));
    if (type === "orderedList" && Number.isInteger(attrs.start)) element.setAttribute("start", String(attrs.start));
    return element;
  }
  if (type === "embedBlock") return options.embed(attrs);
  const isKnown = options.known(type);
  if (type === "lessonChip" || type === "pageChip") {
    // The link to a page is an `a` without an address: NotePage.svelte gives it its title and address once they are known.
    const chip = make(type === "pageChip" ? "a" : "span", "note-chip", options.words(`editor.block.${type}`));
    if (type === "pageChip" && attrs.pageId) chip.dataset.page = String(attrs.pageId);
    return chip;
  }
  return make("div", "card", make("div", "words", make("span", "name", options.words(isKnown ? `editor.block.${type}` : "editor.block.unknown")), ...(isKnown ? inside : [plain(node)]), ...(type === "image" && captionOf(attrs.caption) ? [make("span", "line", captionOf(attrs.caption))] : [])));
}
