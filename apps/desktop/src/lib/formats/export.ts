// A note as Markdown (docs/specs/EDITOR.md §7.2). What Markdown cannot say is written as a readable line and counted in `lost`.
import { DOMSerializer, Fragment, type Mark, type Node } from "@tiptap/pm/model";
import { embedOf } from "../editor/embed.ts";
import { nameOf, RESERVED } from "../editor/schema.ts";
import { inline as readBack } from "./import.ts";
import { lexInline } from "./lex.ts";

/** What only storage knows. Every lookup may fail: the line then holds the name of the block. */
export type Facts = {
  /** `t` of the interface. */
  word: (key: string, ...args: string[]) => string;
  task?: (id: string) => { title: string; done: boolean; due?: string } | undefined;
  exam?: (id: string) => string | undefined;
  lesson?: (id: string) => string | undefined;
  page?: (id: string) => string | undefined;
  /** The name of the file of an attachment. Undefined: not on this computer. */
  file?: (id: string) => string | undefined;
  /** Where the files of the note go, beside it. */
  folder?: string;
  /** For a file that holds the title and its pictures itself. */
  title?: string;
  language?: string;
  /** As a data address; Word also needs the size in pixels. Undefined: cannot be put in. */
  picture?: (id: string) => Picture | undefined;
};
export type Picture = { url: string; width?: number; height?: number };
/** What a format makes of a note. `files` go into a folder beside it. `isBase64`: the text is bytes, packed already. */
export type Made = { data: string | Uint8Array<ArrayBuffer>; isBase64?: boolean; files?: Exported["files"]; lost: Lost[] };
/** `formats.lost.*` in the catalogue. */
export type Lost = "look" | "school" | "blocks" | "files" | "empty" | "tables" | "ai" | "formulas" | "attached" | "folding" | "live" | "small" | "links" | "targets";
export type Exported = { text: string; files: { id: string; name: string }[]; lost: Lost[] };

