// A note as one HTML file (docs/specs/EDITOR.md §7.4): pictures inside, no script, nothing loaded from elsewhere.
import type { Node } from "@tiptap/pm/model";
import katex from "katex";
import "katex/contrib/mhchem";
import { safeLink } from "../editor/paste.ts";
import { mathOptions, nameOf } from "../editor/schema.ts";
import type { Facts, Made } from "./export.ts";
import { inSlices, Says } from "./says.ts";

/** The palette of the editor (editor.css), on light paper: text, then fill. */
export const COLOURS: Record<string, [string, string]> = {
  red: ["e5383b", "fbdfe0"], orange: ["f07a13", "fde8d3"], yellow: ["e0b100", "fbf0bf"], green: ["2f9e44", "dcefe0"],
  blue: ["3b6ef0", "dfe7fd"], purple: ["8f4fe0", "ebe0fa"], gray: ["808593", "e8e9ec"],
};
const STYLE = `:root{color-scheme:light}body{margin:0;background:#fff;color:#1c1d22;font:16px/1.55 system-ui,sans-serif;overflow-wrap:anywhere}main{max-width:46rem;margin:0 auto;padding:2rem 1.25rem}
img{max-width:100%;height:auto}figure{margin:1em 0}figcaption,.file{color:#5b5e69;font-size:.9em}pre,code{font-family:ui-monospace,Consolas,monospace;font-size:.92em}pre{white-space:pre-wrap;background:#f4f4f6;padding:.75em 1em;border-radius:6px}
table{border-collapse:collapse;width:100%;margin:1em 0}th,td{border:1px solid #c9cbd2;padding:.35em .6em;vertical-align:top;text-align:left}th{background:#f4f4f6}td>p,th>p{margin:0}
blockquote,aside{margin:1em 0;padding:.1em 1em;border-left:4px solid #c9cbd2}aside{background:#f7f7f9;border-color:#3b6ef0}ul.tasks{list-style:none;padding-left:1.25em}.cue{display:grid;grid-template-columns:1fr 2fr;gap:1em;border-top:1px solid #c9cbd2}summary{font-weight:600}
math{overflow-wrap:normal;word-break:normal;white-space:nowrap}
.break{border-top:1px dashed #c9cbd2}@media print{.break{border:0;break-after:page}}${Object.entries(COLOURS)
  .map(([name, [ink, fill]]) => `span[data-color="${name}"]{color:color-mix(in srgb,#${ink} 45%,#000)}mark[data-color="${name}"],td[data-color="${name}"],th[data-color="${name}"]{background:#${fill}}`)
  .join("")}`;
const escape = (text: string) => text.replace(/[&<>"]/g, (sign) => `&#${sign.charCodeAt(0)};`);
const math = (latex: string, isBlock = false) => katex.renderToString(latex, { ...mathOptions, throwOnError: false, output: "mathml", displayMode: isBlock });
const link = (href: string, inner: string) => `<a href="${escape(href)}">${inner}</a>`;

const TAGS: Record<string, string> = { bold: "strong", italic: "em", underline: "u", strike: "s", code: "code", superscript: "sup", subscript: "sub", highlight: "mark", textStyle: "span" };
function inline(parent: Node, says: Says): string {
  let out = "";
  let href: string | null = null;
  let inner = "";
  const flush = () => {
    out += href ? link(href, inner) : inner;
    inner = "";
  };
  parent.forEach((node) => {
    const wanted = node.marks.find((mark) => nameOf(mark.type.name) === "link")?.attrs.href;
    const address = safeLink(wanted);
    if (wanted && !address) says.lost.add("links");
    if (address !== href) {
      flush();
      href = address;
    }
    let own = node.isText ? escape(node.text!) : node.type.name === "hardBreak" ? "<br>" : node.type.name === "inlineMath" ? math(node.attrs.latex) : escape(says.chip(node));
    for (const mark of node.marks) {
      const tag = TAGS[nameOf(mark.type.name)];
      const colour = mark.attrs.color && COLOURS[mark.attrs.color] ? ` data-color="${mark.attrs.color}"` : "";
      if (mark.attrs.color && !colour) says.lost.add("look");
      if (tag) own = `<${tag}${colour}>${own}</${tag}>`;
    }
    inner += own;
  });
  flush();
  return out;
}
const aligned = (value: unknown) => (value === "center" || value === "right" || value === "left" ? ` style="text-align:${value}"` : "");

function block(node: Node, says: Says): string {
  const { attrs } = node;
  const name = node.type.name;
  const children = () => blocks(node.content.content, says);
  const file = (id: string) => `<p class="file">${escape(says.file(id, name))}</p>`;
  switch (name) {
    case "paragraph":
      return `<p${aligned(attrs.textAlign)}>${inline(node, says) || "<br>"}</p>`;
    case "heading": {
      // h1 is the title of the note.
      const level = Math.min(Math.max(Number(attrs.level) || 1, 1), 3) + 1;
      return `<h${level}${aligned(attrs.textAlign)}>${inline(node, says)}</h${level}>`;
    }
    case "bulletList":
      return `<ul>${children()}</ul>`;
    case "orderedList":
      return `<ol${attrs.start > 1 ? ` start="${Number(attrs.start)}"` : ""}${/^[aAiI]$/.test(attrs.type) ? ` type="${attrs.type}"` : ""}>${children()}</ol>`;
    case "listItem":
      return `<li>${children()}</li>`;
    case "taskList":
      return `<ul class="tasks">${children()}</ul>`;
    case "taskItem":
      return `<li><input type="checkbox" disabled${attrs.checked ? " checked" : ""}> ${children()}</li>`.replace(/> <p>([\s\S]*?)<\/p>/, "> $1");
    case "details":
      return `<details open><summary>${inline(node.child(0), says)}</summary>${blocks(node.child(1).content.content, says)}</details>`;
    case "callout":
      return `<aside><p><strong>${escape(says.callout(attrs.kind))}</strong></p>${children()}</aside>`;
    case "blockquote":
      return `<blockquote>${children()}</blockquote>`;
    case "codeBlock":
      // A line end right after <pre> is dropped by browsers.
      return `<pre><code>${node.textContent.startsWith("\n") ? "\n" : ""}${escape(node.textContent)}</code></pre>`;
    case "blockMath":
      return math(attrs.latex, true);
    case "horizontalRule":
      return "<hr>";
    case "pageBreak":
      return '<div class="break"></div>';
    case "table":
      return `<table>${children()}</table>`;
    case "tableRow":
      return `<tr>${children()}</tr>`;
    case "tableHeader":
    case "tableCell": {
      const tag = name === "tableHeader" ? "th" : "td";
      const span = ["colspan", "rowspan"].map((key) => (attrs[key] > 1 ? ` ${key}="${Number(attrs[key])}"` : "")).join("");
      const width = attrs.colwidth?.[0] && attrs.colspan <= 1 ? `width:${Number(attrs.colwidth[0])}px;` : "";
      const align = /^(left|center|right)$/.test(attrs.align) ? `text-align:${attrs.align}` : "";
      if (attrs.background && !COLOURS[attrs.background]) says.lost.add("look");
      return `<${tag}${span}${COLOURS[attrs.background] ? ` data-color="${attrs.background}"` : ""}${width || align ? ` style="${width}${align}"` : ""}>${children()}</${tag}>`;
    }
    case "image": {
      const picture = says.facts.picture?.(attrs.attachmentId);
      const words = attrs.caption ? `<figcaption>${escape(attrs.caption)}</figcaption>` : "";
      if (!picture) return `<figure><p class="file">${escape([says.file(attrs.attachmentId, name), attrs.alt].filter(Boolean).join(": "))}</p>${words}</figure>`;
      const width = attrs.width ? ` style="width:${Number(attrs.width)}%"` : "";
      return `<figure${aligned(attrs.textAlign)}><img src="${escape(picture.url)}" alt="${escape(attrs.alt ?? "")}"${width}>${words}</figure>`;
    }
    case "fileAttachment":
    case "aiPageBlock":
    case "audioBlock":
      return file(attrs.attachmentId);
    case "recordingBlock":
      return file(attrs.transcriptId);
    case "embedBlock": {
      const { title, href } = says.embed(node);
      return `<p>${href ? `${link(href, escape(title))}<br>${escape(href)}` : escape(title)}</p>`;
    }
    case "homeworkBlock": {
      const { done, title } = says.homework(node);
      return `<ul class="tasks"><li><input type="checkbox" disabled${done ? " checked" : ""}> ${escape(title)}${children()}</li></ul>`;
    }
    case "cueBlock":
      return `<div class="cue"><div><strong>${inline(node.child(0), says)}</strong></div><div>${blocks(node.child(1).content.content, says)}</div></div>`;
    case "mindMapBlock":
      says.lost.add("blocks");
      return node.childCount ? children() : `<p>${escape(says.stand(node))}</p>`;
    default:
      return `<p>${escape(says.stand(node))}</p>${node.isTextblock ? `<p>${inline(node, says)}</p>` : children()}`;
  }
}
const blocks = (nodes: readonly Node[], says: Says): string => nodes.map((node) => block(node, says)).join("\n");

export async function toHtml(doc: Node, facts: Facts): Promise<Made> {
  const says = new Says(doc, facts);
  const title = escape(facts.title ?? "");
  const body = (await inSlices(doc, (node) => block(node, says))).join("\n");
  const data = `<!doctype html>
<html lang="${escape(facts.language ?? "en")}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'">
<title>${title}</title>
<style>${STYLE}</style>
</head>
<body>
<main>
${title && `<h1>${title}</h1>\n`}${body}
</main>
</body>
</html>
`;
  return { data, lost: [...says.lost] };
}
