// A Markdown file as the blocks of a new note (docs/specs/EDITOR.md §7.2). The file is hostile (SECURITY §6): nothing of it is
// rendered or fetched, only nodes made here exist, and it is refused whole or taken whole.
import { DOMParser as Reader, type Schema } from "@tiptap/pm/model";
import type { Token, Tokens } from "marked";
import { newId } from "../editor/actions.ts";
import { MOST_BLOCKS, MOST_BYTES, MOST_CELLS } from "../editor/large.ts";
import { safeLink, sanitise } from "../editor/paste.ts";
import { CALLOUTS, LONGEST } from "../editor/schema.ts";
import { lex, type Callout, type Parsed } from "./lex.ts";

export type Json = { type: string; attrs?: Record<string, unknown>; content?: Json[]; text?: string; marks?: { type: string; attrs?: Record<string, unknown> }[] };
/** `formats.refused.*` in the catalogue. */
export type Refused = "large" | "table" | "nested" | "binary" | "slow";
/** `frontMatter`: a block of "key: value" lines at the top was left out, and the student is told. */
export type Imported = { doc: Json; frontMatter?: boolean } | { refused: Refused };

/** `storage` refuses more than 128 levels, and the parser calls itself for each. */
const DEEPEST = 60;
/** In one line: beyond it the parser takes seconds. */
const PIPES = 1_000;

/** `&amp;` and its like, which the parser leaves to a browser. One entity at a time, so nothing else is read as HTML. */
const named = new Map<string, string>();
const decode = (text: string) =>
  text.replace(/&(?:#(\d{1,7})|#x([\da-f]{1,6})|[a-z][a-z\d]{1,31});/gi, (entity, decimal?: string, hex?: string) => {
    // Not through the browser: it drops a space that stands alone.
    const code = decimal ? Number(decimal) : hex ? parseInt(hex, 16) : undefined;
    if (code !== undefined) return code && code <= 0x10ffff ? String.fromCodePoint(code).toWellFormed() : entity;
    // Each name once: a file can hold a million of them.
    if (!named.has(entity)) named.set(entity, new DOMParser().parseFromString(entity, "text/html").body.textContent || entity);
    return named.get(entity)!;
  });

type Marks = NonNullable<Json["marks"]>;
const TAGS: Record<string, string> = { u: "underline", sup: "superscript", sub: "subscript", strong: "bold", em: "italic", s: "strike" };
const words = (text: string, marks: Marks): Json[] => (text ? [{ type: "text", text, ...(marks.length ? { marks } : {}) }] : []);
const marking = (marks: Marks, type: string, attrs?: Record<string, unknown>): Marks => (marks.some((mark) => mark.type === type) ? marks : [...marks, attrs ? { type, attrs } : { type }]);
/** A link that the app will not follow stays as words; a path also says where it pointed, so that the file can be found. */
function linkOf(href: string, label: Json[], marks: Marks): Json[] {
  const safe = safeLink(href);
  if (safe) return label.map((node) => (node.type === "text" ? { ...node, marks: marking(node.marks ?? [], "link", { href: safe }) } : node));
  // A plain http address is not followed either, but it is not thrown away; written out already, it is not added.
  const shown = label.map((node) => node.text ?? "").join("");
  if (shown === href || `http://${shown}` === href) return label;
  const isPath = !/^(?!http:)[a-z][\w+.-]+:/i.test(href.trim()) && href.length <= LONGEST;
  return isPath && href && !href.startsWith("#") ? [...label, ...words(` (${href})`, marks)] : label;
}

