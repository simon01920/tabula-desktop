// How the blocks that are not plain text are drawn. Plain DOM, so that a note with many of them stays light; only homework is a component.
import type { NodeViewRenderer } from "@tiptap/core";
import { DOMSerializer, type Node } from "@tiptap/pm/model";
import { mount, unmount } from "svelte";
import { langOf, t } from "../i18n/index.svelte";
import { icons, type IconName } from "../ui/icons";
import { captionOf, embedOf } from "./embed.ts";
import HomeworkCard from "./HomeworkCard.svelte";
import { CHIPS, RESERVED } from "./schema.ts";
import type { NoteStore } from "./store.ts";

const make = (tag: string, name: string, ...content: (globalThis.Node | string)[]) => {
  const element = document.createElement(tag);
  element.className = name;
  element.append(...content);
  return element;
};
function icon(name: IconName) {
  const holder = document.createElement("template");
  holder.innerHTML = `<svg viewBox="0 0 24 24" width="20" height="20" stroke-width="1.75" aria-hidden="true">${icons[name]}</svg>`; // constants from icons.ts
  return holder.content.firstElementChild!;
}
const words = (key: string, name = "") => {
  const element = make("span", name, t(key));
  const lang = langOf(key);
  if (lang) element.lang = lang;
  return element;
};
/** Nothing in a card is text of the note: what the browser does in it is not looked at, and only other content draws it again. */
const still = (dom: HTMLElement, first: Node, destroy?: () => void) => ({
  dom,
  destroy,
  ignoreMutation: () => true,
  update: (next: Node) => next.type === first.type && next.content.eq(first.content) && Object.keys(next.attrs).every((key) => key === "blockId" || next.attrs[key] === first.attrs[key]),
});
/** The blocks inside a card, to read. */
function inside(node: Node) {
  if (!node.content.size) return [];
  const holder = make("div", "inside", DOMSerializer.fromSchema(node.type.schema).serializeFragment(node.content));
  for (const box of holder.querySelectorAll<HTMLInputElement>("input")) {
    box.disabled = true;
    box.setAttribute("aria-label", box.closest("li")?.textContent || t("editor.block.taskItem"));
  }
  return [holder];
}

const signs: Partial<Record<string, IconName>> = { examLink: "exams", flashcardBlock: "flashcards", quizBlock: "checklist", mindMapBlock: "board", aiPageBlock: "page", audioBlock: "file", recordingBlock: "clock", documentBlock: "page", inkBlock: "edit", cueBlock: "preview" };
const reserved = (name: string): NodeViewRenderer => ({ node }) => {
  const card = make("div", "card", icon(signs[name] ?? "page"), make("div", "words", words(`editor.block.${name}`, "name"), words("editor.block.newer", "line"), ...inside(node)));
  card.setAttribute("role", "group");
  card.setAttribute("aria-label", t(`editor.block.${name}`));
  return still(card, node);
};
const chip = (name: string): NodeViewRenderer => ({ node }) => still(make("span", "note-chip", icon(name === "lessonChip" ? "clock" : "page"), words(`editor.block.${name}`)), node);

const symbols: Record<string, IconName> = { note: "callout", definition: "quote", formula: "formula", "exam-tip": "exams", warning: "warning" };
const callout: NodeViewRenderer = ({ node }) => {
  const dom = make("div", "callout");
  const sign = make("div", "sign");
  sign.contentEditable = "false";
  const contentDOM = make("div", "body");
  dom.setAttribute("role", "note");
  dom.append(sign, contentDOM);
  let shown: string;
  const draw = (kind: string) => {
    shown = kind;
    const known = symbols[kind] ? kind : "note";
    dom.setAttribute("aria-label", t(`editor.callout.${known}`));
    // Never by the symbol alone; the plain note needs no word.
    sign.replaceChildren(icon(symbols[known]), ...(known === "note" ? [] : [words(`editor.callout.${known}`)]));
  };
  draw(node.attrs.kind);
  return {
    dom,
    contentDOM,
    ignoreMutation: (mutation) => mutation.type !== "selection" && !contentDOM.contains(mutation.target),
    update(next) {
      if (next.type !== node.type) return false;
      if (next.attrs.kind !== shown) draw(next.attrs.kind);
      return true;
    },
  };
};