/** Signs that would be read as Markdown, wherever they stand. */
export const escape = (text: string) =>
  text
    .replace(/[\\`*_[\]<~$]/g, "\\$&")
    .replace(/&(?=#?\w+;)/g, "\\&")
    .replace(/=(?==)|(?<==)=/g, "\\=")
    // Text that is no link must not become one.
    .replace(/(https?|mailto|ftp):/gi, "$1\\:")
    .replace(/\bwww\./gi, (found) => `${found.slice(0, 3)}\\.`)
    .replace(/(?<=[\w.+-])@(?=[\w-]+\.)/g, "\\@");
/** Signs that make a block when they start a line. */
const startOfLine = (line: string) => line.replace(/^[ \t]/, (space) => `&#${space.charCodeAt(0)};`).replace(/^(\s*)([#>+|-])/, "$1\\$2").replace(/^(\s*\d{1,9})([.)])(?=\s|$)/, "$1\\$2");

/** From the outside in. */
const ORDER = ["link", "underline", "superscript", "subscript", "highlight", "strike", "bold", "italic"];
const TAGGED: Record<string, [string, string]> = { bold: ["<strong>", "</strong>"], italic: ["<em>", "</em>"], strike: ["<s>", "</s>"] };
/** Beyond it the check would cost too much, and the tags are always right. */
const CHECKED = 5_000;
const SIGNS: Record<string, [string, string]> = { underline: ["<u>", "</u>"], superscript: ["<sup>", "</sup>"], subscript: ["<sub>", "</sub>"], highlight: ["==", "=="], strike: ["~~", "~~"], bold: ["**", "**"], italic: ["*", "*"] };
const destination = (address: string) => `<${address.replace(/[<>\n]/g, encodeURIComponent)}>`;

/** The emphasised characters, and what each has: what a trip must not change. */
function emphasis(runs: { text?: string; marks: string[] }[]): string {
  return runs
    .flatMap(({ text = "", marks }) => {
      const own = ["bold", "italic", "strike"].filter((name) => marks.includes(name)).join();
      return own ? [...text.replace(/\s/g, "")].map((sign) => sign + own) : [];
    })
    .join(" ");
}
function inline(parent: Node, out: Writer): string {
  const signs = written(parent, out, SIGNS);
  const wanted = emphasis(parent.content.content.filter((node) => node.isText).map((node) => ({ text: node.text, marks: node.marks.map((mark) => nameOf(mark.type.name)) })));
  if (!wanted) return signs;
  const isRead = () => emphasis(readBack(lexInline(signs)).map((node) => ({ text: node.text, marks: node.marks?.map((mark) => mark.type) ?? [] }))) === wanted;
  return signs.length <= CHECKED && isRead() ? signs : written(parent, out, { ...SIGNS, ...TAGGED });
}
function written(parent: Node, out: Writer, signs: Record<string, [string, string]>): string {
  let text = "";
  const open: Mark[] = [];
  const close = (to: number) => {
    const space = /\s*$/.exec(text)![0]; // "**word **" is not bold
    text = text.slice(0, text.length - space.length);
    while (open.length > to) {
      const mark = open.pop()!;
      text += nameOf(mark.type.name) === "link" ? `](${destination(mark.attrs.href)})` : signs[nameOf(mark.type.name)][1];
    }
    text += space;
  };
  parent.forEach((node, _, at) => {
    const marks = ORDER.flatMap((name) => node.marks.filter((mark) => nameOf(mark.type.name) === name));
    if (node.marks.some((mark) => nameOf(mark.type.name) === "textStyle" || mark.attrs.color)) out.lost.add("look");
    const isCode = node.marks.some((mark) => nameOf(mark.type.name) === "code");
    let own = node.isText ? node.text! : "";
    if (node.type.name === "hardBreak") own = at === parent.childCount - 1 ? "<br>" : "\\\n";
    else if (node.type.name === "inlineMath") own = node.attrs.latex.trim() ? `$${node.attrs.latex.replace(/\s*\n\s*/g, " ").trim()}$` : "";
    else if (node.type.name === "lessonChip") own = escape(`@${out.facts.lesson?.(node.attrs.lessonId) ?? out.name("lessonChip")}`);
    else if (node.type.name === "pageChip") own = escape(out.facts.page?.(node.attrs.pageId) ?? out.name("pageChip"));
    else if (isCode) {
      const ticks = "`".repeat(1 + Math.max(0, ...(own.match(/`+/g) ?? []).map((run) => run.length)));
      const pad = own.startsWith("`") || own.endsWith("`") ? " " : "";
      own = `${ticks}${pad}${own}${pad}${ticks}`;
    } else own = escape(own);
    if (/^\d/.test(own) && at && parent.child(at - 1).type.name === "inlineMath") own = `&#${own.charCodeAt(0)};${own.slice(1)}`;
    if (/Chip$/.test(node.type.name)) out.lost.add(node.type.name === "pageChip" ? "targets" : "school");
    let same = 0;
    while (same < open.length && same < marks.length && open[same].eq(marks[same])) same++;
    if (same < open.length) close(same);
    const space = /^\s*/.exec(own)![0];
    text += space;
    if (space === own) return;
    for (const mark of marks.slice(same)) {
      open.push(mark);
      text += nameOf(mark.type.name) === "link" ? "[" : signs[nameOf(mark.type.name)][0];
    }
    text += own.slice(space.length);
  });
  close(0);
  return text;
}
/** A paragraph's lines, safe at their starts. */
const lines = (text: string) => text.split("\n").map(startOfLine).join("\n");

const fence = (code: string) => "`".repeat(Math.max(3, 1 + Math.max(0, ...(code.match(/^\s*`+/gm) ?? []).map((run) => run.trim().length))));
const indent = (text: string, first: string, rest = " ".repeat(first.length)) => text.split("\n").map((line, at) => (at ? (line ? rest + line : "") : first + line).trimEnd()).join("\n");
const quote = (text: string) => text.split("\n").map((line) => (line ? `> ${line}` : ">")).join("\n");

const isSimple = (table: Node) => {
  let width = -1;
  return table.content.content.every((row, index) => {
    const cells = row.content.content;
    if (width < 0) width = cells.length;
    return cells.length === width && width > 0 && cells.every((cell) => cell.type.name === (index ? "tableCell" : "tableHeader") && (cell.attrs.colspan ?? 1) === 1 && (cell.attrs.rowspan ?? 1) === 1 && (!cell.childCount || (cell.childCount === 1 && cell.firstChild!.type.name === "paragraph")));
  });
};
const html = (text: string) => text.replace(/[&<>"]/g, (sign) => `&#${sign.charCodeAt(0)};`);
/**
 * A table that GFM cannot say, as HTML. DOMSerializer knows nothing of records and files, so what only they know is put into the
 * cells first: chips become their words, and a picture becomes a link to its file.
 */
function htmlTable(node: Node, out: Writer): string {
  const { schema } = node.type;
  const links: string[] = [];
  const swap = (child: Node): Node[] => {
    const { attrs } = child;
    if (/Chip$/.test(child.type.name)) {
      out.lost.add(child.type.name === "pageChip" ? "targets" : "school");
      const name = child.type.name === "lessonChip" ? `@${out.facts.lesson?.(attrs.lessonId) ?? out.name("lessonChip")}` : (out.facts.page?.(attrs.pageId) ?? out.name("pageChip"));
      return [schema.text(name, child.marks)];
    }
    if (child.type.name === "image") {
      out.lost.add("tables");
      const found = out.asset(attrs.attachmentId);
      const words = [attrs.alt, attrs.caption].filter(Boolean).join(". ");
      const link = found ? `<a href="${html(found.path)}">${html(found.name)}</a>` : html(`[${out.name("image")}]`);
      links.push(words ? `${link} ${html(words)}` : link);
      return [schema.nodes.paragraph.create(null, schema.text(`\uE000${links.length - 1}\uE000`))];
    }
    if (child.isText) return [child];
    return [child.copy(Fragment.fromArray(child.content.content.flatMap(swap)))];
  };
  const dom = DOMSerializer.fromSchema(schema).serializeNode(swap(node)[0]) as HTMLElement;
  // No line ends inside, so that a blank line in a code block does not end the HTML for other programs.
  return dom.outerHTML
    .replace(/^<table style="[^"]*">/, "<table>")
    .replace(/<colgroup>.*?<\/colgroup>/s, "")
    .replace(/\n/g, "&#10;")
    .replace(/\uE000(\d+)\uE000/g, (_, index) => links[Number(index)])
    .replace(/<tr/g, "\n<tr")
    .replace(/<\/(tbody|table)>/g, "\n</$1>");
}
/** A bar would end the cell of a GFM table, and marked keeps no backslash before it in a formula. These look the same. */
const noBars = (latex: string) => latex.replace(/\\\|/g, "\\Vert{}").replace(/\|/g, "\\vert{}");
function table(node: Node, out: Writer): string {
  let isBarred = false; // an array's column lines and "\\|" cannot be written without a bar
  node.descendants((child) => void (isBarred ||= child.type.name === "inlineMath" && /array\}|\\\\\|/.test(child.attrs.latex)));
  const simple = !isBarred && isSimple(node);
  node.descendants((child) => {
    if (child.attrs.background || child.attrs.colwidth) out.lost.add("look");
    // The paste cleaning that reads HTML tables knows no formulas and no highlighting.
    if (!simple && (/Math$/.test(child.type.name) || child.marks.some((mark) => mark.type.name === "highlight") || child.type.name === "codeBlock")) out.lost.add("tables");
  });
  if (!simple) return htmlTable(node, out);
  node = withoutBars(node);
  const row = (cells: readonly Node[]) => `| ${cells.map((cell) => (cell.firstChild ? inline(cell.firstChild, out).replace(/\\\n/g, "<br>").replace(/\|/g, "\\|") : "")).join(" | ")} |`;
  const [head, ...body] = node.content.content.map((item) => item.content.content);
  const sides: Record<string, string> = { left: ":---", center: ":---:", right: "---:" };
  if (body.some((cells) => cells.some((cell, at) => (cell.attrs.align ?? null) !== (head[at].attrs.align ?? null)))) out.lost.add("look");
  return [row(head), `| ${head.map((cell) => sides[cell.attrs.align] ?? "---").join(" | ")} |`, ...body.map(row)].join("\n");
}

function withoutBars(node: Node): Node {
  if (node.type.name === "inlineMath") return node.type.create({ latex: noBars(node.attrs.latex) }, null, node.marks);
  return node.isLeaf ? node : node.copy(Fragment.fromArray(node.content.content.map(withoutBars)));
}

class Writer {
  lost = new Set<Lost>();
  files = new Map<string, string>();
  facts: Facts;
  constructor(facts: Facts) {
    this.facts = facts;
  }
  name = (block: string) => this.facts.word(`editor.block.${block}`);
  /** The place of a file beside the note; undefined when it is not here. */
  asset(id: string): { name: string; path: string; address: string } | undefined {
    const own = this.facts.file?.(id);
    if (!own) return void this.lost.add("files");
    const name = `${id.slice(0, 8).toLowerCase()}-${own}`;
    this.files.set(id, name);
    const path = `${this.facts.folder ?? "assets"}/${name}`;
    return { name: own, path, address: destination(path) };
  }
  line = (text: string) => lines(escape(text));

  block(node: Node, marker: string): string {
    const { attrs } = node;
    const name = node.type.name;
    if (attrs.textAlign) this.lost.add("look");
    const children = () => this.blocks(node.content.content);
    const inner = () => inline(node, this);
    const link = (id: string) => {
      const found = this.asset(id);
      return found ? `[${escape(found.name)}](${found.address})` : this.line(`[${this.name(name)}]`);
    };
    switch (name) {
      case "paragraph":
        return lines(inner());
      case "heading":
        return `${"#".repeat(attrs.level)} ${inner().replace(/\\\n/g, " ").replace(/#+$/, (end) => end.replace(/#/g, "\\#"))}`;
      case "bulletList":
      case "taskList":
      case "orderedList":
        if (attrs.type && attrs.type !== "1") this.lost.add("look");
        return node.content.content
          .map((item, at) => {
            const start = name === "orderedList" ? `${(attrs.start ?? 1) + at}${marker} ` : `${marker} `;
            const box = name === "taskList" ? (item.attrs.checked ? "[x] " : "[ ] ") : "";
            let body = "";
            item.forEach((child, _, index) => (body += (index ? (/List$/.test(child.type.name) && (child.attrs.start ?? 1) === 1 ? "\n" : "\n\n") /* a list from 3 cannot interrupt a line */ : "") + this.block(child, child.type.name === "orderedList" ? "." : "-")));
            return indent(box + body, start);
          })
          .join("\n");
      case "details": {
        const [summary, content] = node.content.content;
        return `<details>\n<summary>${inline(summary, this).replace(/\\\n/g, " ")}</summary>\n\n${this.blocks(content.content.content)}\n\n</details>`;
      }
      case "callout":
        return quote(`[!${attrs.kind}]\n\n${children()}`);
      case "blockquote":
        return quote(children());
      case "codeBlock": {
        const mark = fence(node.textContent);
        return `${mark}${String(attrs.language ?? "").replace(/[`\s]/g, "")}\n${node.textContent}${node.textContent ? "\n" : ""}${mark}`;
      }
      case "blockMath":
        return `$$\n${attrs.latex.replace(/\n\s*\n/g, "\n")}\n$$`;
      case "horizontalRule":
        return "***"; // "---" at the top of a file would read as front matter
      case "pageBreak":
        return "<!-- pagebreak -->";
      case "table":
        return table(node, this);
      case "image": {
        if (attrs.width) this.lost.add("look");
        const found = this.asset(attrs.attachmentId);
        const picture = found ? `![${escape(attrs.alt ?? "")}](${found.address})` : this.line(`[${this.name(name)}] ${attrs.alt ?? ""}`.trim());
        return attrs.caption ? `${picture}\n\n${this.line(attrs.caption)}` : picture;
      }
      case "fileAttachment":
      case "aiPageBlock":
      case "audioBlock":
        this.lost.add("blocks");
        return link(attrs.attachmentId);
      case "recordingBlock":
        this.lost.add("blocks");
        return link(attrs.transcriptId);
      case "embedBlock": {
        this.lost.add("blocks");
        const embed = embedOf(attrs);
        return embed ? `[${escape(embed.title)}](${destination(embed.href)})` : this.line(String(attrs.url ?? ""));
      }
      case "homeworkBlock": {
        this.lost.add("school");
        const task = this.facts.task?.(attrs.taskId);
        const title = task ? escape(task.title) + (task.due ? ` ${escape(this.facts.word("formats.due", task.due))}` : "") : this.line(this.name(name));
        const notes = children();
        return indent(`[${task?.done ? "x" : " "}] ${title}${notes && `\n\n${notes}`}`, "- ");
      }
      case "examLink":
        this.lost.add("school");
        return this.line([this.name(name), this.facts.exam?.(attrs.examId)].filter(Boolean).join(": "));
      case "documentBlock":
        this.lost.add("blocks");
        return this.line([this.name(name), this.facts.page?.(attrs.pageId)].filter(Boolean).join(": "));
      case "cueBlock": {
        this.lost.add("blocks");
        const [prompt, notes] = node.content.content;
        const question = inline(prompt, this);
        return [question && `**${question}**`, this.blocks(notes.content.content)].filter(Boolean).join("\n\n");
      }
      case "mindMapBlock":
        this.lost.add("blocks");
        return node.childCount ? children() : this.line(`[${this.name(name)}]`);
      default:
        // Quiz, flashcard, drawing and whatever comes later: a readable line, never nothing.
        this.lost.add((RESERVED as readonly string[]).includes(name) ? "blocks" : "school");
        return [this.line(`[${this.name(name)}]`), node.isTextblock ? inner() : children()].filter(Boolean).join("\n\n");
    }
  }

  blocks(nodes: readonly Node[]): string {
    const out: string[] = [];
    let family = "";
    let marker = "";
    for (const node of nodes) {
      const name = node.type.name;
      const now = name === "orderedList" ? "number" : /^(bulletList|taskList|homeworkBlock)$/.test(name) ? "bullet" : "";
      // Two lists of one family in a row would be read as one: the second gets the other sign.
      const signs = now === "number" ? [".", ")"] : ["-", "*"];
      marker = now && now === family && marker === signs[0] ? signs[1] : signs[0];
      const text = this.block(node, marker);
      family = now;
      if (text) out.push(text);
    }
    return out.join("\n\n");
  }
}

export function toMarkdown(doc: Node, facts: Facts): Exported {
  const out = new Writer(facts);
  doc.descendants((node, _, parent) => {
    if (node.attrs.aiMade) out.lost.add("ai");
    // An empty item or cell stays one; an empty line elsewhere cannot be said.
    if (node.type.name === "paragraph" && !node.childCount && !/^(listItem|taskItem|tableCell|tableHeader)$/.test(parent!.type.name)) out.lost.add("empty");
    if (node.type.name === "codeBlock" && /^(listItem|taskItem)$/.test(parent!.type.name) && node.textContent.includes("\t")) out.lost.add("look");
  });
  const text = out.blocks(doc.content.content);
  return { text: text && `${text}\n`, files: [...out.files].map(([id, name]) => ({ id, name })), lost: [...out.lost] };
}
