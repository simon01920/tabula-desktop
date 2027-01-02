// A note as plain text (docs/specs/EDITOR.md §7.4): readable, not a dump.
import type { Node } from "@tiptap/pm/model";
import { TableMap } from "@tiptap/pm/tables";
import { nameOf } from "../editor/schema.ts";
import type { Facts, Made } from "./export.ts";
import { inSlices, Says } from "./says.ts";

function inline(parent: Node, says: Says): string {
  let text = "";
  let href: string | undefined;
  let from = 0;
  const closeLink = () => {
    if (href && text.slice(from) !== href && `mailto:${text.slice(from)}` !== href) text += ` (${href})`;
    href = undefined;
  };
  parent.forEach((node) => {
    const link = node.marks.find((mark) => nameOf(mark.type.name) === "link")?.attrs.href;
    if (link !== href) {
      closeLink();
      href = link;
      from = text.length;
    }
    if (node.marks.some((mark) => !["link", "code"].includes(nameOf(mark.type.name)))) says.lost.add("look");
    if (node.isText) text += node.text;
    else if (node.type.name === "hardBreak") text += "\n";
    else if (node.type.name === "inlineMath") text += node.attrs.latex;
    else text += says.chip(node);
  });
  closeLink();
  return text;
}
const indent = (text: string, first: string) => text.split("\n").map((line, at) => (at ? (line ? " ".repeat(first.length) + line : "") : first + line).trimEnd()).join("\n");

function table(node: Node, says: Says): string {
  const map = TableMap.get(node);
  return Array.from({ length: map.height }, (_, row) =>
    Array.from({ length: map.width }, (_, column) => {
      const at = map.map[row * map.width + column];
      if (!at) return "";
      const cell = node.nodeAt(at)!;
      const rect = map.findCell(at);
      if (rect.left !== column || rect.top !== row) {
        says.lost.add("tables"); // merged cells
        return "";
      }
      const text = blocks(cell.content.content, says).trim();
      if (text.includes("\n")) says.lost.add("tables");
      return text.replace(/\n+/g, " / ");
    }).join(" | "),
  ).join("\n");
}
function block(node: Node, says: Says): string {
  const { attrs } = node;
  const name = node.type.name;
  if (attrs.textAlign) says.lost.add("look");
  switch (name) {
    case "paragraph":
    case "heading":
      return inline(node, says);
    case "bulletList":
    case "orderedList":
    case "taskList":
      if (attrs.type && attrs.type !== "1") says.lost.add("look");
      return node.content.content
        .map((item, at) => {
          const marker = name === "orderedList" ? `${(attrs.start ?? 1) + at}. ` : name === "taskList" ? (item.attrs.checked ? "[x] " : "[ ] ") : "- ";
          return indent(item.content.content.map((child) => block(child, says)).join("\n"), marker);
        })
        .join("\n");
    case "details":
      says.lost.add("look"); // it no longer folds
      return [inline(node.child(0), says), indent(blocks(node.child(1).content.content, says), "  ")].join("\n");
    case "callout":
      return `${says.callout(attrs.kind)}:\n${indent(blocks(node.content.content, says), "  ")}`;
    case "blockquote":
      return blocks(node.content.content, says).replace(/^/gm, "> ").replace(/ +$/gm, "");
    case "codeBlock":
      return node.textContent;
    case "blockMath":
      return attrs.latex;
    case "horizontalRule":
    case "pageBreak":
      return "----------";
    case "table":
      return table(node, says);
    case "image": {
      const words = [attrs.alt, attrs.caption].filter(Boolean).join(". ");
      return [says.file(attrs.attachmentId, name), words].filter(Boolean).join(": ");
    }
    case "fileAttachment":
    case "aiPageBlock":
    case "audioBlock":
      return says.file(attrs.attachmentId, name);
    case "recordingBlock":
      return says.file(attrs.transcriptId, name);
    case "embedBlock": {
      const { title, href } = says.embed(node);
      return href ? `${title} (${href})` : title;
    }
    case "homeworkBlock": {
      const { done, title } = says.homework(node);
      const notes = blocks(node.content.content, says);
      return indent(notes ? `${title}\n${notes}` : title, done ? "[x] " : "[ ] ");
    }
    case "cueBlock":
      says.lost.add("look"); // the two columns
      return [inline(node.child(0), says), blocks(node.child(1).content.content, says)].filter(Boolean).join("\n");
    case "mindMapBlock":
      says.lost.add("blocks");
      return node.childCount ? blocks(node.content.content, says) : says.stand(node);
    default:
      return [says.stand(node), node.isTextblock ? inline(node, says) : blocks(node.content.content, says)].filter(Boolean).join("\n");
  }
}
const blocks = (nodes: readonly Node[], says: Says): string => nodes.map((node) => block(node, says)).join("\n\n");

export async function toText(doc: Node, facts: Facts): Promise<Made> {
  const says = new Says(doc, facts);
  const body = (await inSlices(doc, (node) => block(node, says))).join("\n\n").trimEnd();
  return { data: `${[facts.title, body].filter(Boolean).join("\n\n")}\n`, lost: [...says.lost] };
}