export function inline(tokens: readonly Token[], marks: Marks = [], depth = 0): Json[] {
  if (depth > DEEPEST) throw new RangeError("nested");
  const out: Json[] = [];
  let now = marks;
  const inner = (token: Token, more: Marks) => inline((token as Tokens.Strong).tokens ?? [], more, depth + 1);
  for (const token of tokens) {
    switch (token.type) {
      case "checkbox": // a to-do's box, which is an attribute of the item
        break;
      case "text":
      case "escape":
        if ((token as Tokens.Text).tokens) out.push(...inner(token, now));
        // A single line end is a space; entities are only in what was not escaped.
        else out.push(...words((token.type === "text" ? decode(token.text) : token.raw.slice(1)).replace(/\n/g, " "), now));
        break;
      case "strong":
        out.push(...inner(token, marking(now, "bold")));
        break;
      case "em":
        out.push(...inner(token, marking(now, "italic")));
        break;
      case "del":
        out.push(...inner(token, marking(now, "strike")));
        break;
      case "highlight":
        out.push(...inner(token, marking(now, "highlight")));
        break;
      case "codespan":
        out.push(...words(token.text, marking(now, "code")));
        break;
      case "br":
        out.push({ type: "hardBreak" });
        break;
      case "inlineMath":
        out.push(...(token.latex.length <= LONGEST ? [{ type: "inlineMath", attrs: { latex: token.latex } }] : words(token.raw, now)));
        break;
      case "link":
        out.push(...linkOf(token.href, inner(token, now), now));
        break;
      case "image":
        // Never fetched (SECURITY §6): a link to where it is, under its description.
        out.push(...linkOf(token.href, words(token.text || token.href.slice(0, LONGEST), now), now));
        break;
      default: {
        // HTML. A few tags mean what Markdown cannot; all the rest is text and nothing more.
        const tag = /^<(\/?)(u|sup|sub|strong|em|s)>$/.exec(token.raw);
        if (tag) now = tag[1] ? now.filter((mark) => mark.type !== TAGS[tag[2]]) : marking(now, TAGS[tag[2]]);
        else if (/^<br\s*\/?>$/.test(token.raw)) out.push({ type: "hardBreak" });
        else if (!token.raw.startsWith("<!--")) out.push(...words(token.raw.replace(/\n/g, " "), now));
      }
    }
  }
  // Neighbours with the same marks are one piece of text: the parser splits at every escape.
  return out.reduce<Json[]>((all, node) => {
    const last = all.at(-1);
    if (node.type === "text" && last?.type === "text" && JSON.stringify(node.marks) === JSON.stringify(last.marks)) last.text! += node.text;
    else all.push(node);
    return all;
  }, []);
}

const block = (type: string, content?: Json[], attrs?: Record<string, unknown>): Json => ({ type, ...(attrs ? { attrs } : {}), ...(content?.length ? { content } : {}) });
const paragraph = (content: Json[] = []) => block("paragraph", content);
/** What `block+` needs. */
const some = (content: Json[]) => (content.length ? content : [paragraph()]);

function html(source: string, schema: Schema): Json[] {
  const holder = document.implementation.createHTMLDocument("").createElement("div");
  holder.innerHTML = sanitise(source);
  return (Reader.fromSchema(schema).parse(holder).toJSON() as Json).content ?? [];
}

function blocks(tokens: readonly Token[], schema: Schema, depth: number): Json[] {
  if (depth > DEEPEST) throw new RangeError("nested");
  const out: Json[] = [];
  const inner = (more: readonly Token[]) => blocks(more, schema, depth + 1);
  for (const token of tokens) {
    switch (token.type) {
      case "paragraph":
      case "text":
        out.push(paragraph((token as Tokens.Paragraph).tokens ? inline((token as Tokens.Paragraph).tokens) : words(token.raw, [])));
        break;
      case "heading":
        out.push(block("heading", inline((token as Tokens.Heading).tokens), { level: Math.min(3, token.depth) }));
        break;
      case "code": {
        const text = token.text as string;
        const language = (token as Tokens.Code).lang?.trim().split(/\s+/)[0];
        out.push(block("codeBlock", words(text, []), language && language.length <= 40 ? { language } : undefined));
        break;
      }
      case "hr":
        out.push(block("horizontalRule"));
        break;
      case "blockMath":
        out.push(token.latex.length <= LONGEST ? block("blockMath", undefined, { latex: token.latex }) : block("codeBlock", words(token.latex, [])));
        break;
      case "blockquote": {
        const { callout, tokens: own } = token as Callout;
        const kind = callout?.kind.toLowerCase();
        if (!callout) out.push(block("blockquote", some(inner(own))));
        else out.push(block("callout", some(inner(callout.tokens)), { kind: (CALLOUTS as readonly string[]).includes(kind!) ? kind : "note" }));
        break;
      }
      case "details":
        out.push(block("details", [block("detailsSummary", inline(token.summary)), block("detailsContent", inner(token.tokens!))]));
        break;
      case "list": {
        const list = token as Tokens.List;
        let run: Json | undefined;
        for (const [index, item] of list.items.entries()) {
          // The box is its own token in some places and text of the first line in none.
          // An empty to-do is not one to the parser.
          const empty = item.task ? null : /^\[([ xX])\]$/.exec(item.text.trim());
          const isTask = item.task || !!empty;
          const isChecked = item.checked || (!!empty && empty[1] !== " ");
          const content = empty ? [] : inner(item.tokens.filter((child) => (child.type as string) !== "checkbox"));
          const type = isTask ? "taskList" : list.ordered ? "orderedList" : "bulletList";
          if (run?.type !== type) {
            const start = type === "orderedList" && typeof list.start === "number" && list.start !== 1 && list.start <= 999_999 ? { start: list.start + index } : undefined;
            out.push((run = { ...block(type, undefined, start), content: [] }));
          }
          run.content!.push(isTask ? block("taskItem", some(content), isChecked ? { checked: true } : undefined) : block("listItem", some(content)));
        }
        break;
      }
      case "table": {
        const table = token as Tokens.Table;
        if (table.header.length * (table.rows.length + 1) > MOST_CELLS) throw new Error("table");
        const row = (cells: Tokens.TableCell[], type: string) =>
          block("tableRow", cells.map((cell, at) => block(type, [paragraph(inline(cell.tokens))], table.align[at] ? { align: table.align[at] } : undefined)));
        out.push(block("table", [row(table.header, "tableHeader"), ...table.rows.map((cells) => row(cells, "tableCell"))]));
        break;
      }
      case "table_html":
        out.push(...html(token.raw, schema));
        break;
      case "html": {
        const raw = token.raw.trim();
        if (raw === "<!-- pagebreak -->") out.push(depth ? paragraph() : block("pageBreak"));
        else if (!/^<!--[\s\S]*-->$/.test(raw)) out.push(block("paragraph", words(raw.replace(/\s*\n\s*/g, " "), [])));
        break;
      }
      // "space", link definitions: nothing to show.
    }
  }
  return out;
}