/** The card of a website; one whose address cannot be used shows what is stored. */
export function embedCard(attrs: Record<string, unknown>, open: (address: string) => void): HTMLElement {
  const embed = embedOf(attrs);
  if (!embed) {
    const address = make("span", "line", String(attrs.url ?? ""));
    const copy = make("button", "link", words("editor.embed.copy")) as HTMLButtonElement;
    copy.type = "button";
    copy.onclick = () => void navigator.clipboard.writeText(address.textContent ?? "").catch(() => {});
    return make("div", "card", icon("warning"), make("div", "words", words("editor.embed.broken", "name"), address), ...(address.textContent ? [copy] : []));
  }
  const { href, host, title, isVideo } = embed;
  const card = make("button", "card site", icon(isVideo ? "play" : "globe"), make("div", "words", make("span", "name", title), ...(title === host ? [] : [make("span", "line", host)]))) as HTMLButtonElement;
  card.type = "button";
  // By keyboard the block is selected, then Enter: Tab goes on through the text.
  card.tabIndex = -1;
  card.dataset.tip = href;
  card.setAttribute("aria-label", `${t(isVideo ? "editor.embed.video" : "editor.block.embedBlock")}: ${title}${title === host ? "" : `, ${host}`}. ${t("editor.embed.open")}`);
  card.onclick = () => open(href);
  return card;
}

export function views(store: NoteStore, open: (address: string) => void): Record<string, NodeViewRenderer> {
  /** Only the ID is in the note. A file that is not here keeps its place, with its name when that is known (H7). */
  const attachment = (isImage: boolean): NodeViewRenderer => ({ node }) => {
    const { attachmentId, alt, width, textAlign } = node.attrs;
    const caption = isImage && captionOf(node.attrs.caption);
    const dom = make("div", isImage ? "picture" : "file");
    if (textAlign) dom.dataset.align = textAlign;
    const kind = t(isImage ? "editor.block.image" : "editor.block.fileAttachment");
    let isLive = true;
    const show = (element: HTMLElement) => dom.replaceChildren(element, ...(caption ? [make("div", "caption", caption)] : []));
    const card = (name: string, line: string) => show(make("div", "card", icon(isImage ? "image" : "file"), make("div", "words", make("span", "name", name), words(line, "line"))));
    async function read() {
      try {
        const record = attachmentId ? await store.attachment(attachmentId) : null;
        if (!isLive) return;
        if (!record) return card(alt || kind, "editor.file.missing");
        if (!isImage) return card(record.name, "editor.block.fileAttachment");
        if (!record.url) return card(record.name, "editor.file.elsewhere");
        const image = document.createElement("img");
        image.alt = alt ?? "";
        image.onerror = () => isLive && card(record.name, "editor.file.elsewhere");
        image.src = record.url;
        if (width) image.style.width = `${Math.min(100, Math.max(10, width))}%`;
        show(image);
      } catch {
        if (!isLive) return;
        card(alt || kind, "editor.file.failed");
        const again = make("button", "link", words("editor.file.again")) as HTMLButtonElement;
        again.type = "button";
        again.onclick = read;
        dom.firstElementChild!.append(again);
      }
    }
    void read();
    return still(dom, node, () => (isLive = false));
  };
  const homework: NodeViewRenderer = ({ node }) => {
    const dom = make("div", "homework");
    const app = mount(HomeworkCard, { target: dom, props: { id: node.attrs.taskId } });
    return {
      ...still(make("div", "homework-holder", dom, ...inside(node)), node, () => void unmount(app)),
      stopEvent: (event) => !/^dr[ao]/.test(event.type) && !!(event.target as Element).closest?.("input, a, button"),
    };
  };
  return {
    callout,
    homeworkBlock: homework,
    image: attachment(true),
    fileAttachment: attachment(false),
    embedBlock: ({ node }) => ({
      ...still(make("div", "embed", embedCard(node.attrs, open)), node),
      stopEvent: (event) => !/^(dr[ao]|mousedown)/.test(event.type) && !!(event.target as Element).closest?.("button"),
    }),
    pageBreak: ({ node }) => still(make("div", "page-break", words("editor.block.pageBreak")), node),
    ...Object.fromEntries(RESERVED.map((name) => [name, reserved(name)])),
    ...Object.fromEntries(CHIPS.map((name) => [name, chip(name)])),
  };
}