/** What needs no parser to be refused. */
function tooMuch(text: string): Refused | undefined {
  if (text.length > MOST_BYTES || new TextEncoder().encode(text).length > MOST_BYTES) return "large";
  const lines = text.split("\n");
  if (lines.length > MOST_BLOCKS) return "large";
  for (const line of lines) {
    const markers = /^(?:[ \t>]|[-*+] |\d{1,9}[.)] )*/.exec(line)![0];
    if (markers.replace(/ {2}|\t/g, ">").replace(/ /g, "").length > DEEPEST) return "nested";
    if (line.length > PIPES && line.split("|").length > PIPES) return "table";
  }
}

/**
 * Front matter: at the very top, closed, and every line of it "key: value", a list entry, an indented line or a comment. A file that
 * only begins with a divider keeps all of it.
 */
function withoutFrontMatter(text: string): string {
  if (!text.startsWith("---\n")) return text;
  const lines = text.split("\n");
  const end = lines.findIndex((line, at) => at > 0 && /^(---|\.\.\.)[ \t]*$/.test(line));
  const inside = lines.slice(1, end);
  const isData = end > 1 && /^[\p{L}_][\p{L}\p{N}_. -]{0,60}:([ \t]|$)/u.test(inside[0]) && inside.every((line) => /^([\p{L}_][\p{L}\p{N}_. -]{0,60}:([ \t]|$)|[ \t]+\S|- |#)/u.test(line));
  return isData ? lines.slice(end + 1).join("\n") : text;
}

/** `parse`: the app gives one that runs in a worker (files.ts). */
export async function fromMarkdown(source: string, schema: Schema, parse: (text: string) => Parsed | Promise<Parsed> = lex): Promise<Imported> {
  if (source.includes("\0")) return { refused: "binary" };
  const whole = source.replace(/^\uFEFF/, "").replace(/\r\n?/g, "\n").toWellFormed();
  const early = tooMuch(whole);
  if (early) return { refused: early };
  const text = withoutFrontMatter(whole);
  const parsed = await parse(text);
  if ("refused" in parsed) return parsed;
  let content: Json[];
  try {
    content = blocks(parsed.tokens, schema, 0);
  } catch (error) {
    return { refused: error instanceof RangeError ? "nested" : (error as Error).message === "table" ? "table" : "binary" };
  }
  let count = 0;
  let isDeep = false;
  let isWide = false;
  const finish = (node: Json, depth: number) => {
    const type = schema.nodes[node.type];
    if (type.isBlock) {
      count++;
      if ("blockId" in (type.spec.attrs ?? {})) node.attrs = { ...node.attrs, blockId: newId() };
    }
    isDeep ||= depth > DEEPEST;
    if (node.type === "table") isWide ||= node.content!.reduce((all, row) => all + (row.content?.length ?? 0), 0) > MOST_CELLS;
    node.content?.forEach((child) => finish(child, depth + 1));
  };
  const doc: Json = { type: "doc", content };
  content.forEach((node) => finish(node, 1));
  if (isWide) return { refused: "table" };
  if (isDeep) return { refused: "nested" };
  if (count > MOST_BLOCKS) return { refused: "large" };
  if (content.length) schema.nodeFromJSON(doc).check();
  return text === whole ? { doc } : { doc, frontMatter: true };
}
